//! Adaptateurs — implémentent les ports du domaine. sqlx (PostgreSQL) et chrono/uuid vivent ici,
//! jamais dans le domaine/application (gate H1). Persistance : SQL écrit à la main (sqlx, ADR-006).

use chrono::{SecondsFormat, Utc};
use std::str::FromStr;

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions, PgSslMode};

use domaine::Clock;

/// Migrations embarquées et tracées (`migrate up|down|status`, ou au démarrage du serveur).
pub mod migrations;

/// Profils au démarrage : catalogue embarqué validé, fuseau P14 contre la base IANA embarquée (S0.15).
pub mod profils;
/// Sonde de la base et classement des pannes de persistance (S0.5).
pub mod sonde;
/// Instants : secondes Unix et horodatages de la base (S0.8).
pub mod temps;
/// Secrets, empreintes et liens à usage unique (S0.8, repris de Carnet).
pub mod jetons;
/// Hachage Argon2id des mots de passe (S0.8, repris de Carnet).
pub mod crypto;
/// Comptes et sessions (S0.8, repris de Carnet).
pub mod compte;
/// Transaction du propriétaire, accès de plateforme énumérés, PRO1, garde au démarrage (S0.9).
pub mod proprietaire;
/// File des courriels et envoi SMTP (S0.10, repris de Carnet).
pub mod courriel;
/// Inscription libre : compte en attente, lien de confirmation, garde-fou compté en base (1.1).
pub mod inscription;
/// Identité de l'entreprise, une par compte, écriture conditionnelle (2.1).
pub mod entreprise;
/// Fermeture du compte en une transaction (story 1.6).
pub mod fermeture;
/// Effacer à l'échéance : une transaction par compte, le seul chemin que la base laisse ouvert (story 1.7).
pub mod effacement;
/// Violation de données : comptes touchés par un périmètre, avertissements déposés (story 8.1).
pub mod violation;
/// Documents conservés d'un compte fermé : état du compte, échéances écrites, trace (story 8.2).
pub mod extraction;
/// Mot de passe oublié (garde-fou compté en base) et changement depuis « Mon compte » (1.3).
pub mod mot_de_passe;
/// Fiches client : table du propriétaire, écritures sûres (stories 3.1 à 3.3).
pub mod clients;
/// Brouillons de devis et leurs lignes, écrits ensemble (stories 4.1 et 4.2).
pub mod devis;
/// Lecture de l'accueil, en une transaction du propriétaire (story 7.1).
pub mod suivi;
/// Pays, régime et déclarations, sur la ligne de l'entreprise (story 2.2).
pub mod reglage;
/// Horloge calendaire : date d'émission dans le fuseau P14, base des fuseaux embarquée (S0.19).
pub mod horloge;
/// Version et empreinte du cœur compilé, portées par chaque instantané (S0.19).
pub mod identite_coeur;
/// Documents émis en ajout seul et compteur verrouillé dans la transaction de l'émission (S0.19).
pub mod emission;
/// Traitement d'image du logo : décodage borné, réduction, ré-encodage sans métadonnées (S4, Carnet).
pub mod image;
/// Logo de l'entreprise : une ligne par compte, remplacée à chaque dépôt (S4, Carnet).
pub mod logo;
/// Part d'exploitation des profils, hors du cœur : E1, son empreinte, refus de démarrer (S0.21).
pub mod exploitation;
/// Persistance des identifiants de l'entreprise et des références bancaires (story 2.4).
pub mod identifiants;
/// Réglage de la numérotation, et sa lecture sous le verrou de l'émission (story 2.3).
pub mod numerotation;
/// Envoi d'un devis : état, transaction de l'envoi (story 4.7).
pub mod envoi;
/// Suivi d'un devis envoyé : réponse notée, annulation (stories 4.8 et 4.9).
pub mod reponse;
/// Prestations habituelles : table du propriétaire, écritures sûres, désignation pliée (story 4.13).
pub mod prestations;
/// Lien d'un devis remis au client : table globale lue par l'empreinte (story 5.5).
pub mod lien;
/// Lien de consultation d'un document émis : même table globale, compteur des fichiers (story 5.7).
pub mod consultation;
pub mod reponse_lien;
pub mod refaire;
/// Le rendu des documents par typst embarqué (story 5.1, décision T13, repris de Carnet) et la
/// lecture des documents à remettre.
pub mod rendu;
/// Remises d'un document par courriel, le fichier en pièce jointe (story 5.4).
pub mod remise;
/// Trace « avertissement montré » avant l'émission (story 6.10).
pub mod avertissement;
/// Transformer un devis accepté en brouillon de facture ; trace du devis d'origine (story 6.1).
pub mod factures;
/// Paiements reçus, en ajout seul (story 6.6).
pub mod paiements;
/// Archive d'une copie : ZIP écrit d'un bloc, manifeste en dernier, relecture vérifiée (story 1.5).
pub mod archive;
/// Lecture de la copie des données d'un compte, en une transaction de lecture répétable (story 1.5).
pub mod copie;
/// Export d'une période pour son comptable : lecture en une transaction de lecture, archive (story 7.5).
pub mod export_comptable;
/// Avoirs : la facture et ses avoirs relus de leurs instantanés, l'émission sous le verrou (6.5, 6.4).
pub mod avoirs;
/// Story 6.8 : le registre des avoirs.
pub mod registre_avoirs;

/// Horloge réelle — horodatage ISO-8601 (UTC).
pub struct RealClock;
impl Clock for RealClock {
    fn now(&self) -> String {
        Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
    }
}

