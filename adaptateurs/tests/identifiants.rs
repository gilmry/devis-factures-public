//! Identifiants de l'entreprise et références bancaires sur PostgreSQL réel (story 2.4) — `#[ignore]` :
//! joué par le gate `integration`, **dans les deux modes d'isolation**, login sans privilège. Aucun
//! nom d'identifiant d'un pays n'est écrit ici (FIS1) : les types sont lus du catalogue livré.
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::ecriture::RefusEcriture;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use application::identifiants::{types_du_profil, DeclarerIdentifiants, LireIdentifiants, SaisieIdentifiants};
use application::identite::Contexte;
use application::reglage::{profils_offerts, ChoisirPaysEtRegime, LireReglage, SaisieReglage};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("identifiants-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

/// Entreprise décrite, pays et premier régime du premier profil livré choisis ; rend le premier type.
async fn preparer(pool: &PgPool, ctx: &Contexte, nom: &str) -> String {
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(ctx, None, &SaisieEntreprise { nom: nom.into(), ..Default::default() })
        .await
        .unwrap();
    let p = profils_offerts(catalogue_livre(), date()).remove(0);
    let s = SaisieReglage { pays: p.code.clone(), regime: p.regimes[0].id.clone(), declarations: vec![] };
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &adaptateurs::emission::DepotDocumentsEmisSqlx::new(pool.clone()) }.executer(ctx, Some(1), &s).await.unwrap();
    types_du_profil(catalogue_livre(), &p.code, "P5", date()).remove(0).id
}

fn saisie(t: &str, v: &str, references: &str) -> SaisieIdentifiants {
    SaisieIdentifiants { identifiants: vec![(t.into(), v.into())], references_bancaires: references.into() }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — un identifiant déclaré, relu par un autre pool ; la version des identifiants monte, celles
// de l'identité et du réglage ne bougent pas
async fn declarer_et_relire() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let t = preparer(&pool, &a, "Atelier").await;
    let (d, r) = (DepotIdentifiantsSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let v = DeclarerIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&a, Some(1), &saisie(&t, " 123 456 ", "")).await.unwrap();
    assert_eq!(v.en_ligne.version.valeur(), 2);
    let autre = adaptateurs::connect_pool().await.unwrap();
    let (d2, r2) = (DepotIdentifiantsSqlx::new(autre.clone()), DepotReglagesSqlx::new(autre.clone()));
    let lu = LireIdentifiants { depot: &d2, reglages: &r2, catalogue: catalogue_livre(), date: date() }.executer(&a).await.unwrap();
    assert_eq!(lu.en_ligne.donnee.identifiants()[0].valeur(), "123 456");
    assert_eq!(LireEntreprise { depot: &DepotEntreprisesSqlx::new(autre.clone()) }.executer(&a).await.unwrap().version.valeur(), 1, "identité intacte");
    assert_eq!(LireReglage { depot: &r2 }.executer(&a).await.unwrap().version.valeur(), 2, "réglage intact");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — version périmée : refus avec la version en ligne, rien n'est écrit ; aucune entreprise :
// introuvable ; deux fois le même type pour un porteur : la base le refuse aussi
async fn perimee_absente_et_doublon() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let t = preparer(&pool, &a, "Atelier").await;
    let (d, r) = (DepotIdentifiantsSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let cas = DeclarerIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() };
    cas.executer(&a, Some(1), &saisie(&t, "1", "")).await.unwrap();
    match cas.executer(&a, Some(1), &saisie(&t, "2", "")).await {
        Err(RefusEcriture::Conflit(v)) => assert_eq!((v.version.valeur(), v.donnee.identifiants()[0].valeur()), (2, "1")),
        autre => panic!("conflit attendu : {autre:?}"),
    }
    let vide = compte(&pool).await;
    assert_eq!(LireIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&vide).await.unwrap_err(), ErreurApplication::Introuvable);
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let doublon = sqlx::query("INSERT INTO identifiant_legal (compte_id, client_id, type_identifiant, valeur, rang) VALUES ($1::uuid, NULL, $2, 'x', 9)")
        .bind(&a.compte_id)
        .bind(&t)
        .execute(&mut *tx)
        .await;
    assert!(doublon.is_err(), "un type déclaré deux fois pour l'entreprise");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — remplacer par une liste vide efface les identifiants ; deux écritures concurrentes depuis la
