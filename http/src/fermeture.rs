//! Routes de la fermeture du compte (story 1.6, FR-009 ; ADR-017) : ce que la fermeture ferait
//! (combien de documents émis seront gardés, combien de temps), puis la fermeture, **confirmée par
//! le mot de passe actuel**. Le propriétaire ne figure dans aucune entrée : c'est celui de la session.
//! L'adresse gardée d'un compte fermé (`adresse_de_contact`) n'est servie par aucune route.

use actix_web::{web, HttpResponse};
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::fermeture::FermeturesSqlx;
use adaptateurs::temps::maintenant;
use application::fermeture::{ApercevoirFermeture, FermerCompte};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::{effacer_session, ContexteHttp};
use crate::erreurs::{reponse, Erreur};
use crate::identite::hacheur;
use crate::AppState;

/// Ce que la fermeture du compte ferait.
#[derive(Serialize, ToSchema)]
pub struct FermetureApercuVue {
    /// Nombre de documents émis (devis envoyés, factures, avoirs) : ils seront gardés, inchangés.
    #[schema(example = 3)]
    documents_emis: u32,
    /// Durée de conservation que le pays de l'entreprise fixe aujourd'hui, en mois ; absente si le
    /// pays n'est pas choisi ou ne la renseigne pas (les documents sont alors gardés sans échéance).
    #[schema(example = 120)]
    #[serde(skip_serializing_if = "Option::is_none")]
    conservation_mois: Option<u32>,
}

/// Confirmer la fermeture : le mot de passe actuel du compte.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FermetureEntree {
    #[schema(example = "un mot de passe assez long", max_length = 128)]
    mot_de_passe: String,
}

#[utoipa::path(
    get, path = "/api/v1/compte/fermeture", operation_id = "compte_fermeture_lire", tag = "identite",
    summary = "Voir ce que la fermeture du compte ferait",
    description = "Rien n'est écrit. Dit combien de documents émis seront gardés, et la durée de conservation que le pays de l'entreprise fixe aujourd'hui. Tout le reste du compte (fiches, brouillons, prestations, liens, messages en attente) serait effacé.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Ce que la fermeture ferait", body = FermetureApercuVue,
            example = json!({"documents_emis": 3, "conservation_mois": 120})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn apercevoir(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let fermetures = FermeturesSqlx::new(etat.pool.clone());
    match (ApercevoirFermeture { fermetures: &fermetures }).executer(&ctx.0).await {
        Ok(a) => HttpResponse::Ok().json(FermetureApercuVue { documents_emis: a.documents_emis, conservation_mois: a.conservation_mois }),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/compte/fermeture", operation_id = "compte_fermer", tag = "identite",
    summary = "Fermer son compte, en donnant son mot de passe actuel",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Définitif : un compte fermé ne se rouvre pas. En une seule fois : toutes les sessions du compte sont fermées, ses liens cessent de valoir, ses messages en attente ne partent pas, ses fiches, brouillons et prestations sont effacés ; les documents émis sont gardés, inchangés, jusqu'à l'échéance de conservation de chacun. Un mot de passe faux compte comme un échec de connexion et ne change rien.",
    security(("session" = [])),
    request_body(content = FermetureEntree, example = json!({"mot_de_passe": "un mot de passe assez long"})),
    responses(
        (status = 204, description = "Compte fermé, cookies effacés"),
        (status = 400, description = "Mot de passe faux ou absent, ou champ inconnu : rien n'a changé", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le mot de passe actuel n'est pas le bon."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 429, description = "Trop d'essais : le compte est verrouillé quelques minutes", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": "Trop d'essais en peu de temps : réessayez plus tard."})),
    )
)]
pub async fn fermer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<FermetureEntree>) -> HttpResponse {
    let comptes = DepotComptesSqlx::new(etat.pool.clone());
    let fermetures = FermeturesSqlx::new(etat.pool.clone());
    let cas = FermerCompte { comptes: &comptes, mots_de_passe: &comptes, fermetures: &fermetures, hacheur: hacheur() };
    match cas.executer(&ctx.0, &corps.mot_de_passe, maintenant()).await {
        Ok(_) => {
            let mut rep = HttpResponse::NoContent();
            effacer_session(&mut rep);
            rep.finish()
        }
        Err(e) => reponse(&e),
    }
}
