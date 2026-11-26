//! Routes des prestations habituelles (story 4.13, FR-081) : « Mes prestations » (lister ou chercher,
//! enregistrer, lire, modifier, supprimer) et **ajouter une prestation à un brouillon de devis**. Toutes
//! de portée « Compte » : le compte est celui de la session ; une prestation (ou un brouillon) d'un
//! autre compte répond exactement comme une absente (404, même corps). **Aucune monnaie n'est reçue** :
//! un prix saisi est lu dans la monnaie du profil du compte, posée par le service (garde « aucune
//! monnaie supposée ») ; un champ inconnu est refusé. Écrit à neuf.

use actix_web::{web, HttpResponse};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::prestations::DepotPrestationsSqlx;
use application::chiffrage::RegleDesLignes;
use application::ecriture::RefusEcriture;
use application::prestations::{AjouterPrestation, ChercherPrestations, CreerPrestation, LirePrestation, ModifierPrestation, SupprimerPrestation};
use domaine::prestations::{Prestation, PrestationEnLigne, SaisiePrestation};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, regle, vue_chiffree, BrouillonVue, MontantVue, TraitementVue};
use crate::erreurs::{reponse, reponse_ecriture, Erreur, ErreurConflit};
use crate::AppState;

/// Enregistrer une prestation : son identifiant est tiré par l'écran (UUID), une fois par formulaire.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrestationCreer {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    id: String,
    #[schema(example = "Pose de carrelage", max_length = 300)]
    designation: String,
    #[serde(default)]
    #[schema(example = "m²", max_length = 20)]
    unite: Option<String>,
    /// Prix unitaire hors taxe écrit (« 1500 », « 12,50 »), sans monnaie : celle du profil du compte.
    #[serde(default)]
    #[schema(example = "1500")]
    prix_unitaire: Option<String>,
    /// Traitement de taxe, une clé offerte par la règle du compte à son régime.
    #[serde(default)]
    traitement: Option<String>,
    /// Nature de l'opération, une clé prévue par la règle du compte.
    #[serde(default)]
    operation: Option<String>,
}

/// Modifier une prestation : la version dont on part, et la prestation entière.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrestationModifier {
    #[schema(example = 1)]
    version: Option<u64>,
    #[schema(example = "Pose de carrelage", max_length = 300)]
    designation: String,
    #[serde(default)]
    #[schema(max_length = 20)]
    unite: Option<String>,
    #[serde(default)]
    prix_unitaire: Option<String>,
    #[serde(default)]
    traitement: Option<String>,
    #[serde(default)]
    operation: Option<String>,
}

/// Supprimer une prestation : la version montrée.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrestationSupprimer {
    #[schema(example = 1)]
    version: Option<u64>,
}

/// Ajouter une prestation à un brouillon : la version du brouillon montrée, la prestation choisie et la
/// quantité saisie.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PrestationAjouter {
    #[schema(example = 1)]
    version: Option<u64>,
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    prestation_id: String,
    #[schema(example = "2")]
    quantite: String,
}

/// Une prestation telle qu'elle est en ligne.
#[derive(Serialize, ToSchema)]
pub struct PrestationVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    id: String,
    #[schema(example = 1)]
    version: u64,
    #[schema(example = "Pose de carrelage")]
    designation: String,
    unite: Option<String>,
    /// Absent : « non renseigné » (jamais zéro).
    prix_unitaire: Option<MontantVue>,
    /// Sous son libellé du profil ; absent : « non renseigné ».
    traitement: Option<TraitementVue>,
    /// Le traitement gardé n'est plus offert au régime du compte (régime changé).
    traitement_impossible: bool,
    operation: Option<String>,
}

/// Les prestations du compte (rangées par désignation), ou celles que le texte trouve (au plus 50).
#[derive(Serialize, ToSchema)]
pub struct ListePrestations {
    prestations: Vec<PrestationVue>,
    /// D'autres prestations correspondent au texte cherché, au-delà des 50 montrées.
    affinez: bool,
}