// même version : une seule passe
async fn vider_et_concurrence() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let t = preparer(&pool, &a, "Atelier").await;
    let (d, r) = (DepotIdentifiantsSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let cas = DeclarerIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() };
    cas.executer(&a, Some(1), &saisie(&t, "1", "")).await.unwrap();
    let v = cas.executer(&a, Some(2), &SaisieIdentifiants::default()).await.unwrap();
    assert!(v.en_ligne.donnee.identifiants().is_empty());
    let (sx, sy) = (saisie(&t, "x", ""), saisie(&t, "y", ""));
    let (x, y) = tokio::join!(cas.executer(&a, Some(3), &sx), cas.executer(&a, Some(3), &sy));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|o| **o).count(), 1, "une seule écriture passe");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — `identifiant_legal` sous politique (PRO1) : relue sans clause depuis la transaction de B,
// aucune ligne de A ; les identifiants de A ne sont jamais lus ni écrits par B
async fn cloisonnement() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let t = preparer(&pool, &a, "Atelier A").await;
    preparer(&pool, &b, "Atelier B").await;
    let (d, r) = (DepotIdentifiantsSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let cas = DeclarerIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() };
    cas.executer(&a, Some(1), &saisie(&t, "valeur de A", "")).await.unwrap();
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM identifiant_legal").fetch_one(&mut *tx).await.unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(vus, 0, "B voit une ligne d'un autre compte");
    let de_b = LireIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&b).await.unwrap();
    assert!(de_b.en_ligne.donnee.identifiants().is_empty());
    cas.executer(&b, Some(1), &saisie(&t, "valeur de B", "")).await.unwrap();
    let de_a = LireIdentifiants { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&a).await.unwrap();
    assert_eq!(de_a.en_ligne.donnee.identifiants()[0].valeur(), "valeur de A");
}

// --- Story 3.4 : identifiants et qualités d'une fiche client ---------------------------------------

async fn fiche(pool: &PgPool, ctx: &Contexte) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let s = domaine::clients::SaisieClient { nom: "Client".into(), type_client: Some(domaine::clients::TypeDeClient::Entreprise), ..Default::default() };
    application::clients::CreerClient { clients: &adaptateurs::clients::DepotClientsSqlx::new(pool.clone()) }.executer(ctx, &id, &s).await.unwrap();
    id
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// 3.4 @happy @edge @security — un identifiant et les qualités du profil sur une fiche, relus ; la
// version de la fiche (3.3) ne bouge pas ; la fiche d'un autre compte répond comme une absente ;
// `identifiant_legal` d'un client relue sans clause depuis l'autre compte : rien
async fn client_declarer_relire_cloisonner() {
    use application::identifiants::{qualites_offertes, DeclarerIdentifiantsClient, LireIdentifiantsClient, SaisieIdentifiantsClient};
    use coeur::profil::CatalogueProfils;
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    preparer(&pool, &a, "Atelier A").await;
    let f = fiche(&pool, &a).await;
    let code = profils_offerts(catalogue_livre(), date()).remove(0).code;
    let p = catalogue_livre().profil(&code).unwrap();
    let t = application::identifiants::types_client(p, domaine::clients::TypeDeClient::Entreprise, date()).remove(0).id;
    let qualites: Vec<String> = qualites_offertes(p, date()).into_iter().map(|q| q.id).collect();
    let (d, r) = (DepotIdentifiantsSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() };
    let s = SaisieIdentifiantsClient { identifiants: vec![(t.clone(), "valeur du client".into())], qualites: qualites.clone() };
    assert_eq!(cas.executer(&a, &f, Some(1), &s).await.unwrap().en_ligne.version.valeur(), 2);
    let lu = LireIdentifiantsClient { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&a, &f).await.unwrap();
    assert_eq!((lu.en_ligne.donnee.identifiants()[0].valeur(), lu.en_ligne.donnee.qualites()), ("valeur du client", qualites.as_slice()));
    let fiche_a = application::clients::LireClient { clients: &adaptateurs::clients::DepotClientsSqlx::new(pool.clone()) }.executer(&a, &f).await.unwrap();
    assert_eq!(fiche_a.fiche.version.valeur(), 1, "la version de la fiche ne bouge pas");
    assert_eq!(LireIdentifiantsClient { depot: &d, reglages: &r, catalogue: catalogue_livre(), date: date() }.executer(&b, &f).await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(cas.executer(&b, &f, Some(2), &SaisieIdentifiantsClient::default()).await.unwrap_err(), RefusEcriture::Autre(ErreurApplication::Introuvable));
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM identifiant_legal WHERE client_id IS NOT NULL").fetch_one(&mut *tx).await.unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(vus, 0);
    // @negative — version périmée : la version en ligne, rien n'est écrit.
    match cas.executer(&a, &f, Some(1), &SaisieIdentifiantsClient::default()).await {
        Err(RefusEcriture::Conflit(v)) => assert_eq!(v.donnee.identifiants().len(), 1),
        autre => panic!("conflit attendu : {autre:?}"),
    }
}
