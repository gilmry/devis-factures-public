//! Story 6.5 — l'avoir correctif (G2 ; ADR-016, P13 ; stories 6.4 et 6.12).
//!
//! Une facture émise ne se retouche pas : elle se corrige par un **avoir** rattaché à elle (G2).
//! Le cœur reçoit la facture d'origine telle que son instantané l'a figée ([`FactureOrigine`]), les
//! avoirs déjà émis sur elle ([`AvoirAnterieur`]) et ce que l'émetteur crédite (des lignes de la
//! facture et une quantité, [`LigneCreditee`]) ; il contrôle le contenu, le motif et le plafond que
//! le profil fixe (P13), puis scelle l'avoir comme tout document (mêmes contrôles, même instantané).
//!
//! Règles du socle (aucune valeur de pays) :
//! - **contenu** : le client, l'émetteur, le régime, les déclarations, les traitements et les prix
//!   sont ceux de la facture ; l'écran ne dit que la ligne et la quantité. La quantité créditée d'une
//!   ligne, cumulée sur les avoirs, ne dépasse jamais celle de la facture ; une ligne remisée se
//!   crédite en entier (la remise est un montant de la ligne, pas de l'unité) ;
//! - **calcul** : à la **date d'émission de la facture** (les taux et les règles qui l'ont chiffrée),
//!   le sens des montants restant celui du socle (positifs sur un document inverse) ;
//! - **solde** : l'avoir qui crédite tout ce qui reste de la facture (l'annulation de 6.4 en est
//!   un) se scelle **par différence** — la facture moins les avoirs déjà émis — pour que la somme des
//!   avoirs soit exactement la facture (un arrondi par document ne s'additionne pas) ;
//! - **plafond** (P13) : le cumul des avoirs ne dépasse pas la facture, au total, et selon le profil
//!   par traitement de taxe et par prélèvement (6.12) ;
//! - **motif** : exigé si le profil l'exige (P13), gardé dans l'instantané.
use super::canonique::J;
use super::montants::{MontantsScelles, PrelevementScelle, TaxeScellee};
use super::{ClientEmis, Complements, DemandeEmission, DocumentEmis, LigneEmise, RefusEmission, Scellement, TypeDocument};
use crate::calcul::{LigneSaisie, Parties};
use crate::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use crate::profil::{Brut, Profil, Resolution};

/// Le plafond du cumul des avoirs d'une facture (P13 `plafond`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plafond {
    /// Aucun contrôle de montant (le contenu reste borné par les quantités de la facture).
    Aucun,
    /// Le cumul ne dépasse pas le total dû de la facture.
    Total,
    /// Le total, et chaque traitement de taxe (base et taxe), et chaque prélèvement (6.12).
    TotalTraitementPrelevement,
}

impl Plafond {
    pub fn cle(self) -> &'static str {
        match self {
            Self::Aucun => "aucun",
            Self::Total => "total",
            Self::TotalTraitementPrelevement => "total_et_par_traitement_et_par_prelevement",
        }
    }
    pub fn lire(cle: &str) -> Option<Self> {
        [Self::Aucun, Self::Total, Self::TotalTraitementPrelevement].into_iter().find(|p| p.cle() == cle)
    }
}

/// D'où vient la règle de l'avoir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceRegle {
    /// P13 `avoir` (motif et plafond nommés).
    Avoir,
    /// P13 `pieces` sans identifiant (forme `{ motif, plafond }`).
    Pieces,
    /// Rien au profil à la date : le socle (motif facultatif, plafond au total).
    DefautDuSocle,
}

/// La règle de l'avoir d'un profil à une date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegleAvoir {
    pub motif_obligatoire: bool,
    pub plafond: Plafond,
    pub provenance: ProvenanceRegle,
}

fn plafond_de(b: &Brut) -> Result<Option<Plafond>, RefusEmission> {
    match b.champ("plafond") {
        None => Ok(None),
        Some(p) => p.texte().and_then(Plafond::lire).map(Some).ok_or_else(|| RefusEmission::Profil("P13 : plafond d'avoir de forme inconnue du socle".into())),
    }
}