/// Options de connexion à la base, lues dans l'environnement : `DF_DATABASE_URL`, ou `DF_DB_HOST`
/// avec `DF_DB_PASSWORD` (et `DF_DB_PORT`, `DF_DB_NAME`, `DF_DB_USER`). Sans l'une ni l'autre,
/// l'erreur **nomme la variable manquante** : un programme lancé par un hébergeur doit dire
/// pourquoi il ne démarre pas, et ne jamais retomber en silence sur une base par défaut. Aucun
/// message ne recopie l'adresse ni le mot de passe.
///
/// Liaison chiffrée (S0.3, manque K6 du kit) : `DF_DB_TLS` vaut
/// - `exige` (défaut) : TLS obligatoire ; une base qui le refuse fait refuser le démarrage ;
/// - `verifie` : TLS obligatoire **et** certificat de la base vérifié (autorité `DF_DB_CA`, fichier
///   PEM, ou à défaut les autorités publiques embarquées), nom d'hôte compris ;
/// - `desactive` : en clair, seulement quand la base est sur la même machine que le programme.
pub fn options_de_connexion() -> Result<PgConnectOptions, String> {
    let mut options = match std::env::var("DF_DATABASE_URL") {
        Ok(url) if !url.trim().is_empty() => PgConnectOptions::from_str(&url)
            .map_err(|_| "DF_DATABASE_URL illisible (adresse postgres://… attendue)".to_string())?,
        _ => {
            let hote = std::env::var("DF_DB_HOST").map_err(|_| {
                "DF_DATABASE_URL manquante (ou, à défaut, DF_DB_HOST avec DF_DB_PASSWORD, DF_DB_PORT, DF_DB_NAME, DF_DB_USER)".to_string()
            })?;
            // Aucun mot de passe par défaut : un secret n'a pas de valeur écrite dans le code.
            let mot_de_passe = std::env::var("DF_DB_PASSWORD")
                .map_err(|_| "DF_DB_PASSWORD manquante (avec DF_DB_HOST)".to_string())?;
            let port = match std::env::var("DF_DB_PORT") {
                Ok(p) => p.parse().map_err(|_| "DF_DB_PORT invalide : un numéro de port est attendu".to_string())?,
                Err(_) => 5432,
            };
            PgConnectOptions::new()
                .host(&hote)
                .port(port)
                .username(&std::env::var("DF_DB_USER").unwrap_or_else(|_| "devis_factures".into()))
                .password(&mot_de_passe)
                .database(&std::env::var("DF_DB_NAME").unwrap_or_else(|_| "devis_factures".into()))
        }
    };
    let (mode, ssl) = liaison()?;
    // Une adresse qui porte déjà son `sslmode` le garde quand `DF_DB_TLS` n'est pas posée : rien
    // n'abaisse en silence un `verify-full` écrit dans DF_DATABASE_URL.
    let mode_dans_adresse = std::env::var("DF_DB_TLS").is_err()
        && std::env::var("DF_DATABASE_URL").map(|u| u.contains("sslmode=")).unwrap_or(false);
    if !mode_dans_adresse {
        options = options.ssl_mode(ssl);
    }
    if mode == "verifie" {
        if let Ok(ca) = std::env::var("DF_DB_CA") {
            if !ca.trim().is_empty() {
                options = options.ssl_root_cert(ca);
            }
        }
    }
    Ok(options)
}

/// Mode de liaison demandé par `DF_DB_TLS` (voir [`options_de_connexion`]).
pub fn liaison() -> Result<(&'static str, PgSslMode), String> {
    match std::env::var("DF_DB_TLS").unwrap_or_default().trim() {
        "" | "exige" => Ok(("exige", PgSslMode::Require)),
        "verifie" => Ok(("verifie", PgSslMode::VerifyFull)),
        "desactive" => Ok(("desactive", PgSslMode::Disable)),
        autre => Err(format!("DF_DB_TLS invalide : « {autre} » (attendu : exige, verifie ou desactive)")),
    }
}

/// Construit un pool PostgreSQL depuis l'environnement (voir [`options_de_connexion`]). La
/// première connexion est ouverte tout de suite : une liaison chiffrée refusée par la base, ou un
/// certificat non reconnu, fait échouer ici, avec un message qui dit pourquoi.
pub async fn connect_pool() -> Result<PgPool, sqlx::Error> {
    let options = options_de_connexion().map_err(|m| sqlx::Error::Configuration(m.into()))?;
    let (mode, _) = liaison().map_err(|m| sqlx::Error::Configuration(m.into()))?;
    // Attente d'une connexion bornée (S0.5) : base injoignable → 503 en quelques secondes, pas en 30.
    PgPoolOptions::new().acquire_timeout(std::time::Duration::from_secs(10)).connect_with(options).await.map_err(|e| match e {
        sqlx::Error::Tls(cause) => sqlx::Error::Configuration(
            format!("liaison chiffrée avec la base impossible (DF_DB_TLS={mode}) : {cause}").into(),
        ),
        // Certificat refusé pendant la poignée de main : rustls le rend en erreur d'entrée-sortie
        // « données invalides ».
        sqlx::Error::Io(cause) if mode != "desactive" && cause.kind() == std::io::ErrorKind::InvalidData => {
            sqlx::Error::Configuration(
                format!("liaison chiffrée avec la base impossible (DF_DB_TLS={mode}) : {cause}").into(),
            )
        }
        autre => autre,
    })
}
