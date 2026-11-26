//! Catalogue des routes — **la seule façon d'enregistrer une route** (S0.6).
//!
//! Reprise de Carnet (`http-a/src/catalogue.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduite** : le droit nommé de Carnet (rôles, superviseur, constructeur) devient la **portée**
//! de l'architecture (Couche 3, « deux portées de routes ») : `Public` (santé, et plus tard les
//! routes `/api/public/…` des liens) ou `Compte` (session exigée, S0.8) ; le chemin est **absolu**
//! (tout vit sous `/api/v1`).
//!
//! La macro [`route!`] exige, pour chaque gestionnaire, le type `__path_<gestionnaire>` que seul
//! `#[utoipa::path]` génère : **un gestionnaire sans annotation ne compile pas**, donc ne
//! s'enregistre pas (architecture, « Contrat API », point 1).
//!
//! ```
//! use actix_web::HttpResponse;
//! #[utoipa::path(get, path = "/api/v1/essai", operation_id = "essai", responses((status = 200, description = "ok")))]
//! async fn essai() -> HttpResponse { HttpResponse::Ok().finish() }
//! static R: &[df_http::catalogue::Route] = &[df_http::route!(get "/api/v1/essai", df_http::catalogue::Portee::Public, essai, __path_essai, "essai")];
//! assert_eq!(R.len(), 1);
//! ```
//!
//! La même route **sans** `#[utoipa::path]` ne compile pas (@negative, joué par le gate `contrat`) :
//!
//! ```compile_fail
//! use actix_web::HttpResponse;
//! async fn essai() -> HttpResponse { HttpResponse::Ok().finish() }
//! static R: &[df_http::catalogue::Route] = &[df_http::route!(get "/api/v1/essai", df_http::catalogue::Portee::Public, essai, __path_essai, "essai")];
//! ```

use actix_web::web;

/// Portée d'une route : qui peut l'appeler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Portee {
    /// Sans compte (santé ; liens publics plus tard, avec leurs propres limites).
    Public,
    /// Une session de compte exigée (S0.8) : sans elle, 401 quel que soit le corps.
    Compte,
}

/// Une route du catalogue : son chemin absolu, sa portée, son enregistrement actix et sa
/// description OpenAPI (chemin, méthodes) telle qu'utoipa l'a générée.
pub struct Route {
    pub chemin: &'static str,
    pub portee: Portee,
    pub operation_id: &'static str,
    pub enregistrer: fn(&mut web::ServiceConfig),
    pub chemin_openapi: fn() -> String,
    pub methodes_openapi: fn() -> Vec<utoipa::openapi::path::HttpMethod>,
}

/// Déclare une route : `route!(get "/api/v1/sante", Portee::Public, sante::obtenir, sante::__path_obtenir, "sante_obtenir")`.
/// `__path_obtenir` est le type que `#[utoipa::path]` génère à côté du gestionnaire : sans
/// annotation, il n'existe pas et la ligne ne compile pas.
#[macro_export]
macro_rules! route {
    ($methode:ident $chemin:literal, $portee:expr, $handler:path, $description:path, $operation_id:literal) => {
        $crate::catalogue::Route {
            chemin: $chemin,
            portee: $portee,
            operation_id: $operation_id,
            enregistrer: |cfg: &mut ::actix_web::web::ServiceConfig| {
                cfg.route($chemin, ::actix_web::web::$methode().to($handler));
            },
            chemin_openapi: <$description as ::utoipa::Path>::path,
            methodes_openapi: <$description as ::utoipa::Path>::methods,
        }
    };
}

