//! Refaire un devis à partir d'un ancien (story 4.12, FR-080) — **Rust pur**. L'origine (un
//! brouillon, ou un devis émis lu dans son instantané) donne ses lignes, ses notes et ses conditions ;
//! le nouveau brouillon les reçoit, **sans** client (« à rattacher ») ni date de validité
//! (propositions du PM), et **jamais** avec une référence, un instantané ou un montant : un brouillon
//! n'a pas ces champs, ses montants sont calculés à la lecture selon le profil du jour (G6).
//!
//! Contrôles à la copie, selon la règle du compte **du jour** ([`RegleDeSaisie`]) : un traitement de
//! taxe que le régime n'offre plus devient « non renseigné » (un régime à traitement imposé reçoit
//! le traitement imposé) ; une nature d'opération que la règle ne prévoit plus aussi ; un prix ou une
//! remise dont la monnaie n'est pas celle du profil du jour n'est pas repris, rien n'est supposé ni
//! converti ; une remise sans prix n'est pas reprise. Chaque retrait est un **avertissement** nommé
//! par le rang de la ligne, rendu avec le brouillon. Les textes sont repris tels quels : ils ont été
//! validés à leur saisie.
#![allow(async_fn_in_trait)]

use crate::devis::{BrouillonDeDevis, LigneDevis, RegleDeSaisie};
use crate::RepoError;

/// Ce que l'origine donne au nouveau brouillon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrigineDuDevis {
    pub lignes: Vec<LigneDevis>,
    pub notes: Option<String>,
    pub conditions: Option<String>,
}

/// Le nouveau brouillon et ce qui n'a pas été repris.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevisRefait {
    pub brouillon: BrouillonDeDevis,
    pub avertissements: Vec<String>,
}

pub const AVERTISSEMENT_TRAITEMENT: &str = "le traitement de taxe n'est plus proposé pour votre régime : il est à choisir.";
pub const AVERTISSEMENT_IMPOSE: &str = "votre régime impose désormais un traitement de taxe : il remplace celui du devis d'origine.";
pub const AVERTISSEMENT_NATURE: &str = "la nature de l'opération n'est plus prévue par la règle de votre pays : elle est à choisir.";
pub const AVERTISSEMENT_PRIX: &str = "le prix n'est pas dans la monnaie de votre pays : il n'est pas repris, il est à saisir.";
pub const AVERTISSEMENT_REMISE: &str = "la remise n'est pas dans la monnaie de votre pays : elle n'est pas reprise.";
pub const AVERTISSEMENT_SANS_PAYS: &str = "Votre pays n'est pas choisi : les prix, remises, traitements et natures ne sont pas repris.";
pub const MESSAGE_MEME_IDENTIFIANT: &str = "Le nouveau brouillon doit avoir un autre identifiant que le devis d'origine.";

/// Construit le nouveau brouillon depuis l'origine, selon la règle du jour (`None` : pays non choisi).
pub fn refaire(origine: &OrigineDuDevis, regle: Option<&RegleDeSaisie>) -> DevisRefait {
    let mut avertissements = Vec::new();
    let mut sans_pays = false;
    let lignes = origine
        .lignes
        .iter()
        .enumerate()
        .map(|(rang, l)| {
            let prefixe = format!("Ligne {} : ", rang + 1);
            let base = LigneDevis::relue(l.designation().to_string(), l.quantite(), l.unite().map(str::to_string));
            let Some(regle) = regle else {
                sans_pays |= l.prix().is_some() || l.remise().is_some() || l.traitement().is_some() || l.operation().is_some();
                return base;
            };
            let dans_la_monnaie = |m: Option<&crate::devis::MontantDeLigne>| m.filter(|m| m.monnaie() == regle.monnaie.code).cloned();
            let prix = dans_la_monnaie(l.prix());
            if l.prix().is_some() && prix.is_none() {
                avertissements.push(format!("{prefixe}{AVERTISSEMENT_PRIX}"));
            }
            let mut remise = dans_la_monnaie(l.remise());
            if l.remise().is_some() && remise.is_none() && l.prix().is_some_and(|p| p.monnaie() == regle.monnaie.code) {
                avertissements.push(format!("{prefixe}{AVERTISSEMENT_REMISE}"));
            }
            if prix.is_none() {
                remise = None;
            }
            let traitement = match (&regle.impose, l.traitement()) {
                (Some(impose), Some(t)) if t != impose => {
                    avertissements.push(format!("{prefixe}{AVERTISSEMENT_IMPOSE}"));
                    Some(impose.clone())
                }
                (Some(impose), _) => Some(impose.clone()),
                (None, Some(t)) if !regle.traitements.iter().any(|x| x == t) => {
                    avertissements.push(format!("{prefixe}{AVERTISSEMENT_TRAITEMENT}"));
                    None
                }
                (None, t) => t.map(str::to_string),
            };
            let operation = match l.operation() {
                Some(o) if !regle.natures.iter().any(|x| x == o) => {
                    avertissements.push(format!("{prefixe}{AVERTISSEMENT_NATURE}"));
                    None
                }
                o => o.map(str::to_string),
            };
            base.avec_prix(prix, remise).avec_traitement(traitement, operation)
        })
        .collect();
    if sans_pays {
        avertissements.insert(0, AVERTISSEMENT_SANS_PAYS.to_string());
    }
    DevisRefait { brouillon: BrouillonDeDevis::relu(None, lignes, None, origine.notes.clone(), origine.conditions.clone()), avertissements }
}