/// La règle de l'avoir que le profil fixe à `date` (P13). Une forme inconnue du socle est un refus
/// (on échoue fermé) ; rien de renseigné : le socle (motif facultatif, plafond au total).
pub fn regle_avoir(profil: &Profil, date: DateCalendaire) -> Result<RegleAvoir, RefusEmission> {
    if let Resolution::Renseignee(v) = profil.resoudre("P13", "avoir", None, date) {
        let c = v.contenu();
        if c.champ("motif_obligatoire").is_some() || c.champ("plafond").is_some() {
            let motif = match c.champ("motif_obligatoire") {
                None => false,
                Some(b) => b.booleen().ok_or_else(|| RefusEmission::Profil("P13 : motif d'avoir de forme inconnue du socle".into()))?,
            };
            return Ok(RegleAvoir { motif_obligatoire: motif, plafond: plafond_de(c)?.unwrap_or(Plafond::Total), provenance: ProvenanceRegle::Avoir });
        }
    }
    if let Resolution::Renseignee(v) = profil.resoudre("P13", "pieces", None, date) {
        let c = v.contenu();
        if c.champ("motif").is_some() || c.champ("plafond").is_some() {
            let motif = match c.champ("motif").map(|m| m.texte()) {
                None | Some(Some("aucun")) => false,
                Some(Some("obligatoire")) => true,
                Some(_) => return Err(RefusEmission::Profil("P13 : motif d'avoir de forme inconnue du socle".into())),
            };
            return Ok(RegleAvoir { motif_obligatoire: motif, plafond: plafond_de(c)?.unwrap_or(Plafond::Total), provenance: ProvenanceRegle::Pieces });
        }
    }
    Ok(RegleAvoir { motif_obligatoire: false, plafond: Plafond::Total, provenance: ProvenanceRegle::DefautDuSocle })
}

/// Story 6.8 — ce que dit une colonne du registre des avoirs (P13 `registre_avoirs`), lu de son
/// libellé dans le profil : le socle sait remplir ces sortes-là depuis les instantanés ; une autre
/// colonne est marquée « non collectée » (G7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SorteColonne {
    /// Dates et références de l'avoir et de la facture qu'il corrige.
    DatesEtReferences,
    Motif,
    /// L'identité du client, telle que l'instantané l'a figée.
    IdentiteClient,
    Contacts,
    /// Des pièces : jamais collectées tant que R9 n'est pas tranchée (NF-13).
    Pieces,
    NonCollectee,
}

/// Une colonne du registre : son libellé (celui du profil) et sa sorte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColonneRegistre {
    pub libelle: String,
    pub sorte: SorteColonne,
}

fn sorte_de(libelle: &str) -> SorteColonne {
    let l = libelle.to_lowercase();
    let a = |mots: &[&str]| mots.iter().any(|m| l.contains(m));
    if a(&["date", "référence", "reference"]) {
        SorteColonne::DatesEtReferences
    } else if a(&["motif"]) {
        SorteColonne::Motif
    } else if a(&["identité", "identite"]) {
        SorteColonne::IdentiteClient
    } else if a(&["contact"]) {
        SorteColonne::Contacts
    } else if a(&["pièce", "piece"]) {
        SorteColonne::Pieces
    } else {
        SorteColonne::NonCollectee
    }
}

/// Le registre des avoirs que le profil exige à la date `date` : ses colonnes, dans l'ordre du
/// profil ; `None` : le profil n'en exige pas (le registre n'est pas proposé). Une forme inconnue
/// refuse (échoue fermé).
pub fn registre_avoirs(profil: &Profil, date: DateCalendaire) -> Result<Option<Vec<ColonneRegistre>>, RefusEmission> {
    let Resolution::Renseignee(v) = profil.resoudre("P13", "registre_avoirs", None, date) else { return Ok(None) };
    let Some(colonnes) = v.contenu().champ("colonnes") else { return Ok(None) };
    let liste = colonnes.liste().ok_or_else(|| RefusEmission::Profil("P13 : colonnes du registre des avoirs de forme inconnue du socle".into()))?;
    let lues = liste
        .iter()
        .map(|c| c.texte().map(|t| ColonneRegistre { libelle: t.to_string(), sorte: sorte_de(t) }))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| RefusEmission::Profil("P13 : colonne du registre des avoirs de forme inconnue du socle".into()))?;
    Ok((!lues.is_empty()).then_some(lues))
}

