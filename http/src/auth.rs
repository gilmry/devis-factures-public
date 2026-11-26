//! Authentification (S0.8) : construit le [`Contexte`] depuis la **session** (cookie `df_session`,
//! `HttpOnly; Secure; SameSite=Strict; Path=/`, 30 jours glissants), jamais depuis le corps ni
//! l'adresse d'une requête.
//!
//! Anti-falsification par **double soumission** : toute requête **qui écrit**, authentifiée par
//! cookie, porte l'en-tête `X-DF-CSRF` égal au cookie `df_csrf` (lisible par la page, pas par un
//! autre site), comparé en temps constant.
//!
//! Repris de Carnet (`http-a/src/auth.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduit** : sans jeton de service du superviseur (`Authorization: Bearer`), sans états de session
//! liés au second facteur, sans relecture des rôles ; le contexte porte un compte, pas un
//! établissement ; noms des cookies et de l'en-tête propres au projet.

use std::future::Future;
use std::pin::Pin;

use actix_web::cookie::{Cookie, SameSite};
use actix_web::dev::Payload;
use actix_web::{web, FromRequest, HttpRequest, HttpResponse, HttpResponseBuilder};
use adaptateurs::compte::{DepotComptesSqlx, SessionsSqlx};
use adaptateurs::temps::maintenant;
use application::identite::{Contexte, ContexteDeSession};
use application::ErreurApplication;

use crate::erreurs::{vers_actix, Erreur};
use crate::AppState;

pub const COOKIE_SESSION: &str = "df_session";
pub const COOKIE_CSRF: &str = "df_csrf";
pub const ENTETE_CSRF: &str = "X-DF-CSRF";

/// `DF_COOKIE_SECURE=0` retire l'attribut `Secure` (harnais en clair sur 127.0.0.1 seulement) ;
/// posé par défaut.
fn cookie_securise() -> bool {
    std::env::var("DF_COOKIE_SECURE").map(|v| v != "0").unwrap_or(true)
}

/// Pose les cookies d'une nouvelle session (le jeton anti-falsification est tiré pour l'occasion).
pub fn poser_session(rep: &mut HttpResponseBuilder, secret: &str) {
    let csrf = adaptateurs::jetons::nouveau_secret();
    let securise = cookie_securise();
    let duree = actix_web::cookie::time::Duration::seconds(domaine::reglages::identite().session_duree_s);
    rep.cookie(
        Cookie::build(COOKIE_SESSION, secret.to_string())
            .path("/")
            .http_only(true)
            .secure(securise)
            .same_site(SameSite::Strict)
            .max_age(duree)
            .finish(),
    );
    rep.cookie(
        Cookie::build(COOKIE_CSRF, csrf).path("/").http_only(false).secure(securise).same_site(SameSite::Strict).max_age(duree).finish(),
    );
}

/// Efface les cookies de session (déconnexion).
pub fn effacer_session(rep: &mut HttpResponseBuilder) {
    for nom in [COOKIE_SESSION, COOKIE_CSRF] {
        let mut c = Cookie::build(nom, "").path("/").finish();
        c.make_removal();
        rep.cookie(c);
    }
}

fn methode_sure(req: &HttpRequest) -> bool {
    matches!(req.method().as_str(), "GET" | "HEAD" | "OPTIONS")
}

/// Double soumission : en-tête égal au cookie, comparé en temps constant.
pub(crate) fn csrf_valide(req: &HttpRequest) -> bool {
    if methode_sure(req) {
        return true;
    }
    let cookie = req.cookie(COOKIE_CSRF).map(|c| c.value().to_string());
    let entete = req.headers().get(ENTETE_CSRF).and_then(|v| v.to_str().ok()).map(str::to_string);
    match (cookie, entete) {
        (Some(c), Some(e)) if !c.is_empty() && c.len() == e.len() => c.bytes().zip(e.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0,
        _ => false,
    }
}

fn refus_csrf() -> actix_web::Error {
    actix_web::error::InternalError::from_response(
        "",
        HttpResponse::Forbidden().json(Erreur::new("anti_falsification", "Jeton anti-falsification absent ou invalide.")),
    )
    .into()
}

/// Extracteur : le contexte d'une session vivante, sinon **401 `non_authentifie`**, sans détail sur
/// la cause, **quel que soit le corps** (il est le premier argument des gestionnaires protégés,
/// donc lu avant le corps). Une écriture sans le jeton anti-falsification : 403.
pub struct ContexteHttp(pub Contexte);

impl FromRequest for ContexteHttp {
    type Error = actix_web::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            let etat = req
                .app_data::<web::Data<AppState>>()
                .cloned()
                .ok_or_else(|| vers_actix(ErreurApplication::Depot("état applicatif absent".into())))?;
            let Some(secret) = req.cookie(COOKIE_SESSION).map(|c| c.value().to_string()) else {
                return Err(vers_actix(ErreurApplication::NonIdentifie));
            };
            let comptes = DepotComptesSqlx::new(etat.pool.clone());
            let sessions = SessionsSqlx::new(etat.pool.clone());
            let ctx = ContexteDeSession { comptes: &comptes, sessions: &sessions }
                .executer(&secret, maintenant())
                .await
                .map_err(vers_actix)?;
            if !csrf_valide(&req) {
                return Err(refus_csrf());
            }
            Ok(ContexteHttp(ctx))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test] // @security — cookie de session inaccessible aux scripts, réservé à la liaison chiffrée et au site
    fn attributs_des_cookies() {
        let mut rep = HttpResponse::Ok();
        poser_session(&mut rep, &"a".repeat(64));
        let r = rep.finish();
        let cookies: Vec<_> = r.cookies().collect();
        let session = cookies.iter().find(|c| c.name() == COOKIE_SESSION).unwrap();
        assert_eq!((session.http_only(), session.secure(), session.same_site(), session.path()), (Some(true), Some(true), Some(SameSite::Strict), Some("/")));
        let csrf = cookies.iter().find(|c| c.name() == COOKIE_CSRF).unwrap();
        assert!(csrf.http_only() != Some(true), "le jeton anti-falsification est lisible par la page");
        assert_eq!(csrf.same_site(), Some(SameSite::Strict));
        assert_ne!(csrf.value(), session.value());
    }

    #[test] // @negative — écriture sans en-tête, avec un en-tête différent, ou sans cookie : refusée
    fn double_soumission() {
        let c = actix_web::cookie::Cookie::new(COOKIE_CSRF, "abcdef");
        assert!(csrf_valide(&TestRequest::get().to_http_request()), "lecture : pas de jeton exigé");
        assert!(csrf_valide(&TestRequest::delete().cookie(c.clone()).insert_header((ENTETE_CSRF, "abcdef")).to_http_request()));
        assert!(!csrf_valide(&TestRequest::delete().cookie(c.clone()).to_http_request()));
        assert!(!csrf_valide(&TestRequest::delete().cookie(c.clone()).insert_header((ENTETE_CSRF, "abcdeg")).to_http_request()));
        assert!(!csrf_valide(&TestRequest::post().insert_header((ENTETE_CSRF, "abcdef")).to_http_request()));
        assert!(!csrf_valide(&TestRequest::post().cookie(actix_web::cookie::Cookie::new(COOKIE_CSRF, "")).insert_header((ENTETE_CSRF, "")).to_http_request()));
    }
}
