//! Lecture d'un fichier de profil : un **sous-ensemble strict de TOML**, écrit dans le cœur
//! (bibliothèque standard seule ; écart V2-E8). Admis : commentaires `#`, tables `[nom]`, tableaux
//! de tables `[[nom]]`, clés nues, textes entre guillemets doubles (échappements `\" \\ \n \t \r
//! \uXXXX`), entiers, booléens, listes (sur plusieurs lignes) et tables en ligne. Refusé, avec le
//! numéro de ligne : tout le reste, dont les nombres à virgule (aucun flottant) et les clés en
//! double. `verify` relit les mêmes fichiers avec la bibliothèque `tomllib` de Python : deux
//! lecteurs indépendants.
use super::brut::Brut;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurLecture {
    pub ligne: usize,
    pub motif: String,
}

impl fmt::Display for ErreurLecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ligne {} : {}", self.ligne, self.motif)
    }
}

struct Lecteur<'a> {
    c: Vec<char>,
    i: usize,
    ligne: usize,
    profondeur: usize,
    _texte: &'a str,
}

/// Imbrication maximale des listes et tables en ligne : un texte hostile ne déborde pas la pile.
const PROFONDEUR_MAX: usize = 16;

type R<T> = Result<T, ErreurLecture>;

impl<'a> Lecteur<'a> {
    fn erreur<T>(&self, motif: impl Into<String>) -> R<T> {
        Err(ErreurLecture { ligne: self.ligne, motif: motif.into() })
    }
    fn voir(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn avancer(&mut self) -> Option<char> {
        let c = self.voir()?;
        self.i += 1;
        if c == '\n' {
            self.ligne += 1;
        }
        Some(c)
    }
    fn blancs(&mut self) {
        while matches!(self.voir(), Some(' ' | '\t')) {
            self.avancer();
        }
    }
    fn commentaire(&mut self) {
        if self.voir() == Some('#') {
            while !matches!(self.voir(), None | Some('\n')) {
                self.avancer();
            }
        }
    }
    /// Blancs, commentaires et fins de ligne (dans une liste, entre deux enregistrements).
    fn vide(&mut self) {
        loop {
            self.blancs();
            self.commentaire();
            match self.voir() {
                Some('\n') => {
                    self.avancer();
                }
                Some('\r') if self.c.get(self.i + 1) == Some(&'\n') => {
                    self.avancer();
                }
                _ => break,
            }
        }
    }
    fn fin_de_ligne(&mut self) -> R<()> {
        self.blancs();
        self.commentaire();
        if self.voir() == Some('\r') {
            self.avancer();
        }
        match self.voir() {
            None => Ok(()),
            Some('\n') => {
                self.avancer();
                Ok(())
            }
            Some(c) => self.erreur(format!("caractère inattendu « {c} » en fin de ligne")),
        }
    }
    fn cle(&mut self) -> R<String> {
        let debut = self.i;
        while matches!(self.voir(), Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            self.avancer();
        }
        if self.i == debut {
            return self.erreur("clé attendue (lettres, chiffres, « _ » ou « - »)");
        }
        Ok(self.c[debut..self.i].iter().collect())
    }
    fn texte(&mut self) -> R<String> {
        self.avancer(); // guillemet ouvrant
        let mut s = String::new();
        loop {
            match self.avancer() {
                None | Some('\n') => return self.erreur("texte non fermé"),
                Some('"') => return Ok(s),
                Some('\\') => match self.avancer() {
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some(u @ ('u' | 'U')) => {
                        let n = if u == 'u' { 4 } else { 8 };
                        let hex: String = (0..n).filter_map(|_| self.avancer()).collect();
                        match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                            Some(c) if hex.len() == n => s.push(c),
                            _ => return self.erreur("échappement Unicode invalide"),
                        }
                    }
                    _ => return self.erreur("échappement inconnu"),
                },
                Some(c) => s.push(c),
            }
        }
    }
    fn nombre(&mut self) -> R<Brut> {
        let debut = self.i;
        if matches!(self.voir(), Some('+' | '-')) {
            self.avancer();
        }
        while matches!(self.voir(), Some(c) if c.is_ascii_digit() || c == '_') {
            self.avancer();
        }
        if matches!(self.voir(), Some('.' | 'e' | 'E')) {
            return self.erreur("nombre à virgule refusé : un décimal s'écrit en texte (aucun flottant)");
        }
        let brut: String = self.c[debut..self.i].iter().collect();
        let net = brut.replace('_', "");
        if brut.starts_with('_') || brut.ends_with('_') || brut.contains("__") {
            return self.erreur("entier mal formé");
        }
        net.parse::<i64>().map(Brut::Entier).or_else(|_| self.erreur(format!("entier mal formé : {brut}")))
    }
    fn valeur(&mut self) -> R<Brut> {
        if self.profondeur >= PROFONDEUR_MAX {
            return self.erreur("imbrication trop profonde");
        }
        self.profondeur += 1;
        let v = self.valeur_simple();
        self.profondeur -= 1;
        v
    }
    fn valeur_simple(&mut self) -> R<Brut> {
        match self.voir() {
            Some('"') => self.texte().map(Brut::Texte),
            Some('[') => {
                self.avancer();
                let mut l = Vec::new();
                loop {
                    self.vide();
                    if self.voir() == Some(']') {
                        self.avancer();
                        return Ok(Brut::Liste(l));
                    }
                    l.push(self.valeur()?);
                    self.vide();
                    match self.avancer() {
                        Some(',') => {}
                        Some(']') => return Ok(Brut::Liste(l)),
                        _ => return self.erreur("« , » ou « ] » attendu dans une liste"),
                    }
                }
            }
            Some('{') => {
                self.avancer();
                let mut t = BTreeMap::new();
                self.blancs();
                if self.voir() == Some('}') {
                    self.avancer();
                    return Ok(Brut::Table(t));
                }
                loop {
                    self.blancs();
                    let k = self.cle()?;
                    self.blancs();
                    if self.avancer() != Some('=') {
                        return self.erreur("« = » attendu");
                    }
                    self.blancs();
                    let v = self.valeur()?;
                    if t.insert(k.clone(), v).is_some() {
                        return self.erreur(format!("clé en double : {k}"));
                    }
                    self.blancs();
                    match self.avancer() {
                        Some(',') => {}
                        Some('}') => return Ok(Brut::Table(t)),
                        _ => return self.erreur("« , » ou « } » attendu dans une table en ligne"),
                    }
                }
            }
            Some('t') | Some('f') => {
                let mot = self.cle()?;
                match mot.as_str() {
                    "true" => Ok(Brut::Booleen(true)),
                    "false" => Ok(Brut::Booleen(false)),
                    _ => self.erreur(format!("valeur inconnue : {mot}")),
                }
            }
            Some(c) if c.is_ascii_digit() || c == '-' || c == '+' => self.nombre(),
            _ => self.erreur("valeur attendue (texte entre guillemets, entier, booléen, liste ou table)"),
        }
    }
}

