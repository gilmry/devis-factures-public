//! Écriture canonique de l'instantané (S0.19) : un JSON écrit par le cœur lui-même, sans
//! bibliothèque (ADR-016, point 6 bis), dans un ordre de champs **fixé par le code** et sans espace.
//! Le même instantané donne toujours les mêmes octets : c'est sur eux que porte l'empreinte du
//! contenu. Aucun nombre flottant : un décimal s'écrit en texte.

/// Une valeur de l'instantané.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum J {
    Nul,
    Booleen(bool),
    Entier(i64),
    Texte(String),
    Liste(Vec<J>),
    /// Les champs, dans l'ordre où le code les écrit.
    Objet(Vec<(&'static str, J)>),
}

impl J {
    pub fn texte(t: &str) -> J {
        J::Texte(t.to_string())
    }

    pub fn option_texte(t: Option<&str>) -> J {
        t.map_or(J::Nul, J::texte)
    }

    pub fn option_entier(n: Option<i64>) -> J {
        n.map_or(J::Nul, J::Entier)
    }

    /// Écrit la valeur, sans espace.
    pub fn ecrire(&self) -> String {
        let mut s = String::new();
        self.ecrire_dans(&mut s);
        s
    }

    fn ecrire_dans(&self, s: &mut String) {
        match self {
            J::Nul => s.push_str("null"),
            J::Booleen(b) => s.push_str(if *b { "true" } else { "false" }),
            J::Entier(n) => s.push_str(&n.to_string()),
            J::Texte(t) => ecrire_texte(t, s),
            J::Liste(l) => {
                s.push('[');
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    v.ecrire_dans(s);
                }
                s.push(']');
            }
            J::Objet(champs) => {
                s.push('{');
                for (i, (k, v)) in champs.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    ecrire_texte(k, s);
                    s.push(':');
                    v.ecrire_dans(s);
                }
                s.push('}');
            }
        }
    }
}

/// Chaîne JSON : guillemet, barre oblique inverse et caractères de contrôle échappés ; le reste
/// (accents compris) tel quel, en UTF-8.
fn ecrire_texte(t: &str, s: &mut String) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
}

#[cfg(test)]
mod tests {
    use super::J;

    #[test] // @happy — ordre des champs gardé, aucun espace
    fn happy_ordre_et_forme() {
        let v = J::Objet(vec![("b", J::Entier(-3)), ("a", J::Liste(vec![J::Nul, J::Booleen(true), J::texte("é")]))]);
        assert_eq!(v.ecrire(), r#"{"b":-3,"a":[null,true,"é"]}"#);
    }

    #[test] // @security — guillemets, barres et contrôles échappés : un texte ne casse pas la forme
    fn security_echappement() {
        assert_eq!(J::texte("a\"b\\c\nd\u{1}").ecrire(), r#""a\"b\\c\nd\u0001""#);
    }

    #[test] // @edge — vide
    fn edge_vides() {
        assert_eq!(J::Objet(vec![]).ecrire(), "{}");
        assert_eq!(J::Liste(vec![]).ecrire(), "[]");
        assert_eq!(J::texte("").ecrire(), "\"\"");
    }
}
