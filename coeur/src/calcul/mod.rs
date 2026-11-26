//! La chaîne de calcul du socle (S0.16 ; ADR-016, point 4), en **neuf étapes**, exécutée par le
//! service seul, sur les valeurs du profil résolues à la date du calcul :
//!
//! 1. brut de ligne = prix unitaire × quantité (exact) ;
//! 2. net de ligne = brut − remise, **arrondi une fois** au niveau et à l'unité du profil (P2) ;
//! 3. total hors taxe = somme des nets ;
//! 4. par traitement de taxe : base = somme des nets concernés ; taxe = base × taux, **arrondie une
//!    fois** selon le mode (P2) ;
//! 5. total toutes taxes ;
//! 6. prélèvements « ajouté au dû », chacun sur son assiette, arrondi une fois ; un prélèvement
//!    qu'une exclusion ou une dispense déclarée pour le document vise n'est pas calculé (S4V1-E22) ;
//! 7. total dû ;
//! 8. retenues « retenu par le client » dont la condition est remplie : **net à payer attendu**,
//!    champ distinct, **absent** quand aucune retenue ne s'applique ;
//! 9. arrondi du net à payer en espèces : champ distinct, tracé, à zéro tant que le profil n'en
//!    déclare pas.
//!
//! Les droits sur l'encaissement (troisième nature de P9) n'y entrent pas : ils naissent d'un
//! paiement. Une valeur « non renseignée » n'est pas calculée (G7) ; seul un élément d'arrondi
//! prend alors le **défaut du socle**, tracé comme tel. **Aucune valeur de pays n'est écrite
//! ici** : tout se lit du profil (FIS1, contrôle par le comportement : la suite commune).
use crate::commun::arithmetique::{diviser_arrondi, puissance_de_dix};
use crate::commun::{DateCalendaire, ErreurCommun, ModeArrondi, Monnaie, Montant, QuantiteExacte, Taux};
use crate::profil::{Brut, EtatPrelevement, Profil, Resolution};
use std::fmt;

#[cfg(test)]
mod tests;

/// Défaut du socle pour l'arrondi (06 § 2 et § 16, Peppol § 9) : ce n'est la règle d'aucun pays.
pub const DEFAUT_NIVEAU: &str = "ligne";
pub const DEFAUT_UNITE: &str = "unite_mineure";
pub const DEFAUT_BASE_TAXE: &str = "total_du_traitement";
pub const DEFAUT_MODE: &str = "au_plus_proche_demie_loin_de_zero";

/// Une ligne telle que le professionnel l'a saisie : **aucun montant calculé n'y entre**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneSaisie {
    pub prix_unitaire: Montant,
    pub quantite: QuantiteExacte,
    pub remise: Option<Montant>,
    /// Clé d'un traitement de taxe du profil (P4).
    pub traitement: String,
    /// Nature de l'opération, quand un prélèvement en dépend (clé lue du profil, P9).
    pub operation: Option<String>,
}

/// Ce qui, hors des lignes, décide des valeurs : régime et déclarations de l'émetteur, qualités et
/// identifiants présents du client, date (celle de l'émission, ou du jour pour un brouillon).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parties {
    pub regime: String,
    pub declarations_emetteur: Vec<String>,
    pub qualites_client: Vec<String>,
    pub identifiants_client: Vec<String>,
    /// Exclusions et dispenses déclarées par l'émetteur pour ce document (P9 `exclusions`,
    /// `dispense` ; S4V1-E22) : chacune retire du calcul le prélèvement qu'elle vise, si le profil
    /// la permet à la date ; sinon la chaîne refuse. Déclarées, jamais vérifiées.
    pub exclusions: Vec<ExclusionDeclaree>,
}

/// Sorte d'une exclusion déclarée : une exclusion de l'opération, ou une dispense du client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SorteExclusion {
    Exclusion,
    Dispense,
}

