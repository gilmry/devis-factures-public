//! Story 5.1 — la version à remettre d'un devis : `GET /api/v1/devis/{id}/fichier`. Le fichier PDF
//! fabriqué par le service depuis l'instantané du devis émis (ADR-012, décision T13), refabriqué à
//! chaque demande, jamais gardé ; le même sert à l'impression (5.2) et à l'enregistrement ou au
//! partage (5.3). Portée « Compte » : un devis d'un autre compte répond comme un absent (404).
use actix_web::http::header::{self, HeaderValue};
use actix_web::{web, HttpResponse};
use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
use application::rendu::{ErreurFichier, ObtenirFichierDevis};
use domaine::rendu::FICHIER_OCTETS_MAX_DEFAUT;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::AppState;

/// Le fichier PDF, en octets (le contrat le décrit comme binaire).
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct OctetsPdf(#[allow(dead_code)] Vec<u8>);

/// La borne de taille d'un fichier (`DF_FICHIER_OCTETS_MAX`, 5 Mo par défaut), lue par l'adaptateur.
pub fn octets_max() -> usize {
    adaptateurs::rendu::octets_max()
}

/// Une borne de taille posée par l'application (`app_data`) : elle prime sur l'environnement. Le
/// serveur n'en pose pas ; le gate `contrat` en pose une petite pour jouer le refus (422).
#[derive(Debug, Clone, Copy)]
pub struct BorneFichier(pub usize);

/// La réponse d'un fichier : PDF, en pièce à enregistrer sous son nom, jamais gardé en cache.
pub fn reponse_fichier(nom: &str, octets: Vec<u8>) -> HttpResponse {
    // Le nom ne porte que des lettres et chiffres ASCII, tiret, point et souligné (domaine::rendu).
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{nom}\"")).unwrap_or(HeaderValue::from_static("attachment"));
    HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, HeaderValue::from_static("application/pdf")))
        .insert_header((header::CONTENT_DISPOSITION, disposition))
        .insert_header((header::CACHE_CONTROL, HeaderValue::from_static("no-store")))
        .body(octets)
}

#[utoipa::path(
    get, path = "/api/v1/devis/{id}/fichier", operation_id = "devis_fichier_obtenir", tag = "devis",
    summary = "Obtenir la version à remettre d'un devis",
    description = "Le fichier PDF du devis émis, fabriqué par le service depuis le contenu figé à l'envoi (identité de l'entreprise et du client, lignes, montants, mentions, logo de l'émission), et lui seul : deux demandes rendent le même fichier, au bit près. Il se nomme `devis-<référence>.pdf`. Le même fichier sert à l'impression, à l'enregistrement et au partage. Un brouillon n'a pas de version à remettre (409, avec le devis en ligne). Un fichier qui dépasserait la taille permise n'est pas fabriqué (422).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    responses(
        (status = 200, description = "Le fichier PDF du devis émis, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsPdf = "application/pdf"))),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le devis est un brouillon : il n'a pas de version à remettre ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::rendu::REFUS_BROUILLON, "en_ligne": {"version": 1, "donnee": {}}})),
        (status = 422, description = "Le fichier dépasserait la taille permise : il n'est pas fabriqué", body = Erreur,
            example = json!({"code": "fichier_trop_lourd", "message": domaine::rendu::refus_trop_lourd(FICHIER_OCTETS_MAX_DEFAUT)})),
    )
)]
pub async fn devis(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let documents = DocumentsARemettreSqlx::new(etat.pool.clone());
    let cas = ObtenirFichierDevis { documents: &documents, rendu: &RenduTypst, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    match cas.executer(&ctx.0, &id).await {
        Ok(f) => reponse_fichier(&f.nom, f.octets),
        Err(ErreurFichier::Refusee(message)) => crate::envoi::conflit(&etat, &ctx.0, &id, &message).await,
        Err(ErreurFichier::TropLourd(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message)),
        Err(ErreurFichier::Application(e)) => reponse(&e),
    }
}
