//! Routes de l'inscription libre (story 1.1, ADR-005 amendée, décision O3) : demander une inscription
//! (adresse seule, **réponse toujours identique**), confirmer son adresse par le lien reçu en
//! choisissant son mot de passe (le compte devient actif, la session s'ouvre). Neuf : Carnet n'a que
//! des comptes invités ; la confirmation suit son activation d'un compte invité (cookies de
//! session posés comme à la connexion). Le propriétaire ne figure dans aucune entrée.
//!
//! Et le ménage des comptes en attente : une tâche du serveur efface, toutes les dix minutes, ceux
//! dont le lien est échu (la demande suivante pour la même adresse le fait aussi, pour elle seule).

use actix_web::{web, HttpResponse};
use adaptateurs::compte::SessionsSqlx;
use adaptateurs::inscription::InscriptionsSqlx;
use adaptateurs::temps::maintenant;
use application::inscription::{ConfirmerAdresse, DemanderInscription, EffacerComptesEnAttente};
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;

use crate::auth::poser_session;
use crate::erreurs::{reponse, Erreur};
use crate::identite::{hacheur, EtatSessionVue};
use crate::AppState;

/// Demander la création d'un compte : l'adresse seule.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InscriptionEntree {
    #[schema(example = "awa@exemple.invalid")]
    adresse: String,
}

/// Confirmer son adresse par le lien reçu (le jeton vient du lien) et choisir son mot de passe.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmationEntree {
    #[schema(example = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    jeton: String,
    #[schema(example = "un mot de passe assez long")]
    mot_de_passe: String,
}

#[utoipa::path(
    post, path = "/api/v1/inscription", operation_id = "inscription_demander", tag = "identite",
    summary = "Demander la création d'un compte",
    description = "L'adresse seule. La réponse est toujours la même, que l'adresse ait déjà un compte ou non : si elle peut recevoir un compte, un message part avec un lien à usage unique, valable 24 heures ; si elle en a déjà un, le message le dit. Au plus un message par adresse toutes les 15 minutes, et cinq par 24 heures : au-delà, la réponse ne change pas et rien ne part.",
    request_body(content = InscriptionEntree, example = json!({"adresse": "awa@exemple.invalid"})),
    responses(
        (status = 202, description = "Demande reçue (réponse unique)"),
        (status = 400, description = "Adresse vide ou mal formée, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["L'adresse électronique n'est pas valide."]})),
        (status = 503, description = "Service momentanément indisponible (base, ou adresse publique du service non configurée)", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn demander(etat: web::Data<AppState>, corps: web::Json<InscriptionEntree>) -> HttpResponse {
    let inscriptions = InscriptionsSqlx::new(etat.pool.clone());
    let uc = DemanderInscription { inscriptions: &inscriptions, base: etat.adresse_publique.as_deref() };
    match uc.executer(&corps.adresse, maintenant()).await {
        Ok(depose) => {
            if depose.is_some() {
                etat.postier.signaler();
            }
            HttpResponse::Accepted().finish()
        }
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/inscription/confirmer", operation_id = "inscription_confirmer", tag = "identite",
    summary = "Confirmer son adresse et choisir son mot de passe",
    description = "Le lien est consommé une seule fois ; le compte devient actif et la session s'ouvre (cookie de session HttpOnly, Secure, SameSite=Strict, et cookie anti-falsification), comme à la connexion.",
    request_body(content = ConfirmationEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0", "mot_de_passe": "un mot de passe assez long"})),
    responses(
        (status = 200, description = "Compte actif, session ouverte", body = EtatSessionVue, example = json!({"etat": "complete"})),
        (status = 400, description = "Mot de passe hors des bornes (12 à 128 caractères), ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le mot de passe doit compter au moins 12 caractères."]})),
        (status = 404, description = "Lien inconnu, échu ou déjà utilisé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn confirmer(etat: web::Data<AppState>, corps: web::Json<ConfirmationEntree>) -> HttpResponse {
    let inscriptions = InscriptionsSqlx::new(etat.pool.clone());
    let sessions = SessionsSqlx::new(etat.pool.clone());
    let uc = ConfirmerAdresse { inscriptions: &inscriptions, sessions: &sessions, hacheur: hacheur() };
    match uc.executer(&corps.jeton, &corps.mot_de_passe, maintenant()).await {
        Ok((etat_connexion, session)) => {
            let mut rep = HttpResponse::Ok();
            poser_session(&mut rep, &session);
            rep.json(EtatSessionVue { etat: etat_connexion.as_str().into() })
        }
        Err(e) => reponse(&e),
    }
}

/// Lance le ménage des comptes en attente échus : un passage au démarrage, puis toutes les dix
/// minutes. Le journal ne dit que le nombre, aucune adresse.
pub fn lancer_menage(pool: PgPool) {
    tokio::spawn(async move {
        loop {
            let inscriptions = InscriptionsSqlx::new(pool.clone());
            match (EffacerComptesEnAttente { inscriptions: &inscriptions }).executer(maintenant()).await {
                Ok(0) => {}
                Ok(n) => eprintln!("inscription : {n} compte(s) en attente échu(s) effacé(s)"),
                Err(_) => eprintln!("inscription : ménage des comptes en attente impossible (base indisponible ?)"),
            }
            tokio::time::sleep(std::time::Duration::from_secs(600)).await;
        }
    });
}

/// Lit `DF_ADRESSE_PUBLIQUE` : absente, `Ok(None)` (l'inscription répondra 503) ; mal formée, refus
/// nommé (HTTPS exigé, ou la machine même pour le harnais).
pub fn adresse_publique_depuis_env() -> Result<Option<String>, String> {
    match std::env::var("DF_ADRESSE_PUBLIQUE").ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => domaine::courriel::base_valide(&v)
            .map(|b| Some(b.to_string()))
            .map_err(|_| "DF_ADRESSE_PUBLIQUE invalide : une adresse https:// est attendue (http:// seulement vers la machine même)".to_string()),
    }
}
