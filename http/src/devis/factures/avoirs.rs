//! Story 6.5 — corriger une facture émise par un avoir (G2 ; ADR-016, P13), lire ses avoirs, obtenir
//! le fichier d'un avoir. Module enfant des routes de la facture (`super`). Toutes de portée
//! « Compte » ; une facture d'un autre compte répond exactement comme une facture absente (404).
//! L'écran ne dit que les lignes de la facture, la quantité créditée et le motif ; le reste vient de
//! la facture telle que son instantané l'a figée. Avant l'émission, le service montre l'avertissement
//! que le profil exige (6.10) et en garde la trace, sujet : l'identifiant de l'avoir (tiré par l'écran,
//! la demande est rejouable).
use actix_web::{web, HttpResponse};
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::avoirs::DepotAvoirsSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
use application::avertissement::PresenterAvertissement;
use application::avoirs::{facture_a_corriger, identifiant_avoir, regle_de, registre_exige, AvoirEmis, Credit, EmettreAvoir, ErreurAvoir, LireAvoirs, ObtenirFichierAvoir};
use application::identite::Contexte;
use application::rendu::ErreurFichier;
use domaine::avoirs::{reste_a_crediter, FactureACorriger, SaisieAvoir};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use domaine::emission::TypeDocument;

use super::emission::AvertissementVue;
use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, MontantVue};
use crate::erreurs::{reponse, Erreur};
use crate::fichier::{octets_max, reponse_fichier, BorneFichier, OctetsPdf};
use crate::AppState;

/// Le refus du cœur (contenu, motif, plafond, avertissement) : la cause nommée.
pub const MESSAGE_REFUSE: &str = "Cet avoir ne peut pas être émis tel quel.";

/// Une ligne de la facture, vue pour la créditer : ce qui est facturé, ce qui reste à créditer.
#[derive(Serialize, ToSchema)]
pub struct LigneACrediterVue {
    /// Le rang de la ligne dans la facture (à partir de 0) : à renvoyer.
    #[schema(example = 0)]
    ligne: usize,
    #[schema(example = "Pose de carrelage")]
    designation: String,
    #[schema(example = "m²")]
    unite: Option<String>,
    /// La quantité facturée.
    #[schema(example = "12.5")]
    quantite: String,
    /// Ce qui reste à créditer ; `null` : la ligne est entièrement créditée.
    #[schema(example = "10.5")]
    reste: Option<String>,
    /// Une ligne remisée se crédite en entier.
    remisee: bool,
}

/// Un avoir émis sur la facture.
#[derive(Serialize, ToSchema)]
pub struct AvoirVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789e1")]
    id: String,
    #[schema(example = "A-1")]
    reference: Option<String>,
    #[schema(example = "2026-11-21")]
    emis_le: String,
    #[schema(example = "Erreur de quantité")]
    motif: Option<String>,
    /// L'avoir du reste (après lui, toute la facture est créditée).
    solde: bool,
    total_du: Option<MontantVue>,
}

/// Les avoirs d'une facture, et ce qu'il faut pour en émettre un autre. Un brouillon : `emise`
/// faux, rien d'autre.
#[derive(Serialize, ToSchema)]
pub struct AvoirsVue {
    emise: bool,
    /// 6.4 : la facture est couverte par ses avoirs (déduit, jamais gardé) : plus aucun avoir.
    annulee: bool,
    /// Le profil exige-t-il le motif (P13) ?
    motif_obligatoire: bool,
    /// Le plafond du cumul des avoirs (P13) : `aucun`, `total`, ou `total_et_par_traitement_et_par_prelevement`.
    #[schema(example = "total")]
    plafond: Option<String>,
    lignes: Vec<LigneACrediterVue>,
    avoirs: Vec<AvoirVue>,
    /// Le total dû de la facture, et ce qui en reste après ses avoirs (N12).
    total_du: Option<MontantVue>,
    reste_du: Option<MontantVue>,
    /// 6.8 : le profil exige-t-il le registre des avoirs (sinon, il n'est pas proposé) ?
    registre: bool,
}

fn vide() -> AvoirsVue {
    AvoirsVue { emise: false, annulee: false, motif_obligatoire: false, plafond: None, lignes: Vec::new(), avoirs: Vec::new(), total_du: None, reste_du: None, registre: false }
}

