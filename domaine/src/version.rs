//! `Version` d'une donnée modifiable (S0.11) : un entier croissant, qui monte d'un cran à chaque
//! enregistrement. Reste dans `domaine`, hors du cœur homologable (architecture, Couche 1) : elle
//! sert aux écritures conditionnelles (S0.12), pas au calcul ni à l'émission.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurVersion {
    /// Une version commence à 1 : zéro n'est pas une version.
    Nulle,
    /// La version la plus haute est atteinte : elle ne peut plus monter.
    Epuisee,
}

impl Version {
    /// La version d'une donnée qui vient d'être créée.
    pub fn initiale() -> Self {
        Self(1)
    }

    /// Relit une version gardée (base, requête) ; zéro est refusé.
    pub fn depuis(valeur: u64) -> Result<Self, ErreurVersion> {
        if valeur == 0 {
            return Err(ErreurVersion::Nulle);
        }
        Ok(Self(valeur))
    }

    /// La version qui suit un enregistrement : un cran de plus, sans jamais déborder.
    pub fn suivante(self) -> Result<Self, ErreurVersion> {
        self.0.checked_add(1).map(Self).ok_or(ErreurVersion::Epuisee)
    }

    pub fn valeur(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — enregistrer fait monter la version d'un cran
    fn happy_la_version_monte_d_un_cran() {
        let v = Version::initiale();
        assert_eq!(v.valeur(), 1);
        assert_eq!(v.suivante().unwrap().valeur(), 2);
        assert_eq!(Version::depuis(41).unwrap().suivante().unwrap(), Version::depuis(42).unwrap());
    }

    #[test] // @negative
    fn negative_version_nulle_refusee() {
        assert_eq!(Version::depuis(0), Err(ErreurVersion::Nulle));
    }

    #[test] // @edge — à la borne, elle refuse au lieu de revenir à zéro
    fn edge_version_a_la_borne() {
        let v = Version::depuis(u64::MAX).unwrap();
        assert_eq!(v.suivante(), Err(ErreurVersion::Epuisee));
        assert!(Version::depuis(u64::MAX - 1).unwrap().suivante().is_ok());
    }

    #[test] // @security — l'ordre des versions est celui des entiers : une version périmée est plus petite
    fn security_une_version_perimee_est_plus_petite() {
        let v = Version::initiale();
        assert!(v < v.suivante().unwrap());
    }
}
