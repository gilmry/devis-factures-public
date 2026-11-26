//! Story 5.5 — le lien d'un devis remis au client (ADR-011).
//!
//! - `POST /api/v1/devis/{id}/lien` (portée « Compte ») : le professionnel demande le lien d'un devis
//!   envoyé ; un nouveau lien est tiré à chaque demande, l'ancien cesse de valoir. Un devis d'un autre
//!   compte répond exactement comme un devis absent (404) ; un état qui ne le permet pas, 409 avec le
//!   devis en ligne.
//! - `POST /api/v1/public/devis/consulter` (portée « Public », première route ouverte sans compte) :
//!   le client ouvre le devis par le jeton de son lien (lu après le `#` de l'adresse par la page, et
//!   envoyé dans le corps : jamais dans un chemin, une requête ou un journal). La réponse ne porte
//!   **aucun identifiant** (ni du devis, ni du document, ni du client, ni du compte) : l'état, et
//!   tant que le lien vaut, le devis tel que son instantané le porte. Un jeton inconnu, faux,
//!   remplacé ou de forme étrangère : la même réponse 404, freinée.
//!
//! - `POST /api/v1/public/devis/code` (story 5.6, sans compte) : le client demande un code ; il part
//!   par la file des courriels à l'adresse électronique que le devis a figée à l'envoi (202). Le
//!   devis n'attend plus de réponse, ou n'a pas d'adresse : 409 ; trop de demandes : 429.
//! - `POST /api/v1/public/devis/reponse` (story 5.6, sans compte) : le client accepte ou refuse avec
//!   le code reçu ; une seule réponse compte. Code faux, périmé, mal formé : 422 ; trop d'essais :
//!   429 ; le devis n'attend plus de réponse : 409. Chaque refus de code est freiné.
//!
//! Les réponses ne se gardent dans aucun cache (`Cache-Control: no-store`) ; la page ouverte au
//! client ne s'indexe pas (`X-Robots-Tag: noindex`).
use actix_web::{web, HttpResponse, HttpResponseBuilder};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::lien::LiensDocumentSqlx;
use adaptateurs::temps::maintenant;
use application::identite::Contexte;
use adaptateurs::reponse_lien::ReponsesParLienSqlx;
use application::lien::{ConsulterParLien, DemanderCode, ErreurParLien, ObtenirLien, RepondreParLien};
use application::reponse::ErreurSuivi;
use application::ErreurApplication;
use domaine::lien::{DevisParLien, EtatParLien, RefusCode, CODE_VALIDITE_SECONDES, MESSAGE_CODE_MAL_FORME, REFUS_CODE_EPUISE, REFUS_TROP_DE_DEMANDES};
use domaine::reponse::SensReponse;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, montants_vue, regle, MontantVue, MontantsVue};
use crate::envoi::{client_scelle, conflit, montants_scelles};
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::AppState;

/// Chemin de la page du lien, sur l'origine du service (l'écran la complète) ; le jeton suit le `#`.
pub const PAGE_DU_LIEN: &str = "/app/lien/";

/// Frein d'un jeton qui ne mène à rien (inconnu, faux, remplacé) : la réponse attend d'abord.
pub const FREIN_MS: u64 = 400;

/// Le lien d'un devis, remis au professionnel une seule fois.
#[derive(Serialize, ToSchema)]
pub struct LienVue {
    /// Le chemin de l'adresse à transmettre au client, sur l'origine du service : propre à ce devis,
    /// le jeton après le `#`.
    #[schema(example = "/app/lien/#0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    lien: String,
    /// Le client n'a pas d'adresse électronique figée au devis : il ne pourra pas répondre par le
    /// lien (aucun code ne lui parvient) ; le professionnel notera lui-même sa réponse (défaut O4).
    #[schema(example = false)]
    sans_adresse: bool,
}

/// Ouvrir un devis par son lien : le jeton lu après le `#`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConsultationEntree {
    #[schema(example = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    jeton: String,
}

impl ConsultationEntree {
    /// Le jeton reçu (story 5.7 : les routes du lien de consultation le lisent de même).
    pub fn jeton(&self) -> &str {
        &self.jeton
    }
}