/// Le brouillon après l'ajout, et ce dont le professionnel est prévenu (ce que la règle du jour
/// n'offre plus est laissé « non renseigné »).
#[derive(Serialize, ToSchema)]
pub struct AjoutVue {
    devis: BrouillonVue,
    avertissements: Vec<String>,
}

/// Le texte cherché, facultatif ; vide ou absent : la liste entière. Au plus 300 caractères.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct RechercheEntree {
    /// Une partie de la désignation.
    #[param(max_length = 300)]
    texte: Option<String>,
}

fn vue_de(id: &str, version: u64, p: &Prestation, regle: Option<&RegleDesLignes>) -> PrestationVue {
    PrestationVue {
        id: id.to_string(),
        version,
        designation: p.designation().into(),
        unite: p.unite().map(Into::into),
        prix_unitaire: p.prix().map(|m| montant_vue(m.unites(), m.monnaie(), regle)),
        traitement: p.traitement().and_then(|t| regle.and_then(|r| r.libelle(t)).map(|l| TraitementVue::new(t, l))),
        traitement_impossible: p.traitement().is_some_and(|t| regle.and_then(|r| r.libelle(t)).is_none()),
        operation: p.operation().map(Into::into),
    }
}

fn vue(p: &PrestationEnLigne, regle: Option<&RegleDesLignes>) -> PrestationVue {
    vue_de(&p.id, p.prestation.version.valeur(), &p.prestation.donnee, regle)
}

fn refus(r: &RefusEcriture<Prestation>, id: &str, regle: Option<&RegleDesLignes>) -> HttpResponse {
    let version = match r {
        RefusEcriture::Conflit(v) => v.version.valeur(),
        RefusEcriture::Autre(_) => 0,
    };
    reponse_ecriture(r, |p| vue_de(id, version, p, regle))
}

const EXEMPLE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "version": 1, "designation": "Pose de carrelage", "unite": "m²", "prix_unitaire": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}, "traitement": null, "traitement_impossible": false, "operation": null}"#;
const EXEMPLE_AJOUT: &str = r#"{"devis": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 2, "etat": "brouillon", "a_rattacher": true, "client": null, "lignes": [{"designation": "Pose de carrelage", "quantite": "2", "unite": "m²", "prix_unitaire": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}, "remise": null, "traitement": null, "traitement_impossible": false, "operation": null}], "validite": null, "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-19T08:31:00Z", "montants": null, "manquants": ["Ligne 1 : le traitement de taxe n'est pas renseigné."], "exclusions": [], "indicatif": true}, "avertissements": []}"#;

fn exemple(texte: &str) -> serde_json::Value {
    serde_json::from_str(texte).expect("exemple écrit à la main")
}

