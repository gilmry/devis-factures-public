//! Story 6.6 — noter un paiement reçu sur une facture émise, le contre-passer, lire ses paiements
//! (FR-055, part « paiement » ; NF-11). Module enfant des routes de la facture (`super`). Toutes de
//! portée « Compte » ; une facture d'un autre compte répond exactement comme une facture absente
//! (404). Le service écrit seul l'identifiant, la date d'une contre-passation et sa somme opposée ;
//! les moyens et leurs libellés viennent du profil, la somme se lit aux décimales de la facture.
use actix_web::{web, HttpResponse};
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::paiements::DepotPaiementsSqlx;
use adaptateurs::reglage::catalogue_livre;
use application::identite::Contexte;
use application::paiements::{ContrePasserPaiement, Encaissements, LirePaiements, NoterPaiement};
use domaine::paiements::{est_contre_passe, total_recu, trop_percu, EtatDePaiement, Paiement, SaisiePaiement, MESSAGE_TROP_PERCU};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, MontantVue};
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// Un moyen de paiement du profil : sa clé (à renvoyer) et son libellé (à montrer).
#[derive(Serialize, ToSchema)]
pub struct MoyenVue {
    #[schema(example = "moyen_a")]
    cle: String,
    #[schema(example = "Moyen d'essai")]
    libelle: String,
}

/// Un paiement noté, ou la contre-passation d'un paiement (somme négative, `contre_passe` le cite).
#[derive(Serialize, ToSchema)]
pub struct PaiementVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789c1")]
    id: String,
    #[schema(example = "2026-11-20")]
    date: String,
    somme: MontantVue,
    moyen: MoyenVue,
    #[schema(example = "Reçu au comptoir")]
    note: Option<String>,
    /// Le paiement que celui-ci contre-passe.
    contre_passe: Option<String>,
    /// Vrai si une contre-passation cite déjà ce paiement.
    contre_passe_par_un_autre: bool,
    /// Story 6.13 : les droits sur l'encaissement que ce paiement a fait naître, calculés par le
    /// service avec les valeurs du profil à la date du paiement ; **hors de tout total** de la facture.
    droits: Vec<DroitVue>,
}

/// Story 6.13 : un droit sur l'encaissement né d'un paiement. Libellé et montant viennent du profil.
#[derive(Serialize, ToSchema)]
pub struct DroitVue {
    #[schema(example = "Droit d'essai")]
    libelle: String,
    montant: MontantVue,
    /// La règle que le profil écrit pour plusieurs paiements qui le déclenchent (nommée à l'écran).
    regle_attente: Option<String>,
    /// Vrai si le paiement qui l'a fait naître est contre-passé : le droit est annulé avec lui.
    annule: bool,
}

/// Les paiements d'une facture, la somme reçue, le net à payer attendu, et les moyens du profil.
/// Un brouillon : `emise` faux, rien d'autre.
#[derive(Serialize, ToSchema)]
pub struct PaiementsVue {
    emise: bool,
    paiements: Vec<PaiementVue>,
    recu: Option<MontantVue>,
    /// Le net à payer attendu de l'instantané (le total dû sans retenue) ; `null` : non calculé (G7).
    attendu: Option<MontantVue>,
    /// Les moyens du profil à la date du jour, dans l'ordre du profil.
    moyens: Vec<MoyenVue>,
    /// La date du jour au fuseau du profil (proposée à la saisie).
    #[schema(example = "2026-11-20")]
    aujourd_hui: Option<String>,
    /// L'avertissement de trop-perçu (les paiements dépassent le net à payer attendu), sinon `null`.
    avertissement: Option<String>,
    /// Story 6.7 : `non_payee`, `payee_en_partie` ou `payee`, déduit (jamais gardé) ; `null` : un
    /// brouillon, ou un attendu non calculé.
    #[schema(example = "payee_en_partie")]
    etat_paiement: Option<String>,
    /// Story 6.7 : le reste dû (zéro une fois payée) ; `null` comme l'état.
    reste: Option<MontantVue>,
}

/// Le libellé d'un moyen, lu dans la liste du profil du jour ; un moyen qui n'y est plus : sa clé.
fn libelle(moyens: &[(String, String)], cle: &str) -> MoyenVue {
    MoyenVue { cle: cle.into(), libelle: moyens.iter().find(|(c, _)| c == cle).map_or_else(|| cle.to_string(), |(_, l)| l.clone()) }
}