/// Une ligne du devis, telle que l'instantané la porte.
#[derive(Serialize, ToSchema)]
pub struct LigneParLienVue {
    #[schema(example = "Pose de carrelage")]
    designation: String,
    #[schema(example = "12.5")]
    quantite: String,
    unite: Option<String>,
    prix_unitaire: Option<MontantVue>,
    remise: Option<MontantVue>,
    net: Option<MontantVue>,
}

/// Le devis tel que son instantané le porte, montré tant que le lien vaut.
#[derive(Serialize, ToSchema)]
pub struct ContenuParLienVue {
    /// Le nom du client, figé à l'envoi.
    #[schema(example = "Awa Diallo")]
    client: Option<String>,
    #[schema(example = "2026-12-31")]
    validite: Option<String>,
    lignes: Vec<LigneParLienVue>,
    montants: Option<MontantsVue>,
    notes: Option<String>,
    conditions: Option<String>,
}

/// Un devis vu par son lien, sans compte : aucun identifiant.
#[derive(Serialize, ToSchema)]
pub struct DevisParLienVue {
    /// `envoye` (le lien vaut), `accepte`, `refuse`, `annule` ou `expire`.
    #[schema(example = "envoye")]
    etat: String,
    /// Le client peut encore répondre : le devis est envoyé, sa validité non passée.
    #[schema(example = true)]
    peut_repondre: bool,
    /// Le nom de l'entreprise, figé à l'envoi.
    #[schema(example = "Atelier Awa")]
    entreprise: Option<String>,
    #[schema(example = "D-1")]
    reference: Option<String>,
    #[schema(example = "2026-11-19")]
    emis_le: String,
    /// Absent quand le lien ne vaut plus : l'état seul se montre.
    contenu: Option<ContenuParLienVue>,
}

fn sans_cache(mut r: HttpResponseBuilder) -> HttpResponseBuilder {
    r.insert_header(("Cache-Control", "no-store")).insert_header(("X-Robots-Tag", "noindex"));
    r
}

fn texte(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// Une valeur d'une liste de paires `[clé, valeur]` de l'instantané.
fn champ(paires: &Value, cle: &str) -> Option<String> {
    paires.as_array()?.iter().find(|c| c[0] == cle).and_then(|c| texte(&c[1]))
}

/// Le client a-t-il une adresse électronique figée au devis ?
pub(crate) fn adresse_du_client(i: &Value) -> Option<String> {
    champ(&i["parties"]["client"]["champs"], "adresse_electronique")
}

/// La vue ouverte au client, depuis l'instantané : une liste fermée de champs, jamais l'instantané
/// tel quel (il porte des identifiants).
async fn vue_par_lien(etat: &AppState, vu: EtatParLien, lu: &DevisParLien) -> Result<DevisParLienVue, ErreurApplication> {
    let i: Value = serde_json::from_str(&lu.instantane).map_err(|_| ErreurApplication::Depot("instantané illisible".into()))?;
    let entreprise = champ(&i["parties"]["emetteur"], "nom");
    let contenu = if vu.vaut() {
        let ctx = Contexte { compte_id: lu.compte.clone(), session_id: String::new() };
        let regle = regle(etat, &ctx).await?;
        let monnaie = i["montants"]["monnaie"].as_str().unwrap_or_default().to_string();
        let m = |v: &Value| v.as_i64().map(|u| montant_vue(u, &monnaie, regle.as_ref()));
        let lignes = i["lignes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|l| LigneParLienVue {
                designation: texte(&l["designation"]).unwrap_or_default(),
                quantite: texte(&l["quantite"]).unwrap_or_default(),
                unite: texte(&l["unite"]),
                prix_unitaire: m(&l["prix_unitaire"]),
                remise: m(&l["remise"]),
                net: m(&l["net"]),
            })
            .collect();
        let montants = montants_scelles(&i, regle.as_ref())
            .zip(regle.as_ref())
            .and_then(|(m, r)| montants_vue(&application::chiffrage::Chiffrage { montants: Some(m), manquants: Vec::new() }, r));
        Some(ContenuParLienVue { client: client_scelle(&i), validite: texte(&i["validite"]), lignes, montants, notes: texte(&i["notes"]), conditions: texte(&i["conditions"]) })
    } else {
        None
    };
    Ok(DevisParLienVue { etat: vu.cle().into(), peut_repondre: vu.vaut(), entreprise, reference: lu.reference.clone(), emis_le: lu.emis_le.clone(), contenu })
}

