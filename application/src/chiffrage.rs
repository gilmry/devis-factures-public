//! Ce que le profil du compte dit des lignes d'un brouillon (stories 4.4 à 4.6 et 4.11) : la monnaie
//! et sa forme d'affichage (P1), puis les traitements de taxe et les natures d'opération (P3, P4, P9),
//! et le calcul indicatif d'un brouillon par la chaîne du cœur (G6). **Aucune valeur d'un pays n'est
//! écrite ici** : tout se lit du profil choisi par le compte, à la date donnée.
use coeur::commun::DateCalendaire;
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use domaine::devis::{MonnaieDuCompte, RegleDeSaisie};
use domaine::reglage::{DepotReglages, ReglageFiscal};

use crate::ErreurApplication;

/// Le profil choisi par le compte et son réglage ; `None` : pays non choisi, ou aucune entreprise.
pub async fn profil_du_compte<'c, R: DepotReglages, C: CatalogueProfils>(reglages: &R, catalogue: &'c C, compte: &str) -> Result<Option<(&'c Profil, ReglageFiscal)>, ErreurApplication> {
    let Some(Some(r)) = reglages.lire(compte).await?.map(|v| v.donnee) else { return Ok(None) };
    Ok(catalogue.profil(r.pays()).map(|p| (p, r)))
}

/// La monnaie du profil (P1) à la date : code et décimales. `None` si elle n'y est pas renseignée.
pub fn monnaie(p: &Profil, date: DateCalendaire) -> Option<MonnaieDuCompte> {
    p.monnaie(date).ok().map(|m| MonnaieDuCompte { code: m.code().into(), decimales: m.decimales() })
}

/// La forme d'affichage d'un montant (P1 `affichage`) : sigle, place du sigle, groupement des milliers.
/// Non renseignée : le code de la monnaie après le nombre, milliers groupés (défaut du produit, nommé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affichage {
    pub sigle: String,
    pub avant: bool,
    pub grouper: bool,
}

pub fn affichage(p: &Profil, m: &MonnaieDuCompte, date: DateCalendaire) -> Affichage {
    let defaut = Affichage { sigle: m.code.clone(), avant: false, grouper: true };
    match p.resoudre("P1", "affichage", None, date) {
        Resolution::Renseignee(v) => {
            let c = v.contenu();
            let Some(sigle) = c.champ("sigle").and_then(Brut::texte) else { return defaut };
            Affichage {
                sigle: sigle.into(),
                avant: c.champ("place").and_then(Brut::texte) == Some("avant"),
                grouper: c.champ("separateur_milliers").and_then(Brut::texte).is_none_or(|s| s != "aucun"),
            }
        }
        Resolution::NonRenseignee(_) => defaut,
    }
}

/// Un montant écrit pour l'écran, **par le service** (l'écran n'en calcule ni n'en met en forme
/// aucun) : entier d'unités mineures, décimales de la monnaie, virgule décimale (langue du produit),
/// espace fine insécable entre les milliers, sigle à sa place.
pub fn ecrire(unites: i64, decimales: u8, a: &Affichage) -> String {
    let nombre = nombre(unites, decimales, a.grouper);
    if a.avant { format!("{}\u{a0}{nombre}", a.sigle) } else { format!("{nombre}\u{a0}{}", a.sigle) }
}

/// Le nombre seul, tel qu'il se ressaisit (virgule décimale, sans sigle, sans groupement si
/// `grouper` est faux) : l'écran le remet dans le champ sans rien calculer.
pub fn nombre(unites: i64, decimales: u8, grouper: bool) -> String {
    let negatif = unites < 0;
    let chiffres = unites.unsigned_abs().to_string();
    let d = decimales as usize;
    let chiffres = if chiffres.len() <= d { format!("{}{chiffres}", "0".repeat(d + 1 - chiffres.len())) } else { chiffres };
    let (entiere, fraction) = chiffres.split_at(chiffres.len() - d);
    let mut groupee = String::new();
    for (i, c) in entiere.chars().enumerate() {
        if grouper && i > 0 && (entiere.len() - i) % 3 == 0 {
            groupee.push('\u{202f}');
        }
        groupee.push(c);
    }
    format!("{}{groupee}{}{fraction}", if negatif { "-" } else { "" }, if d > 0 { "," } else { "" })
}

/// Un traitement de taxe offert au régime (P4), sous son libellé du profil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitementOffert {
    pub id: String,
    pub libelle: String,
}

