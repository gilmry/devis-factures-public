//! Routes de la facture d'acompte (story 6.9 ; FR-057) : la demander (depuis un devis accepté, ou
//! sans devis), et savoir si le pays de l'entreprise la propose. Une facture d'acompte est ensuite
//! **une facture** : elle se lit, s'écrit, s'émet, s'encaisse, se corrige par les routes des factures
//! (module parent) ; son **type** est gardé par la base, jamais repris de l'écran après la création.
//!
//! La vue d'une facture (parent) porte ce que ce module y ajoute : son type, les autres factures du
//! même devis, et l'avertissement d'une facture finale dont le devis a des acomptes émis — **rien
//! n'est déduit par calcul**.

use actix_web::{web, HttpResponse};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::factures::acompte::DepotAcomptesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::acompte::{AcompteOffert, DemanderAcompte, LireLiens, ReglesDuProfil};
use application::devis::LireBrouillon;
use application::identite::Contexte;
use domaine::acompte::{FactureDuDevis, FacturesAcompte, TYPE_ACOMPTE};
use domaine::factures::EtatDeLaFacture;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{vue_facture, EtatFacture, FactureVue};
use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// Le type d'une facture, tel que la base le garde.
#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TypeFacture {
    /// Une facture (la facture finale d'un devis, ou une facture sans devis).
    Facture,
    /// Une facture d'acompte.
    FactureAcompte,
}

impl TypeFacture {
    pub(super) fn lire(cle: &str) -> Self {
        if cle == TYPE_ACOMPTE {
            TypeFacture::FactureAcompte
        } else {
            TypeFacture::Facture
        }
    }
}

/// Une autre facture du même devis.
#[derive(Serialize, ToSchema)]
pub struct FactureLieeVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fb")]
    id: String,
    etat: EtatFacture,
    /// La référence de son document émis ; absente pour un brouillon.
    #[schema(example = "FA-1")]
    reference: Option<String>,
}

fn liee(f: FactureDuDevis) -> FactureLieeVue {
    let etat = match f.etat {
        EtatDeLaFacture::Brouillon => EtatFacture::Brouillon,
        EtatDeLaFacture::Emise => EtatFacture::Emise,
        EtatDeLaFacture::Envoyee => EtatFacture::Envoyee,
    };
    FactureLieeVue { id: f.facture_id, etat, reference: f.reference }
}

/// Pose sur la vue d'une facture son type, ses liens et l'avertissement des acomptes.
pub(super) async fn lier(etat: &AppState, ctx: &Contexte, v: &mut FactureVue) -> Result<(), application::ErreurApplication> {
    let (acomptes, reglages, horloge) = (DepotAcomptesSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()), HorlogeDuFuseau::systeme());
    let regles = ReglesDuProfil { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages };
    let lus = (LireLiens { acomptes: &acomptes, regles: &regles }).executer(ctx, &v.id).await?;
    v.type_document = TypeFacture::lire(&lus.liens.type_document);
    v.acomptes = lus.liens.acomptes.into_iter().map(liee).collect();
    v.finale = lus.liens.finale.map(liee);
    v.avertissement_acomptes = lus.avertissement;
    Ok(())
}

/// Le type de chaque facture du compte (pour la liste).
pub(super) async fn types_de_la_liste(etat: &AppState, ctx: &Contexte) -> Result<std::collections::HashMap<String, TypeFacture>, application::ErreurApplication> {
    Ok(DepotAcomptesSqlx::new(etat.pool.clone()).types(&ctx.compte_id).await?.into_iter().map(|(id, t)| (id, TypeFacture::lire(&t))).collect())
}

/// Demander une facture d'acompte : son identifiant est tiré par l'écran (UUID), une fois par
/// demande ; le devis est facultatif.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AcompteCreer {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fb")]
    id: String,
    /// Le devis accepté dont on demande un acompte ; absent : une facture d'acompte sans devis.
    #[serde(default)]
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    devis_id: Option<String>,
}

/// Le pays de l'entreprise propose-t-il la facture d'acompte ?
#[derive(Serialize, ToSchema)]
pub struct AcompteOffreVue {
    /// Faux tant que le pays n'est pas choisi, ou si son profil n'offre pas ce type.
    offert: bool,
}

