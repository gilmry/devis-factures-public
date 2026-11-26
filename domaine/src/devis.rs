//! Devis à l'état de brouillon (stories 4.1 et 4.2, FR-030 et FR-031) — **Rust pur**. Un
//! `BrouillonDeDevis` : client **facultatif** (décision O1, défaut O10 : « à rattacher »), lignes
//! ordonnées (désignation obligatoire, quantité **strictement positive**, unité facultative), date de
//! validité facultative, notes, conditions. Un brouillon n'a **ni référence, ni instantané, ni total
//! gardé** (architecture, Couche 1, invariants) : le type n'a pas ces champs. Prix, remises,
//! traitements de taxe et montants viennent avec 4.4, 4.5, 4.6 et 4.11.
//!
//! Story 4.4 (FR-033) : une ligne porte un **prix unitaire hors taxe** et une **remise en montant**
//! (proposition du PM, N13 : aucun pourcentage), facultatifs, gardés en **entiers d'unités mineures**
//! avec le code de leur monnaie. La monnaie et son nombre de décimales sont ceux du profil du compte
//! ([`MonnaieDuCompte`], posée par le cas d'usage, jamais saisie) ; un prix plus fin que l'unité
//! mineure est refusé, jamais arrondi ; un prix absent est « non renseigné », jamais zéro.
//!
//! Story 4.5 (FR-034, FR-070) : une ligne porte le **traitement de taxe** et la **nature de
//! l'opération**, des **clés du profil**, choisies parmi celles que la règle du compte offre à son
//! régime ([`RegleDeSaisie`], posée par le cas d'usage) ; un régime à traitement imposé n'offre aucun
//! choix (toute ligne reçoit le traitement imposé, un traitement envoyé est refusé, G8). Sans
//! traitement choisi, la ligne reste « non renseignée ».
//!
//! Bornes : architecture, Couche 1, « Longueurs maximales des textes » (désignation 300, unité 20,
//! notes et conditions 2 000), comptées en caractères après retrait des espaces, jamais tronquées ;
//! mécanisme du cœur (`TexteBorne`), maxima de ce module. La quantité est une `QuantiteExacte` du
//! cœur : décimal exact, relu chiffre pour chiffre, jamais arrondi. Chaque règle non tenue est une
//! phrase, toutes listées, la ligne nommée par son rang.
//!
//! Un brouillon est versionné et créé sous un identifiant tiré par l'écran (S0.12) : le port de son
//! écriture est `crate::ecriture::DepotVersionne<BrouillonDeDevis>`, vu du seul compte qui écrit ;
//! ses lignes s'écrivent avec lui, dans la même transaction.
#![allow(async_fn_in_trait)]

use coeur::commun::{DateCalendaire, ErreurCommun, QuantiteExacte, RegleTexte, TexteBorne};

use crate::ecriture::{IdentifiantDeCreation, Versionnee};
use crate::version::Version;
use crate::RepoError;

pub const DESIGNATION_MAX: usize = 300;
pub const UNITE_MAX: usize = 20;
/// Notes et conditions d'un brouillon.
pub const NOTES_MAX: usize = 2000;

pub const MESSAGE_CLIENT: &str = "Le client choisi n'est pas un identifiant de fiche valide.";
pub const MESSAGE_VALIDITE: &str = "La date de validité doit être une date réelle, écrite AAAA-MM-JJ.";

/// Une ligne telle que l'écran l'envoie (textes bruts).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieLigne {
    pub designation: String,
    pub quantite: String,
    pub unite: Option<String>,
    /// Story 4.4 : prix unitaire hors taxe et remise de ligne, en montant.
    pub prix_unitaire: Option<SaisieMontant>,
    pub remise: Option<SaisieMontant>,
    /// Story 4.5 : traitement de taxe et nature de l'opération (clés du profil).
    pub traitement: Option<String>,
    pub operation: Option<String>,
}

/// Ce que la règle du compte permet de saisir sur une ligne (stories 4.4 et 4.5), **lu du profil**
/// par le cas d'usage : la monnaie, les traitements offerts au régime, le traitement imposé s'il y en
/// a un, les natures d'opération (vides : rien n'est demandé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegleDeSaisie {
    pub monnaie: MonnaieDuCompte,
    pub traitements: Vec<String>,
    pub impose: Option<String>,
    pub natures: Vec<String>,
    /// Story 4.11 : (prélèvement, sorte) que le profil permet de déclarer.
    pub exclusions: Vec<(String, String)>,
}

impl RegleDeSaisie {
    /// La monnaie seule : aucun traitement ni aucune nature offerts.
    pub fn monnaie_seule(monnaie: MonnaieDuCompte) -> Self {
        Self { monnaie, traitements: Vec::new(), impose: None, natures: Vec::new(), exclusions: Vec::new() }
    }
}

