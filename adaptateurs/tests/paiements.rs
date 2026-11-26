//! Story 6.6 — noter un paiement reçu, sur PostgreSQL réel — `#[ignore]` : joué par le gate
//! `integration`, dans les deux modes d'isolation. Une facture émise par le chemin du service entier
//! (aides reprises de `emission_facture.rs`), puis ses paiements : moyens lus du profil livré, somme
//! aux décimales de la facture, contre-passation ; la table `paiement` est en ajout seul (NF-11).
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
use adaptateurs::paiements::DepotPaiementsSqlx;
use application::paiements::{ContrePasserPaiement, LirePaiements, NoterPaiement, CODE_PAS_EMISE};
use application::ErreurApplication;
use coeur::paiement::moyens_de_paiement;
use domaine::paiements::{total_recu, DepotPaiements, SaisiePaiement, MESSAGE_MOYEN};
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
    let a = Adresse::new(&format!("paiement-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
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

fn saisie(somme: &str, moyen: &str) -> SaisiePaiement {
    SaisiePaiement { date: date().to_string(), somme: somme.into(), moyen: moyen.into(), note: Some("reçu au comptoir".into()) }
}

fn moyens() -> Vec<String> {
    let (p, _) = profil();
    moyens_de_paiement(p, date()).into_iter().map(|m| m.cle).collect()
}

async fn noter(pool: &PgPool, ctx: &Contexte, f: &str, s: &SaisiePaiement) -> Result<application::paiements::PaiementNote, ErreurApplication> {
    let depot = DepotPaiementsSqlx::new(pool.clone());
    NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(ctx, f, s, &nouvel_id()).await
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — chaque moyen du profil livré : noté, relu dans l'ordre, la facture inchangée (instantané,
// état, version) ; la monnaie gardée est celle de la facture
async fn chaque_moyen_note_et_relu() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let avant = etat(&pool, &a, &f).await;
    let ms = moyens();
    assert!(!ms.is_empty());
    for m in &ms {
        let n = noter(&pool, &a, &f, &saisie("100", m)).await.unwrap();
        assert_eq!((n.paiement.montant, n.paiement.moyen.as_str()), (100, m.as_str()));
    }
    let depot = DepotPaiementsSqlx::new(pool.clone());
    let lu = LirePaiements { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(&a, &f).await.unwrap();
    assert_eq!(lu.paiements.iter().map(|p| p.moyen.clone()).collect::<Vec<_>>(), ms);
    assert_eq!(lu.paiements[0].note.as_deref(), Some("reçu au comptoir"));
    assert_eq!(etat(&pool, &a, &f).await, avant, "la facture ne change pas");
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let monnaies: Vec<String> = sqlx::query_scalar("SELECT DISTINCT monnaie FROM paiement WHERE compte_id = $1::uuid").bind(&a.compte_id).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(monnaies, [lu.facture.unwrap().monnaie]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un brouillon ne reçoit aucun paiement ; un moyen hors du profil est refusé ; rien n'est écrit
async fn brouillon_et_moyen_refuses() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let b = brouillon(&pool, &a, Some(&client)).await;
    let m = moyens().remove(0);
    assert!(matches!(noter(&pool, &a, &b, &saisie("100", &m)).await, Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, .. })));
    let f = facture_emise(&pool, &a, &client).await;
    assert_eq!(noter(&pool, &a, &f, &saisie("100", "hors_du_profil")).await.unwrap_err(), ErreurApplication::Validation(vec![MESSAGE_MOYEN.into()]));
    let d = etat(&pool, &a, &f).await.2.unwrap();
    assert!(DepotPaiementsSqlx::new(pool.clone()).paiements(&a.compte_id, &d).await.unwrap().is_empty());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — contre-passation : une ligne de somme opposée qui cite le paiement ; une seconde est refusée
// par la base même (contrainte d'unicité), la somme reçue redescend
async fn contre_passation_une_fois() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let m = moyens().remove(0);
    let p = noter(&pool, &a, &f, &saisie("250", &m)).await.unwrap().paiement;
    let depot = DepotPaiementsSqlx::new(pool.clone());
    let cp = ContrePasserPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot };
    let x = cp.executer(&a, &f, &p.id, &nouvel_id()).await.unwrap();
    assert_eq!((x.montant, x.contre_passe.as_deref()), (-250, Some(p.id.as_str())));
    assert!(matches!(cp.executer(&a, &f, &p.id, &nouvel_id()).await, Err(ErreurApplication::Refusee { .. })));
    let d = etat(&pool, &a, &f).await.2.unwrap();
    let tous = depot.paiements(&a.compte_id, &d).await.unwrap();
    assert_eq!((tous.len(), total_recu(&tous)), (2, 0));
    // La base refuse une seconde contre-passation écrite directement.
    let r = ecrire(&pool, &a, &format!("INSERT INTO paiement (id, compte_id, document_id, date_paiement, montant, monnaie, moyen, contre_passe, enregistre_le) SELECT '{}', $1::uuid, document_id, date_paiement, 1, monnaie, moyen, $2::uuid, enregistre_le FROM paiement WHERE id = $2::uuid", nouvel_id()), &p.id).await;
    assert!(r.unwrap_err().to_string().contains("paiement_contre_passe_une_fois"));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — en ajout seul (NF-11) : ni modification, ni suppression, ni vidage, même par le
// propriétaire ; la facture d'un autre compte : introuvable, ses paiements invisibles
async fn ajout_seul_et_cloisonnement() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let m = moyens().remove(0);
    let p = noter(&pool, &a, &f, &saisie("300", &m)).await.unwrap().paiement;
    for sql in ["UPDATE paiement SET montant = 1 WHERE compte_id = $1::uuid AND id = $2::uuid", "DELETE FROM paiement WHERE compte_id = $1::uuid AND id = $2::uuid"] {
        let e = ecrire(&pool, &a, sql, &p.id).await.unwrap_err().to_string();
        assert!(e.contains("ajout seul") || e.contains("permission"), "{sql} : {e}");
    }
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let e = sqlx::query("TRUNCATE paiement CASCADE").execute(&mut *tx).await.unwrap_err().to_string();
    tx.rollback().await.ok();
    assert!(e.contains("ajout seul") || e.contains("permission"), "{e}");
    assert!(matches!(noter(&pool, &b, &f, &saisie("1", &m)).await, Err(ErreurApplication::Introuvable)));
    let d = etat(&pool, &a, &f).await.2.unwrap();
    assert!(DepotPaiementsSqlx::new(pool.clone()).paiements(&b.compte_id, &d).await.unwrap().is_empty(), "RLS : rien de l'autre compte");
    assert_eq!(DepotPaiementsSqlx::new(pool.clone()).paiements(&a.compte_id, &d).await.unwrap().len(), 1);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Stories 6.7 et 7.3 sur la base réelle — @happy : non payée, payée en partie (reste dû), payée, lus au
// suivi ; les sommes en jeu comparées au net à payer attendu de l'instantané. @security : rien de
// l'autre compte.
async fn etat_de_paiement_et_sommes_en_jeu() {
    use adaptateurs::suivi::AccueilSqlx;
    use application::suivi::LireSommesEnJeu;
    use domaine::suivi::{EtatSuivi, LecturesDocuments};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let d = etat(&pool, &a, &f).await.2.unwrap();
    let lectures = AccueilSqlx::new(pool.clone());
    let lu = |docs: Vec<domaine::suivi::DocumentLu>| docs.into_iter().find(|x| x.id == d).expect("la facture au suivi");
    let doc = lu(lectures.documents(&a.compte_id).await.unwrap());
    let e = doc.encaissement.clone().expect("une facture s'encaisse");
    let attendu = e.attendu.expect("attendu calculé");
    assert_eq!((EtatSuivi::de(&doc, date()), e.recu), (EtatSuivi::NonPayee, 0));
    let m = moyens().remove(0);
    noter(&pool, &a, &f, &saisie("1", &m)).await.unwrap();
    let doc = lu(lectures.documents(&a.compte_id).await.unwrap());
    assert_eq!(EtatSuivi::de(&doc, date()), EtatSuivi::PayeeEnPartie);
    let reste = doc.encaissement.as_ref().unwrap().reste().unwrap();
    assert!(reste > 0 && reste < attendu, "reste dû {reste} sur {attendu}");
    let monnaie = e.monnaie.clone();
    let sommes = LireSommesEnJeu { documents: &lectures, aujourd_hui: date(), monnaie: Some(&monnaie) }.executer(&a).await.unwrap();
    assert_eq!((sommes.reste_a_encaisser, sommes.factures, sommes.laisses_de_cote), (reste, 1, 0));
    let autre = LireSommesEnJeu { documents: &lectures, aujourd_hui: date(), monnaie: Some(&monnaie) }.executer(&b).await.unwrap();
    assert_eq!((autre.reste_a_encaisser, autre.factures), (0, 0), "rien de l'autre compte");
    assert!(lectures.documents(&b.compte_id).await.unwrap().iter().all(|x| x.id != d));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Story 6.13 — chaque moyen du profil livré : le droit que le cœur calcule à la date du paiement est
// gardé avec le paiement et relu (valeurs qui ont servi comprises) ; un droit « par facture » ne
// renaît pas ; la facture ne change pas ; la table est en ajout seul ; un autre compte n'en voit rien.
async fn droit_sur_encaissement_garde_avec_le_paiement() {
    use coeur::paiement::{droits_sur_encaissement, PaiementPourDroit};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let depot = DepotPaiementsSqlx::new(pool.clone());
    let (p, _) = profil();
    let attendu_avant = LirePaiements { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(&a, &f).await.unwrap().facture.unwrap();
    let mut deja: Vec<String> = Vec::new();
    let mut nes = 0;
    for m in moyens() {
        let attendus = droits_sur_encaissement(p, &PaiementPourDroit { date: date(), moyen: &m, montant: 100, decimales: attendu_avant.decimales, total_toutes_taxes: attendu_avant.total_toutes_taxes, deja_nes: &deja });
        let n = noter(&pool, &a, &f, &saisie("100", &m)).await.unwrap();
        assert_eq!(n.paiement.droits, attendus, "{m}");
        deja.extend(attendus.iter().map(|d| d.id.clone()));
        nes += attendus.len();
    }
    let lu = LirePaiements { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(&a, &f).await.unwrap();
    assert_eq!(lu.paiements.iter().map(|x| x.droits.len()).sum::<usize>(), nes, "droits relus");
    assert!(lu.paiements.iter().flat_map(|x| &x.droits).all(|d| !d.valeurs.is_empty() && d.montant > 0));
    assert_eq!(lu.facture.unwrap(), attendu_avant, "la facture ne change pas");
    assert_eq!(total_recu(&lu.paiements), 100 * moyens().len() as i64, "aucun droit dans le reçu");
    // En ajout seul ; invisible à un autre compte.
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let modif = sqlx::query("UPDATE droit_encaissement SET montant = montant + 1 WHERE compte_id = $1::uuid").bind(&a.compte_id).execute(&mut *tx).await;
    if nes > 0 {
        assert!(modif.is_err(), "droit modifiable");
    }
    tx.rollback().await.ok();
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM droit_encaissement").fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(vus, 0, "droits d'un autre compte visibles");
}
