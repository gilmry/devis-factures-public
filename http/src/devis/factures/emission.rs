//! Story 6.3 — émettre une facture (FR-052 ; ADR-016 ; G1, G3, G4, G8), la marquer envoyée. Module
//! enfant des routes de la facture (`super`) : il en reprend la vue. Avant l'émission, le service
//! montre l'avertissement que le profil exige (6.10) et en garde la trace ; l'émission relit cette
//! trace, recalcule les montants à la date d'émission et fait sceller la facture par le cœur. Une
//! facture émise se lit telle que son instantané l'a figée. Toutes de portée « Compte » ; une facture
//! d'un autre compte répond exactement comme une facture absente (404).
use actix_web::{web, HttpResponse};
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::emission::DepotFacturesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::devis::LireBrouillon;
use application::emission::LireDocumentEmis;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::factures::emission::{EmettreFacture, MarquerEnvoyee};
use application::factures::erreur_de_facture;
use application::identite::Contexte;
use domaine::factures::{EmissionFactures, EtatDeLaFacture};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{vue_facture, EtatFacture, FactureVue};
use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, EnLigne, Erreur, ErreurConflit};
use crate::AppState;

/// Le refus d'une émission : un brouillon incomplet (chaque manque nommé).
pub const MESSAGE_INCOMPLETE: &str = "Cette facture ne peut pas encore être émise.";
/// Le refus du scellement : interdiction du profil, avertissement jamais montré (la cause nommée).
pub const MESSAGE_REFUSEE: &str = "Cette facture ne peut pas être émise telle quelle.";

/// Le document émis d'une facture : sa référence, sa date d'émission.
#[derive(Serialize, ToSchema)]
pub struct EmissionVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    document_id: String,
    /// La référence attribuée par le service à l'émission (préfixe réglé et rang).
    #[schema(example = "F-1")]
    reference: Option<String>,
    /// Date d'émission, au fuseau du profil.
    #[schema(example = "2026-11-20")]
    emis_le: String,
}

/// Une facture émise : ses montants et son client tels que l'instantané les a figés ; son état et
/// son document. Un brouillon reste tel quel.
pub(super) async fn emise(etat: &AppState, ctx: &Contexte, v: &mut FactureVue) -> Result<(), application::ErreurApplication> {
    let Some(e) = DepotFacturesSqlx::new(etat.pool.clone()).etat(&ctx.compte_id, &v.id).await? else { return Ok(()) };
    v.version = e.version.valeur();
    v.etat = match e.etat {
        EtatDeLaFacture::Brouillon => return Ok(()),
        EtatDeLaFacture::Emise => EtatFacture::Emise,
        EtatDeLaFacture::Envoyee => EtatFacture::Envoyee,
    };
    let document = e.document.ok_or_else(|| application::ErreurApplication::Depot("facture émise sans document".into()))?;
    let doc = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(etat.pool.clone()) }.executer(ctx, &document).await?;
    let i: serde_json::Value = serde_json::from_str(&doc.instantane).map_err(|_| application::ErreurApplication::Depot("instantané illisible".into()))?;
    let reference = match (&doc.serie, doc.rang) {
        (Some(s), Some(r)) => Some(adaptateurs::envoi::reference(s, r)),
        _ => None,
    };
    let r = crate::devis::regle(etat, ctx).await?;
    v.montants = crate::envoi::montants_scelles(&i, r.as_ref())
        .zip(r.as_ref())
        .and_then(|(m, r)| crate::devis::montants_vue(&application::chiffrage::Chiffrage { montants: Some(m), manquants: Vec::new() }, r));
    if let (Some(c), Some(nom)) = (v.client.as_mut(), crate::envoi::client_scelle(&i)) {
        c.nom = nom;
    }
    v.manquants = Vec::new();
    v.indicatif = false;
    v.echeance_passee = false;
    v.emission = Some(EmissionVue { document_id: doc.id, reference, emis_le: doc.emis_le });
    Ok(())
}

/// Une écriture sur la version montrée (émettre, marquer envoyée).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionEntree {
    #[schema(example = 1)]
    version: Option<u64>,
}

/// L'avertissement à montrer avant de confirmer l'émission (6.10) ; `null` : rien à montrer.
#[derive(Serialize, ToSchema)]
pub struct AvertissementVue {
    #[schema(example = "Ce service n'est pas raccordé au dispositif que votre pays exige.")]
    pub(super) avertissement: Option<String>,
}

/// Relit la facture et la rend sous sa vue (émise ou brouillon).
async fn relue(etat: &AppState, ctx: &Contexte, id: &str) -> Result<FactureVue, application::ErreurApplication> {
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    let b = (LireBrouillon { devis: &d }).executer(ctx, id).await?;
    vue_facture(etat, ctx, &b).await
}