/// Story 4.11 : une exclusion ou une dispense d'un prélèvement, que le profil permet à l'émetteur de
/// déclarer pour un document, avec ce qui l'a motivée. Le service la garde et **ne la vérifie pas**.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exclusion {
    /// Clé du prélèvement (P9).
    pub prelevement: String,
    /// `exclusion` ou `dispense` (clés du profil, P9).
    pub sorte: String,
    /// Ce qui l'a motivée, tel que saisi.
    pub motif: String,
}

/// Borne technique du motif d'une exclusion déclarée.
pub const MOTIF_MAX: usize = 300;
pub const MESSAGE_EXCLUSION: &str = "Cette exclusion ou cette dispense n'est pas de celles que la règle de votre pays permet de déclarer.";
pub const MESSAGE_MOTIF: &str = "Une exclusion ou une dispense déclarée dit ce qui la motive (au plus 300 caractères).";

pub const MESSAGE_TRAITEMENT: &str = "le traitement de taxe n'est pas l'un de ceux que la règle de votre pays offre à votre régime.";
pub const MESSAGE_TRAITEMENT_IMPOSE: &str = "votre régime n'offre aucun choix de traitement de taxe : la règle de votre pays l'impose.";
pub const MESSAGE_NATURE: &str = "la nature de l'opération n'est pas l'une de celles que prévoit la règle de votre pays.";

/// Un montant tel que l'écran l'envoie : un nombre écrit (« 1500 », « 12,50 ») et le code de la
/// monnaie dans laquelle il est écrit (celle que le service a donnée).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieMontant {
    pub montant: String,
    pub monnaie: String,
}

/// La monnaie du compte, **lue du profil** par le cas d'usage (code et nombre de décimales) : le
/// domaine ne la construit jamais d'un littéral, il ne fait que comparer et convertir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonnaieDuCompte {
    pub code: String,
    pub decimales: u8,
}

/// Un montant d'une ligne : entier d'unités mineures et code de sa monnaie (story 4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontantDeLigne {
    unites: i64,
    monnaie: String,
}

impl MontantDeLigne {
    /// Relit un montant gardé en base.
    pub fn relu(unites: i64, monnaie: String) -> Self {
        Self { unites, monnaie }
    }
    pub fn unites(&self) -> i64 {
        self.unites
    }
    pub fn monnaie(&self) -> &str {
        &self.monnaie
    }
}

/// Borne technique d'un montant saisi, en unités mineures : celle du cœur (`MONTANT_MAX`).
pub const MONTANT_MAX: i64 = coeur::commun::MONTANT_MAX;

pub const MESSAGE_MONNAIE_DU_PAYS: &str = "Choisissez d'abord votre pays dans « Mon entreprise » : la monnaie des prix en vient.";

/// Pourquoi un montant écrit est refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusMontant {
    PasUnNombre,
    Negatif,
    TropFin,
    TropGrand,
    Pourcentage,
}

/// Lit un montant écrit en unités mineures, au nombre de décimales donné : chiffres, un séparateur
/// décimal (« , » ou « . »), espaces de groupement permis ; **jamais d'arrondi** (une décimale de trop
/// est un refus) ; aucun signe ; aucun pourcentage.
pub fn analyser_montant(texte: &str, decimales: u8) -> Result<i64, RefusMontant> {
    let t: String = texte.chars().filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}')).collect();
    if t.contains('%') {
        return Err(RefusMontant::Pourcentage);
    }
    if t.starts_with('-') {
        return Err(RefusMontant::Negatif);
    }
    let (entiere, fraction) = match t.find([',', '.']) {
        Some(i) => (&t[..i], &t[i + 1..]),
        None => (t.as_str(), ""),
    };
    let chiffres = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if entiere.is_empty() || !chiffres(entiere) || !chiffres(fraction) || (t.contains([',', '.']) && fraction.is_empty()) {
        return Err(RefusMontant::PasUnNombre);
    }
    let fraction = fraction.trim_end_matches('0');
    if fraction.len() > decimales as usize {
        return Err(RefusMontant::TropFin);
    }
    if entiere.trim_start_matches('0').len() > 15 {
        return Err(RefusMontant::TropGrand);
    }
    let mut unites: i128 = entiere.parse::<i128>().map_err(|_| RefusMontant::PasUnNombre)?;
    for i in 0..decimales as usize {
        let c = fraction.as_bytes().get(i).map_or(0, |b| (b - b'0') as i128);
        unites = unites * 10 + c;
    }
    if unites > MONTANT_MAX as i128 {
        return Err(RefusMontant::TropGrand);
    }
    Ok(unites as i64)
}

fn phrase_montant(r: RefusMontant, libelle: &str) -> String {
    match r {
        RefusMontant::PasUnNombre => format!("{libelle} doit être un nombre, par exemple 1500 ou 12,50."),
        RefusMontant::Negatif => format!("{libelle} ne peut pas être négatif."),
        RefusMontant::TropFin => format!("{libelle} est plus fin que la plus petite unité de la monnaie : il n'est jamais arrondi."),
        RefusMontant::TropGrand => format!("{libelle} dépasse le plus grand montant permis."),
        RefusMontant::Pourcentage => format!("{libelle} se saisit en montant, jamais en pourcentage."),
    }
}

