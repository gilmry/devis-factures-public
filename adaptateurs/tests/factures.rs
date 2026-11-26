//! Brouillons de facture sur PostgreSQL réel (story 6.2) — `#[ignore]` : joué par le gate
//! `integration`, dans les deux modes d'isolation. Mêmes cas d'usage que le brouillon de devis, sur
//! le dépôt des factures (`DepotDevisSqlx::factures`) : on éprouve ce qui est propre à la facture
//! (tables, échéance, clé `RESTRICT` vers le client, client cité archivé au retrait) et le
//! cloisonnement (1.4, PRO1). Comptes neufs à chaque test : les tests partagent la base.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::proprietaire::{pro1, transaction_proprietaire};
use application::clients::{CreerClient, IssueRetrait, RetirerClient};
use application::devis::{CreerBrouillon, LireBrouillon, ListerBrouillons, ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::factures::pour_une_facture;
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LecturesDevis, SaisieBrouillon, SaisieLigne};
use domaine::ecriture::DepotVersionne;
use domaine::factures::MESSAGE_ECHEANCE;
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("facture-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

async fn client(pool: &PgPool, ctx: &Contexte, nom: &str) -> String {
    let id = nouvel_id();
    let fiche = SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() };
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(ctx, &id, &fiche).await.unwrap();
    id
}

fn ligne(d: &str, q: &str) -> SaisieLigne {
    SaisieLigne { designation: d.into(), quantite: q.into(), ..Default::default() }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — préparé, relu, modifié, listé, supprimé : les règles du brouillon de devis, sur les tables
// de la facture ; l'échéance est gardée et relue ; rien n'apparaît parmi les devis
async fn preparer_modifier_supprimer() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let c = client(&pool, &a, "Atelier du Fleuve").await;
    let f = DepotDevisSqlx::factures(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let s = SaisieBrouillon { client: Some(c.clone()), lignes: vec![ligne("Pose", "2"), ligne("Fourniture", "1")], validite: Some("2026-12-31".into()), ..Default::default() };
    let x = nouvel_id();
    let cree = CreerBrouillon { devis: &f, clients: &clients, regle: None }.executer(&a, &x, &s).await.unwrap();
    let lu = LireBrouillon { devis: &f }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.brouillon.donnee, cree.brouillon.donnee);
    assert_eq!(lu.brouillon.donnee.validite().map(|e| e.to_string()).as_deref(), Some("2026-12-31"), "échéance gardée");
    let m = SaisieBrouillon { lignes: vec![ligne("Fourniture", "1")], ..s.clone() };
    let modifie = ModifierBrouillon { devis: &f, clients: &clients, regle: None }.executer(&a, &x, Some(1), &m).await.unwrap();
    assert_eq!(modifie.brouillon.version.valeur(), 2);
    assert_eq!(ListerBrouillons { devis: &f }.executer(&a).await.unwrap().len(), 1);
    assert!(DepotDevisSqlx::new(pool.clone()).lister(&a.compte_id).await.unwrap().is_empty(), "un brouillon de facture n'est pas un devis");
    SupprimerBrouillon { devis: &f }.executer(&a, &x, Some(2)).await.unwrap();
    assert_eq!(LireBrouillon { devis: &f }.executer(&a, &x).await, Err(ErreurApplication::Introuvable));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — mêmes refus que 4.1 (quantité nulle, désignation vide) ; échéance mal formée, dite
// avec ses mots ; rien n'est écrit
async fn refus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let f = DepotDevisSqlx::factures(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let creer = CreerBrouillon { devis: &f, clients: &clients, regle: None };
    let r = creer.executer(&a, &nouvel_id(), &SaisieBrouillon { lignes: vec![ligne("", "0")], ..Default::default() }).await;
    assert!(matches!(r, Err(RefusEcriture::Autre(ErreurApplication::Validation(ref v))) if v.len() == 2), "{r:?}");
    let r = creer.executer(&a, &nouvel_id(), &SaisieBrouillon { validite: Some("2026-02-30".into()), ..Default::default() }).await.map_err(pour_une_facture);
    assert_eq!(r, Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_ECHEANCE.into()]))));
    assert!(f.lister(&a.compte_id).await.unwrap().is_empty());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — échéance antérieure au jour : gardée (l'avertissement est à l'écran) ; sans client :