/// Ce que le profil du compte dit des lignes : sa monnaie et sa forme d'affichage (4.4) ; les
/// traitements offerts au régime, le traitement imposé, les natures d'opération, et si le régime
/// porte des interdictions (le texte libre n'est pas contrôlé : l'écran avertit, FR-070) (4.5).
/// `None` : aucun pays choisi (un prix ne se saisit pas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegleDesLignes {
    pub monnaie: MonnaieDuCompte,
    pub affichage: Affichage,
    pub regime: String,
    pub facture_taxe: bool,
    pub traitements: Vec<TraitementOffert>,
    pub impose: Option<TraitementOffert>,
    pub natures: Vec<String>,
    pub interdictions: bool,
    /// Story 4.11 : les exclusions et dispenses que le profil permet de déclarer pour un document.
    pub exclusions: Vec<ExclusionOfferte>,
}

/// Une exclusion ou une dispense d'un prélèvement (P9 `exclusions`, `dispense`, renseignées) que
/// l'émetteur peut déclarer pour un document : le prélèvement, sous son libellé, et la sorte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusionOfferte {
    pub prelevement: String,
    pub libelle: String,
    pub sorte: String,
}

/// Les exclusions et dispenses renseignées du profil, à la date. Déclarée pour un document, chacune
/// retire du calcul le prélèvement qu'elle vise (S4V1-E22, entrée `exclusions` du cœur).
pub fn exclusions_offertes(p: &Profil, date: DateCalendaire) -> Vec<ExclusionOfferte> {
    let mut v = Vec::new();
    for sorte in ["exclusions", "dispense"] {
        for id in p.ids("P9", sorte) {
            if renseignee(p, "P9", sorte, Some(id), date).is_none() {
                continue;
            }
            let libelle = match p.resoudre("P9", "prelevement", Some(id), date) {
                Resolution::Renseignee(x) | Resolution::NonRenseignee(Some(x)) => x.contenu().champ("libelle").and_then(Brut::texte).unwrap_or(id).to_string(),
                Resolution::NonRenseignee(None) => id.to_string(),
            };
            v.push(ExclusionOfferte { prelevement: id.into(), libelle, sorte: if sorte == "exclusions" { "exclusion".into() } else { "dispense".into() } });
        }
    }
    v
}

impl RegleDesLignes {
    /// Ce que le domaine vérifie à la saisie.
    pub fn saisie(&self) -> RegleDeSaisie {
        RegleDeSaisie {
            monnaie: self.monnaie.clone(),
            traitements: self.traitements.iter().map(|t| t.id.clone()).collect(),
            impose: self.impose.as_ref().map(|t| t.id.clone()),
            natures: self.natures.clone(),
            exclusions: self.exclusions.iter().map(|e| (e.prelevement.clone(), e.sorte.clone())).collect(),
        }
    }
    /// Le libellé d'un traitement offert ou imposé ; `None` : il n'est plus possible (régime changé).
    pub fn libelle(&self, id: &str) -> Option<&str> {
        self.traitements.iter().chain(self.impose.iter()).find(|t| t.id == id).map(|t| t.libelle.as_str())
    }
}

fn renseignee<'a>(p: &'a Profil, parametre: &str, cle: &str, id: Option<&str>, date: DateCalendaire) -> Option<&'a coeur::profil::Valeur> {
    match p.resoudre(parametre, cle, id, date) {
        Resolution::Renseignee(v) => Some(v),
        Resolution::NonRenseignee(_) => None,
    }
}

fn traitement_offert(p: &Profil, id: &str, date: DateCalendaire) -> Option<TraitementOffert> {
    let v = renseignee(p, "P4", "traitement", Some(id), date)?;
    Some(TraitementOffert { id: id.into(), libelle: v.contenu().champ("libelle").and_then(Brut::texte).unwrap_or(id).to_string() })
}

