//! Routes de l'identité de l'entreprise (story 2.1) : la lire, l'enregistrer. Protégées (portée
//! `Compte`) : le compte vient de la session, jamais du corps (un champ « compte » est inconnu,
//! donc refusé). Écrit à neuf sur les écritures sûres de S0.12.

use actix_web::{web, HttpResponse};
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use domaine::ecriture::Versionnee;
use domaine::entreprise::{self as metier, Entreprise, SaisieEntreprise};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, reponse_ecriture, Erreur, ErreurConflit};
use crate::AppState;

/// L'identité de l'entreprise, telle qu'elle est en ligne (sans sa version : celle d'un conflit la
/// porte à côté). Un champ facultatif non rempli est une chaîne vide.
#[derive(Debug, Serialize, ToSchema)]
pub struct IdentiteEntreprise {
    #[schema(example = "Atelier Moussa", max_length = 100)]
    nom: String,
    #[schema(example = "Entreprise individuelle", max_length = 100)]
    forme: String,
    #[schema(example = "Couture et retouches", max_length = 100)]
    activite: String,
    /// Deux ou trois lignes permises.
    #[schema(example = "Rue des essais, porte 4", max_length = 200)]
    adresse: String,
    #[schema(example = "Ville d'essai", max_length = 100)]
    ville: String,
    #[schema(example = "+000 00 00 00 00", max_length = 30)]
    telephone: String,
    /// Adresse électronique de l'entreprise (254 octets au plus).
    #[schema(example = "atelier@exemple.invalid", max_length = 254)]
    courriel: String,
}

impl From<&Entreprise> for IdentiteEntreprise {
    fn from(e: &Entreprise) -> Self {
        Self {
            nom: e.nom().into(),
            forme: e.forme().into(),
            activite: e.activite().into(),
            adresse: e.adresse().into(),
            ville: e.ville().into(),
            telephone: e.telephone().into(),
            courriel: e.courriel().into(),
        }
    }
}

/// L'identité de l'entreprise et sa version en ligne (celle dont repartir pour la modifier).
#[derive(Debug, Serialize, ToSchema)]
pub struct EntrepriseVue {
    #[schema(example = 1, minimum = 1)]
    version: u64,
    identite: IdentiteEntreprise,
}

impl From<&Versionnee<Entreprise>> for EntrepriseVue {
    fn from(v: &Versionnee<Entreprise>) -> Self {
        Self { version: v.version.valeur(), identite: IdentiteEntreprise::from(&v.donnee) }
    }
}

/// Enregistrer l'identité de l'entreprise. `version` : celle dont part la modification ; absente
/// pour la première saisie. Seul le nom est obligatoire ; un champ absent vaut vide.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EntrepriseEntree {
    #[schema(example = 1)]
    #[serde(default)]
    version: Option<u64>,
    #[schema(example = "Atelier Moussa", max_length = 100)]
    nom: String,
    #[schema(example = "Entreprise individuelle", max_length = 100)]
    #[serde(default)]
    forme: String,
    #[schema(example = "Couture et retouches", max_length = 100)]
    #[serde(default)]
    activite: String,
    #[schema(example = "Rue des essais, porte 4", max_length = 200)]
    #[serde(default)]
    adresse: String,
    #[schema(example = "Ville d'essai", max_length = 100)]
    #[serde(default)]
    ville: String,
    #[schema(example = "+000 00 00 00 00", max_length = 30)]
    #[serde(default)]
    telephone: String,
    #[schema(example = "atelier@exemple.invalid", max_length = 254)]
    #[serde(default)]
    courriel: String,
}

/// Les bornes du contrat (`maxLength`) sont celles du domaine : vérifié par un test.
pub const BORNES: [(&str, usize); 7] = [
    ("nom", metier::NOM_MAX),
    ("forme", metier::FORME_MAX),
    ("activite", metier::ACTIVITE_MAX),
    ("adresse", metier::ADRESSE_MAX),
    ("ville", metier::VILLE_MAX),
    ("telephone", metier::TELEPHONE_MAX),
    ("courriel", metier::COURRIEL_MAX),
];

