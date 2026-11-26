//! Paiements reçus (story 6.6 ; FR-055, part « paiement » ; NF-11).
//!
//! Le professionnel note chaque somme reçue pour une facture **émise** : sa date, sa somme, son
//! **moyen** pris dans la liste du profil (P10, lue par le cœur à la date du paiement) et une note.
//! Le paiement **s'ajoute** aux paiements de la facture, qui ne change pas. Rien ne s'efface : un
//! paiement erroné se **contre-passe** (un paiement de somme opposée qui le cite, daté du jour).
//!
//! - La somme suit la forme d'un prix (G1) : entier d'unités mineures, décimales de la monnaie de la
//!   facture, jamais arrondie ([`crate::devis::analyser_montant`]) ; nulle ou négative : refusée.
//! - La date est réelle (AAAA-MM-JJ) et n'est pas dans l'avenir (au fuseau du profil, P14).
//! - Un paiement qui fait dépasser le net à payer attendu (trop-perçu) est **accepté**, avec un
//!   avertissement (proposition du PM).
//!
//! Aucun moyen, aucune monnaie ni aucun libellé n'est écrit ici : tout vient du profil et de
//! l'instantané de la facture.
pub use coeur::paiement::DroitNe;
use coeur::commun::DateCalendaire;

use crate::devis::{analyser_montant, RefusMontant};
use crate::factures::EtatDeLaFacture;
use crate::RepoError;

/// Longueur maximale d'une note de paiement.
pub const NOTE_MAX: usize = 300;

pub const MESSAGE_DATE: &str = "La date du paiement doit être une date réelle, écrite AAAA-MM-JJ.";
pub const MESSAGE_DATE_FUTURE: &str = "La date du paiement ne peut pas être dans l'avenir.";
pub const MESSAGE_SOMME: &str = "La somme reçue doit être un nombre, sans signe ni pourcentage.";
pub const MESSAGE_SOMME_POSITIVE: &str = "La somme reçue doit être supérieure à zéro.";
pub const MESSAGE_SOMME_FINE: &str = "La somme reçue a plus de décimales que la monnaie de la facture n'en compte.";
pub const MESSAGE_SOMME_GRANDE: &str = "La somme reçue est trop grande.";
pub const MESSAGE_MOYEN: &str = "Le moyen de paiement n'est pas l'un de ceux que nomme la règle de votre pays.";
pub const MESSAGE_SANS_MOYEN: &str = "La règle de votre pays ne nomme encore aucun moyen de paiement : aucun paiement ne peut être noté.";
pub const MESSAGE_NOTE: &str = "La note fait au plus 300 caractères.";
/// Un paiement ne se note que sur une facture émise.
pub const MESSAGE_PAS_EMISE: &str = "Seule une facture émise reçoit un paiement : émettez-la d'abord.";
/// Trop-perçu : accepté, avec cet avertissement.
pub const MESSAGE_TROP_PERCU: &str = "Les paiements notés dépassent le net à payer attendu : vérifiez la somme, ou contre-passez le paiement erroné.";
pub const MESSAGE_DEJA_CONTRE_PASSE: &str = "Ce paiement est déjà contre-passé.";
/// L'identifiant d'un paiement (tiré par l'écran, la demande est rejouable).
pub const MESSAGE_IDENTIFIANT: &str = "L'identifiant du paiement doit être un UUID, et ne servir qu'à ce paiement.";
/// 6.4 : une facture couverte par ses avoirs ne reçoit plus de paiement.
pub const MESSAGE_ANNULEE: &str = "Cette facture est annulée : ses avoirs couvrent tout son montant, elle ne reçoit plus de paiement.";
pub const MESSAGE_CONTRE_PASSATION: &str = "Une contre-passation ne se contre-passe pas : notez un nouveau paiement.";

/// Ce que l'écran envoie pour noter un paiement. Aucun calcul de l'écran n'est repris.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisiePaiement {
    pub date: String,
    pub somme: String,
    pub moyen: String,
    pub note: Option<String>,
}

/// Ce qui règle la saisie d'un paiement : les décimales de la monnaie de la facture, les clés des
/// moyens du profil à la date du jour, la date du jour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegleDuPaiement {
    pub decimales: u8,
    pub moyens: Vec<String>,
    pub aujourd_hui: DateCalendaire,
}

/// Un paiement valide, prêt à s'ajouter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaiementValide {
    pub date: DateCalendaire,
    pub montant: i64,
    pub moyen: String,
    pub note: Option<String>,
}

