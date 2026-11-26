//! Avoirs (stories 6.5, 6.4, 6.12, 6.8 ; G2 ; ADR-016, P13) : corriger une facture émise.
//!
//! Une facture émise ne se retouche pas : elle se corrige par un **avoir** rattaché à elle, et
//! s'annule par un avoir du reste (6.4). La règle (contenu, motif, plafond, calcul, solde par
//! différence) est dans le cœur ([`coeur::emission::sceller_avoir`]), reprise ici, jamais recopiée.
//! Ce module dit ce que l'écran saisit (une ligne de la facture et une quantité, un motif), ce que le
//! dépôt rend (la facture relue de son instantané, ses avoirs) et ce qui se **déduit** des avoirs :
//! la facture « annulée » (couverte par ses avoirs) et le reste attendu (N12).
pub use coeur::emission::{
    couverte, regle_avoir, reste_a_crediter, AvoirAnterieur, DocumentEmis, FactureOrigine, LigneCreditee, LigneOrigine, MontantsScelles, Plafond, RefusEmission, RegleAvoir,
};

use coeur::commun::QuantiteExacte;

use crate::factures::EtatDeLaFacture;
use crate::logo::Logo;
use crate::RepoError;

/// Une ligne citée deux fois, ou qui n'est pas un rang de ligne.
pub const MESSAGE_LIGNE: &str = "Chaque ligne de l'avoir cite une ligne de la facture, une seule fois.";
/// Une quantité créditée illisible ou nulle.
pub const MESSAGE_QUANTITE: &str = "La quantité créditée doit être un nombre positif, écrit comme sur la facture.";
/// Aucune ligne.
pub const MESSAGE_AUCUNE_LIGNE: &str = "Choisissez au moins une ligne de la facture à créditer.";
/// Un motif trop long.
pub const MESSAGE_MOTIF: &str = "Le motif de l'avoir tient en 500 caractères au plus.";
/// Un brouillon ne se corrige pas par un avoir : il se modifie.
pub const MESSAGE_PAS_EMISE: &str = "Seule une facture émise se corrige par un avoir ; un brouillon se modifie.";
/// La facture est déjà entièrement couverte par ses avoirs.
pub const MESSAGE_ANNULEE: &str = "Cette facture est déjà annulée : ses avoirs couvrent tout son montant.";
/// L'identifiant de l'avoir (tiré par l'écran, la demande est rejouable) porte un autre document.
pub const MESSAGE_IDENTIFIANT: &str = "Cet identifiant d'avoir est déjà pris par un autre document.";

/// Longueur maximale d'un motif, en caractères.
pub const MOTIF_MAX: usize = 500;

/// Ce que l'écran saisit : des lignes de la facture (rang, quantité en texte) et un motif.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieAvoir {
    pub lignes: Vec<(usize, String)>,
    pub motif: Option<String>,
}

/// Valide la saisie (forme seulement : le contenu se contrôle contre la facture, dans le cœur) ;
/// chaque refus est nommé.
pub fn valider(s: &SaisieAvoir) -> Result<(Vec<LigneCreditee>, Option<String>), Vec<String>> {
    let mut refus = Vec::new();
    if s.lignes.is_empty() {
        refus.push(MESSAGE_AUCUNE_LIGNE.to_string());
    }
    let mut lignes = Vec::new();
    for (ligne, quantite) in &s.lignes {
        if lignes.iter().any(|l: &LigneCreditee| l.ligne == *ligne) {
            if !refus.iter().any(|r| r == MESSAGE_LIGNE) {
                refus.push(MESSAGE_LIGNE.to_string());
            }
            continue;
        }
        match QuantiteExacte::analyser(quantite) {
            Ok(q) => lignes.push(LigneCreditee { ligne: *ligne, quantite: q }),
            Err(_) => {
                if !refus.iter().any(|r| r == MESSAGE_QUANTITE) {
                    refus.push(MESSAGE_QUANTITE.to_string());
                }
            }
        }
    }
    let motif = s.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
    if motif.as_ref().is_some_and(|m| m.chars().count() > MOTIF_MAX || m.chars().any(|c| c.is_control() && c != '\n')) {
        refus.push(MESSAGE_MOTIF.to_string());
    }
    if refus.is_empty() {
        Ok((lignes, motif))
    } else {
        Err(refus)
    }
}

/// Un avoir émis sur une facture, relu de son instantané.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvoirLu {
    pub id: String,
    pub reference: Option<String>,
    pub emis_le: String,
    pub motif: Option<String>,
    /// L'avoir du reste (6.4 : l'annulation en est un).
    pub solde: bool,
    pub lignes: Vec<LigneCreditee>,
    pub montants: MontantsScelles,
}

impl AvoirLu {
    /// Ce que le cœur lit d'un avoir déjà émis.
    pub fn anterieur(&self) -> AvoirAnterieur {
        AvoirAnterieur { lignes: self.lignes.clone(), montants: self.montants.clone() }
    }
}

/// Une facture émise, vue pour la corriger : relue de son instantané, avec ses avoirs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactureACorriger {
    pub document_id: String,
    /// Le code du profil qui l'a scellée.
    pub profil: String,
    pub etat: EtatDeLaFacture,
    pub origine: FactureOrigine,
    /// Ses avoirs, le plus ancien d'abord.
    pub avoirs: Vec<AvoirLu>,
}

