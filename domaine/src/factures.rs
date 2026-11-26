//! Brouillons de facture (story 6.2 ; FR-051 ; architecture, « brouillon_facture ») et transformation
//! d'un devis accepté (story 6.1 ; FR-050).
//!
//! **Un brouillon de facture suit les règles du brouillon de devis** (4.1, 4.2, 4.4 à 4.6, 4.11) : il
//! en reprend le type ([`BrouillonDeDevis`]) et la règle ([`BrouillonDeDevis::selon`]), sans les
//! recopier. Une seule différence de saisie : la date portée est l'**échéance** (la date à laquelle le
//! paiement est attendu) au lieu de la validité ; son refus se dit avec ses mots
//! ([`MESSAGE_ECHEANCE`]). Une échéance passée n'est pas refusée : l'écran en avertit
//! ([`echeance_passee`]). Un brouillon de facture n'a ni référence ni instantané ; ses montants sont
//! indicatifs (recalculés à l'émission, 6.3).
use coeur::commun::DateCalendaire;

use crate::devis::{BrouillonDeDevis, RegleDeSaisie, SaisieBrouillon, MESSAGE_VALIDITE};
use crate::envoi::EtatDuDevis;
use coeur::emission::{DocumentEmis, RefusEmission, TypeDocument};

use crate::envoi::IssueEnvoi;
use crate::logo::Logo;
use crate::version::Version;
use crate::RepoError;

pub use crate::devis::BrouillonEnLigne;

/// Le refus d'une échéance mal formée (même règle que la validité d'un devis, autres mots).
pub const MESSAGE_ECHEANCE: &str = "La date d'échéance doit être une date réelle, écrite AAAA-MM-JJ.";

/// Les règles d'un brouillon de facture : celles du brouillon de devis, l'échéance à la place de la
/// validité (`s.validite` porte l'échéance saisie).
pub fn brouillon_de_facture(s: &SaisieBrouillon, regle: Option<&RegleDeSaisie>) -> Result<BrouillonDeDevis, Vec<String>> {
    BrouillonDeDevis::selon(s, regle).map_err(en_echeance)
}

/// Les refus d'une règle du brouillon, dits pour une facture (la validité y est l'échéance).
pub fn en_echeance(refus: Vec<String>) -> Vec<String> {
    refus.into_iter().map(|m| if m == MESSAGE_VALIDITE { MESSAGE_ECHEANCE.to_string() } else { m }).collect()
}

/// Vrai si l'échéance du brouillon est antérieure à `aujourd_hui` (avertissement, jamais un refus).
pub fn echeance_passee(b: &BrouillonDeDevis, aujourd_hui: DateCalendaire) -> bool {
    b.validite().is_some_and(|e| e < aujourd_hui)
}

/// Story 6.1 : le devis d'origine d'un brouillon de facture (sa trace), quand il en a un.
pub trait OriginesFactures {
    async fn origine(&self, compte: &str, id: &str) -> Result<Option<String>, RepoError>;
}

/// Story 6.1 : seul un devis accepté se transforme en facture.
pub const MESSAGE_NON_ACCEPTE: &str = "Seul un devis accepté se transforme en facture.";
/// Story 6.1 : un devis ne se transforme qu'une fois.
pub const MESSAGE_DEJA_CONVERTI: &str = "Ce devis a déjà été transformé en facture : ouvrez-la.";

/// La règle « transformable » (6.1) : un devis accepté, et lui seul. Brouillon, envoyé (expiré ou
/// non), refusé, annulé : refusé ; déjà converti : refusé, autrement dit.
pub fn transformable(etat: EtatDuDevis) -> Result<(), &'static str> {
    match etat {
        EtatDuDevis::Accepte => Ok(()),
        EtatDuDevis::Converti => Err(MESSAGE_DEJA_CONVERTI),
        _ => Err(MESSAGE_NON_ACCEPTE),
    }
}