/// Valide un paiement ; toutes les règles non tenues sont listées.
pub fn valider(s: &SaisiePaiement, r: &RegleDuPaiement) -> Result<PaiementValide, Vec<String>> {
    let mut regles = Vec::new();
    let date = match DateCalendaire::analyser(s.date.trim()) {
        Ok(d) if d > r.aujourd_hui => {
            regles.push(MESSAGE_DATE_FUTURE.to_string());
            None
        }
        Ok(d) => Some(d),
        Err(_) => {
            regles.push(MESSAGE_DATE.to_string());
            None
        }
    };
    let montant = match analyser_montant(s.somme.trim(), r.decimales) {
        Ok(0) => {
            regles.push(MESSAGE_SOMME_POSITIVE.to_string());
            None
        }
        Ok(m) => Some(m),
        Err(RefusMontant::Negatif) => {
            regles.push(MESSAGE_SOMME_POSITIVE.to_string());
            None
        }
        Err(RefusMontant::TropFin) => {
            regles.push(MESSAGE_SOMME_FINE.to_string());
            None
        }
        Err(RefusMontant::TropGrand) => {
            regles.push(MESSAGE_SOMME_GRANDE.to_string());
            None
        }
        Err(RefusMontant::PasUnNombre | RefusMontant::Pourcentage) => {
            regles.push(MESSAGE_SOMME.to_string());
            None
        }
    };
    if r.moyens.is_empty() {
        regles.push(MESSAGE_SANS_MOYEN.to_string());
    } else if !r.moyens.iter().any(|m| m == &s.moyen) {
        regles.push(MESSAGE_MOYEN.to_string());
    }
    let note = s.note.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(str::to_string);
    if note.as_ref().is_some_and(|n| n.chars().count() > NOTE_MAX) {
        regles.push(MESSAGE_NOTE.to_string());
    }
    match (date, montant) {
        (Some(date), Some(montant)) if regles.is_empty() => Ok(PaiementValide { date, montant, moyen: s.moyen.clone(), note }),
        _ => Err(regles),
    }
}

/// Un paiement noté (ou une contre-passation : somme opposée, `contre_passe` cite le paiement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paiement {
    pub id: String,
    pub date: String,
    pub montant: i64,
    pub moyen: String,
    pub note: Option<String>,
    pub contre_passe: Option<String>,
    pub enregistre_le: String,
    /// Story 6.13 : les droits sur l'encaissement que ce paiement a fait naître (gardés avec lui).
    pub droits: Vec<DroitNe>,
}

/// Ce qu'on ajoute : un paiement valide, ou la contre-passation d'un paiement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouveauPaiement {
    pub id: String,
    pub date: String,
    pub montant: i64,
    pub moyen: String,
    pub note: Option<String>,
    pub contre_passe: Option<String>,
    /// Story 6.13 : les droits que ce paiement fait naître, calculés par le cœur (jamais reçus de l'écran).
    pub droits: Vec<DroitNe>,
}

/// Le refus d'une contre-passation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusContrePassation {
    /// Aucun paiement de cette facture ne porte cet identifiant.
    Absent,
    /// La règle non tenue, dite.
    Refusee(&'static str),
}

/// La contre-passation du paiement `cible` parmi les paiements de la facture : somme opposée, même
/// moyen, datée de `aujourd_hui`. Une contre-passation ne se contre-passe pas ; un paiement ne se
/// contre-passe qu'une fois.
pub fn contre_passation(paiements: &[Paiement], cible: &str, id: &str, aujourd_hui: DateCalendaire) -> Result<NouveauPaiement, RefusContrePassation> {
    let p = paiements.iter().find(|p| p.id == cible).ok_or(RefusContrePassation::Absent)?;
    if p.contre_passe.is_some() {
        return Err(RefusContrePassation::Refusee(MESSAGE_CONTRE_PASSATION));
    }
    if paiements.iter().any(|x| x.contre_passe.as_deref() == Some(cible)) {
        return Err(RefusContrePassation::Refusee(MESSAGE_DEJA_CONTRE_PASSE));
    }
    Ok(NouveauPaiement { id: id.into(), date: aujourd_hui.to_string(), montant: -p.montant, moyen: p.moyen.clone(), note: None, contre_passe: Some(p.id.clone()), droits: Vec::new() })
}

/// Story 6.13 : vrai si une contre-passation cite ce paiement (ses droits sont alors annulés avec lui).
pub fn est_contre_passe(paiements: &[Paiement], id: &str) -> bool {
    paiements.iter().any(|x| x.contre_passe.as_deref() == Some(id))
}

/// Story 6.13 : les droits déjà nés sur la facture (identifiants au profil), hors ceux d'un paiement
/// contre-passé.
pub fn droits_deja_nes(paiements: &[Paiement]) -> Vec<String> {
    paiements.iter().filter(|p| !est_contre_passe(paiements, &p.id)).flat_map(|p| p.droits.iter().map(|d| d.id.clone())).collect()
}

