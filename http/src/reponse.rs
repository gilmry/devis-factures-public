//! Stories 4.8 et 4.9 — suivre un devis envoyé : noter la réponse du client
//! (`POST /api/v1/devis/{id}/reponse`) et annuler un devis envoyé par erreur
//! (`POST /api/v1/devis/{id}/annulation`, confirmation exigée). Portée « Compte » : un devis d'un
//! autre compte répond exactement comme un devis absent (404). Chaque refus d'état est un 409 qui
//! nomme la raison et porte le devis en ligne. Le contenu et la référence ne changent jamais.
use actix_web::{web, HttpResponse};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::reponse::DepotSuiviSqlx;
use application::devis::LireBrouillon;
use application::reponse::{AnnulerDevis, ErreurSuivi, NoterReponse};
use domaine::reponse::REFUS_DEJA_REPONDU;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::BrouillonVue;
use crate::envoi::{conflit, vue_du_devis};
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::AppState;

/// La réponse notée sur un devis envoyé.
#[derive(Serialize, ToSchema)]
pub struct ReponseVue {
    /// `accepte` ou `refuse`.
    #[schema(example = "accepte")]
    pub(crate) sens: String,
    /// Horodatage du service (ISO-8601, UTC).
    #[schema(example = "2026-11-19T10:00:00Z")]
    pub(crate) notee_le: String,
    /// Story 5.6 : donnée par le client, par le lien et son code (sinon notée par le professionnel).
    #[schema(example = false)]
    pub(crate) par_le_lien: bool,
}

/// Noter la réponse du client : la version du devis que l'écran a montrée, et le sens.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReponseEntree {
    #[schema(example = 2)]
    version: Option<u64>,
    /// `accepte` ou `refuse`.
    #[schema(example = "accepte")]
    sens: String,
}

/// Annuler un devis envoyé : la version que l'écran a montrée, et la confirmation explicite.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnulationEntree {
    #[schema(example = 2)]
    version: Option<u64>,
    /// Doit valoir `true` : l'annulation n'est jamais implicite.
    #[schema(example = true)]
    #[serde(default)]
    confirmation: bool,
}

async fn suite(etat: &AppState, ctx: &ContexteHttp, id: &str, issue: Result<domaine::version::Version, ErreurSuivi>) -> HttpResponse {
    let devis = DepotDevisSqlx::new(etat.pool.clone());
    match issue {
        Ok(_) => match (LireBrouillon { devis: &devis }).executer(&ctx.0, id).await {
            Ok(b) => match vue_du_devis(etat, &ctx.0, &b).await {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => reponse(&e),
            },
            Err(e) => reponse(&e),
        },
        Err(ErreurSuivi::Refusee(message)) => conflit(etat, &ctx.0, id, &message).await,
        Err(ErreurSuivi::Application(e)) => reponse(&e),
    }
}

const EXEMPLE_REPONDU: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 3, "etat": "accepte", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "validite": "2026-12-31", "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-20T09:00:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": false, "envoi": {"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "reference": "D-1", "emis_le": "2026-11-19", "expire": false, "reponse": {"sens": "accepte", "notee_le": "2026-11-20T09:00:00Z", "par_le_lien": false}}}"#;

const EXEMPLE_ANNULE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 3, "etat": "annule", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "validite": "2026-12-31", "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-20T09:00:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": false, "envoi": {"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "reference": "D-1", "emis_le": "2026-11-19", "expire": false, "reponse": null}}"#;

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/reponse", operation_id = "devis_noter_reponse", tag = "devis",
    summary = "Noter la réponse du client à un devis envoyé",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version que l'écran a montrée : un devis envoyé, pas expiré, passe à « accepté » ou « refusé » ; la réponse est gardée en ajout seul (sens, date et heure du service, notée par le professionnel, document émis concerné). Un brouillon, un devis expiré, déjà répondu, annulé ou converti : refus nommé, rien n'est noté.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    request_body(content = ReponseEntree, example = json!({"version": 2, "sens": "accepte"})),
    responses(
        (status = 200, description = "Réponse notée : le devis, son nouvel état, sa réponse", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_REPONDU).unwrap())),
        (status = 400, description = "Version absente ou nulle, sens inconnu, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [application::reponse::MESSAGE_SENS_INCONNU]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'état du devis ne le permet pas, ou il a changé entre-temps : rien n'est noté ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": REFUS_DEJA_REPONDU, "en_ligne": {"version": 3, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_REPONDU).unwrap()}})),
    )
)]
pub async fn noter(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<ReponseEntree>) -> HttpResponse {
    let p = etat.pool.clone();
    let (devis, etats, suivi) = (DepotDevisSqlx::new(p.clone()), DepotEnvoiSqlx::new(p.clone()), DepotSuiviSqlx::new(p));
    let cas = NoterReponse { devis: &devis, etats: &etats, suivi: &suivi, aujourd_hui: adaptateurs::profils::date_du_jour() };
    let issue = cas.executer(&ctx.0, &id, corps.version, &corps.sens).await;
    suite(&etat, &ctx, &id, issue).await
}

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/annulation", operation_id = "devis_annuler", tag = "devis",
    summary = "Annuler un devis envoyé",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Confirmation exigée. Depuis la version que l'écran a montrée : un devis envoyé, expiré ou non, passe à « annulé » ; il reste consultable, sa référence et son document émis sont gardés. Un brouillon ne s'annule pas (il se supprime) ; un devis répondu, annulé ou converti non plus : refus nommé.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    request_body(content = AnnulationEntree, example = json!({"version": 2, "confirmation": true})),
    responses(
        (status = 200, description = "Devis annulé : toujours lisible, sa référence gardée", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_ANNULE).unwrap())),
        (status = 400, description = "Version absente ou nulle, annulation non confirmée, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [application::reponse::MESSAGE_NON_CONFIRMEE]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'état du devis ne le permet pas (un brouillon se supprime), ou il a changé entre-temps : rien n'est annulé ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::reponse::REFUS_ANNULE, "en_ligne": {"version": 3, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_ANNULE).unwrap()}})),
    )
)]
pub async fn annuler(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<AnnulationEntree>) -> HttpResponse {
    let p = etat.pool.clone();
    let (etats, suivi) = (DepotEnvoiSqlx::new(p.clone()), DepotSuiviSqlx::new(p));
    let issue = AnnulerDevis { etats: &etats, suivi: &suivi }.executer(&ctx.0, &id, corps.version, corps.confirmation).await;
    suite(&etat, &ctx, &id, issue).await
}