/// Les traitements qu'un régime offre (P3, P4) : **aucun choix** quand le profil impose un traitement
/// au régime (rendu à part) ; sinon, pour un régime qui facture la taxe, les traitements renseignés,
/// **proposés** (`propose = oui`) et qui facturent la taxe ; pour un régime sans taxe ni traitement
/// imposé, aucun (écart S4V1-E13).
pub fn traitements_du_regime(p: &Profil, regime: &str, date: DateCalendaire) -> (bool, Vec<TraitementOffert>, Option<TraitementOffert>) {
    let facture_taxe = renseignee(p, "P3", "regime", Some(regime), date).and_then(|v| v.contenu().champ("facture_taxe").and_then(Brut::booleen)).unwrap_or(false);
    let impose = renseignee(p, "P3", "traitement_impose", Some(regime), date)
        .and_then(|v| v.contenu().champ("traitement").and_then(Brut::texte))
        .and_then(|t| traitement_offert(p, t, date));
    if impose.is_some() || !facture_taxe {
        return (facture_taxe, Vec::new(), impose);
    }
    let offerts = p
        .ids("P4", "traitement")
        .into_iter()
        .filter(|id| match renseignee(p, "P4", "traitement", Some(id), date) {
            Some(v) => v.propose() == Some(true) && v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true),
            None => false,
        })
        .filter_map(|id| traitement_offert(p, id, date))
        .collect();
    (facture_taxe, offerts, None)
}

/// Les natures d'opération que le profil connaît : celles que nomment ses prélèvements (P9,
/// `operations`), dans l'ordre du profil ; aucune : rien n'est demandé (écart S4V1-E14).
pub fn natures(p: &Profil, date: DateCalendaire) -> Vec<String> {
    let mut n: Vec<String> = Vec::new();
    for id in p.ids("P9", "prelevement") {
        // Renseigné ou non, actif ou non : la nature est une clé connue du profil.
        let v = match p.resoudre("P9", "prelevement", Some(id), date) {
            Resolution::Renseignee(v) => v,
            Resolution::NonRenseignee(Some(v)) => v,
            Resolution::NonRenseignee(None) => continue,
        };
        for o in v.contenu().champ("operations").and_then(Brut::liste).unwrap_or(&[]) {
            if let Some(o) = o.texte() {
                if !n.iter().any(|x| x == o) {
                    n.push(o.into());
                }
            }
        }
    }
    n
}

/// Le régime porte-t-il des interdictions (P3 `interdiction`, liste `interdit` non vide) ?
pub fn interdictions(p: &Profil, regime: &str, date: DateCalendaire) -> bool {
    renseignee(p, "P3", "interdiction", Some(regime), date)
        .and_then(|v| v.contenu().champ("interdit").and_then(Brut::liste))
        .is_some_and(|l| !l.is_empty())
}

/// La règle des lignes pour un profil et un régime, à la date.
pub fn regle_pour(p: &Profil, regime: &str, date: DateCalendaire) -> Option<RegleDesLignes> {
    let m = monnaie(p, date)?;
    let a = affichage(p, &m, date);
    let (facture_taxe, traitements, impose) = traitements_du_regime(p, regime, date);
    Some(RegleDesLignes {
        monnaie: m,
        affichage: a,
        regime: regime.into(),
        facture_taxe,
        traitements,
        impose,
        natures: natures(p, date),
        interdictions: interdictions(p, regime, date),
        exclusions: exclusions_offertes(p, date),
    })
}

/// La règle des lignes d'un profil du catalogue, par son code et un de ses régimes (tests du contrat).
pub fn regle_du_profil(catalogue: &impl CatalogueProfils, code: &str, regime: &str, date: DateCalendaire) -> Option<RegleDesLignes> {
    catalogue.profil(code).and_then(|p| regle_pour(p, regime, date))
}

pub async fn regle_des_lignes<R: DepotReglages, C: CatalogueProfils>(reglages: &R, catalogue: &C, compte: &str, date: DateCalendaire) -> Result<Option<RegleDesLignes>, ErreurApplication> {
    let Some((p, r)) = profil_du_compte(reglages, catalogue, compte).await? else { return Ok(None) };
    Ok(regle_pour(p, r.regime(), date))
}


// --- Stories 4.6 et 4.11 : les montants d'un brouillon, calculés par le service seul (G6) ---------
//
// Le brouillon est chiffré **à la lecture**, par la chaîne du cœur (`coeur::calcul::calculer`), sur le
// profil du compte résolu à la date du jour : à titre **indicatif** (rien n'est gardé ; tout se
// recalcule à l'émission, 4.7). Les parties : le régime et les déclarations de l'émetteur (2.2), les
// qualités et les types d'identifiants présents du client (3.4). Tant qu'une ligne manque d'un prix ou
// d'un traitement, rien n'est calculé, et ce qui manque est dit, ligne par ligne.

