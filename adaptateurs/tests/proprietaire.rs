//! Isolation par propriétaire sur PostgreSQL réel (S0.9) — `#[ignore]` : joué par le gate
//! `integration` **dans les deux modes** (`DF_ISOLATION=role`, puis `sans_role`), un test à la fois.
//!
//! Repris de Carnet (`adaptateurs/tests/isolation.rs`, commit `0599224c`, licence MIT,
//! AVIS-TIERS.md), **transposé** de l'établissement au compte : test de schéma (PRO1), politique
//! exercée en lecture et en écriture, croisements refusés, garde au démarrage. Les tables d'essai
//! sont créées et retirées par les tests eux-mêmes : aucune table métier n'existe encore.
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::proprietaire::{garde_au_demarrage, isolation, pro1, transaction_proprietaire, Isolation};
use domaine::identite::Adresse;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const T: i64 = 1_800_000_000;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> String {
    let a = Adresse::new(&format!("iso-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", T).await.unwrap()
}

/// Une table du propriétaire, comme le seront les tables métier : `compte_id`, clé étrangère,
/// politique forcée en lecture et en écriture.
async fn table_modele(pool: &PgPool, nom: &str) {
    for q in [
        format!("DROP TABLE IF EXISTS {nom}"),
        format!("CREATE TABLE {nom} (id UUID NOT NULL, compte_id UUID NOT NULL REFERENCES compte (id), valeur TEXT NOT NULL, PRIMARY KEY (compte_id, id))"),
        format!("ALTER TABLE {nom} ENABLE ROW LEVEL SECURITY"),
        format!("ALTER TABLE {nom} FORCE ROW LEVEL SECURITY"),
        format!("CREATE POLICY proprietaire ON {nom} USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid) \
                 WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)"),
    ] {
        sqlx::query(&q).execute(pool).await.unwrap();
    }
}

async fn retirer(pool: &PgPool, nom: &str) {
    sqlx::query(&format!("DROP TABLE IF EXISTS {nom}")).execute(pool).await.unwrap();
}

async fn ecrire(pool: &PgPool, table: &str, compte: &str, id: &str, valeur: &str) {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    sqlx::query(&format!("INSERT INTO {table} (id, compte_id, valeur) VALUES ($1::uuid, $2::uuid, $3)"))
        .bind(id)
        .bind(compte)
        .bind(valeur)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

async fn lire(pool: &PgPool, table: &str, compte: &str) -> Vec<String> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    sqlx::query_scalar(&format!("SELECT valeur FROM {table} ORDER BY valeur")).fetch_all(&mut *tx).await.unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @happy — A lit et écrit ses lignes ; le schéma réel passe PRO1 ; le mode est celui demandé
async fn a_lit_et_ecrit_ses_lignes() {
    let pool = pool().await;
    let attendu = Isolation::lire(std::env::var("DF_ISOLATION").ok().as_deref()).unwrap();
    assert_eq!(isolation(), attendu);
    let mut c = pool.acquire().await.unwrap();
    assert_eq!(pro1(&mut *c).await.unwrap(), Vec::<String>::new(), "schéma réel : PRO1 vert");
    drop(c);
    table_modele(&pool, "essai_iso_happy").await;
    let a = compte(&pool).await;
    ecrire(&pool, "essai_iso_happy", &a, &uuid::Uuid::new_v4().to_string(), "a-1").await;
    ecrire(&pool, "essai_iso_happy", &a, &uuid::Uuid::new_v4().to_string(), "a-2").await;
    assert_eq!(lire(&pool, "essai_iso_happy", &a).await, ["a-1", "a-2"]);
    let mut c = pool.acquire().await.unwrap();
    assert_eq!(pro1(&mut *c).await.unwrap(), Vec::<String>::new(), "table modèle : PRO1 vert");
    drop(c);
    retirer(&pool, "essai_iso_happy").await;
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @negative — table d'essai sans politique : PRO1 rouge ; table globale non déclarée : PRO1 rouge
async fn pro1_refuse() {
    let pool = pool().await;
    let mut c = pool.acquire().await.unwrap();
    let mut tx = sqlx::Connection::begin(&mut *c).await.unwrap();
    sqlx::query("CREATE TABLE essai_sans_politique (id UUID PRIMARY KEY, compte_id UUID NOT NULL REFERENCES compte (id))").execute(&mut *tx).await.unwrap();
    sqlx::query("CREATE TABLE essai_globale (id UUID PRIMARY KEY, nom TEXT)").execute(&mut *tx).await.unwrap();
    let manques = pro1(&mut *tx).await.unwrap();
    tx.rollback().await.unwrap();
    assert!(manques.iter().any(|m| m.starts_with("essai_sans_politique : sécurité par ligne")), "{manques:?}");
    assert!(manques.iter().any(|m| m.starts_with("essai_sans_politique : aucune politique")), "{manques:?}");
    assert!(manques.iter().any(|m| m.starts_with("essai_globale : ni compte_id, ni déclarée globale")), "{manques:?}");
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @edge — même identifiant chez A et chez B ; transaction abandonnée puis connexion réutilisée
// par B (pool d'une seule connexion) : rien de A ne reste posé
async fn meme_identifiant_et_connexion_reutilisee() {
    let pool = pool().await;
    table_modele(&pool, "essai_iso_bord").await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let id = uuid::Uuid::new_v4().to_string();
    ecrire(&pool, "essai_iso_bord", &a, &id, "de A").await;
    ecrire(&pool, "essai_iso_bord", &b, &id, "de B").await;
    assert_eq!(lire(&pool, "essai_iso_bord", &a).await, ["de A"]);
    assert_eq!(lire(&pool, "essai_iso_bord", &b).await, ["de B"]);
    let seule = PgPoolOptions::new().max_connections(1).connect_with(adaptateurs::options_de_connexion().unwrap()).await.unwrap();
    {
        let mut tx = transaction_proprietaire(&seule, &a).await.unwrap();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM essai_iso_bord").fetch_one(&mut *tx).await.unwrap();
        assert_eq!(n, 1);
        // Abandon : la transaction est lâchée sans validation.
    }
    let pose: String = sqlx::query_scalar("SELECT coalesce(current_setting('df.compte', true), '')").fetch_one(&seule).await.unwrap();
    assert_eq!(pose, "", "rien de A ne reste posé sur la connexion");
    assert_eq!(lire(&seule, "essai_iso_bord", &b).await, ["de B"], "B, sur la même connexion, ne voit que ses lignes");
    retirer(&pool, "essai_iso_bord").await;
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @security — lecture, modification, suppression croisées : refusées ; sans compte posé, aucune
// ligne ; écrire pour un autre compte : refusé ; login trop puissant : refus de démarrer
async fn croisements_refuses_et_garde() {
    let pool = pool().await;
    table_modele(&pool, "essai_iso_croise").await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let id = uuid::Uuid::new_v4().to_string();
    ecrire(&pool, "essai_iso_croise", &a, &id, "secret de A").await;
    let mut tx = transaction_proprietaire(&pool, &b).await.unwrap();
    let lues: i64 = sqlx::query_scalar("SELECT count(*) FROM essai_iso_croise WHERE id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.unwrap();
    let modifiees = sqlx::query("UPDATE essai_iso_croise SET valeur = 'pris' WHERE id = $1::uuid").bind(&id).execute(&mut *tx).await.unwrap().rows_affected();
    let supprimees = sqlx::query("DELETE FROM essai_iso_croise WHERE id = $1::uuid").bind(&id).execute(&mut *tx).await.unwrap().rows_affected();
    let pour_a = sqlx::query("INSERT INTO essai_iso_croise (id, compte_id, valeur) VALUES ($1::uuid, $2::uuid, 'glissée')")
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&a)
        .execute(&mut *tx)
        .await;
    drop(tx);
    assert_eq!((lues, modifiees, supprimees), (0, 0, 0), "croisements refusés");
    assert!(pour_a.is_err(), "écrire une ligne d'un autre compte : refusé par la politique");
    assert_eq!(lire(&pool, "essai_iso_croise", &a).await, ["secret de A"], "la ligne de A est intacte");
    let sans_compte: i64 = sqlx::query_scalar("SELECT count(*) FROM essai_iso_croise").fetch_one(&pool).await.unwrap();
    assert_eq!(sans_compte, 0, "hors transaction du propriétaire : aucune ligne (fermé par défaut)");
    assert_eq!(garde_au_demarrage(&pool).await, Ok(()), "le login du harnais passe la garde");
    if let Ok(admin) = std::env::var("DF_ADMIN_URL") {
        let admin = PgPool::connect(&admin).await.unwrap();
        let refus = garde_au_demarrage(&admin).await.unwrap_err();
        assert!(refus.contains("superutilisateur"), "{refus}");
    } else {
        panic!("DF_ADMIN_URL absente : la garde n'est pas éprouvée contre un login trop puissant");
    }
    retirer(&pool, "essai_iso_croise").await;
}
