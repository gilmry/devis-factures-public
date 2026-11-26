//! Identifiants légaux (stories 2.4 et 3.4, FR-011 et FR-023 ; ADR-016, P5 et P6) — **Rust pur**.
//! Ce module ne connaît **aucun identifiant d'un pays** : un type d'identifiant est une **clé du
//! profil** ; il ne vérifie que la forme de la clé et la borne technique de la valeur (architecture,
//! « Longueurs maximales des textes » : 50 caractères, plafond technique seul ; le profil peut
//! resserrer, jamais élargir). L'appartenance du type au profil, son caractère obligatoire et sa
//! forme sont vérifiés par le cas d'usage, contre le profil du compte.
//!
//! Les identifiants de l'entreprise et ses références bancaires (2.4) vivent avec **leur propre
//! version** (sur la ligne de l'entreprise) : l'identité, le réglage et les identifiants se saisissent
//! dans trois blocs de la même page, sans se mettre en conflit l'un l'autre (ADR-009).
#![allow(async_fn_in_trait)]

use coeur::commun::{ErreurCommun, RegleTexte, TexteBorne};

use crate::ecriture::{Remplacement, Versionnee};
use crate::reglage::CLE_MAX;
use crate::version::Version;
use crate::RepoError;

/// Borne technique d'une valeur d'identifiant (architecture : 50 caractères).
pub const VALEUR_MAX: usize = 50;
/// Borne technique des références bancaires (choix réversible : un texte libre, sur plusieurs lignes).
pub const REFERENCES_MAX: usize = 300;
/// Au plus autant d'identifiants qu'un profil peut nommer de types : borne technique.
pub const NOMBRE_MAX: usize = 32;

pub const MESSAGE_TYPE: &str = "Le type d'un identifiant est une clé du profil.";
pub const MESSAGE_VALEUR_VIDE: &str = "Un identifiant déclaré a une valeur ; laissez-le de côté s'il est vide.";
pub const MESSAGE_VALEUR_LONGUE: &str = "Un identifiant a au plus 50 caractères.";
pub const MESSAGE_VALEUR_LIGNE: &str = "Un identifiant s'écrit sur une seule ligne.";
pub const MESSAGE_DOUBLON: &str = "Un type d'identifiant n'est déclaré qu'une fois.";
pub const MESSAGE_TROP: &str = "Trop d'identifiants.";
pub const MESSAGE_REFERENCES: &str = "Les références bancaires ont au plus 300 caractères.";

fn est_cle(s: &str) -> bool {
    !s.is_empty() && s.len() <= CLE_MAX && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Un identifiant : un type (clé du profil) et sa valeur, espaces de tête et de fin retirés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifiantLegal {
    type_: String,
    valeur: String,
}

impl IdentifiantLegal {
    pub fn new(type_: &str, valeur: &str) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        if !est_cle(type_) {
            regles.push(MESSAGE_TYPE.to_string());
        }
        let regle = RegleTexte { max: VALEUR_MAX, obligatoire: true, une_ligne: true };
        let valeur = match TexteBorne::construire("identifiant", valeur, regle) {
            Ok(t) => Some(t.as_str().to_string()),
            Err(ErreurCommun::TexteObligatoire { .. }) => {
                regles.push(MESSAGE_VALEUR_VIDE.into());
                None
            }
            Err(ErreurCommun::TexteSurPlusieursLignes { .. }) => {
                regles.push(MESSAGE_VALEUR_LIGNE.into());
                None
            }
            Err(_) => {
                regles.push(MESSAGE_VALEUR_LONGUE.into());
                None
            }
        };
        match (valeur, regles.is_empty()) {
            (Some(valeur), true) => Ok(Self { type_: type_.into(), valeur }),
            _ => Err(regles),
        }
    }

    /// Relit un identifiant gardé en base, sans revalider.
    pub fn relu(type_: String, valeur: String) -> Self {
        Self { type_, valeur }
    }
    pub fn type_(&self) -> &str {
        &self.type_
    }
    pub fn valeur(&self) -> &str {
        &self.valeur
    }
}

