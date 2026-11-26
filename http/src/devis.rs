//! Routes des brouillons de devis (stories 4.1 et 4.2) : créer (identifiant tiré par l'écran,
//! rejouable, avec ou sans client), lire ; lister, modifier (dont rattacher un client) et supprimer,
//! ces deux écritures depuis la version connue. Toutes de portée « Compte » : le compte est celui de la
//! session, jamais celui d'une requête ; le propriétaire ne figure dans aucune entrée. Un brouillon
//! d'un autre compte répond exactement comme un brouillon absent (404, même corps) ; un client d'un
//! autre compte, exactement comme un client absent. Écrit à neuf.

use actix_web::{web, HttpResponse};
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use application::devis::{CreerBrouillon, LireBrouillon, ListerBrouillons, ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::chiffrage::{chiffrer_en_ligne, ecrire, nombre, regle_des_lignes, Affichage, Chiffrage, PrelevementChiffre, RegleDesLignes};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, Exclusion, MontantDeLigne, SaisieBrouillon, SaisieLigne, SaisieMontant};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, EnLigne, Erreur, ErreurConflit, MESSAGE_CONFLIT};
use crate::AppState;

/// État d'un devis : un brouillon n'a ni référence, ni instantané, ni total gardé.
#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EtatDevis {
    Brouillon,
    /// Story 4.7 : envoyé, référencé, figé ; « expiré » se déduit (`envoi.expire`), il n'est pas un état.
    Envoye,
    /// Story 4.8.
    Accepte,
    Refuse,
    /// Story 4.9.
    Annule,
    /// Story 6.1 : transformé en facture ; figé, toujours lisible.
    Converti,
}

/// Une ligne telle que l'écran la saisit : désignation (une ligne), quantité (décimal exact écrit en
/// texte, « 2 », « 2,5 » ou « 2.5 », strictement positif), unité facultative.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LigneEntree {
    #[schema(example = "Pose de carrelage", max_length = 300)]
    designation: String,
    #[schema(example = "12,5")]
    quantite: String,
    #[serde(default)]
    #[schema(example = "m²", max_length = 20)]
    unite: Option<String>,
    /// Story 4.4 : prix unitaire hors taxe, dans la monnaie du profil du compte ; absent : « non
    /// renseigné ».
    #[serde(default)]
    prix_unitaire: Option<MontantEntree>,
    /// Remise de la ligne, **en montant** (aucun pourcentage), au plus le brut de la ligne.
    #[serde(default)]
    remise: Option<MontantEntree>,
    /// Story 4.5 : clé d'un traitement de taxe que la règle du compte offre à son régime ; absent :
    /// « non renseigné ». Refusé pour un régime à traitement imposé.
    #[serde(default)]
    #[schema(example = "traitement_a")]
    traitement: Option<String>,
    /// Clé d'une nature d'opération du profil, quand il en prévoit.
    #[serde(default)]
    operation: Option<String>,
}

/// Un montant saisi : le nombre écrit (« 1500 », « 12,50 » ; jamais arrondi) et le code de la
/// monnaie du compte (`/api/v1/entreprise/regle-des-lignes`). Aucun flottant.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MontantEntree {
    #[schema(example = "1500")]
    montant: String,
    #[schema(example = "ZZZ")]
    monnaie: String,
}

/// Un montant rendu par le service : entier d'unités mineures, code et décimales de la monnaie, et
/// le texte à afficher, mis en forme par le service selon le profil (l'écran n'en calcule aucun).
#[derive(Serialize, ToSchema)]
pub struct MontantVue {
    #[schema(example = 1500)]
    unites_mineures: i64,
    #[schema(example = "ZZZ")]
    monnaie: String,
    #[schema(example = 0)]
    decimales: u8,
    #[schema(example = "1 500 Z")]
    affiche: String,
    /// Le nombre seul, tel qu'il se ressaisit dans un champ (« 1500 », « 12,50 »).
    #[schema(example = "1500")]
    saisie: String,
}

