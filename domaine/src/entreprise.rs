//! Identité de l'entreprise (story 2.1, FR-010) — **Rust pur**. Une par compte : nom obligatoire ;
//! forme, activité, adresse, ville, téléphone et adresse électronique facultatifs. Ni pays, ni
//! régime, ni identifiants (2.2, 2.4), ni logo (S4).
//!
//! Longueurs : architecture v0.8.1, « Longueurs maximales des textes » (comptées en caractères après
//! retrait des espaces de tête et de fin ; l'adresse électronique en octets) ; jamais de troncature,
//! un refus nommé. Le mécanisme est celui du cœur (`coeur::commun::TexteBorne`, décision E12 de
//! l'architecture v0.9) ; les maxima et les phrases des refus sont ceux de ce module.
#![allow(async_fn_in_trait)]

use coeur::commun::{ErreurCommun, RegleTexte, TexteBorne};

use crate::ecriture::{Insertion, Remplacement, Versionnee};
use crate::identite::Adresse;
use crate::version::Version;
use crate::RepoError;

pub const NOM_MAX: usize = 100;
pub const FORME_MAX: usize = 100;
pub const ACTIVITE_MAX: usize = 100;
pub const ADRESSE_MAX: usize = 200;
pub const VILLE_MAX: usize = 100;
pub const TELEPHONE_MAX: usize = 30;
/// En octets (architecture : seule exception au compte en caractères).
pub const COURRIEL_MAX: usize = crate::identite::ADRESSE_MAX;

/// L'identité d'une entreprise. Les textes sont gardés tels que saisis, espaces de tête et de fin
/// retirés ; un champ facultatif vide est une chaîne vide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entreprise {
    nom: String,
    forme: String,
    activite: String,
    adresse: String,
    ville: String,
    telephone: String,
    courriel: String,
}

/// Ce que l'écran envoie, avant validation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieEntreprise {
    pub nom: String,
    pub forme: String,
    pub activite: String,
    pub adresse: String,
    pub ville: String,
    pub telephone: String,
    pub courriel: String,
}

/// Un champ texte : son libellé (dans les messages), sa borne, une seule ligne ou non.
struct Champ {
    libelle: &'static str,
    max: usize,
    une_ligne: bool,
}

fn borner(valeur: &str, champ: Champ, obligatoire: bool, erreurs: &mut Vec<String>) -> String {
    let regle = RegleTexte { max: champ.max, obligatoire, une_ligne: champ.une_ligne };
    match TexteBorne::construire(champ.libelle, valeur, regle) {
        Ok(t) => t.as_str().to_string(),
        Err(refus) => {
            erreurs.push(match refus {
                ErreurCommun::TexteObligatoire { .. } => format!("{} est obligatoire.", champ.libelle),
                ErreurCommun::TexteSurPlusieursLignes { .. } => format!("{} tient sur une seule ligne.", champ.libelle),
                _ => format!("{} : {} caractères au plus.", champ.libelle, champ.max),
            });
            valeur.trim().to_string()
        }
    }
}

impl Entreprise {
    /// Valide une saisie : **toutes** les règles non tenues sont listées, dans l'ordre des champs.
    pub fn new(s: &SaisieEntreprise) -> Result<Self, Vec<String>> {
        let mut e = Vec::new();
        let nom = borner(&s.nom, Champ { libelle: "Le nom de l'entreprise", max: NOM_MAX, une_ligne: true }, true, &mut e);
        let forme = borner(&s.forme, Champ { libelle: "La forme", max: FORME_MAX, une_ligne: true }, false, &mut e);
        let activite = borner(&s.activite, Champ { libelle: "L'activité", max: ACTIVITE_MAX, une_ligne: true }, false, &mut e);
        let adresse = borner(&s.adresse, Champ { libelle: "L'adresse", max: ADRESSE_MAX, une_ligne: false }, false, &mut e);
        let ville = borner(&s.ville, Champ { libelle: "La ville", max: VILLE_MAX, une_ligne: true }, false, &mut e);
        let telephone = borner(&s.telephone, Champ { libelle: "Le téléphone", max: TELEPHONE_MAX, une_ligne: true }, false, &mut e);
        let courriel = s.courriel.trim().to_string();
        if !courriel.is_empty() {
            if courriel.len() > COURRIEL_MAX {
                e.push(format!("L'adresse électronique : {COURRIEL_MAX} octets au plus."));
            } else if Adresse::new(&courriel).is_err() {
                e.push("L'adresse électronique de l'entreprise n'est pas valide.".to_string());
            }
        }
        if !e.is_empty() {
            return Err(e);
        }
        Ok(Self { nom, forme, activite, adresse, ville, telephone, courriel })
    }