async fn vue(etat: &AppState, ctx: &Contexte, f: Option<Box<FactureACorriger>>) -> Result<AvoirsVue, application::ErreurApplication> {
    let Some(f) = f else { return Ok(vide()) };
    let r = crate::devis::regle(etat, ctx).await?;
    let monnaie = f.origine.montants.monnaie.clone();
    let m = |u: i64| montant_vue(u, &monnaie, r.as_ref());
    let regle = regle_de(catalogue_livre(), &f, adaptateurs::profils::date_du_jour());
    let reste = reste_a_crediter(&f.origine, &f.anterieurs());
    let lignes = f
        .origine
        .lignes
        .iter()
        .enumerate()
        .map(|(i, l)| LigneACrediterVue {
            ligne: i,
            designation: l.designation.clone(),
            unite: l.unite.clone(),
            quantite: l.quantite.to_string(),
            reste: reste.iter().find(|x| x.ligne == i).map(|x| x.quantite.to_string()),
            remisee: l.remise.is_some(),
        })
        .collect();
    let avoirs = f
        .avoirs
        .iter()
        .map(|a| AvoirVue { id: a.id.clone(), reference: a.reference.clone(), emis_le: a.emis_le.clone(), motif: a.motif.clone(), solde: a.solde, total_du: a.montants.total_du.map(m) })
        .collect();
    let reste_du = f.origine.montants.total_du.map(|t| (t - f.avoirs.iter().filter_map(|a| a.montants.total_du).sum::<i64>()).max(0)).map(m);
    Ok(AvoirsVue {
        emise: true,
        annulee: f.annulee(),
        motif_obligatoire: regle.is_some_and(|r| r.motif_obligatoire),
        plafond: regle.map(|r| r.plafond.cle().to_string()),
        lignes,
        avoirs,
        total_du: f.origine.montants.total_du.map(m),
        reste_du,
        registre: registre_exige(catalogue_livre(), &f, adaptateurs::profils::date_du_jour()),
    })
}

async fn relus(etat: &AppState, ctx: &Contexte, id: &str) -> Result<AvoirsVue, application::ErreurApplication> {
    let depot = DepotAvoirsSqlx::new(etat.pool.clone());
    let f = LireAvoirs { avoirs: &depot }.executer(ctx, id).await?;
    vue(etat, ctx, f).await
}

const EXEMPLE: &str = r#"{"emise": true, "annulee": false, "motif_obligatoire": true, "plafond": "total", "lignes": [{"ligne": 0, "designation": "Pose de carrelage", "unite": "m²", "quantite": "12.5", "reste": "10.5", "remisee": false}], "avoirs": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789e1", "reference": "A-1", "emis_le": "2026-11-21", "motif": "Erreur de quantité", "solde": false, "total_du": {"unites_mineures": 1500, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 500 Z", "saisie": "1500"}}], "total_du": {"unites_mineures": 9375, "monnaie": "ZZZ", "decimales": 0, "affiche": "9 375 Z", "saisie": "9375"}, "reste_du": {"unites_mineures": 7875, "monnaie": "ZZZ", "decimales": 0, "affiche": "7 875 Z", "saisie": "7875"}, "registre": true}"#;

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/avoirs", operation_id = "factures_avoirs_lister", tag = "factures",
    summary = "Lire les avoirs d'une facture",
    description = "Les avoirs émis sur une facture émise, le plus ancien d'abord ; ses lignes, avec ce qui reste à créditer de chacune ; la règle du profil (motif exigé, plafond) ; le total dû de la facture et ce qui en reste après ses avoirs. Story 6.4 : `annulee`, déduit (ses avoirs couvrent tout son total dû). Un brouillon : `emise` faux, aucune liste.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 200, description = "Les avoirs de la facture", body = AvoirsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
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

/// L'avoir à émettre : son identifiant (tiré par l'écran).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AvoirAvertiEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789e1")]
    avoir: String,
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/avoirs/avertissement", operation_id = "factures_avoirs_avertir", tag = "factures",
    summary = "Montrer l'avertissement avant d'émettre un avoir",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Avant de confirmer un avoir, le service lit dans le profil du pays de l'entreprise l'avertissement exigé pour un avoir (dispositif « requis, non raccordé »), en garde la trace pour cet avoir et le rend ; l'émission relira cette trace (jamais l'écran). Rien à montrer : `null`, aucune trace. Un brouillon : 422.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = AvoirAvertiEntree, example = json!({"avoir": "0190f3a2-7b1c-7d4e-8f00-0123456789e1"})),
    responses(
        (status = 200, description = "L'avertissement montré (ou `null`)", body = AvertissementVue,
            example = json!({"avertissement": "Texte d'avertissement du profil."})),
        (status = 400, description = "Identifiant d'avoir mal formé, champ inconnu, ou pays non choisi", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["L'identifiant de l'avoir doit être un UUID."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Un brouillon de facture se modifie : aucun avoir", body = Erreur,
            example = json!({"code": application::avoirs::CODE_PAS_EMISE, "message": domaine::avoirs::MESSAGE_PAS_EMISE})),
    )
)]
pub async fn avertir(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<AvoirAvertiEntree>) -> HttpResponse {
    let depot = DepotAvoirsSqlx::new(etat.pool.clone());
    if let Err(e) = facture_a_corriger(&depot, &ctx.0, &id).await {
        return reponse(&e);
    }
    let avoir = match identifiant_avoir(&corps.avoir) {
        Ok(a) => a,
        Err(e) => return reponse(&e),
    };
    let (reglages, avertissements) = (DepotReglagesSqlx::new(etat.pool.clone()), DepotAvertissementsSqlx::new(etat.pool.clone()));
    let cas = PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements };
    match cas.executer(&ctx.0, &avoir, TypeDocument::Avoir).await {
        Ok(avertissement) => HttpResponse::Ok().json(AvertissementVue { avertissement }),
        Err(e) => reponse(&e),
    }
}

