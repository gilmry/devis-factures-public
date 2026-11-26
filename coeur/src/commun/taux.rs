//! `Taux` : un pourcentage en décimal exact (5,5 % ; 5,3637 %), jusqu'à 6 décimales (ADR-016,
//! point 4). **Il ne se construit que depuis un profil** (et dans les tests) : aucun constructeur
//! public.
use super::arithmetique::{ecrire_decimal, lire_decimal};
use super::ErreurCommun;
use std::fmt;

pub(crate) const TAUX_DECIMALES: usize = 6;
/// Borne technique : moins de 1 000 % (trois chiffres avant la virgule).
pub(crate) const TAUX_CHIFFRES_ENTIERS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Taux {
    mantisse: u64,
    echelle: u8,
}

impl Taux {
    /// Réservé au chargement d'un profil (module `profil`) et aux tests du cœur.
    pub(crate) fn depuis_profil(texte: &str) -> Result<Self, ErreurCommun> {
        let (mantisse, echelle) = lire_decimal(texte, TAUX_CHIFFRES_ENTIERS, usize::MAX).map_err(|_| ErreurCommun::TauxMalForme)?;
        if echelle as usize > TAUX_DECIMALES {
            return Err(ErreurCommun::TauxHorsEchelle);
        }
        Ok(Self { mantisse, echelle })
    }

    /// Le pourcentage vaut `mantisse / 10^echelle`.
    pub fn mantisse(&self) -> u64 {
        self.mantisse
    }
    pub fn echelle(&self) -> u8 {
        self.echelle
    }
}

impl fmt::Display for Taux {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ecrire_decimal(self.mantisse, self.echelle, f)
    }
}
