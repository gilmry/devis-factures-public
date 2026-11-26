//! Chercher ses clients sur PostgreSQL réel (story 3.5) — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Pliage des accents, de la
//! casse et des espaces ; `%`, `_` et `\` cherchés comme des caractères ; borne des 50 ; tâche de
//! démarrage (arrêtée au milieu, relancée, idempotente, n'écrit que la clé) ; uniquement mes clients.
use adaptateurs::clients::{completer_cles, DepotClientsSqlx};
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use application::clients::{ChercherClients, CreerClient, ModifierClient, Recherche};
use application::identite::Contexte;
use domaine::clients::{SaisieClient, TypeDeClient, RESULTATS_MAX};
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("recherche-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn fiche(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }
}

async fn client(d: &DepotClientsSqlx, ctx: &Contexte, nom: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    CreerClient { clients: d }.executer(ctx, &id, &fiche(nom)).await.unwrap();
    id
}

async fn chercher(d: &DepotClientsSqlx, ctx: &Contexte, texte: &str) -> Recherche {
    ChercherClients { clients: d }.executer(ctx, texte, false).await.unwrap()
}

fn noms(r: &Recherche) -> Vec<String> {
    r.clients.iter().map(|c| c.fiche.donnee.nom().to_string()).collect()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — par début et par partie de nom ; accents, majuscules et espaces autour sans effet ; une
// fiche modifiée : sa clé suit le nouveau nom
async fn chercher_plie() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let x = client(&d, &a, "Élodie Dupré").await;
    client(&d, &a, "Atelier du Fleuve").await;
    for texte in ["elodie", "ÉLODIE", "  dupre ", "lodie dup", "DUPRÉ"] {
        assert_eq!(noms(&chercher(&d, &a, texte).await), ["Élodie Dupré"], "{texte}");
    }
    ModifierClient { clients: &d }.executer(&a, &x, Some(1), &fiche("Élodie Konaté")).await.unwrap();
    assert!(chercher(&d, &a, "dupre").await.clients.is_empty(), "l'ancien nom ne trouve plus rien");
    assert_eq!(noms(&chercher(&d, &a, "konate").await), ["Élodie Konaté"]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative et @edge — aucun résultat ; 51 correspondances : 50 et « affinez » ; texte vide : la
// liste entière ; deux fiches du même nom ; `%`, `_`, `\` cherchés comme des caractères ; lettre qui
// ne se décompose pas (limite nommée)
async fn bornes_et_caracteres() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    assert!(chercher(&d, &a, "personne").await.clients.is_empty());
    for n in 0..=RESULTATS_MAX {
        client(&d, &a, &format!("Client {n:03}")).await;
    }
    let r = chercher(&d, &a, "client").await;
    assert_eq!((r.clients.len(), r.affinez), (RESULTATS_MAX, true));
    assert_eq!(noms(&r)[0], "Client 000", "rangés par nom");
    for nom in ["Remise 50%", "Remise 50 pour cent", "a_b", "axb", "c\\d", "cd", "Ɓello", "Bello", "Awa", "Awa"] {
        client(&d, &a, nom).await;
    }
    let tous = chercher(&d, &a, "").await;
    assert_eq!((tous.clients.len(), tous.affinez), (RESULTATS_MAX + 11, false), "texte vide : la liste entière");
    assert_eq!(noms(&chercher(&d, &a, "50%").await), ["Remise 50%"], "% comme un caractère");
    assert_eq!(noms(&chercher(&d, &a, "a_b").await), ["a_b"], "_ comme un caractère");
    assert_eq!(noms(&chercher(&d, &a, "c\\d").await), ["c\\d"], "\\ comme un caractère");
    assert_eq!(noms(&chercher(&d, &a, "bello").await), ["Bello"], "la lettre à crochet reste distincte");
    assert_eq!(chercher(&d, &a, "awa").await.clients.len(), 2, "deux fiches du même nom");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — tâche de démarrage : des fiches d'avant 3.5 (clé vide) restent dans la liste mais ne sont
// pas trouvées ; la tâche arrêtée au milieu puis relancée écrit chaque clé une fois ; rejouée, elle
// n'écrit rien ; elle ne touche ni la version ni la date de modification
async fn tache_de_demarrage() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let mut ids = Vec::new();
    for n in 0..5 {
        ids.push(client(&d, &a, &format!("Ancienne fiche {n}")).await);
    }
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    sqlx::query("UPDATE client SET nom_cle = '' WHERE compte_id = $1::uuid").bind(&a.compte_id).execute(&mut *tx).await.unwrap();
    let avant: Vec<(i64, chrono::DateTime<chrono::Utc>)> = sqlx::query_as("SELECT version, modifie_le FROM client WHERE compte_id = $1::uuid ORDER BY id").bind(&a.compte_id).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(chercher(&d, &a, "").await.clients.len(), 5, "dans la liste");
    assert!(chercher(&d, &a, "ancienne").await.clients.is_empty(), "clé vide : pas trouvée");
    let cles = |pool: PgPool, compte: String| async move {
        let mut tx = transaction_proprietaire(&pool, &compte).await.unwrap();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM client WHERE compte_id = $1::uuid AND nom_cle <> ''").bind(&compte).fetch_one(&mut *tx).await.unwrap();
        n
    };
    // Arrêt au milieu : un seul paquet de deux fiches (d'autres comptes du harnais peuvent passer avant).
    completer_cles(&pool, 2, Some(1)).await.unwrap();
    assert!(cles(pool.clone(), a.compte_id.clone()).await < 5, "arrêtée au milieu");
    completer_cles(&pool, 2, None).await.unwrap();
    assert_eq!(cles(pool.clone(), a.compte_id.clone()).await, 5, "relancée : toutes les clés");
    assert_eq!(completer_cles(&pool, 2, None).await.unwrap(), 0, "rejouée : rien à écrire");
    assert_eq!(chercher(&d, &a, "ancienne").await.clients.len(), 5, "trouvées");
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let apres: Vec<(i64, chrono::DateTime<chrono::Utc>)> = sqlx::query_as("SELECT version, modifie_le FROM client WHERE compte_id = $1::uuid ORDER BY id").bind(&a.compte_id).fetch_all(&mut *tx).await.unwrap();
    assert_eq!(avant, apres, "la tâche n'écrit que la clé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — la recherche ne trouve que mes clients (contrôles de 1.4) ; texte piégé sans effet ;
// recherches répétées ; hors de toute transaction, ni la recherche ni la clé ne se lisent ni ne
// s'écrivent (la politique de la tâche ne s'ouvre qu'à son motif)
async fn uniquement_mes_clients() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotClientsSqlx::new(pool.clone());
    client(&d, &b, "Atelier partagé").await;
    client(&d, &a, "Atelier partagé").await;
    client(&d, &a, "'; DROP TABLE client; --").await;
    let r = chercher(&d, &a, "atelier").await;
    assert_eq!(r.clients.len(), 1, "seulement le mien");
    assert_eq!(noms(&chercher(&d, &a, "drop table").await), ["'; DROP TABLE client; --"]);
    for _ in 0..50 {
        chercher(&d, &a, "partage").await;
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM client WHERE nom_cle LIKE '%atelier%'").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "hors transaction : rien");
    let ecrit = sqlx::query("UPDATE client SET nom_cle = 'x'").execute(&pool).await.unwrap().rows_affected();
    assert_eq!(ecrit, 0, "hors transaction : aucune écriture");
}