/// Une ligne de la facture d'origine, telle que son instantané l'a figée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneOrigine {
    pub designation: String,
    /// Prix unitaire, en unités mineures.
    pub prix_unitaire: i64,
    pub quantite: QuantiteExacte,
    pub unite: Option<String>,
    pub remise: Option<i64>,
    pub traitement: String,
    pub operation: Option<String>,
}

/// La facture que l'avoir corrige, relue de son instantané.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactureOrigine {
    pub id: Identifiant,
    /// Sa référence visible (préfixe et rang).
    pub reference: String,
    pub type_document: TypeDocument,
    pub emise_le: DateCalendaire,
    pub parties: Parties,
    pub emetteur: Vec<(String, String)>,
    pub client: Option<ClientEmis>,
    pub lignes: Vec<LigneOrigine>,
    pub montants: MontantsScelles,
}

/// Une ligne de la facture créditée, et la quantité créditée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneCreditee {
    /// Le rang de la ligne dans la facture (à partir de 0).
    pub ligne: usize,
    pub quantite: QuantiteExacte,
}

/// Un avoir déjà émis sur la facture : ses lignes créditées et ses montants scellés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvoirAnterieur {
    pub lignes: Vec<LigneCreditee>,
    pub montants: MontantsScelles,
}

/// Ce que l'émetteur demande : créditer ces lignes de cette facture, pour ce motif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemandeAvoir {
    pub origine: FactureOrigine,
    pub anterieurs: Vec<AvoirAnterieur>,
    pub motif: Option<String>,
    pub lignes: Vec<LigneCreditee>,
    /// L'empreinte du logo de l'émetteur (S5), s'il en a un.
    pub logo: Option<String>,
}

/// Ce qu'il faut au scellement d'un avoir, préparé par [`sceller_avoir`].
pub(crate) struct AvoirPrepare<'a> {
    pub date_calcul: DateCalendaire,
    pub regle: RegleAvoir,
    pub demande: &'a DemandeAvoir,
    pub solde: bool,
}

// ---------------------------------------------------------------- quantités exactes

const ECHELLE: u32 = 6;

/// Une quantité en millionièmes (l'échelle maximale du socle) : exacte, comparable, additionnable.
fn millioniemes(q: &QuantiteExacte) -> u128 {
    u128::from(q.mantisse()) * 10u128.pow(ECHELLE - u32::from(q.echelle()))
}

fn quantite_de(m: u128) -> Option<QuantiteExacte> {
    if m == 0 {
        return None;
    }
    let entier = m / 10u128.pow(ECHELLE);
    let fraction = m % 10u128.pow(ECHELLE);
    let texte = if fraction == 0 { entier.to_string() } else { format!("{entier}.{fraction:06}").trim_end_matches('0').to_string() };
    QuantiteExacte::analyser(&texte).ok()
}

/// Ce qui est déjà crédité de chaque ligne de la facture, en millionièmes.
fn deja_credite(origine: &FactureOrigine, anterieurs: &[AvoirAnterieur]) -> Vec<u128> {
    let mut v = vec![0u128; origine.lignes.len()];
    for a in anterieurs {
        for l in &a.lignes {
            if let Some(x) = v.get_mut(l.ligne) {
                *x += millioniemes(&l.quantite);
            }
        }
    }
    v
}

/// Ce qui reste à créditer de la facture, ligne par ligne (les lignes entièrement créditées sont
/// absentes) : l'avoir du reste, celui de l'annulation (6.4).
pub fn reste_a_crediter(origine: &FactureOrigine, anterieurs: &[AvoirAnterieur]) -> Vec<LigneCreditee> {
    let deja = deja_credite(origine, anterieurs);
    origine
        .lignes
        .iter()
        .enumerate()
        .filter_map(|(i, l)| quantite_de(millioniemes(&l.quantite).saturating_sub(deja[i])).map(|quantite| LigneCreditee { ligne: i, quantite }))
        .collect()
}