/// Un brouillon tel que l'écran l'envoie (textes bruts) : il ne se construit que valide.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieBrouillon {
    pub client: Option<String>,
    pub lignes: Vec<SaisieLigne>,
    pub validite: Option<String>,
    pub notes: Option<String>,
    pub conditions: Option<String>,
    /// Story 4.11 : exclusions et dispenses déclarées pour ce document.
    pub exclusions: Vec<Exclusion>,
}

/// Une ligne **valide** : désignation sur une ligne, quantité exacte strictement positive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDevis {
    designation: String,
    quantite: QuantiteExacte,
    unite: Option<String>,
    prix: Option<MontantDeLigne>,
    remise: Option<MontantDeLigne>,
    traitement: Option<String>,
    operation: Option<String>,
}

impl LigneDevis {
    pub fn designation(&self) -> &str {
        &self.designation
    }
    pub fn quantite(&self) -> QuantiteExacte {
        self.quantite
    }
    pub fn unite(&self) -> Option<&str> {
        self.unite.as_deref()
    }
    /// Relit une ligne gardée en base, sans revalider les longueurs (« Pourquoi réversible »).
    pub fn relue(designation: String, quantite: QuantiteExacte, unite: Option<String>) -> Self {
        Self { designation, quantite, unite, prix: None, remise: None, traitement: None, operation: None }
    }
    /// Story 4.4 : le prix et la remise relus avec la ligne.
    pub fn avec_prix(mut self, prix: Option<MontantDeLigne>, remise: Option<MontantDeLigne>) -> Self {
        self.prix = prix;
        self.remise = remise;
        self
    }
    /// Prix unitaire hors taxe ; `None` : « non renseigné » (jamais zéro).
    pub fn prix(&self) -> Option<&MontantDeLigne> {
        self.prix.as_ref()
    }
    pub fn remise(&self) -> Option<&MontantDeLigne> {
        self.remise.as_ref()
    }
    /// Story 4.5 : traitement et nature relus avec la ligne.
    pub fn avec_traitement(mut self, traitement: Option<String>, operation: Option<String>) -> Self {
        self.traitement = traitement;
        self.operation = operation;
        self
    }
    /// Clé du traitement de taxe (P4) ; `None` : « non renseigné ».
    pub fn traitement(&self) -> Option<&str> {
        self.traitement.as_deref()
    }
    /// Clé de la nature de l'opération (P9), si le profil en demande une.
    pub fn operation(&self) -> Option<&str> {
        self.operation.as_deref()
    }
}

/// Un brouillon de devis **valide**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrouillonDeDevis {
    client: Option<String>,
    lignes: Vec<LigneDevis>,
    validite: Option<DateCalendaire>,
    notes: Option<String>,
    conditions: Option<String>,
    exclusions: Vec<Exclusion>,
}

fn phrase(e: &ErreurCommun, libelle: &str) -> String {
    match e {
        ErreurCommun::TexteObligatoire { .. } => format!("{libelle} est obligatoire."),
        ErreurCommun::TexteTropLong { max, .. } => format!("{libelle} ne peut dépasser {max} caractères."),
        _ => format!("{libelle} tient sur une seule ligne."),
    }
}

fn texte(regles: &mut Vec<String>, prefixe: &str, libelle: &'static str, valeur: &str, regle: RegleTexte) -> Option<String> {
    match TexteBorne::construire(libelle, valeur, regle) {
        Ok(t) => Some(t.as_str().to_string()),
        Err(e) => {
            regles.push(format!("{prefixe}{}", phrase(&e, libelle)));
            None
        }
    }
}

fn facultatif(regles: &mut Vec<String>, prefixe: &str, libelle: &'static str, valeur: &Option<String>, max: usize, une_ligne: bool) -> Option<String> {
    let v = valeur.as_deref().unwrap_or("");
    if v.trim().is_empty() {
        return None;
    }
    texte(regles, prefixe, libelle, v, RegleTexte { max, obligatoire: false, une_ligne })
}

/// La phrase d'une quantité refusée.
fn phrase_quantite(e: &ErreurCommun) -> &'static str {
    match e {
        ErreurCommun::QuantiteNulle => "la quantité doit être plus grande que zéro.",
        ErreurCommun::QuantiteNegative => "la quantité ne peut pas être négative.",
        ErreurCommun::QuantiteHorsBornes => "la quantité a au plus 9 chiffres avant la virgule et 6 après.",
        _ => "la quantité doit être un nombre, par exemple 2 ou 2,5.",
    }
}

impl BrouillonDeDevis {
    /// Construit le brouillon depuis une saisie ; toutes les règles non tenues sont listées. Aucune
    /// ligne est permis (un brouillon se complète en plusieurs fois). Sans monnaie du compte : un
    /// prix ou une remise sont refusés (le pays n'est pas choisi).
    pub fn new(s: &SaisieBrouillon) -> Result<Self, Vec<String>> {
        Self::selon(s, None)
    }

