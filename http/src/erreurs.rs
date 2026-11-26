//! Enveloppe d'erreur unique et traduction des erreurs vers HTTP — **une seule fois**, ici
//! (architecture, Couche 3 : « traduction des erreurs »).
//!
//! Reprise de Carnet (`http-a/src/erreurs.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduite** : retirés les cas propres au modèle de Carnet (droits, second facteur, délégations,
//! offres, propositions, liens expirés en 410, invariants numérotés en 422), la réponse 413 des
//! fichiers et la réponse 405 tirée du catalogue des routes (le catalogue arrive avec S0.6) ; la
//! description du schéma au contrat (`ToSchema`) est revenue avec S0.6. Ajoutés : 429 et 503 (codes de
//! l'architecture), refus d'un corps trop gros (413) et d'un type annoncé inattendu (415) **avant
//! tout travail**.

use actix_web::error::{InternalError, JsonPayloadError};
use actix_web::{web, HttpRequest, HttpResponse};
use application::ecriture::RefusEcriture;
use application::ErreurApplication;
use serde::Serialize;
use utoipa::ToSchema;

/// Taille maximale d'un corps JSON accepté (64 Kio) : bien au-delà d'une saisie du produit, bien
/// en deçà de ce qui coûterait sur un réseau lent. Refus avant toute lecture du contenu.
pub const CORPS_MAX: usize = 64 * 1024;

/// `Erreur{code, message, details}` — la seule forme d'erreur que l'API renvoie.
#[derive(Debug, Serialize, ToSchema)]
pub struct Erreur {
    /// Code stable, en `snake_case` : `corps_invalide`, `validation_champ_inconnu`,
    /// `non_authentifie`, `introuvable`, `conflit`, `corps_trop_gros`, `type_non_pris_en_charge`,
    /// `trop_de_requetes`, `indisponible`, `erreur_interne`.
    #[schema(example = "introuvable")]
    pub code: String,
    /// Message en français, destiné à l'utilisateur.
    #[schema(example = "Ressource introuvable.")]
    pub message: String,
    /// Détails (un par champ ou par règle), vide si aucun.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<String>,
}

impl Erreur {
    pub fn new(code: &str, message: &str) -> Self {
        Self { code: code.to_string(), message: message.to_string(), details: Vec::new() }
    }

    pub fn avec_details(mut self, details: Vec<String>) -> Self {
        self.details = details;
        self
    }
}

/// Traduction d'une erreur de cas d'usage en réponse HTTP (codes de l'architecture, Couche 3).
pub fn reponse(err: &ErreurApplication) -> HttpResponse {
    match err {
        ErreurApplication::Validation(details) => HttpResponse::BadRequest()
            .json(Erreur::new("corps_invalide", "Le corps de la requête est invalide.").avec_details(details.clone())),
        ErreurApplication::NonIdentifie => {
            HttpResponse::Unauthorized().json(Erreur::new("non_authentifie", "Authentification requise."))
        }
        ErreurApplication::Introuvable => {
            HttpResponse::NotFound().json(Erreur::new("introuvable", "Ressource introuvable."))
        }
        ErreurApplication::Conflit(message) => HttpResponse::Conflict().json(Erreur::new("conflit", message)),
        ErreurApplication::TropDEssais => HttpResponse::TooManyRequests()
            .json(Erreur::new("trop_de_requetes", "Trop d'essais en peu de temps : réessayez plus tard.")),
        ErreurApplication::Indisponible => HttpResponse::ServiceUnavailable()
            .json(Erreur::new("indisponible", "Le service est momentanément indisponible.")),
        // Rien du détail ne part vers le client ; le journal ne garde que la catégorie (il ne doit
        // contenir aucune donnée personnelle, et le message d'une base peut en citer une).
        ErreurApplication::Depot(_) => {
            eprintln!("erreur interne : panne de la persistance");
            HttpResponse::InternalServerError().json(Erreur::new("erreur_interne", "Erreur interne."))
        }
        ErreurApplication::Refusee { code, message } => HttpResponse::UnprocessableEntity().json(Erreur::new(code, message)),
    }
}

