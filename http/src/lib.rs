//! Adaptateur HTTP (actix-web) — seule couche qui traduit les erreurs du domaine en codes HTTP.
//! Toutes les routes passent par le catalogue (`catalogue.rs`). actix ne fuit pas hors d'ici.

use actix_web::web;
use sqlx::postgres::PgPool;

/// Enveloppe d'erreur unique et traduction des erreurs (S0.5, reprise de Carnet).
pub mod erreurs;
/// Route de santé `GET /api/v1/sante` (S0.5, reprise de Carnet).
pub mod sante;

/// Catalogue des routes, seule façon d'en enregistrer une (S0.6, reprise de Carnet).
pub mod catalogue;
/// Document OpenAPI généré depuis les annotations (S0.6, reprise de Carnet).
pub mod openapi;
/// Pages servies (public/) et page « introuvable » (S0.7).
pub mod pages;
/// Session par cookie, anti-falsification, extracteur du contexte (S0.8, repris de Carnet).
pub mod auth;
/// Routes de l'identité (S0.8).
pub mod identite;
/// Tâche d'envoi des courriels du service (S0.10).
pub mod postier;
/// Routes de l'inscription libre (story 1.1) et ménage des comptes en attente.
pub mod inscription;
/// Durées et plafonds de l'identité lus dans l'environnement (E68).
pub mod reglages;
/// Routes de l'identité de l'entreprise (story 2.1).
pub mod entreprise;
/// Routes de la fermeture du compte (story 1.6).
pub mod fermeture;
/// La tâche d'effacement à l'échéance, éteinte par défaut ; aucune route (story 1.7).
pub mod effacement;
/// Routes du mot de passe : oublié, changer le sien (story 1.3).
pub mod mot_de_passe;
/// Routes des clients : créer (rejouable), lister, lire, modifier (stories 3.1 à 3.3).
pub mod clients;
/// Routes des brouillons de devis : créer (rejouable, avec ou sans client), lire (stories 4.1 et 4.2).
pub mod devis;
/// Route de l'accueil (story 7.1).
pub mod suivi;
/// Routes du pays, du régime et des déclarations (story 2.2).
pub mod reglage;
/// Numérotation : voir et régler la forme de ses numéros (story 2.3).
pub mod numerotation;
/// Routes du logo de l'entreprise : déposer, relire, retirer (story S4).
pub mod logo;
/// Routes des identifiants de l'entreprise et des références bancaires (story 2.4).
pub mod identifiants;
/// Route de la règle des lignes du compte : monnaie et forme du profil (story 4.4).
pub mod chiffrage;
/// Envoyer un devis, et ce que les routes des devis montrent d'un devis émis (stories 4.7 à 4.9).
pub mod envoi;
/// Suivre un devis envoyé : réponse, annulation (stories 4.8 et 4.9).
pub mod reponse;
/// Routes des prestations habituelles, et l'ajout d'une prestation à un brouillon (story 4.13).
pub mod prestations;
/// Le lien d'un devis remis au client : le demander, l'ouvrir sans compte (story 5.5).
pub mod lien;
pub mod refaire;
/// La version à remettre d'un document émis : le fichier PDF (story 5.1).
pub mod fichier;
/// Envoyer un devis émis par courriel, le fichier en pièce jointe (story 5.4).
pub mod remise;
/// Copie structurée de ses données : l'archive, son schéma (story 1.5).
pub mod copie;
/// Export des factures d'une période pour son comptable : l'archive, la liste de ses colonnes (story 7.5).
pub mod export_comptable;
/// Réglages du serveur HTTP lus de l'environnement : keep-alive (banc de montée en charge).
pub mod serveur;
/// Commandes d'exploitation du programme, sans aucune route : violation de données (story 8.1),
/// documents conservés d'un compte fermé (story 8.2).
pub mod exploitation;
/// L'archive des documents conservés d'un compte fermé : données, schéma (story 8.2).
pub mod documents_conserves;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Signal « un message vient d'être déposé » vers la tâche d'envoi (S0.10) ; sans tâche, rien.
    pub postier: postier::Postier,
    /// Adresse publique du service (`DF_ADRESSE_PUBLIQUE`), seule base des liens écrits dans un
    /// courriel ; jamais tirée d'une requête. Absente : l'inscription répond 503 (story 1.1).
    pub adresse_publique: Option<String>,
}

impl AppState {
    /// État minimal : ni tâche d'envoi, ni adresse publique.
    pub fn new(pool: PgPool) -> Self {
        Self { pool, postier: postier::Postier::default(), adresse_publique: None }
    }
}

/// Socle commun à toutes les routes (S0.5) : désérialisation stricte et bornée des corps et des
/// paramètres, refus avant tout travail.
pub fn socle(cfg: &mut web::ServiceConfig) {
    cfg.app_data(erreurs::config_json()).app_data(erreurs::config_query());
}

