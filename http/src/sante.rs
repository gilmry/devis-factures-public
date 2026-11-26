//! `GET /api/v1/sante` — état du service : le programme répond, la base répond-elle ?
//!
//! Reprise de Carnet (`http-a/src/sante.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! adaptée : **ni version ni configuration** dans la réponse (S0.5, `@security`) ; le composant A
//! devient « le service » ; la sonde et l'horloge sont celles du dépôt. Route enregistrée par le
//! catalogue (S0.6).

use actix_web::{web, HttpResponse};
use adaptateurs::sonde::SondeSqlx;
use adaptateurs::RealClock;
use application::etat_service::{EtatService, Statut};
use serde::Serialize;
use utoipa::ToSchema;

use crate::erreurs::Erreur;
use crate::AppState;

/// Vue de l'état du service (aucun détail d'infrastructure).
#[derive(Debug, Serialize, ToSchema)]
pub struct EtatServiceVue {
    /// `ok` ou `degrade`.
    #[schema(example = "ok")]
    pub statut: String,
    /// La base de données répond.
    pub base: bool,
    /// Horodatage RFC 3339 (UTC) de la réponse.
    #[schema(example = "2026-11-19T10:00:00Z")]
    pub horodatage: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/sante",
    operation_id = "sante_obtenir",
    tag = "service",
    summary = "État du service",
    description = "Répond 200 si la base est joignable, 503 sinon. Public, sans donnée métier ; ni version ni configuration.",
    responses(
        (status = 200, description = "Service opérationnel", body = EtatServiceVue,
            example = json!({"statut": "ok", "base": true, "horodatage": "2026-11-19T10:00:00Z"})),
        (status = 503, description = "Service dégradé (base injoignable)", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn obtenir(etat: web::Data<AppState>) -> HttpResponse {
    let sonde = SondeSqlx::new(etat.pool.clone());
    let e = EtatService { sonde: &sonde, horloge: &RealClock }.executer().await;
    match e.statut {
        Statut::Ok => HttpResponse::Ok().json(EtatServiceVue {
            statut: e.statut.as_str().to_string(),
            base: e.base,
            horodatage: e.horodatage,
        }),
        Statut::Degrade => HttpResponse::ServiceUnavailable()
            .json(Erreur::new("indisponible", "Le service est momentanément indisponible.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

    /// Un secret de session de la bonne forme (64 caractères hexadécimaux), qui n'ouvre rien ; sans
    /// entropie, pour ne pas ressembler à un vrai secret.
    const SECRET_BIEN_FORME: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// Une base arrêtée : rien n'écoute sur ce port ; l'attente d'une connexion est bornée.
    fn base_arretee() -> AppState {
        let options = PgConnectOptions::new().host("127.0.0.1").port(1).username("personne").password("x");
        let pool = PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_secs(2))
            .connect_lazy_with(options);
        AppState::new(pool)
    }

    #[actix_web::test] // @negative — base arrêtée : santé rouge (503) ; une route protégée, avec un
    // cookie de session bien formé (il faut lire la base pour le juger ; un secret mal formé est
    // refusé avant, en 401), répond une erreur générique, sans détail (E67 : remplace le contrôle
    // joué sur le domaine d'exemple)
    async fn base_arretee_sante_et_route_protegee_en_503() {
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(base_arretee()))
                .configure(crate::socle)
                .configure(crate::configure),
        )
        .await;
        let sante = test::TestRequest::get().uri("/api/v1/sante").to_request();
        let protegee = test::TestRequest::get()
            .uri("/api/v1/session")
            .cookie(actix_web::cookie::Cookie::new("df_session", SECRET_BIEN_FORME))
            .to_request();
        for (nom, req) in [("santé", sante), ("route protégée", protegee)] {
            let r = test::call_service(&app, req).await;
            assert_eq!(r.status().as_u16(), 503, "{nom}");
            let texte = String::from_utf8(test::read_body(r).await.to_vec()).unwrap();
            let v: serde_json::Value = serde_json::from_str(&texte).unwrap();
            assert_eq!(v["code"], "indisponible", "{nom}");
            assert!(v.get("details").is_none(), "{nom} : {texte}");
            for interdit in ["127.0.0.1", "postgres", "personne", "sqlx", SECRET_BIEN_FORME] {
                assert!(!texte.contains(interdit), "{nom} : « {interdit} » dans {texte}");
            }
        }
    }

    #[actix_web::test] // @security — la santé ne révèle ni version, ni configuration, ni adresse de la base
    async fn sante_sans_version_ni_configuration() {
        let app = test::init_service(App::new().app_data(web::Data::new(base_arretee())).configure(crate::configure)).await;
        let r = test::call_service(&app, test::TestRequest::get().uri("/api/v1/sante").to_request()).await;
        let texte = String::from_utf8(test::read_body(r).await.to_vec()).unwrap();
        for interdit in ["version", "127.0.0.1", "postgres", "personne", "port", "DF_"] {
            assert!(!texte.contains(interdit), "« {interdit} » dans {texte}");
        }
        let vue = serde_json::to_value(EtatServiceVue { statut: "ok".into(), base: true, horodatage: "h".into() }).unwrap();
        let mut champs: Vec<_> = vue.as_object().unwrap().keys().cloned().collect();
        champs.sort();
        assert_eq!(champs, ["base", "horodatage", "statut"]);
    }
}