const EXEMPLE_DEVIS: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 2, "etat": "envoye", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "validite": "2026-12-31", "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-19T09:00:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": false, "envoi": {"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "reference": "D-1", "emis_le": "2026-11-19", "expire": false, "reponse": null}}"#;

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/lien", operation_id = "devis_obtenir_lien", tag = "devis",
    summary = "Obtenir le lien d'un devis envoyé, à transmettre au client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Un devis envoyé, pas expiré : un nouveau lien est tiré, propre à ce devis ; le précédent cesse de valoir (le service ne garde du jeton qu'une forme qui ne permet pas de le redonner). Le lien vaut jusqu'à la date de validité du devis. Un client sans adresse électronique au devis ne pourra pas répondre par le lien : le professionnel est prévenu qu'il notera lui-même la réponse. Un brouillon, un devis répondu, annulé ou expiré : refus nommé, aucun lien.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis (UUID)")),
    responses(
        (status = 200, description = "Lien tiré : l'adresse à transmettre au client, remise une seule fois", body = LienVue,
            example = json!({"lien": "/app/lien/#0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0", "sans_adresse": false})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "L'état du devis ne le permet pas (brouillon, répondu, annulé, expiré) : aucun lien ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::lien::REFUS_LIEN_BROUILLON, "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_DEVIS).unwrap()}})),
    )
)]
pub async fn obtenir(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let p = etat.pool.clone();
    let (devis, etats, liens) = (DepotDevisSqlx::new(p.clone()), DepotEnvoiSqlx::new(p.clone()), LiensDocumentSqlx::new(p));
    let cas = ObtenirLien { devis: &devis, etats: &etats, liens: &liens, aujourd_hui: adaptateurs::profils::date_du_jour() };
    match cas.executer(&ctx.0, &id, maintenant()).await {
        Ok((jeton, lu)) => {
            let sans_adresse = serde_json::from_str::<Value>(&lu.instantane).map(|i| adresse_du_client(&i).is_none()).unwrap_or(true);
            sans_cache(HttpResponse::Ok()).json(LienVue { lien: format!("{PAGE_DU_LIEN}#{jeton}"), sans_adresse })
        }
        Err(ErreurSuivi::Refusee(message)) => conflit(&etat, &ctx.0, &id, &message).await,
        Err(ErreurSuivi::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/public/devis/consulter", operation_id = "lien_consulter", tag = "lien",
    summary = "Ouvrir un devis par son lien, sans compte",
    description = "Route ouverte sans compte. Le jeton est celui de l'adresse du lien, lu après le `#` par la page. Tant que le lien vaut (devis envoyé, sa validité non passée), le devis tel que son contenu figé à l'envoi le porte ; sinon l'état seul (accepté, refusé, annulé, expiré). La réponse ne porte aucun identifiant. Un lien inconnu, faux ou remplacé par une redemande : la même réponse, freinée. Rien ne s'y modifie.",
    request_body(content = ConsultationEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0"})),
    responses(
        (status = 200, description = "Le devis, ou son état seul", body = DevisParLienVue,
            example = json!({"etat": "envoye", "peut_repondre": true, "entreprise": "Atelier Awa", "reference": "D-1", "emis_le": "2026-11-19",
                "contenu": {"client": "Awa Diallo", "validite": "2026-12-31", "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²",
                    "prix_unitaire": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}, "remise": null,
                    "net": {"unites_mineures": 18750, "monnaie": "ZZZ", "decimales": 0, "affiche": "18 750 Z", "saisie": "18750"}}],
                    "montants": null, "notes": null, "conditions": null}})),
        (status = 400, description = "Champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 404, description = "Lien inconnu, faux ou remplacé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 503, description = "Service momentanément indisponible", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn consulter(etat: web::Data<AppState>, corps: web::Json<ConsultationEntree>) -> HttpResponse {
    let liens = LiensDocumentSqlx::new(etat.pool.clone());
    let issue = ConsulterParLien { liens: &liens, aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(&corps.jeton).await;
    let r = match issue {
        Ok((vu, lu)) => vue_par_lien(&etat, vu, &lu).await.map(|v| sans_cache(HttpResponse::Ok()).json(v)),
        Err(e) => Err(e),
    };
    match r {
        Ok(r) => r,
        Err(ErreurApplication::Introuvable) => {
            tokio::time::sleep(std::time::Duration::from_millis(FREIN_MS)).await;
            let mut r = reponse(&ErreurApplication::Introuvable);
            r.headers_mut().insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static("no-store"));
            r
        }
        Err(e) => reponse(&e),
    }
}


// --- Story 5.6 : répondre par le lien, avec un code ---------------------------------------------

/// Demande de code acceptée : le code part à l'adresse que porte le devis.
#[derive(Serialize, ToSchema)]
pub struct CodeDemandeVue {
    /// Durée pendant laquelle le code vaut, en minutes.
    #[schema(example = 10)]
    valable_minutes: i64,
}

/// Répondre au devis par son lien : le jeton lu après le `#`, le code reçu par courriel, le sens.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReponseParLienEntree {
    #[schema(example = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    jeton: String,
    /// Les six chiffres reçus par courriel.
    #[schema(example = "042917")]
    code: String,
    /// `accepte` ou `refuse`.
    #[schema(example = "accepte")]
    reponse: String,
}

/// Une réponse publique refusée, freinée et jamais gardée en cache.
async fn freinee(r: HttpResponse) -> HttpResponse {
    tokio::time::sleep(std::time::Duration::from_millis(FREIN_MS)).await;
    let mut r = r;
    r.headers_mut().insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static("no-store"));
    r
}

/// Traduction des refus du lien en réponses : rien n'y nomme le devis, le compte ou le client.
async fn refus_par_lien(e: ErreurParLien) -> HttpResponse {
    match e {
        ErreurParLien::Refusee(message) => sans_cache(HttpResponse::Conflict()).json(Erreur::new("conflit", &message)),
        ErreurParLien::TropDeDemandes => freinee(HttpResponse::TooManyRequests().json(Erreur::new("trop_de_requetes", REFUS_TROP_DE_DEMANDES))).await,
        ErreurParLien::Code(RefusCode::Epuise) => freinee(HttpResponse::TooManyRequests().json(Erreur::new("trop_de_requetes", REFUS_CODE_EPUISE))).await,
        ErreurParLien::Code(r) => freinee(HttpResponse::UnprocessableEntity().json(Erreur::new("code_refuse", &r.message()))).await,
        ErreurParLien::CodeMalForme => freinee(HttpResponse::UnprocessableEntity().json(Erreur::new("code_refuse", MESSAGE_CODE_MAL_FORME))).await,
        ErreurParLien::Application(ErreurApplication::Introuvable) => freinee(reponse(&ErreurApplication::Introuvable)).await,
        ErreurParLien::Application(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/public/devis/code", operation_id = "lien_demander_code", tag = "lien",
    summary = "Demander le code qui permet de répondre au devis, sans compte",
    description = "Route ouverte sans compte. Un code de six chiffres part par courriel à l'adresse électronique du client que le devis porte depuis son envoi ; il vaut dix minutes, pour cinq essais. Un nouveau code remplace le précédent ; les demandes sont comptées (cinq par heure et par lien). Le devis n'attend plus de réponse, ou ne porte pas d'adresse électronique du client : refus nommé. Un lien inconnu, faux ou remplacé : la même réponse que pour l'ouvrir, freinée.",
    request_body(content = ConsultationEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0"})),
    responses(
        (status = 202, description = "Code déposé dans la file des courriels, vers l'adresse que porte le devis", body = CodeDemandeVue,
            example = json!({"valable_minutes": 10})),
        (status = 400, description = "Champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 404, description = "Lien inconnu, faux ou remplacé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le devis n'attend plus de réponse, ou ne porte pas d'adresse électronique du client", body = Erreur,
            example = json!({"code": "conflit", "message": domaine::lien::REFUS_SANS_ADRESSE})),
        (status = 429, description = "Trop de codes demandés pour ce lien dans l'heure", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": REFUS_TROP_DE_DEMANDES})),
        (status = 503, description = "Service momentanément indisponible", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn demander_code(etat: web::Data<AppState>, corps: web::Json<ConsultationEntree>) -> HttpResponse {
    let depot = ReponsesParLienSqlx::new(etat.pool.clone(), crate::identite::hacheur());
    match (DemanderCode { reponses: &depot, aujourd_hui: adaptateurs::profils::date_du_jour() }).executer(&corps.jeton, maintenant()).await {
        Ok(()) => {
            // Tentative immédiate (ADR-011 amendée) : le postier passe aussitôt ; sans envoi configuré
            // (harnais), le message reste dans la file.
            etat.postier.signaler();
            sans_cache(HttpResponse::Accepted()).json(CodeDemandeVue { valable_minutes: CODE_VALIDITE_SECONDES / 60 })
        }
        Err(e) => refus_par_lien(e).await,
    }
}

#[utoipa::path(
    post, path = "/api/v1/public/devis/reponse", operation_id = "lien_repondre", tag = "lien",
    summary = "Accepter ou refuser le devis par son lien, avec le code reçu, sans compte",
    description = "Route ouverte sans compte. Avec le code juste, le devis passe à « accepté » ou « refusé », une seule fois ; sont gardés la date, l'heure, l'adresse à laquelle le code a été envoyé et la version du devis. Deux réponses au même instant, ou une réponse pendant que l'entreprise note la sienne : une seule compte, l'autre reçoit le refus nommé. Un essai faux est compté ; après cinq, il faut demander un nouveau code. Chaque refus de code est freiné. Rien d'autre du devis ne se modifie.",
    request_body(content = ReponseParLienEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0", "code": "042917", "reponse": "accepte"})),
    responses(
        (status = 200, description = "Réponse donnée : le devis vu par son lien, son nouvel état", body = DevisParLienVue,
            example = json!({"etat": "accepte", "peut_repondre": false, "entreprise": "Atelier Awa", "reference": "D-1", "emis_le": "2026-11-19", "contenu": null})),
        (status = 400, description = "Champ inconnu, ou réponse qui n'est ni « accepte » ni « refuse »", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["reponse : « accepte » ou « refuse »."]})),
        (status = 404, description = "Lien inconnu, faux ou remplacé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le devis n'attend plus de réponse (déjà répondu, annulé, expiré)", body = Erreur,
            example = json!({"code": "conflit", "message": "Ce devis est déjà accepté : il n'attend plus de réponse."})),
        (status = 422, description = "Code faux, périmé, mal formé, ou aucun code demandé : rien n'est écrit, l'essai est compté", body = Erreur,
            example = json!({"code": "code_refuse", "message": "Ce code n'est pas le bon : il reste 4 essais."})),
        (status = 429, description = "Trop d'essais pour ce code : il faut en demander un nouveau", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": REFUS_CODE_EPUISE})),
        (status = 503, description = "Service momentanément indisponible", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn repondre(etat: web::Data<AppState>, corps: web::Json<ReponseParLienEntree>) -> HttpResponse {
    let Some(sens) = SensReponse::lire(&corps.reponse) else {
        return reponse(&ErreurApplication::Validation(vec!["reponse : « accepte » ou « refuse ».".into()]));
    };
    let depot = ReponsesParLienSqlx::new(etat.pool.clone(), crate::identite::hacheur());
    let cas = RepondreParLien { reponses: &depot, aujourd_hui: adaptateurs::profils::date_du_jour() };
    match cas.executer(&corps.jeton, &corps.code, sens, maintenant()).await {
        Ok((vu, lu)) => match vue_par_lien(&etat, vu, &lu).await {
            Ok(v) => sans_cache(HttpResponse::Ok()).json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => refus_par_lien(e).await,
    }
}
