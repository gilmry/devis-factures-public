//! Mot de passe oublié et changement du mot de passe sur PostgreSQL réel (story 1.3) — `#[ignore]` :
//! joué par le gate `integration`, dans les deux modes d'isolation, login sans privilège. Adresses
//! uniques : les tests partagent la base.
use adaptateurs::compte::{DepotComptesSqlx, SessionsSqlx};
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::jetons::{empreinte, LiensSqlx};
use adaptateurs::mot_de_passe::OublisSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use application::identite::{ContexteDeSession, NouveauMotDePasseParLien, SeConnecter};
use application::mot_de_passe::{ChangerMotDePasse, MotDePasseOublie};
use application::ErreurApplication;
use domaine::identite::{Adresse, DepotComptes, Hacheur};
use sqlx::PgPool;

const MDP: &str = "un mot de passe assez long";
const NOUVEAU: &str = "un nouveau mot de passe";
const BASE: &str = "https://devis.exemple.invalid";
const T: i64 = 1_950_000_000;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

/// Un compte actif neuf (adresse unique).
async fn compte(pool: &PgPool, h: &HacheurArgon2) -> (String, String) {
    let adresse = format!("oubli-{}@exemple.invalid", uuid::Uuid::new_v4());
    let id = DepotComptesSqlx::new(pool.clone())
        .creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), &h.hacher(MDP).await.unwrap(), T)
        .await
        .unwrap();
    (id, adresse)
}

/// Les liens des messages « nouveau mot de passe » d'un compte, lus dans la transaction de son
/// propriétaire, du plus ancien au plus récent.
async fn liens(pool: &PgPool, compte: &str) -> Vec<String> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    let corps: Vec<String> = sqlx::query_scalar(
        "SELECT corps FROM courriel_sortant WHERE compte_id = $1::uuid AND sorte = 'nouveau_mot_de_passe' ORDER BY depose_le, id",
    )
    .bind(compte)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    corps.iter().map(|c| c.split('#').nth(1).expect("lien dans le corps")[..64].to_string()).collect()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — demande : lien et message dans la même écriture ; lien suivi : nouveau mot de passe,
// l'ancien ne vaut plus, connexion avec le nouveau
async fn demander_puis_choisir() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let oublis = OublisSqlx::new(pool.clone());
    let issue = MotDePasseOublie { oublis: &oublis, base: Some(BASE) }.executer(&adresse.to_uppercase(), T).await.unwrap();
    assert!(issue.is_some());
    let l = liens(&pool, &id).await;
    assert_eq!(l.len(), 1);
    let (comptes, liens_, sessions) = (DepotComptesSqlx::new(pool.clone()), LiensSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()));
    NouveauMotDePasseParLien { comptes: &comptes, liens: &liens_, hacheur: &h }.executer(&l[0], NOUVEAU, T + 60).await.unwrap();
    let c = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h };
    assert_eq!(c.executer(&adresse, MDP, T + 61).await, Err(ErreurApplication::NonIdentifie), "l'ancien ne vaut plus");
    assert!(c.executer(&adresse, NOUVEAU, T + 62).await.is_ok());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — adresse sans compte, compte en attente : aucun message ; mot de passe actuel faux :
// refus, rien ne change
async fn sans_compte_actif_et_actuel_faux() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let oublis = OublisSqlx::new(pool.clone());
    let personne = format!("personne-{}@exemple.invalid", uuid::Uuid::new_v4());
    assert_eq!(MotDePasseOublie { oublis: &oublis, base: Some(BASE) }.executer(&personne, T).await, Ok(None));
    let attente = format!("attente-{}@exemple.invalid", uuid::Uuid::new_v4());
    let i = adaptateurs::inscription::InscriptionsSqlx::new(pool.clone());
    application::inscription::DemanderInscription { inscriptions: &i, base: Some(BASE) }.executer(&attente, T).await.unwrap();
    assert_eq!(MotDePasseOublie { oublis: &oublis, base: Some(BASE) }.executer(&attente, T + 1000).await, Ok(None));
    let id_attente: String = sqlx::query_scalar("SELECT id::text FROM compte WHERE adresse = $1").bind(&attente).fetch_one(&pool).await.unwrap();
    assert!(liens(&pool, &id_attente).await.is_empty(), "un compte en attente ne reçoit aucun lien");
    let (id, adresse) = compte(&pool, &h).await;
    let (comptes, sessions) = (DepotComptesSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()));
    let (_, s) = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&adresse, MDP, T).await.unwrap();
    let ctx = ContexteDeSession { comptes: &comptes, sessions: &sessions }.executer(&s, T).await.unwrap();
    let changer = ChangerMotDePasse { comptes: &comptes, changements: &comptes, hacheur: &h };
    assert!(matches!(changer.executer(&ctx, "pas le bon", NOUVEAU, T).await, Err(ErreurApplication::Validation(_))));
    assert_eq!(comptes.par_id(&id).await.unwrap().unwrap().echecs, 1, "l'essai compte comme un échec");
    assert!(SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&adresse, MDP, T + 1).await.is_ok(), "rien n'a changé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux demandes de suite : la seconde, trop proche, est freinée ; après 15 minutes, seule
