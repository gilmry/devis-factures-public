//! Binaire serveur — assemble l'app actix (routes API + front statique) et le pool PostgreSQL.
//!
//! Configuration, toute par l'environnement :
//! - `DF_DATABASE_URL` (ou `DF_DB_HOST`, `DF_DB_PORT`, `DF_DB_NAME`, `DF_DB_USER`, `DF_DB_PASSWORD`) — obligatoire ;
//! - `DF_DB_TLS` — `exige` (défaut), `verifie` (avec `DF_DB_CA`) ou `desactive` : liaison avec la base ;
//! - `DF_HTTP_HOST`, `DF_HTTP_PORT` — adresse d'écoute (IPv4 ou IPv6), `127.0.0.1:8080` par défaut ;
//! - `DF_HTTP_KEEP_ALIVE_S` — connexion gardée ouverte sans requête, en secondes, `120` par défaut
//!   (`df_http::serveur`) ; illisible : refus de démarrer ;
//! - `DF_PUBLIC_DIR` — dossier du front statique, `./public` par défaut ;
//! - `DF_MIGRER=1` — applique les migrations manquantes avant d'écouter (posé par le lanceur au
//!   seul démarrage qui suit un déploiement) ;
//! - `DF_ADRESSE_PUBLIQUE` — adresse publique du service (`https://…`), base des liens écrits dans
//!   les courriels ; absente, l'inscription répond 503 ; mal formée, refus de démarrer ;
//! - `DF_EFFACEMENT_A_ECHEANCE` — absent (défaut) : la tâche d'effacement à l'échéance est éteinte ;
//!   `allumee`, exactement : elle efface pour de bon les documents échus des comptes fermés (point
//!   irréversible, arbitrage humain) ; toute autre valeur : refus de démarrer ;
//! - durées et plafonds de l'identité (E68, `df_http::reglages::VARIABLES`) : absents, les défauts
//!   de l'ADR-005 ; illisibles ou incohérents, refus de démarrer.
//!
//! Sans argument, le programme sert. Avec des arguments, il exécute une **commande d'exploitation**
//! (`server exploitation …`, lot 8, `df_http::exploitation`) et sort **sans écouter sur aucun port**,
//! sans jouer de migration ni lancer de tâche ; tout autre argument est une erreur d'usage (2).
use actix_web::{web, App, HttpServer};
use adaptateurs::{connect_pool, migrations};
use df_http::{compression, configure, en_tetes_securite, journal, socle, AppState};