/// Une liste d'identifiants valides dans leur forme, sans type en double, dans l'ordre de la saisie.
pub fn liste(saisie: &[(String, String)]) -> Result<Vec<IdentifiantLegal>, Vec<String>> {
    let mut regles: Vec<String> = Vec::new();
    if saisie.len() > NOMBRE_MAX {
        return Err(vec![MESSAGE_TROP.into()]);
    }
    let mut ids = Vec::new();
    for (t, v) in saisie {
        match IdentifiantLegal::new(t, v) {
            Ok(i) => {
                if ids.iter().any(|x: &IdentifiantLegal| x.type_ == i.type_) && !regles.contains(&MESSAGE_DOUBLON.to_string()) {
                    regles.push(MESSAGE_DOUBLON.into());
                }
                ids.push(i);
            }
            Err(r) => {
                for m in r {
                    if !regles.contains(&m) {
                        regles.push(m);
                    }
                }
            }
        }
    }
    if regles.is_empty() { Ok(ids) } else { Err(regles) }
}

/// Les identifiants de l'entreprise et ses références bancaires (vides : chaîne vide).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdentifiantsEmetteur {
    identifiants: Vec<IdentifiantLegal>,
    references_bancaires: String,
}

impl IdentifiantsEmetteur {
    pub fn new(saisie: &[(String, String)], references: &str) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        let identifiants = liste(saisie).map_err(|r| regles.extend(r)).ok();
        let regle = RegleTexte { max: REFERENCES_MAX, obligatoire: false, une_ligne: false };
        let references = TexteBorne::construire("références bancaires", references, regle)
            .map_err(|_| regles.push(MESSAGE_REFERENCES.into()))
            .ok();
        match (identifiants, references, regles.is_empty()) {
            (Some(identifiants), Some(r), true) => Ok(Self { identifiants, references_bancaires: r.as_str().to_string() }),
            _ => Err(regles),
        }
    }
    pub fn relu(identifiants: Vec<IdentifiantLegal>, references_bancaires: String) -> Self {
        Self { identifiants, references_bancaires }
    }
    pub fn identifiants(&self) -> &[IdentifiantLegal] {
        &self.identifiants
    }
    pub fn references_bancaires(&self) -> &str {
        &self.references_bancaires
    }
}

pub type IdentifiantsEnLigne = Versionnee<IdentifiantsEmetteur>;

/// Port des identifiants de l'entreprise, **vu du seul compte donné**.
pub trait DepotIdentifiantsEmetteur {
    /// `None` : le compte n'a pas encore décrit son entreprise.
    async fn lire(&self, compte: &str) -> Result<Option<IdentifiantsEnLigne>, RepoError>;
    /// Remplace les identifiants et les références seulement si leur version en ligne est `depuis` ;
    /// l'identité, le réglage et leurs versions ne sont pas touchés. `Absente` : aucune entreprise.
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, i: &IdentifiantsEmetteur) -> Result<Remplacement<IdentifiantsEmetteur>, RepoError>;
}

pub const MESSAGE_QUALITE: &str = "Une qualité est une clé du profil.";
pub const MESSAGE_QUALITE_DOUBLON: &str = "Une qualité n'est déclarée qu'une fois.";

/// Les identifiants et les qualités d'un client (story 3.4, P6). Une qualité est une **clé du profil**
/// (par exemple celle qui déclenche une retenue), déclarée par le professionnel, jamais déduite.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdentifiantsClient {
    identifiants: Vec<IdentifiantLegal>,
    qualites: Vec<String>,
}

impl IdentifiantsClient {
    pub fn new(saisie: &[(String, String)], qualites: &[String]) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        let identifiants = liste(saisie).map_err(|r| regles.extend(r)).ok();
        if qualites.len() > NOMBRE_MAX {
            regles.push(MESSAGE_TROP.into());
        } else if qualites.iter().any(|q| !est_cle(q)) {
            regles.push(MESSAGE_QUALITE.into());
        } else if qualites.iter().enumerate().any(|(i, q)| qualites[..i].contains(q)) {
            regles.push(MESSAGE_QUALITE_DOUBLON.into());
        }
        match (identifiants, regles.is_empty()) {
            (Some(identifiants), true) => Ok(Self { identifiants, qualites: qualites.to_vec() }),
            _ => Err(regles),
        }
    }
    pub fn relu(identifiants: Vec<IdentifiantLegal>, qualites: Vec<String>) -> Self {
        Self { identifiants, qualites }
    }
    pub fn identifiants(&self) -> &[IdentifiantLegal] {
        &self.identifiants
    }
    pub fn qualites(&self) -> &[String] {
        &self.qualites
    }
}

