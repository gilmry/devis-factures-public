//! Inscription sur PostgreSQL réel (story 1.1) — `#[ignore]` : joué par le gate `integration`, dans
//! les deux modes d'isolation, login sans privilège. Adresses uniques : les tests partagent la base.
use adaptateurs::compte::{DepotComptesSqlx, SessionsSqlx};
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::inscription::InscriptionsSqlx;
use adaptateurs::jetons::empreinte;
use adaptateurs::proprietaire::transaction_proprietaire;
use application::identite::SeConnecter;
use application::inscription::{ConfirmerAdresse, DemanderInscription, EffacerComptesEnAttente};
use domaine::identite::{Adresse, DepotComptes, EtatCompte, Hacheur};
use domaine::inscription::{Inscriptions, IssueDemande, JOUR_S};
use sqlx::PgPool;

const MDP: &str = "un mot de passe assez long";
const BASE: &str = "https://devis.exemple.invalid";
/// Un instant à part pour chaque test (les comptes en attente de l'un ne doivent pas être échus pour
/// l'effacement d'un autre) : les tests jouent un à la fois.
const T: i64 = 1_900_000_000;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn adresse() -> String {
    format!("inscription-{}@exemple.invalid", uuid::Uuid::new_v4())
}

async fn compte_de(pool: &PgPool, a: &str) -> Option<(String, String, Option<String>)> {
    sqlx::query_as("SELECT id::text, etat, empreinte_mot_de_passe FROM compte WHERE adresse = $1").bind(a).fetch_optional(pool).await.unwrap()
}

/// Les messages d'un compte (sorte, corps), lus dans la transaction de son propriétaire.
async fn messages(pool: &PgPool, compte: &str) -> Vec<(String, Option<String>)> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    sqlx::query_as("SELECT sorte, corps FROM courriel_sortant WHERE compte_id = $1::uuid ORDER BY depose_le, id")
        .bind(compte)
        .fetch_all(&mut *tx)
        .await
        .unwrap()
}

fn lien(corps: &str) -> String {
    corps.split('#').nth(1).expect("lien dans le corps")[..64].to_string()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — demande : compte en attente, lien et message dans la même écriture ; lien suivi : compte
// actif avec son mot de passe, session ouverte, connexion possible
async fn demander_puis_confirmer() {
    let pool = pool().await;
    let i = InscriptionsSqlx::new(pool.clone());
    let a = adresse();
    let issue = DemanderInscription { inscriptions: &i, base: Some(BASE) }.executer(&a, T).await.unwrap();
    assert!(issue.is_some(), "un message est déposé");
    let (id, etat, mdp) = compte_de(&pool, &a).await.expect("compte en attente");
    assert_eq!((etat.as_str(), mdp), ("en_attente", None), "un compte en attente ne garde que son adresse");
    let msgs = messages(&pool, &id).await;
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].0, "confirmation");
    let corps = msgs[0].1.clone().unwrap();
    assert!(corps.contains("https://devis.exemple.invalid/app/confirmer/#"));
    let h = HacheurArgon2::new();
    let sessions = SessionsSqlx::new(pool.clone());
    let (_, session) = ConfirmerAdresse { inscriptions: &i, sessions: &sessions, hacheur: &h }.executer(&lien(&corps), MDP, T + 60).await.unwrap();
    assert_eq!(session.len(), 64);
    let (_, etat, mdp) = compte_de(&pool, &a).await.unwrap();
    assert_eq!(etat, "actif");
    assert!(mdp.unwrap().starts_with("$argon2id$"));
    let comptes = DepotComptesSqlx::new(pool.clone());
    assert!(SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&a, MDP, T + 61).await.is_ok());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — lien inconnu, mal formé, périmé, déjà utilisé : rien n'est activé ; un compte en
// attente ne se connecte pas
async fn liens_refuses() {
    let pool = pool().await;
    let i = InscriptionsSqlx::new(pool.clone());
    let a = adresse();
    i.demander(&Adresse::new(&a).unwrap(), BASE, T, T + JOUR_S).await.unwrap();
    let (id, ..) = compte_de(&pool, &a).await.unwrap();
    let secret = lien(&messages(&pool, &id).await[0].1.clone().unwrap());
    for s in ["0".repeat(64), "pas-un-jeton".to_string(), secret.to_uppercase()] {
        assert_eq!(i.activer(&s, "$argon2id$x", T + 1).await.unwrap(), None, "{s}");
    }
    assert_eq!(i.activer(&secret, "$argon2id$x", T + JOUR_S).await.unwrap(), None, "périmé");
    let h = HacheurArgon2::new();
    let comptes = DepotComptesSqlx::new(pool.clone());
    let sessions = SessionsSqlx::new(pool.clone());
    assert!(SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: &h }.executer(&a, MDP, T + 2).await.is_err(), "en attente : rien n'est accessible");
    assert!(i.activer(&secret, &h.hacher(MDP).await.unwrap(), T + 3).await.unwrap().is_some());
    assert_eq!(i.activer(&secret, "$argon2id$x", T + 4).await.unwrap(), None, "déjà utilisé");
    assert_eq!(compte_de(&pool, &a).await.unwrap().1, "actif");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux demandes au même instant : un seul compte en attente, un seul message ; lien ouvert
