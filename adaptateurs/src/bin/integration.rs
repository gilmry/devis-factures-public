//! Gate `integration` — contre PostgreSQL réel, avec le login sans privilège de la cible : le login,
//! la liaison chiffrée, et toutes les migrations défaites puis rejouées. Les adaptateurs eux-mêmes
//! sont exercés par leurs tests (`adaptateurs/tests/`), joués par le même gate.
use adaptateurs::{connect_pool, migrations};

/// Schéma propre par l'outil de migration lui-même : tout appliquer (`up`), tout annuler (`down`),
/// tout rejouer (`up`). Le gate prouve donc aussi que chaque migration est réversible et tracée.
/// Le gate part d'une base vide (`reset_schema` du harnais) : sans le premier `up`, il n'y aurait
/// rien à annuler et aucun `.down.sql` ne serait joué (écart E112, fusion du Sprint 8).
async fn reset_schema() -> usize {
    let pool = connect_pool().await.expect("connexion PostgreSQL");
    migrations::up(&pool).await.expect("migrations (up)");
    let appliquees = migrations::appliquees(&pool).await.expect("migrations appliquées").len();
    migrations::reset(&pool).await.expect("migrations (down puis up)");
    assert_eq!(migrations::appliquees(&pool).await.expect("migrations appliquées").len(), appliquees, "toutes rejouées");
    appliquees
}

/// Le gate se joue avec le login de la cible : un hébergeur infogéré ne donne ni superutilisateur
/// ni dispense de RLS. Un test qui ne passe qu'avec ces privilèges cache un défaut.
async fn login_sans_privilege() -> u32 {
    let pool = connect_pool().await.expect("connexion PostgreSQL");
    let (nom, privilegie): (String, bool) = sqlx::query_as(
        "SELECT current_user::text, (rolsuper OR rolbypassrls OR rolcreaterole) FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&pool)
    .await
    .expect("lecture du rôle courant");
    if privilegie {
        eprintln!("  ✗ login « {nom} » privilégié (superutilisateur, BYPASSRLS ou CREATEROLE) : le gate se joue sans privilège");
        1
    } else {
        println!("  ✓ login « {nom} » sans privilège (ni superutilisateur, ni BYPASSRLS, ni CREATEROLE)");
        0
    }
}

/// La liaison avec la base est chiffrée (S0.3) : le gate se joue sur la liaison que le programme
/// ouvre en service (`DF_DB_TLS`, `exige` par défaut), et le vérifie côté serveur.
async fn liaison_chiffree() -> u32 {
    let pool = connect_pool().await.expect("connexion PostgreSQL");
    let (chiffree, version): (bool, Option<String>) =
        sqlx::query_as("SELECT ssl, version FROM pg_stat_ssl WHERE pid = pg_backend_pid()")
            .fetch_one(&pool)
            .await
            .expect("lecture de pg_stat_ssl");
    if chiffree {
        println!("  ✓ liaison chiffrée avec la base ({})", version.unwrap_or_default());
        0
    } else {
        eprintln!("  ✗ liaison en clair avec la base : le gate se joue sur une liaison chiffrée");
        1
    }
}

#[tokio::main]
async fn main() {
    let mut failures = 0u32;

    println!("\n[login]");
    failures += login_sans_privilege().await;

    println!("\n[liaison]");
    failures += liaison_chiffree().await;

    println!("\n[migrations]");
    let n = reset_schema().await;
    println!("  ✓ {n} migrations appliquées (up), toutes défaites (down) puis rejouées (up), tracées");

    println!("\nintegration: {} ({} échecs)", if failures == 0 { "🟢" } else { "🔴" }, failures);
    std::process::exit(if failures == 0 { 0 } else { 1 });
}