const EXEMPLE_ACOMPTE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fb", "version": 1, "etat": "brouillon", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [], "echeance": null, "echeance_passee": false, "notes": null, "conditions": null, "cree_le": "2026-11-20T08:30:00Z", "modifie_le": "2026-11-20T08:30:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": true, "devis_origine": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "emission": null, "type_document": "facture_acompte", "acomptes": [], "finale": null, "avertissement_acomptes": null}"#;

#[utoipa::path(
    post, path = "/api/v1/acomptes", operation_id = "acomptes_creer", tag = "factures",
    summary = "Demander une facture d'acompte",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Un brouillon de facture d'acompte naît sous l'identifiant tiré par l'écran. Depuis un devis accepté (`devis_id`) : même client, mêmes notes et conditions, la trace du devis, et **aucune ligne** — le service ne calcule aucun montant d'acompte, le professionnel écrit ce qu'il demande ; le devis ne change pas d'état et reste transformable en facture ; un devis peut avoir plusieurs factures d'acompte. Sans devis : un brouillon vide. Le brouillon se complète et s'émet ensuite par les routes des factures ; il prend une référence dans la suite de son type. Refusé si le pays de l'entreprise ne propose pas ce type (ou n'est pas choisi), si le devis n'est pas accepté ou est déjà transformé. La même demande rejouée ne crée rien de plus. Le devis d'un autre compte répond comme un devis absent (404).",
    security(("session" = [])),
    request_body(content = AcompteCreer, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fb", "devis_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac"})),
    responses(
        (status = 201, description = "Brouillon de facture d'acompte créé (ou demande rejouée)", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_ACOMPTE).unwrap())),
        (status = 400, description = "Identifiant de facture mal formé, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [application::ecriture::MESSAGE_IDENTIFIANT]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'identifiant tiré porte déjà une autre facture : rien n'est écrit", body = Erreur,
            example = json!({"code": "conflit", "message": application::factures::MESSAGE_IDENTIFIANT_PRIS})),
        (status = 422, description = "Type non proposé pour le pays de l'entreprise (`acompte_non_offert`), ou devis non accepté ou déjà transformé (`acompte_refuse`) : rien n'est écrit", body = Erreur,
            example = json!({"code": application::acompte::CODE_ACOMPTE_REFUSE, "message": domaine::acompte::MESSAGE_ACOMPTE_NON_ACCEPTE})),
    )
)]
pub async fn creer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<AcompteCreer>) -> HttpResponse {
    let (acomptes, reglages, horloge) = (DepotAcomptesSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()), HorlogeDuFuseau::systeme());
    let regles = ReglesDuProfil { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages };
    match (DemanderAcompte { acomptes: &acomptes, regles: &regles }).executer(&ctx.0, &corps.id, corps.devis_id.as_deref()).await {
        Ok(facture) => {
            let d = DepotDevisSqlx::factures(etat.pool.clone());
            match (LireBrouillon { devis: &d }).executer(&ctx.0, &facture).await {
                Ok(b) => match vue_facture(&etat, &ctx.0, &b).await {
                    Ok(v) => HttpResponse::Created().json(v),
                    Err(e) => reponse(&e),
                },
                Err(e) => reponse(&e),
            }
        }
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/acomptes/offre", operation_id = "acomptes_offre_lire", tag = "factures",
    summary = "Savoir si la facture d'acompte est proposée",
    description = "Le type « facture d'acompte » n'est proposé que si le profil du pays de l'entreprise l'offre à la date du jour. Faux tant que le pays n'est pas choisi. L'écran s'en sert pour montrer, ou non, la demande d'acompte ; le service refuse de toute façon une demande que le profil n'offre pas.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Le type est-il proposé", body = AcompteOffreVue, example = json!({"offert": true})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn offre(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let (reglages, horloge) = (DepotReglagesSqlx::new(etat.pool.clone()), HorlogeDuFuseau::systeme());
    let regles = ReglesDuProfil { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages };
    match (AcompteOffert { regles: &regles }).executer(&ctx.0).await {
        Ok(offert) => HttpResponse::Ok().json(AcompteOffreVue { offert }),
        Err(e) => reponse(&e),
    }
}