#[utoipa::path(
    get, path = "/api/v1/entreprise", operation_id = "entreprise_lire", tag = "entreprise",
    summary = "Lire l'identité de son entreprise",
    description = "Celle du compte de la session, avec sa version. Aucune encore : 404.",
    security(("session" = [])),
    responses(
        (status = 200, description = "L'identité en ligne", body = EntrepriseVue,
            example = json!({"version": 1, "identite": {"nom": "Atelier Moussa", "forme": "Entreprise individuelle", "activite": "Couture et retouches", "adresse": "Rue des essais, porte 4", "ville": "Ville d'essai", "telephone": "+000 00 00 00 00", "courriel": "atelier@exemple.invalid"}})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Aucune identité encore enregistrée", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let depot = DepotEntreprisesSqlx::new(etat.pool.clone());
    match (LireEntreprise { depot: &depot }).executer(&ctx.0).await {
        Ok(v) => HttpResponse::Ok().json(EntrepriseVue::from(&v)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/entreprise", operation_id = "entreprise_enregistrer", tag = "entreprise",
    summary = "Enregistrer l'identité de son entreprise",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Sans `version`, première saisie ; avec, la modification part de cette version. Si l'identité a changé ailleurs entre-temps, rien n'est écrasé : 409 avec la version en ligne. Enregistrer sans changement n'écrit rien.",
    security(("session" = [])),
    request_body(content = EntrepriseEntree, example = json!({"version": 1, "nom": "Atelier Moussa", "forme": "Entreprise individuelle", "activite": "Couture et retouches", "adresse": "Rue des essais, porte 4", "ville": "Ville d'essai", "telephone": "+000 00 00 00 00", "courriel": "atelier@exemple.invalid"})),
    responses(
        (status = 200, description = "Identité enregistrée (ou inchangée)", body = EntrepriseVue,
            example = json!({"version": 2, "identite": {"nom": "Atelier Moussa", "forme": "Entreprise individuelle", "activite": "Couture et retouches", "adresse": "Rue des essais, porte 4", "ville": "Ville d'essai", "telephone": "+000 00 00 00 00", "courriel": "atelier@exemple.invalid"}})),
        (status = 400, description = "Saisie refusée (nom vide, texte trop long, adresse mal formée), ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le nom de l'entreprise est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Modification d'une identité qui n'existe pas", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'identité a changé ailleurs : rien n'est écrasé, voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"nom": "Atelier Moussa", "forme": "", "activite": "", "adresse": "", "ville": "", "telephone": "", "courriel": ""}}})),
    )
)]
pub async fn enregistrer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<EntrepriseEntree>) -> HttpResponse {
    let depot = DepotEntreprisesSqlx::new(etat.pool.clone());
    let c = corps.into_inner();
    let saisie = SaisieEntreprise {
        nom: c.nom,
        forme: c.forme,
        activite: c.activite,
        adresse: c.adresse,
        ville: c.ville,
        telephone: c.telephone,
        courriel: c.courriel,
    };
    match (EnregistrerEntreprise { depot: &depot }).executer(&ctx.0, c.version, &saisie).await {
        Ok(v) => HttpResponse::Ok().json(EntrepriseVue::from(&v)),
        Err(refus) => reponse_ecriture(&refus, |e: &Entreprise| IdentiteEntreprise::from(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @edge — chaque borne du contrat (maxLength, entrée et vue) est celle du domaine
    fn bornes_du_contrat_et_du_domaine() {
        let doc: serde_json::Value = serde_json::from_str(&crate::openapi::document()).unwrap();
        for schema in ["EntrepriseEntree", "IdentiteEntreprise"] {
            for (champ, max) in BORNES {
                let lu = &doc["components"]["schemas"][schema]["properties"][champ]["maxLength"];
                assert_eq!(lu.as_u64(), Some(max as u64), "{schema}.{champ}");
            }
        }
    }
}