/// Une taxe d'un traitement : son libellé, son taux (texte du profil), sa base et son montant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxeChiffree {
    pub traitement: String,
    pub libelle: String,
    pub taux: Option<String>,
    pub base: i64,
    pub taxe: Option<i64>,
}

/// Un prélèvement (4.11) : son libellé du profil, son assiette, son taux, son montant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrelevementChiffre {
    pub id: String,
    pub libelle: String,
    pub assiette: i64,
    pub taux: Option<String>,
    pub montant: i64,
}

/// Les montants d'un brouillon, en unités mineures de la monnaie du compte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Montants {
    pub nets: Vec<i64>,
    pub total_hors_taxe: i64,
    pub taxes: Vec<TaxeChiffree>,
    pub total_toutes_taxes: Option<i64>,
    pub ajoutes_au_du: Vec<PrelevementChiffre>,
    pub total_du: Option<i64>,
    pub retenues: Vec<PrelevementChiffre>,
    pub net_a_payer: Option<i64>,
    pub non_calcule: Vec<String>,
}

/// Le chiffrage d'un brouillon : ses montants s'ils se calculent, sinon ce qui manque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chiffrage {
    pub montants: Option<Montants>,
    pub manquants: Vec<String>,
}

/// Ce que le client apporte au calcul (3.4) : ses qualités, et les types de ses identifiants présents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartieClient {
    pub qualites: Vec<String>,
    pub identifiants: Vec<String>,
}

fn prelevement(p: &coeur::calcul::Prelevement) -> PrelevementChiffre {
    PrelevementChiffre { id: p.id.clone(), libelle: p.libelle.clone(), assiette: p.assiette.unites_mineures(), taux: p.taux.map(|t| t.to_string()), montant: p.montant.unites_mineures() }
}

/// Chiffre un brouillon selon la règle du compte (profil, régime, déclarations) et son client.
pub fn chiffrer(p: &Profil, reglage: &ReglageFiscal, regle: &RegleDesLignes, b: &domaine::devis::BrouillonDeDevis, client: &PartieClient, date: DateCalendaire) -> Chiffrage {
    use coeur::calcul::{calculer, ExclusionDeclaree, LigneSaisie, Parties, SorteExclusion};
    use coeur::commun::Montant;
    let mut manquants = Vec::new();
    let Ok(m) = p.monnaie(date) else {
        return Chiffrage { montants: None, manquants: vec!["La monnaie de votre pays n'est pas renseignée.".into()] };
    };
    if b.lignes().is_empty() {
        manquants.push("Aucune ligne.".into());
    }
    let mut lignes = Vec::new();
    for (i, l) in b.lignes().iter().enumerate() {
        let n = i + 1;
        let prix = match l.prix() {
            None => {
                manquants.push(format!("Ligne {n} : le prix n'est pas renseigné."));
                None
            }
            Some(x) if x.monnaie() != m.code() => {
                manquants.push(format!("Ligne {n} : le prix n'est pas dans la monnaie de votre pays."));
                None
            }
            Some(x) => Montant::nouveau(x.unites(), m.clone()).ok(),
        };
        let remise = l.remise().filter(|x| x.monnaie() == m.code()).and_then(|x| Montant::nouveau(x.unites(), m.clone()).ok());
        let traitement = match (l.traitement(), &regle.impose) {
            (_, Some(t)) => Some(t.id.clone()),
            (Some(t), None) if regle.libelle(t).is_some() => Some(t.to_string()),
            (Some(_), None) => {
                manquants.push(format!("Ligne {n} : son traitement de taxe n'est plus offert à votre régime."));
                None
            }
            (None, None) if regle.traitements.is_empty() => {
                manquants.push(format!("Ligne {n} : la règle de votre pays ne donne aucun traitement de taxe à votre régime."));
                None
            }
            (None, None) => {
                manquants.push(format!("Ligne {n} : le traitement de taxe n'est pas renseigné."));
                None
            }
        };
        if let (Some(prix), Some(traitement)) = (prix, traitement) {
            lignes.push(LigneSaisie { prix_unitaire: prix, quantite: l.quantite(), remise, traitement, operation: l.operation().map(str::to_string) });
        }
    }
    if !manquants.is_empty() {
        return Chiffrage { montants: None, manquants };
    }
    let parties = Parties {
        regime: reglage.regime().into(),
        declarations_emetteur: reglage.declarations().to_vec(),
        qualites_client: client.qualites.clone(),
        identifiants_client: client.identifiants.clone(),
        // S4V1-E22 : une exclusion déclarée retire du calcul le prélèvement visé (le cœur refuse
        // celle que le profil ne permet pas à la date).
        exclusions: b
            .exclusions()
            .iter()
            .filter_map(|e| SorteExclusion::depuis_cle(&e.sorte).map(|sorte| ExclusionDeclaree { prelevement: e.prelevement.clone(), sorte }))
            .collect(),
    };
    match calculer(p, &parties, &lignes, date) {
        Err(e) => Chiffrage { montants: None, manquants: vec![format!("Calcul impossible : {e}")] },
        Ok(c) => {
            let libelle = |t: &str| regle.libelle(t).unwrap_or(t).to_string();
            Chiffrage {
                montants: Some(Montants {
                    nets: c.nets().iter().map(Montant::unites_mineures).collect(),
                    total_hors_taxe: c.total_hors_taxe().unites_mineures(),
                    taxes: c
                        .taxes()
                        .iter()
                        .map(|t| TaxeChiffree { traitement: t.traitement.clone(), libelle: libelle(&t.traitement), taux: t.taux.map(|x| x.to_string()), base: t.base.unites_mineures(), taxe: t.taxe.as_ref().map(Montant::unites_mineures) })
                        .collect(),
                    total_toutes_taxes: c.total_toutes_taxes().map(Montant::unites_mineures),
                    ajoutes_au_du: c.ajoutes_au_du().iter().map(prelevement).collect(),
                    total_du: c.total_du().map(Montant::unites_mineures),
                    retenues: c.retenues().iter().map(prelevement).collect(),
                    net_a_payer: c.net_a_payer().map(Montant::unites_mineures),
                    non_calcule: c.non_calcule().to_vec(),
                }),
                manquants,
            }
        }
    }
}

