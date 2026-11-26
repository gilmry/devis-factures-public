//! Écritures sûres (S0.12, ADR-009) : le port de persistance d'une donnée **versionnée** et
//! **créée sous un identifiant tiré par l'écran**. Rien n'est écrasé, rien n'est créé deux fois.
//!
//! Chaque opération est vue **du seul compte donné** : la clé d'une donnée est le couple (compte,
//! identifiant). Un identifiant d'un autre compte n'existe pas pour ce compte : il ne se lit pas,
//! ne s'écrase pas, ne se heurte à rien (même réponse que s'il n'existait pas). La preuve sur la
//! base réelle (écriture conditionnelle, deux requêtes simultanées) vient avec les deux premières
//! données qui s'en servent (2.1 : version ; 3.1 : création rejouable).
use coeur::commun::Identifiant;

use crate::version::Version;
use crate::RepoError;

/// Identifiant de création tiré par l'écran : un UUID sous sa forme textuelle à tirets, normalisé en
/// minuscules ; c'est `coeur::commun::Identifiant` (décision E12 de l'architecture v0.9 : le domaine
/// reprend le cœur, une règle s'écrit une fois), sous le nom que lui donne l'écriture sûre.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdentifiantDeCreation(Identifiant);

impl IdentifiantDeCreation {
    pub fn analyser(texte: &str) -> Option<Self> {
        Identifiant::analyser(texte).ok().map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Une donnée et la version sous laquelle elle est en ligne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versionnee<T> {
    pub donnee: T,
    pub version: Version,
}

/// Issue d'une insertion sous un identifiant donné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Insertion<T> {
    /// L'identifiant était libre pour ce compte : la donnée est créée, en version initiale.
    Inseree(Versionnee<T>),
    /// L'identifiant est déjà pris pour ce compte : rien n'est écrit ; voici ce qui est en ligne.
    DejaLa(Versionnee<T>),
}

/// Issue d'un remplacement conditionnel (« seulement si la version en ligne est celle-ci »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remplacement<T> {
    /// La version en ligne était celle annoncée : la donnée est remplacée, sa version monte d'un cran.
    Remplacee(Versionnee<T>),
    /// La version en ligne a changé : rien n'est écrit ; voici la version en ligne.
    Perimee(Versionnee<T>),
    /// Aucune donnée sous cet identifiant pour ce compte (jamais créée, supprimée, ou d'un autre compte).
    Absente,
}

/// Port d'une donnée versionnée. L'insertion et le remplacement sont **atomiques** : deux appels
/// simultanés depuis la même version ne passent pas tous les deux.
pub trait DepotVersionne<T> {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &T) -> Result<Insertion<T>, RepoError>;
    async fn remplacer_si_version(
        &self,
        compte: &str,
        id: &str,
        depuis: Version,
        donnee: &T,
    ) -> Result<Remplacement<T>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — un UUID à tirets est accepté, normalisé en minuscules
    fn happy_identifiant_de_creation() {
        let id = IdentifiantDeCreation::analyser("0190F3A2-7B1C-7D4E-8F00-0123456789AB").unwrap();
        assert_eq!(id.as_str(), "0190f3a2-7b1c-7d4e-8f00-0123456789ab");
    }

    #[test] // @negative — identifiant mal formé : refusé
    fn negative_identifiant_mal_forme() {
        for t in ["", "42", "0190f3a2-7b1c-7d4e-8f00-0123456789a", "0190f3a2_7b1c_7d4e_8f00_0123456789ab",
                  "0190f3a2-7b1c-7d4e-8f00-0123456789ag", "0190f3a2-7b1c-7d4e-8f00-0123456789abc"] {
            assert!(IdentifiantDeCreation::analyser(t).is_none(), "{t}");
        }
    }
}