/// Une ligne de la facture à créditer, et la quantité créditée (écrite comme sur la facture).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LigneCrediteeEntree {
    #[schema(example = 0)]
    ligne: usize,
    #[schema(example = "2")]
    quantite: String,
}

/// Un avoir à émettre : son identifiant (tiré par l'écran, la demande est rejouable), son motif, ses
/// lignes. Rien d'autre : client, prix et traitements viennent de la facture.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AvoirEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789e1")]
    id: String,
    #[schema(example = "Erreur de quantité")]
    motif: Option<String>,
    lignes: Vec<LigneCrediteeEntree>,
}

/// L'issue d'un avoir refusé ou d'une erreur, en réponse.
pub(super) fn reponse_avoir(e: ErreurAvoir) -> HttpResponse {
    match e {
        ErreurAvoir::Refusee(r) => HttpResponse::UnprocessableEntity().json(Erreur::new("avoir_refuse", MESSAGE_REFUSE).avec_details(vec![r.to_string()])),
        ErreurAvoir::Application(e) => reponse(&e),
    }
}

/// Émet (ou rejoue) un avoir, puis rend les avoirs de la facture (201 ; rejoué : 200).
pub(super) async fn emettre_credit(etat: &AppState, ctx: &Contexte, id: &str, avoir: &str, credit: &Credit) -> HttpResponse {
    let p = etat.pool.clone();
    let (avoirs, avertissements, numerotations, logos) = (DepotAvoirsSqlx::new(p.clone()), DepotAvertissementsSqlx::new(p.clone()), DepotNumerotationSqlx::new(p.clone()), DepotLogosSqlx::new(p));
    let coeur = identite();
    let cas = EmettreAvoir { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), avoirs: &avoirs, avertissements: &avertissements, numerotations: &numerotations, logos: &logos, coeur: &coeur };
    match cas.executer(ctx, id, avoir, credit).await {
        Ok(issue) => match relus(etat, ctx, id).await {
            Ok(v) if matches!(issue, AvoirEmis::Rejoue(_)) => HttpResponse::Ok().json(v),
            Ok(v) => HttpResponse::Created().json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse_avoir(e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/avoirs", operation_id = "factures_avoirs_emettre", tag = "factures",
    summary = "Émettre un avoir sur une facture",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Une facture émise ne se retouche pas : elle se corrige par un avoir rattaché à elle. L'écran dit les lignes de la facture et la quantité créditée de chacune, et le motif ; client, émetteur, régime, prix et traitements viennent de la facture, calculés à sa date d'émission. Après l'avertissement (`/avoirs/avertissement`) quand le profil l'exige. La quantité créditée d'une ligne, cumulée sur les avoirs, ne dépasse pas celle de la facture ; une ligne remisée se crédite en entier ; le motif est exigé si le profil l'exige ; le cumul des avoirs ne dépasse pas la facture (au total, et selon le profil par traitement de taxe et par prélèvement). L'avoir qui crédite tout le reste se scelle par différence : la somme des avoirs est exactement la facture. Référence attribuée par le service seul. Rejouée sous le même identifiant : le même avoir, rien de plus (200).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = AvoirEntree, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789e1", "motif": "Erreur de quantité", "lignes": [{"ligne": 0, "quantite": "2"}]})),
    responses(
        (status = 201, description = "Avoir émis : les avoirs de la facture", body = AvoirsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 200, description = "Rejouée : l'avoir déjà émis sous cet identifiant ; les avoirs de la facture", body = AvoirsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 400, description = "Saisie non tenue (toutes les causes), identifiant déjà pris, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::avoirs::MESSAGE_QUANTITE]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Refusé : brouillon, facture annulée, contenu, motif exigé, plafond dépassé, avertissement jamais montré — la cause nommée, rien n'est émis", body = Erreur,
            example = json!({"code": "avoir_refuse", "message": MESSAGE_REFUSE, "details": ["avoir refusé (plafond) : le cumul des avoirs dépasserait la facture : total dû (10500 pour 9375, de 1125 en trop)"]})),
    )
)]
pub async fn emettre(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<AvoirEntree>) -> HttpResponse {
    let corps = corps.into_inner();
    let credit = Credit::Lignes(SaisieAvoir { lignes: corps.lignes.into_iter().map(|l| (l.ligne, l.quantite)).collect(), motif: corps.motif });
    emettre_credit(&etat, &ctx.0, &id, &corps.id, &credit).await
}

/// L'avoir dont on veut le fichier.
#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct AvoirParam {
    /// Identifiant de l'avoir (UUID).
    avoir: String,
}

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/avoirs/fichier", operation_id = "factures_avoirs_fichier_obtenir", tag = "factures",
    summary = "Obtenir la version à remettre d'un avoir",
    description = "Le fichier PDF d'un avoir de la facture, fabriqué par le service depuis son contenu figé à l'émission, et lui seul : la facture qu'il corrige (référence, date), le motif, les lignes créditées, ses montants (positifs : le document est inverse). Même rendu et mêmes contrôles que la facture. Il se nomme `avoir-<référence>.pdf`. Un avoir d'une autre facture, ou une facture brouillon : 404. Un fichier qui dépasserait la taille permise n'est pas fabriqué (422).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)"), AvoirParam),
    responses(
        (status = 200, description = "Le fichier PDF de l'avoir, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsPdf = "application/pdf"))),
        (status = 400, description = "Paramètre absent ou inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "La requête porte un paramètre inconnu."})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Facture ou avoir introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Le fichier dépasserait la taille permise : il n'est pas fabriqué", body = Erreur,
            example = json!({"code": "fichier_trop_lourd", "message": domaine::rendu::refus_trop_lourd(domaine::rendu::FICHIER_OCTETS_MAX_DEFAUT)})),
    )
)]
pub async fn fichier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, q: web::Query<AvoirParam>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let (avoirs, documents) = (DepotAvoirsSqlx::new(etat.pool.clone()), DocumentsARemettreSqlx::new(etat.pool.clone()));
    let cas = ObtenirFichierAvoir { avoirs: &avoirs, documents: &documents, rendu: &RenduTypst, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    match cas.executer(&ctx.0, &id, &q.avoir).await {
        Ok(f) => reponse_fichier(&f.nom, f.octets),
        Err(ErreurFichier::Refusee(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_refuse", &message)),
        Err(ErreurFichier::TropLourd(message)) => HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message)),
        Err(ErreurFichier::Application(e)) => reponse(&e),
    }
}

