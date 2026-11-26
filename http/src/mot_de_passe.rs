//! Routes du mot de passe (story 1.3) : demander un lien quand on l'a oublié (adresse seule,
//! **réponse toujours identique**) ; changer le sien depuis « Mon compte », en donnant l'actuel.
//! Choisir le nouveau mot de passe par le lien reste la route de S0.8 (`POST /api/v1/mot-de-passe`).
//! Écrit à neuf ; le propriétaire ne figure dans aucune entrée.

use actix_web::{web, HttpResponse};
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::mot_de_passe::OublisSqlx;
use adaptateurs::temps::maintenant;
use application::mot_de_passe::{ChangerMotDePasse, MotDePasseOublie};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur};
use crate::identite::hacheur;
use crate::AppState;

/// Demander un lien pour choisir un nouveau mot de passe : l'adresse seule.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OubliEntree {
    #[schema(example = "awa@exemple.invalid", max_length = 254)]
    adresse: String,
}

/// Changer son mot de passe : l'actuel, puis le nouveau (12 à 128 caractères).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangementEntree {
    #[schema(example = "un mot de passe assez long", max_length = 128)]
    actuel: String,
    #[schema(example = "un nouveau mot de passe", min_length = 12, max_length = 128)]
    nouveau: String,
}

#[utoipa::path(
    post, path = "/api/v1/mot-de-passe/oublie", operation_id = "mot_de_passe_oublie", tag = "identite",
    summary = "Demander un lien pour choisir un nouveau mot de passe",
    description = "L'adresse seule. La réponse est toujours la même, que l'adresse ait un compte ou non : si elle a un compte actif, un message part avec un lien à usage unique, valable une heure ; les liens précédents cessent de valoir. Au plus un message par adresse toutes les 15 minutes, et cinq par 24 heures : au-delà, la réponse ne change pas et rien ne part.",
    request_body(content = OubliEntree, example = json!({"adresse": "awa@exemple.invalid"})),
    responses(
        (status = 202, description = "Demande reçue (réponse unique)"),
        (status = 400, description = "Adresse vide ou mal formée, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["L'adresse électronique n'est pas valide."]})),
        (status = 503, description = "Service momentanément indisponible (base, ou adresse publique du service non configurée)", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn oublie(etat: web::Data<AppState>, corps: web::Json<OubliEntree>) -> HttpResponse {
    let oublis = OublisSqlx::new(etat.pool.clone());
    let uc = MotDePasseOublie { oublis: &oublis, base: etat.adresse_publique.as_deref() };
    match uc.executer(&corps.adresse, maintenant()).await {
        Ok(depose) => {
            if depose.is_some() {
                etat.postier.signaler();
            }
            HttpResponse::Accepted().finish()
        }
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/compte/mot-de-passe", operation_id = "mot_de_passe_changer", tag = "identite",
    summary = "Changer son mot de passe, en donnant l'actuel",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le nouveau mot de passe remplace l'ancien ; les autres sessions du compte sont fermées, celle-ci reste ouverte. Un mot de passe actuel faux compte comme un échec de connexion : au cinquième, le compte est verrouillé quelques minutes.",
    security(("session" = [])),
    request_body(content = ChangementEntree, example = json!({"actuel": "un mot de passe assez long", "nouveau": "un nouveau mot de passe"})),
    responses(
        (status = 204, description = "Mot de passe changé"),
        (status = 400, description = "Mot de passe actuel faux ou absent, nouveau hors des bornes (12 à 128 caractères), ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le mot de passe actuel n'est pas le bon."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 429, description = "Trop d'essais : le compte est verrouillé quelques minutes", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": "Trop d'essais en peu de temps : réessayez plus tard."})),
    )
)]
pub async fn changer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<ChangementEntree>) -> HttpResponse {
    let comptes = DepotComptesSqlx::new(etat.pool.clone());
    let uc = ChangerMotDePasse { comptes: &comptes, changements: &comptes, hacheur: hacheur() };
    match uc.executer(&ctx.0, &corps.actuel, &corps.nouveau, maintenant()).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(e) => reponse(&e),
    }
}
