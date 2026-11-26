//! Routes de l'identité (S0.8) : ouvrir, lire et fermer sa session ; choisir un nouveau mot de passe
//! par un lien à usage unique. Aucun écran ici (stories 1.1, 1.2, 1.3). Écrit à neuf sur les cas
//! d'usage repris de Carnet ; le propriétaire ne figure dans aucune entrée.

use actix_web::{web, HttpResponse};
use adaptateurs::compte::{DepotComptesSqlx, SessionsSqlx};
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::jetons::LiensSqlx;
use adaptateurs::temps::maintenant;
use application::identite::{AdresseDuCompte, NouveauMotDePasseParLien, SeConnecter, SeDeconnecter};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::{effacer_session, poser_session, ContexteHttp};
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// Hacheur du processus : sa vérification factice est calculée une fois.
pub(crate) fn hacheur() -> &'static HacheurArgon2 {
    static H: std::sync::OnceLock<HacheurArgon2> = std::sync::OnceLock::new();
    H.get_or_init(HacheurArgon2::new)
}

/// Prépare le hacheur avant l'écoute : sa vérification factice (un calcul Argon2) est faite au
/// démarrage, et non sur le fil de travail à la première connexion.
pub fn preparer_hacheur() {
    hacheur();
}

/// Ouvrir une session.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnexionEntree {
    #[schema(example = "awa@exemple.invalid")]
    adresse: String,
    #[schema(example = "un mot de passe assez long")]
    mot_de_passe: String,
}

/// État de la session : une seule valeur aujourd'hui (`complete`) ; le champ garde la place du
/// second facteur sans rupture du contrat (ADR-014).
#[derive(Serialize, ToSchema)]
pub struct EtatSessionVue {
    #[schema(example = "complete")]
    pub(crate) etat: String,
}

/// La session lue (story 1.2) : son état, et l'adresse du compte (« Mon compte »).
#[derive(Serialize, ToSchema)]
pub struct SessionVue {
    #[schema(example = "complete")]
    etat: String,
    /// Adresse électronique du compte de la session.
    #[schema(example = "awa@exemple.invalid")]
    adresse: String,
}

/// Choisir un nouveau mot de passe par un lien à usage unique (le jeton vient du lien).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NouveauMotDePasseEntree {
    #[schema(example = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    jeton: String,
    #[schema(example = "un nouveau mot de passe")]
    mot_de_passe: String,
}

#[utoipa::path(
    post, path = "/api/v1/session", operation_id = "session_ouvrir", tag = "identite",
    summary = "Ouvrir une session",
    description = "Adresse et mot de passe. Pose le cookie de session (HttpOnly, Secure, SameSite=Strict) et le cookie anti-falsification. Toute réponse d'échec est identique, que le compte existe ou non, verrouillé ou non.",
    request_body(content = ConnexionEntree, example = json!({"adresse": "awa@exemple.invalid", "mot_de_passe": "un mot de passe assez long"})),
    responses(
        (status = 200, description = "Session ouverte", body = EtatSessionVue, example = json!({"etat": "complete"})),
        (status = 400, description = "Corps invalide ou champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 401, description = "Adresse ou mot de passe refusé (réponse unique)", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn ouvrir(etat: web::Data<AppState>, corps: web::Json<ConnexionEntree>) -> HttpResponse {
    let comptes = DepotComptesSqlx::new(etat.pool.clone());
    let sessions = SessionsSqlx::new(etat.pool.clone());
    let uc = SeConnecter { comptes: &comptes, sessions: &sessions, hacheur: hacheur() };
    match uc.executer(&corps.adresse, &corps.mot_de_passe, maintenant()).await {
        Ok((etat_connexion, secret)) => {
            let mut rep = HttpResponse::Ok();
            poser_session(&mut rep, &secret);
            rep.json(EtatSessionVue { etat: etat_connexion.as_str().into() })
        }
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/session", operation_id = "session_lire", tag = "identite",
    summary = "Lire sa session",
    description = "L'état de la session et l'adresse du compte (« Mon compte »). Réponse jamais gardée en cache (Cache-Control: no-store).",
    security(("session" = [])),
    responses(
        (status = 200, description = "Session vivante (son échéance est repoussée)", body = SessionVue, example = json!({"etat": "complete", "adresse": "awa@exemple.invalid"})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let comptes = DepotComptesSqlx::new(etat.pool.clone());
    match (AdresseDuCompte { comptes: &comptes }).executer(&ctx.0).await {
        Ok(adresse) => HttpResponse::Ok().json(SessionVue { etat: "complete".into(), adresse: adresse.as_str().into() }),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    delete, path = "/api/v1/session", operation_id = "session_fermer", tag = "identite",
    summary = "Fermer sa session",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le cookie de la session fermée, rejoué, est refusé.",
    security(("session" = [])),
    responses(
        (status = 204, description = "Session fermée, cookies effacés"),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
    )
)]
pub async fn fermer(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let sessions = SessionsSqlx::new(etat.pool.clone());
    match (SeDeconnecter { sessions: &sessions }).executer(&ctx.0, maintenant()).await {
        Ok(()) => {
            let mut rep = HttpResponse::NoContent();
            effacer_session(&mut rep);
            rep.finish()
        }
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/mot-de-passe", operation_id = "mot_de_passe_choisir", tag = "identite",
    summary = "Choisir un nouveau mot de passe par un lien à usage unique",
    description = "Le lien est consommé une seule fois ; le verrou du compte est levé et ses sessions sont fermées.",
    request_body(content = NouveauMotDePasseEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0", "mot_de_passe": "un nouveau mot de passe"})),
    responses(
        (status = 204, description = "Mot de passe changé"),
        (status = 400, description = "Mot de passe hors des bornes (12 à 128 caractères), ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le mot de passe doit compter au moins 12 caractères."]})),
        (status = 404, description = "Lien inconnu, échu ou déjà utilisé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn choisir_mot_de_passe(etat: web::Data<AppState>, corps: web::Json<NouveauMotDePasseEntree>) -> HttpResponse {
    let comptes = DepotComptesSqlx::new(etat.pool.clone());
    let liens = LiensSqlx::new(etat.pool.clone());
    let uc = NouveauMotDePasseParLien { comptes: &comptes, liens: &liens, hacheur: hacheur() };
    match uc.executer(&corps.jeton, &corps.mot_de_passe, maintenant()).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(e) => reponse(&e),
    }
}
