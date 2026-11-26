//! `QuantiteExacte` : décimal exact, strictement positif (défaut « ligne de devis »), jamais
//! arrondi ; au plus 9 chiffres avant la virgule et 6 après (bornes techniques).
use super::arithmetique::{ecrire_decimal, lire_decimal, Lecture};
use super::ErreurCommun;
use std::fmt;

pub(crate) const QUANTITE_CHIFFRES_ENTIERS: usize = 9;
pub(crate) const QUANTITE_DECIMALES: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuantiteExacte {
    mantisse: u64,
    echelle: u8,
}

impl QuantiteExacte {
    /// Accepte « 12 », « 12,5 » ou « 12.500 » ; la relecture rend les mêmes chiffres (séparateur
    /// « . »), zéros de la fraction compris.
    pub fn analyser(texte: &str) -> Result<Self, ErreurCommun> {
        let t = texte.trim();
        if let Some(reste) = t.strip_prefix('-') {
            return match lire_decimal(reste, usize::MAX, usize::MAX) {
                Ok(_) | Err(Lecture::HorsBornes) => Err(ErreurCommun::QuantiteNegative),
                Err(Lecture::MalForme) => Err(ErreurCommun::QuantiteMalFormee),
            };
        }
        let (mantisse, echelle) = lire_decimal(t, QUANTITE_CHIFFRES_ENTIERS, QUANTITE_DECIMALES).map_err(|e| match e {
            Lecture::MalForme => ErreurCommun::QuantiteMalFormee,
            Lecture::HorsBornes => ErreurCommun::QuantiteHorsBornes,
        })?;
        if mantisse == 0 {
            return Err(ErreurCommun::QuantiteNulle);
        }
        Ok(Self { mantisse, echelle })
    }

    pub fn mantisse(&self) -> u64 {
        self.mantisse
    }
    pub fn echelle(&self) -> u8 {
        self.echelle
    }
}

impl fmt::Display for QuantiteExacte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ecrire_decimal(self.mantisse, self.echelle, f)
    }
}