async fn vue(etat: &AppState, ctx: &Contexte, e: Encaissements) -> Result<PaiementsVue, application::ErreurApplication> {
    let Some(f) = e.facture else {
        return Ok(PaiementsVue {
            emise: false,
            paiements: Vec::new(),
            recu: None,
            attendu: None,
            moyens: Vec::new(),
            aujourd_hui: None,
            avertissement: None,
            etat_paiement: None,
            reste: None,
        });
    };
    let r = crate::devis::regle(etat, ctx).await?;
    let m = |u: i64| montant_vue(u, &f.monnaie, r.as_ref());
    let moyens: Vec<(String, String)> = e.moyens.iter().map(|x| (x.cle.clone(), x.libelle.clone())).collect();
    let paiements = e
        .paiements
        .iter()
        .map(|p: &Paiement| PaiementVue {
            id: p.id.clone(),
            date: p.date.clone(),
            somme: m(p.montant),
            moyen: libelle(&moyens, &p.moyen),
            note: p.note.clone(),
            contre_passe: p.contre_passe.clone(),
            contre_passe_par_un_autre: e.paiements.iter().any(|x| x.contre_passe.as_deref() == Some(p.id.as_str())),
            droits: p.droits.iter().map(|d| DroitVue { libelle: d.libelle.clone(), montant: m(d.montant), regle_attente: d.regle_attente.clone(), annule: est_contre_passe(&e.paiements, &p.id) }).collect(),
        })
        .collect();
    let recu = total_recu(&e.paiements);
    let etat_paiement = EtatDePaiement::de(f.attendu, recu);
    Ok(PaiementsVue {
        emise: true,
        etat_paiement: etat_paiement.map(|x| x.cle().to_string()),
        reste: etat_paiement.zip(f.attendu).map(|(x, a)| m(x.reste(a))),
        recu: Some(m(recu)),
        attendu: f.attendu.map(m),
        avertissement: trop_percu(&e.paiements, f.attendu).then(|| MESSAGE_TROP_PERCU.to_string()),
        moyens: moyens.into_iter().map(|(cle, libelle)| MoyenVue { cle, libelle }).collect(),
        aujourd_hui: e.aujourd_hui,
        paiements,
    })
}

async fn relus(etat: &AppState, ctx: &Contexte, id: &str) -> Result<PaiementsVue, application::ErreurApplication> {
    let depot = DepotPaiementsSqlx::new(etat.pool.clone());
    let e = LirePaiements { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(ctx, id).await?;
    vue(etat, ctx, e).await
}

const EXEMPLE: &str = r#"{"emise": true, "paiements": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789c1", "date": "2026-11-20", "somme": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}, "moyen": {"cle": "moyen_a", "libelle": "Moyen d'essai"}, "note": null, "contre_passe": null, "contre_passe_par_un_autre": false, "droits": []}], "recu": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}, "attendu": {"unites_mineures": 4000, "monnaie": "ZZZ", "decimales": 0, "affiche": "4 000 Z", "saisie": "4000"}, "moyens": [{"cle": "moyen_a", "libelle": "Moyen d'essai"}], "aujourd_hui": "2026-11-20", "avertissement": null, "etat_paiement": "payee_en_partie", "reste": {"unites_mineures": 2500, "monnaie": "ZZZ", "decimales": 0, "affiche": "2 500 Z", "saisie": "2500"}}"#;

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/paiements", operation_id = "factures_paiements_lister", tag = "factures",
    summary = "Lire les paiements d'une facture",
    description = "Les paiements notés d'une facture émise, le plus ancien d'abord (contre-passations comprises, sommes négatives), la somme reçue, le net à payer attendu de l'instantané et les moyens de paiement du profil à la date du jour. Story 6.7 : l'état de paiement (non payée, payée en partie, payée), déduit en comparant la somme reçue au net à payer attendu, et le reste dû ; jamais gardés. Un brouillon : `emise` faux, aucune liste.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 200, description = "Les paiements de la facture", body = PaiementsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    match relus(&etat, &ctx.0, &id).await {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(e) => reponse(&e),
    }
}