pub type IdentifiantsClientEnLigne = Versionnee<IdentifiantsClient>;

/// Port des identifiants et qualités d'une fiche client, **vu du seul compte donné**. Ils ont leur
/// propre version (colonne `identifiants_version` de la fiche) : la fiche (3.3) et ce bloc se
/// saisissent sur la même page sans se mettre en conflit l'un l'autre.
pub trait DepotIdentifiantsClients {
    /// `None` : aucune fiche de ce compte sous cet identifiant. Rend aussi le type de la fiche.
    async fn lire(&self, compte: &str, client: &str) -> Result<Option<(crate::clients::TypeDeClient, IdentifiantsClientEnLigne)>, RepoError>;
    async fn remplacer_si_version(&self, compte: &str, client: &str, depuis: Version, i: &IdentifiantsClient) -> Result<Remplacement<IdentifiantsClient>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test] // @happy — des identifiants et des références, gardés tels que saisis (espaces retirés)
    fn happy_identifiants() {
        let i = IdentifiantsEmetteur::new(&s(&[("type_a", " 123 456 "), ("type_b", "B-9")]), "Banque d'essai\nCompte 42").unwrap();
        assert_eq!(i.identifiants()[0].valeur(), "123 456");
        assert_eq!(i.identifiants().len(), 2);
        assert_eq!(i.references_bancaires(), "Banque d'essai\nCompte 42");
    }

    #[test] // @negative — type mal formé, valeur vide, sur deux lignes, en double : nommés
    fn negative_forme() {
        assert_eq!(IdentifiantLegal::new("Type A", "x").unwrap_err(), vec![MESSAGE_TYPE.to_string()]);
        assert_eq!(IdentifiantLegal::new("a", "   ").unwrap_err(), vec![MESSAGE_VALEUR_VIDE.to_string()]);
        assert_eq!(IdentifiantLegal::new("a", "1\n2").unwrap_err(), vec![MESSAGE_VALEUR_LIGNE.to_string()]);
        assert_eq!(liste(&s(&[("a", "1"), ("a", "2")])).unwrap_err(), vec![MESSAGE_DOUBLON.to_string()]);
    }

    #[test] // @edge — aucun identifiant ; valeur à la borne ; au-delà ; références trop longues
    fn edge_bornes() {
        assert!(IdentifiantsEmetteur::new(&[], "").unwrap().identifiants().is_empty());
        assert!(IdentifiantLegal::new("a", &"é".repeat(VALEUR_MAX)).is_ok());
        assert_eq!(IdentifiantLegal::new("a", &"é".repeat(VALEUR_MAX + 1)).unwrap_err(), vec![MESSAGE_VALEUR_LONGUE.to_string()]);
        assert_eq!(IdentifiantsEmetteur::new(&[], &"x".repeat(REFERENCES_MAX + 1)).unwrap_err(), vec![MESSAGE_REFERENCES.to_string()]);
        let trop: Vec<(String, String)> = (0..=NOMBRE_MAX).map(|i| (format!("t{i}"), "1".to_string())).collect();
        assert_eq!(liste(&trop).unwrap_err(), vec![MESSAGE_TROP.to_string()]);
    }

    #[test] // @happy @negative @edge — qualités d'un client : des clés, sans doublon ; aucune
    fn qualites_du_client() {
        let q = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(IdentifiantsClient::new(&[], &q(&["qualite_a"])).unwrap().qualites(), q(&["qualite_a"]));
        assert!(IdentifiantsClient::new(&[], &[]).unwrap().qualites().is_empty());
        assert_eq!(IdentifiantsClient::new(&[], &q(&["Qualité A"])).unwrap_err(), q(&[MESSAGE_QUALITE]));
        assert_eq!(IdentifiantsClient::new(&[], &q(&["a", "a"])).unwrap_err(), q(&[MESSAGE_QUALITE_DOUBLON]));
    }

    #[test] // @security — un texte piégé reste un texte ; un type n'est jamais un texte libre
    fn security_texte() {
        assert_eq!(IdentifiantLegal::new("a", "<script>alert(1)</script>").unwrap().valeur(), "<script>alert(1)</script>");
        for t in ["<img>", "a b", "a;DROP", "x\n"] {
            assert!(IdentifiantLegal::new(t, "1").is_err(), "{t}");
        }
    }
}
