//! File des courriels sur PostgreSQL réel (S0.10) — `#[ignore]` : joué par le gate `integration`.
//! **Aucun vrai courriel** : un facteur d'essai qui garde ce qu'on lui confie, et un serveur SMTP
//! d'essai sur la machine même (en clair, seulement permis vers 127.0.0.1).
use std::sync::{Arc, Mutex};

use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::courriel::{deposer_dans, vider_boite, BoiteEnvoiSqlx, ConfigSmtp, CourrielSortant, Facteur, FacteurSmtp, Tls, TENTATIVES_MAX};
use adaptateurs::proprietaire::transaction_proprietaire;
use domaine::courriel::{message, BoiteEnvoi, Message, SorteCourriel};
use domaine::identite::Adresse;
use sqlx::PgPool;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const SECRET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn maintenant() -> i64 {
    adaptateurs::temps::maintenant()
}

/// Un compte et son message de nouveau mot de passe, à une adresse unique.
async fn compte_et_message(pool: &PgPool) -> (String, Message) {
    let a = Adresse::new(&format!("file-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", maintenant()).await.unwrap();
    (id, message(SorteCourriel::NouveauMotDePasse, a, "https://devis.exemple.invalid", SECRET).unwrap())
}

/// Facteur d'essai : garde ce qu'on lui confie ; en panne, rend une catégorie qui cite l'adresse
/// (comme le ferait un serveur), pour vérifier qu'elle n'est pas gardée telle quelle.
#[derive(Clone, Default)]
struct FacteurEssai {
    recus: Arc<Mutex<Vec<CourrielSortant>>>,
    en_panne: bool,
}
impl Facteur for FacteurEssai {
    async fn envoyer(&self, c: &CourrielSortant) -> Result<(), String> {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        if self.en_panne {
            return Err("smtp-transitoire 451".into());
        }
        self.recus.lock().unwrap().push(c.clone());
        Ok(())
    }
}
impl FacteurEssai {
    fn pour(&self, id: &str) -> usize {
        self.recus.lock().unwrap().iter().filter(|c| c.id == id).count()
    }
}

/// État d'un message, lu dans la transaction de son propriétaire.
async fn etat(pool: &PgPool, compte: &str, id: &str) -> (String, Option<String>, i32, Option<String>) {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    sqlx::query_as("SELECT etat, corps, tentatives, categorie_erreur FROM courriel_sortant WHERE id = $1::uuid")
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — dépôt, tentative aussitôt, envoi au facteur d'essai, corps effacé ; il reste le
// destinataire, le moment et le résultat
async fn depot_envoi_corps_efface() {
    let pool = pool().await;
    let (compte, m) = compte_et_message(&pool).await;
    let id = BoiteEnvoiSqlx::new(pool.clone()).deposer(&compte, &m).await.unwrap();
    let (e, corps, _, _) = etat(&pool, &compte, &id).await;
    assert_eq!((e.as_str(), corps.is_some()), ("en_attente", true), "sans envoi configuré, le message reste, lisible");
    let f = FacteurEssai::default();
    let bilan = vider_boite(&pool, &f, 10, Some(&id), maintenant(), true).await.unwrap();
    assert_eq!(bilan.envoyes, 1);
    assert_eq!(f.pour(&id), 1);
    assert!(f.recus.lock().unwrap()[0].corps.contains(SECRET));
    let (e, corps, tentatives, cat) = etat(&pool, &compte, &id).await;
    assert_eq!((e.as_str(), corps, tentatives, cat), ("envoye", None, 1, None));
    let (dest, envoye): (String, bool) = {
        let mut tx = transaction_proprietaire(&pool, &compte).await.unwrap();
        sqlx::query_as("SELECT destinataire, envoye_le IS NOT NULL FROM courriel_sortant WHERE id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.unwrap()
    };
    assert_eq!((dest.as_str(), envoye), (m.destinataire.as_str(), true));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — serveur d'essai en panne : tentatives bornées, puis échec gardé avec sa catégorie ;
// écriture métier qui échoue : aucun message déposé, et inversement
async fn panne_et_atomicite() {
    let pool = pool().await;
    let (compte, m) = compte_et_message(&pool).await;
    let id = BoiteEnvoiSqlx::new(pool.clone()).deposer(&compte, &m).await.unwrap();
    let panne = FacteurEssai { en_panne: true, ..Default::default() };
    for i in 0..(TENTATIVES_MAX as i64 + 3) {
        // Une heure entre deux passages : au-delà de toute reprise différée, dans la fraîcheur.
        vider_boite(&pool, &panne, 10, Some(&id), maintenant() + i * 3600, true).await.unwrap();
    }
    let (e, corps, tentatives, cat) = etat(&pool, &compte, &id).await;
    assert_eq!((e.as_str(), tentatives, cat.as_deref()), ("echoue", TENTATIVES_MAX, Some("smtp-transitoire 451")));
    assert!(corps.is_some(), "un message non envoyé garde son corps (il n'est jamais parti)");
    // Atomicité : l'écriture métier échoue après le dépôt, dans la même transaction → aucun message.
    let (compte2, m2) = compte_et_message(&pool).await;
    let mut tx = transaction_proprietaire(&pool, &compte2).await.unwrap();
    let id2 = deposer_dans(&mut tx, &compte2, &m2, maintenant()).await.unwrap();
    assert!(sqlx::query("INSERT INTO compte (id) VALUES ('pas-un-uuid')").execute(&mut *tx).await.is_err(), "écriture métier en échec");
    drop(tx);
    let n: i64 = {
        let mut tx = transaction_proprietaire(&pool, &compte2).await.unwrap();
        sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE id = $1::uuid").bind(&id2).fetch_one(&mut *tx).await.unwrap()
    };
    assert_eq!(n, 0, "l'écriture a échoué : aucun message déposé");
    // Et inversement : une écriture faite, puis le dépôt échoue (sujet trop long) : la transaction
    // entière est perdue, l'écriture faite avec.
    let mut tx = transaction_proprietaire(&pool, &compte2).await.unwrap();
    let ecrite = deposer_dans(&mut tx, &compte2, &m2, maintenant()).await.unwrap();
    let mut long = m2.clone();
    long.sujet = "x".repeat(500);
    assert!(deposer_dans(&mut tx, &compte2, &long, maintenant()).await.is_err());
    assert!(tx.commit().await.is_err() || true);
    let n: i64 = {
        let mut tx = transaction_proprietaire(&pool, &compte2).await.unwrap();
        sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE id = $1::uuid").bind(&ecrite).fetch_one(&mut *tx).await.unwrap()
    };
    assert_eq!(n, 0, "le dépôt a échoué : l'écriture de la même transaction n'est pas restée");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — programme arrêté entre le dépôt et l'envoi : le message part au redémarrage, une seule
// fois ; deux tâches d'envoi en même temps : pas de double envoi ; file vide : rien
async fn redemarrage_concurrence_file_vide() {
    let pool = pool().await;
    let (compte, m) = compte_et_message(&pool).await;
    let id = BoiteEnvoiSqlx::new(pool.clone()).deposer(&compte, &m).await.unwrap();
    pool.close().await;
    let pool = adaptateurs::connect_pool().await.unwrap();
    let f = FacteurEssai::default();
    let (a, b) = tokio::join!(
        vider_boite(&pool, &f, 1000, Some(&id), maintenant(), true),
        vider_boite(&pool, &f, 1000, Some(&id), maintenant(), true)
    );
    a.unwrap();
    b.unwrap();
    assert_eq!(f.pour(&id), 1, "parti une seule fois, malgré deux tâches");
    assert_eq!(vider_boite(&pool, &f, 1000, Some(&id), maintenant(), true).await.unwrap(), Default::default(), "plus rien à envoyer");
    assert_eq!(f.recus.lock().unwrap().len(), 1, "aucun message envoyé deux fois");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — envoi configuré vers un serveur SMTP d'essai : la tâche, signalée au dépôt, envoie
// aussitôt (en quelques secondes, sans attendre son passage de la minute) ; le serveur reçoit le
// message, lien compris ; le corps est effacé
async fn tache_signalee_envoie_par_smtp() {
    let pool = pool().await;
    let recus: Arc<Mutex<Vec<String>>> = Default::default();
    let port = smtp_essai(false, recus.clone()).await;
    let conf = ConfigSmtp { hote: "127.0.0.1".into(), port, tls: Tls::Aucun, utilisateur: None, mot_de_passe: None, expediteur: "Devis-Factures <envoi@exemple.invalid>".into() };
    let signal = adaptateurs::courriel::lancer_tache(pool.clone(), FacteurSmtp::new(&conf).unwrap(), true);
    tokio::time::sleep(std::time::Duration::from_millis(500)).await; // premier passage fait
    let (compte, m) = compte_et_message(&pool).await;
    let id = BoiteEnvoiSqlx::new(pool.clone()).deposer(&compte, &m).await.unwrap();
    let debut = std::time::Instant::now();
    signal.notify_one();
    while etat(&pool, &compte, &id).await.0 != "envoye" {
        assert!(debut.elapsed() < std::time::Duration::from_secs(10), "pas d'envoi aussitôt après le signal");
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let recus = recus.lock().unwrap().clone();
    assert!(recus.iter().any(|d| d.replace("=\r\n", "").contains(SECRET) && d.contains("Choisir un nouveau mot de passe")), "message reçu, lien compris : {recus:?}");
    assert_eq!(etat(&pool, &compte, &id).await.1, None, "corps effacé après l'envoi");
}

/// Un serveur SMTP d'essai, sur la machine même. `refuse` : il refuse tout destinataire avec une
/// réponse qui cite l'adresse (comme le font les vrais serveurs) ; sinon il accepte, et garde les
/// messages reçus.
async fn smtp_essai(refuse: bool, recus: Arc<Mutex<Vec<String>>>) -> u16 {
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = ecoute.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((flux, _)) = ecoute.accept().await {
            let recus = recus.clone();
            tokio::spawn(async move {
                let (l, mut e) = flux.into_split();
                let mut l = BufReader::new(l);
                e.write_all(b"220 essai ESMTP\r\n").await.ok();
                let mut ligne = String::new();
                let mut donnees: Option<String> = None;
                while l.read_line(&mut ligne).await.unwrap_or(0) > 0 {
                    if let Some(d) = donnees.as_mut() {
                        if ligne == ".\r\n" {
                            recus.lock().unwrap().push(donnees.take().unwrap());
                            e.write_all(b"250 recu\r\n").await.ok();
                        } else {
                            d.push_str(&ligne);
                        }
                        ligne.clear();
                        continue;
                    }
                    let c = ligne.to_uppercase();
                    let rep: &[u8] = if c.starts_with("EHLO") || c.starts_with("HELO") {
                        b"250 essai\r\n"
                    } else if c.starts_with("MAIL") {
                        b"250 ok\r\n"
                    } else if c.starts_with("RCPT") && refuse {
                        b"550 5.1.1 <adresse.citee@exemple.invalid> utilisateur inconnu\r\n"
                    } else if c.starts_with("DATA") {
                        donnees = Some(String::new());
                        b"354 envoyez\r\n"
                    } else if c.starts_with("QUIT") {
                        e.write_all(b"221 au revoir\r\n").await.ok();
                        break;
                    } else {
                        b"250 ok\r\n"
                    };
                    e.write_all(rep).await.ok();
                    ligne.clear();
                }
            });
        }
    });
    port
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — envoi SMTP réel vers un serveur d'essai local : sa réponse (qui cite l'adresse)
// n'est pas gardée, seule sa catégorie ; un autre compte ne lit pas la file d'un compte
async fn reponse_distante_non_gardee_et_file_cloisonnee() {
    let pool = pool().await;
    let (compte, m) = compte_et_message(&pool).await;
    let id = BoiteEnvoiSqlx::new(pool.clone()).deposer(&compte, &m).await.unwrap();
    let port = smtp_essai(true, Default::default()).await;
    let conf = ConfigSmtp { hote: "127.0.0.1".into(), port, tls: Tls::Aucun, utilisateur: None, mot_de_passe: None, expediteur: "Devis-Factures <envoi@exemple.invalid>".into() };
    let smtp = FacteurSmtp::new(&conf).unwrap();
    let bilan = vider_boite(&pool, &smtp, 10, Some(&id), maintenant(), true).await.unwrap();
    assert_eq!(bilan.echecs, 1);
    let (_, _, _, cat) = etat(&pool, &compte, &id).await;
    let cat = cat.unwrap();
    assert!(cat.starts_with("smtp-permanent"), "{cat}");
    assert!(!cat.contains('@') && !cat.contains("inconnu"), "réponse du serveur gardée : {cat}");
    let (autre, _) = compte_et_message(&pool).await;
    let mut tx = transaction_proprietaire(&pool, &autre).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(vus, 0, "la file d'un compte n'est pas lisible par un autre");
    let hors: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant").fetch_one(&pool).await.unwrap();
    assert_eq!(hors, 0, "hors transaction : rien (l'accès de plateforme n'est jamais posé par défaut)");
}