/// Journal des requêtes, sur la sortie d'erreur, **sans aucune donnée personnelle** (S0.3) : la
/// méthode, le **motif de la route** (`/api/v1/…/{id}`, jamais l'adresse réelle ni ses
/// paramètres), le code de réponse et la durée. Ni corps, ni en-têtes, ni chaîne de requête, ni
/// identifiant, ni jeton, ni adresse électronique : rien de ce que l'utilisateur envoie n'y entre.
pub async fn journal(
    req: actix_web::dev::ServiceRequest,
    next: actix_web::middleware::Next<impl actix_web::body::MessageBody>,
) -> Result<actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error> {
    let debut = std::time::Instant::now();
    let methode = req.method().clone();
    let route = req.match_pattern().unwrap_or_else(|| "(hors route)".into());
    let reponse = next.call(req).await;
    let duree = debut.elapsed().as_millis();
    match &reponse {
        Ok(r) => eprintln!("requête {methode} {route} → {} en {duree} ms", r.status().as_u16()),
        Err(e) => eprintln!("requête {methode} {route} → {} en {duree} ms", e.as_response_error().status_code().as_u16()),
    }
    reponse
}

/// Compression des réponses (S0.3, manque K5 du kit) : gzip, brotli ou zstd selon ce que le
/// navigateur annonce (`Accept-Encoding`) ; rien si le navigateur n'en annonce aucune.
pub fn compression() -> actix_web::middleware::Compress {
    actix_web::middleware::Compress::default()
}

/// En-têtes de sécurité posés sur **toutes** les réponses (pages, fichiers, API, erreurs). Ils
/// sont émis par l'application : sur un hébergement infogéré, rien ne garantit qu'un frontal les
/// ajoute.
pub fn en_tetes_securite() -> actix_web::middleware::DefaultHeaders {
    actix_web::middleware::DefaultHeaders::new()
        .add(("Strict-Transport-Security", "max-age=31536000"))
        .add(("X-Content-Type-Options", "nosniff"))
        .add(("X-Frame-Options", "DENY"))
        .add(("Referrer-Policy", "no-referrer"))
}

/// Rien de ce qui dépend d'une session n'est gardé par le navigateur (story 1.2) : toute réponse de
/// l'API, et toute page servie sous `/app/`, porte `Cache-Control: no-store`. Après une
/// déconnexion, le retour en arrière ne peut rien relire d'un cache ; les pages protégées se
/// revérifient en plus quand le navigateur les rend depuis sa mémoire (îlot de garde). Les fichiers
/// des îlots (scripts, styles), sans donnée, gardent leur cache.
pub async fn sans_cache(
    req: actix_web::dev::ServiceRequest,
    next: actix_web::middleware::Next<impl actix_web::body::MessageBody>,
) -> Result<actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error> {
    let api = req.path().starts_with("/api/");
    let app = req.path() == "/app" || req.path().starts_with("/app/");
    let mut reponse = next.call(req).await?;
    let html = reponse
        .headers()
        .get(actix_web::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("text/html"));
    if api || (app && html) {
        reponse.headers_mut().insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static("no-store"));
    }
    Ok(reponse)
}

#[cfg(test)]
mod tests {
    use actix_web::{test, web, App, HttpResponse};

    async fn cache_de(uri: &str) -> Option<String> {
        let app = test::init_service(
            App::new()
                .wrap(actix_web::middleware::from_fn(super::sans_cache))
                .route("/api/v1/essai", web::get().to(|| async { HttpResponse::Ok().json(serde_json::json!({})) }))
                .route("/api/v1/refus", web::get().to(|| async { HttpResponse::Unauthorized().finish() }))
                .route("/app/compte/", web::get().to(|| async { HttpResponse::Ok().content_type("text/html; charset=utf-8").body("<p>") }))
                .route("/app/assets/ilot.js", web::get().to(|| async { HttpResponse::Ok().content_type("text/javascript").body("") })),
        )
        .await;
        let r = test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
        r.headers().get("cache-control").map(|v| v.to_str().unwrap().to_string())
    }

    #[actix_web::test] // story 1.2 @security — API et pages : jamais gardées par le navigateur ; un refus non plus
    async fn api_et_pages_sans_cache() {
        for uri in ["/api/v1/essai", "/api/v1/refus", "/app/compte/"] {
            assert_eq!(cache_de(uri).await.as_deref(), Some("no-store"), "{uri}");
        }
    }

    #[actix_web::test] // story 1.2 @edge — les fichiers des îlots, sans donnée, gardent leur cache
    async fn fichiers_des_ilots_inchanges() {
        assert_eq!(cache_de("/app/assets/ilot.js").await, None);
    }
}

/// Enregistre les routes de l'API : toutes viennent du catalogue (S0.6).
pub fn configure(cfg: &mut web::ServiceConfig) {
    catalogue::configurer(cfg);
}
