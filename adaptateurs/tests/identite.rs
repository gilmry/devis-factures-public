//! Identité sur PostgreSQL réel (S0.8) — `#[ignore]` : joué par le gate `integration`
//! (`cargo test -p adaptateurs --test identite -- --ignored`), login sans privilège.
use adaptateurs::compte::{DepotComptesSqlx, SessionsSqlx};
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::jetons::{empreinte, LiensSqlx};
use application::identite::{ContexteDeSession, EmettreLien, NouveauMotDePasseParLien, SeConnecter, SeDeconnecter};
use application::ErreurApplication;
use domaine::identite::{Adresse, DepotComptes, Hacheur, LiensUniques, UsageLien};
use sqlx::PgPool;

const MDP: &str = "un mot de passe assez long";
const T: i64 = 1_800_000_000;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

/// Un compte actif neuf (adresse unique : les tests partagent la base).
async fn compte(pool: &PgPool, h: &HacheurArgon2) -> (String, String) {
    let adresse = format!("essai-{}@exemple.invalid", uuid::Uuid::new_v4());
    let id = DepotComptesSqlx::new(pool.clone())
        .creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), &h.hacher(MDP).await.unwrap(), T)
        .await
        .unwrap();
    (id, adresse)
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — ouvrir, lire, fermer une session ; lien créé puis consommé, une seule fois
async fn session_et_lien() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let (comptes, sessions, liens) = (DepotComptesSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()), LiensSqlx::new(pool.clone()));
    let (_, secret) = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&adresse, MDP, T).await.unwrap();
    let ctx = ContexteDeSession { comptes: &comptes, sessions: &sessions }.executer(&secret, T + 1).await.unwrap();
    assert_eq!(ctx.compte_id, id);
    SeDeconnecter { sessions: &sessions }.executer(&ctx, T + 2).await.unwrap();
    assert_eq!(ContexteDeSession { comptes: &comptes, sessions: &sessions }.executer(&secret, T + 3).await, Err(ErreurApplication::NonIdentifie));
    let lien = EmettreLien { liens: &liens }.executer(&id, UsageLien::NouveauMotDePasse, T).await.unwrap();
    assert_eq!(liens.consommer(&lien, UsageLien::NouveauMotDePasse, T + 1).await.unwrap(), Some(id.clone()));
    assert_eq!(liens.consommer(&lien, UsageLien::NouveauMotDePasse, T + 2).await.unwrap(), None, "une seule fois");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — mauvais mot de passe, adresse inconnue ; lien inconnu, échu, déjà utilisé, d'un autre usage
async fn refus() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let (comptes, sessions, liens) = (DepotComptesSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()), LiensSqlx::new(pool.clone()));
    let c = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h };
    assert_eq!(c.executer(&adresse, "mauvais mot de passe", T).await, Err(ErreurApplication::NonIdentifie));
    assert_eq!(c.executer("inconnue@exemple.invalid", MDP, T).await, Err(ErreurApplication::NonIdentifie));
    let choisir = NouveauMotDePasseParLien { comptes: &comptes, liens: &liens, hacheur: &h };
    let lien = EmettreLien { liens: &liens }.executer(&id, UsageLien::NouveauMotDePasse, T).await.unwrap();
    assert_eq!(choisir.executer(&"0".repeat(64), MDP, T).await, Err(ErreurApplication::Introuvable));
    assert_eq!(choisir.executer(&lien, MDP, T + 3601).await, Err(ErreurApplication::Introuvable), "échu");
    let confirmation = EmettreLien { liens: &liens }.executer(&id, UsageLien::Confirmation, T).await.unwrap();
    assert_eq!(choisir.executer(&confirmation, MDP, T).await, Err(ErreurApplication::Introuvable), "autre usage");
    choisir.executer(&lien, MDP, T + 5).await.unwrap();
    assert_eq!(choisir.executer(&lien, MDP, T + 6).await, Err(ErreurApplication::Introuvable), "déjà utilisé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux connexions au même instant au bord du verrou : les deux échecs comptent ; arrêt et
// redémarrage (nouveau pool) : sessions et verrous intacts ; deux consommations simultanées d'un lien
async fn concurrence_et_redemarrage() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let comptes = DepotComptesSqlx::new(pool.clone());
    let sessions = SessionsSqlx::new(pool.clone());
    let (_, secret) = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&adresse, MDP, T).await.unwrap();
    for _ in 0..3 {
        comptes.noter_echec(&id, T).await.unwrap();
    }
    let (a, b) = tokio::join!(comptes.noter_echec(&id, T), comptes.noter_echec(&id, T));
    a.unwrap();
    b.unwrap();
    let c = comptes.par_id(&id).await.unwrap().unwrap();
    assert_eq!(c.echecs, 5, "deux échecs simultanés comptent pour deux");
    assert!(c.est_verrouille(T));
    let liens = LiensSqlx::new(pool.clone());
    let lien = liens.creer(&id, UsageLien::Confirmation, T, T + 100).await.unwrap();
    let (x, y) = tokio::join!(liens.consommer(&lien, UsageLien::Confirmation, T + 1), liens.consommer(&lien, UsageLien::Confirmation, T + 1));
    assert_eq!([x.unwrap().is_some(), y.unwrap().is_some()].iter().filter(|v| **v).count(), 1, "une seule consommation passe");
    pool.close().await;
    // Redémarrage : un pool neuf, comme un programme relancé.
    let pool2 = adaptateurs::connect_pool().await.unwrap();
    let comptes2 = DepotComptesSqlx::new(pool2.clone());
    let sessions2 = SessionsSqlx::new(pool2.clone());
    assert!(comptes2.par_id(&id).await.unwrap().unwrap().est_verrouille(T + 1), "verrou intact");
    assert!(ContexteDeSession { comptes: &comptes2, sessions: &sessions2 }.executer(&secret, T + 2).await.is_ok(), "session intacte");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — seules les empreintes des secrets sont en base ; mot de passe en Argon2id
async fn empreintes_seules() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let (comptes, sessions, liens) = (DepotComptesSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()), LiensSqlx::new(pool.clone()));
    let (_, secret) = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&adresse, MDP, T).await.unwrap();
    let lien = liens.creer(&id, UsageLien::NouveauMotDePasse, T, T + 100).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM session WHERE empreinte = $1").bind(&secret).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "le secret de session n'est pas en base");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM session WHERE empreinte = $1").bind(empreinte(&secret)).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1, "son empreinte l'est");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE empreinte = $1").bind(&lien).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "le secret du lien n'est pas en base");
    let mdp: String = sqlx::query_scalar("SELECT empreinte_mot_de_passe FROM compte WHERE id = $1::uuid").bind(&id).fetch_one(&pool).await.unwrap();
    assert!(mdp.starts_with("$argon2id$") && !mdp.contains(MDP));
}