// permis, « à rattacher »
async fn echeance_passee_et_sans_client() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let f = DepotDevisSqlx::factures(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let x = nouvel_id();
    let b = CreerBrouillon { devis: &f, clients: &clients, regle: None }
        .executer(&a, &x, &SaisieBrouillon { validite: Some("2020-01-31".into()), ..Default::default() })
        .await
        .unwrap();
    assert!(b.brouillon.donnee.a_rattacher());
    let jour = coeur::commun::DateCalendaire::analyser("2026-11-20").unwrap();
    assert!(domaine::factures::echeance_passee(&b.brouillon.donnee, jour));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — brouillon de B introuvable pour A ; client de B refusé par le service et par la base ;
// client archivé refusé (`client_archive`) ; un client cité par un brouillon de facture s'archive au
// retrait, et sa suppression directe est refusée par la base (RESTRICT) ; rien n'est lisible sans le
// compte posé ; PRO1 vert pour les deux tables
async fn cloisonnement_et_client_cite() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let f = DepotDevisSqlx::factures(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let creer = CreerBrouillon { devis: &f, clients: &clients, regle: None };
    let c_b = client(&pool, &b, "Client de B").await;
    let x = nouvel_id();
    creer.executer(&b, &x, &SaisieBrouillon { client: Some(c_b.clone()), lignes: vec![ligne("Pose", "1")], ..Default::default() }).await.unwrap();
    assert_eq!(LireBrouillon { devis: &f }.executer(&a, &x).await, Err(ErreurApplication::Introuvable));
    assert!(f.lister(&a.compte_id).await.unwrap().is_empty());
    let r = creer.executer(&a, &nouvel_id(), &SaisieBrouillon { client: Some(c_b.clone()), ..Default::default() }).await;
    assert_eq!(r, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)), "refusé par le service");
    let par_la_base = BrouillonDeDevis::relu(Some(c_b.clone()), vec![], None, None, None);
    assert!(f.inserer_si_absente(&a.compte_id, &nouvel_id(), &par_la_base).await.is_err(), "refusé par la base (clé composée)");

    // Le client cité par le brouillon de facture de B : suppression directe refusée par la base.
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let direct = sqlx::query("DELETE FROM client WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&b.compte_id).bind(&c_b).execute(&mut *tx).await;
    assert!(direct.is_err(), "RESTRICT : un client cité ne se supprime pas");
    drop(tx);
    // Retiré par le service : archivé, pas supprimé ; puis refusé à un nouveau brouillon.
    let issue = RetirerClient { clients: &clients }.executer(&b, &c_b, Some(1), true).await;
    assert!(matches!(issue, Ok(IssueRetrait::Archive(_))), "{issue:?}");
    let r = creer.executer(&b, &nouvel_id(), &SaisieBrouillon { client: Some(c_b.clone()), ..Default::default() }).await;
    assert!(matches!(r, Err(RefusEcriture::Autre(ErreurApplication::Refusee { code: "client_archive", .. }))), "{r:?}");

    for table in ["brouillon_facture", "ligne_brouillon_facture"] {
        let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}")).fetch_one(&pool).await.unwrap();
        assert_eq!(n, 0, "{table} : aucune ligne lisible hors de la transaction du propriétaire");
    }
    let mut conn = pool.acquire().await.unwrap();
    let manques = pro1(&mut conn).await.unwrap();
    assert!(!manques.iter().any(|m| m.starts_with("brouillon_facture ") || m.starts_with("ligne_brouillon_facture ")), "PRO1 : {manques:?}");
}