/// La somme des avoirs déjà émis couvre-t-elle toute la facture (total dû) ? Une facture couverte
/// est « annulée » (6.4) : plus aucun avoir, plus aucun paiement.
pub fn couverte(origine: &MontantsScelles, anterieurs: &[MontantsScelles]) -> bool {
    match origine.total_du {
        Some(t) => anterieurs.iter().filter_map(|a| a.total_du).sum::<i64>() >= t,
        None => false,
    }
}

fn refus(code: &str, detail: String) -> RefusEmission {
    RefusEmission::Avoir { code: code.into(), detail }
}

/// Le contrôle du contenu (règles du socle) ; rend « solde » : après cet avoir, tout est crédité.
fn controler_contenu(d: &DemandeAvoir) -> Result<bool, RefusEmission> {
    let o = &d.origine;
    if !matches!(o.type_document, TypeDocument::Facture | TypeDocument::FactureAcompte) {
        return Err(refus("origine", "un avoir corrige une facture, pas un autre document".into()));
    }
    if d.lignes.is_empty() {
        return Err(refus("contenu", "aucune ligne créditée".into()));
    }
    let mut deja = deja_credite(o, &d.anterieurs);
    let mut vues = Vec::new();
    for l in &d.lignes {
        let Some(lo) = o.lignes.get(l.ligne) else { return Err(refus("contenu", format!("la ligne {} n'est pas une ligne de la facture", l.ligne + 1))) };
        if vues.contains(&l.ligne) {
            return Err(refus("contenu", format!("la ligne {} est citée deux fois", l.ligne + 1)));
        }
        vues.push(l.ligne);
        let facture = millioniemes(&lo.quantite);
        let apres = deja[l.ligne] + millioniemes(&l.quantite);
        if apres > facture {
            return Err(refus("contenu", format!("ligne {} : on ne crédite pas plus que la quantité facturée ({})", l.ligne + 1, lo.quantite)));
        }
        if lo.remise.is_some() && (deja[l.ligne] != 0 || apres != facture) {
            return Err(refus("contenu", format!("ligne {} : une ligne remisée se crédite en entier", l.ligne + 1)));
        }
        deja[l.ligne] = apres;
    }
    Ok(o.lignes.iter().zip(&deja).all(|(l, d)| millioniemes(&l.quantite) == *d))
}

// ---------------------------------------------------------------- montants par différence

fn somme_taxes(cumul: &mut Vec<TaxeScellee>, t: &TaxeScellee, signe: i64) {
    match cumul.iter_mut().find(|x| x.traitement == t.traitement) {
        Some(x) => {
            x.base += signe * t.base;
            x.taxe = match (x.taxe, t.taxe) {
                (Some(a), Some(b)) => Some(a + signe * b),
                (a, None) => a,
                (None, Some(b)) => Some(signe * b),
            };
        }
        None => cumul.push(TaxeScellee { traitement: t.traitement.clone(), base: signe * t.base, taux: t.taux.clone(), taxe: t.taxe.map(|b| signe * b) }),
    }
}

fn somme_prelevements(cumul: &mut Vec<PrelevementScelle>, p: &PrelevementScelle, signe: i64) {
    match cumul.iter_mut().find(|x| x.id == p.id) {
        Some(x) => {
            x.assiette += signe * p.assiette;
            x.montant += signe * p.montant;
        }
        None => cumul.push(PrelevementScelle { id: p.id.clone(), libelle: p.libelle.clone(), assiette: signe * p.assiette, taux: p.taux.clone(), montant: signe * p.montant }),
    }
}

fn ajouter(o: Option<i64>, x: Option<i64>, signe: i64) -> Option<i64> {
    match (o, x) {
        (Some(a), Some(b)) => Some(a + signe * b),
        (a, None) => a,
        (None, Some(b)) => Some(signe * b),
    }
}