/// Un paiement reçu : son identifiant (tiré par l'écran : la demande est rejouable), sa date, sa somme
/// (forme d'un prix), la clé de son moyen (liste du profil), une note.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PaiementEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789c1")]
    id: String,
    #[schema(example = "2026-11-20")]
    date: String,
    #[schema(example = "1500")]
    somme: String,
    #[schema(example = "moyen_a")]
    moyen: String,
    #[schema(example = "Reçu au comptoir")]
    note: Option<String>,
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/paiements", operation_id = "factures_noter_paiement", tag = "factures",
    summary = "Noter un paiement reçu",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Un paiement daté (pas dans l'avenir, au fuseau du profil), sa somme (forme d'un prix : décimales de la monnaie de la facture, jamais arrondie, supérieure à zéro), son moyen (une clé de la liste du profil) et une note s'ajoutent aux paiements d'une facture émise, qui ne change pas. Rien ne s'efface : un paiement erroné se contre-passe. Un trop-perçu est accepté, avec un avertissement. Rejouée sous le même identifiant (double appui, réponse perdue) : le même paiement, rien de plus. Toutes les règles non tenues : 400. Un brouillon : 422. Story 6.4 : une facture couverte par ses avoirs (annulée) ne reçoit plus de paiement, contrôlé sous le verrou de la facture (422 `facture_annulee`) ; une contre-passation reste permise.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = PaiementEntree, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789c1", "date": "2026-11-20", "somme": "1500", "moyen": "moyen_a", "note": null})),
    responses(
        (status = 201, description = "Paiement noté : les paiements de la facture", body = PaiementsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 400, description = "Règles de saisie non tenues, toutes listées, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::paiements::MESSAGE_DATE_FUTURE, domaine::paiements::MESSAGE_MOYEN]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Un brouillon de facture, ou une facture annulée par ses avoirs, ne reçoit aucun paiement", body = Erreur,
            example = json!({"code": application::paiements::CODE_PAS_EMISE, "message": domaine::paiements::MESSAGE_PAS_EMISE})),
    )
)]
pub async fn noter(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<PaiementEntree>) -> HttpResponse {
    let depot = DepotPaiementsSqlx::new(etat.pool.clone());
    let corps = corps.into_inner();
    let saisie = SaisiePaiement { date: corps.date, somme: corps.somme, moyen: corps.moyen, note: corps.note };
    let nouvel = corps.id.clone();
    match (NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }).executer(&ctx.0, &id, &saisie, &nouvel).await {
        Ok(_) => match relus(&etat, &ctx.0, &id).await {
            Ok(v) => HttpResponse::Created().json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

/// Le paiement à contre-passer, par son identifiant ; `id` : celui de la contre-passation (tiré par
/// l'écran : la demande est rejouable).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ContrePassationEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789c2")]
    id: String,
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789c1")]
    paiement: String,
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/contre-passation", operation_id = "factures_contre_passer", tag = "factures",
    summary = "Contre-passer un paiement erroné",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Rien ne s'efface : le service ajoute un paiement de somme opposée, même moyen, daté du jour, qui cite le paiement erroné ; rejouée sous le même identifiant : rien de plus. Un paiement ne se contre-passe qu'une fois ; une contre-passation ne se contre-passe pas : 422. Un paiement inconnu de cette facture : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = ContrePassationEntree, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789c2", "paiement": "0190f3a2-7b1c-7d4e-8f00-0123456789c1"})),
    responses(
        (status = 201, description = "Contre-passation notée : les paiements de la facture", body = PaiementsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 400, description = "Identifiant mal formé ou déjà pris, champ absent ou inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::paiements::MESSAGE_IDENTIFIANT]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture ou paiement introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Déjà contre-passé, contre-passation d'une contre-passation, ou brouillon", body = Erreur,
            example = json!({"code": application::paiements::CODE_CONTRE_PASSATION, "message": domaine::paiements::MESSAGE_DEJA_CONTRE_PASSE})),
    )
)]
pub async fn contre_passer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<ContrePassationEntree>) -> HttpResponse {
    let depot = DepotPaiementsSqlx::new(etat.pool.clone());
    match (ContrePasserPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }).executer(&ctx.0, &id, &corps.paiement, &corps.id).await {
        Ok(_) => match relus(&etat, &ctx.0, &id).await {
            Ok(v) => HttpResponse::Created().json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}