/// Un montant d'une ligne, écrit selon la règle du compte (sa monnaie, sa forme) ; une monnaie qui
/// n'est plus celle du compte (pays changé) s'écrit en unités mineures, sous son code.
pub(crate) fn montant_vue(unites: i64, monnaie: &str, regle: Option<&RegleDesLignes>) -> MontantVue {
    let (decimales, affichage) = match regle {
        Some(r) if r.monnaie.code == monnaie => (r.monnaie.decimales, r.affichage.clone()),
        _ => (0, Affichage { sigle: monnaie.into(), avant: false, grouper: true }),
    };
    MontantVue { unites_mineures: unites, monnaie: monnaie.into(), decimales, affiche: ecrire(unites, decimales, &affichage), saisie: nombre(unites, decimales, false) }
}

fn montant_de_ligne(m: &MontantDeLigne, regle: Option<&RegleDesLignes>) -> MontantVue {
    montant_vue(m.unites(), m.monnaie(), regle)
}

/// Story 4.11 : une exclusion ou une dispense d'un prélèvement, déclarée pour ce document, avec ce
/// qui l'a motivée ; le service la garde et ne la vérifie pas.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ExclusionEntree {
    #[schema(example = "prelevement_a")]
    prelevement: String,
    /// `exclusion` ou `dispense`.
    #[schema(example = "exclusion")]
    sorte: String,
    #[schema(example = "Attestation présentée par l'acheteur", max_length = 300)]
    motif: String,
}

fn exclusions_saisies(v: Vec<ExclusionEntree>) -> Vec<Exclusion> {
    v.into_iter().map(|e| Exclusion { prelevement: e.prelevement, sorte: e.sorte, motif: e.motif }).collect()
}

/// Créer un brouillon : son identifiant est tiré par l'écran (UUID), une fois par formulaire ; le
/// client est facultatif (« à rattacher »).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BrouillonCreer {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    id: String,
    /// Identifiant de la fiche client choisie ; absent : « à rattacher ».
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    lignes: Vec<LigneEntree>,
    /// Date de validité facultative (AAAA-MM-JJ).
    #[serde(default)]
    #[schema(example = "2026-12-31")]
    validite: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    conditions: Option<String>,
    /// Story 4.11 : exclusions et dispenses déclarées.
    #[serde(default)]
    exclusions: Vec<ExclusionEntree>,
}

/// Une ligne telle qu'elle est en ligne : la quantité est relue chiffre pour chiffre (séparateur « . »).
#[derive(Serialize, ToSchema)]
pub struct LigneVue {
    #[schema(example = "Pose de carrelage")]
    designation: String,
    #[schema(example = "12.5")]
    quantite: String,
    unite: Option<String>,
    /// Absent : « non renseigné » (jamais zéro).
    prix_unitaire: Option<MontantVue>,
    remise: Option<MontantVue>,
    /// Story 4.5 : le traitement de taxe, sous son libellé du profil ; absent : « non renseigné ».
    traitement: Option<TraitementVue>,
    /// Le traitement gardé n'est plus offert au régime du compte (régime changé) : il compte comme
    /// « non renseigné ».
    traitement_impossible: bool,
    operation: Option<String>,
}

/// Un traitement de taxe, sous son libellé du profil.
#[derive(Serialize, ToSchema)]
pub struct TraitementVue {
    #[schema(example = "traitement_a")]
    id: String,
    #[schema(example = "Traitement A")]
    libelle: String,
}

impl TraitementVue {
    pub(crate) fn new(id: &str, libelle: &str) -> Self {
        Self { id: id.into(), libelle: libelle.into() }
    }
}

/// Le client d'un brouillon, tel que sa fiche est aujourd'hui.
#[derive(Serialize, ToSchema)]
pub struct ClientDuBrouillonVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ab")]
    id: String,
    #[schema(example = "Awa Diallo")]
    nom: String,
}

