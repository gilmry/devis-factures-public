//! Avertissement de non-certification (story 6.10 ; ADR-016, point 6) : le port de la **trace**
//! « avertissement montré ». La règle (quel document, quel état du dispositif, quel texte) est dans
//! le cœur (`coeur::emission::avertissement_d_emission`) ; elle est reprise ici, jamais recopiée.
//!
//! La trace est écrite **par le service**, quand il montre l'avertissement avant la confirmation
//! d'une émission ; l'émission relit le texte montré pour ce document et le donne au cœur, qui le
//! compare au texte du jour (révisé depuis : refusé, à remontrer). L'écran ne l'écrit jamais : il
//! demande l'avertissement, puis confirme ; aucun texte ne vient de lui.
pub use coeur::emission::{avertissement_d_emission, etat_raccordement, EtatRaccordement, TexteEcrit};

use crate::RepoError;

/// Port de la trace « avertissement montré », une par (compte, document à émettre).
pub trait DepotAvertissements {
    /// Garde le texte montré pour le document `sujet` du compte (le remplace s'il avait déjà été
    /// montré : c'est le dernier qui vaut), avec l'heure du service.
    async fn presenter(&self, compte: &str, sujet: &str, texte: &str) -> Result<(), RepoError>;

    /// Le dernier texte montré pour ce document du compte ; aucun : jamais montré (ou d'un autre).
    async fn lire(&self, compte: &str, sujet: &str) -> Result<Option<String>, RepoError>;
}
