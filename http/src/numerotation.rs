//! Routes de la numérotation (story 2.3, FR-012) : voir comment ses documents seront numérotés, et
//! régler la forme des numéros si le profil du pays de l'entreprise le permet. Portée « Compte », sans
//! identifiant (une ressource par compte, comme l'identité et le réglage de 2.2). **Aucun numéro ni
//! rang ne se saisit** : la demande ne porte que des préfixes par type de document (champ inconnu
//! refusé) ; le rang vient du compteur, à l'émission. Écrit à neuf.

use actix_web::{web, HttpResponse};
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre as catalogue, DepotReglagesSqlx};
use application::numerotation::{LireNumerotation, ReglerNumerotation, VueNumerotation};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, reponse_ecriture, Erreur, ErreurConflit};
use crate::AppState;

/// La forme des numéros d'un type de document offert par le profil.
#[derive(Serialize, ToSchema)]
pub struct SerieVue {
    /// Clé du type de document (`devis`, `facture`, `facture_acompte`, `avoir`).
    #[serde(rename = "type")]
    #[schema(example = "devis")]
    type_document: String,
    /// Le préfixe réglé ; absent : la forme du socle (une suite par type, sans remise à zéro).
    #[schema(example = "DEV-")]
    prefixe: Option<String>,
    /// Les trois premières références d'une série neuve, pour montrer la forme (aucun rang réel).
    #[schema(example = json!(["DEV-1", "DEV-2", "DEV-3"]))]
    exemples: Vec<String>,
}

/// Comment les documents seront numérotés, sous la version du réglage.
#[derive(Serialize, ToSchema)]
pub struct NumerotationVue {
    #[schema(example = 1)]
    version: u64,
    /// Le pays de l'entreprise est-il choisi ? Sans lui, aucune série ne se lit.
    #[schema(example = true)]
    pays_choisi: bool,
    /// Le profil du pays permet-il un réglage (séries distinctes) ?
    #[schema(example = false)]
    reglable: bool,
    series: Vec<SerieVue>,
}

fn vue(version: u64, v: &VueNumerotation) -> NumerotationVue {
    NumerotationVue {
        version,
        pays_choisi: v.pays_choisi,
        reglable: v.reglable,
        series: v.series.iter().map(|s| SerieVue { type_document: s.type_document.cle().into(), prefixe: s.prefixe.clone(), exemples: s.exemples.clone() }).collect(),
    }
}

/// Un préfixe pour un type de document.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrefixeEntree {
    #[serde(rename = "type")]
    #[schema(example = "devis")]
    type_document: String,
    #[schema(example = "DEV-")]
    prefixe: String,
}

/// Régler la forme de ses numéros : un préfixe par type (aucun : la forme du socle). Rien d'autre.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NumerotationEntree {
    /// Version du réglage dont part l'écriture (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    #[serde(default)]
    prefixes: Vec<PrefixeEntree>,
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/numerotation", operation_id = "numerotation_lire", tag = "entreprise",
    summary = "Voir comment ses documents seront numérotés",
    description = "Sous le profil du pays de l'entreprise, à la date du jour : pour chaque type de document offert, son préfixe éventuel et la forme des premières références ; si le profil permet un réglage ; la version du réglage. Pays non choisi (ou entreprise non décrite) : pays_choisi faux, aucune série.",
    security(("session" = [])),
    responses(
        (status = 200, description = "La numérotation", body = NumerotationVue,
            example = json!({"version": 1, "pays_choisi": true, "reglable": false, "series": [{"type": "devis", "prefixe": null, "exemples": ["1", "2", "3"]}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let (n, r) = (DepotNumerotationSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    let lire = LireNumerotation { numerotations: &n, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() };
    match lire.executer(&ctx.0).await {
        Ok(v) => HttpResponse::Ok().json(vue(v.version.valeur(), &v.donnee)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/entreprise/numerotation", operation_id = "numerotation_regler", tag = "entreprise",
    summary = "Régler la forme de ses numéros, si le profil le permet",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version du réglage : un préfixe par type de document offert. Le profil doit permettre des séries distinctes (sinon 400 : un réglage casserait la suite unique du type) ; un préfixe a de 1 à 8 caractères (lettres capitales, chiffres, tiret, barre oblique, point ; ne finit pas par un chiffre) ; deux types ne partagent pas un préfixe. Le réglage vaut pour les documents émis ensuite ; un document émis garde son numéro. Aucun numéro ni rang ne se saisit (champ inconnu : 400). Version périmée : 409, avec la version en ligne. Pays non choisi : 404.",
    security(("session" = [])),
    request_body(content = NumerotationEntree, example = json!({"version": 1, "prefixes": [{"type": "devis", "prefixe": "DEV-"}]})),
    responses(
        (status = 200, description = "Réglage enregistré, version suivante", body = NumerotationVue,
            example = json!({"version": 2, "pays_choisi": true, "reglable": true, "series": [{"type": "devis", "prefixe": "DEV-", "exemples": ["DEV-1", "DEV-2", "DEV-3"]}]})),
        (status = 400, description = "Réglage que le profil ne permet pas, préfixe hors des bornes, type non offert, préfixe en double, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La règle de votre pays ne permet aucun réglage de la numérotation : une suite par type de document, sans remise à zéro."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Le pays n'est pas encore choisi", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le réglage a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"version": 2, "pays_choisi": true, "reglable": true, "series": []}}})),
    )
)]
pub async fn regler(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<NumerotationEntree>) -> HttpResponse {
    let c = corps.into_inner();
    let (n, r) = (DepotNumerotationSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    let regler = ReglerNumerotation { numerotations: &n, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() };
    let demande: Vec<(String, String)> = c.prefixes.into_iter().map(|p| (p.type_document, p.prefixe)).collect();
    match regler.executer(&ctx.0, c.version, &demande).await {
        Ok(v) => HttpResponse::Ok().json(vue(v.version.valeur(), &v.donnee)),
        Err(refus) => {
            let version = match &refus {
                application::ecriture::RefusEcriture::Conflit(v) => v.version.valeur(),
                application::ecriture::RefusEcriture::Autre(_) => 0,
            };
            reponse_ecriture(&refus, |x| vue(version, x))
        }
    }
}