/// L'issue d'une transformation, dite par le dépôt (une transaction : le devis verrouillé, son état
/// relu, le brouillon de facture écrit avec ses lignes copiées, le devis « converti »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversion {
    /// Le brouillon de facture est créé sous l'identifiant demandé ; le devis est converti.
    Convertie,
    /// Le devis était déjà converti : voici le brouillon de facture qui en est né.
    DejaConvertie(String),
    /// Le devis n'est pas transformable (son état).
    Refusee(EtatDuDevis),
    /// L'identifiant de facture demandé porte déjà un autre brouillon.
    IdentifiantPris,
    /// Aucun devis de ce compte sous cet identifiant.
    Absent,
}

/// Story 6.1 : transformer un devis en brouillon de facture, d'un seul tenant. Le dépôt relit l'état
/// sous verrou et applique [`transformable`] ; il copie client, lignes (prix, remises, traitements,
/// natures), exclusions, notes et conditions, et garde la trace du devis (`devis_origine`).
pub trait ConversionsDevis {
    async fn convertir(&self, compte: &str, devis: &str, facture: &str) -> Result<Conversion, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devis::SaisieLigne;

    fn saisie(echeance: Option<&str>) -> SaisieBrouillon {
        SaisieBrouillon {
            lignes: vec![SaisieLigne { designation: "Pose".into(), quantite: "1".into(), ..Default::default() }],
            validite: echeance.map(str::to_string),
            ..Default::default()
        }
    }

    #[test] // @happy — un brouillon de facture suit la règle du devis ; l'échéance est portée
    fn happy_regle_du_devis_et_echeance() {
        let b = brouillon_de_facture(&saisie(Some("2026-12-31")), None).unwrap();
        assert_eq!(b.validite(), DateCalendaire::analyser("2026-12-31").ok());
    }

    #[test] // @negative — échéance mal formée : refus dit avec le mot « échéance », jamais « validité »
    fn negative_echeance_mal_formee() {
        let e = brouillon_de_facture(&saisie(Some("2026-02-30")), None).unwrap_err();
        assert_eq!(e, vec![MESSAGE_ECHEANCE.to_string()]);
        let mut vide = saisie(None);
        vide.lignes[0].quantite = "0".into();
        assert!(!brouillon_de_facture(&vide, None).unwrap_err().is_empty());
    }

    #[test] // @edge — échéance d'hier : avertie, pas refusée ; du jour, ou sans échéance : rien
    fn edge_echeance_passee() {
        let jour = DateCalendaire::analyser("2026-11-20").unwrap();
        assert!(echeance_passee(&brouillon_de_facture(&saisie(Some("2026-11-19")), None).unwrap(), jour));
        assert!(!echeance_passee(&brouillon_de_facture(&saisie(Some("2026-11-20")), None).unwrap(), jour));
        assert!(!echeance_passee(&brouillon_de_facture(&saisie(None), None).unwrap(), jour));
    }

    #[test] // 6.1 @happy et @negative — seul un devis accepté se transforme ; chacun des autres états est refusé, nommé
    fn transformable_seulement_accepte() {
        assert_eq!(transformable(EtatDuDevis::Accepte), Ok(()));
        for e in [EtatDuDevis::Brouillon, EtatDuDevis::Envoye, EtatDuDevis::Refuse, EtatDuDevis::Annule] {
            assert_eq!(transformable(e), Err(MESSAGE_NON_ACCEPTE), "{e:?}");
        }
        assert_eq!(transformable(EtatDuDevis::Converti), Err(MESSAGE_DEJA_CONVERTI));
    }

    #[test] // @security — les autres refus du brouillon passent tels quels (aucun n'est masqué)
    fn security_autres_refus_intacts() {
        let refus = vec!["Ligne 1 : la désignation est obligatoire.".to_string(), MESSAGE_VALIDITE.to_string()];
        assert_eq!(en_echeance(refus), vec!["Ligne 1 : la désignation est obligatoire.".to_string(), MESSAGE_ECHEANCE.to_string()]);
    }
}

