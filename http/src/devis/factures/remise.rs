//! Story 6.11 — remettre une facture émise par les mêmes voies qu'un devis (défaut N10) : sa version
//! à remettre (`GET /api/v1/factures/{id}/fichier` : obtenir, imprimer, partager), l'envoi par
//! courriel (`POST /api/v1/factures/{id}/remise`) et ses envois (`GET /api/v1/factures/{id}/remises`).
//! Même rendu, mêmes contrôles et même file que le devis (5.1 à 5.4) ; le gabarit est celui de la
//! facture. Portée « Compte » : une facture d'un autre compte répond comme une absente (404).
use actix_web::{web, HttpResponse};
use adaptateurs::remise::DepotRemisesSqlx;
use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
use application::remise::{ErreurRemise, ListerRemisesDevis, RemettreDevisParCourriel};
use application::rendu::{ErreurFichier, ObtenirFichierFacture, Source};
use domaine::rendu::FICHIER_OCTETS_MAX_DEFAUT;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::fichier::{octets_max, reponse_fichier, BorneFichier, OctetsPdf};
use crate::remise::{RemiseVue, RemisesVue};
use crate::AppState;

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/fichier", operation_id = "factures_fichier_obtenir", tag = "factures",
    summary = "Obtenir la version à remettre d'une facture",
    description = "Le fichier PDF de la facture émise, fabriqué par le service depuis son contenu figé à l'émission (identité de l'entreprise et du client, lignes, montants, mentions du profil pour la facture et le régime, logo de l'émission), et lui seul : deux demandes rendent le même fichier, au bit près. Une facture émise tant que le dispositif de son pays est « requis, non raccordé » porte, en clair, l'intitulé et la mention de non-certification du profil. Le net à payer ne s'imprime que si le profil le prévoit. Il se nomme `facture-<référence>.pdf` ; le même fichier sert à l'impression, à l'enregistrement et au partage. Un brouillon n'a pas de version à remettre (409, avec la facture en ligne). Un fichier qui dépasserait la taille permise n'est pas fabriqué (422).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 200, description = "Le fichier PDF de la facture émise, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsPdf = "application/pdf"))),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La facture est un brouillon : elle n'a pas de version à remettre ; voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::rendu::REFUS_BROUILLON_FACTURE, "en_ligne": {"version": 1, "donnee": {}}})),
        (status = 422, description = "Le fichier dépasserait la taille permise : il n'est pas fabriqué", body = Erreur,
            example = json!({"code": "fichier_trop_lourd", "message": domaine::rendu::refus_trop_lourd(FICHIER_OCTETS_MAX_DEFAUT)})),
    )
)]
pub async fn fichier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let documents = DocumentsARemettreSqlx::new(etat.pool.clone());
    let cas = ObtenirFichierFacture { documents: &documents, rendu: &RenduTypst, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    match cas.executer(&ctx.0, &id).await {
        Ok(f) => reponse_fichier(&f.nom, f.octets),
        Err(ErreurFichier::Refusee(message)) => super::emission::conflit_facture(&etat, &ctx.0, &id, &message).await,
        Err(ErreurFichier::TropLourd(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message)),
        Err(ErreurFichier::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/remise", operation_id = "factures_remettre", tag = "factures",
    summary = "Envoyer une facture par courriel, le fichier en pièce jointe",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Comme pour un devis (5.4) : le service envoie au client, à l'adresse électronique de sa fiche, un message d'un texte fixe qui porte le fichier PDF de la facture en pièce jointe (le même que la version à remettre), sans aucun lien, au nom de l'entreprise ; les réponses vont à l'adresse du compte. Le fichier n'est gardé nulle part. Au plus cinq envois de la même facture par heure.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 202, description = "Message déposé : il part dans l'instant ; son état se lit par `factures_remises_lister`"),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La facture est un brouillon, ou n'est pas « émise » : rien ne part ; voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::rendu::REFUS_BROUILLON_FACTURE, "en_ligne": {"version": 1, "donnee": {}}})),
        (status = 422, description = "Client sans adresse électronique, adresse non valable, ou fichier au-delà de la taille permise : rien ne part, la raison est dite", body = Erreur,
            example = json!({"code": "client_sans_adresse", "message": domaine::remise::REFUS_SANS_ADRESSE})),
        (status = 429, description = "Trop d'envois de cette facture dans l'heure", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": "Trop d'essais en peu de temps : réessayez plus tard."})),
    )
)]
pub async fn remettre(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let p = etat.pool.clone();
    let (documents, remises) = (DocumentsARemettreSqlx::new(p.clone()), DepotRemisesSqlx::new(p));
    let cas = RemettreDevisParCourriel { documents: &documents, rendu: &RenduTypst, remises: &remises, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    match cas.executer_pour(&ctx.0, Source::Facture, &id).await {
        Ok(_) => {
            etat.postier.signaler();
            HttpResponse::Accepted().finish()
        }
        Err(ErreurRemise::Etat(message)) => super::emission::conflit_facture(&etat, &ctx.0, &id, &message).await,
        Err(ErreurRemise::Destinataire { code, message }) => HttpResponse::UnprocessableEntity().json(Erreur::new(code, &message)),
        Err(ErreurRemise::TropLourd(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message)),
        Err(ErreurRemise::TropDEnvois) => reponse(&application::ErreurApplication::TropDEssais),
        Err(ErreurRemise::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/remises", operation_id = "factures_remises_lister", tag = "factures",
    summary = "Voir les envois d'une facture par courriel",
    description = "Les envois demandés pour cette facture, les plus récents d'abord : l'adresse, le moment de la demande, l'état (en attente, fait — et quand —, abandonné et pourquoi). Un brouillon n'en a aucun.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 200, description = "Les envois de la facture", body = RemisesVue,
            example = json!({"remises": [{"envoye_a": "client@exemple.invalid", "demandee_le": "2026-11-20T09:00:00Z", "etat": "faite", "faite_le": "2026-11-20T09:00:02Z", "raison": null}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let p = etat.pool.clone();
    let (documents, remises) = (DocumentsARemettreSqlx::new(p.clone()), DepotRemisesSqlx::new(p));
    match (ListerRemisesDevis { documents: &documents, remises: &remises }).executer_pour(&ctx.0, Source::Facture, &id).await {
        Ok(l) => HttpResponse::Ok().json(RemisesVue { remises: l.into_iter().map(RemiseVue::from).collect() }),
        Err(e) => reponse(&e),
    }
}
