//! Stories 6.5, 6.4 et 6.12 — corriger une facture émise par un avoir, sur PostgreSQL réel —
//! `#[ignore]` : joué par le gate `integration`, dans les deux modes d'isolation. Une facture émise par
//! le chemin du service entier (aides reprises de `paiements.rs`), puis ses avoirs : rattachés à elle,
//! calculés depuis son instantané, relus sous son verrou ; l'avoir du reste la couvre exactement.
#![allow(dead_code)]
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::emission::DepotFacturesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::factures::emission::EmettreFacture;
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, DocumentEmis, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::factures::{EmissionFactures, EtatDeLaFacture};
use domaine::identite::Adresse;
use application::ErreurApplication;
use adaptateurs::avoirs::DepotAvoirsSqlx;
use application::avoirs::{AvoirEmis, Credit, EmettreAvoir, ErreurAvoir, LireAvoirs, CODE_ANNULEE, CODE_PAS_EMISE};
use coeur::emission::{regle_avoir, RefusEmission};
use domaine::avoirs::{FactureACorriger, SaisieAvoir};
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Le premier profil livré, et un régime sous lequel une ligne porte un traitement.
fn profil() -> (&'static Profil, String) {
    let cat = catalogue_livre();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = profil_offert(p, date())
        .regimes
        .into_iter()
        .map(|r| r.id)
        .find(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p, regime)
}

/// Un compte neuf : entreprise nommée, pays et régime du profil livré choisis, un client.
async fn compte(pool: &PgPool) -> (Contexte, String) {
    let a = Adresse::new(&format!("avoir-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de la facture".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    (ctx, client)
}

/// Un brouillon de facture complet du compte (client facultatif), posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: Option<&str>) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(client.map(str::to_string), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::factures(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

/// Montre l'avertissement de la facture (6.10) : sa trace est gardée ; rend le texte (ou `None`).
async fn avertir(pool: &PgPool, ctx: &Contexte, id: &str) -> Option<String> {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, id, TypeDocument::Facture)
        .await
        .unwrap()
}

/// Le profil livré exige-t-il un avertissement avant une facture, aujourd'hui ?
fn avertissement_exige() -> bool {
    let (p, _) = profil();
    avertissement_d_emission(p, TypeDocument::Facture, date()).unwrap().is_some()
}

async fn emettre(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::factures(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let (factures, avertissements) = (DepotFacturesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    let (horloge, coeur) = (HorlogeDuFuseau::systeme(), identite());
    let lecture = EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &horloge,
        catalogue: catalogue_livre(),
        coeur: &coeur,
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    };
    EmettreFacture { lecture: &lecture, factures: &factures, avertissements: &avertissements }.executer(ctx, id, Some(depuis), &nouvel_id()).await
}

async fn etat(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDeLaFacture, u64, Option<String>) {
    let e = DepotFacturesSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur(), e.document)
}

async fn documents(pool: &PgPool, ctx: &Contexte) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&ctx.compte_id).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

/// Une écriture directe sur la base, sous le rôle du propriétaire ; rend son issue.
async fn ecrire(pool: &PgPool, ctx: &Contexte, sql: &str, id: &str) -> Result<u64, sqlx::Error> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let r = sqlx::query(sql).bind(&ctx.compte_id).bind(id).execute(&mut *tx).await;
    match r {
        Ok(r) => {
            tx.commit().await.unwrap();
            Ok(r.rows_affected())
        }
        Err(e) => {
            tx.rollback().await.ok();
            Err(e)
        }
    }
}


/// Une facture émise du compte : son identifiant.
async fn facture_emise(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let f = brouillon(pool, ctx, Some(client)).await;
    avertir(pool, ctx, &f).await;
    emettre(pool, ctx, &f, 1).await.unwrap();
    f
}


/// Montre l'avertissement de l'avoir `avoir` (6.10), comme l'écran avant de confirmer.
async fn avertir_avoir(pool: &PgPool, ctx: &Contexte, avoir: &str) {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, avoir, TypeDocument::Avoir)
        .await
        .unwrap();
}