/// Lecture de l'origine, **vue du seul compte donné** : un brouillon, ses lignes ; un devis émis, son
/// instantané (lecture seule). Absent ou d'un autre compte : `None`.
pub trait OriginesDevis {
    async fn origine(&self, compte: &str, id: &str) -> Result<Option<OrigineDuDevis>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devis::{MonnaieDuCompte, MontantDeLigne};
    use coeur::commun::QuantiteExacte;

    fn regle(traitements: &[&str], impose: Option<&str>, natures: &[&str]) -> RegleDeSaisie {
        RegleDeSaisie {
            monnaie: MonnaieDuCompte { code: "ZZZ".into(), decimales: 2 },
            traitements: traitements.iter().map(|t| t.to_string()).collect(),
            impose: impose.map(str::to_string),
            natures: natures.iter().map(|t| t.to_string()).collect(),
            exclusions: Vec::new(),
        }
    }
    fn m(u: i64, monnaie: &str) -> MontantDeLigne {
        MontantDeLigne::relu(u, monnaie.into())
    }
    fn ligne(d: &str, prix: Option<MontantDeLigne>, remise: Option<MontantDeLigne>, t: Option<&str>, o: Option<&str>) -> LigneDevis {
        LigneDevis::relue(d.into(), QuantiteExacte::analyser("3").unwrap(), None).avec_prix(prix, remise).avec_traitement(t.map(str::to_string), o.map(str::to_string))
    }
    fn origine(lignes: Vec<LigneDevis>) -> OrigineDuDevis {
        OrigineDuDevis { lignes, notes: Some("Notes".into()), conditions: None }
    }

    #[test] // @happy — tout est repris tel quel quand la règle du jour l'offre encore ; ni client ni validité
    fn tout_repris() {
        let o = origine(vec![ligne("Pose", Some(m(1500, "ZZZ")), Some(m(100, "ZZZ")), Some("t1"), Some("n1"))]);
        let r = refaire(&o, Some(&regle(&["t1"], None, &["n1"])));
        assert!(r.avertissements.is_empty());
        assert_eq!(r.brouillon.lignes(), o.lignes.as_slice());
        assert!(r.brouillon.a_rattacher() && r.brouillon.validite().is_none() && r.brouillon.exclusions().is_empty());
        assert_eq!(r.brouillon.notes(), Some("Notes"));
    }

    #[test] // @edge — traitement retiré, nature retirée, traitement imposé, prix et remise d'une autre
            // monnaie : non repris, chacun nommé par sa ligne
    fn controles_a_la_copie() {
        let o = origine(vec![
            ligne("A", Some(m(1500, "ZZZ")), None, Some("t9"), Some("n9")),
            ligne("B", Some(m(1500, "YYY")), Some(m(10, "YYY")), Some("t1"), None),
            ligne("C", Some(m(1500, "ZZZ")), Some(m(10, "YYY")), None, None),
        ]);
        let r = refaire(&o, Some(&regle(&["t1"], None, &["n1"])));
        assert_eq!(
            r.avertissements,
            [
                format!("Ligne 1 : {AVERTISSEMENT_TRAITEMENT}"),
                format!("Ligne 1 : {AVERTISSEMENT_NATURE}"),
                format!("Ligne 2 : {AVERTISSEMENT_PRIX}"),
                format!("Ligne 3 : {AVERTISSEMENT_REMISE}"),
            ]
        );
        let l = r.brouillon.lignes();
        assert_eq!((l[0].traitement(), l[0].operation(), l[0].prix()), (None, None, Some(&m(1500, "ZZZ"))));
        assert_eq!((l[1].prix(), l[1].remise(), l[1].traitement()), (None, None, Some("t1")));
        assert_eq!((l[2].prix(), l[2].remise()), (Some(&m(1500, "ZZZ")), None));
        let impose = refaire(&o, Some(&regle(&[], Some("t1"), &[])));
        assert_eq!(impose.brouillon.lignes().iter().map(|l| l.traitement()).collect::<Vec<_>>(), [Some("t1"); 3]);
        assert!(impose.avertissements.contains(&format!("Ligne 1 : {AVERTISSEMENT_IMPOSE}")));
        assert!(!impose.avertissements.iter().any(|a| a.starts_with("Ligne 2 : votre régime")), "même traitement : rien à dire");
    }

    #[test] // @edge — pays non choisi : seules désignations, quantités et unités sont reprises, un avertissement
    fn sans_pays() {
        let o = origine(vec![ligne("A", Some(m(1500, "ZZZ")), None, Some("t1"), None)]);
        let r = refaire(&o, None);
        assert_eq!(r.avertissements, [AVERTISSEMENT_SANS_PAYS]);
        assert_eq!((r.brouillon.lignes()[0].prix(), r.brouillon.lignes()[0].traitement()), (None, None));
        assert!(refaire(&origine(vec![ligne("A", None, None, None, None)]), None).avertissements.is_empty());
    }

    #[test] // @security — un texte piégé est repris tel quel, comme une donnée ; rien d'autre que
            // lignes, notes et conditions
    fn texte_piege() {
        let piege = "<script>alert(1)</script>";
        let r = refaire(&OrigineDuDevis { lignes: vec![ligne(piege, None, None, None, None)], notes: Some(piege.into()), conditions: Some(piege.into()) }, Some(&regle(&[], None, &[])));
        assert_eq!((r.brouillon.lignes()[0].designation(), r.brouillon.notes(), r.brouillon.client()), (piege, Some(piege), None));
    }
}
