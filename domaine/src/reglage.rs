//! Pays, régime et déclarations de l'entreprise (story 2.2, FR-011 ; ADR-016, point 9 : « l'utilisateur
//! choisit son pays et son régime, et fait ses déclarations ; rien d'autre ») — **Rust pur**. Ce module
//! ne connaît **aucun pays** : un pays est le code d'un profil du catalogue, un régime et une
//! déclaration sont des clés de ce profil (P3, P5). Il ne vérifie que leur forme ; leur appartenance
//! au profil est vérifiée par le cas d'usage, contre le catalogue (port `CatalogueProfils` du cœur).
//! Aucun taux, aucune mention, aucune monnaie ne se saisit : ils sont lus du profil.
//!
//! Le réglage vit sur la ligne de l'entreprise (une par compte, 2.1), avec **sa propre version** :
//! l'identité et le réglage se saisissent séparément, sans se mettre en conflit l'un l'autre ; une
//! écriture du réglage partie d'une version périmée est refusée (ADR-009).
#![allow(async_fn_in_trait)]

use crate::ecriture::{Remplacement, Versionnee};
use crate::version::Version;
use crate::RepoError;

/// Longueur maximale d'une clé de profil (régime, déclaration) : borne technique, pas une valeur.
pub const CLE_MAX: usize = 64;

pub const MESSAGE_PAYS: &str = "Le pays est le code d'un profil : deux lettres capitales.";
pub const MESSAGE_REGIME: &str = "Le régime est obligatoire, et c'est une clé du profil.";
pub const MESSAGE_DECLARATION: &str = "Une déclaration est une clé du profil.";
pub const MESSAGE_DOUBLON: &str = "Une déclaration n'est faite qu'une fois.";

/// Le pays, le régime et les déclarations choisis : valides **dans leur forme**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReglageFiscal {
    pays: String,
    regime: String,
    declarations: Vec<String>,
}

fn est_cle(s: &str) -> bool {
    !s.is_empty() && s.len() <= CLE_MAX && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl ReglageFiscal {
    /// Toutes les règles non tenues sont listées. L'ordre des déclarations est celui de la saisie.
    pub fn new(pays: &str, regime: &str, declarations: &[String]) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        if pays.len() != 2 || !pays.bytes().all(|b| b.is_ascii_uppercase()) {
            regles.push(MESSAGE_PAYS.to_string());
        }
        if !est_cle(regime) {
            regles.push(MESSAGE_REGIME.to_string());
        }
        if declarations.iter().any(|d| !est_cle(d)) {
            regles.push(MESSAGE_DECLARATION.to_string());
        }
        let mut vues: Vec<&String> = Vec::new();
        for d in declarations {
            if vues.contains(&d) {
                regles.push(MESSAGE_DOUBLON.to_string());
                break;
            }
            vues.push(d);
        }
        if regles.is_empty() {
            Ok(Self { pays: pays.into(), regime: regime.into(), declarations: declarations.to_vec() })
        } else {
            Err(regles)
        }
    }

    /// Relit un réglage gardé en base, sans revalider (« Pourquoi réversible »).
    pub fn relu(pays: String, regime: String, declarations: Vec<String>) -> Self {
        Self { pays, regime, declarations }
    }

    pub fn pays(&self) -> &str {
        &self.pays
    }
    pub fn regime(&self) -> &str {
        &self.regime
    }
    pub fn declarations(&self) -> &[String] {
        &self.declarations
    }
}

/// Ce qui est en ligne pour un compte : l'entreprise existe-t-elle (sinon `None` au niveau du port),
/// et, si oui, son réglage (aucun tant que le pays n'est pas choisi) sous la version du réglage.
pub type ReglageEnLigne = Versionnee<Option<ReglageFiscal>>;

/// Port du réglage, **vu du seul compte donné** : il vit sur la ligne de l'entreprise du compte.
pub trait DepotReglages {
    /// `None` : le compte n'a pas encore décrit son entreprise.
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError>;
    /// Remplace le réglage seulement si sa version en ligne est `depuis` ; l'identité de l'entreprise
    /// et sa version ne sont pas touchées. `Absente` : aucune entreprise pour ce compte.
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test] // @happy — un pays, un régime, des déclarations, dans leur forme
    fn happy_forme() {
        let r = ReglageFiscal::new("ZZ", "regime_a", &d(&["declaration_a", "declaration_b"])).unwrap();
        assert_eq!((r.pays(), r.regime(), r.declarations().len()), ("ZZ", "regime_a", 2));
    }

    #[test] // @negative — pays mal formé, régime absent, déclaration mal formée : toutes listées
    fn negative_forme() {
        let r = ReglageFiscal::new("zz9", "", &d(&["Pas une clé"])).unwrap_err();
        assert_eq!(r, d(&[MESSAGE_PAYS, MESSAGE_REGIME, MESSAGE_DECLARATION]));
    }

    #[test] // @edge — aucune déclaration ; clé à la borne ; déclaration en double
    fn edge_bornes() {
        assert!(ReglageFiscal::new("ZZ", "r", &[]).unwrap().declarations().is_empty());
        assert!(ReglageFiscal::new("ZZ", &"r".repeat(CLE_MAX), &[]).is_ok());
        assert!(ReglageFiscal::new("ZZ", &"r".repeat(CLE_MAX + 1), &[]).is_err());
        assert_eq!(ReglageFiscal::new("ZZ", "r", &d(&["x", "x"])).unwrap_err(), d(&[MESSAGE_DOUBLON]));
    }

    #[test] // @security — un taux, un montant ou un texte libre ne passent pas pour une clé
    fn security_pas_de_valeur_saisie() {
        for v in ["19%", "<script>", "taux = 19", "x\n", "Régime"] {
            assert!(ReglageFiscal::new("ZZ", v, &[]).is_err(), "{v}");
        }
        assert!(ReglageFiscal::new("ZZ", "r", &d(&["<img src=x>"])).is_err());
    }
}