// la dernière vaut ; lien après une heure ; lien utilisé deux fois ; compte verrouillé : le lien part
// et lève le verrou ; deux demandes au même instant : un seul message
async fn bords() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let oublis = OublisSqlx::new(pool.clone());
    let oubli = MotDePasseOublie { oublis: &oublis, base: Some(BASE) };
    let (comptes, liens_) = (DepotComptesSqlx::new(pool.clone()), LiensSqlx::new(pool.clone()));
    let choisir = NouveauMotDePasseParLien { comptes: &comptes, liens: &liens_, hacheur: &h };
    assert!(oubli.executer(&adresse, T).await.unwrap().is_some());
    assert!(oubli.executer(&adresse, T + 60).await.unwrap().is_none(), "freinée");
    assert!(oubli.executer(&adresse, T + 15 * 60).await.unwrap().is_some());
    let l = liens(&pool, &id).await;
    assert_eq!(l.len(), 2);
    assert_eq!(choisir.executer(&l[0], NOUVEAU, T + 16 * 60).await, Err(ErreurApplication::Introuvable), "le premier ne vaut plus");
    assert_eq!(choisir.executer(&l[1], NOUVEAU, T + 15 * 60 + 3601).await, Err(ErreurApplication::Introuvable), "après une heure");
    for _ in 0..5 {
        comptes.noter_echec(&id, T + 30 * 60).await.unwrap();
    }
    assert!(comptes.par_id(&id).await.unwrap().unwrap().est_verrouille(T + 30 * 60));
    assert!(oubli.executer(&adresse, T + 30 * 60).await.unwrap().is_some(), "compte verrouillé : le lien part");
    let dernier = liens(&pool, &id).await.pop().unwrap();
    choisir.executer(&dernier, NOUVEAU, T + 31 * 60).await.unwrap();
    assert_eq!(choisir.executer(&dernier, MDP, T + 31 * 60 + 1).await, Err(ErreurApplication::Introuvable), "une seule fois");
    assert!(!comptes.par_id(&id).await.unwrap().unwrap().est_verrouille(T + 31 * 60), "verrou levé");
    let (id2, adresse2) = compte(&pool, &h).await;
    let (a, b) = tokio::join!(oubli.executer(&adresse2, T), oubli.executer(&adresse2, T));
    assert_eq!([a.unwrap().is_some(), b.unwrap().is_some()].iter().filter(|x| **x).count(), 1, "un seul message");
    assert_eq!(liens(&pool, &id2).await.len(), 1);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — le lien n'est gardé que par son empreinte ; demandes répétées freinées, comptées en
// base (cinq par 24 heures) ; changer depuis « Mon compte » : les autres sessions sont fermées, celle
// du changement reste ; un autre compte n'est pas touché
async fn securite() {
    let pool = pool().await;
    let h = HacheurArgon2::new();
    let (id, adresse) = compte(&pool, &h).await;
    let oublis = OublisSqlx::new(pool.clone());
    let oubli = MotDePasseOublie { oublis: &oublis, base: Some(BASE) };
    for i in 0..10 {
        let _ = oubli.executer(&adresse, T + i * 16 * 60).await.unwrap();
    }
    let l = liens(&pool, &id).await;
    assert_eq!(l.len(), 5, "cinq par 24 heures, comptés en base");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE empreinte = $1").bind(&l[4]).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "le secret du lien n'est pas en base");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE empreinte = $1").bind(empreinte(&l[4])).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1, "son empreinte l'est, et seul le dernier lien reste");
    let (autre, adresse_autre) = compte(&pool, &h).await;
    let (comptes, sessions) = (DepotComptesSqlx::new(pool.clone()), SessionsSqlx::new(pool.clone()));
    let c = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h };
    let (_, ici) = c.executer(&adresse, MDP, T).await.unwrap();
    let (_, ailleurs) = c.executer(&adresse, MDP, T).await.unwrap();
    let (_, de_l_autre) = c.executer(&adresse_autre, MDP, T).await.unwrap();
    let lire = ContexteDeSession { comptes: &comptes, sessions: &sessions };
    let ctx = lire.executer(&ici, T + 1).await.unwrap();
    ChangerMotDePasse { comptes: &comptes, changements: &comptes, hacheur: &h }.executer(&ctx, MDP, NOUVEAU, T + 2).await.unwrap();
    assert!(lire.executer(&ici, T + 3).await.is_ok(), "la session du changement reste ouverte");
    assert_eq!(lire.executer(&ailleurs, T + 3).await, Err(ErreurApplication::NonIdentifie), "l'autre session est fermée");
    assert!(lire.executer(&de_l_autre, T + 3).await.is_ok(), "un autre compte n'est pas touché");
    assert!(c.executer(&adresse, NOUVEAU, T + 4).await.is_ok() && c.executer(&adresse_autre, MDP, T + 4).await.is_ok());
    let mdp: String = sqlx::query_scalar("SELECT empreinte_mot_de_passe FROM compte WHERE id = $1::uuid").bind(&autre).fetch_one(&pool).await.unwrap();
    assert!(h.verifier(MDP, Some(&mdp)).await, "l'empreinte de l'autre compte est intacte");
}