impl ClientDuBrouillonVue {
    pub(crate) fn new(id: &str, nom: &str) -> Self {
        Self { id: id.into(), nom: nom.into() }
    }
}

/// Un brouillon de devis, tel qu'il est en ligne. Aucune référence de document : c'est un brouillon.
#[derive(Serialize, ToSchema)]
pub struct BrouillonVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    id: String,
    /// Version en ligne : celle dont part une modification.
    #[schema(example = 1)]
    version: u64,
    etat: EtatDevis,
    /// Vrai quand aucun client n'est choisi (« à rattacher »).
    a_rattacher: bool,
    client: Option<ClientDuBrouillonVue>,
    lignes: Vec<LigneVue>,
    #[schema(example = "2026-12-31")]
    validite: Option<String>,
    notes: Option<String>,
    conditions: Option<String>,
    /// Créé le (horodatage du service).
    #[schema(example = "2026-11-19T08:30:00Z")]
    cree_le: String,
    #[schema(example = "2026-11-19T08:30:00Z")]
    modifie_le: String,
    /// Stories 4.6 et 4.11 : les montants, calculés par le service seul selon la règle du pays du
    /// compte, à la lecture ; absents tant qu'une ligne manque d'un prix ou d'un traitement (ou sans
    /// pays choisi).
    montants: Option<MontantsVue>,
    /// Ce qui manque pour calculer, ligne par ligne.
    manquants: Vec<String>,
    /// Story 4.11 : exclusions et dispenses déclarées pour ce document, avec leur motif.
    exclusions: Vec<ExclusionEntree>,
    /// Toujours vrai : un brouillon n'a pas de total gardé ; ses montants sont indicatifs, recalculés
    /// à l'émission. Faux pour un devis envoyé : ses montants sont ceux de son instantané.
    indicatif: bool,
    /// Story 4.7 : absent pour un brouillon ; pour un devis envoyé, son document émis.
    envoi: Option<crate::envoi::EnvoiVue>,
}

impl BrouillonVue {
    /// Story 4.7 : la vue d'un devis émis (`crate::envoi`) : son état, son document, son client et
    /// ses montants tels que l'instantané les a figés ; rien ne manque, rien n'est indicatif.
    pub(crate) fn emis(&mut self, etat: EtatDevis, envoi: crate::envoi::EnvoiVue, client: Option<String>, montants: Option<MontantsVue>) {
        self.etat = etat;
        self.envoi = Some(envoi);
        if let (Some(c), Some(nom)) = (self.client.as_mut(), client) {
            c.nom = nom;
        }
        self.montants = montants;
        self.manquants = Vec::new();
        self.indicatif = false;
    }
}

/// La taxe d'un traitement : son libellé et son taux tirés du profil, sa base et son montant.
#[derive(Serialize, ToSchema)]
pub struct TaxeVue {
    #[schema(example = "traitement_a")]
    traitement: String,
    #[schema(example = "Traitement A")]
    libelle: String,
    /// Le taux, en pourcentage, tel que le profil l'écrit ; absent pour un traitement sans taux.
    #[schema(example = "10")]
    taux: Option<String>,
    base: MontantVue,
    /// Absent : non calculé (taux non renseigné au profil).
    taxe: Option<MontantVue>,
}

/// Un prélèvement de la règle du pays (4.11) : son libellé, son assiette, son taux, son montant.
#[derive(Serialize, ToSchema)]
pub struct PrelevementVue {
    #[schema(example = "prelevement_a")]
    id: String,
    #[schema(example = "Prélèvement A")]
    libelle: String,
    assiette: MontantVue,
    #[schema(example = "2")]
    taux: Option<String>,
    montant: MontantVue,
}