/// Émet un avoir (avertissement montré d'abord) sous l'identifiant `avoir`.
async fn crediter(pool: &PgPool, ctx: &Contexte, f: &str, avoir: &str, credit: &Credit) -> Result<AvoirEmis, ErreurAvoir> {
    avertir_avoir(pool, ctx, avoir).await;
    let p = pool.clone();
    let (avoirs, avertissements, numerotations, logos) = (DepotAvoirsSqlx::new(p.clone()), DepotAvertissementsSqlx::new(p.clone()), DepotNumerotationSqlx::new(p.clone()), DepotLogosSqlx::new(p));
    let coeur = identite();
    EmettreAvoir { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), avoirs: &avoirs, avertissements: &avertissements, numerotations: &numerotations, logos: &logos, coeur: &coeur }
        .executer(ctx, f, avoir, credit)
        .await
}

fn lignes(quantite: &str) -> Credit {
    Credit::Lignes(SaisieAvoir { lignes: vec![(0, quantite.into())], motif: Some("Erreur de quantité".into()) })
}

async fn relue(pool: &PgPool, ctx: &Contexte, f: &str) -> Option<Box<FactureACorriger>> {
    LireAvoirs { avoirs: &DepotAvoirsSqlx::new(pool.clone()) }.executer(ctx, f).await.unwrap()
}

