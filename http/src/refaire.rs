//! Story 4.12 (FR-080) : refaire un devis à partir d'un ancien. `POST /api/v1/devis/{id}/refaire`
//! crée, sous l'identifiant tiré par l'écran, un nouveau brouillon avec les lignes, les notes et les
//! conditions de l'origine (un brouillon, ou l'instantané d'un devis émis, quel que soit son état),
//! sans client ni validité ; ses montants sont calculés selon le profil du jour, comme pour tout
//! brouillon. Ce qui n'a pas été repris est dit en avertissements. L'origine ne change pas.
use actix_web::{web, HttpResponse};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::refaire::OriginesDevisSqlx;
use application::chiffrage::RegleDesLignes;
use application::refaire::RefaireDevis;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::{refus, regle, vue_chiffree, BrouillonVue};
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::AppState;

/// Ce que l'écran envoie : l'identifiant qu'il a tiré pour le nouveau brouillon.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RefaireEntree {
    /// Identifiant du nouveau brouillon (UUID), tiré par l'écran ; le même rejoué ne crée rien de plus.
    pub id: String,
}

/// Le nouveau brouillon, et ce qui n'a pas été repris de l'origine.
#[derive(Serialize, ToSchema)]
pub struct DevisRefaitVue {
    pub devis: BrouillonVue,
    /// Chaque ligne dont un traitement, une nature, un prix ou une remise n'a pas été repris, nommée par son rang.
    pub avertissements: Vec<String>,
}

const EXEMPLE_REFAIT: &str = r#"{"devis": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ae", "version": 1, "etat": "brouillon", "a_rattacher": true, "client": null, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "validite": null, "notes": null, "conditions": null, "cree_le": "2026-11-20T08:30:00Z", "modifie_le": "2026-11-20T08:30:00Z", "montants": null, "manquants": ["Ligne 1 : le traitement de taxe n'est pas renseigné."], "exclusions": [], "indicatif": true, "envoi": null}, "avertissements": ["Ligne 1 : le traitement de taxe n'est plus proposé pour votre régime : il est à choisir."]}"#;

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/refaire", operation_id = "devis_refaire", tag = "devis",
    summary = "Refaire un devis à partir d'un ancien",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis un devis du compte, en brouillon ou émis, quel que soit son état : un nouveau brouillon, sous l'identifiant tiré par l'écran, avec ses lignes (désignations, quantités, unités, prix, remises, traitements, natures), ses notes et ses conditions ; pour un devis émis, telles que son contenu figé les porte. Ni client (« à rattacher »), ni date de validité, ni référence ; ses montants sont calculés selon le profil du jour, jamais repris. Un traitement que le régime du jour n'offre plus, une nature que la règle ne prévoit plus, un prix ou une remise d'une autre monnaie que celle du profil : non repris, chacun dit en avertissement. Le devis d'origine ne change pas. La même demande rejouée (réponse perdue, double appui) ne crée rien de plus.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du devis d'origine (UUID)")),
    request_body(content = RefaireEntree, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ae"})),
    responses(
        (status = 201, description = "Nouveau brouillon créé (ou demande rejouée), avec ce qui n'a pas été repris", body = DevisRefaitVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_REFAIT).unwrap())),
        (status = 400, description = "Identifiant du nouveau brouillon mal formé, ou le même que celui du devis d'origine ; ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["L'identifiant de création doit être un UUID (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx)."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis d'origine introuvable (absent, ou d'un autre compte) : rien n'est écrit", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le même identifiant porte déjà un autre brouillon : voici le brouillon en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_REFAIT).unwrap()["devis"]}})),
    )
)]
pub async fn refaire(etat: web::Data<AppState>, ctx: ContexteHttp, origine: web::Path<String>, corps: web::Json<RefaireEntree>) -> HttpResponse {
    let id = corps.into_inner().id;
    let d = DepotDevisSqlx::new(etat.pool.clone());
    let origines = OriginesDevisSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let cas = RefaireDevis { devis: &d, origines: &origines, regle: regle.as_ref().map(RegleDesLignes::saisie) };
    match cas.executer(&ctx.0, &origine, &id).await {
        Ok(r) => match vue_chiffree(&etat, &ctx.0, &r.brouillon).await {
            Ok(devis) => HttpResponse::Created().json(DevisRefaitVue { devis, avertissements: r.avertissements }),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&d, &ctx.0, &id, &r, regle.as_ref()).await,
    }
}