#[utoipa::path(
    get, path = "/api/v1/prestations", operation_id = "prestations_lister", tag = "prestations",
    summary = "Lister ses prestations habituelles, ou les chercher par une partie de leur désignation",
    description = "Sans texte : toutes les prestations du compte, rangées par désignation (ordre stable). Avec un texte : celles dont la désignation le contient, accents, casse et espaces autour sans effet, `%`, `_` et `\\` cherchés comme des caractères, au plus 50 (`affinez` dit qu'il y en a d'autres). Rien d'un autre compte.",
    security(("session" = [])),
    params(RechercheEntree),
    responses(
        (status = 200, description = "Les prestations du compte, ou celles que le texte trouve (liste vide s'il n'y en a aucune)", body = ListePrestations,
            example = json!({"prestations": [exemple(EXEMPLE)], "affinez": false})),
        (status = 400, description = "Texte cherché plus long que la désignation, ou paramètre inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le texte cherché ne peut dépasser 300 caractères."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, recherche: web::Query<RechercheEntree>) -> HttpResponse {
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let texte = recherche.into_inner().texte.unwrap_or_default();
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    match (ChercherPrestations { prestations: &p }).executer(&ctx.0, &texte).await {
        Ok(l) => HttpResponse::Ok().json(ListePrestations { affinez: l.affinez, prestations: l.prestations.iter().map(|x| vue(x, regle.as_ref())).collect() }),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/prestations", operation_id = "prestation_creer", tag = "prestations",
    summary = "Enregistrer une prestation habituelle",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Au moins la désignation ; unité, prix unitaire hors taxe (sans monnaie : celle du profil du compte, posée par le service), traitement de taxe et nature de l'opération facultatifs (clés de la règle du compte). L'identifiant est tiré par l'écran ; la même création rejouée ne crée rien de plus. Le même identifiant avec un autre contenu : conflit.",
    security(("session" = [])),
    request_body(content = PrestationCreer, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "designation": "Pose de carrelage", "unite": "m²"})),
    responses(
        (status = 201, description = "Prestation enregistrée (ou création rejouée)", body = PrestationVue, example = json!(exemple(EXEMPLE))),
        (status = 400, description = "Désignation vide, texte trop long, prix refusé (négatif, plus fin que l'unité mineure, sans pays choisi), traitement ou nature hors de la règle, identifiant mal formé, ou champ inconnu (une monnaie, un taux)", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La désignation est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 409, description = "Le même identifiant porte déjà une autre prestation : voici celle en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": exemple(EXEMPLE)}})),
    )
)]
pub async fn creer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<PrestationCreer>) -> HttpResponse {
    let c = corps.into_inner();
    let s = SaisiePrestation { designation: c.designation, unite: c.unite, prix_unitaire: c.prix_unitaire, traitement: c.traitement, operation: c.operation };
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let id = c.id.to_ascii_lowercase();
    match (CreerPrestation { prestations: &p, regle: regle.as_ref().map(RegleDesLignes::saisie) }).executer(&ctx.0, &c.id, &s).await {
        Ok(x) => HttpResponse::Created().json(vue(&x, regle.as_ref())),
        Err(r) => refus(&r, &id, regle.as_ref()),
    }
}

#[utoipa::path(
    get, path = "/api/v1/prestations/{id}", operation_id = "prestation_lire", tag = "prestations",
    summary = "Consulter une prestation habituelle",
    description = "Toute la prestation, et sa version. Une prestation qui n'existe pas, et celle d'un autre compte, répondent exactement de la même façon (404).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la prestation (UUID)")),
    responses(
        (status = 200, description = "La prestation", body = PrestationVue, example = json!(exemple(EXEMPLE))),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Prestation introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    match (LirePrestation { prestations: &p }).executer(&ctx.0, &id).await {
        Ok(x) => HttpResponse::Ok().json(vue(&x, regle.as_ref())),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/prestations/{id}", operation_id = "prestation_modifier", tag = "prestations",
    summary = "Modifier une prestation habituelle",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. La prestation entière, et la version dont part la modification : appliquée seulement si c'est la version en ligne ; sinon conflit (409). Aucune ligne d'un brouillon qui l'a reprise ne change (une copie). Absente, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la prestation (UUID)")),
    request_body(content = PrestationModifier, example = json!({"version": 1, "designation": "Pose de carrelage", "unite": "m²", "prix_unitaire": "1600"})),
    responses(
        (status = 200, description = "Prestation modifiée, version suivante", body = PrestationVue, example = json!(exemple(EXEMPLE))),
        (status = 400, description = "Désignation vide, texte trop long, prix refusé, traitement ou nature hors de la règle, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La désignation est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Prestation introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La prestation a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": exemple(EXEMPLE)}})),
    )
)]
pub async fn modifier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<PrestationModifier>) -> HttpResponse {
    let c = corps.into_inner();
    let s = SaisiePrestation { designation: c.designation, unite: c.unite, prix_unitaire: c.prix_unitaire, traitement: c.traitement, operation: c.operation };
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let identifiant = id.to_ascii_lowercase();
    match (ModifierPrestation { prestations: &p, regle: regle.as_ref().map(RegleDesLignes::saisie) }).executer(&ctx.0, &id, c.version, &s).await {
        Ok(x) => HttpResponse::Ok().json(vue(&x, regle.as_ref())),
        Err(r) => refus(&r, &identifiant, regle.as_ref()),
    }
}

