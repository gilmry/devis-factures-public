//! Texte borné : le **mécanisme** (architecture v0.8.1, « Longueurs maximales des textes »). Les
//! maxima sont des constantes des modules qui construisent les champs, hors du cœur.
use super::ErreurCommun;

/// Ce qu'un champ exige : longueur maximale en caractères Unicode (après retrait des espaces de
/// tête et de fin), présence, et une seule ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegleTexte {
    pub max: usize,
    pub obligatoire: bool,
    pub une_ligne: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexteBorne(String);

impl TexteBorne {
    /// Jamais de troncature : au-delà du maximum, c'est un refus nommé.
    pub fn construire(champ: &'static str, valeur: &str, regle: RegleTexte) -> Result<Self, ErreurCommun> {
        let t = valeur.trim();
        if t.is_empty() && regle.obligatoire {
            return Err(ErreurCommun::TexteObligatoire { champ });
        }
        if regle.une_ligne && t.contains(['\n', '\r']) {
            return Err(ErreurCommun::TexteSurPlusieursLignes { champ });
        }
        if t.chars().count() > regle.max {
            return Err(ErreurCommun::TexteTropLong { champ, max: regle.max });
        }
        Ok(Self(t.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