/// Les montants d'un brouillon, étape par étape de la chaîne du socle (ADR-016, point 4).
#[derive(Serialize, ToSchema)]
pub struct MontantsVue {
    /// Le net de chaque ligne, dans l'ordre.
    lignes: Vec<MontantVue>,
    total_hors_taxe: MontantVue,
    /// Une entrée par traitement employé ; vide pour un régime qui ne facture pas la taxe.
    taxes: Vec<TaxeVue>,
    total_toutes_taxes: Option<MontantVue>,
    /// Prélèvements ajoutés au dû (4.11), chacun sur une ligne distincte.
    ajoutes_au_du: Vec<PrelevementVue>,
    total_du: Option<MontantVue>,
    /// Retenues du client (4.11).
    retenues: Vec<PrelevementVue>,
    /// Le net à payer attendu, distinct du total dû ; absent sans retenue.
    net_a_payer: Option<MontantVue>,
    /// Les étapes non calculées faute de valeur renseignée au profil (G7).
    non_calcule: Vec<String>,
}

fn prelevement_vue(p: &PrelevementChiffre, code: &str, regle: Option<&RegleDesLignes>) -> PrelevementVue {
    PrelevementVue { id: p.id.clone(), libelle: p.libelle.clone(), assiette: montant_vue(p.assiette, code, regle), taux: p.taux.clone(), montant: montant_vue(p.montant, code, regle) }
}

pub(crate) fn montants_vue(c: &Chiffrage, regle: &RegleDesLignes) -> Option<MontantsVue> {
    let m = c.montants.as_ref()?;
    let code = regle.monnaie.code.as_str();
    let v = |u: i64| montant_vue(u, code, Some(regle));
    Some(MontantsVue {
        lignes: m.nets.iter().map(|u| v(*u)).collect(),
        total_hors_taxe: v(m.total_hors_taxe),
        taxes: m.taxes.iter().map(|t| TaxeVue { traitement: t.traitement.clone(), libelle: t.libelle.clone(), taux: t.taux.clone(), base: v(t.base), taxe: t.taxe.map(v) }).collect(),
        total_toutes_taxes: m.total_toutes_taxes.map(v),
        ajoutes_au_du: m.ajoutes_au_du.iter().map(|p| prelevement_vue(p, code, Some(regle))).collect(),
        total_du: m.total_du.map(v),
        retenues: m.retenues.iter().map(|p| prelevement_vue(p, code, Some(regle))).collect(),
        net_a_payer: m.net_a_payer.map(v),
        non_calcule: m.non_calcule.clone(),
    })
}

fn lignes_vue(b: &BrouillonDeDevis, regle: Option<&RegleDesLignes>) -> Vec<LigneVue> {
    b.lignes()
        .iter()
        .map(|l| LigneVue {
            designation: l.designation().into(),
            quantite: l.quantite().to_string(),
            unite: l.unite().map(Into::into),
            prix_unitaire: l.prix().map(|m| montant_de_ligne(m, regle)),
            remise: l.remise().map(|m| montant_de_ligne(m, regle)),
            traitement: l.traitement().and_then(|t| regle.and_then(|r| r.libelle(t)).map(|libelle| TraitementVue { id: t.into(), libelle: libelle.into() })),
            traitement_impossible: l.traitement().is_some_and(|t| regle.and_then(|r| r.libelle(t)).is_none()),
            operation: l.operation().map(Into::into),
        })
        .collect()
}

/// Story 4.4 : la règle des lignes du compte (monnaie et forme du profil choisi), lue à la date du jour.
pub(crate) async fn regle(etat: &AppState, ctx: &Contexte) -> Result<Option<RegleDesLignes>, application::ErreurApplication> {
    let r = adaptateurs::reglage::DepotReglagesSqlx::new(etat.pool.clone());
    regle_des_lignes(&r, adaptateurs::reglage::catalogue_livre(), &ctx.compte_id, adaptateurs::profils::date_du_jour()).await
}