/// Un conflit qui porte la facture en ligne, sous sa vue.
pub(super) async fn conflit_facture(etat: &AppState, ctx: &Contexte, id: &str, message: &str) -> HttpResponse {
    match relue(etat, ctx, id).await.map(|v| (v.version, serde_json::to_value(&v))) {
        Ok((version, Ok(donnee))) => HttpResponse::Conflict().json(ErreurConflit { code: "conflit".into(), message: message.into(), en_ligne: EnLigne { version, donnee } }),
        Ok((_, Err(_))) => reponse(&application::ErreurApplication::Depot("vue du conflit".into())),
        Err(e) => reponse(&e),
    }
}

const EXEMPLE_EMISE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fa", "version": 2, "etat": "emise", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "echeance": "2026-12-31", "echeance_passee": false, "notes": null, "conditions": null, "cree_le": "2026-11-20T08:30:00Z", "modifie_le": "2026-11-20T09:00:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": false, "devis_origine": null, "emission": {"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "reference": "F-1", "emis_le": "2026-11-20"}, "type_document": "facture", "acomptes": [], "finale": null, "avertissement_acomptes": null}"#;

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/avertissement", operation_id = "factures_avertir", tag = "factures",
    summary = "Montrer l'avertissement avant d'émettre une facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Avant de confirmer l'émission, le service lit dans le profil du pays de l'entreprise l'avertissement exigé pour une facture (dispositif « requis, non raccordé »), en garde la trace pour cette facture et le rend ; l'émission relira cette trace (jamais l'écran). Rien à montrer : `null`, aucune trace. Pays non choisi : 400.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    responses(
        (status = 200, description = "L'avertissement montré (ou `null`)", body = AvertissementVue,
            example = json!({"avertissement": "Texte d'avertissement du profil."})),
        (status = 400, description = "Pays de l'entreprise non choisi", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [application::emission::MESSAGE_SANS_PAYS]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La facture est déjà émise : voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::factures::MESSAGE_DEJA_EMISE, "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_EMISE).unwrap()}})),
    )
)]
pub async fn avertir(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let f = DepotFacturesSqlx::new(etat.pool.clone());
    let type_document = match f.etat(&ctx.0.compte_id, &id).await {
        Ok(None) => return reponse(&application::ErreurApplication::Introuvable),
        Ok(Some(e)) if e.etat != EtatDeLaFacture::Brouillon => return conflit_facture(&etat, &ctx.0, &id, domaine::factures::MESSAGE_DEJA_EMISE).await,
        // 6.9 : l'avertissement est celui du type que la base garde (facture, facture d'acompte).
        Ok(Some(e)) => e.type_document,
        Err(e) => return reponse(&e.into()),
    };
    let (reglages, avertissements) = (DepotReglagesSqlx::new(etat.pool.clone()), DepotAvertissementsSqlx::new(etat.pool.clone()));
    let cas = PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements };
    match cas.executer(&ctx.0, &id, type_document).await {
        Ok(avertissement) => HttpResponse::Ok().json(AvertissementVue { avertissement }),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/emission", operation_id = "factures_emettre", tag = "factures",
    summary = "Émettre une facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version du brouillon que l'écran a montrée, et après l'avertissement (`/avertissement`) quand le profil l'exige : un brouillon complet est émis — référence attribuée par le service seul, montants recalculés à la date d'émission avec le profil du jour, instantané scellé par le cœur, qui y inscrit sa version, interdictions du profil contrôlées avant de sceller —, « émise ». Elle ne se modifie plus, ne revient pas en brouillon et ne se supprime plus (seul un avoir la corrige). Brouillon incomplet, interdiction touchée, avertissement jamais montré : 422, chaque cause nommée, rien n'est émis, aucune référence consommée.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    request_body(content = VersionEntree, example = json!({"version": 1})),
    responses(
        (status = 200, description = "Facture émise : sa référence, son contenu figé", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_EMISE).unwrap())),
        (status = 400, description = "Version absente ou nulle, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le brouillon a changé entre-temps, ou la facture est déjà émise : rien n'est émis ; voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::factures::MESSAGE_DEJA_EMISE, "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_EMISE).unwrap()}})),
        (status = 422, description = "Brouillon incomplet, interdiction du profil, ou avertissement jamais montré : chaque cause nommée, rien n'est émis", body = Erreur,
            example = json!({"code": "facture_incomplete", "message": MESSAGE_INCOMPLETE, "details": ["Le client est à rattacher.", "Ligne 1 : le prix n'est pas renseigné."]})),
    )
)]
pub async fn emettre(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<VersionEntree>) -> HttpResponse {
    let p = etat.pool.clone();
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::factures(p.clone()), DepotEnvoiSqlx::new(p.clone()), DepotLogosSqlx::new(p.clone()), DepotReglagesSqlx::new(p.clone()));
    let (numerotations, entreprises, identifiants, clients) = (DepotNumerotationSqlx::new(p.clone()), DepotEntreprisesSqlx::new(p.clone()), DepotIdentifiantsSqlx::new(p.clone()), DepotClientsSqlx::new(p.clone()));
    let (factures, avertissements) = (DepotFacturesSqlx::new(p.clone()), DepotAvertissementsSqlx::new(p));
    let horloge = HorlogeDuFuseau::systeme();
    let coeur = identite();
    let lecture = EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &horloge,
        catalogue: catalogue_livre(),
        coeur: &coeur,
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    };
    let document = adaptateurs::envoi::nouvel_identifiant();
    match (EmettreFacture { lecture: &lecture, factures: &factures, avertissements: &avertissements }).executer(&ctx.0, &id, corps.version, &document).await {
        Ok(_) => match relue(&etat, &ctx.0, &id).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(ErreurEnvoi::Incomplet(manques)) => HttpResponse::UnprocessableEntity().json(Erreur::new("facture_incomplete", MESSAGE_INCOMPLETE).avec_details(manques)),
        Err(ErreurEnvoi::Refusee(r)) => HttpResponse::UnprocessableEntity().json(Erreur::new("emission_refusee", MESSAGE_REFUSEE).avec_details(vec![r.to_string()])),
        Err(ErreurEnvoi::Perime(message)) => conflit_facture(&etat, &ctx.0, &id, &message).await,
        Err(ErreurEnvoi::Application(e)) => reponse(&erreur_de_facture(e)),
    }
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/envoi", operation_id = "factures_marquer_envoyee", tag = "factures",
    summary = "Marquer une facture émise « envoyée »",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Une facture émise, remise au client, se marque « envoyée », depuis la version montrée ; seuls son état et sa version changent. Un brouillon, une facture déjà marquée, une version passée : 409, rien n'est écrit.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = VersionEntree, example = json!({"version": 2})),
    responses(
        (status = 200, description = "Facture marquée « envoyée »", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_EMISE).unwrap())),
        (status = 400, description = "Version absente ou nulle, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Pas émise, déjà marquée, ou version passée : voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::factures::MESSAGE_PAS_EMISE, "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_EMISE).unwrap()}})),
    )
)]
pub async fn marquer_envoyee(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<VersionEntree>) -> HttpResponse {
    let f = DepotFacturesSqlx::new(etat.pool.clone());
    match (MarquerEnvoyee { factures: &f }).executer(&ctx.0, &id, corps.version).await {
        Ok(_) => match relue(&etat, &ctx.0, &id).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(ErreurEnvoi::Perime(message)) => conflit_facture(&etat, &ctx.0, &id, &message).await,
        Err(ErreurEnvoi::Application(e)) => reponse(&e),
        Err(_) => reponse(&application::ErreurApplication::Depot("issue inattendue".into())),
    }
}