    /// Story 4.4 : la saisie, ses prix lus dans la monnaie du compte (celle de son profil).
    pub fn dans(s: &SaisieBrouillon, monnaie: Option<&MonnaieDuCompte>) -> Result<Self, Vec<String>> {
        Self::selon(s, monnaie.cloned().map(RegleDeSaisie::monnaie_seule).as_ref())
    }

    /// Stories 4.4 et 4.5 : la saisie, selon la règle du compte (monnaie, traitements, natures).
    pub fn selon(s: &SaisieBrouillon, regle: Option<&RegleDeSaisie>) -> Result<Self, Vec<String>> {
        let monnaie = regle.map(|r| &r.monnaie);
        let mut regles = Vec::new();
        let client = match s.client.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(c) => match IdentifiantDeCreation::analyser(c) {
                Some(id) => Some(id.as_str().to_string()),
                None => {
                    regles.push(MESSAGE_CLIENT.into());
                    None
                }
            },
        };
        let mut lignes = Vec::with_capacity(s.lignes.len());
        for (rang, l) in s.lignes.iter().enumerate() {
            let prefixe = format!("Ligne {} : ", rang + 1);
            let designation = texte(&mut regles, &prefixe, "la désignation", &l.designation, RegleTexte { max: DESIGNATION_MAX, obligatoire: true, une_ligne: true });
            let quantite = match QuantiteExacte::analyser(&l.quantite) {
                Ok(q) => Some(q),
                Err(e) => {
                    regles.push(format!("{prefixe}{}", phrase_quantite(&e)));
                    None
                }
            };
            let unite = facultatif(&mut regles, &prefixe, "l'unité", &l.unite, UNITE_MAX, true);
            let mut montant = |m: &Option<SaisieMontant>, libelle: &str| -> Option<Option<MontantDeLigne>> {
                let Some(m) = m else { return Some(None) };
                let Some(monnaie) = monnaie else {
                    if !regles.iter().any(|r| r == MESSAGE_MONNAIE_DU_PAYS) {
                        regles.push(MESSAGE_MONNAIE_DU_PAYS.into());
                    }
                    return None;
                };
                if m.monnaie != monnaie.code {
                    regles.push(format!("{prefixe}{libelle} n'est pas dans la monnaie de votre pays."));
                    return None;
                }
                match analyser_montant(&m.montant, monnaie.decimales) {
                    Ok(u) => Some(Some(MontantDeLigne { unites: u, monnaie: monnaie.code.clone() })),
                    Err(r) => {
                        regles.push(format!("{prefixe}{}", phrase_montant(r, libelle)));
                        None
                    }
                }
            };
            let prix = montant(&l.prix_unitaire, "le prix");
            let remise = montant(&l.remise, "la remise");
            if let (Some(Some(p)), Some(Some(r)), Some(q)) = (&prix, &remise, &quantite) {
                // La remise est au plus le brut de la ligne (prix × quantité, exact).
                let brut = p.unites as i128 * q.mantisse() as i128;
                if r.unites as i128 * 10i128.pow(q.echelle() as u32) > brut {
                    regles.push(format!("{prefixe}la remise dépasse le montant brut de la ligne."));
                }
            }
            if let (Some(None), Some(Some(_))) = (&prix, &remise) {
                regles.push(format!("{prefixe}une remise s'applique à un prix : saisissez d'abord le prix."));
            }
            // Story 4.5 : traitement et nature, des clés offertes par la règle du compte.
            let saisi = |v: &Option<String>| v.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(str::to_string);
            let mut traitement = saisi(&l.traitement);
            match (regle.and_then(|r| r.impose.as_ref()), &traitement) {
                (Some(_), Some(_)) => regles.push(format!("{prefixe}{MESSAGE_TRAITEMENT_IMPOSE}")),
                (Some(impose), None) => traitement = Some(impose.clone()),
                (None, Some(t)) if !regle.is_some_and(|r| r.traitements.contains(t)) => regles.push(format!("{prefixe}{MESSAGE_TRAITEMENT}")),
                _ => {}
            }
            let operation = saisi(&l.operation);
            if operation.as_ref().is_some_and(|o| !regle.is_some_and(|r| r.natures.contains(o))) {
                regles.push(format!("{prefixe}{MESSAGE_NATURE}"));
            }
            if let (Some(designation), Some(quantite), Some(prix), Some(remise)) = (designation, quantite, prix, remise) {
                lignes.push(LigneDevis { designation, quantite, unite, prix, remise, traitement, operation });
            }
        }
        let validite = match s.validite.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(d) => match DateCalendaire::analyser(d) {
                Ok(d) => Some(d),
                Err(_) => {
                    regles.push(MESSAGE_VALIDITE.into());
                    None
                }
            },
        };
        let notes = facultatif(&mut regles, "", "Les notes", &s.notes, NOTES_MAX, false);
        let conditions = facultatif(&mut regles, "", "Les conditions", &s.conditions, NOTES_MAX, false);
        // Story 4.11 : une exclusion déclarée est l'une de celles que le profil permet, une fois, avec
        // son motif ; le service ne la vérifie pas.
        let mut exclusions: Vec<Exclusion> = Vec::new();
        for e in &s.exclusions {
            let permise = regle.is_some_and(|r| r.exclusions.iter().any(|(p, k)| *p == e.prelevement && *k == e.sorte));
            let deja = exclusions.iter().any(|x| x.prelevement == e.prelevement && x.sorte == e.sorte);
            if !permise || deja {
                if !regles.iter().any(|r| r == MESSAGE_EXCLUSION) {
                    regles.push(MESSAGE_EXCLUSION.into());
                }
                continue;
            }
            match TexteBorne::construire("motif", &e.motif, RegleTexte { max: MOTIF_MAX, obligatoire: true, une_ligne: false }) {
                Ok(m) => exclusions.push(Exclusion { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: m.as_str().into() }),
                Err(_) => regles.push(MESSAGE_MOTIF.into()),
            }
        }
        if regles.is_empty() {
            Ok(Self { client, lignes, validite, notes, conditions, exclusions })
        } else {
            Err(regles)
        }
    }

    /// Relit un brouillon gardé en base, sans revalider (« Pourquoi réversible »).
    pub fn relu(client: Option<String>, lignes: Vec<LigneDevis>, validite: Option<DateCalendaire>, notes: Option<String>, conditions: Option<String>) -> Self {
        Self { client, lignes, validite, notes, conditions, exclusions: Vec::new() }
    }
    /// Story 4.11 : les exclusions relues avec le brouillon.
    pub fn avec_exclusions(mut self, exclusions: Vec<Exclusion>) -> Self {
        self.exclusions = exclusions;
        self
    }
    /// Les exclusions et dispenses déclarées pour ce document, avec leur motif.
    pub fn exclusions(&self) -> &[Exclusion] {
        &self.exclusions
    }

    /// Le client choisi (identifiant de sa fiche), ou aucun : « à rattacher » (O1, O10).
    pub fn client(&self) -> Option<&str> {
        self.client.as_deref()
    }
    pub fn a_rattacher(&self) -> bool {
        self.client.is_none()
    }
    pub fn lignes(&self) -> &[LigneDevis] {
        &self.lignes
    }
    pub fn validite(&self) -> Option<DateCalendaire> {
        self.validite
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn conditions(&self) -> Option<&str> {
        self.conditions.as_deref()
    }
}

