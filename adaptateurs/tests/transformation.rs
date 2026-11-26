//! Story 6.1 — transformer un devis accepté en facture, sur PostgreSQL réel — `#[ignore]` : joué
//! par le gate `integration`, dans les deux modes d'isolation. Le devis passe par le vrai chemin
//! (brouillon complet, envoi, réponse « accepté ») ; la transformation est une transaction : devis
//! verrouillé, brouillon de facture né avec les lignes copiées et la trace, devis « converti ».
//! Comptes neufs à chaque test : les tests partagent la base. Aides reprises de `envoi.rs`.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::DepotConversionsSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::DocumentEmis;
use coeur::profil::CatalogueProfils;
use coeur::profil::Profil;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LecturesDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::envoi::{EnvoiDevis, EtatDuDevis};
use domaine::factures::{Conversion, ConversionsDevis, OriginesFactures};
use domaine::identite::Adresse;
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
    let a = Adresse::new(&format!("transformation-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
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

/// Un brouillon complet du compte, posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

async fn envoyer(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let document = nouvel_id();
    EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &HorlogeDuFuseau::systeme(),
        catalogue: catalogue_livre(),
        coeur: &identite(),
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    }
    .executer(ctx, id, Some(depuis), &document)
    .await
}

async fn noter(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64, sens: &str) -> Result<domaine::version::Version, application::reponse::ErreurSuivi> {
    let (devis, etats, suivi) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()));
    application::reponse::NoterReponse { devis: &devis, etats: &etats, suivi: &suivi, aujourd_hui: date() }.executer(ctx, id, Some(depuis), sens).await
}


/// Un devis du compte, accepté par le vrai chemin (envoi puis réponse) ; version 3.
async fn accepte(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let id = brouillon(pool, ctx, client).await;
    envoyer(pool, ctx, &id, 1).await.unwrap();
    noter(pool, ctx, &id, 2, "accepte").await.unwrap();
    id
}

async fn etat(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDuDevis, u64) {
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur())
}

