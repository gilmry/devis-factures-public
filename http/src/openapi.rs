//! Document OpenAPI du service, **généré depuis les annotations** (`openapi/api.json`, S0.6).
//!
//! Reprise de Carnet (`http-a/src/openapi.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduite** : les chemins et schémas de son métier ne sont pas repris ; ni jeton de service ni
//! schéma de sécurité du superviseur (ADR-015, point 3) ; la session par cookie entre avec S0.8. Le
//! document n'est jamais écrit à la main : `cargo run -p df-http --bin openapi openapi/api.json`.

use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::entreprise::{EntrepriseEntree, EntrepriseVue, IdentiteEntreprise};
use crate::erreurs::{EnLigne, Erreur, ErreurConflit};
use crate::identite::{ConnexionEntree, EtatSessionVue, NouveauMotDePasseEntree, SessionVue};
use crate::inscription::{ConfirmationEntree, InscriptionEntree};
use crate::sante::EtatServiceVue;

/// Schéma de sécurité : la session par cookie `df_session` (HttpOnly), et, pour toute écriture,
/// l'en-tête `X-DF-CSRF` qui recopie le cookie `df_csrf` (double soumission, S0.8).
struct Session;

impl Modify for Session {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let composants = openapi.components.get_or_insert_with(Default::default);
        composants.add_security_scheme("session", SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("df_session"))));
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Devis-Factures — API",
        description = "Contrat matérialisé (ADR-007) : généré depuis le code par `cargo run -p df-http --bin openapi openapi/api.json`, commité, consommé par le client TypeScript généré (`frontend/src/genere/api.ts`). Ne pas éditer à la main.",
    ),
    servers((url = "/", description = "Même origine que les pages")),
    paths(
        crate::sante::obtenir,
        crate::identite::ouvrir,
        crate::identite::lire,
        crate::identite::fermer,
        crate::identite::choisir_mot_de_passe,
        crate::inscription::demander,
        crate::inscription::confirmer,
        crate::entreprise::lire,
        crate::entreprise::enregistrer,
        crate::logo::deposer,
        crate::logo::lire,
        crate::logo::retirer,
        crate::mot_de_passe::oublie,
        crate::mot_de_passe::changer,
        crate::fermeture::apercevoir,
        crate::fermeture::fermer,
        crate::clients::lister,
        crate::clients::creer,
        crate::clients::lire,
        crate::clients::modifier,
        crate::devis::lister,
        crate::devis::creer,
        crate::devis::lire,
        crate::devis::modifier,
        crate::devis::supprimer,
        crate::suivi::lire,
        crate::reglage::profils,
        crate::reglage::lire,
        crate::reglage::choisir,
        crate::identifiants::lire,
        crate::identifiants::declarer,
        crate::identifiants::client_lire,
        crate::identifiants::client_declarer,
        crate::chiffrage::lire,
        crate::numerotation::lire,
        crate::numerotation::regler,
        crate::envoi::envoyer,
        crate::reponse::noter,
        crate::reponse::annuler,
        crate::prestations::lister,
        crate::prestations::creer,
        crate::prestations::lire,
        crate::prestations::modifier,
        crate::prestations::supprimer,
        crate::prestations::ajouter,
        crate::clients::retirer,
        crate::clients::retablir,
        crate::suivi::documents,
        crate::suivi::sommes_en_jeu,
        crate::lien::obtenir,
        crate::lien::consulter,
        crate::lien::demander_code,
        crate::lien::repondre,
        crate::refaire::refaire,
        crate::fichier::devis,
        crate::remise::remettre,
        crate::remise::lister,
        crate::devis::factures::remise::fichier,
        crate::devis::factures::remise::remettre,
        crate::devis::factures::remise::lister,
        crate::reglage::dispositif,
        crate::devis::factures::lister,
        crate::devis::factures::creer,
        crate::devis::factures::lire,
        crate::devis::factures::modifier,
        crate::devis::factures::supprimer,
        crate::devis::factures::ajouter_prestation,
        crate::devis::factures::transformer,
        crate::devis::factures::acompte::creer,
        crate::devis::factures::acompte::offre,
        crate::devis::factures::emission::avertir,
        crate::devis::factures::emission::emettre,
        crate::devis::factures::emission::marquer_envoyee,
        crate::devis::factures::paiements::lister,
        crate::devis::factures::paiements::noter,
        crate::devis::factures::paiements::contre_passer,
        crate::copie::obtenir,
        crate::devis::factures::avoirs::lister,
        crate::devis::factures::avoirs::avertir,
        crate::devis::factures::avoirs::emettre,
        crate::devis::factures::avoirs::fichier,
        crate::devis::factures::avoirs::annuler,
        crate::devis::factures::consultation::obtenir,
        crate::devis::factures::consultation::retirer,
        crate::devis::factures::consultation::lister,
        crate::devis::factures::consultation::consulter,
        crate::devis::factures::consultation::fichier,
        crate::devis::factures::registre::lire,
        crate::devis::factures::registre::fichier,
        crate::export_comptable::obtenir,
    ),
    modifiers(&Session),
    components(schemas(Erreur, ErreurConflit, EnLigne, EtatServiceVue, ConnexionEntree, EtatSessionVue, SessionVue, NouveauMotDePasseEntree, InscriptionEntree, ConfirmationEntree, IdentiteEntreprise, EntrepriseVue, EntrepriseEntree)),
    tags(
        (name = "service", description = "État du service"),
        (name = "identite", description = "Session, mot de passe, liens à usage unique (S0.8) ; inscription libre (1.1) ; copie structurée de ses données (1.5)"),
        (name = "entreprise", description = "Identité de l'entreprise, une par compte (2.1) ; pays, régime et déclarations, clés d'un profil livré (2.2) ; identifiants et références bancaires, types du profil (2.4) ; son logo (S4) ; la forme de ses numéros (2.3)"),
        (name = "clients", description = "Fiches client : créer (rejouable), lister, lire, modifier (stories 3.1 à 3.3) ; identifiants et qualités, types du profil (3.4)"),
        (name = "suivi", description = "Suivi d'activité : l'accueil, reprendre là où j'en étais (story 7.1) ; mes documents émis et leurs états (story 7.2), avec l'état de paiement des factures (6.7) ; les sommes en jeu (7.3)"),
        (name = "devis", description = "Brouillons de devis : préparer (rejouable, avec ou sans client), consulter, lister, modifier, rattacher un client, supprimer (stories 4.1 et 4.2)"),
        (name = "factures", description = "Factures : préparer un brouillon sans devis, le consulter, lister, modifier, supprimer (story 6.2) ; transformer un devis accepté (6.1) ; émettre, marquer envoyée (6.3) ; noter un paiement reçu, le contre-passer (6.6) ; obtenir, retirer le lien de consultation d'une facture ou d'un avoir (5.7)"),
        (name = "prestations", description = "Prestations habituelles : enregistrer, chercher, modifier, supprimer ; les ajouter à un brouillon de devis (story 4.13)"),
        (name = "lien", description = "Routes ouvertes au client sans compte, par le lien d'un devis (stories 5.5 et 5.6) : l'ouvrir, demander un code, répondre ; aucun identifiant rendu ; par le lien de consultation d'une facture ou d'un avoir (5.7) : l'ouvrir, en obtenir le fichier"),
    )
)]
pub struct ApiDoc;

