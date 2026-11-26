//! Route de la règle des lignes du compte (stories 4.4 et suivantes) : ce que le profil choisi dit des
//! lignes d'un brouillon (monnaie et sa forme). Portée « Compte ». Aucune valeur d'un pays n'est
//! écrite ici ni dans le contrat : tout vient du profil du compte, par le catalogue livré. Écrit à
//! neuf.

use actix_web::{web, HttpResponse};
use serde::Serialize;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, regle, MontantVue, TraitementVue};
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// La monnaie du compte : son code et son nombre de décimales (P1), et un exemple écrit selon sa forme.
#[derive(Serialize, ToSchema)]
pub struct MonnaieVue {
    #[schema(example = "ZZZ")]
    code: String,
    #[schema(example = 0)]
    decimales: u8,
    /// Le montant d'une unité, écrit par le service selon la forme du profil.
    exemple: MontantVue,
}

/// Ce que le profil du compte dit des lignes d'un brouillon ; pays non choisi : rien.
#[derive(Serialize, ToSchema)]
pub struct RegleDesLignesVue {
    pays_choisi: bool,
    monnaie: Option<MonnaieVue>,
    /// Story 4.5 : le régime facture-t-il la taxe ?
    facture_taxe: bool,
    /// Les traitements que la règle offre au régime, sous leurs libellés (aucun choix s'il est imposé).
    traitements: Vec<TraitementVue>,
    /// Le traitement que la règle impose au régime : aucun choix, aucun champ de taxe.
    impose: Option<TraitementVue>,
    /// Les natures d'opération du profil (clés) ; vide : rien n'est demandé.
    natures: Vec<String>,
    /// Le régime porte des interdictions : un texte libre n'est pas contrôlé, l'écran avertit.
    interdictions: bool,
    /// Story 4.11 : les exclusions et dispenses que le profil permet de déclarer pour un document.
    exclusions: Vec<ExclusionOfferteVue>,
}

/// Une exclusion ou une dispense déclarable : le prélèvement, sous son libellé du profil, et la sorte.
#[derive(Serialize, ToSchema)]
pub struct ExclusionOfferteVue {
    #[schema(example = "prelevement_a")]
    prelevement: String,
    #[schema(example = "Prélèvement A")]
    libelle: String,
    #[schema(example = "exclusion")]
    sorte: String,
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/regle-des-lignes", operation_id = "regle_lignes_lire", tag = "devis",
    summary = "Lire ce que la règle du pays dit des lignes d'un devis",
    description = "La monnaie des prix (code et nombre de décimales) et sa forme d'affichage ; les traitements de taxe que le profil offre au régime du compte, sous leurs libellés, ou celui qu'il impose (aucun choix) ; les natures d'opération ; si le régime porte des interdictions. Tout est lu du profil choisi par le compte à la date du jour. Pays non choisi (ou aucune entreprise) : rien, et ni prix ni traitement ne se saisissent.",
    security(("session" = [])),
    responses(
        (status = 200, description = "La règle des lignes", body = RegleDesLignesVue,
            example = json!({"pays_choisi": true, "monnaie": {"code": "ZZZ", "decimales": 0, "exemple": {"unites_mineures": 1, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 Z", "saisie": "1"}}, "facture_taxe": true, "traitements": [{"id": "traitement_a", "libelle": "Traitement A"}], "impose": null, "natures": [], "interdictions": false, "exclusions": []})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    match regle(&etat, &ctx.0).await {
        Ok(r) => HttpResponse::Ok().json(RegleDesLignesVue {
            pays_choisi: r.is_some(),
            monnaie: r.as_ref().map(|x| MonnaieVue { code: x.monnaie.code.clone(), decimales: x.monnaie.decimales, exemple: montant_vue(1, &x.monnaie.code, Some(x)) }),
            facture_taxe: r.as_ref().is_some_and(|x| x.facture_taxe),
            traitements: r.as_ref().map(|x| x.traitements.iter().map(|t| TraitementVue::new(&t.id, &t.libelle)).collect()).unwrap_or_default(),
            impose: r.as_ref().and_then(|x| x.impose.as_ref().map(|t| TraitementVue::new(&t.id, &t.libelle))),
            natures: r.as_ref().map(|x| x.natures.clone()).unwrap_or_default(),
            interdictions: r.as_ref().is_some_and(|x| x.interdictions),
            exclusions: r
                .as_ref()
                .map(|x| x.exclusions.iter().map(|e| ExclusionOfferteVue { prelevement: e.prelevement.clone(), libelle: e.libelle.clone(), sorte: e.sorte.clone() }).collect())
                .unwrap_or_default(),
        }),
        Err(e) => reponse(&e),
    }
}
