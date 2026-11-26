//! Story 5.4 — envoyer un devis émis par courriel depuis le service, le fichier en pièce jointe :
//! `POST /api/v1/devis/{id}/remise` (déposer le message) et `GET /api/v1/devis/{id}/remises` (voir
//! si l'envoi a été fait, et quand). Portée « Compte » : un devis d'un autre compte répond comme un
//! absent (404). Le message ne porte aucun lien (N14 : défaut appliqué).
use actix_web::{web, HttpResponse};
use adaptateurs::remise::DepotRemisesSqlx;
use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
use application::remise::{ErreurRemise, ListerRemisesDevis, RemettreDevisParCourriel};
use domaine::remise::{EtatRemise, Remise};
use serde::Serialize;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::fichier::BorneFichier;
use crate::AppState;

/// Une remise par courriel d'un document : à qui, quand elle a été demandée, et son état.
#[derive(Serialize, ToSchema)]
pub struct RemiseVue {
    /// L'adresse à laquelle le document a été remis (celle de la fiche du client au jour de la demande).
    #[schema(example = "client@exemple.invalid")]
    envoye_a: String,
    #[schema(example = "2026-11-20T09:00:00Z")]
    demandee_le: String,
    /// `en_attente` : pas encore partie ; `faite` : partie (voir `faite_le`) ; `echouee` : abandonnée.
    #[schema(example = "faite")]
    etat: String,
    /// Le moment où le message est parti (trace de la remise).
    #[schema(example = "2026-11-20T09:00:02Z")]
    faite_le: Option<String>,
    /// La raison d'un abandon, en catégorie (`fichier-trop-lourd`, `smtp-permanent 550`…).
    #[schema(example = json!(null))]
    raison: Option<String>,
}

impl From<Remise> for RemiseVue {
    fn from(r: Remise) -> Self {
        let (etat, faite_le, raison) = match r.etat {
            EtatRemise::EnAttente => ("en_attente", None, None),
            EtatRemise::Faite { le } => ("faite", Some(le), None),
            EtatRemise::Echouee { raison } => ("echouee", None, Some(raison)),
        };
        Self { envoye_a: r.destinataire, demandee_le: r.demandee_le, etat: etat.into(), faite_le, raison }
    }
}

/// Les remises par courriel d'un devis.
#[derive(Serialize, ToSchema)]
pub struct RemisesVue {
    pub(crate) remises: Vec<RemiseVue>,
}

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/remise", operation_id = "devis_remettre", tag = "devis",
    summary = "Envoyer un devis par courriel, le fichier en pièce jointe",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le service envoie au client, à l'adresse électronique de sa fiche, un message d'un texte fixe qui porte le fichier PDF du devis en pièce jointe (le même que la version à remettre), sans aucun lien. Le message part au nom de l'entreprise ; les réponses du client vont à l'adresse du compte. Le fichier n'est gardé nulle part : la tâche d'envoi le fabrique au moment d'envoyer. Le prestataire d'envoi voit le contenu du document. Au plus cinq envois du même devis par heure.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    responses(
        (status = 202, description = "Message déposé : il part dans l'instant ; son état se lit par `devis_remises_lister`"),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le devis est un brouillon, ou n'est pas « émis » : rien ne part ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::rendu::REFUS_BROUILLON, "en_ligne": {"version": 1, "donnee": {}}})),
        (status = 422, description = "Client sans adresse électronique, adresse non valable, ou fichier au-delà de la taille permise : rien ne part, la raison est dite", body = Erreur,
            example = json!({"code": "client_sans_adresse", "message": domaine::remise::REFUS_SANS_ADRESSE})),
        (status = 429, description = "Trop d'envois de ce devis dans l'heure", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": "Trop d'essais en peu de temps : réessayez plus tard."})),
    )
)]
pub async fn remettre(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let p = etat.pool.clone();
    let (documents, remises) = (DocumentsARemettreSqlx::new(p.clone()), DepotRemisesSqlx::new(p));
    let cas = RemettreDevisParCourriel { documents: &documents, rendu: &RenduTypst, remises: &remises, octets_max: borne.map_or_else(crate::fichier::octets_max, |b| b.0) };
    match cas.executer(&ctx.0, &id).await {
        Ok(_) => {
            etat.postier.signaler();
            HttpResponse::Accepted().finish()
        }
        Err(ErreurRemise::Etat(message)) => crate::envoi::conflit(&etat, &ctx.0, &id, &message).await,
        Err(ErreurRemise::Destinataire { code, message }) => HttpResponse::UnprocessableEntity().json(Erreur::new(code, &message)),
        Err(ErreurRemise::TropLourd(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message)),
        Err(ErreurRemise::TropDEnvois) => reponse(&application::ErreurApplication::TropDEssais),
        Err(ErreurRemise::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/devis/{id}/remises", operation_id = "devis_remises_lister", tag = "devis",
    summary = "Voir les envois d'un devis par courriel",
    description = "Les envois demandés pour ce devis, les plus récents d'abord : l'adresse, le moment de la demande, l'état (en attente, fait — et quand —, abandonné et pourquoi). Un brouillon n'en a aucun.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    responses(
        (status = 200, description = "Les envois du devis", body = RemisesVue,
            example = json!({"remises": [{"envoye_a": "client@exemple.invalid", "demandee_le": "2026-11-20T09:00:00Z", "etat": "faite", "faite_le": "2026-11-20T09:00:02Z", "raison": null}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let p = etat.pool.clone();
    let (documents, remises) = (DocumentsARemettreSqlx::new(p.clone()), DepotRemisesSqlx::new(p));
    match (ListerRemisesDevis { documents: &documents, remises: &remises }).executer(&ctx.0, &id).await {
        Ok(l) => HttpResponse::Ok().json(RemisesVue { remises: l.into_iter().map(RemiseVue::from).collect() }),
        Err(e) => reponse(&e),
    }
}