/// Version en ligne d'une donnée, renvoyée avec un conflit (S0.12, ADR-009) : l'écran montre les
/// deux versions, la sienne et celle-ci, et le professionnel garde l'une ou l'autre.
#[derive(Debug, Serialize, ToSchema)]
pub struct EnLigne {
    /// Version en ligne : celle dont repartir pour garder sa propre saisie.
    #[schema(example = 3)]
    pub version: u64,
    /// La donnée telle qu'elle est en ligne, sous la forme de sa vue (celle que rend sa lecture).
    #[schema(value_type = Object)]
    pub donnee: serde_json::Value,
}

/// `ErreurConflit{code, message, en_ligne}` — le 409 d'une écriture refusée : la forme de `Erreur`,
/// plus la version en ligne, **du seul compte qui écrit**.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErreurConflit {
    #[schema(example = "conflit")]
    pub code: String,
    #[schema(example = "La donnée a changé entre-temps : voici la version en ligne.")]
    pub message: String,
    pub en_ligne: EnLigne,
}

pub const MESSAGE_CONFLIT: &str = "La donnée a changé entre-temps : voici la version en ligne.";

/// Traduction d'un refus d'écriture (S0.12) : un conflit devient 409 avec la version en ligne, mise
/// sous la forme de sa vue par `vue` ; tout autre refus suit `reponse`.
pub fn reponse_ecriture<T, V: Serialize>(refus: &RefusEcriture<T>, vue: impl Fn(&T) -> V) -> HttpResponse {
    match refus {
        RefusEcriture::Conflit(en_ligne) => match serde_json::to_value(vue(&en_ligne.donnee)) {
            Ok(donnee) => HttpResponse::Conflict().json(ErreurConflit {
                code: "conflit".into(),
                message: MESSAGE_CONFLIT.into(),
                en_ligne: EnLigne { version: en_ligne.version.valeur(), donnee },
            }),
            Err(_) => reponse(&ErreurApplication::Depot("vue du conflit".into())),
        },
        RefusEcriture::Autre(e) => reponse(e),
    }
}

/// Même traduction, sous la forme qu'attend un extracteur actix.
pub fn vers_actix(err: ErreurApplication) -> actix_web::Error {
    InternalError::from_response("", reponse(&err)).into()
}

/// Désérialisation stricte des corps JSON. Les DTO d'entrée portent `#[serde(deny_unknown_fields)]` :
/// un champ inconnu vaut **400 `validation_champ_inconnu`** ; un corps trop gros, **413** ; un type
/// annoncé autre que JSON, **415** ; tout autre corps illisible, 400 `corps_invalide`. Ces refus ont
/// lieu dans l'extracteur, **avant** le cas d'usage.
pub fn config_json() -> web::JsonConfig {
    web::JsonConfig::default().limit(CORPS_MAX).error_handler(|err: JsonPayloadError, _req: &HttpRequest| {
        let (statut, corps) = match &err {
            JsonPayloadError::OverflowKnownLength { .. } | JsonPayloadError::Overflow { .. } => (
                actix_web::http::StatusCode::PAYLOAD_TOO_LARGE,
                Erreur::new("corps_trop_gros", "Le corps de la requête dépasse la taille permise.")
                    .avec_details(vec![format!("limite : {CORPS_MAX} octets")]),
            ),
            JsonPayloadError::ContentType => (
                actix_web::http::StatusCode::UNSUPPORTED_MEDIA_TYPE,
                Erreur::new("type_non_pris_en_charge", "Le corps de la requête doit être du JSON (application/json)."),
            ),
            autre => {
                let detail = autre.to_string();
                let e = if detail.contains("unknown field") {
                    Erreur::new("validation_champ_inconnu", "Le corps de la requête porte un champ inconnu.")
                } else {
                    Erreur::new("corps_invalide", "Le corps de la requête est invalide.")
                };
                (actix_web::http::StatusCode::BAD_REQUEST, e.avec_details(vec![detail]))
            }
        };
        InternalError::from_response(err, HttpResponse::build(statut).json(corps)).into()
    })
}

