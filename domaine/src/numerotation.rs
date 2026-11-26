//! Numérotation (story 2.3, P8 ; G1, G3) : le réglage de la forme des numéros du professionnel. Sa
//! règle (ce que le profil permet, un préfixe par type, refus de casser la suite) est dans le cœur
//! homologable (`coeur::emission::numerotation`) : reprise ici, jamais recopiée. Ce module ne porte
//! que le port de persistance, hors du cœur.
#![allow(async_fn_in_trait)]

pub use coeur::emission::numerotation::{controler_reglage, forme, reglage_permis, FormeSerie, RefusReglage, ReglageNumerotation, PREFIXE_MAX};

use crate::ecriture::{Remplacement, Versionnee};
use crate::version::Version;
use crate::RepoError;

/// Le réglage en ligne d'un compte, sous sa version. Un compte qui n'a jamais rien réglé a le
/// réglage vide (forme du socle) sous la version initiale : il n'y a pas d'état « absent ».
pub type NumerotationEnLigne = Versionnee<ReglageNumerotation>;

/// Port du réglage de la numérotation, **vu du seul compte donné**.
pub trait DepotNumerotation {
    /// Le réglage en ligne (vide, version initiale, si rien n'a été réglé).
    async fn lire(&self, compte: &str) -> Result<NumerotationEnLigne, RepoError>;
    /// Remplace le réglage seulement si sa version en ligne est `depuis` ; sinon `Perimee`, avec le
    /// réglage en ligne. Jamais `Absente` : un compte a toujours un réglage, vide au départ.
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError>;
}