/// Document JSON indenté, version alignée sur Cargo.
pub fn document() -> String {
    let mut doc = ApiDoc::openapi();
    doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    doc.info.license = None;
    doc.to_pretty_json().expect("sérialisation OpenAPI")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::ROUTES;

    #[test] // @security — toute route de portée « Compte » exige la session dans le document, et elle seule
    fn routes_de_compte_exigent_la_session() {
        let doc: serde_json::Value = serde_json::from_str(&document()).unwrap();
        assert!(doc["components"]["securitySchemes"]["session"].is_object());
        for r in ROUTES {
            for (_, op) in doc["paths"][r.chemin].as_object().unwrap() {
                if op["operationId"] != r.operation_id {
                    continue;
                }
                let securise = op["security"].as_array().is_some_and(|s| !s.is_empty());
                assert_eq!(securise, r.portee == crate::catalogue::Portee::Compte, "{} : sécurité du document ≠ portée du catalogue", r.operation_id);
            }
        }
    }

    #[test] // @negative — une route du catalogue absente de `paths(...)` (ou l'inverse) : rouge
    fn document_et_catalogue_decrivent_les_memes_routes() {
        let doc: serde_json::Value = serde_json::from_str(&document()).unwrap();
        let mut dans_doc: Vec<String> = doc["paths"].as_object().unwrap().keys().cloned().collect();
        let mut dans_catalogue: Vec<String> = ROUTES.iter().map(|r| r.chemin.to_string()).collect();
        dans_doc.sort();
        dans_catalogue.sort();
        dans_catalogue.dedup();
        assert_eq!(dans_doc, dans_catalogue);
        for r in ROUTES {
            let ops = doc["paths"][r.chemin].as_object().unwrap();
            assert!(
                ops.values().any(|op| op["operationId"] == r.operation_id),
                "operation_id {} absent du document pour {}",
                r.operation_id,
                r.chemin
            );
        }
    }
}