/// Modifier, supprimer, compléter une facture émise : 409, avec la facture en ligne ; `None` pour
/// un brouillon (ou une facture absente : la route suit son cours et répond 404).
pub(super) async fn deja_emise(etat: &AppState, ctx: &Contexte, id: &str) -> Option<HttpResponse> {
    match DepotFacturesSqlx::new(etat.pool.clone()).etat(&ctx.compte_id, id).await {
        Ok(Some(e)) if e.etat != EtatDeLaFacture::Brouillon => Some(conflit_facture(etat, ctx, id, domaine::factures::MESSAGE_DEJA_EMISE).await),
        Ok(_) => None,
        Err(e) => Some(reponse(&e.into())),
    }
}

/// L'état et la référence de chaque facture du compte (la liste).
pub(super) async fn etats_de_la_liste(etat: &AppState, ctx: &Contexte) -> Result<std::collections::HashMap<String, (EtatFacture, Option<String>)>, application::ErreurApplication> {
    Ok(DepotFacturesSqlx::new(etat.pool.clone())
        .etats(&ctx.compte_id)
        .await?
        .into_iter()
        .map(|(id, e, reference)| {
            let e = match e {
                EtatDeLaFacture::Brouillon => EtatFacture::Brouillon,
                EtatDeLaFacture::Emise => EtatFacture::Emise,
                EtatDeLaFacture::Envoyee => EtatFacture::Envoyee,
            };
            (id, (e, reference))
        })
        .collect())
}