/// Le document cité par un document émis (`document_origine`).
async fn origine(pool: &PgPool, ctx: &Contexte, document: &str) -> Option<String> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let o: Option<String> = sqlx::query_scalar("SELECT document_origine::text FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
        .bind(&ctx.compte_id)
        .bind(document)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    o
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — un avoir partiel cite la facture et la laisse intacte ; l'avoir du reste (6.4) la couvre
// exactement : la somme des avoirs est le total dû de la facture, elle est dite annulée
async fn avoir_partiel_puis_reste() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let avant = etat(&pool, &a, &f).await;
    let document = avant.2.clone().unwrap();
    let premier = crediter(&pool, &a, &f, &nouvel_id(), &lignes("1")).await.unwrap();
    let AvoirEmis::Emis(d) = &premier else { panic!("émis") };
    assert_eq!(origine(&pool, &a, d.id().as_str()).await.as_deref(), Some(document.as_str()), "l'avoir cite la facture");
    assert_eq!(etat(&pool, &a, &f).await, avant, "la facture ne change pas");
    let lu = relue(&pool, &a, &f).await.unwrap();
    assert_eq!((lu.avoirs.len(), lu.annulee()), (1, false));
    assert!(lu.avoirs[0].reference.is_some() && !lu.avoirs[0].solde);
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Annulation".into()) }).await.unwrap();
    let lu = relue(&pool, &a, &f).await.unwrap();
    assert!(lu.annulee() && lu.avoirs[1].solde, "l'avoir du reste solde la facture");
    let somme: i64 = lu.avoirs.iter().filter_map(|x| x.montants.total_du).sum();
    assert_eq!(Some(somme), lu.origine.montants.total_du, "la somme des avoirs est exactement la facture");
    assert_eq!(documents(&pool, &a).await, 3);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un brouillon ne se corrige pas ; une quantité au-delà de la facture, un motif absent
// quand le profil l'exige, une facture annulée : refusés, la cause nommée, rien n'est émis
async fn refus_nommes_rien_n_est_emis() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let b = brouillon(&pool, &a, Some(&client)).await;
    assert!(matches!(crediter(&pool, &a, &b, &nouvel_id(), &lignes("1")).await, Err(ErreurAvoir::Application(ErreurApplication::Refusee { code: CODE_PAS_EMISE, .. }))));
    let f = facture_emise(&pool, &a, &client).await;
    let n = documents(&pool, &a).await;
    match crediter(&pool, &a, &f, &nouvel_id(), &lignes("3")).await {
        Err(ErreurAvoir::Refusee(RefusEmission::Avoir { code, .. })) => assert_eq!(code, "contenu"),
        autre => panic!("quantité au-delà de la facture : {autre:?}"),
    }
    let (p, _) = profil();
    let sans_motif = Credit::Lignes(SaisieAvoir { lignes: vec![(0, "1".into())], motif: None });
    let r = crediter(&pool, &a, &f, &nouvel_id(), &sans_motif).await;
    if regle_avoir(p, date()).unwrap().motif_obligatoire {
        assert!(matches!(&r, Err(ErreurAvoir::Refusee(RefusEmission::Avoir { code, .. })) if code == "motif_exige"), "{r:?}");
        assert_eq!(documents(&pool, &a).await, n, "rien n'est émis");
    } else {
        assert!(r.is_ok(), "motif facultatif : {r:?}");
    }
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Annulation".into()) }).await.unwrap();
    assert!(matches!(crediter(&pool, &a, &f, &nouvel_id(), &lignes("1")).await, Err(ErreurAvoir::Application(ErreurApplication::Refusee { code: CODE_ANNULEE, .. }))));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — rejouée sous le même identifiant : le même avoir, rien de plus ; un identifiant déjà pris
// par un autre document : refusé (400) ; deux avoirs concurrents ne dépassent pas la facture (verrou)
async fn rejoue_identifiant_pris_et_concurrence() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let id = nouvel_id();
    crediter(&pool, &a, &f, &id, &lignes("1")).await.unwrap();
    let n = documents(&pool, &a).await;
    assert!(matches!(crediter(&pool, &a, &f, &id, &lignes("1")).await, Ok(AvoirEmis::Rejoue(x)) if x.id == id));
    assert_eq!(documents(&pool, &a).await, n, "rien de plus");
    let pris = etat(&pool, &a, &f).await.2.unwrap();
    assert!(matches!(crediter(&pool, &a, &f, &pris, &lignes("0.5")).await, Err(ErreurAvoir::Application(ErreurApplication::Validation(_)))));
    // Reste 1.5 : deux demandes de 1 en même temps, une seule passe.
    let (x, y) = (nouvel_id(), nouvel_id());
    avertir_avoir(&pool, &a, &x).await;
    avertir_avoir(&pool, &a, &y).await;
    let un = lignes("1");
    let (r1, r2) = tokio::join!(crediter(&pool, &a, &f, &x, &un), crediter(&pool, &a, &f, &y, &un));
    assert_eq!([r1.is_ok(), r2.is_ok()].iter().filter(|o| **o).count(), 1, "{r1:?} / {r2:?}");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — la facture d'un autre compte : introuvable, ses avoirs invisibles (RLS) ; un avoir ne
// s'écrit ni ne se modifie hors du service (document émis en ajout seul)
async fn cloisonnement_et_ajout_seul() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let AvoirEmis::Emis(d) = crediter(&pool, &a, &f, &nouvel_id(), &lignes("1")).await.unwrap() else { panic!("émis") };
    assert!(matches!(crediter(&pool, &b, &f, &nouvel_id(), &lignes("1")).await, Err(ErreurAvoir::Application(ErreurApplication::Introuvable))));
    assert!(matches!(LireAvoirs { avoirs: &DepotAvoirsSqlx::new(pool.clone()) }.executer(&b, &f).await, Err(ErreurApplication::Introuvable)));
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE type_document = 'avoir'").fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(vus, 0, "avoirs d'un autre compte visibles");
    let e = ecrire(&pool, &a, "UPDATE document_emis SET document_origine = NULL WHERE compte_id = $1::uuid AND id = $2::uuid", d.id().as_str()).await;
    assert!(e.is_err(), "un avoir émis ne se modifie pas");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Story 6.4 et N12 — @edge : après un avoir partiel, l'attendu des paiements et du suivi est celui de
// la facture moins l'avoir ; une facture qui a reçu un paiement s'annule, le paiement reste ; annulée,
// elle est « annulée » au suivi. @negative : un paiement de plus sur la facture couverte est refusé
// (sous le verrou), une contre-passation reste permise.
async fn annulation_paiements_et_suivi() {
    use adaptateurs::paiements::DepotPaiementsSqlx;
    use adaptateurs::suivi::AccueilSqlx;
    use application::paiements::{ContrePasserPaiement, LirePaiements, NoterPaiement, CODE_ANNULEE as PAIEMENT_ANNULEE};
    use coeur::paiement::moyens_de_paiement;
    use domaine::paiements::SaisiePaiement;
    use domaine::suivi::{EtatSuivi, LecturesDocuments};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let d = etat(&pool, &a, &f).await.2.unwrap();
    let depot = DepotPaiementsSqlx::new(pool.clone());
    let lire = || async { LirePaiements { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(&a, &f).await.unwrap().facture.unwrap().attendu };
    let avant = lire().await.expect("attendu calculé");
    let AvoirEmis::Emis(av) = crediter(&pool, &a, &f, &nouvel_id(), &lignes("1")).await.unwrap() else { panic!("émis") };
    let apres = lire().await.unwrap();
    assert_eq!(apres, avant - av.montants().attendu().unwrap(), "N12 : l'attendu moins celui de l'avoir");
    let lectures = AccueilSqlx::new(pool.clone());
    let doc = lectures.documents(&a.compte_id).await.unwrap().into_iter().find(|x| x.id == d).unwrap();
    assert_eq!(doc.encaissement.as_ref().unwrap().attendu, Some(apres), "N12 au suivi");
    let (p, _) = profil();
    let moyen = moyens_de_paiement(p, date()).remove(0).cle;
    let saisie = SaisiePaiement { date: date().to_string(), somme: "1".into(), moyen, note: None };
    let noter = NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot };
    let paye = noter.executer(&a, &f, &saisie, &nouvel_id()).await.unwrap().paiement;
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Annulation".into()) }).await.unwrap();
    assert!(matches!(noter.executer(&a, &f, &saisie, &nouvel_id()).await, Err(ErreurApplication::Refusee { code: PAIEMENT_ANNULEE, .. })));
    let cp = ContrePasserPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot };
    cp.executer(&a, &f, &paye.id, &nouvel_id()).await.expect("une contre-passation reste permise");
    assert_eq!(lire().await, Some(0), "plus rien n'est attendu");
    let doc = lectures.documents(&a.compte_id).await.unwrap().into_iter().find(|x| x.id == d).unwrap();
    assert_eq!(EtatSuivi::de(&doc, date()), EtatSuivi::Annule, "annulée au suivi");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Story 6.12 — @security : le plafond ne se contourne pas en découpant ; trois avoirs (le dernier,
// celui du reste) couvrent exactement la facture, au total et par traitement (relus des instantanés) ;
// rien de plus ne passe. @happy : le plafond lu du profil livré est celui que l'avoir garde.
async fn plafond_impossible_a_contourner_en_decoupant() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    for q in ["0.7", "0.9"] {
        crediter(&pool, &a, &f, &nouvel_id(), &lignes(q)).await.unwrap();
    }
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Le reste".into()) }).await.unwrap();
    let lu = relue(&pool, &a, &f).await.unwrap();
    let o = &lu.origine.montants;
    assert_eq!(lu.avoirs.iter().filter_map(|x| x.montants.total_du).sum::<i64>(), o.total_du.unwrap(), "au total");
    for t in &o.taxes {
        let base: i64 = lu.avoirs.iter().flat_map(|x| &x.montants.taxes).filter(|x| x.traitement == t.traitement).map(|x| x.base).sum();
        assert_eq!(base, t.base, "base du traitement {}", t.traitement);
        let taxe: i64 = lu.avoirs.iter().flat_map(|x| &x.montants.taxes).filter(|x| x.traitement == t.traitement).filter_map(|x| x.taxe).sum();
        assert_eq!(taxe, t.taxe.unwrap_or(0), "taxe du traitement {}", t.traitement);
    }
    assert!(crediter(&pool, &a, &f, &nouvel_id(), &lignes("0.1")).await.is_err(), "rien de plus ne passe");
    let (p, _) = profil();
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let gardes: Vec<String> = sqlx::query_scalar("SELECT instantane::jsonb #>> '{avoir,plafond}' FROM document_emis WHERE compte_id = $1::uuid AND type_document = 'avoir'")
        .bind(&a.compte_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(gardes.iter().all(|g| g == regle_avoir(p, date()).unwrap().plafond.cle()), "{gardes:?}");
}