/// La somme reçue : les paiements, moins leurs contre-passations.
pub fn total_recu(paiements: &[Paiement]) -> i64 {
    paiements.iter().map(|p| p.montant).sum()
}

/// Vrai si les paiements dépassent le net à payer attendu (inconnu : jamais).
pub fn trop_percu(paiements: &[Paiement], attendu: Option<i64>) -> bool {
    attendu.is_some_and(|a| total_recu(paiements) > a)
}

/// Une facture vue pour l'encaisser, depuis son instantané : son document émis, le code du profil
/// qui l'a scellée, sa monnaie et ses décimales, le net à payer attendu (le total dû sans retenue ;
/// `None` : non calculé, G7) et son total toutes taxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactureAEncaisser {
    pub document_id: String,
    pub profil: String,
    pub monnaie: String,
    pub decimales: u8,
    pub attendu: Option<i64>,
    pub total_toutes_taxes: Option<i64>,
}

/// L'état d'une facture pour ses paiements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FacturePourPaiement {
    /// Un brouillon : aucun paiement.
    Brouillon,
    /// Une facture émise (ou envoyée).
    Emise { etat: EtatDeLaFacture, facture: FactureAEncaisser },
}

/// L'issue d'un ajout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueAjout {
    Ajoute(Paiement),
    /// Le paiement cité est déjà contre-passé (une autre écriture est passée entre-temps).
    DejaContrePasse,
    /// L'identifiant (tiré par l'écran, la demande est rejouable) porte déjà un autre paiement.
    IdentifiantPris,
    /// 6.4 : la facture est couverte par ses avoirs (contrôlé sous le verrou de la facture).
    FactureCouverte,
}

/// Port des paiements : la table en ajout seul (`paiement`), dans la transaction du propriétaire.
pub trait DepotPaiements {
    /// La facture `id` (le brouillon et son émission) ; `None` : absente, ou d'un autre compte.
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourPaiement>, RepoError>;
    /// Les paiements du document émis, le plus ancien d'abord (date, puis ordre d'écriture).
    async fn paiements(&self, compte: &str, document: &str) -> Result<Vec<Paiement>, RepoError>;
    /// Ajoute un paiement au document émis ; une contre-passation déjà faite : `DejaContrePasse`.
    /// Rejouée (même identifiant, même document, même somme, même moyen, même paiement cité) : le
    /// paiement déjà écrit, rien de plus ; même identifiant pour un autre paiement : `IdentifiantPris`.
    async fn ajouter(&self, compte: &str, document: &str, monnaie: &str, nouveau: &NouveauPaiement) -> Result<IssueAjout, RepoError>;
}

// --- Story 6.7 : l'état de paiement, déduit, jamais gardé ---------------------------------------

/// L'état de paiement d'une facture émise (6.7 ; défaut de produit, ADR-016 point 2) : il se déduit
/// en comparant la somme reçue (paiements moins contre-passations) au **net à payer attendu** de
/// l'instantané (le total dû s'il n'y a pas de retenue). Il n'est jamais gardé, jamais saisi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDePaiement {
    NonPayee,
    /// Payée en partie : le reste dû (positif).
    EnPartie { reste: i64 },
    /// Payée : l'attendu est atteint ; `trop_percu` : ce qui le dépasse (zéro : paiement pile).
    Payee { trop_percu: i64 },
}

impl EtatDePaiement {
    /// L'état d'une facture dont l'attendu est `attendu` et la somme reçue `recu`. Attendu non calculé
    /// (une valeur « non renseignée », G7) : aucun état, la facture est laissée de côté.
    pub fn de(attendu: Option<i64>, recu: i64) -> Option<Self> {
        let a = attendu?;
        Some(if recu >= a {
            EtatDePaiement::Payee { trop_percu: recu - a }
        } else if recu <= 0 {
            EtatDePaiement::NonPayee
        } else {
            EtatDePaiement::EnPartie { reste: a - recu }
        })
    }

    pub fn cle(&self) -> &'static str {
        match self {
            Self::NonPayee => "non_payee",
            Self::EnPartie { .. } => "payee_en_partie",
            Self::Payee { .. } => "payee",
        }
    }

    /// Le reste dû (zéro une fois payée).
    pub fn reste(&self, attendu: i64) -> i64 {
        match self {
            Self::NonPayee => attendu,
            Self::EnPartie { reste } => *reste,
            Self::Payee { .. } => 0,
        }
    }

    /// Une facture non payée ou payée en partie attend une action (accueil, FR-060).
    pub fn attend(&self) -> bool {
        !matches!(self, Self::Payee { .. })
    }
}

#[cfg(test)]
mod tests;
