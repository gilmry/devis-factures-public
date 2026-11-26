//! Routes des brouillons de facture (story 6.2 ; FR-051) : préparer une facture sans devis, la
//! lire, la lister, la modifier (dont rattacher un client), la supprimer. **Mêmes cas d'usage, mêmes
//! règles, mêmes réponses que le brouillon de devis** (module parent) : seules les tables
//! (`brouillon_facture`, `ligne_brouillon_facture`) et la date portée (l'échéance au lieu de la
//! validité) changent. Module enfant de `devis` : il en reprend les vues des lignes et des montants
//! sans les recopier. Toutes de portée « Compte » ; un brouillon d'un autre compte répond exactement
//! comme un brouillon absent (404).

use actix_web::{web, HttpResponse};
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::factures::DepotConversionsSqlx;
use application::chiffrage::RegleDesLignes;
use application::devis::{CreerBrouillon, LireBrouillon, ListerBrouillons, ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::factures::{erreur_de_facture, pour_une_facture};
use application::identite::Contexte;
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne};
use domaine::factures::{echeance_passee, OriginesFactures};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{regle, saisie, vue_chiffree, BrouillonVue, ClientDuBrouillonVue, ExclusionEntree, LigneEntree, LigneVue, MontantsVue};
use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, EnLigne, Erreur, ErreurConflit, MESSAGE_CONFLIT};
use crate::AppState;

/// Story 6.9 : la facture d'acompte (la demander, son type, ses liens).
pub mod acompte;
/// Story 6.3 : émettre une facture, la marquer envoyée.
pub mod avoirs;
/// Le lien de consultation d'une facture émise ou d'un avoir : le demander, le retirer, l'ouvrir sans compte (story 5.7).
pub mod consultation;
pub mod emission;
/// Story 6.6 : les paiements reçus d'une facture émise.
pub mod paiements;
pub mod registre;
pub mod remise;

/// État d'une facture : un brouillon n'a ni référence, ni instantané, ni total gardé ; émise (6.3),
/// elle a sa référence et son contenu figé ; envoyée, elle a été remise au client.
#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EtatFacture {
    Brouillon,
    Emise,
    Envoyee,
}

/// Préparer un brouillon de facture : son identifiant est tiré par l'écran (UUID), une fois par
/// formulaire ; le client est facultatif (« à rattacher »).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FactureCreer {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fa")]
    id: String,
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    lignes: Vec<LigneEntree>,
    /// Date d'échéance facultative (AAAA-MM-JJ) : la date à laquelle le paiement est attendu. Passée,
    /// elle est gardée (l'écran en avertit).
    #[serde(default)]
    #[schema(example = "2026-12-31")]
    echeance: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    conditions: Option<String>,
    #[serde(default)]
    exclusions: Vec<ExclusionEntree>,
}

/// Modifier un brouillon de facture : la version dont on part, et le brouillon entier.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FactureModifier {
    #[schema(example = 1)]
    version: Option<u64>,
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    lignes: Vec<LigneEntree>,
    #[serde(default)]
    #[schema(example = "2026-12-31")]
    echeance: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    conditions: Option<String>,
    #[serde(default)]
    exclusions: Vec<ExclusionEntree>,
}

/// Supprimer un brouillon de facture, depuis la version montrée.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FactureSupprimer {
    #[schema(example = 1)]
    version: Option<u64>,
}