    /// Relit une identité gardée : **sans revalidation** (architecture : une borne abaissée ne rend
    /// pas illisible une donnée plus longue ; elle se raccourcit à sa prochaine modification).
    pub fn relire(s: SaisieEntreprise) -> Self {
        let SaisieEntreprise { nom, forme, activite, adresse, ville, telephone, courriel } = s;
        Self { nom, forme, activite, adresse, ville, telephone, courriel }
    }

    pub fn nom(&self) -> &str { &self.nom }
    pub fn forme(&self) -> &str { &self.forme }
    pub fn activite(&self) -> &str { &self.activite }
    pub fn adresse(&self) -> &str { &self.adresse }
    pub fn ville(&self) -> &str { &self.ville }
    pub fn telephone(&self) -> &str { &self.telephone }
    pub fn courriel(&self) -> &str { &self.courriel }
}

/// Port de l'identité de l'entreprise : **une par compte**, la clé est le compte seul (E46). Chaque
/// opération ne voit que l'identité du compte donné. Insertion et remplacement sont atomiques :
/// deux appels simultanés depuis la même version ne passent pas tous les deux.
pub trait DepotEntreprises {
    async fn lire(&self, compte: &str) -> Result<Option<Versionnee<Entreprise>>, RepoError>;
    /// Crée l'identité du compte si elle n'existe pas ; sinon, rien n'est écrit : voici l'en ligne.
    async fn inserer_si_absente(&self, compte: &str, e: &Entreprise) -> Result<Insertion<Entreprise>, RepoError>;
    /// Remplace l'identité du compte seulement si sa version en ligne est `depuis`.
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, e: &Entreprise) -> Result<Remplacement<Entreprise>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saisie(nom: &str) -> SaisieEntreprise {
        SaisieEntreprise { nom: nom.into(), ..Default::default() }
    }

    #[test] // @happy — saisie complète : chaque champ gardé, espaces de tête et de fin retirés
    fn happy_saisie_complete() {
        let s = SaisieEntreprise {
            nom: "  Atelier Moussa ".into(),
            forme: "Entreprise individuelle".into(),
            activite: "Couture".into(),
            adresse: "Quartier Plateau\nRue 12".into(),
            ville: "Ville d'essai".into(),
            telephone: "+000 00 00 00 00".into(),
            courriel: "atelier@exemple.invalid".into(),
        };
        let e = Entreprise::new(&s).unwrap();
        assert_eq!(e.nom(), "Atelier Moussa");
        assert_eq!(e.adresse(), "Quartier Plateau\nRue 12");
        assert_eq!(e.courriel(), "atelier@exemple.invalid");
    }

    #[test] // @negative — nom vide ou fait d'espaces ; adresse électronique mal formée : tout est listé
    fn negative_nom_vide_et_courriel_mal_forme() {
        assert_eq!(Entreprise::new(&saisie("   ")), Err(vec!["Le nom de l'entreprise est obligatoire.".to_string()]));
        let s = SaisieEntreprise { courriel: "pas une adresse".into(), ..saisie("") };
        assert_eq!(Entreprise::new(&s).unwrap_err().len(), 2);
    }

    #[test] // @edge — seul le nom ; bornes exactes ; caractères accentués comptés en caractères
    fn edge_bornes_et_accents() {
        assert!(Entreprise::new(&saisie("É")).is_ok());
        assert!(Entreprise::new(&saisie(&"é".repeat(NOM_MAX))).is_ok());
        assert_eq!(
            Entreprise::new(&saisie(&"é".repeat(NOM_MAX + 1))),
            Err(vec![format!("Le nom de l'entreprise : {NOM_MAX} caractères au plus.")])
        );
        let s = SaisieEntreprise { telephone: "1".repeat(TELEPHONE_MAX + 1), adresse: "a".repeat(ADRESSE_MAX), ..saisie("x") };
        assert_eq!(Entreprise::new(&s).unwrap_err(), vec![format!("Le téléphone : {TELEPHONE_MAX} caractères au plus.")]);
        let s = SaisieEntreprise { ville: "Ligne\nautre".into(), ..saisie("x") };
        assert_eq!(Entreprise::new(&s).unwrap_err(), vec!["La ville tient sur une seule ligne.".to_string()]);
        let long = format!("{}@exemple.invalid", "a".repeat(COURRIEL_MAX));
        assert!(Entreprise::new(&SaisieEntreprise { courriel: long, ..saisie("x") }).unwrap_err()[0].contains("octets"));
    }

    #[test] // @security — un texte piégé est gardé tel quel (l'écran l'échappe), jamais interprété ici
    fn security_texte_piege_garde_tel_quel() {
        let piege = "<script>alert(1)</script>";
        assert_eq!(Entreprise::new(&saisie(piege)).unwrap().nom(), piege);
    }
}