/// Stories 4.6 et 4.11 : la règle et le chiffrage d'un brouillon lu, à la date du jour.
pub(crate) async fn chiffrage(etat: &AppState, ctx: &Contexte, b: &BrouillonEnLigne) -> Result<(Option<RegleDesLignes>, Option<Chiffrage>), application::ErreurApplication> {
    let r = adaptateurs::reglage::DepotReglagesSqlx::new(etat.pool.clone());
    let i = adaptateurs::identifiants::DepotIdentifiantsSqlx::new(etat.pool.clone());
    chiffrer_en_ligne(&r, &i, adaptateurs::reglage::catalogue_livre(), &ctx.compte_id, b, adaptateurs::profils::date_du_jour()).await
}

/// La vue d'un brouillon chiffré (création, lecture, modification).
pub(crate) async fn vue_chiffree(etat: &AppState, ctx: &Contexte, b: &BrouillonEnLigne) -> Result<BrouillonVue, application::ErreurApplication> {
    let (regle, c) = chiffrage(etat, ctx, b).await?;
    let mut v = vue(b, regle.as_ref());
    if let (Some(regle), Some(c)) = (&regle, &c) {
        v.montants = montants_vue(c, regle);
        v.manquants = c.manquants.clone();
    }
    Ok(v)
}

pub(crate) fn vue(b: &BrouillonEnLigne, regle: Option<&RegleDesLignes>) -> BrouillonVue {
    let d = &b.brouillon.donnee;
    BrouillonVue {
        id: b.id.clone(),
        version: b.brouillon.version.valeur(),
        etat: EtatDevis::Brouillon,
        a_rattacher: d.a_rattacher(),
        client: b.client.as_ref().map(|c| ClientDuBrouillonVue { id: c.id.clone(), nom: c.nom.clone() }),
        lignes: lignes_vue(d, regle),
        validite: d.validite().map(|v| v.to_string()),
        notes: d.notes().map(Into::into),
        conditions: d.conditions().map(Into::into),
        cree_le: b.cree_le.clone(),
        modifie_le: b.modifie_le.clone(),
        montants: None,
        manquants: Vec::new(),
        exclusions: d.exclusions().iter().map(|e| ExclusionEntree { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: e.motif.clone() }).collect(),
        indicatif: true,
        envoi: None,
    }
}

pub(crate) fn saisie(client_id: Option<String>, lignes: Vec<LigneEntree>, validite: Option<String>, notes: Option<String>, conditions: Option<String>, exclusions: Vec<ExclusionEntree>) -> SaisieBrouillon {
    SaisieBrouillon {
        exclusions: exclusions_saisies(exclusions),
        client: client_id,
        lignes: lignes
            .into_iter()
            .map(|l| SaisieLigne {
                designation: l.designation,
                quantite: l.quantite,
                unite: l.unite,
                prix_unitaire: l.prix_unitaire.map(|m| SaisieMontant { montant: m.montant, monnaie: m.monnaie }),
                remise: l.remise.map(|m| SaisieMontant { montant: m.montant, monnaie: m.monnaie }),
                traitement: l.traitement,
                operation: l.operation,
            })
            .collect(),
        validite,
        notes,
        conditions,
    }
}

/// Un refus d'écriture : un conflit porte le brouillon en ligne, **relu** sous la forme de sa vue
/// (fiche du client comprise) ; tout autre refus suit la traduction commune.
pub(crate) async fn refus(depot: &DepotDevisSqlx, ctx: &Contexte, id: &str, r: &RefusEcriture<BrouillonDeDevis>, regle: Option<&RegleDesLignes>) -> HttpResponse {
    match r {
        RefusEcriture::Conflit(en_ligne) => match (LireBrouillon { devis: depot }).executer(ctx, id).await {
            Ok(b) => match serde_json::to_value(vue(&b, regle)) {
                Ok(donnee) => HttpResponse::Conflict().json(ErreurConflit {
                    code: "conflit".into(),
                    message: MESSAGE_CONFLIT.into(),
                    en_ligne: EnLigne { version: en_ligne.version.valeur(), donnee },
                }),
                Err(_) => reponse(&application::ErreurApplication::Depot("vue du conflit".into())),
            },
            Err(e) => reponse(&e),
        },
        RefusEcriture::Autre(e) => reponse(e),
    }
}

