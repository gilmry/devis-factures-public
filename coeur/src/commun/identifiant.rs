//! `Identifiant` : un UUID validé, sous sa forme textuelle à tirets, normalisé en minuscules.
use super::ErreurCommun;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identifiant(String);

impl Identifiant {
    /// Accepte `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (hexadécimal, casse indifférente).
    pub fn analyser(texte: &str) -> Result<Self, ErreurCommun> {
        let b = texte.as_bytes();
        let bonne_forme = b.len() == 36
            && b.iter().enumerate().all(|(i, c)| match i {
                8 | 13 | 18 | 23 => *c == b'-',
                _ => c.is_ascii_hexdigit(),
            });
        if !bonne_forme {
            return Err(ErreurCommun::IdentifiantMalForme);
        }
        Ok(Self(texte.to_ascii_lowercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