/// `a` plus `signe` × `b`, champ par champ (nets ligne à ligne de la facture, taxes par traitement,
/// prélèvements par identifiant).
fn cumuler(a: &mut MontantsScelles, b: &MontantsScelles, nets_b: &[(usize, i64)], signe: i64) {
    for (i, n) in nets_b {
        if let Some(x) = a.nets.get_mut(*i) {
            *x += signe * n;
        }
    }
    a.total_hors_taxe += signe * b.total_hors_taxe;
    for t in &b.taxes {
        somme_taxes(&mut a.taxes, t, signe);
    }
    a.total_toutes_taxes = ajouter(a.total_toutes_taxes, b.total_toutes_taxes, signe);
    for p in &b.ajoutes_au_du {
        somme_prelevements(&mut a.ajoutes_au_du, p, signe);
    }
    a.total_du = ajouter(a.total_du, b.total_du, signe);
    for p in &b.retenues {
        somme_prelevements(&mut a.retenues, p, signe);
    }
    a.net_a_payer = ajouter(a.net_a_payer, b.net_a_payer, signe);
    a.arrondi_especes += signe * b.arrondi_especes;
}

/// Les nets d'un avoir rapportés aux lignes de la facture.
fn nets_par_ligne(lignes: &[LigneCreditee], m: &MontantsScelles) -> Vec<(usize, i64)> {
    lignes.iter().zip(&m.nets).map(|(l, n)| (l.ligne, *n)).collect()
}

/// Le cumul des avoirs déjà émis, sur la forme de la facture (nets à zéro, mêmes lignes).
fn cumul_anterieurs(o: &FactureOrigine, anterieurs: &[AvoirAnterieur]) -> MontantsScelles {
    let mut c = MontantsScelles { monnaie: o.montants.monnaie.clone(), decimales: o.montants.decimales, nets: vec![0; o.lignes.len()], ..Default::default() };
    for a in anterieurs {
        cumuler(&mut c, &a.montants, &nets_par_ligne(&a.lignes, &a.montants), 1);
    }
    c
}

/// Les montants de l'avoir du reste : la facture moins les avoirs déjà émis ; les nets, ceux des
/// lignes de l'avoir ; l'arrondi et ce qui n'a pas été calculé, ceux du calcul de l'avoir.
pub(crate) fn par_difference(prep: &AvoirPrepare<'_>, calcule: &MontantsScelles) -> MontantsScelles {
    let o = &prep.demande.origine;
    let deja = cumul_anterieurs(o, &prep.demande.anterieurs);
    let mut r = MontantsScelles { nets: o.montants.nets.clone(), ..o.montants.clone() };
    let nets_deja: Vec<(usize, i64)> = deja.nets.iter().copied().enumerate().collect();
    cumuler(&mut r, &deja, &nets_deja, -1);
    // Une taxe ou un prélèvement soldé reste écrit (à zéro) : l'avoir dit ce qu'il crédite.
    r.nets = prep.demande.lignes.iter().map(|l| r.nets.get(l.ligne).copied().unwrap_or(0)).collect();
    r.arrondi = calcule.arrondi.clone();
    r.non_calcule = calcule.non_calcule.clone();
    r
}

/// Contrôle du plafond (P13) : le cumul des avoirs, cet avoir compris, ne dépasse pas la facture.
pub(crate) fn controler_plafond(prep: &AvoirPrepare<'_>, avoir: &MontantsScelles) -> Result<(), RefusEmission> {
    let o = &prep.demande.origine;
    if prep.regle.plafond == Plafond::Aucun {
        return Ok(());
    }
    let mut cumul = cumul_anterieurs(o, &prep.demande.anterieurs);
    cumuler(&mut cumul, avoir, &nets_par_ligne(&prep.demande.lignes, avoir), 1);
    let depasse = |quoi: String, cumul: i64, facture: i64| -> Result<(), RefusEmission> {
        if cumul > facture {
            Err(refus("plafond", format!("le cumul des avoirs dépasserait la facture : {quoi} ({cumul} pour {facture}, de {} en trop)", cumul - facture)))
        } else {
            Ok(())
        }
    };
    depasse("total dû".into(), cumul.total_du.unwrap_or(cumul.total_hors_taxe), o.montants.total_du.unwrap_or(o.montants.total_hors_taxe))?;
    if prep.regle.plafond == Plafond::TotalTraitementPrelevement {
        for t in &cumul.taxes {
            let f = o.montants.taxes.iter().find(|x| x.traitement == t.traitement);
            depasse(format!("base du traitement « {} »", t.traitement), t.base, f.map_or(0, |x| x.base))?;
            depasse(format!("taxe du traitement « {} »", t.traitement), t.taxe.unwrap_or(0), f.and_then(|x| x.taxe).unwrap_or(0))?;
        }
        for (liste, facture) in [(&cumul.ajoutes_au_du, &o.montants.ajoutes_au_du), (&cumul.retenues, &o.montants.retenues)] {
            for p in liste {
                let f = facture.iter().find(|x| x.id == p.id);
                depasse(format!("prélèvement « {} »", p.id), p.montant, f.map_or(0, |x| x.montant))?;
            }
        }
    }
    Ok(())
}

