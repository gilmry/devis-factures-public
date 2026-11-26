//! Mot de passe oublié, et changer son mot de passe (story 1.3, ADR-005) — **Rust pur**. Ce module
//! porte les **règles** ; l'adaptateur les applique chacune en une seule transaction.
//!
//! - Une demande « mot de passe oublié » répond **toujours la même chose** ; un message ne part que
//!   pour un compte **actif** (une adresse sans compte, ou d'un compte en attente : rien ne part).
//! - **Mêmes plafonds d'envoi que l'inscription** (ADR-005, amendement 2) : au plus un message par
//!   adresse toutes les 15 minutes, cinq par 24 heures, comptés en base parmi les messages
//!   « nouveau mot de passe » de l'adresse ([`crate::inscription::envoi_permis`]).
//! - **Seul le dernier lien vaut** : une nouvelle demande retire les liens précédents du compte.
//! - Changer son mot de passe depuis « Mon compte » : l'actuel est exigé ; les **autres** sessions
//!   du compte sont fermées, celle qui fait le changement reste ouverte (FR-006).
#![allow(async_fn_in_trait)]

use crate::identite::{Adresse, EtatCompte};
use crate::inscription::envoi_permis;
use crate::RepoError;

/// Un message « nouveau mot de passe » part-il, vu l'état du compte de l'adresse (`None` : aucun
/// compte) et les dépôts précédents de ce message pour cette adresse ?
pub fn message_permis(etat: Option<EtatCompte>, deposes: &[i64], maintenant: i64) -> bool {
    etat == Some(EtatCompte::Actif) && envoi_permis(deposes, maintenant)
}

/// Port du mot de passe oublié : **une seule écriture atomique** côté adaptateur.
pub trait OublisDeMotDePasse {
    /// Lit le compte de l'adresse (verrouillé le temps de la décision), applique [`message_permis`] ;
    /// s'il est permis, retire les liens « nouveau mot de passe » précédents du compte, en crée un
    /// (valable jusqu'à `lien_expire_le`) et dépose le message de gabarit fixe. Rend l'identifiant
    /// du message déposé, ou rien : jamais vers l'écran, qui reçoit toujours la même réponse.
    async fn demander(&self, adresse: &Adresse, base: &str, maintenant: i64, lien_expire_le: i64) -> Result<Option<String>, RepoError>;
}

/// Port du changement de mot de passe d'un compte connecté.
pub trait ChangementsDeMotDePasse {
    /// L'empreinte du mot de passe actuel du compte (rien pour un compte inconnu ou sans mot de passe).
    async fn empreinte_actuelle(&self, compte_id: &str) -> Result<Option<String>, RepoError>;
    /// Nouvelle empreinte, compteur d'échecs et verrou remis à zéro, **toutes les sessions du compte
    /// fermées sauf `session_gardee`**, dans une seule écriture.
    async fn remplacer(&self, compte_id: &str, empreinte: &str, session_gardee: &str, maintenant: i64) -> Result<(), RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inscription::{ENVOI_ESPACEMENT_S, JOUR_S};

    const T: i64 = 2_000_000_000;

    #[test] // @happy — compte actif, aucun message récent : le message part
    fn happy_compte_actif() {
        assert!(message_permis(Some(EtatCompte::Actif), &[], T));
        assert!(message_permis(Some(EtatCompte::Actif), &[T - ENVOI_ESPACEMENT_S], T));
    }

    #[test] // @negative — aucun compte, compte en attente ou fermé : rien ne part
    fn negative_sans_compte_actif() {
        for etat in [None, Some(EtatCompte::EnAttente), Some(EtatCompte::Ferme)] {
            assert!(!message_permis(etat, &[], T), "{etat:?}");
        }
    }

    #[test] // @edge — mêmes plafonds que l'inscription : 15 minutes, cinq par 24 heures
    fn edge_plafonds() {
        assert!(!message_permis(Some(EtatCompte::Actif), &[T - 60], T));
        let cinq: Vec<i64> = (1..=5).map(|i| T - i * 3600).collect();
        assert!(!message_permis(Some(EtatCompte::Actif), &cinq, T));
        assert!(message_permis(Some(EtatCompte::Actif), &[T - JOUR_S], T), "un dépôt de plus de 24 heures ne compte plus");
    }

    #[test] // @security — au plafond, compte actif ou non, la décision est la même : rien ne part
    fn security_plafond_muet() {
        let pleins: Vec<i64> = (1..=5).map(|i| T - i * 1000).collect();
        assert_eq!(message_permis(Some(EtatCompte::Actif), &pleins, T), message_permis(None, &pleins, T));
    }
}