async fn factures_nees(pool: &PgPool, ctx: &Contexte, devis: &str) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM brouillon_facture WHERE compte_id = $1::uuid AND devis_origine = $2::uuid")
        .bind(&ctx.compte_id).bind(devis).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — le devis accepté devient un brouillon de facture : même client, mêmes lignes (prix et
// traitement compris), mêmes notes ; sa trace ; sans échéance ; le devis est « converti », version 4
async fn devis_accepte_transforme() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let devis = accepte(&pool, &a, &client).await;
    let facture = nouvel_id();
    let c = DepotConversionsSqlx::new(pool.clone());
    assert_eq!(c.convertir(&a.compte_id, &devis, &facture).await.unwrap(), Conversion::Convertie);
    let d = DepotDevisSqlx::new(pool.clone()).lire(&a.compte_id, &devis).await.unwrap().unwrap();
    let f = DepotDevisSqlx::factures(pool.clone()).lire(&a.compte_id, &facture).await.unwrap().unwrap();
    let (bd, bf) = (&d.brouillon.donnee, &f.brouillon.donnee);
    assert_eq!(bf.client(), Some(client.as_str()));
    assert_eq!(bf.lignes(), bd.lignes(), "lignes copiées telles quelles");
    assert!(bf.lignes()[0].prix().is_some(), "prix copié");
    assert_eq!((bf.notes(), bf.conditions(), bf.exclusions()), (bd.notes(), bd.conditions(), bd.exclusions()));
    assert_eq!(bf.validite(), None, "l'échéance n'est pas la validité du devis");
    assert_eq!(f.brouillon.version.valeur(), 1);
    assert_eq!(c.origine(&a.compte_id, &facture).await.unwrap(), Some(devis.clone()));
    assert_eq!(etat(&pool, &a, &devis).await, (EtatDuDevis::Converti, 4));
    // Le devis converti reste lisible parmi les états du compte (la liste des devis le sert).
    let etats = DepotEnvoiSqlx::new(pool.clone()).etats(&a.compte_id).await.unwrap();
    assert!(etats.iter().any(|(id, e, _)| id == &devis && *e == EtatDuDevis::Converti));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — brouillon, envoyé, refusé : refusé, nommé par son état ; rien n'est écrit, le devis
// garde son état et sa version
async fn devis_non_accepte_refuse() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let c = DepotConversionsSqlx::new(pool.clone());
    let b = brouillon(&pool, &a, &client).await;
    let e = brouillon(&pool, &a, &client).await;
    envoyer(&pool, &a, &e, 1).await.unwrap();
    let r = brouillon(&pool, &a, &client).await;
    envoyer(&pool, &a, &r, 1).await.unwrap();
    noter(&pool, &a, &r, 2, "refuse").await.unwrap();
    for (id, attendu, version) in [(&b, EtatDuDevis::Brouillon, 1), (&e, EtatDuDevis::Envoye, 2), (&r, EtatDuDevis::Refuse, 3)] {
        let f = nouvel_id();
        assert_eq!(c.convertir(&a.compte_id, id, &f).await.unwrap(), Conversion::Refusee(attendu));
        assert!(DepotDevisSqlx::factures(pool.clone()).lire(&a.compte_id, &f).await.unwrap().is_none());
        assert_eq!(etat(&pool, &a, id).await, (attendu, version));
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux transformations au même instant : une seule facture naît, l'autre rend celle-ci ;
// rejouée avec le même identifiant, la même ; identifiant pris par un autre brouillon : rien n'est écrit
async fn concurrence_et_rejeu() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let devis = accepte(&pool, &a, &client).await;
    let (p1, p2) = (pool.clone(), pool.clone());
    let (f1, f2) = (nouvel_id(), nouvel_id());
    let (ca, d1, d2, cb, x1, x2) = (a.compte_id.clone(), devis.clone(), devis.clone(), a.compte_id.clone(), f1.clone(), f2.clone());
    let t1 = tokio::spawn(async move { DepotConversionsSqlx::new(p1).convertir(&ca, &d1, &x1).await.unwrap() });
    let t2 = tokio::spawn(async move { DepotConversionsSqlx::new(p2).convertir(&cb, &d2, &x2).await.unwrap() });
    let (r1, r2) = (t1.await.unwrap(), t2.await.unwrap());
    let issues = [r1.clone(), r2.clone()];
    let nee = if r1 == Conversion::Convertie { f1.clone() } else { f2.clone() };
    assert_eq!(issues.iter().filter(|r| **r == Conversion::Convertie).count(), 1, "{issues:?}");
    assert!(issues.contains(&Conversion::DejaConvertie(nee.clone())), "{issues:?}");
    assert_eq!(factures_nees(&pool, &a, &devis).await, 1);
    let c = DepotConversionsSqlx::new(pool.clone());
    assert_eq!(c.convertir(&a.compte_id, &devis, &nee).await.unwrap(), Conversion::DejaConvertie(nee.clone()));
    assert_eq!(etat(&pool, &a, &devis).await, (EtatDuDevis::Converti, 4));
    // Un autre devis accepté, l'identifiant de la facture déjà née : refusé, ce devis reste accepté.
    let autre = accepte(&pool, &a, &client).await;
    assert_eq!(c.convertir(&a.compte_id, &autre, &nee).await.unwrap(), Conversion::IdentifiantPris);
    assert_eq!(etat(&pool, &a, &autre).await, (EtatDuDevis::Accepte, 3));
    assert_eq!(factures_nees(&pool, &a, &autre).await, 0);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — le devis d'un autre compte : absent, rien n'est écrit chez personne ; la base garde le
// devis converti figé (contenu, retour à « accepté », suppression : refusés)
async fn cloisonnement_et_fige() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let devis = accepte(&pool, &a, &client).await;
    let c = DepotConversionsSqlx::new(pool.clone());
    let f = nouvel_id();
    assert_eq!(c.convertir(&b.compte_id, &devis, &f).await.unwrap(), Conversion::Absent);
    assert_eq!(etat(&pool, &a, &devis).await, (EtatDuDevis::Accepte, 3));
    assert_eq!(c.convertir(&a.compte_id, &devis, &f).await.unwrap(), Conversion::Convertie);
    assert_eq!(c.origine(&b.compte_id, &f).await.unwrap(), None, "la trace ne se lit que du compte");
    for q in [
        "UPDATE devis SET notes = 'changé' WHERE compte_id = $1::uuid AND id = $2::uuid",
        "UPDATE devis SET etat = 'accepte' WHERE compte_id = $1::uuid AND id = $2::uuid",
        "DELETE FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid",
    ] {
        let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
        let r = sqlx::query(q).bind(&a.compte_id).bind(&devis).execute(&mut *tx).await;
        assert!(r.is_err(), "{q}");
    }
    assert_eq!(etat(&pool, &a, &devis).await, (EtatDuDevis::Converti, 4));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Fusion du Sprint 8 (voie A dans V8), croisements de 6.1 avec 4.12 et 5.1 : un devis déjà transformé
// se refait (4.12 : « quel que soit son état ») : un brouillon de devis neuf, à rattacher, avec les
// lignes de l'instantané ; le devis converti et sa facture n'en bougent pas. Sa version présentable
// (5.1) se fabrique toujours : le document émis du devis demeure.
async fn fusion_s8_refaire_et_rendre_un_devis_converti() {
    use adaptateurs::refaire::OriginesDevisSqlx;
    use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
    use application::refaire::RefaireDevis;
    use application::rendu::ObtenirFichierDevis;
    use domaine::rendu::{DevisARemettre, DocumentsARemettre, FICHIER_OCTETS_MAX_DEFAUT};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let devis = accepte(&pool, &a, &client).await;
    let facture = nouvel_id();
    let c = DepotConversionsSqlx::new(pool.clone());
    assert_eq!(c.convertir(&a.compte_id, &devis, &facture).await.unwrap(), Conversion::Convertie);
    let depot = DepotDevisSqlx::new(pool.clone());
    let avant = depot.lire(&a.compte_id, &devis).await.unwrap().unwrap();

    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap().saisie();
    let origines = OriginesDevisSqlx::new(pool.clone());
    let refait = nouvel_id();
    let r = RefaireDevis { devis: &depot, origines: &origines, regle: Some(regle) }.executer(&a, &devis, &refait).await.unwrap();
    let b = &r.brouillon.brouillon.donnee;
    assert!(b.a_rattacher() && b.validite().is_none());
    assert_eq!(b.lignes(), avant.brouillon.donnee.lignes(), "les lignes de l'instantané");
    assert_eq!(etat(&pool, &a, &refait).await.0, EtatDuDevis::Brouillon, "un brouillon de devis, pas de facture");
    assert_eq!(etat(&pool, &a, &devis).await, (EtatDuDevis::Converti, 4), "l'origine ne bouge pas");
    assert_eq!(factures_nees(&pool, &a, &devis).await, 1, "aucune facture de plus");
    assert_eq!(factures_nees(&pool, &a, &refait).await, 0);
    assert_eq!(c.convertir(&a.compte_id, &refait, &nouvel_id()).await.unwrap(), Conversion::Refusee(EtatDuDevis::Brouillon), "le refait n'est pas transformable");

    let documents = DocumentsARemettreSqlx::new(pool.clone());
    assert!(matches!(documents.du_devis(&a.compte_id, &devis).await.unwrap(), DevisARemettre::Emis(_)), "le converti garde son document");
    let fichier = ObtenirFichierDevis { documents: &documents, rendu: &RenduTypst, octets_max: FICHIER_OCTETS_MAX_DEFAUT }.executer(&a, &devis).await.unwrap();
    assert!(fichier.nom.starts_with("devis-") && fichier.octets.starts_with(b"%PDF-"));
}