#[utoipa::path(
    delete, path = "/api/v1/prestations/{id}", operation_id = "prestation_supprimer", tag = "prestations",
    summary = "Supprimer une prestation habituelle",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version montrée : supprimée seulement si c'est la version en ligne ; sinon conflit (409), rien n'est supprimé. Aucune ligne d'un brouillon qui l'a reprise ne change. Absente, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la prestation (UUID)")),
    request_body(content = PrestationSupprimer, example = json!({"version": 1})),
    responses(
        (status = 204, description = "Prestation supprimée"),
        (status = 400, description = "Version absente ou nulle, identifiant mal formé, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Prestation introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La prestation a changé entre-temps : rien n'est supprimé ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": exemple(EXEMPLE)}})),
    )
)]
pub async fn supprimer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<PrestationSupprimer>) -> HttpResponse {
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let identifiant = id.to_ascii_lowercase();
    match (SupprimerPrestation { prestations: &p }).executer(&ctx.0, &id, corps.version).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(r) => match regle(&etat, &ctx.0).await {
            Ok(regle) => refus(&r, &identifiant, regle.as_ref()),
            Err(e) => reponse(&e),
        },
    }
}

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/prestations", operation_id = "devis_ajouter_prestation", tag = "devis",
    summary = "Ajouter une prestation habituelle à un brouillon de devis",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Une ligne **copiée** de la prestation, avec la quantité saisie, ajoutée en fin de brouillon, depuis la version montrée du brouillon : un double appui, ou un brouillon modifié ailleurs entre-temps, est un conflit (409, le brouillon en ligne), jamais une ligne de trop. Ce que la règle du compte n'offre plus aujourd'hui (traitement hors de la liste du régime, nature non prévue, prix d'une autre monnaie) est laissé « non renseigné » (un régime à traitement imposé donne le sien à la ligne, 4.5), et dit dans `avertissements`. Les montants sont ceux du service, à la lecture. Brouillon ou prestation absents, ou d'un autre compte : 404, rien n'est écrit.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon (UUID)")),
    request_body(content = PrestationAjouter, example = json!({"version": 1, "prestation_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "quantite": "2"})),
    responses(
        (status = 200, description = "Ligne ajoutée : le brouillon, version suivante, et les avertissements", body = AjoutVue, example = json!(exemple(EXEMPLE_AJOUT))),
        (status = 400, description = "Quantité nulle ou mal écrite, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["La quantité doit être un nombre plus grand que zéro, par exemple 2 ou 2,5."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Brouillon ou prestation introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le brouillon a changé entre-temps, ou le devis est déjà envoyé : rien n'est ajouté ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": exemple(EXEMPLE_AJOUT)["devis"]}})),
    )
)]
pub async fn ajouter(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<PrestationAjouter>) -> HttpResponse {
    let c = corps.into_inner();
    let d = DepotDevisSqlx::new(etat.pool.clone());
    let p = DepotPrestationsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    // Un devis émis (4.7 à 4.9) ne reçoit plus de ligne : 409, le devis en ligne, comme sa modification.
    if let Some(r) = crate::envoi::deja_envoye(&etat, &ctx.0, &id).await {
        return r;
    }
    match (AjouterPrestation { devis: &d, prestations: &p, regle: regle.as_ref().map(RegleDesLignes::saisie) }).executer(&ctx.0, &id, c.version, &c.prestation_id, &c.quantite).await {
        Ok(a) => match vue_chiffree(&etat, &ctx.0, &a.brouillon).await {
            Ok(v) => HttpResponse::Ok().json(AjoutVue { devis: v, avertissements: a.avertissements }),
            Err(e) => reponse(&e),
        },
        Err(r) => crate::devis::refus(&d, &ctx.0, &id, &r, regle.as_ref()).await,
    }
}