impl SorteExclusion {
    /// Clé de la sorte hors du cœur (écran, base) : `exclusion` ou `dispense`.
    pub fn cle(self) -> &'static str {
        match self {
            Self::Exclusion => "exclusion",
            Self::Dispense => "dispense",
        }
    }
    /// Clé du profil (P9) qui permet de la déclarer.
    pub fn cle_du_profil(self) -> &'static str {
        match self {
            Self::Exclusion => "exclusions",
            Self::Dispense => "dispense",
        }
    }
    pub fn depuis_cle(cle: &str) -> Option<Self> {
        [Self::Exclusion, Self::Dispense].into_iter().find(|s| s.cle() == cle)
    }
}

/// Une exclusion ou une dispense déclarée pour un document : le prélèvement visé (clé du profil).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusionDeclaree {
    pub prelevement: String,
    pub sorte: SorteExclusion,
}

/// D'où vient un élément de la règle d'arrondi : du profil, ou du défaut du socle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    Profil,
    DefautDuSocle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementArrondi {
    pub element: &'static str,
    pub valeur: String,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxeParTraitement {
    pub traitement: String,
    pub base: Montant,
    /// `None` : traitement sans taux (exonéré) ou taux non renseigné (alors `taxe` aussi).
    pub taux: Option<Taux>,
    pub taxe: Option<Montant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prelevement {
    pub id: String,
    pub libelle: String,
    pub assiette: Montant,
    pub taux: Option<Taux>,
    pub montant: Montant,
}

/// Le résultat de la chaîne. Il ne se construit que par [`calculer`] : ses champs sont privés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calcul {
    monnaie: Monnaie,
    nets: Vec<Montant>,
    total_hors_taxe: Montant,
    taxes: Vec<TaxeParTraitement>,
    total_toutes_taxes: Option<Montant>,
    ajoutes_au_du: Vec<Prelevement>,
    total_du: Option<Montant>,
    retenues: Vec<Prelevement>,
    net_a_payer: Option<Montant>,
    arrondi_especes: Montant,
    arrondi: Vec<ElementArrondi>,
    non_calcule: Vec<String>,
}

impl Calcul {
    pub fn monnaie(&self) -> &Monnaie {
        &self.monnaie
    }
    pub fn nets(&self) -> &[Montant] {
        &self.nets
    }
    pub fn total_hors_taxe(&self) -> &Montant {
        &self.total_hors_taxe
    }
    /// Une entrée par traitement employé ; **vide** pour un régime qui ne facture pas la taxe.
    pub fn taxes(&self) -> &[TaxeParTraitement] {
        &self.taxes
    }
    pub fn total_toutes_taxes(&self) -> Option<&Montant> {
        self.total_toutes_taxes.as_ref()
    }
    pub fn ajoutes_au_du(&self) -> &[Prelevement] {
        &self.ajoutes_au_du
    }
    pub fn total_du(&self) -> Option<&Montant> {
        self.total_du.as_ref()
    }
    pub fn retenues(&self) -> &[Prelevement] {
        &self.retenues
    }
    /// Absent quand aucune retenue ne s'applique : ce n'est **pas** le total dû.
    pub fn net_a_payer(&self) -> Option<&Montant> {
        self.net_a_payer.as_ref()
    }
    pub fn arrondi_especes(&self) -> &Montant {
        &self.arrondi_especes
    }
    /// Élément par élément, ce qui vient du profil et ce qui vient du défaut du socle.
    pub fn arrondi(&self) -> &[ElementArrondi] {
        &self.arrondi
    }
    /// Les étapes non calculées faute de valeur renseignée (G7), avec leur raison.
    pub fn non_calcule(&self) -> &[String] {
        &self.non_calcule
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurCalcul {
    Commun(ErreurCommun),
    /// Ce que le profil ne permet pas (traitement inconnu, régime inconnu, traitement non permis).
    Refus(String),
}

impl fmt::Display for ErreurCalcul {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Commun(e) => write!(f, "{e}"),
            Self::Refus(m) => f.write_str(m),
        }
    }
}
impl From<ErreurCommun> for ErreurCalcul {
    fn from(e: ErreurCommun) -> Self {
        Self::Commun(e)
    }
}

fn texte(v: &crate::profil::Valeur, champ: &str) -> Option<String> {
    v.contenu().champ(champ).and_then(Brut::texte).map(str::to_string)
}

/// Un élément de la règle d'arrondi (P2) : la valeur du profil s'il en porte une, sinon le défaut
/// du socle, nommé.
fn element(profil: &Profil, cle: &'static str, champ: &str, defaut: &str, date: DateCalendaire) -> ElementArrondi {
    match profil.resoudre("P2", cle, None, date) {
        Resolution::Renseignee(v) if v.origine() == crate::profil::Origine::Source => match texte(v, champ) {
            Some(valeur) => ElementArrondi { element: cle, valeur, provenance: Provenance::Profil },
            None => ElementArrondi { element: cle, valeur: defaut.into(), provenance: Provenance::DefautDuSocle },
        },
        _ => ElementArrondi { element: cle, valeur: defaut.into(), provenance: Provenance::DefautDuSocle },
    }
}

fn mode_de(nom: &str) -> Result<ModeArrondi, ErreurCalcul> {
    match nom {
        "au_plus_proche_demie_loin_de_zero" => Ok(ModeArrondi::AuPlusProcheDemieLoinDeZero),
        "troncature" => Ok(ModeArrondi::Troncature),
        autre => Err(ErreurCalcul::Refus(format!("P2 mode d'arrondi non pris en charge par le socle : « {autre} »"))),
    }
}

fn montant_de(unites: i128, monnaie: &Monnaie) -> Result<Montant, ErreurCalcul> {
    let u = i64::try_from(unites).map_err(|_| ErreurCommun::MontantHorsBornes)?;
    Ok(Montant::nouveau(u, monnaie.clone())?)
}

/// Joue la chaîne du socle. Les valeurs viennent du profil, résolues à `date`.
pub fn calculer(profil: &Profil, parties: &Parties, lignes: &[LigneSaisie], date: DateCalendaire) -> Result<Calcul, ErreurCalcul> {
    // S4V1-E22 : une exclusion déclarée n'est reçue que si le profil la permet, pour ce
    // prélèvement, à la date ; sinon la chaîne refuse (rien n'est retiré sur la seule foi de l'appelant).
    for e in &parties.exclusions {
        if !matches!(profil.resoudre("P9", e.sorte.cle_du_profil(), Some(&e.prelevement), date), Resolution::Renseignee(_)) {
            return Err(ErreurCalcul::Refus(format!(
                "P9 : {} du prélèvement « {} » déclarée, que le profil ne permet pas à cette date",
                e.sorte.cle(),
                e.prelevement
            )));
        }
    }
    let monnaie = profil.monnaie(date).map_err(|e| ErreurCalcul::Refus(e.to_string()))?;
    let mut non_calcule = Vec::new();

    // Règle d'arrondi : élément par élément, profil ou défaut du socle.
    let arrondi = vec![
        element(profil, "niveau", "niveau", DEFAUT_NIVEAU, date),
        element(profil, "unite", "unite", DEFAUT_UNITE, date),
        element(profil, "base_taxe", "base", DEFAUT_BASE_TAXE, date),
        element(profil, "mode", "mode", DEFAUT_MODE, date),
    ];
    if arrondi[0].valeur != "ligne" || arrondi[1].valeur != "unite_mineure" {
        return Err(ErreurCalcul::Refus(format!(
            "P2 niveau « {} » ou unité « {} » non pris en charge par le socle",
            arrondi[0].valeur, arrondi[1].valeur
        )));
    }
    let par_ligne = match arrondi[2].valeur.as_str() {
        "total_du_traitement" => false,
        "ligne" => true,
        autre => return Err(ErreurCalcul::Refus(format!("P2 base de la taxe non prise en charge : « {autre} »"))),
    };
    let mode = mode_de(&arrondi[3].valeur)?;

    // Régime (P3) : facture-t-il la taxe ? traitement imposé ?
    let regime = match profil.resoudre("P3", "regime", Some(&parties.regime), date) {
        Resolution::Renseignee(v) => v,
        Resolution::NonRenseignee(_) => return Err(ErreurCalcul::Refus(format!("P3 régime inconnu ou non renseigné : « {} »", parties.regime))),
    };
    let facture_taxe = regime.contenu().champ("facture_taxe").and_then(Brut::booleen).unwrap_or(false);
    let impose = match profil.resoudre("P3", "traitement_impose", Some(&parties.regime), date) {
        Resolution::Renseignee(v) => texte(v, "traitement"),
        Resolution::NonRenseignee(_) => None,
    };

    // Étapes 1 à 3 : nets de ligne, un seul arrondi chacun ; total hors taxe.
    let mut nets = Vec::with_capacity(lignes.len());
    for (i, l) in lignes.iter().enumerate() {
        for m in [Some(&l.prix_unitaire), l.remise.as_ref()].into_iter().flatten() {
            if m.monnaie() != &monnaie {
                return Err(ErreurCommun::MonnaiesDifferentes { gauche: monnaie.code().into(), droite: m.monnaie().code().into() }.into());
            }
        }
        let traitement = match profil.resoudre("P4", "traitement", Some(&l.traitement), date) {
            Resolution::Renseignee(v) => v,
            Resolution::NonRenseignee(_) => return Err(ErreurCalcul::Refus(format!("ligne {} : traitement de taxe inconnu ou non renseigné : « {} »", i + 1, l.traitement))),
        };
        if traitement.propose() == Some(false) {
            return Err(ErreurCalcul::Refus(format!("ligne {} : traitement déclaré, non proposé : « {} »", i + 1, l.traitement)));
        }
        if let Some(impose) = &impose {
            if &l.traitement != impose {
                return Err(ErreurCalcul::Refus(format!("ligne {} : le régime « {} » n'admet que le traitement « {impose} »", i + 1, parties.regime)));
            }
        }
        let traitement_facture = traitement.contenu().champ("facture_taxe").and_then(Brut::booleen).unwrap_or(false);
        if !facture_taxe && traitement_facture {
            return Err(ErreurCalcul::Refus(format!("ligne {} : le régime « {} » ne facture pas la taxe", i + 1, parties.regime)));
        }
        let echelle = puissance_de_dix(l.quantite.echelle());
        let brut = l.prix_unitaire.unites_mineures() as i128 * l.quantite.mantisse() as i128;
        let remise = l.remise.as_ref().map_or(0, |r| r.unites_mineures() as i128) * echelle;
        if remise < 0 || remise > brut.abs() {
            return Err(ErreurCalcul::Refus(format!("ligne {} : remise négative ou supérieure au brut", i + 1)));
        }
        let net = diviser_arrondi(brut - remise, echelle, mode).ok_or(ErreurCommun::MontantHorsBornes)?;
        nets.push(montant_de(net, &monnaie)?);
    }
    let total_hors_taxe = Montant::somme(&monnaie, &nets)?;

    // Étape 4 : par traitement, base et taxe (un seul arrondi) — rien pour un régime sans taxe.
    let mut taxes: Vec<TaxeParTraitement> = Vec::new();
    if facture_taxe {
        let mut ordre: Vec<&str> = Vec::new();
        for l in lignes {
            if !ordre.contains(&l.traitement.as_str()) {
                ordre.push(&l.traitement);
            }
        }
        for t in ordre {
            let concernes: Vec<(usize, &Montant)> = nets.iter().enumerate().filter(|(i, _)| lignes[*i].traitement == t).collect();
            let base = Montant::somme(&monnaie, &concernes.iter().map(|(_, m)| (*m).clone()).collect::<Vec<_>>())?;
            let Resolution::Renseignee(v) = profil.resoudre("P4", "traitement", Some(t), date) else { unreachable!("contrôlé à l'étape 2") };
            let exonere = v.contenu().champ("exonere").and_then(Brut::booleen).unwrap_or(false);
            let taux = profil.taux(t, date);
            let taxe = match (&taux, exonere) {
                (Some(taux), _) => Some(if par_ligne {
                    let parts: Result<Vec<Montant>, ErreurCommun> = concernes.iter().map(|(_, m)| m.multiplier_taux(taux, mode)).collect();
                    Montant::somme(&monnaie, &parts?)?
                } else {
                    base.multiplier_taux(taux, mode)?
                }),
                (None, true) => Some(Montant::zero(monnaie.clone())),
                (None, false) => {
                    non_calcule.push(format!("étape 4 : taux du traitement « {t} » non renseigné"));
                    None
                }
            };
            taxes.push(TaxeParTraitement { traitement: t.to_string(), base, taux, taxe });
        }
    }

    // Étape 5 : total toutes taxes (non calculé si une taxe ne l'est pas).
    let total_toutes_taxes = if taxes.iter().all(|t| t.taxe.is_some()) {
        let mut tout = vec![total_hors_taxe.clone()];
        tout.extend(taxes.iter().filter_map(|t| t.taxe.clone()));
        Some(Montant::somme(&monnaie, &tout)?)
    } else {
        non_calcule.push("étape 5 : total toutes taxes (une taxe n'est pas calculée)".into());
        None
    };

    // Étapes 6 à 8 : prélèvements actifs du profil, à la date.
    let mut ajoutes_au_du = Vec::new();
    let mut retenues = Vec::new();
    // G7 jusqu'au bout : un prélèvement dû mais non calculable laisse non calculés le total dû et
    // le net à payer (étapes 7 et 8), au lieu de les rendre sans lui.
    let mut prelevement_manquant = false;
    let taxe_totale = Montant::somme(&monnaie, &taxes.iter().filter_map(|t| t.taxe.clone()).collect::<Vec<_>>())?;
    for id in profil.ids("P9", "prelevement") {
        let Resolution::Renseignee(v) = profil.resoudre("P9", "prelevement", Some(id), date) else { continue };
        if v.etat() != Some(EtatPrelevement::Actif) {
            continue; // déclaré, inactif : aucun effet
        }
        let c = v.contenu();
        let nature = c.champ("nature").and_then(Brut::texte).unwrap_or("");
        if !matches!(nature, "ajoute_au_du" | "retenu_par_le_client") {
            continue; // droit sur l'encaissement : naît d'un paiement, hors de la chaîne
        }
        if !condition_remplie(c, parties) {
            continue;
        }
        // Exclu ou dispensé pour ce document (S4V1-E22) : retiré avant l'assiette, si bien qu'un
        // document qui mêle des opérations ne rend pas, pour lui, le total dû non calculé.
        if parties.exclusions.iter().any(|e| e.prelevement == id) {
            continue;
        }
        let libelle = c.champ("libelle").and_then(Brut::texte).unwrap_or(id).to_string();
        // Opérations visées : toutes les lignes doivent en être, sinon l'assiette n'est pas établie.
        if let Some(ops) = c.champ("operations").and_then(Brut::liste) {
            let visees: Vec<&str> = ops.iter().filter_map(Brut::texte).collect();
            let toutes = lignes.iter().all(|l| l.operation.as_deref().is_some_and(|o| visees.contains(&o)));
            let aucune = lignes.iter().all(|l| l.operation.as_deref().is_some_and(|o| !visees.contains(&o)));
            if aucune {
                continue;
            }
            if !toutes {
                non_calcule.push(format!("prélèvement « {id} » : assiette d'un document mêlant des opérations visées et d'autres, ou opération non déclarée"));
                prelevement_manquant = true;
                continue;
            }
        }
        let assiette_nom = c.champ("assiette").and_then(Brut::texte).unwrap_or("");
        let assiette = match assiette_nom {
            "hors_taxe" => Some(total_hors_taxe.clone()),
            "toutes_taxes" => total_toutes_taxes.clone(),
            "montant_de_taxe" => Some(taxe_totale.clone()),
            _ => None,
        };
        let Some(assiette) = assiette else {
            non_calcule.push(format!("prélèvement « {id} » : assiette « {assiette_nom} » non calculée"));
            prelevement_manquant = true;
            continue;
        };
        if let Some(seuil) = c.champ("seuil_atteint").and_then(Brut::entier) {
            if (assiette.unites_mineures() as i128) < seuil as i128 * puissance_de_dix(monnaie.decimales()) {
                continue;
            }
        }
        let (taux, montant) = if c.champ("part").and_then(Brut::texte) == Some("integrale") {
            (None, assiette.clone())
        } else {
            match taux_du_bareme(c, parties) {
                Some(t) => (Some(t), assiette.multiplier_taux(&t, mode)?),
                None => {
                    non_calcule.push(format!("prélèvement « {id} » : taux non établi pour ce client"));
                    prelevement_manquant = true;
                    continue;
                }
            }
        };
        if montant.unites_mineures() == 0 && nature == "retenu_par_le_client" {
            continue; // une retenue nulle (aucune taxe facturée) n'est pas une retenue
        }
        let p = Prelevement { id: id.to_string(), libelle, assiette, taux, montant };
        if nature == "ajoute_au_du" { ajoutes_au_du.push(p) } else { retenues.push(p) }
    }
    let total_du = match &total_toutes_taxes {
        Some(_) if prelevement_manquant => {
            non_calcule.push("étape 7 : total dû (un prélèvement dû n'est pas calculé)".into());
            None
        }
        Some(ttc) => {
            let mut tout = vec![ttc.clone()];
            tout.extend(ajoutes_au_du.iter().map(|p| p.montant.clone()));
            Some(Montant::somme(&monnaie, &tout)?)
        }
        None => {
            non_calcule.push("étape 7 : total dû (le total toutes taxes n'est pas calculé)".into());
            None
        }
    };
    let net_a_payer = match (&total_du, retenues.is_empty()) {
        (_, true) => None,
        (Some(du), false) => {
            let r = Montant::somme(&monnaie, &retenues.iter().map(|p| p.montant.clone()).collect::<Vec<_>>())?;
            Some(du.soustraire(&r)?)
        }
        (None, false) => {
            non_calcule.push("étape 8 : net à payer (le total dû n'est pas calculé)".into());
            None
        }
    };

    // Étape 9 : arrondi en espèces, à zéro tant que le profil n'en déclare pas (tracé).
    let arrondi_especes = Montant::zero(monnaie.clone());
    if let Resolution::Renseignee(_) = profil.resoudre("P2", "arrondi_especes", None, date) {
        non_calcule.push("étape 9 : arrondi en espèces déclaré par le profil, non pris en charge par le socle".into());
    }

    Ok(Calcul {
        monnaie,
        nets,
        total_hors_taxe,
        taxes,
        total_toutes_taxes,
        ajoutes_au_du,
        total_du,
        retenues,
        net_a_payer,
        arrondi_especes,
        arrondi,
        non_calcule,
    })
}

/// Déclencheur et condition d'un prélèvement : déclaration de l'émetteur, qualité du client.
fn condition_remplie(c: &Brut, parties: &Parties) -> bool {
    let declaration = c.champ("declencheur").and_then(|d| d.champ("declaration")).and_then(Brut::texte);
    let qualite = c.champ("condition").and_then(|d| d.champ("qualite")).and_then(Brut::texte);
    let moyen = c.champ("condition").and_then(|d| d.champ("moyen_de_paiement")).and_then(Brut::texte);
    if moyen.is_some() {
        return false; // une condition de paiement ne se remplit pas à l'émission
    }
    declaration.is_none_or(|d| parties.declarations_emetteur.iter().any(|x| x == d))
        && qualite.is_none_or(|q| parties.qualites_client.iter().any(|x| x == q))
}

/// Le taux d'un prélèvement : son taux, ou la tranche du barème qui vaut pour ce client.
fn taux_du_bareme(c: &Brut, parties: &Parties) -> Option<Taux> {
    if let Some(t) = c.champ("taux").and_then(Brut::texte) {
        return Profil::taux_ecrit(t);
    }
    for tranche in c.champ("bareme").and_then(Brut::liste)? {
        let ident = tranche.champ("identifiant").and_then(Brut::texte)?;
        let present = parties.identifiants_client.iter().any(|x| x == ident);
        let vaut = match tranche.champ("critere").and_then(Brut::texte)? {
            "client_avec_identifiant" => present,
            "client_sans_identifiant" => !present,
            _ => false,
        };
        if vaut {
            return tranche.champ("taux").and_then(Brut::texte).and_then(Profil::taux_ecrit);
        }
    }
    None
}