/// Un brouillon de facture, tel qu'il est en ligne. Aucune référence : c'est un brouillon.
#[derive(Serialize, ToSchema)]
pub struct FactureVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fa")]
    id: String,
    #[schema(example = 1)]
    version: u64,
    etat: EtatFacture,
    a_rattacher: bool,
    client: Option<ClientDuBrouillonVue>,
    lignes: Vec<LigneVue>,
    #[schema(example = "2026-12-31")]
    echeance: Option<String>,
    /// Vrai si l'échéance est antérieure au jour (date du service) : un avertissement, jamais un refus.
    echeance_passee: bool,
    notes: Option<String>,
    conditions: Option<String>,
    #[schema(example = "2026-11-20T08:30:00Z")]
    cree_le: String,
    #[schema(example = "2026-11-20T08:30:00Z")]
    modifie_le: String,
    /// Montants calculés par le service seul, selon la règle du pays du compte : indicatifs (recalculés
    /// à l'émission) ; absents tant qu'une ligne manque d'un prix ou d'un traitement.
    montants: Option<MontantsVue>,
    manquants: Vec<String>,
    exclusions: Vec<ExclusionEntree>,
    /// Toujours vrai pour un brouillon.
    indicatif: bool,
    /// Story 6.1 : le devis dont la facture est la transformation (sa trace) ; absent pour une facture
    /// préparée sans devis.
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    devis_origine: Option<String>,
    /// Story 6.3 : le document émis (référence, date d'émission) ; absent pour un brouillon.
    emission: Option<emission::EmissionVue>,
    /// Story 6.9 : le type de la facture, tel que la base le garde (jamais repris de l'écran).
    type_document: acompte::TypeFacture,
    /// Story 6.9 : les factures d'acompte du même devis (elle-même exceptée), de la plus ancienne à
    /// la plus récente ; vide pour une facture sans devis.
    acomptes: Vec<acompte::FactureLieeVue>,
    /// Story 6.9 : la facture finale du même devis (sa transformation), vue depuis une facture d'acompte.
    finale: Option<acompte::FactureLieeVue>,
    /// Story 6.9 : sur une facture finale dont le devis a des factures d'acompte émises, le service
    /// prévient que **rien n'est déduit par calcul** ; absent sinon.
    avertissement_acomptes: Option<String>,
}

/// Une ligne de la liste des factures.
#[derive(Serialize, ToSchema)]
pub struct FactureResume {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fa")]
    id: String,
    #[schema(example = 1)]
    version: u64,
    etat: EtatFacture,
    a_rattacher: bool,
    client: Option<ClientDuBrouillonVue>,
    #[schema(example = 2)]
    lignes: u32,
    #[schema(example = "2026-12-31")]
    echeance: Option<String>,
    #[schema(example = "2026-11-20T08:30:00Z")]
    cree_le: String,
    /// Story 6.3 : la référence d'une facture émise ; absente pour un brouillon.
    #[schema(example = "F-1")]
    reference: Option<String>,
    /// Story 6.9 : le type de la facture.
    type_document: acompte::TypeFacture,
}

/// Les brouillons de facture du compte, le plus récemment créé d'abord.
#[derive(Serialize, ToSchema)]
pub struct ListeFactures {
    factures: Vec<FactureResume>,
}

/// La vue d'un brouillon de facture, depuis celle du brouillon (mêmes lignes, mêmes montants).
fn en_facture(v: BrouillonVue, b: &BrouillonDeDevis) -> FactureVue {
    FactureVue {
        id: v.id,
        version: v.version,
        etat: EtatFacture::Brouillon,
        a_rattacher: v.a_rattacher,
        client: v.client,
        lignes: v.lignes,
        echeance: v.validite,
        echeance_passee: echeance_passee(b, adaptateurs::profils::date_du_jour()),
        notes: v.notes,
        conditions: v.conditions,
        cree_le: v.cree_le,
        modifie_le: v.modifie_le,
        montants: v.montants,
        manquants: v.manquants,
        exclusions: v.exclusions,
        indicatif: true,
        devis_origine: None,
        emission: None,
        type_document: acompte::TypeFacture::Facture,
        acomptes: Vec::new(),
        finale: None,
        avertissement_acomptes: None,
    }
}

async fn vue_facture(etat: &AppState, ctx: &Contexte, b: &BrouillonEnLigne) -> Result<FactureVue, application::ErreurApplication> {
    let mut v = en_facture(vue_chiffree(etat, ctx, b).await?, &b.brouillon.donnee);
    v.devis_origine = DepotConversionsSqlx::new(etat.pool.clone()).origine(&ctx.compte_id, &b.id).await?;
    emission::emise(etat, ctx, &mut v).await?;
    acompte::lier(etat, ctx, &mut v).await?;
    Ok(v)
}

fn resume(b: &BrouillonEnLigne, etats: &std::collections::HashMap<String, (EtatFacture, Option<String>)>, types: &std::collections::HashMap<String, acompte::TypeFacture>) -> FactureResume {
    let d = &b.brouillon.donnee;
    let (etat, reference) = etats.get(&b.id).cloned().unwrap_or((EtatFacture::Brouillon, None));
    FactureResume {
        id: b.id.clone(),
        version: b.brouillon.version.valeur(),
        etat,
        a_rattacher: d.a_rattacher(),
        client: b.client.as_ref().map(|c| ClientDuBrouillonVue::new(&c.id, &c.nom)),
        lignes: u32::try_from(d.lignes().len()).unwrap_or(u32::MAX),
        echeance: d.validite().map(|e| e.to_string()),
        cree_le: b.cree_le.clone(),
        reference,
        type_document: types.get(&b.id).copied().unwrap_or(acompte::TypeFacture::Facture),
    }
}