const EXEMPLE_VUE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 1, "etat": "brouillon", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}, {"designation": "Fourniture", "quantite": "3", "unite": null, "traitement_impossible": false}], "validite": "2026-12-31", "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-19T08:30:00Z", "montants": null, "manquants": ["Ligne 1 : le prix n'est pas renseigné."], "exclusions": [], "indicatif": true, "envoi": null}"#;

#[utoipa::path(
    post, path = "/api/v1/devis", operation_id = "devis_creer", tag = "devis",
    summary = "Préparer un brouillon de devis",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. L'identifiant est tiré par l'écran ; la même création rejouée (réponse perdue, double appui) ne crée rien de plus et rend le même brouillon. Client facultatif (« à rattacher ») ; un client absent, ou d'un autre compte : 404, rien n'est écrit. Le brouillon et ses lignes s'enregistrent ensemble ou pas du tout.",
    security(("session" = [])),
    request_body(content = BrouillonCreer, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "lignes": [{"designation": "Pose de carrelage", "quantite": "12,5", "unite": "m²"}], "validite": "2026-12-31"})),
    responses(
        (status = 201, description = "Brouillon créé (ou création rejouée)", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 400, description = "Quantité nulle, négative ou qui n'est pas un nombre, désignation vide, texte trop long, date mal formée, identifiant mal formé ; prix ou remise négatif, plus fin que l'unité de la monnaie, en pourcentage, au-delà de la borne, dans une autre monnaie que celle du profil, ou sans pays choisi ; remise au-delà du brut ; ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ligne 1 : la quantité doit être plus grande que zéro."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Client choisi introuvable (absent, ou d'un autre compte) : rien n'est écrit", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Story 3.7 : le client choisi est archivé ; il ne se rattache à aucun nouveau brouillon : rien n'est écrit", body = Erreur,
            example = json!({"code": "client_archive", "message": domaine::clients::MESSAGE_RATTACHER_ARCHIVE})),
        (status = 409, description = "Le même identifiant porte déjà un autre brouillon : voici le brouillon en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn creer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<BrouillonCreer>) -> HttpResponse {
    let c = corps.into_inner();
    let s = saisie(c.client_id, c.lignes, c.validite, c.notes, c.conditions, c.exclusions);
    let d = DepotDevisSqlx::new(etat.pool.clone());
    let clients = DepotClientsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let saisie_regle = regle.as_ref().map(RegleDesLignes::saisie);
    match (CreerBrouillon { devis: &d, clients: &clients, regle: saisie_regle }).executer(&ctx.0, &c.id, &s).await {
        Ok(b) => match vue_chiffree(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Created().json(v),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&d, &ctx.0, &c.id, &r, regle.as_ref()).await,
    }
}

#[utoipa::path(
    get, path = "/api/v1/devis/{id}", operation_id = "devis_lire", tag = "devis",
    summary = "Consulter un brouillon de devis",
    description = "Tout le brouillon, sa version et la fiche de son client telle qu'elle est aujourd'hui ; aucune référence de document. Ses montants, calculés par le service seul selon la règle du pays du compte (à titre indicatif : rien n'est gardé), ou ce qui manque pour les calculer. Un brouillon qui n'existe pas, et celui d'un autre compte, répondent exactement de la même façon (404).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon (UUID)")),
    responses(
        (status = 200, description = "Le brouillon", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Brouillon introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let d = DepotDevisSqlx::new(etat.pool.clone());
    match (LireBrouillon { devis: &d }).executer(&ctx.0, &id).await {
        Ok(b) => match crate::envoi::vue_du_devis(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

// --- Story 4.2 ---------------------------------------------------------------------------------

/// Modifier un brouillon : la version dont on part, et le brouillon entier (client, lignes dans leur
/// nouvel ordre, validité, notes, conditions). Choisir un client à un brouillon « à rattacher » est
/// une modification ordinaire.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BrouillonModifier {
    /// Version du brouillon dont part la modification (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    lignes: Vec<LigneEntree>,
    #[serde(default)]
    #[schema(example = "2026-12-31")]
    validite: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    conditions: Option<String>,
    /// Story 4.11 : exclusions et dispenses déclarées.
    #[serde(default)]
    exclusions: Vec<ExclusionEntree>,
}

/// Supprimer un brouillon : la version dont part la suppression (celle que l'écran a montrée avant
/// la confirmation).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BrouillonSupprimer {
    #[schema(example = 1)]
    version: Option<u64>,
}

/// Une ligne de la liste des devis : son client (ou « à rattacher ») et sa date de création.
#[derive(Serialize, ToSchema)]
pub struct BrouillonResume {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    id: String,
    #[schema(example = 1)]
    version: u64,
    etat: EtatDevis,
    a_rattacher: bool,
    client: Option<ClientDuBrouillonVue>,
    /// Story 4.7 : la référence d'un devis envoyé.
    #[schema(example = "D-1")]
    reference: Option<String>,
    /// Story 4.8 : envoyé, sa validité passée (déduit à la lecture).
    expire: bool,
    /// Nombre de lignes du brouillon.
    #[schema(example = 2)]
    lignes: u32,
    #[schema(example = "2026-11-19T08:30:00Z")]
    cree_le: String,
}

/// Les brouillons du compte, le plus récemment créé d'abord.
#[derive(Serialize, ToSchema)]
pub struct ListeDevis {
    devis: Vec<BrouillonResume>,
}

impl BrouillonResume {
    /// Story 4.7 : l'état, la référence et l'expiration d'un devis émis (`crate::envoi`).
    pub(crate) fn envoye(mut self, e: Option<&(EtatDevis, Option<String>, bool)>) -> Self {
        if let Some((etat, reference, expire)) = e {
            (self.etat, self.reference, self.expire) = (*etat, reference.clone(), *expire);
        }
        self
    }
}

pub(crate) fn resume(b: &BrouillonEnLigne) -> BrouillonResume {
    let d = &b.brouillon.donnee;
    BrouillonResume {
        id: b.id.clone(),
        version: b.brouillon.version.valeur(),
        etat: EtatDevis::Brouillon,
        reference: None,
        expire: false,
        a_rattacher: d.a_rattacher(),
        client: b.client.as_ref().map(|c| ClientDuBrouillonVue { id: c.id.clone(), nom: c.nom.clone() }),
        lignes: u32::try_from(d.lignes().len()).unwrap_or(u32::MAX),
        cree_le: b.cree_le.clone(),
    }
}

#[utoipa::path(
    get, path = "/api/v1/devis", operation_id = "devis_lister", tag = "devis",
    summary = "Lister ses brouillons de devis",
    description = "Tous les brouillons du compte, le plus récemment créé d'abord, chacun avec son client (fiche à jour) ou « à rattacher », et sa date de création. Rien d'un autre compte.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Les brouillons du compte (liste vide s'il n'y en a aucun)", body = ListeDevis,
            example = json!({"devis": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 1, "etat": "brouillon", "reference": null, "expire": false, "a_rattacher": true, "client": null, "lignes": 0, "cree_le": "2026-11-19T08:30:00Z"}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let d = DepotDevisSqlx::new(etat.pool.clone());
    match (ListerBrouillons { devis: &d }).executer(&ctx.0).await {
        Ok(liste) => match crate::envoi::etats_de_la_liste(&etat, &ctx.0, &liste).await {
            Ok(etats) => HttpResponse::Ok().json(ListeDevis { devis: liste.iter().map(|b| resume(b).envoye(etats.get(&b.id))).collect() }),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/devis/{id}", operation_id = "devis_modifier", tag = "devis",
    summary = "Modifier un brouillon de devis, lui rattacher un client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le brouillon entier (lignes dans leur nouvel ordre) et la version dont part la modification : appliquée seulement si c'est la version en ligne ; sinon conflit (409), avec le brouillon en ligne, et rien n'est écrasé. Un brouillon absent, ou d'un autre compte : 404 ; un client absent, ou d'un autre compte : 404, rien n'est écrit.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon (UUID)")),
    request_body(content = BrouillonModifier, example = json!({"version": 1, "lignes": [{"designation": "Fourniture", "quantite": "3"}, {"designation": "Pose de carrelage", "quantite": "12,5", "unite": "m²"}]})),
    responses(
        (status = 200, description = "Brouillon modifié, version suivante", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap())),
        (status = 400, description = "Saisie refusée (quantité, désignation, texte trop long, date), version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ligne 2 : la désignation est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Brouillon ou client introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Story 3.7 : le client choisi est archivé (un brouillon qui l'avait déjà le garde ; changer pour lui est refusé) : rien n'est écrit", body = Erreur,
            example = json!({"code": "client_archive", "message": domaine::clients::MESSAGE_RATTACHER_ARCHIVE})),
        (status = 409, description = "Le brouillon a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_VUE).unwrap()}})),
    )
)]
pub async fn modifier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<BrouillonModifier>) -> HttpResponse {
    let c = corps.into_inner();
    let s = saisie(c.client_id, c.lignes, c.validite, c.notes, c.conditions, c.exclusions);
    let d = DepotDevisSqlx::new(etat.pool.clone());
    let clients = DepotClientsSqlx::new(etat.pool.clone());
    let regle = match regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    if let Some(r) = crate::envoi::deja_envoye(&etat, &ctx.0, &id).await {
        return r;
    }
    let saisie_regle = regle.as_ref().map(RegleDesLignes::saisie);
    match (ModifierBrouillon { devis: &d, clients: &clients, regle: saisie_regle }).executer(&ctx.0, &id, c.version, &s).await {
        Ok(b) => match vue_chiffree(&etat, &ctx.0, &b).await {
            Ok(v) => HttpResponse::Ok().json(v),
            Err(e) => reponse(&e),
        },
        Err(r) => refus(&d, &ctx.0, &id, &r, regle.as_ref()).await,
    }
}