/// Le client d'un brouillon tel qu'il est **aujourd'hui** (sa fiche à jour, lue avec le brouillon).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientDuBrouillon {
    pub id: String,
    pub nom: String,
}

/// Un brouillon en ligne : son identifiant, son contenu et sa version, la fiche de son client à
/// jour, et ses horodatages (posés par le service).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrouillonEnLigne {
    pub id: String,
    pub brouillon: Versionnee<BrouillonDeDevis>,
    pub client: Option<ClientDuBrouillon>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Lectures des brouillons, **vues du seul compte donné**.
pub trait LecturesDevis {
    /// Tous les brouillons du compte, le plus récemment créé d'abord (ordre stable).
    async fn lister(&self, compte: &str) -> Result<Vec<BrouillonEnLigne>, RepoError>;
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError>;
}

/// Issue d'une suppression conditionnelle (story 4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Suppression {
    /// La version en ligne était celle annoncée : le brouillon et ses lignes sont supprimés.
    Supprime,
    /// La version en ligne a changé : rien n'est supprimé ; voici la version en ligne.
    Perimee(Versionnee<BrouillonDeDevis>),
    /// Aucun brouillon sous cet identifiant pour ce compte.
    Absent,
}

/// Supprimer un brouillon depuis une version connue (story 4.2), atomiquement.
pub trait SuppressionDevis {
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Suppression, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(d: &str, q: &str) -> SaisieLigne {
        SaisieLigne { designation: d.into(), quantite: q.into(), ..Default::default() }
    }
    const CLIENT: &str = "0190F3A2-7B1C-7D4E-8F00-0123456789AB";

    fn m(montant: &str, monnaie: &str) -> Option<SaisieMontant> {
        Some(SaisieMontant { montant: montant.into(), monnaie: monnaie.into() })
    }
    /// Deux monnaies d'essai, fictives (FIS1) : sans décimale, et à deux décimales.
    fn sans_decimale() -> MonnaieDuCompte {
        MonnaieDuCompte { code: "AAA".into(), decimales: 0 }
    }
    fn deux_decimales() -> MonnaieDuCompte {
        MonnaieDuCompte { code: "BBB".into(), decimales: 2 }
    }
    fn avec_prix(prix: &str, remise: Option<&str>, q: &str, monnaie: &MonnaieDuCompte) -> Result<BrouillonDeDevis, Vec<String>> {
        let l = SaisieLigne { prix_unitaire: m(prix, &monnaie.code), remise: remise.and_then(|r| m(r, &monnaie.code)), ..ligne("Pose", q) };
        BrouillonDeDevis::dans(&SaisieBrouillon { lignes: vec![l], ..Default::default() }, Some(monnaie))
    }