/// Refus de démarrer : un message d'une ligne qui nomme la cause, jamais la valeur d'un secret,
/// et le code de sortie « erreur de configuration » (78).
fn refus(message: impl std::fmt::Display) -> ! {
    eprintln!("démarrage refusé : {message}");
    std::process::exit(78);
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Lot 8 : une commande d'exploitation n'est pas un démarrage du service ; elle sort ici.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if !arguments.is_empty() {
        std::process::exit(df_http::exploitation::principal(&arguments).await);
    }
    // S0.15 (ADR-016, points 3 et 9) : le catalogue des profils livrés est validé, fuseau P14 de
    // chacun compris, avant toute autre chose ; un profil mal formé ou un fuseau inconnu fait
    // refuser le démarrage (78) en nommant le profil, la valeur et le motif.
    let profils = adaptateurs::profils::catalogue_au_demarrage(adaptateurs::profils::date_du_jour())
        .unwrap_or_else(|e| refus(format!("profils : {e}")));
    eprintln!("profils : {}", adaptateurs::profils::resume(&profils));
    // S0.21 (ADR-016, point 3, amendements 2 et 3) : la part d'exploitation de chaque profil,
    // obligatoire, validée par la même règle de forme ; absente ou mal formée : refus de démarrer (78).
    let exploitation = adaptateurs::exploitation::parts_au_demarrage(&profils).unwrap_or_else(|e| refus(format!("exploitation : {e}")));
    eprintln!("exploitation : parts validées : {}", exploitation.codes().join(", "));
    // E68 : durées et plafonds de l'identité (ADR-005, amendement 2), installés avant toute requête.
    let reglages = df_http::reglages::depuis_env().unwrap_or_else(|e| refus(e));
    domaine::reglages::installer(reglages).unwrap_or_else(|e| refus(format!("réglages de l'identité : {e}")));
    let pool = connect_pool().await.unwrap_or_else(|e| refus(e));
    if std::env::var("DF_MIGRER").as_deref() == Ok("1") {
        match migrations::up(&pool).await {
            Ok(n) => eprintln!("migrations : {n} appliquée(s)"),
            Err(e) => refus(format!("migrations : {e}")),
        }
    }
    // S0.9 : un login trop puissant (superutilisateur, BYPASSRLS) ou un mode d'isolation inconnu
    // fait refuser le démarrage.
    if let Err(e) = adaptateurs::proprietaire::garde_au_demarrage(&pool).await {
        refus(e);
    }
    // S0.10 : tâche d'envoi des courriels, si l'envoi est configuré (DF_SMTP_HOTE) ; sinon la file
    // garde les messages. Une configuration fautive fait refuser le démarrage.
    let postier = df_http::postier::demarrer(pool.clone()).unwrap_or_else(|e| refus(format!("courriels : {e}")));
    // 1.1 : l'adresse publique des liens, jamais tirée d'une requête ; et le ménage des comptes en
    // attente dont le lien est échu.
    let adresse_publique = df_http::inscription::adresse_publique_depuis_env().unwrap_or_else(|e| refus(e));
    if adresse_publique.is_none() {
        eprintln!("inscription : DF_ADRESSE_PUBLIQUE absente, aucune inscription possible (503)");
    }
    df_http::inscription::lancer_menage(pool.clone());
    // 1.7 (ADR-017, point 6) : l'effacement à l'échéance, ÉTEINT PAR DÉFAUT. Le réglage absent, rien
    // n'est lancé ; une valeur qui n'est pas exactement celle attendue fait refuser le démarrage.
    let effacement = df_http::effacement::interrupteur_depuis_env().unwrap_or_else(|e| refus(e));
    df_http::effacement::lancer(pool.clone(), effacement);
    // 3.5 : la clé pliée des fiches d'avant la recherche, complétée par paquets, en arrière-plan.
    adaptateurs::clients::lancer_completer_cles(pool.clone());
    let host = std::env::var("DF_HTTP_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = match std::env::var("DF_HTTP_PORT") {
        Ok(p) => p.parse().unwrap_or_else(|_| refus("DF_HTTP_PORT invalide : un numéro de port est attendu")),
        Err(_) => 8080,
    };
    let public = std::env::var("DF_PUBLIC_DIR").unwrap_or_else(|_| "./public".into());
    // Banc de montée en charge, défaut 2 : le serveur garde une connexion silencieuse plus longtemps
    // que ses clients, pour que ce soit le client qui la ferme (sinon un POST part sur une
    // connexion fermée).
    let keep_alive = df_http::serveur::keep_alive_depuis_env().unwrap_or_else(|e| refus(e));
    eprintln!("écoute sur {host} port {port}");
    let state = AppState { pool, postier, adresse_publique };
    df_http::identite::preparer_hacheur();

    HttpServer::new(move || {
        // Ordre des enveloppes : la dernière posée est la plus extérieure. Le journal voit tout,
        // y compris les refus ; la compression s'applique aux réponses déjà munies des en-têtes.
        App::new()
            .wrap(en_tetes_securite())
            .wrap(compression())
            .wrap(actix_web::middleware::from_fn(df_http::sans_cache))
            .wrap(actix_web::middleware::from_fn(journal))
            .app_data(web::Data::new(state.clone()))
            .configure(socle)
            .configure(configure)
            // Front statique (pages construites, îlots, client généré) — monté après les routes /api.
            // Seul ce dossier est servi ; les fichiers cachés (`.env`, `.git`) ne le sont jamais. La
            // racine `/` renvoie à l'accueil de l'application (E67).
            .service(df_http::pages::racine())
            .service(df_http::pages::pages(public.clone()))
    })
    .keep_alive(keep_alive)
    .bind((host, port))?
    .run()
    .await
}