/// Le catalogue, dans l'ordre du contrat. Une ligne par route.
pub static ROUTES: &[Route] = &[
    // S0.5 — santé du service.
    route!(get "/api/v1/sante", Portee::Public, sante::obtenir, sante::__path_obtenir, "sante_obtenir"),
    // S0.8 — identité : ouvrir, lire, fermer sa session ; nouveau mot de passe par un lien.
    route!(post "/api/v1/session", Portee::Public, identite::ouvrir, identite::__path_ouvrir, "session_ouvrir"),
    route!(get "/api/v1/session", Portee::Compte, identite::lire, identite::__path_lire, "session_lire"),
    route!(delete "/api/v1/session", Portee::Compte, identite::fermer, identite::__path_fermer, "session_fermer"),
    route!(post "/api/v1/mot-de-passe", Portee::Public, identite::choisir_mot_de_passe, identite::__path_choisir_mot_de_passe, "mot_de_passe_choisir"),
    // 1.1 — inscription libre : demander (réponse unique), confirmer son adresse par le lien.
    route!(post "/api/v1/inscription", Portee::Public, inscription::demander, inscription::__path_demander, "inscription_demander"),
    route!(post "/api/v1/inscription/confirmer", Portee::Public, inscription::confirmer, inscription::__path_confirmer, "inscription_confirmer"),
    // 2.1 — identité de l'entreprise : la lire, l'enregistrer depuis sa version.
    route!(get "/api/v1/entreprise", Portee::Compte, entreprise::lire, entreprise::__path_lire, "entreprise_lire"),
    route!(put "/api/v1/entreprise", Portee::Compte, entreprise::enregistrer, entreprise::__path_enregistrer, "entreprise_enregistrer"),
    // S4 — le logo de l'entreprise : le déposer (le fichier pour corps), le relire, le retirer.
    route!(put "/api/v1/entreprise/logo", Portee::Compte, logo::deposer, logo::__path_deposer, "logo_deposer"),
    route!(get "/api/v1/entreprise/logo", Portee::Compte, logo::lire, logo::__path_lire, "logo_lire"),
    route!(delete "/api/v1/entreprise/logo", Portee::Compte, logo::retirer, logo::__path_retirer, "logo_retirer"),
    // 1.3 — mot de passe oublié (réponse unique) ; changer le sien depuis « Mon compte ».
    route!(post "/api/v1/mot-de-passe/oublie", Portee::Public, mot_de_passe::oublie, mot_de_passe::__path_oublie, "mot_de_passe_oublie"),
    route!(put "/api/v1/compte/mot-de-passe", Portee::Compte, mot_de_passe::changer, mot_de_passe::__path_changer, "mot_de_passe_changer"),
    route!(get "/api/v1/compte/fermeture", Portee::Compte, fermeture::apercevoir, fermeture::__path_apercevoir, "compte_fermeture_lire"),
    route!(post "/api/v1/compte/fermeture", Portee::Compte, fermeture::fermer, fermeture::__path_fermer, "compte_fermer"),
    // 3.1 à 3.3 — clients : créer (rejouable), lister, lire, modifier (depuis une version).
    route!(get "/api/v1/clients", Portee::Compte, clients::lister, clients::__path_lister, "clients_lister"),
    route!(post "/api/v1/clients", Portee::Compte, clients::creer, clients::__path_creer, "client_creer"),
    route!(get "/api/v1/clients/{id}", Portee::Compte, clients::lire, clients::__path_lire, "client_lire"),
    route!(put "/api/v1/clients/{id}", Portee::Compte, clients::modifier, clients::__path_modifier, "client_modifier"),
    // 4.1 et 4.2 — brouillons de devis : lister, créer (rejouable, avec ou sans client), lire,
    // modifier (dont rattacher un client) et supprimer depuis une version.
    route!(get "/api/v1/devis", Portee::Compte, devis::lister, devis::__path_lister, "devis_lister"),
    route!(post "/api/v1/devis", Portee::Compte, devis::creer, devis::__path_creer, "devis_creer"),
    route!(get "/api/v1/devis/{id}", Portee::Compte, devis::lire, devis::__path_lire, "devis_lire"),
    route!(put "/api/v1/devis/{id}", Portee::Compte, devis::modifier, devis::__path_modifier, "devis_modifier"),
    route!(delete "/api/v1/devis/{id}", Portee::Compte, devis::supprimer, devis::__path_supprimer, "devis_supprimer"),
    // 2.2 — pays, régime et déclarations : les profils offerts, lire, choisir.
    route!(get "/api/v1/profils", Portee::Compte, reglage::profils, reglage::__path_profils, "profils_lister"),
    route!(get "/api/v1/entreprise/pays-et-regime", Portee::Compte, reglage::lire, reglage::__path_lire, "reglage_lire"),
    route!(put "/api/v1/entreprise/pays-et-regime", Portee::Compte, reglage::choisir, reglage::__path_choisir, "reglage_choisir"),
    // 2.4 — identifiants de l'entreprise et références bancaires.
    route!(get "/api/v1/entreprise/identifiants", Portee::Compte, identifiants::lire, identifiants::__path_lire, "identifiants_lire"),
    route!(put "/api/v1/entreprise/identifiants", Portee::Compte, identifiants::declarer, identifiants::__path_declarer, "identifiants_declarer"),
    // 3.4 — identifiants et qualités d'une fiche client.
    route!(get "/api/v1/clients/{id}/identifiants", Portee::Compte, identifiants::client_lire, identifiants::__path_client_lire, "client_identifiants_lire"),
    route!(put "/api/v1/clients/{id}/identifiants", Portee::Compte, identifiants::client_declarer, identifiants::__path_client_declarer, "client_identifiants_declarer"),
    // 4.4 — la règle des lignes du compte (monnaie et forme du profil).
    route!(get "/api/v1/entreprise/regle-des-lignes", Portee::Compte, chiffrage::lire, chiffrage::__path_lire, "regle_lignes_lire"),
    // 2.3 — numérotation : voir, et régler si le profil le permet, la forme de ses numéros.
    route!(get "/api/v1/entreprise/numerotation", Portee::Compte, numerotation::lire, numerotation::__path_lire, "numerotation_lire"),
    route!(put "/api/v1/entreprise/numerotation", Portee::Compte, numerotation::regler, numerotation::__path_regler, "numerotation_regler"),
    // 7.1 — accueil : reprendre là où j'en étais (lecture seule).
    route!(get "/api/v1/accueil", Portee::Compte, suivi::lire, suivi::__path_lire, "accueil_lire"),
    // 4.7 — envoyer un devis (voie A, S6).
    route!(post "/api/v1/devis/{id}/envoi", Portee::Compte, envoi::envoyer, envoi::__path_envoyer, "devis_envoyer"),
    route!(post "/api/v1/devis/{id}/reponse", Portee::Compte, reponse::noter, reponse::__path_noter, "devis_noter_reponse"),
    route!(post "/api/v1/devis/{id}/annulation", Portee::Compte, reponse::annuler, reponse::__path_annuler, "devis_annuler"),
    // 4.13 — prestations habituelles : lister ou chercher, enregistrer, lire, modifier, supprimer ;
    // ajouter une prestation à un brouillon de devis (une ligne copiée).
    route!(get "/api/v1/prestations", Portee::Compte, prestations::lister, prestations::__path_lister, "prestations_lister"),
    route!(post "/api/v1/prestations", Portee::Compte, prestations::creer, prestations::__path_creer, "prestation_creer"),
    route!(get "/api/v1/prestations/{id}", Portee::Compte, prestations::lire, prestations::__path_lire, "prestation_lire"),
    route!(put "/api/v1/prestations/{id}", Portee::Compte, prestations::modifier, prestations::__path_modifier, "prestation_modifier"),
    route!(delete "/api/v1/prestations/{id}", Portee::Compte, prestations::supprimer, prestations::__path_supprimer, "prestation_supprimer"),
    route!(post "/api/v1/devis/{id}/prestations", Portee::Compte, prestations::ajouter, prestations::__path_ajouter, "devis_ajouter_prestation"),
    // 3.7 — retirer un client (le service l'archive ou le supprime), rétablir un archivé (voie A, S7).
    route!(post "/api/v1/clients/{id}/retrait", Portee::Compte, clients::retirer, clients::__path_retirer, "client_retirer"),
    route!(post "/api/v1/clients/{id}/retablissement", Portee::Compte, clients::retablir, clients::__path_retablir, "client_retablir"),
    // 7.2 — suivre mes documents émis et leurs états (voie A, S7).
    route!(get "/api/v1/documents", Portee::Compte, suivi::documents, suivi::__path_documents, "documents_lister"),
    // 7.3 — les sommes en jeu (voie 1, S10).
    route!(get "/api/v1/sommes-en-jeu", Portee::Compte, suivi::sommes_en_jeu, suivi::__path_sommes_en_jeu, "sommes_en_jeu_lire"),
    // 5.5 — le lien d'un devis remis au client : le demander (compte) ; l'ouvrir sans compte.
    route!(post "/api/v1/devis/{id}/lien", Portee::Compte, lien::obtenir, lien::__path_obtenir, "devis_obtenir_lien"),
    route!(post "/api/v1/public/devis/consulter", Portee::Public, lien::consulter, lien::__path_consulter, "lien_consulter"),
    // 5.6 — le client accepte ou refuse par le lien, avec un code reçu à son adresse électronique.
    route!(post "/api/v1/public/devis/code", Portee::Public, lien::demander_code, lien::__path_demander_code, "lien_demander_code"),
    route!(post "/api/v1/public/devis/reponse", Portee::Public, lien::repondre, lien::__path_repondre, "lien_repondre"),
    // 4.12 — refaire un devis à partir d'un ancien (rejouable), quel que soit son état.
    route!(post "/api/v1/devis/{id}/refaire", Portee::Compte, refaire::refaire, refaire::__path_refaire, "devis_refaire"),
    // 5.1 — la version à remettre d'un devis émis : le fichier PDF (voie B, S8).
    route!(get "/api/v1/devis/{id}/fichier", Portee::Compte, fichier::devis, fichier::__path_devis, "devis_fichier_obtenir"),
    // 5.4 — remettre un devis émis au client depuis le service, le fichier joint ; voir les remises.
    route!(post "/api/v1/devis/{id}/remise", Portee::Compte, remise::remettre, remise::__path_remettre, "devis_remettre"),
    route!(get "/api/v1/devis/{id}/remises", Portee::Compte, remise::lister, remise::__path_lister, "devis_remises_lister"),
    // 6.10 — l'état du dispositif d'émission du pays, et l'avertissement qu'il impose (voie A, S8).
    route!(get "/api/v1/entreprise/dispositif", Portee::Compte, reglage::dispositif, reglage::__path_dispositif, "dispositif_lire"),
    // 6.2 — brouillons de facture : mêmes routes que le brouillon de devis (voie A, S8).
    route!(get "/api/v1/factures", Portee::Compte, devis::factures::lister, devis::factures::__path_lister, "factures_lister"),
    route!(post "/api/v1/factures", Portee::Compte, devis::factures::creer, devis::factures::__path_creer, "factures_creer"),
    route!(get "/api/v1/factures/{id}", Portee::Compte, devis::factures::lire, devis::factures::__path_lire, "factures_lire"),
    route!(put "/api/v1/factures/{id}", Portee::Compte, devis::factures::modifier, devis::factures::__path_modifier, "factures_modifier"),
    route!(delete "/api/v1/factures/{id}", Portee::Compte, devis::factures::supprimer, devis::factures::__path_supprimer, "factures_supprimer"),
    route!(post "/api/v1/factures/{id}/prestations", Portee::Compte, devis::factures::ajouter_prestation, devis::factures::__path_ajouter_prestation, "factures_ajouter_prestation"),
    // 6.1 — transformer un devis accepté en brouillon de facture (voie A, S8).
    route!(post "/api/v1/devis/{id}/facture", Portee::Compte, devis::factures::transformer, devis::factures::__path_transformer, "devis_transformer"),
    // 6.9 — la facture d'acompte : la demander (depuis un devis accepté ou sans devis), savoir si le
    // pays de l'entreprise la propose (voie 1, S14).
    route!(post "/api/v1/acomptes", Portee::Compte, devis::factures::acompte::creer, devis::factures::acompte::__path_creer, "acomptes_creer"),
    route!(get "/api/v1/acomptes/offre", Portee::Compte, devis::factures::acompte::offre, devis::factures::acompte::__path_offre, "acomptes_offre_lire"),
    // 6.3 — émettre une facture (avertissement montré d'abord), la marquer envoyée (voie A, S8).
    route!(post "/api/v1/factures/{id}/avertissement", Portee::Compte, devis::factures::emission::avertir, devis::factures::emission::__path_avertir, "factures_avertir"),
    route!(post "/api/v1/factures/{id}/emission", Portee::Compte, devis::factures::emission::emettre, devis::factures::emission::__path_emettre, "factures_emettre"),
    route!(post "/api/v1/factures/{id}/envoi", Portee::Compte, devis::factures::emission::marquer_envoyee, devis::factures::emission::__path_marquer_envoyee, "factures_marquer_envoyee"),
    // Story 6.6 : les paiements reçus d'une facture émise, en ajout seul ; contre-passation.
    route!(get "/api/v1/factures/{id}/paiements", Portee::Compte, devis::factures::paiements::lister, devis::factures::paiements::__path_lister, "factures_paiements_lister"),
    route!(post "/api/v1/factures/{id}/paiements", Portee::Compte, devis::factures::paiements::noter, devis::factures::paiements::__path_noter, "factures_noter_paiement"),
    route!(post "/api/v1/factures/{id}/contre-passation", Portee::Compte, devis::factures::paiements::contre_passer, devis::factures::paiements::__path_contre_passer, "factures_contre_passer"),
    route!(get "/api/v1/factures/{id}/fichier", Portee::Compte, devis::factures::remise::fichier, devis::factures::remise::__path_fichier, "factures_fichier_obtenir"),
    route!(post "/api/v1/factures/{id}/remise", Portee::Compte, devis::factures::remise::remettre, devis::factures::remise::__path_remettre, "factures_remettre"),
    route!(get "/api/v1/factures/{id}/remises", Portee::Compte, devis::factures::remise::lister, devis::factures::remise::__path_lister, "factures_remises_lister"),
    // 1.5 — récupérer une copie structurée de ses données : l'archive, d'un bloc (voie 2, S11).
    route!(get "/api/v1/compte/copie", Portee::Compte, copie::obtenir, copie::__path_obtenir, "compte_copie_obtenir"),
    // Story 6.5 : corriger une facture émise par un avoir (avertissement montré d'abord), ses avoirs, leur fichier.
    route!(get "/api/v1/factures/{id}/avoirs", Portee::Compte, devis::factures::avoirs::lister, devis::factures::avoirs::__path_lister, "factures_avoirs_lister"),
    route!(post "/api/v1/factures/{id}/avoirs/avertissement", Portee::Compte, devis::factures::avoirs::avertir, devis::factures::avoirs::__path_avertir, "factures_avoirs_avertir"),
    route!(post "/api/v1/factures/{id}/avoirs", Portee::Compte, devis::factures::avoirs::emettre, devis::factures::avoirs::__path_emettre, "factures_avoirs_emettre"),
    route!(get "/api/v1/factures/{id}/avoirs/fichier", Portee::Compte, devis::factures::avoirs::fichier, devis::factures::avoirs::__path_fichier, "factures_avoirs_fichier_obtenir"),
    route!(post "/api/v1/factures/{id}/annulation", Portee::Compte, devis::factures::avoirs::annuler, devis::factures::avoirs::__path_annuler, "factures_annuler"),
    // 5.7 — le lien de consultation d'une facture émise ou d'un avoir : l'obtenir, le retirer, voir
    // ceux en cours (compte) ; ouvrir le document et obtenir son fichier sans compte.
    route!(post "/api/v1/factures/{id}/lien", Portee::Compte, devis::factures::consultation::obtenir, devis::factures::consultation::__path_obtenir, "factures_obtenir_lien"),
    route!(delete "/api/v1/factures/{id}/lien", Portee::Compte, devis::factures::consultation::retirer, devis::factures::consultation::__path_retirer, "factures_retirer_lien"),
    route!(get "/api/v1/factures/{id}/liens", Portee::Compte, devis::factures::consultation::lister, devis::factures::consultation::__path_lister, "factures_liens_lister"),
    route!(post "/api/v1/public/document/consulter", Portee::Public, devis::factures::consultation::consulter, devis::factures::consultation::__path_consulter, "lien_document_consulter"),
    route!(post "/api/v1/public/document/fichier", Portee::Public, devis::factures::consultation::fichier, devis::factures::consultation::__path_fichier, "lien_document_fichier"),
    route!(get "/api/v1/avoirs/registre", Portee::Compte, devis::factures::registre::lire, devis::factures::registre::__path_lire, "avoirs_registre_lire"),
    route!(get "/api/v1/avoirs/registre/fichier", Portee::Compte, devis::factures::registre::fichier, devis::factures::registre::__path_fichier, "avoirs_registre_fichier_obtenir"),
    // 7.5 — exporter les factures d'une période pour son comptable : l'archive, d'un bloc (voie 2, V12).
    route!(get "/api/v1/export-comptable", Portee::Compte, export_comptable::obtenir, export_comptable::__path_obtenir, "export_comptable_obtenir"),
];