/// Paramètres de requête stricts : paramètre inconnu → 400 `validation_champ_inconnu`.
pub fn config_query() -> web::QueryConfig {
    web::QueryConfig::default().error_handler(|err, _req: &HttpRequest| {
        let detail = err.to_string();
        let mut e = if detail.contains("unknown field") {
            Erreur::new("validation_champ_inconnu", "La requête porte un paramètre inconnu.")
        } else {
            Erreur::new("corps_invalide", "Les paramètres de la requête sont invalides.")
        };
        e.details.push(detail);
        InternalError::from_response(err, HttpResponse::BadRequest().json(e)).into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{body::to_bytes, test, App};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    async fn corps(r: HttpResponse) -> (u16, serde_json::Value) {
        let statut = r.status().as_u16();
        let octets = to_bytes(r.into_body()).await.unwrap();
        (statut, serde_json::from_slice(&octets).unwrap())
    }

    #[actix_web::test] // @happy — chaque erreur d'application a son code HTTP et son code stable
    async fn chaque_erreur_traduite() {
        let cas = [
            (ErreurApplication::Validation(vec!["x".into()]), 400, "corps_invalide"),
            (ErreurApplication::NonIdentifie, 401, "non_authentifie"),
            (ErreurApplication::Introuvable, 404, "introuvable"),
            (ErreurApplication::Conflit("La donnée a changé.".into()), 409, "conflit"),
            (ErreurApplication::TropDEssais, 429, "trop_de_requetes"),
            (ErreurApplication::Indisponible, 503, "indisponible"),
            (ErreurApplication::Depot("panne".into()), 500, "erreur_interne"),
            (ErreurApplication::Refusee { code: "client_archive", message: "Ce client est archivé.".into() }, 422, "client_archive"),
        ];
        for (erreur, statut, code) in cas {
            let (s, v) = corps(reponse(&erreur)).await;
            assert_eq!(s, statut, "{erreur:?}");
            assert_eq!(v["code"], code, "{erreur:?}");
            let message = v["message"].as_str().unwrap();
            assert!(!message.is_empty() && message.ends_with('.'), "message en français, une phrase : {message}");
        }
    }

    #[derive(Serialize)]
    struct VueFiche {
        nom: String,
    }
    fn versionnee(nom: &str, version: u64) -> domaine::ecriture::Versionnee<String> {
        domaine::ecriture::Versionnee { donnee: nom.into(), version: domaine::version::Version::depuis(version).unwrap() }
    }
    fn vue(nom: &String) -> VueFiche {
        VueFiche { nom: nom.clone() }
    }

    #[actix_web::test] // @happy — conflit d'écriture : 409, code stable, version en ligne et sa vue (S0.12)
    async fn conflit_renvoie_la_version_en_ligne() {
        let (s, v) = corps(reponse_ecriture(&RefusEcriture::Conflit(versionnee("en ligne", 3)), vue)).await;
        assert_eq!(s, 409);
        assert_eq!(v, serde_json::json!({"code": "conflit", "message": MESSAGE_CONFLIT, "en_ligne": {"version": 3, "donnee": {"nom": "en ligne"}}}));
    }

    #[actix_web::test] // @edge — introuvable (404) reste distinct du conflit (409), sans version en ligne
    async fn introuvable_distinct_du_conflit() {
        let (s, v) = corps(reponse_ecriture::<String, VueFiche>(&RefusEcriture::Autre(ErreurApplication::Introuvable), vue)).await;
        assert_eq!(s, 404);
        assert_eq!(v["code"], "introuvable");
        assert!(v.get("en_ligne").is_none());
    }

    #[actix_web::test] // @negative — refus de saisie d'une écriture : 400, chaque règle listée
    async fn refus_de_saisie_d_une_ecriture() {
        let e = RefusEcriture::<String>::Autre(ErreurApplication::Validation(vec![application::ecriture::MESSAGE_SANS_VERSION.into()]));
        let (s, v) = corps(reponse_ecriture(&e, vue)).await;
        assert_eq!(s, 400);
        assert_eq!(v["details"], serde_json::json!([application::ecriture::MESSAGE_SANS_VERSION]));
    }

    #[actix_web::test] // @edge — plusieurs erreurs de validation à la fois : toutes listées
    async fn validations_toutes_listees() {
        let e = ErreurApplication::Validation(vec!["Le nom est obligatoire.".into(), "La date est impossible.".into()]);
        let (_, v) = corps(reponse(&e)).await;
        assert_eq!(v["details"], serde_json::json!(["Le nom est obligatoire.", "La date est impossible."]));
    }

    #[actix_web::test] // @security — une erreur interne ne montre ni requête SQL, ni chemin, ni pile
    async fn erreur_interne_sans_detail() {
        let detail = "error returned from database: SELECT * FROM compte WHERE adresse = 'a@b.fr' \
                      at /app/adaptateurs/src/lib.rs:82 panicked at stack backtrace";
        let r = reponse(&ErreurApplication::Depot(detail.into()));
        let octets = to_bytes(r.into_body()).await.unwrap();
        let texte = String::from_utf8(octets.to_vec()).unwrap();
        assert_eq!(texte, r#"{"code":"erreur_interne","message":"Erreur interne."}"#);
    }

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code)]
    struct Entree {
        nom: String,
    }

    /// Une route d'essai qui compte ses appels : un refus « avant tout travail » ne l'atteint pas.
    async fn appel(corps_requete: test::TestRequest) -> (u16, serde_json::Value, usize) {
        let appels = Arc::new(AtomicUsize::new(0));
        let compteur = appels.clone();
        let app = test::init_service(App::new().app_data(config_json()).route(
            "/essai",
            web::post().to(move |_: web::Json<Entree>| {
                let c = compteur.clone();
                async move {
                    c.fetch_add(1, Ordering::SeqCst);
                    HttpResponse::Ok().json(serde_json::json!({}))
                }
            }),
        ))
        .await;
        let r = test::call_service(&app, corps_requete.uri("/essai").method(actix_web::http::Method::POST).to_request()).await;
        let statut = r.status().as_u16();
        let v: serde_json::Value = serde_json::from_slice(&test::read_body(r).await).unwrap_or(serde_json::Value::Null);
        (statut, v, appels.load(Ordering::SeqCst))
    }

    #[actix_web::test] // @edge — corps trop gros : 413, refusé avant le cas d'usage
    async fn corps_trop_gros_refuse_avant_tout_travail() {
        let gros = format!(r#"{{"nom":"{}"}}"#, "a".repeat(CORPS_MAX + 1));
        let (s, v, appels) = appel(test::TestRequest::default().insert_header(("content-type", "application/json")).set_payload(gros)).await;
        assert_eq!((s, v["code"].as_str(), appels), (413, Some("corps_trop_gros"), 0));
    }

    #[actix_web::test] // @edge — type annoncé inattendu : 415, refusé avant le cas d'usage
    async fn type_inattendu_refuse_avant_tout_travail() {
        let (s, v, appels) = appel(test::TestRequest::default().insert_header(("content-type", "text/plain")).set_payload(r#"{"nom":"a"}"#)).await;
        assert_eq!((s, v["code"].as_str(), appels), (415, Some("type_non_pris_en_charge"), 0));
    }

    #[actix_web::test] // @negative — champ inconnu : 400 validation_champ_inconnu, avant le cas d'usage
    async fn champ_inconnu_refuse() {
        let (s, v, appels) = appel(test::TestRequest::default().insert_header(("content-type", "application/json")).set_payload(r#"{"nom":"a","proprietaire":"b"}"#)).await;
        assert_eq!((s, v["code"].as_str(), appels), (400, Some("validation_champ_inconnu"), 0));
    }

    #[actix_web::test] // @happy — témoin : un corps correct atteint le cas d'usage
    async fn corps_correct_passe() {
        let (s, _, appels) = appel(test::TestRequest::default().insert_header(("content-type", "application/json")).set_payload(r#"{"nom":"a"}"#)).await;
        assert_eq!((s, appels), (200, 1));
    }
}