/// L'annulation : l'identifiant de l'avoir du reste (tiré par l'écran, la demande est rejouable) et
/// le motif. Rien d'autre : l'avoir couvre tout ce que les avoirs précédents n'ont pas couvert.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnulationFactureEntree {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789e2")]
    id: String,
    #[schema(example = "Facture émise par erreur")]
    motif: Option<String>,
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/annulation", operation_id = "factures_annuler", tag = "factures",
    summary = "Annuler une facture émise, par un avoir du reste",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Story 6.4 : annuler, c'est émettre un avoir qui couvre tout ce que les avoirs précédents n'ont pas couvert, lu sous le verrou de la facture, scellé par différence ; puis l'avoir suit 6.5 (avertissement d'abord, `/avoirs/avertissement`, motif exigé selon le profil, plafond). La facture, sa référence et son instantané ne changent pas : elle est dite « annulée » (déduit). Ses paiements restent tels quels. Aucun autre chemin ne la dit annulée. Rejouée sous le même identifiant : le même avoir (200).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = AnnulationFactureEntree, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789e2", "motif": "Facture émise par erreur"})),
    responses(
        (status = 201, description = "Avoir du reste émis : les avoirs de la facture, désormais annulée", body = AvoirsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 200, description = "Rejouée : l'avoir déjà émis sous cet identifiant", body = AvoirsVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE).unwrap())),
        (status = 400, description = "Identifiant mal formé ou déjà pris, motif trop long, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::avoirs::MESSAGE_IDENTIFIANT]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Refusé : brouillon, facture déjà annulée, motif exigé, avertissement jamais montré — la cause nommée, rien n'est émis", body = Erreur,
            example = json!({"code": application::avoirs::CODE_ANNULEE, "message": domaine::avoirs::MESSAGE_ANNULEE})),
    )
)]
pub async fn annuler(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<AnnulationFactureEntree>) -> HttpResponse {
    let corps = corps.into_inner();
    emettre_credit(&etat, &ctx.0, &id, &corps.id, &Credit::Reste { motif: corps.motif }).await
}