    #[test] // 4.4 @happy — prix et remise en montant, sans décimale et à deux décimales : entiers d'unités mineures
    fn prix_happy() {
        let b = avec_prix("1 500", Some("200"), "2", &sans_decimale()).unwrap();
        assert_eq!((b.lignes()[0].prix().unwrap().unites(), b.lignes()[0].remise().unwrap().unites()), (1500, 200));
        let b = avec_prix("12,50", Some("1.05"), "1", &deux_decimales()).unwrap();
        assert_eq!((b.lignes()[0].prix().unwrap().unites(), b.lignes()[0].prix().unwrap().monnaie()), (1250, "BBB"));
        assert_eq!(b.lignes()[0].remise().unwrap().unites(), 105);
        let b = BrouillonDeDevis::dans(&SaisieBrouillon { lignes: vec![ligne("Sans prix", "1")], ..Default::default() }, Some(&sans_decimale())).unwrap();
        assert!(b.lignes()[0].prix().is_none(), "non renseigné, jamais zéro");
    }

    #[test] // 4.4 @negative — négatif, pas un nombre, trop fin, remise au-delà du brut, en pourcentage,
            // au-delà de la borne, autre monnaie, sans pays
    fn prix_negative() {
        let un = |r: Result<BrouillonDeDevis, Vec<String>>| r.unwrap_err().remove(0);
        assert!(un(avec_prix("-5", None, "1", &sans_decimale())).contains("négatif"));
        assert!(un(avec_prix("douze", None, "1", &sans_decimale())).contains("un nombre"));
        assert!(un(avec_prix("12,5", None, "1", &sans_decimale())).contains("jamais arrondi"));
        assert!(un(avec_prix("12,505", None, "1", &deux_decimales())).contains("jamais arrondi"));
        assert!(un(avec_prix("100", Some("201"), "2", &sans_decimale())).contains("dépasse le montant brut"));
        assert!(un(avec_prix("100", Some("10 %"), "1", &sans_decimale())).contains("jamais en pourcentage"));
        assert!(un(avec_prix("1000000000000000", None, "1", &sans_decimale())).contains("plus grand montant"));
        let autre = SaisieLigne { prix_unitaire: m("10", "CCC"), ..ligne("Pose", "1") };
        assert!(un(BrouillonDeDevis::dans(&SaisieBrouillon { lignes: vec![autre.clone()], ..Default::default() }, Some(&sans_decimale()))).contains("monnaie de votre pays"));
        assert_eq!(un(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![autre], ..Default::default() })), MESSAGE_MONNAIE_DU_PAYS);
        let sans_prix = SaisieLigne { remise: m("1", "AAA"), ..ligne("Pose", "1") };
        assert!(un(BrouillonDeDevis::dans(&SaisieBrouillon { lignes: vec![sans_prix], ..Default::default() }, Some(&sans_decimale()))).contains("saisissez d'abord le prix"));
    }

    #[test] // 4.4 @edge — prix nul (distinct de non renseigné) ; à la borne ; remise égale au brut ;
            // quantité à virgule et prix entier ; zéros de la fraction
    fn prix_edge() {
        assert_eq!(avec_prix("0", None, "1", &sans_decimale()).unwrap().lignes()[0].prix().unwrap().unites(), 0);
        assert_eq!(avec_prix("999 999 999 999 999", None, "1", &sans_decimale()).unwrap().lignes()[0].prix().unwrap().unites(), MONTANT_MAX);
        assert!(avec_prix("100", Some("250"), "2,5", &sans_decimale()).is_ok(), "remise égale au brut");
        assert!(avec_prix("100", Some("251"), "2,5", &sans_decimale()).is_err());
        assert_eq!(avec_prix("12,500", None, "1", &deux_decimales()).unwrap().lignes()[0].prix().unwrap().unites(), 1250);
        assert_eq!(analyser_montant("7", 2), Ok(700));
        assert_eq!(analyser_montant("7,", 2), Err(RefusMontant::PasUnNombre));
    }

    #[test] // 4.4 @security — valeur démesurée refusée sans dépassement ; aucun flottant : entiers seulement
    fn prix_security() {
        assert_eq!(analyser_montant(&"9".repeat(400), 0), Err(RefusMontant::TropGrand));
        assert_eq!(analyser_montant("1e9", 0), Err(RefusMontant::PasUnNombre));
        assert_eq!(analyser_montant("NaN", 2), Err(RefusMontant::PasUnNombre));
        assert_eq!(analyser_montant("0x10", 0), Err(RefusMontant::PasUnNombre));
        assert_eq!(analyser_montant("1,2,3", 2), Err(RefusMontant::PasUnNombre));
    }

    fn regle(traitements: &[&str], impose: Option<&str>, natures: &[&str]) -> RegleDeSaisie {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect();
        RegleDeSaisie { monnaie: sans_decimale(), traitements: v(traitements), impose: impose.map(str::to_string), natures: v(natures), exclusions: Vec::new() }
    }
    fn traitee(t: Option<&str>, o: Option<&str>, r: &RegleDeSaisie) -> Result<BrouillonDeDevis, Vec<String>> {
        let l = SaisieLigne { traitement: t.map(str::to_string), operation: o.map(str::to_string), ..ligne("Pose", "1") };
        BrouillonDeDevis::selon(&SaisieBrouillon { lignes: vec![l], ..Default::default() }, Some(r))
    }

    #[test] // 4.11 @happy @negative @edge @security — une exclusion permise, gardée avec son motif ; non
            // permise, en double, sans motif : refusée ; texte piégé dans le motif : un texte
    fn exclusions() {
        let mut r = regle(&[], None, &[]);
        r.exclusions = vec![("prelevement_a".into(), "exclusion".into())];
        let e = |p: &str, k: &str, m: &str| Exclusion { prelevement: p.into(), sorte: k.into(), motif: m.into() };
        let s = |v: Vec<Exclusion>| SaisieBrouillon { exclusions: v, ..Default::default() };
        let b = BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "exclusion", " Attestation présentée ")]), Some(&r)).unwrap();
        assert_eq!(b.exclusions()[0].motif, "Attestation présentée");
        assert_eq!(BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "dispense", "x")]), Some(&r)).unwrap_err(), vec![MESSAGE_EXCLUSION.to_string()]);
        assert_eq!(BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "exclusion", "x"), e("prelevement_a", "exclusion", "y")]), Some(&r)).unwrap_err(), vec![MESSAGE_EXCLUSION.to_string()]);
        assert_eq!(BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "exclusion", "  ")]), Some(&r)).unwrap_err(), vec![MESSAGE_MOTIF.to_string()]);
        assert!(BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "exclusion", &"x".repeat(MOTIF_MAX + 1))]), Some(&r)).is_err());
        assert!(BrouillonDeDevis::new(&s(vec![e("prelevement_a", "exclusion", "x")])).is_err(), "sans règle : rien n'est permis");
        assert_eq!(BrouillonDeDevis::selon(&s(vec![e("prelevement_a", "exclusion", "<script>")]), Some(&r)).unwrap().exclusions()[0].motif, "<script>");
    }

    #[test] // 4.5 @happy @edge — un traitement offert, une nature prévue ; sans traitement : non renseigné ;
            // régime à traitement imposé : la ligne le reçoit
    fn traitement_happy() {
        let r = regle(&["t_a", "t_b"], None, &["nature_a"]);
        let b = traitee(Some("t_b"), Some("nature_a"), &r).unwrap();
        assert_eq!((b.lignes()[0].traitement(), b.lignes()[0].operation()), (Some("t_b"), Some("nature_a")));
        assert_eq!(traitee(None, None, &r).unwrap().lignes()[0].traitement(), None);
        assert_eq!(traitee(None, None, &regle(&[], Some("t_impose"), &[])).unwrap().lignes()[0].traitement(), Some("t_impose"));
    }

    #[test] // 4.5 @negative @security — traitement hors de la liste ; envoyé à un régime imposé (G8) ; nature
            // inconnue, ou demandée quand le profil n'en prévoit aucune ; sans règle (pays non choisi)
    fn traitement_negative() {
        let un = |x: Result<BrouillonDeDevis, Vec<String>>| x.unwrap_err().remove(0);
        assert!(un(traitee(Some("t_c"), None, &regle(&["t_a"], None, &[]))).ends_with(MESSAGE_TRAITEMENT));
        assert!(un(traitee(Some("t_impose"), None, &regle(&[], Some("t_impose"), &[]))).ends_with(MESSAGE_TRAITEMENT_IMPOSE));
        assert!(un(traitee(None, Some("autre"), &regle(&["t_a"], None, &["nature_a"]))).ends_with(MESSAGE_NATURE));
        assert!(un(traitee(None, Some("nature_a"), &regle(&["t_a"], None, &[]))).ends_with(MESSAGE_NATURE));
        let l = SaisieLigne { traitement: Some("t_a".into()), ..ligne("Pose", "1") };
        assert!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![l], ..Default::default() }).unwrap_err()[0].ends_with(MESSAGE_TRAITEMENT));
    }

    #[test] // @happy — brouillon avec client, lignes dans l'ordre, validité, notes, conditions ; sans client : à rattacher
    fn happy_brouillons() {
        let s = SaisieBrouillon {
            client: Some(CLIENT.into()),
            lignes: vec![SaisieLigne { unite: Some(" jour ".into()), ..ligne(" Pose de carrelage ", "3") }, ligne("Fourniture", "12,5")],
            validite: Some("2026-12-31".into()),
            notes: Some("Accès par la cour.".into()),
            conditions: Some("Acompte à la commande.".into()),
            exclusions: Vec::new(),
        };
        let b = BrouillonDeDevis::new(&s).unwrap();
        assert_eq!(b.client(), Some("0190f3a2-7b1c-7d4e-8f00-0123456789ab"), "identifiant normalisé");
        assert_eq!(b.lignes().iter().map(LigneDevis::designation).collect::<Vec<_>>(), ["Pose de carrelage", "Fourniture"]);
        assert_eq!((b.lignes()[0].unite(), b.lignes()[1].quantite().to_string().as_str()), (Some("jour"), "12.5"));
        assert_eq!(b.validite().unwrap().to_string(), "2026-12-31");
        assert!(!b.a_rattacher());
        let sans = BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("Conseil", "1")], ..Default::default() }).unwrap();
        assert!(sans.a_rattacher() && sans.client().is_none());
    }

    #[test] // @negative — quantité nulle, négative, qui n'est pas un nombre ; désignation vide ; validité
            // mal formée ; client mal formé : toutes les règles listées, la ligne nommée par son rang
    fn negative_refus() {
        let s = SaisieBrouillon {
            client: Some("pas-un-identifiant".into()),
            lignes: vec![ligne("A", "0"), ligne("B", "-2"), ligne("C", "deux"), ligne("   ", "1")],
            validite: Some("2026-02-30".into()),
            ..Default::default()
        };
        let r = BrouillonDeDevis::new(&s).unwrap_err();
        assert_eq!(
            r,
            vec![
                MESSAGE_CLIENT.to_string(),
                "Ligne 1 : la quantité doit être plus grande que zéro.".into(),
                "Ligne 2 : la quantité ne peut pas être négative.".into(),
                "Ligne 3 : la quantité doit être un nombre, par exemple 2 ou 2,5.".into(),
                "Ligne 4 : la désignation est obligatoire.".into(),
                MESSAGE_VALIDITE.to_string(),
            ]
        );
        assert!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("A", "")], ..Default::default() }).is_err(), "quantité vide");
        assert!(BrouillonDeDevis::new(&SaisieBrouillon { validite: Some("31/12/2026".into()), ..Default::default() }).is_err());
    }

    #[test] // @edge — aucune ligne ; cinquante lignes ; quantité à virgule relue chiffre pour chiffre ;
            // plus petite quantité permise ; bornes exactes des textes ; quantité hors bornes
    fn edge_bornes() {
        assert!(BrouillonDeDevis::new(&SaisieBrouillon::default()).unwrap().lignes().is_empty());
        let cinquante: Vec<SaisieLigne> = (1..=50).map(|n| ligne(&format!("Article {n}"), &n.to_string())).collect();
        assert_eq!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: cinquante, ..Default::default() }).unwrap().lignes().len(), 50);
        let b = BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("A", "2,500"), ligne("B", "0.000001")], ..Default::default() }).unwrap();
        assert_eq!(b.lignes()[0].quantite().to_string(), "2.500", "relue chiffre pour chiffre, zéros compris");
        assert_eq!(b.lignes()[1].quantite().to_string(), "0.000001");
        assert!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("A", "0.0000001")], ..Default::default() }).is_err());
        assert!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("A", "1234567890")], ..Default::default() }).is_err());
        let au_bord = SaisieBrouillon {
            lignes: vec![SaisieLigne { unite: Some("u".repeat(UNITE_MAX)), ..ligne(&"é".repeat(DESIGNATION_MAX), "1") }],
            notes: Some("n".repeat(NOTES_MAX)),
            conditions: Some("c\n".repeat(NOTES_MAX / 2)),
            ..Default::default()
        };
        assert!(BrouillonDeDevis::new(&au_bord).is_ok());
        let au_dela = SaisieBrouillon {
            lignes: vec![SaisieLigne { unite: Some("u".repeat(UNITE_MAX + 1)), ..ligne(&"é".repeat(DESIGNATION_MAX + 1), "1") }],
            notes: Some("n".repeat(NOTES_MAX + 1)),
            conditions: Some("c".repeat(NOTES_MAX + 1)),
            ..Default::default()
        };
        assert_eq!(BrouillonDeDevis::new(&au_dela).unwrap_err().len(), 4, "jamais de troncature");
        let deux_lignes = SaisieBrouillon { lignes: vec![ligne("Pose\nde carrelage", "1")], ..Default::default() };
        assert_eq!(BrouillonDeDevis::new(&deux_lignes).unwrap_err(), vec!["Ligne 1 : la désignation tient sur une seule ligne.".to_string()]);
        let vide = SaisieBrouillon { client: Some("  ".into()), validite: Some(String::new()), notes: Some("  ".into()), ..Default::default() };
        let b = BrouillonDeDevis::new(&vide).unwrap();
        assert_eq!((b.client(), b.validite(), b.notes()), (None, None, None), "champs vides : absents");
    }

    #[test] // @security — texte piégé gardé tel quel, jamais interprété ; une quantité nulle ne passe
            // jamais, quel que soit son écriture ; aucun champ de référence, de montant ou d'instantané
    fn security_texte_piege_et_quantite() {
        let piege = "<script>alert(1)</script>";
        let b = BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne(piege, "1")], notes: Some(piege.into()), ..Default::default() }).unwrap();
        assert_eq!((b.lignes()[0].designation(), b.notes()), (piege, Some(piege)));
        for zero in ["0", "0,0", "0.000000", "-0", " 0 "] {
            assert!(BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![ligne("A", zero)], ..Default::default() }).is_err(), "{zero}");
        }
    }
}