impl FactureACorriger {
    pub fn anterieurs(&self) -> Vec<AvoirAnterieur> {
        self.avoirs.iter().map(AvoirLu::anterieur).collect()
    }
    /// 6.4 : « annulée » se déduit : ses avoirs couvrent tout son total dû.
    pub fn annulee(&self) -> bool {
        couverte(&self.origine.montants, &self.avoirs.iter().map(|a| a.montants.clone()).collect::<Vec<_>>())
    }
    /// N12 : ce qui reste attendu après les avoirs (attendu de la facture moins celui des avoirs).
    pub fn attendu_apres_avoirs(&self) -> Option<i64> {
        attendu_apres_avoirs(self.origine.montants.attendu(), self.avoirs.iter().map(|a| a.montants.attendu()))
    }
}

/// N12 : l'attendu d'une facture moins celui de ses avoirs (jamais sous zéro) ; sans attendu : `None`.
pub fn attendu_apres_avoirs(attendu: Option<i64>, avoirs: impl IntoIterator<Item = Option<i64>>) -> Option<i64> {
    attendu.map(|a| (a - avoirs.into_iter().flatten().sum::<i64>()).max(0))
}

/// Ce que le dépôt dit d'une facture à corriger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FacturePourAvoir {
    /// Un brouillon : il se modifie, aucun avoir.
    Brouillon,
    Emise(Box<FactureACorriger>),
}

/// L'issue d'une émission d'avoir, dite par le dépôt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueAvoir {
    Emis(DocumentEmis),
    /// Rejouée : l'avoir déjà émis sous cet identifiant pour cette facture.
    Rejoue(AvoirLu),
    /// L'identifiant porte un autre document du compte.
    IdentifiantPris,
    /// Le cœur refuse (contenu, motif, plafond, avertissement…) : rien n'est émis.
    Refuse(RefusEmission),
    Brouillon,
    Absent,
}

/// Port des avoirs : la facture relue de son instantané, ses avoirs ; l'émission d'un avoir dans
/// **une** transaction du propriétaire, la facture verrouillée, ses avoirs relus sous le verrou.
pub trait DepotAvoirs {
    /// La facture `id` du compte ; `None` : absente, ou d'un autre compte.
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourAvoir>, RepoError>;

    /// Émet un avoir `avoir` sur la facture `id` : la facture verrouillée, ses avoirs relus sous le
    /// verrou et donnés à `sceller` avec le rang suivant de la série ; un refus : rien n'est écrit.
    async fn emettre<F>(&self, compte: &str, id: &str, avoir: &str, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueAvoir, RepoError>
    where
        F: FnOnce(u64, &FactureACorriger) -> Result<DocumentEmis, RefusEmission>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(lignes: &[(usize, &str)], motif: Option<&str>) -> SaisieAvoir {
        SaisieAvoir { lignes: lignes.iter().map(|(l, q)| (*l, q.to_string())).collect(), motif: motif.map(str::to_string) }
    }

    #[test] // @happy — lignes et quantités lues exactement, motif gardé sans ses blancs
    fn happy_saisie() {
        let (l, m) = valider(&s(&[(0, "1.5"), (2, "3")], Some("  Erreur de prix "))).unwrap();
        assert_eq!(l.iter().map(|x| (x.ligne, x.quantite.to_string())).collect::<Vec<_>>(), vec![(0, "1.5".into()), (2, "3".into())]);
        assert_eq!(m.as_deref(), Some("Erreur de prix"));
    }

    #[test] // @negative — aucune ligne, quantité nulle ou illisible, ligne citée deux fois : nommés
    fn negative_saisie() {
        assert_eq!(valider(&s(&[], None)).unwrap_err(), vec![MESSAGE_AUCUNE_LIGNE.to_string()]);
        assert_eq!(valider(&s(&[(0, "0")], None)).unwrap_err(), vec![MESSAGE_QUANTITE.to_string()]);
        assert_eq!(valider(&s(&[(0, "-1"), (1, "x")], None)).unwrap_err(), vec![MESSAGE_QUANTITE.to_string()]);
        assert_eq!(valider(&s(&[(0, "1"), (0, "1")], None)).unwrap_err(), vec![MESSAGE_LIGNE.to_string()]);
    }

    #[test] // @edge — motif blanc : aucun ; 500 caractères : admis, 501 : refusé ; reste attendu jamais négatif
    fn edge_motif_et_reste() {
        assert_eq!(valider(&s(&[(0, "1")], Some("   "))).unwrap().1, None);
        assert!(valider(&s(&[(0, "1")], Some(&"é".repeat(MOTIF_MAX)))).is_ok());
        assert_eq!(valider(&s(&[(0, "1")], Some(&"é".repeat(MOTIF_MAX + 1)))).unwrap_err(), vec![MESSAGE_MOTIF.to_string()]);
        assert_eq!(attendu_apres_avoirs(Some(1000), [Some(300), None, Some(200)]), Some(500));
        assert_eq!(attendu_apres_avoirs(Some(1000), [Some(1200)]), Some(0));
        assert_eq!(attendu_apres_avoirs(None, [Some(1)]), None);
    }

    #[test] // @security — un motif avec des caractères de contrôle est refusé (pas d'injection dans le
            // rendu ni dans l'export)
    fn security_motif_sans_controle() {
        assert_eq!(valider(&s(&[(0, "1")], Some("a\u{0}b"))).unwrap_err(), vec![MESSAGE_MOTIF.to_string()]);
        assert_eq!(valider(&s(&[(0, "1")], Some("a\u{1b}[31m"))).unwrap_err(), vec![MESSAGE_MOTIF.to_string()]);
        assert!(valider(&s(&[(0, "1")], Some("ligne 1\nligne 2"))).is_ok());
    }
}