/// Lit `texte` en un arbre `Brut::Table`.
pub fn lire(texte: &str) -> Result<Brut, ErreurLecture> {
    enum Cible {
        Racine,
        Table(String),
        Tableau(String),
    }
    let mut l = Lecteur { c: texte.chars().collect(), i: 0, ligne: 1, profondeur: 0, _texte: texte };
    let mut racine: BTreeMap<String, Brut> = BTreeMap::new();
    let mut cible = Cible::Racine;
    loop {
        l.vide();
        let Some(c) = l.voir() else { break };
        if c == '[' {
            l.avancer();
            let double = l.voir() == Some('[');
            if double {
                l.avancer();
            }
            l.blancs();
            let nom = l.cle()?;
            l.blancs();
            let fermeture = if double { "]]" } else { "]" };
            for attendu in fermeture.chars() {
                if l.avancer() != Some(attendu) {
                    return l.erreur(format!("« {fermeture} » attendu après [{nom}"));
                }
            }
            l.fin_de_ligne()?;
            if double {
                match racine.entry(nom.clone()).or_insert_with(|| Brut::Liste(Vec::new())) {
                    Brut::Liste(v) => v.push(Brut::Table(BTreeMap::new())),
                    _ => return l.erreur(format!("[[{nom}]] : déjà défini autrement")),
                }
                cible = Cible::Tableau(nom);
            } else {
                if racine.contains_key(&nom) {
                    return l.erreur(format!("table en double : [{nom}]"));
                }
                racine.insert(nom.clone(), Brut::Table(BTreeMap::new()));
                cible = Cible::Table(nom);
            }
            continue;
        }
        let k = l.cle()?;
        l.blancs();
        if l.avancer() != Some('=') {
            return l.erreur(format!("« = » attendu après la clé {k}"));
        }
        l.blancs();
        let v = l.valeur()?;
        l.fin_de_ligne()?;
        let table = match &cible {
            Cible::Racine => Some(&mut racine),
            Cible::Table(n) => match racine.get_mut(n) {
                Some(Brut::Table(t)) => Some(t),
                _ => None,
            },
            Cible::Tableau(n) => match racine.get_mut(n) {
                Some(Brut::Liste(v)) => match v.last_mut() {
                    Some(Brut::Table(t)) => Some(t),
                    _ => None,
                },
                _ => None,
            },
        };
        let Some(table) = table else { return l.erreur("table courante introuvable") };
        if table.insert(k.clone(), v).is_some() {
            return Err(ErreurLecture { ligne: l.ligne.saturating_sub(1).max(1), motif: format!("clé en double : {k}") });
        }
    }
    Ok(Brut::Table(racine))
}