/// Enregistre toutes les routes du catalogue.
pub fn configurer(cfg: &mut web::ServiceConfig) {
    for r in ROUTES {
        (r.enregistrer)(cfg);
    }
}

use crate::{chiffrage, clients, devis, entreprise, envoi, identifiants, identite, inscription, logo, mot_de_passe, numerotation, prestations, reglage, reponse, sante, suivi};
use crate::lien;
use crate::refaire;
use crate::fichier;
use crate::remise;
use crate::copie;
use crate::export_comptable;
use crate::fermeture;

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — chaque route du catalogue est décrite par utoipa au même chemin
    fn catalogue_et_openapi_concordent() {
        for r in ROUTES {
            assert_eq!((r.chemin_openapi)(), r.chemin, "{}", r.operation_id);
            assert!(!(r.methodes_openapi)().is_empty(), "{} sans méthode", r.operation_id);
        }
    }

    #[test] // @negative — pas deux routes avec le même operation_id
    fn operation_ids_uniques() {
        let mut ids: Vec<&str> = ROUTES.iter().map(|r| r.operation_id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len(), "operation_id en double");
    }

    #[test] // @security — toute route est sous /api ; seules santé et identité sans compte sont publiques
    fn chemins_et_portees() {
        for r in ROUTES {
            assert!(r.chemin.starts_with("/api/"), "{}", r.chemin);
            if r.portee == Portee::Public {
                assert!(
                    ["/api/v1/sante", "/api/v1/session", "/api/v1/mot-de-passe", "/api/v1/inscription", "/api/v1/inscription/confirmer"]
                        .contains(&r.chemin)
                        || r.chemin == "/api/v1/mot-de-passe/oublie"
                        || r.chemin.starts_with("/api/v1/public/"),
                    "{} : route publique hors de la liste permise",
                    r.operation_id
                );
            }
        }
    }

    #[test] // @edge — un operation_id est en snake_case ASCII (nom de méthode des clients générés)
    fn operation_ids_snake_case() {
        for r in ROUTES {
            assert!(
                r.operation_id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                "{}",
                r.operation_id
            );
        }
    }
}