/// Un refus d'écriture : un conflit porte le brouillon en ligne, relu sous sa vue ; tout autre refus
/// suit la traduction commune, dit pour une facture.
async fn refus(etat: &AppState, depot: &DepotDevisSqlx, ctx: &Contexte, id: &str, r: RefusEcriture<BrouillonDeDevis>) -> HttpResponse {
    match pour_une_facture(r) {
        RefusEcriture::Conflit(en_ligne) => match (LireBrouillon { devis: depot }).executer(ctx, id).await {
            Ok(b) => match vue_facture(etat, ctx, &b).await.map(|v| serde_json::to_value(v)) {
                Ok(Ok(donnee)) => HttpResponse::Conflict().json(ErreurConflit {
                    code: "conflit".into(),
                    message: MESSAGE_CONFLIT.into(),
                    en_ligne: EnLigne { version: en_ligne.version.valeur(), donnee },
                }),
                Ok(Err(_)) => reponse(&application::ErreurApplication::Depot("vue du conflit".into())),
                Err(e) => reponse(&e),
            },
            Err(e) => reponse(&e),
        },
        RefusEcriture::Autre(e) => reponse(&e),
    }
}

const EXEMPLE_VUE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fa", "version": 1, "etat": "brouillon", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "echeance": "2026-12-31", "echeance_passee": false, "notes": null, "conditions": null, "cree_le": "2026-11-20T08:30:00Z", "modifie_le": "2026-11-20T08:30:00Z", "montants": null, "manquants": ["Ligne 1 : le prix n'est pas renseigné."], "exclusions": [], "indicatif": true, "devis_origine": null, "emission": null, "type_document": "facture", "acomptes": [], "finale": null, "avertissement_acomptes": null}"#;