/// Le brouillon chiffré tel qu'il est lu : la règle du compte (aucune sans pays choisi) et son
/// chiffrage (aucun sans pays choisi). Les qualités et identifiants du client viennent de sa fiche.
pub async fn chiffrer_en_ligne<R, I, C>(reglages: &R, identifiants: &I, catalogue: &C, compte: &str, b: &domaine::devis::BrouillonEnLigne, date: DateCalendaire) -> Result<(Option<RegleDesLignes>, Option<Chiffrage>), ErreurApplication>
where
    R: DepotReglages,
    I: domaine::identifiants::DepotIdentifiantsClients,
    C: CatalogueProfils,
{
    let Some((p, reglage)) = profil_du_compte(reglages, catalogue, compte).await? else { return Ok((None, None)) };
    let Some(regle) = regle_pour(p, reglage.regime(), date) else { return Ok((None, None)) };
    let client = match b.brouillon.donnee.client() {
        None => PartieClient::default(),
        Some(c) => match identifiants.lire(compte, c).await? {
            None => PartieClient::default(),
            Some((_, i)) => PartieClient { qualites: i.donnee.qualites().to_vec(), identifiants: i.donnee.identifiants().iter().map(|x| x.type_().to_string()).collect() },
        },
    };
    let c = chiffrer(p, &reglage, &regle, &b.brouillon.donnee, &client, date);
    Ok((Some(regle), Some(c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(sigle: &str, avant: bool) -> Affichage {
        Affichage { sigle: sigle.into(), avant, grouper: true }
    }

    #[test] // @happy @edge — sans décimale, à deux décimales, petits montants, sigle avant ou après
    fn ecrire_les_montants() {
        assert_eq!(ecrire(1_234_567, 0, &a("S", false)), "1\u{202f}234\u{202f}567\u{a0}S");
        assert_eq!(ecrire(1250, 2, &a("S", false)), "12,50\u{a0}S");
        assert_eq!(ecrire(5, 2, &a("S", true)), "S\u{a0}0,05");
        assert_eq!(ecrire(0, 0, &a("S", false)), "0\u{a0}S");
        assert_eq!(ecrire(-1500, 0, &a("S", false)), "-1\u{202f}500\u{a0}S");
        assert_eq!(ecrire(coeur::commun::MONTANT_MAX, 2, &Affichage { grouper: false, ..a("S", false) }), "9999999999999,99\u{a0}S");
        assert_eq!(nombre(1250, 2, false), "12,50");
        assert_eq!(nombre(1500, 0, false), "1500");
    }
}
