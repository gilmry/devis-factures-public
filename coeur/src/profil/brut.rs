//! Valeur brute lue d'un fichier de profil, avant validation : l'arbre d'un TOML restreint.
//! Aucun nombre flottant : un nombre à virgule s'écrit en texte et se lit en décimal exact.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Brut {
    Texte(String),
    Entier(i64),
    Booleen(bool),
    Liste(Vec<Brut>),
    Table(BTreeMap<String, Brut>),
}

impl Brut {
    pub fn table(&self) -> Option<&BTreeMap<String, Brut>> {
        match self {
            Brut::Table(t) => Some(t),
            _ => None,
        }
    }
    pub fn texte(&self) -> Option<&str> {
        match self {
            Brut::Texte(t) => Some(t),
            _ => None,
        }
    }
    pub fn entier(&self) -> Option<i64> {
        match self {
            Brut::Entier(n) => Some(*n),
            _ => None,
        }
    }
    pub fn booleen(&self) -> Option<bool> {
        match self {
            Brut::Booleen(b) => Some(*b),
            _ => None,
        }
    }
    pub fn liste(&self) -> Option<&[Brut]> {
        match self {
            Brut::Liste(l) => Some(l),
            _ => None,
        }
    }
    /// Champ d'une table (`None` si ce n'est pas une table ou si le champ manque).
    pub fn champ(&self, nom: &str) -> Option<&Brut> {
        self.table().and_then(|t| t.get(nom))
    }
}
