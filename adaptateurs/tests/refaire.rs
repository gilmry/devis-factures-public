//! Story 4.12 — l'origine d'un devis à refaire, sur PostgreSQL réel — `#[ignore]` : joué par le gate
//! `integration`, dans les deux modes d'isolation. Un devis émis donne les lignes de son instantané,
//! un brouillon les siennes ; un autre compte ne lit rien ; l'origine ne change pas. Aides reprises
//! de `tests/reponse_lien.rs`.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::refaire::OriginesDevisSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::identite::Contexte;
use application::refaire::RefaireDevis;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::DocumentEmis;
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LecturesDevis, LigneDevis, MontantDeLigne, RegleDeSaisie};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::envoi::EnvoiDevis;
use domaine::identite::Adresse;
use domaine::refaire::OriginesDevis;
use domaine::version::Version;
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
async fn compte(pool: &PgPool, adresse_client: Option<&str>) -> (Contexte, String) {
    let a = Adresse::new(&format!("envoi-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de l'envoi".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), adresse_electronique: adresse_client.map(str::to_string), ..Default::default() })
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

/// La règle de saisie du compte de ces essais (celle du profil livré, au régime choisi).
fn regle_du_compte() -> RegleDeSaisie {
    let (p, regime) = profil();
    regle_pour(p, &regime, date()).expect("règle du profil livré").saisie()
}

#[tokio::test]
#[ignore]
async fn r412_happy_origine_emise_et_brouillon() {
    // @happy — un devis envoyé : les lignes, notes et conditions de son instantané ; un brouillon : les siennes.
    let pool = pool().await;
    let (ctx, client) = compte(&pool, Some("awa@exemple.invalid")).await;
    let origines = OriginesDevisSqlx::new(pool.clone());
    let id = brouillon(&pool, &ctx, &client).await;
    let du_brouillon = origines.origine(&ctx.compte_id, &id).await.unwrap().expect("origine brouillon");
    envoyer(&pool, &ctx, &id, 1).await.unwrap();
    let de_l_envoi = origines.origine(&ctx.compte_id, &id).await.unwrap().expect("origine émise");
    assert_eq!(de_l_envoi, du_brouillon, "l'instantané porte ce que le brouillon portait");
    let l = &de_l_envoi.lignes[0];
    assert_eq!((l.designation(), l.quantite().to_string().as_str(), l.unite()), ("Pose de carrelage", "2.5", Some("m²")));
    assert_eq!(l.prix().map(|p| p.unites()), Some(150_000));
    assert_eq!(de_l_envoi.notes.as_deref(), Some("Accès par la cour"));
}

#[tokio::test]
#[ignore]
async fn r412_negative_absent() {
    // @negative — un devis qui n'existe pas, un identifiant mal formé : rien.
    let pool = pool().await;
    let (ctx, _) = compte(&pool, None).await;
    let origines = OriginesDevisSqlx::new(pool.clone());
    assert!(origines.origine(&ctx.compte_id, &nouvel_id()).await.unwrap().is_none());
    assert!(origines.origine(&ctx.compte_id, "pas-un-uuid").await.unwrap().is_none());
}

#[tokio::test]
#[ignore]
async fn r412_edge_refaire_un_devis_envoye() {
    // @edge — refaire un devis envoyé sur la base : un nouveau brouillon, à rattacher, sans validité ;
    // rejoué, rien de plus ; l'origine garde sa version et son état.
    let pool = pool().await;
    let (ctx, client) = compte(&pool, None).await;
    let id = brouillon(&pool, &ctx, &client).await;
    envoyer(&pool, &ctx, &id, 1).await.unwrap();
    let devis = DepotDevisSqlx::new(pool.clone());
    let avant = devis.lire(&ctx.compte_id, &id).await.unwrap().unwrap();
    let origines = OriginesDevisSqlx::new(pool.clone());
    let cas = RefaireDevis { devis: &devis, origines: &origines, regle: Some(regle_du_compte()) };
    let nouveau = nouvel_id();
    let r = cas.executer(&ctx, &id, &nouveau).await.unwrap();
    assert!(r.avertissements.is_empty(), "{:?}", r.avertissements);
    let b = &r.brouillon.brouillon;
    assert_eq!(b.version, Version::initiale());
    assert!(b.donnee.a_rattacher() && b.donnee.validite().is_none());
    assert_eq!(b.donnee.lignes(), avant.brouillon.donnee.lignes());
    let rejoue = cas.executer(&ctx, &id, &nouveau).await.unwrap();
    assert_eq!(rejoue.brouillon.brouillon, r.brouillon.brouillon);
    assert_eq!(devis.lister(&ctx.compte_id).await.unwrap().len(), 2, "un seul brouillon de plus");
    let apres = devis.lire(&ctx.compte_id, &id).await.unwrap().unwrap();
    assert_eq!(apres.brouillon, avant.brouillon, "l'origine ne change pas");
    let etat = DepotEnvoiSqlx::new(pool.clone()).etat(&ctx.compte_id, &id).await.unwrap().unwrap();
    assert_ne!(etat.etat, domaine::envoi::EtatDuDevis::Brouillon);
}

#[tokio::test]
#[ignore]
async fn r412_security_autre_compte() {
    // @security — le devis d'un autre compte ne se lit pas, ni brouillon ni émis ; refaire répond
    // introuvable et n'écrit rien.
    let pool = pool().await;
    let (a, client) = compte(&pool, None).await;
    let (b, _) = compte(&pool, None).await;
    let brouillon_a = brouillon(&pool, &a, &client).await;
    let envoye_a = brouillon(&pool, &a, &client).await;
    envoyer(&pool, &a, &envoye_a, 1).await.unwrap();
    let origines = OriginesDevisSqlx::new(pool.clone());
    for id in [&brouillon_a, &envoye_a] {
        assert!(origines.origine(&b.compte_id, id).await.unwrap().is_none());
    }
    let devis = DepotDevisSqlx::new(pool.clone());
    let cas = RefaireDevis { devis: &devis, origines: &origines, regle: Some(regle_du_compte()) };
    assert!(cas.executer(&b, &envoye_a, &nouvel_id()).await.is_err());
    assert!(devis.lister(&b.compte_id).await.unwrap().is_empty(), "rien n'est écrit chez b");
}

#[tokio::test]
#[ignore]
async fn fusion_s7_refaire_un_devis_dont_le_client_est_archive() {
    // Fusion du Sprint 7 (voies A et B), croisement de 4.12 et 3.7 : le client n'est jamais repris
    // (FR-080), refaire le devis d'un client archivé n'est donc pas refusé (pas de 422
    // `client_archive`) ; le brouillon refait est « à rattacher », il ne cite pas l'archivé.
    use application::clients::{IssueRetrait, RetirerClient};
    let pool = pool().await;
    let (ctx, client) = compte(&pool, None).await;
    let id = brouillon(&pool, &ctx, &client).await;
    envoyer(&pool, &ctx, &id, 1).await.unwrap();
    let IssueRetrait::Archive(_) = RetirerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(&ctx, &client, Some(1), true).await.unwrap() else {
        panic!("client cité : archivé")
    };
    let (devis, origines) = (DepotDevisSqlx::new(pool.clone()), OriginesDevisSqlx::new(pool.clone()));
    let r = RefaireDevis { devis: &devis, origines: &origines, regle: Some(regle_du_compte()) }.executer(&ctx, &id, &nouvel_id()).await.unwrap();
    assert!(r.brouillon.brouillon.donnee.a_rattacher(), "le client archivé n'est pas repris");
    assert!(!r.brouillon.brouillon.donnee.lignes().is_empty());
}