#[utoipa::path(
    delete, path = "/api/v1/devis/{id}", operation_id = "devis_supprimer", tag = "devis",
    summary = "Supprimer un brouillon de devis",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Après confirmation à l'écran, depuis la version montrée : le brouillon et ses lignes sont supprimés seulement si c'est la version en ligne ; modifié ailleurs entre-temps : conflit (409), avec le brouillon en ligne, rien n'est supprimé. Un brouillon absent, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon (UUID)")),
    request_body(content = BrouillonSupprimer, example = json!({"version": 1})),
    responses(
        (status = 204, description = "Brouillon supprimé"),
        (status = 400, description = "Version absente ou nulle, identifiant mal formé, ou champ inconnu", body = Erreur,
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
pub async fn supprimer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<BrouillonSupprimer>) -> HttpResponse {
    let d = DepotDevisSqlx::new(etat.pool.clone());
    if let Some(r) = crate::envoi::deja_envoye(&etat, &ctx.0, &id).await {
        return r;
    }
    match (SupprimerBrouillon { devis: &d }).executer(&ctx.0, &id, corps.version).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(r) => match regle(&etat, &ctx.0).await {
            Ok(regle) => refus(&d, &ctx.0, &id, &r, regle.as_ref()).await,
            Err(e) => reponse(&e),
        },
    }
}

/// Story 6.2 : les brouillons de facture, mêmes règles et mêmes vues que le brouillon de devis.
pub mod factures;
