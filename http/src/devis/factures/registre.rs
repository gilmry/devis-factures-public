//! Story 6.8 — le registre des avoirs : le lire sur une période, l'exporter (CSV structuré, PDF
//! imprimable), identiques au registre affiché. Portée « Compte » : limité aux avoirs du compte,
//! réservé au propriétaire. Un profil qui n'exige pas de registre ne le propose pas (`exige` faux ; son export : 422).
use actix_web::http::header::{self, HeaderValue};
use actix_web::{web, HttpResponse};
use adaptateurs::registre_avoirs::DepotRegistreAvoirsSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use adaptateurs::rendu::RenduTypst;
use application::identite::Contexte;
use application::registre_avoirs::{imprimable, LireRegistreAvoirs};
use domaine::registre_avoirs::{csv, Registre};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur};
use crate::fichier::{reponse_fichier, OctetsPdf};
use crate::AppState;

/// Le registre affiché : les libellés des colonnes (du profil, dans son ordre) et une ligne de cases
/// par avoir émis ; une donnée non collectée : « non collectée ».
#[derive(Serialize, ToSchema)]
pub struct RegistreVue {
    /// Le profil exige-t-il un registre des avoirs ? Faux : il n'est pas proposé, rien d'autre.
    exige: bool,
    #[schema(example = "2026-11-01")]
    du: String,
    #[schema(example = "2026-11-30")]
    au: String,
    colonnes: Vec<String>,
    lignes: Vec<Vec<String>>,
}

impl From<Registre> for RegistreVue {
    fn from(r: Registre) -> Self {
        Self { exige: r.exige, du: r.du, au: r.au, colonnes: r.colonnes, lignes: r.lignes }
    }
}

/// La période du registre (bornes comprises).
#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PeriodeParam {
    /// Premier jour (AAAA-MM-JJ) ; absent : depuis le premier avoir.
    du: Option<String>,
    /// Dernier jour (AAAA-MM-JJ) ; absent : jusqu'au dernier.
    au: Option<String>,
}

/// La période et la forme du fichier.
#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct FichierRegistreParam {
    du: Option<String>,
    au: Option<String>,
    /// `csv` (structuré) ou `pdf` (imprimable).
    forme: String,
}

/// Le fichier CSV, en octets (le contrat le décrit comme binaire).
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct OctetsCsv(#[allow(dead_code)] Vec<u8>);

async fn lu(etat: &AppState, ctx: &Contexte, du: Option<&str>, au: Option<&str>) -> Result<Registre, application::ErreurApplication> {
    let (reglages, avoirs) = (DepotReglagesSqlx::new(etat.pool.clone()), DepotRegistreAvoirsSqlx::new(etat.pool.clone()));
    LireRegistreAvoirs { catalogue: catalogue_livre(), reglages: &reglages, avoirs: &avoirs, date: adaptateurs::profils::date_du_jour() }.executer(ctx, du, au).await
}

const EXEMPLE: &str = r#"{"exige": true, "du": "2026-11-01", "au": "2026-11-30", "colonnes": ["Dates et références", "Motif", "Pièces"], "lignes": [["avoir A-1 du 2026-11-21 ; facture F-3 du 2026-11-20", "Erreur de quantité", "non collectée"]]}"#;

#[utoipa::path(
    get, path = "/api/v1/avoirs/registre", operation_id = "avoirs_registre_lire", tag = "factures",
    summary = "Lire le registre des avoirs",
    description = "Story 6.8 : quand la règle du pays de l'entreprise l'exige (P13), une ligne par avoir émis du compte dans la période (bornes comprises), le plus ancien d'abord ; les colonnes du profil dans son ordre, tirées des instantanés seuls (une fiche client modifiée depuis ne change rien) ; une donnée que le service ne collecte pas (R9 : pièces) est marquée « non collectée ». Période absente : tout le registre. Un profil qui n'exige pas de registre (ou aucun pays choisi) ne le propose pas : `exige` faux, rien d'autre.",
    security(("session" = [])),
    params(PeriodeParam),
    responses(
        (status = 200, description = "Le registre", body = RegistreVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 400, description = "Période mal formée ou à l'envers, paramètre absent ou inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::registre_avoirs::MESSAGE_PERIODE]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp, q: web::Query<PeriodeParam>) -> HttpResponse {
    match lu(&etat, &ctx.0, q.du.as_deref(), q.au.as_deref()).await {
        Ok(r) => HttpResponse::Ok().json(RegistreVue::from(r)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/avoirs/registre/fichier", operation_id = "avoirs_registre_fichier_obtenir", tag = "factures",
    summary = "Exporter le registre des avoirs",
    description = "Story 6.8 : le registre de la période, identique au registre affiché, en fichier structuré (`forme=csv` : séparateur `;`, guillemets doublés, UTF-8) ou imprimable (`forme=pdf`, par le moteur de rendu des documents). En pièce à enregistrer, `Cache-Control: no-store`. Réservé au propriétaire du compte.",
    security(("session" = [])),
    params(FichierRegistreParam),
    responses(
        (status = 200, description = "Le fichier du registre (`Content-Disposition: attachment`)", content((OctetsCsv = "text/csv"), (OctetsPdf = "application/pdf"))),
        (status = 400, description = "Période mal formée, forme inconnue, paramètre absent ou inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La forme du fichier est « csv » ou « pdf »."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 422, description = "Le profil n'exige pas de registre des avoirs", body = Erreur,
            example = json!({"code": application::registre_avoirs::CODE_NON_EXIGE, "message": domaine::registre_avoirs::MESSAGE_NON_EXIGE})),
    )
)]
pub async fn fichier(etat: web::Data<AppState>, ctx: ContexteHttp, q: web::Query<FichierRegistreParam>) -> HttpResponse {
    if q.forme != "csv" && q.forme != "pdf" {
        return reponse(&application::ErreurApplication::Validation(vec!["La forme du fichier est « csv » ou « pdf ».".into()]));
    }
    let r = match lu(&etat, &ctx.0, q.du.as_deref(), q.au.as_deref()).await.and_then(|r| application::registre_avoirs::exportable(&r).map(|()| r)) {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let nom = format!("registre-avoirs-{}-{}.{}", r.du, r.au, q.forme);
    if q.forme == "csv" {
        let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{nom}\"")).unwrap_or(HeaderValue::from_static("attachment"));
        return HttpResponse::Ok()
            .insert_header((header::CONTENT_TYPE, HeaderValue::from_static("text/csv; charset=utf-8")))
            .insert_header((header::CONTENT_DISPOSITION, disposition))
            .insert_header((header::CACHE_CONTROL, HeaderValue::from_static("no-store")))
            .body(csv(&r));
    }
    match imprimable(&RenduTypst, &r).await {
        Ok(o) => reponse_fichier(&nom, o),
        Err(e) => reponse(&e),
    }
}
