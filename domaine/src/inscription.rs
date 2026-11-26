//! Inscription libre, adresse confirmée avant d'entrer (story 1.1, ADR-005 et ADR-010) — **Rust
//! pur**. Neuf : Carnet n'a que des comptes invités. Ce module porte les **règles** ; l'adaptateur
//! les applique dans une seule transaction (compte en attente, lien, dépôt du message).
//!
//! - Une demande d'inscription répond **toujours la même chose** ; ce qui part dépend de l'adresse :
//!   aucun compte ou un compte en attente, un lien de confirmation ; un compte actif, un message qui
//!   le dit et propose « mot de passe oublié » ; aucun second compte n'est créé.
//! - **Garde-fou de l'inscription ouverte**, compté en base dans la file des courriels : au plus un
//!   message par adresse toutes les 15 minutes, et cinq par 24 heures (ADR-005, amendement 2). Au
//!   delà, la réponse reste la même et rien ne part.
//! - Un compte en attente n'a accès à rien et ne garde que son adresse ; il est effacé quand son
//!   lien est échu (24 heures), sans avoir été suivi.
#![allow(async_fn_in_trait)]

use crate::identite::{Adresse, EtatCompte};
use crate::RepoError;

/// Deux messages d'inscription pour une même adresse sont espacés d'au moins 15 minutes (défaut de
/// l'ADR-005 ; réglage en vigueur : `crate::reglages`, E68).
pub const ENVOI_ESPACEMENT_S: i64 = crate::reglages::ReglagesIdentite::ADR_005.envoi_espacement_s;
/// Au plus cinq messages d'inscription par adresse sur 24 heures glissantes (défaut, idem).
pub const ENVOIS_PAR_JOUR: usize = crate::reglages::ReglagesIdentite::ADR_005.envois_par_jour;
pub const JOUR_S: i64 = 24 * 3600;

/// Le message d'inscription peut-il partir maintenant, vu les moments (secondes) où les précédents
/// ont été déposés pour cette adresse ? Les dépôts de plus de 24 heures ne comptent plus.
pub fn envoi_permis(deposes: &[i64], maintenant: i64) -> bool {
    let r = crate::reglages::identite();
    let recents: Vec<i64> = deposes.iter().copied().filter(|&d| d > maintenant - JOUR_S).collect();
    recents.len() < r.envois_par_jour && recents.iter().all(|&d| maintenant - d >= r.envoi_espacement_s)
}

/// Ce qu'une demande d'inscription fait partir, selon l'état du compte de l'adresse (créé « en
/// attente » s'il n'existait pas) et le garde-fou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Un lien de confirmation (compte en attente, neuf ou non).
    EnvoyerConfirmation,
    /// Un message « un compte existe déjà », sans lien (compte actif).
    EnvoyerCompteExistant,
    /// Rien : garde-fou atteint (ou compte fermé, qui n'a plus d'adresse : cas impossible).
    Rien,
}

pub fn decider(etat: EtatCompte, deposes: &[i64], maintenant: i64) -> Decision {
    if !envoi_permis(deposes, maintenant) {
        return Decision::Rien;
    }
    match etat {
        EtatCompte::EnAttente => Decision::EnvoyerConfirmation,
        EtatCompte::Actif => Decision::EnvoyerCompteExistant,
        EtatCompte::Ferme => Decision::Rien,
    }
}

/// Issue d'une demande, pour l'appelant : l'identifiant du message déposé (à envoyer aussitôt), ou
/// rien. Elle ne sort jamais vers l'écran, qui reçoit toujours la même réponse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueDemande {
    Deposee(String),
    Freinee,
}

/// Port de l'inscription. Chaque opération est **une seule écriture atomique** côté adaptateur.
pub trait Inscriptions {
    /// Pose (ou retrouve) le compte de l'adresse, verrouillé le temps de la décision ; efface d'abord
    /// un compte en attente dont le lien est échu ; applique [`decider`] sur les dépôts de l'adresse ;
    /// selon la décision, crée un lien de confirmation (valable jusqu'à `lien_expire_le`, les liens
    /// précédents de ce compte cessent de valoir) et dépose le message de gabarit fixe.
    async fn demander(&self, adresse: &Adresse, base: &str, maintenant: i64, lien_expire_le: i64) -> Result<IssueDemande, RepoError>;
    /// Consomme un lien de confirmation (une seule fois) et active son compte **en attente** avec
    /// l'empreinte du mot de passe choisi. Rend le compte activé, ou rien (lien inconnu, échu, déjà
    /// utilisé, ou compte qui n'est plus en attente).
    async fn activer(&self, secret: &str, empreinte: &str, maintenant: i64) -> Result<Option<String>, RepoError>;
    /// Efface les comptes en attente dont aucun lien de confirmation ne vaut plus (créés depuis plus
    /// de 24 heures) ; rend leur nombre.
    async fn effacer_en_attente_echus(&self, maintenant: i64) -> Result<u64, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_000_000;

    #[test] // @happy — aucun dépôt : le message part ; compte en attente → lien, compte actif → « un compte existe »
    fn decisions() {
        assert!(envoi_permis(&[], T));
        assert_eq!(decider(EtatCompte::EnAttente, &[], T), Decision::EnvoyerConfirmation);
        assert_eq!(decider(EtatCompte::Actif, &[], T), Decision::EnvoyerCompteExistant);
    }

    #[test] // @negative — un message il y a moins de 15 minutes : rien ne part, quel que soit l'état
    fn espacement() {
        for etat in [EtatCompte::EnAttente, EtatCompte::Actif] {
            assert_eq!(decider(etat, &[T - 60], T), Decision::Rien);
        }
        assert_eq!(decider(EtatCompte::Ferme, &[], T), Decision::Rien);
    }

    #[test] // @edge — bornes : 15 minutes pile, cinq sur 24 heures, un dépôt de plus de 24 heures ne compte plus
    fn bornes() {
        assert!(!envoi_permis(&[T - ENVOI_ESPACEMENT_S + 1], T));
        assert!(envoi_permis(&[T - ENVOI_ESPACEMENT_S], T));
        let cinq: Vec<i64> = (1..=5).map(|i| T - i * 3600).collect();
        assert!(!envoi_permis(&cinq, T), "un sixième en 24 heures");
        assert!(envoi_permis(&cinq[..4], T), "un cinquième en 24 heures");
        let vieux: Vec<i64> = (0..10).map(|i| T - JOUR_S - i).collect();
        assert!(envoi_permis(&vieux, T));
        assert!(!envoi_permis(&[T - JOUR_S + 1, T - 2 * 3600, T - 3 * 3600, T - 4 * 3600, T - 5 * 3600], T));
    }

    #[test] // @security — au plafond, l'issue ne dit rien de l'adresse : la même décision, compte ou non
    fn plafond_muet() {
        let pleins: Vec<i64> = (1..=5).map(|i| T - i * 1000).collect();
        assert_eq!(decider(EtatCompte::EnAttente, &pleins, T), decider(EtatCompte::Actif, &pleins, T));
        assert_eq!(decider(EtatCompte::Actif, &pleins, T), Decision::Rien);
    }
}