// deux fois au même instant : une seule activation ; lien échu : la demande suivante repart d'un
// compte neuf ; la tâche efface les comptes en attente échus, leurs messages avec eux
async fn concurrence_et_echeance() {
    let pool = pool().await;
    let i = InscriptionsSqlx::new(pool.clone());
    let a = adresse();
    let ad = Adresse::new(&a).unwrap();
    let (x, y) = tokio::join!(i.demander(&ad, BASE, T, T + JOUR_S), i.demander(&ad, BASE, T, T + JOUR_S));
    let deposes = [x.unwrap(), y.unwrap()].iter().filter(|r| matches!(r, IssueDemande::Deposee(_))).count();
    assert_eq!(deposes, 1, "un seul message pour deux demandes simultanées");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM compte WHERE adresse = $1").bind(&a).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1, "un seul compte en attente");
    let (id, ..) = compte_de(&pool, &a).await.unwrap();
    let secret = lien(&messages(&pool, &id).await[0].1.clone().unwrap());
    let (p, q) = tokio::join!(i.activer(&secret, "$argon2id$p", T + 1), i.activer(&secret, "$argon2id$q", T + 1));
    assert_eq!([p.unwrap().is_some(), q.unwrap().is_some()].iter().filter(|v| **v).count(), 1, "une seule activation");

    // Une autre adresse, jamais confirmée : à l'échéance de son lien, la demande suivante repart d'un compte neuf.
    let b = adresse();
    let bd = Adresse::new(&b).unwrap();
    i.demander(&bd, BASE, T, T + JOUR_S).await.unwrap();
    let (ancien, ..) = compte_de(&pool, &b).await.unwrap();
    assert!(matches!(i.demander(&bd, BASE, T + JOUR_S + 1, T + 2 * JOUR_S).await.unwrap(), IssueDemande::Deposee(_)));
    let (neuf, ..) = compte_de(&pool, &b).await.unwrap();
    assert_ne!(ancien, neuf, "compte en attente échu effacé, un neuf posé");
    assert_eq!(messages(&pool, &neuf).await.len(), 1, "les messages de l'ancien sont partis avec lui");

    // La tâche : un compte en attente échu est effacé ; un compte actif, ou en attente encore valable, reste.
    let c = adresse();
    i.demander(&Adresse::new(&c).unwrap(), BASE, T + JOUR_S + 1, T + 2 * JOUR_S + 1).await.unwrap();
    let effacer = EffacerComptesEnAttente { inscriptions: &i };
    effacer.executer(T + 2 * JOUR_S).await.unwrap();
    assert!(compte_de(&pool, &c).await.is_some(), "lien encore valable : gardé");
    assert!(effacer.executer(T + 3 * JOUR_S).await.unwrap() >= 2);
    assert!(compte_de(&pool, &b).await.is_none() && compte_de(&pool, &c).await.is_none(), "comptes en attente échus effacés");
    assert_eq!(compte_de(&pool, &a).await.unwrap().1, "actif", "le compte actif reste");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — adresse qui a un compte : aucun second compte, un message sans lien qui le dit ; un
// seul message par période, compté en base (le sixième en 24 heures ne part pas) ; seule l'empreinte
// du lien est gardée
async fn compte_existant_et_garde_fou() {
    let pool = pool().await;
    let i = InscriptionsSqlx::new(pool.clone());
    let comptes = DepotComptesSqlx::new(pool.clone());
    let a = adresse();
    let ad = Adresse::new(&a).unwrap();
    let id = comptes.creer_actif_pour_essai(&ad, "$argon2id$essai", T).await.unwrap();
    assert!(matches!(i.demander(&ad, BASE, T, T + JOUR_S).await.unwrap(), IssueDemande::Deposee(_)));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM compte WHERE adresse = $1").bind(&a).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1, "aucun second compte");
    assert_eq!(comptes.par_id(&id).await.unwrap().unwrap().etat, EtatCompte::Actif);
    let msgs = messages(&pool, &id).await;
    assert_eq!(msgs[0].0, "compte_existant");
    assert!(!msgs[0].1.clone().unwrap().contains('#'), "aucun lien dans ce message");
    let liens: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE compte_id = $1::uuid").bind(&id).fetch_one(&pool).await.unwrap();
    assert_eq!(liens, 0, "aucun lien créé pour un compte existant");

    // Garde-fou : une demande immédiate est freinée ; puis, espacées de 15 minutes, quatre de plus
    // partent (cinq en tout), la sixième en 24 heures non.
    assert_eq!(i.demander(&ad, BASE, T + 1, T + JOUR_S).await.unwrap(), IssueDemande::Freinee);
    for k in 1..=4 {
        assert!(matches!(i.demander(&ad, BASE, T + k * 900, T + JOUR_S).await.unwrap(), IssueDemande::Deposee(_)), "{k}");
    }
    assert_eq!(i.demander(&ad, BASE, T + 5 * 900, T + JOUR_S).await.unwrap(), IssueDemande::Freinee, "sixième en 24 heures");
    assert_eq!(messages(&pool, &id).await.len(), 5);

    // Seule l'empreinte du lien de confirmation est en base.
    let b = adresse();
    i.demander(&Adresse::new(&b).unwrap(), BASE, T, T + JOUR_S).await.unwrap();
    let (idb, ..) = compte_de(&pool, &b).await.unwrap();
    let secret = lien(&messages(&pool, &idb).await[0].1.clone().unwrap());
    let clair: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE empreinte = $1").bind(&secret).fetch_one(&pool).await.unwrap();
    let hache: i64 = sqlx::query_scalar("SELECT count(*) FROM jeton_lien WHERE empreinte = $1").bind(empreinte(&secret)).fetch_one(&pool).await.unwrap();
    assert_eq!((clair, hache), (0, 1));
}