// --- Story 6.3 : émettre une facture ------------------------------------------------------------

/// L'état d'une facture : `brouillon` → `emise` → `envoyee`. Ni retour en brouillon, ni suppression
/// une fois émise : seul l'avoir la corrige ou l'annule (6.4, 6.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDeLaFacture {
    Brouillon,
    Emise,
    Envoyee,
}

impl EtatDeLaFacture {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Brouillon => "brouillon",
            Self::Emise => "emise",
            Self::Envoyee => "envoyee",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        [Self::Brouillon, Self::Emise, Self::Envoyee].into_iter().find(|e| e.cle() == cle)
    }
}

/// Une facture émise ne s'émet pas deux fois, ni ne se modifie, ni ne se supprime.
pub const MESSAGE_DEJA_EMISE: &str = "Cette facture est déjà émise : elle ne change plus (seul un avoir la corrige).";
/// Seule une facture émise se marque « envoyée ».
pub const MESSAGE_PAS_EMISE: &str = "Seule une facture émise, à la version montrée, se marque envoyée.";
/// Le brouillon a changé entre la lecture et l'émission.
pub const MESSAGE_PERIME_FACTURE: &str = "Cette facture a changé entre-temps : rien n'est émis. Relisez-la avant de l'émettre.";

/// L'état d'une facture du compte, sa version et le document émis qu'elle cite (aucun en brouillon).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtatDeFactureEnLigne {
    pub etat: EtatDeLaFacture,
    pub version: Version,
    pub document: Option<String>,
    /// Story 6.9 : le type que la base garde pour cette facture (facture, ou facture d'acompte) ;
    /// jamais repris de l'écran. C'est lui qui choisit la suite de références et l'avertissement.
    pub type_document: TypeDocument,
}

/// L'issue de « marquer envoyée ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueMarquage {
    Marquee(Version),
    /// Pas émise, ou plus à la version annoncée : rien n'est écrit.
    Perime,
    Absent,
}

/// Story 6.3 : la persistance de l'émission d'une facture. `emettre` : une transaction (facture
/// verrouillée, brouillon à la version annoncée, corps de l'émission de S0.19 joué — compteur,
/// scellement sous le verrou, document inséré —, facture « émise » citant son document) ; un refus de
/// sceller abandonne tout, aucune référence consommée.
pub trait EmissionFactures {
    async fn emettre<F>(&self, compte: &str, id: &str, depuis: Version, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>;

    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatDeFactureEnLigne>, RepoError>;

    /// L'état de chaque facture du compte, par identifiant, avec la référence de son document.
    async fn etats(&self, compte: &str) -> Result<Vec<(String, EtatDeLaFacture, Option<String>)>, RepoError>;

    async fn marquer_envoyee(&self, compte: &str, id: &str, depuis: Version) -> Result<IssueMarquage, RepoError>;
}

#[cfg(test)]
mod tests_emission {
    use super::*;

    #[test] // 6.3 @happy — les trois états se lisent par leur clé
    fn happy_etats_lus_par_leur_cle() {
        for e in [EtatDeLaFacture::Brouillon, EtatDeLaFacture::Emise, EtatDeLaFacture::Envoyee] {
            assert_eq!(EtatDeLaFacture::lire(e.cle()), Some(e));
        }
    }

    #[test] // 6.3 @negative — un état inconnu n'est pas lu (pas de retour silencieux en brouillon)
    fn negative_etat_inconnu() {
        assert_eq!(EtatDeLaFacture::lire("annulee"), None);
        assert_eq!(EtatDeLaFacture::lire(""), None);
    }

    #[test] // 6.3 @edge — la casse compte : « EMISE » n'est pas un état
    fn edge_casse() {
        assert_eq!(EtatDeLaFacture::lire("EMISE"), None);
    }
}
