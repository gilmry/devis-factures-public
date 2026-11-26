//! Pages servies par le programme (S0.7) : le dossier `public/` seul (pages construites par Astro
//! sous `/app`), même origine que l'API. La racine `/` renvoie à l'accueil de l'application (E67). Une page inconnue reçoit la
//! page « introuvable » du gabarit, en français, avec le code 404 ; une route d'API inconnue, une
//! erreur dans l'enveloppe unique. Jamais une erreur brute.

use actix_files::{Files, NamedFile};
use actix_web::dev::{fn_service, ServiceRequest, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};

use crate::erreurs::Erreur;

/// Adresse de l'accueil de l'application : la page du parcours de référence (`parcours-accueil`).
pub const ACCUEIL: &str = "/app/";

/// La racine `/` (E67, défaut réversible) : renvoi temporaire (302) vers l'accueil de l'application.
/// L'accueil est protégé ; sans session, il renvoie lui-même à la connexion. À monter **avant**
/// [`pages`].
pub fn racine() -> actix_web::Resource {
    async fn vers_accueil() -> HttpResponse {
        HttpResponse::Found().insert_header((actix_web::http::header::LOCATION, ACCUEIL)).finish()
    }
    web::resource("/").route(web::get().to(vers_accueil)).route(web::head().to(vers_accueil))
}

/// Le service des fichiers de `dossier` : index des sous-dossiers, `/app` redirigé vers `/app/`,
/// fichiers cachés jamais servis (comportement d'actix-files), page « introuvable » sinon.
pub fn pages(dossier: String) -> Files {
    let introuvable = std::path::Path::new(&dossier).join("app").join("404.html");
    Files::new("/", dossier).index_file("index.html").redirect_to_slash_directory().default_handler(fn_service(
        move |req: ServiceRequest| {
            let introuvable = introuvable.clone();
            async move {
                let (req, _) = req.into_parts();
                if req.path().starts_with("/api/") {
                    let r = HttpResponse::NotFound().json(Erreur::new("introuvable", "Ressource introuvable."));
                    return Ok(ServiceResponse::new(req, r));
                }
                let r = match NamedFile::open_async(&introuvable).await {
                    Ok(f) => {
                        let mut r = f.into_response(&req);
                        *r.status_mut() = StatusCode::NOT_FOUND;
                        r
                    }
                    Err(_) => HttpResponse::NotFound().content_type("text/plain; charset=utf-8").body("Page introuvable."),
                };
                Ok(ServiceResponse::new(req, r))
            }
        },
    ))
}

#[cfg(test)]
mod tests {
    use actix_web::{test, App};

    #[actix_web::test] // E67 @happy — la racine renvoie à l'accueil de l'application, en GET comme en HEAD
    async fn racine_vers_accueil() {
        let app = test::init_service(App::new().service(super::racine()).service(super::pages("./public".into()))).await;
        for req in [test::TestRequest::get().uri("/"), test::TestRequest::default().method(actix_web::http::Method::HEAD).uri("/")] {
            let r = test::call_service(&app, req.to_request()).await;
            assert_eq!(r.status().as_u16(), 302);
            assert_eq!(r.headers().get("location").unwrap(), super::ACCUEIL);
        }
    }

    #[actix_web::test] // E67 @edge — une page inconnue à la racine reste « introuvable », pas un renvoi
    async fn inconnue_a_la_racine_introuvable() {
        let app = test::init_service(App::new().service(super::racine()).service(super::pages("./public".into()))).await;
        let r = test::call_service(&app, test::TestRequest::get().uri("/inconnue.html").to_request()).await;
        assert_eq!(r.status().as_u16(), 404);
    }
}