#[utoipa::path(
    post, path = "/api/v1/factures", operation_id = "factures_creer", tag = "factures",
    summary = "Préparer une facture sans devis",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Mêmes règles que le brouillon de devis, une date d'échéance à la place de la date de validité. L'identifiant est tiré par l'écran ; la même création rejouée ne crée rien de plus. Client facultatif (« à rattacher ») ; un client absent, ou d'un autre compte : 404 ; archivé : 422. Un brouillon n'a ni référence ni instantané ; ses montants sont indicatifs.",
    security(("session" = [])),
    request_body(content = FactureCreer, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fa", "lignes": [{"designation": "Pose de carrelage", "quantite": "12,5", "unite": "m²"}], "echeance": "2026-12-31"})),
    responses(
        (status = 201, description = "Brouillon de facture créé (ou création rejouée)", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 400, description = "Mêmes refus que le brouillon de devis ; échéance mal formée ; champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::factures::MESSAGE_ECHEANCE]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Client choisi introuvable (absent, ou d'un autre compte) : rien n'est écrit", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Le client choisi est archivé : rien n'est écrit", body = Erreur,
            example = json!({"code": "client_archive", "message": domaine::clients::MESSAGE_RATTACHER_ARCHIVE})),
        (status = 409, description = "Le même identifiant porte déjà un autre brouillon : voici le brouillon en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn creer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<FactureCreer>) -> HttpResponse {
    let c = corps.into_inner();
    let s = saisie(c.client_id, c.lignes, c.echeance, c.notes, c.conditions, c.exclusions);
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    let clients = DepotClientsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let saisie_regle = regle.as_ref().map(RegleDesLignes::saisie);
    match (CreerBrouillon { devis: &d, clients: &clients, regle: saisie_regle }).executer(&ctx.0, &c.id, &s).await {
        Ok(b) => match vue_facture(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Created().json(v),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&etat, &d, &ctx.0, &c.id, r).await,
    }
}

#[utoipa::path(
    get, path = "/api/v1/factures/{id}", operation_id = "factures_lire", tag = "factures",
    summary = "Consulter un brouillon de facture",
    description = "Tout le brouillon, sa version, la fiche de son client telle qu'elle est aujourd'hui, ses montants indicatifs (ou ce qui manque pour les calculer) et si son échéance est passée. Un brouillon absent, et celui d'un autre compte, répondent exactement de la même façon (404).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    responses(
        (status = 200, description = "Le brouillon de facture", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Brouillon introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    match (LireBrouillon { devis: &d }).executer(&ctx.0, &id).await {
        Ok(b) => match vue_facture(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/factures", operation_id = "factures_lister", tag = "factures",
    summary = "Lister ses brouillons de facture",
    description = "Tous les brouillons de facture du compte, le plus récemment créé d'abord, chacun avec son client (fiche à jour) ou « à rattacher ». Rien d'un autre compte.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Les brouillons de facture du compte (liste vide s'il n'y en a aucun)", body = ListeFactures,
            example = json!({"factures": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789fa", "version": 1, "etat": "brouillon", "a_rattacher": true, "client": null, "lignes": 0, "echeance": null, "cree_le": "2026-11-20T08:30:00Z", "reference": null, "type_document": "facture"}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    match (ListerBrouillons { devis: &d }).executer(&ctx.0).await {
        Ok(liste) => match (emission::etats_de_la_liste(&etat, &ctx.0).await, acompte::types_de_la_liste(&etat, &ctx.0).await) {
            (Ok(etats), Ok(types)) => HttpResponse::Ok().json(ListeFactures { factures: liste.iter().map(|b| resume(b, &etats, &types)).collect() }),
            (Err(e), _) | (_, Err(e)) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/factures/{id}", operation_id = "factures_modifier", tag = "factures",
    summary = "Modifier un brouillon de facture, lui rattacher un client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le brouillon entier et la version dont part la modification : appliquée seulement si c'est la version en ligne ; sinon conflit (409), avec le brouillon en ligne. Brouillon ou client absent, ou d'un autre compte : 404 ; client archivé : 422.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    request_body(content = FactureModifier, example = json!({"version": 1, "lignes": [{"designation": "Pose de carrelage", "quantite": "12,5", "unite": "m²"}], "echeance": "2026-12-31"})),
    responses(
        (status = 200, description = "Brouillon modifié, version suivante", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 400, description = "Saisie refusée, échéance mal formée, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ligne 1 : la désignation est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Brouillon ou client introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Le client choisi est archivé : rien n'est écrit", body = Erreur,
            example = json!({"code": "client_archive", "message": domaine::clients::MESSAGE_RATTACHER_ARCHIVE})),
        (status = 409, description = "Le brouillon a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn modifier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<FactureModifier>) -> HttpResponse {
    if let Some(r) = emission::deja_emise(&etat, &ctx.0, &id).await {
        return r;
    }
    let c = corps.into_inner();
    let s = saisie(c.client_id, c.lignes, c.echeance, c.notes, c.conditions, c.exclusions);
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    let clients = DepotClientsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&erreur_de_facture(e)),
    };
    let saisie_regle = regle.as_ref().map(RegleDesLignes::saisie);
    match (ModifierBrouillon { devis: &d, clients: &clients, regle: saisie_regle }).executer(&ctx.0, &id, c.version, &s).await {
        Ok(b) => match vue_facture(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&etat, &d, &ctx.0, &id, r).await,
    }
}

#[utoipa::path(
    delete, path = "/api/v1/factures/{id}", operation_id = "factures_supprimer", tag = "factures",
    summary = "Supprimer un brouillon de facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Après confirmation à l'écran, depuis la version montrée : supprimé avec ses lignes seulement si c'est la version en ligne ; sinon conflit (409). Un brouillon absent, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    request_body(content = FactureSupprimer, example = json!({"version": 1})),
    responses(
        (status = 204, description = "Brouillon de facture supprimé"),
        (status = 400, description = "Version absente ou nulle, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Brouillon introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le brouillon a changé entre-temps : rien n'est supprimé ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn supprimer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<FactureSupprimer>) -> HttpResponse {
    if let Some(r) = emission::deja_emise(&etat, &ctx.0, &id).await {
        return r;
    }
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    match (SupprimerBrouillon { devis: &d }).executer(&ctx.0, &id, corps.version).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(r) => refus(&etat, &d, &ctx.0, &id, r).await,
    }
}

/// Ajouter une prestation habituelle à un brouillon de facture (4.13, réutilisée) : la version du
/// brouillon montrée, la prestation choisie, la quantité saisie.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FacturePrestationAjouter {
    #[schema(example = 1)]
    version: Option<u64>,
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    prestation_id: String,
    #[schema(example = "2")]
    quantite: String,
}

/// Ligne ajoutée : le brouillon de facture, version suivante, et ce que la règle du jour n'a pas repris.
#[derive(Serialize, ToSchema)]
pub struct FactureAjoutVue {
    facture: FactureVue,
    avertissements: Vec<String>,
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/prestations", operation_id = "factures_ajouter_prestation", tag = "factures",
    summary = "Ajouter une prestation habituelle à un brouillon de facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Comme pour le brouillon de devis : une ligne copiée de la prestation, avec la quantité saisie, ajoutée en fin de brouillon depuis la version montrée (double appui ou brouillon modifié ailleurs : 409, jamais une ligne de trop) ; ce que la règle du jour n'offre plus est laissé « non renseigné » et dit dans `avertissements`. Brouillon ou prestation absents, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon de facture (UUID)")),
    request_body(content = FacturePrestationAjouter, example = json!({"version": 1, "prestation_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "quantite": "2"})),
    responses(
        (status = 200, description = "Ligne ajoutée", body = FactureAjoutVue,
            example = json!({"facture": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap(), "avertissements": []})),
        (status = 400, description = "Quantité nulle ou mal écrite, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La quantité doit être un nombre plus grand que zéro, par exemple 2 ou 2,5."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Brouillon ou prestation introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le brouillon a changé entre-temps : rien n'est ajouté ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn ajouter_prestation(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<FacturePrestationAjouter>) -> HttpResponse {
    if let Some(r) = emission::deja_emise(&etat, &ctx.0, &id).await {
        return r;
    }
    let c = corps.into_inner();
    let d = DepotDevisSqlx::factures(etat.pool.clone());
    let p = adaptateurs::prestations::DepotPrestationsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let ajout = application::prestations::AjouterPrestation { devis: &d, prestations: &p, regle: regle.as_ref().map(RegleDesLignes::saisie) };
    match ajout.executer(&ctx.0, &id, c.version, &c.prestation_id, &c.quantite).await {
        Ok(a) => match vue_facture(&etat, &ctx.0, &a.brouillon).await {
            Ok(v) => HttpResponse::Ok().json(FactureAjoutVue { facture: v, avertissements: a.avertissements }),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&etat, &d, &ctx.0, &id, r).await,
    }
}

// --- Story 6.1 ---------------------------------------------------------------------------------

/// Transformer un devis accepté : l'identifiant du brouillon de facture, tiré par l'écran (UUID).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TransformationEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789fa")]
    facture_id: String,
}

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/facture", operation_id = "devis_transformer", tag = "factures",
    summary = "Transformer un devis accepté en facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Un brouillon de facture naît du devis accepté, sous l'identifiant tiré par l'écran : même client, mêmes lignes (prix, remises, traitements, natures compris), mêmes exclusions, notes et conditions ; il garde la trace du devis ; le devis passe à « converti ». Ses montants seront recalculés à l'émission avec les valeurs du profil du jour. Rejouée avec le même identifiant : le même brouillon. Un devis non accepté, ou déjà transformé : 422, rien n'est écrit. Le devis d'un autre compte répond comme un devis absent (404).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    request_body(content = TransformationEntree, example = json!({"facture_id": "0190f3a2-7b1c-7d4e-8f00-0123456789fa"})),
    responses(
        (status = 201, description = "Brouillon de facture né du devis (ou transformation rejouée)", body = FactureVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 400, description = "Identifiant de facture mal formé, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [application::ecriture::MESSAGE_IDENTIFIANT]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'identifiant tiré porte déjà un autre brouillon de facture : rien n'est écrit", body = Erreur,
            example = json!({"code": "conflit", "message": application::factures::MESSAGE_IDENTIFIANT_PRIS})),
        (status = 422, description = "Devis non accepté (brouillon, envoyé, expiré, refusé, annulé), ou déjà transformé : rien n'est écrit", body = Erreur,
            example = json!({"code": application::factures::CODE_NON_ACCEPTE, "message": domaine::factures::MESSAGE_NON_ACCEPTE})),
    )
)]
pub async fn transformer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<TransformationEntree>) -> HttpResponse {
    let c = DepotConversionsSqlx::new(etat.pool.clone());
    match (application::factures::TransformerDevis { conversions: &c }).executer(&ctx.0, &id, &corps.facture_id).await {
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
