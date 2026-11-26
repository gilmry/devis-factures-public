//! Routes du logo de l'entreprise (story S4) : le déposer (ou le remplacer), le relire, le retirer.
//! Protégées (portée `Compte`) : le compte vient de la session, jamais de la requête. Le corps du
//! dépôt est **le fichier lui-même** (`image/png`, `image/jpeg`, `image/webp`), lu par morceaux sous
//! une borne propre à cette route (1 Mio, au lieu des 64 Kio d'un corps JSON) : au-delà, 413 avant de
//! tout lire ; un type annoncé hors liste, 415 avant de rien lire. Le logo est **resservi** avec un
//! type fixe, celui de l'image ré-encodée, jamais celui qu'annonçait le dépôt.
use actix_web::http::header::{self, HeaderValue};
use actix_web::{web, HttpRequest, HttpResponse};
use adaptateurs::image::TraitementImageNatif;
use adaptateurs::logo::DepotLogosSqlx;
use application::logo::{DeposerLogo, ErreurLogo, LireLogo, RetirerLogo};
use domaine::logo::{Logo, RefusLogo, TypeImage, LOGO_OCTETS_MAX};
use serde::Serialize;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// Les octets d'une image (le corps du dépôt, la réponse de la relecture).
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct OctetsImage(#[allow(dead_code)] Vec<u8>);

// Le contrat ne nomme aucun champ comme l'empreinte d'un secret (contrôle `@security` du gate
// `contrat`) : celle de l'image reste interne, citée par les documents émis.
/// Le logo en ligne : son type et ses dimensions (l'image se relit par `logo_lire`).
#[derive(Debug, Serialize, ToSchema)]
pub struct LogoVue {
    /// Type de l'image resservie : PNG (avec transparence) ou JPEG.
    #[schema(example = "image/png")]
    type_image: String,
    #[schema(example = 600, minimum = 1)]
    largeur: u32,
    #[schema(example = 300, minimum = 1)]
    hauteur: u32,
}

impl From<&Logo> for LogoVue {
    fn from(l: &Logo) -> Self {
        Self { type_image: l.type_image.mime().into(), largeur: l.largeur, hauteur: l.hauteur }
    }
}

fn refus(r: &RefusLogo) -> HttpResponse {
    match r {
        RefusLogo::TypeHorsListe(_) => HttpResponse::UnsupportedMediaType().json(Erreur::new("type_non_pris_en_charge", &r.message())),
        RefusLogo::TropLourd => HttpResponse::PayloadTooLarge().json(Erreur::new("corps_trop_gros", &r.message())),
        _ => HttpResponse::BadRequest().json(Erreur::new("corps_invalide", "Le corps de la requête est invalide.").avec_details(vec![r.message()])),
    }
}

#[utoipa::path(
    put, path = "/api/v1/entreprise/logo", operation_id = "logo_deposer", tag = "entreprise",
    summary = "Déposer (ou remplacer) le logo de son entreprise",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le corps est le fichier de l'image (PNG, JPEG ou WebP, 1 Mio au plus), annoncé par Content-Type ; son type réel est lu dans ses octets. L'image est réduite au plus à 600 pixels de côté et ré-encodée sans ses métadonnées (lieu, appareil). Elle remplace le logo précédent ; les documents déjà émis gardent celui de leur émission.",
    security(("session" = [])),
    request_body(content((OctetsImage = "image/png"), (OctetsImage = "image/jpeg"), (OctetsImage = "image/webp")), description = "Le fichier de l'image"),
    responses(
        (status = 200, description = "Logo enregistré", body = LogoVue,
            example = json!({"type_image": "image/png", "largeur": 600, "hauteur": 300})),
        (status = 400, description = "Fichier vide, illisible, qui n'est pas une image, ou déguisé (son type réel n'est pas celui annoncé)", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ce fichier n'est pas une image PNG, JPEG ou WebP."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 413, description = "Fichier plus lourd que 1 Mio", body = Erreur,
            example = json!({"code": "corps_trop_gros", "message": "Le logo ne peut dépasser 1024 Kio."})),
        (status = 415, description = "Type annoncé hors de la liste (PNG, JPEG, WebP)", body = Erreur,
            example = json!({"code": "type_non_pris_en_charge", "message": "Le logo doit être une image PNG, JPEG ou WebP (reçu : « image/svg+xml »)."})),
    )
)]
pub async fn deposer(etat: web::Data<AppState>, ctx: ContexteHttp, req: HttpRequest, corps: web::Payload) -> HttpResponse {
    let mime = req.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if TypeImage::depuis_mime(&mime).is_none() {
        return refus(&RefusLogo::TypeHorsListe(mime.chars().take(60).collect()));
    }
    let annonce = req.headers().get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<usize>().ok());
    if annonce.is_some_and(|n| n > LOGO_OCTETS_MAX) {
        return refus(&RefusLogo::TropLourd);
    }
    let octets = match corps.to_bytes_limited(LOGO_OCTETS_MAX).await {
        Ok(Ok(o)) => o,
        Ok(Err(_)) => return refus(&RefusLogo::Illisible),
        Err(_) => return refus(&RefusLogo::TropLourd),
    };
    let logos = DepotLogosSqlx::new(etat.pool.clone());
    match (DeposerLogo { logos: &logos, traitement: &TraitementImageNatif }).executer(&ctx.0, &mime, &octets).await {
        Ok(l) => HttpResponse::Ok().json(LogoVue::from(&l)),
        Err(ErreurLogo::Refus(r)) => refus(&r),
        Err(ErreurLogo::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/logo", operation_id = "logo_lire", tag = "entreprise",
    summary = "Relire le logo de son entreprise",
    description = "L'image en ligne, avec un type fixe (celui de l'image ré-encodée : PNG ou JPEG). Aucun logo : 404.",
    security(("session" = [])),
    responses(
        (status = 200, description = "L'image du logo", content((OctetsImage = "image/png"), (OctetsImage = "image/jpeg"))),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Aucun logo", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let logos = DepotLogosSqlx::new(etat.pool.clone());
    match (LireLogo { logos: &logos }).executer(&ctx.0).await {
        Ok(l) => HttpResponse::Ok()
            .insert_header((header::CONTENT_TYPE, HeaderValue::from_static(l.type_image.mime())))
            .insert_header((header::CONTENT_DISPOSITION, HeaderValue::from_static("inline")))
            .body(l.octets),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    delete, path = "/api/v1/entreprise/logo", operation_id = "logo_retirer", tag = "entreprise",
    summary = "Retirer le logo de son entreprise",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Les documents déjà émis gardent le logo de leur émission. Aucun logo : 404.",
    security(("session" = [])),
    responses(
        (status = 204, description = "Logo retiré"),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Aucun logo", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn retirer(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let logos = DepotLogosSqlx::new(etat.pool.clone());
    match (RetirerLogo { logos: &logos }).executer(&ctx.0).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(e) => reponse(&e),
    }
}