/// L'objet `avoir` de l'instantané : la facture d'origine, le motif, les lignes créditées, la règle.
pub(crate) fn objet(prep: &AvoirPrepare<'_>) -> J {
    let o = &prep.demande.origine;
    J::Objet(vec![
        ("origine", J::Objet(vec![
            ("id", J::texte(o.id.as_str())),
            ("type", J::texte(o.type_document.cle())),
            ("reference", J::texte(&o.reference)),
            ("emise_le", J::Texte(o.emise_le.to_string())),
        ])),
        ("motif", J::option_texte(prep.demande.motif.as_deref())),
        ("lignes_origine", J::Liste(prep.demande.lignes.iter().map(|l| J::Entier(l.ligne as i64)).collect())),
        ("solde", J::Booleen(prep.solde)),
        ("plafond", J::texte(prep.regle.plafond.cle())),
        ("calcule_au", J::Texte(prep.date_calcul.to_string())),
    ])
}

/// Scelle un avoir sur une facture émise : contenu, motif et plafond contrôlés (P13), puis les
/// contrôles de tout document ([`super::sceller_complete`]) ; `avertissement_vu` : le texte montré
/// (6.10). Un refus ne consomme rien.
pub fn sceller_avoir(profil: &Profil, d: &DemandeAvoir, avertissement_vu: Option<String>, s: &Scellement) -> Result<DocumentEmis, RefusEmission> {
    let regle = regle_avoir(profil, s.date.date)?;
    let motif = d.motif.as_deref().map(str::trim).filter(|m| !m.is_empty());
    if regle.motif_obligatoire && motif.is_none() {
        return Err(refus("motif_exige", "le profil exige le motif de l'avoir".into()));
    }
    let solde = controler_contenu(d)?;
    let o = &d.origine;
    let monnaie = profil.monnaie(o.emise_le).map_err(|e| RefusEmission::Profil(format!("P1 à la date de la facture : {e}")))?;
    if monnaie.code() != o.montants.monnaie {
        return Err(refus("origine", "la monnaie de la facture n'est plus celle du profil à sa date".into()));
    }
    let mut lignes = Vec::new();
    let mut unites = Vec::new();
    for l in &d.lignes {
        let lo = &o.lignes[l.ligne];
        let m = |n: i64| Montant::nouveau(n, monnaie.clone()).map_err(|e| refus("origine", format!("montant illisible : {e}")));
        lignes.push(LigneEmise {
            designation: lo.designation.clone(),
            saisie: LigneSaisie { prix_unitaire: m(lo.prix_unitaire)?, quantite: l.quantite, remise: lo.remise.map(m).transpose()?, traitement: lo.traitement.clone(), operation: lo.operation.clone() },
        });
        unites.push(lo.unite.clone());
    }
    let demande = DemandeEmission {
        type_document: TypeDocument::Avoir,
        parties: o.parties.clone(),
        emetteur: o.emetteur.clone(),
        client: o.client.clone(),
        lignes,
        textes: super::mentions_du_document(profil, TypeDocument::Avoir, &o.parties.regime, s.date.date),
        document_origine: Some(o.id.clone()),
        logo: d.logo.clone(),
    };
    let unites = if unites.iter().all(Option::is_none) { Vec::new() } else { unites };
    let mut demande_avoir = d.clone();
    demande_avoir.motif = motif.map(str::to_string);
    let complements = Complements { unites, avertissement_vu, ..Default::default() };
    let prep = AvoirPrepare { date_calcul: o.emise_le, regle, demande: &demande_avoir, solde };
    super::sceller_interne(profil, &demande, &complements, s, Some(&prep))
}
