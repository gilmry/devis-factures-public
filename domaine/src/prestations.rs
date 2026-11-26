//! Prestations habituelles (story 4.13, FR-081 ; architecture, « Prestations habituelles ») — **Rust
//! pur**. Une `Prestation` : désignation obligatoire, unité, prix unitaire hors taxe facultatif,
//! traitement de taxe et nature de l'opération facultatifs (**clés du profil**, P4) ; ni référence ni
//! instantané. Hors du cœur : elle ne calcule rien.
//!
//! **Monnaie** : le professionnel n'en saisit jamais. Quand il saisit un prix, la monnaie est celle du
//! compte ([`MonnaieDuCompte`], lue du profil par le cas d'usage), posée à côté de l'entier d'unités
//! mineures, comme sur un brouillon ; sans pays choisi, un prix est refusé (aucune monnaie supposée).
//! Traitement et nature : parmi ceux que la règle du compte offre à son régime ; un régime à
//! traitement imposé n'en offre aucun (un traitement envoyé est refusé, G8).
//!
//! **Ajouter une prestation à un brouillon** ([`ligne_copiee`]) : la ligne est une **copie** (modifier
//! ou supprimer la prestation ne touche aucune ligne), avec la quantité saisie ; ce que la règle du
//! jour n'offre plus (traitement hors de la liste du régime, nature non prévue, prix d'une autre
//! monnaie) devient « non renseigné », avec un avertissement ; un régime à traitement imposé donne son
//! traitement à la ligne, comme à toute ligne. Bornes : celles d'une ligne de devis (désignation 300,
//! unité 20), comptées en caractères, jamais tronquées. Écrit à neuf.
#![allow(async_fn_in_trait)]

use coeur::commun::{ErreurCommun, QuantiteExacte, RegleTexte, TexteBorne};

use crate::devis::{analyser_montant, LigneDevis, MontantDeLigne, MonnaieDuCompte, RefusMontant, RegleDeSaisie, DESIGNATION_MAX, MESSAGE_MONNAIE_DU_PAYS, MESSAGE_NATURE, MESSAGE_TRAITEMENT, MESSAGE_TRAITEMENT_IMPOSE, UNITE_MAX};
use crate::ecriture::Versionnee;
use crate::version::Version;
use crate::RepoError;

/// La recherche par désignation (même pliage et même borne que 3.5, proposition du PM) : un texte
/// cherché a la borne de la désignation ; au plus `RESULTATS_MAX` prestations, et « affinez ».
pub const RECHERCHE_MAX: usize = DESIGNATION_MAX;
pub const RESULTATS_MAX: usize = 50;

/// Ce que l'écran envoie, tel quel : **aucune monnaie** (le service la pose).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisiePrestation {
    pub designation: String,
    pub unite: Option<String>,
    /// Le prix unitaire hors taxe écrit (« 1500 », « 12,50 »), dans la monnaie du compte.
    pub prix_unitaire: Option<String>,
    pub traitement: Option<String>,
    pub operation: Option<String>,
}

/// Une prestation **valide**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prestation {
    designation: String,
    unite: Option<String>,
    prix: Option<MontantDeLigne>,
    traitement: Option<String>,
    operation: Option<String>,
}

fn phrase_texte(e: &ErreurCommun, libelle: &str) -> String {
    match e {
        ErreurCommun::TexteObligatoire { .. } => format!("{libelle} est obligatoire."),
        ErreurCommun::TexteTropLong { max, .. } => format!("{libelle} ne peut dépasser {max} caractères."),
        _ => format!("{libelle} tient sur une seule ligne."),
    }
}

/// La phrase d'un prix refusé (mêmes règles qu'une ligne de devis, 4.4).
pub fn phrase_prix(r: RefusMontant) -> String {
    match r {
        RefusMontant::PasUnNombre => "Le prix doit être un nombre, par exemple 1500 ou 12,50.".into(),
        RefusMontant::Negatif => "Le prix ne peut pas être négatif.".into(),
        RefusMontant::TropFin => "Le prix est plus fin que la plus petite unité de la monnaie : il n'est jamais arrondi.".into(),
        RefusMontant::TropGrand => "Le prix dépasse le plus grand montant permis.".into(),
        RefusMontant::Pourcentage => "Le prix se saisit en montant, jamais en pourcentage.".into(),
    }
}

/// Une phrase de la règle d'une ligne (« le traitement de taxe n'est pas… »), en tête de phrase.
fn majuscule(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

impl Prestation {
    /// Construit la prestation selon la règle du compte (`None` : pays non choisi) ; toutes les règles
    /// non tenues sont listées.
    pub fn selon(s: &SaisiePrestation, regle: Option<&RegleDeSaisie>) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        let designation = match TexteBorne::construire("la désignation", &s.designation, RegleTexte { max: DESIGNATION_MAX, obligatoire: true, une_ligne: true }) {
            Ok(t) => Some(t.as_str().to_string()),
            Err(e) => {
                regles.push(phrase_texte(&e, "La désignation"));
                None
            }
        };
        let unite = match s.unite.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
            None => None,
            Some(u) => match TexteBorne::construire("l'unité", u, RegleTexte { max: UNITE_MAX, obligatoire: false, une_ligne: true }) {
                Ok(t) => Some(t.as_str().to_string()),
                Err(e) => {
                    regles.push(phrase_texte(&e, "L'unité"));
                    None
                }
            },
        };
        let prix = match s.prix_unitaire.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
            None => None,
            Some(p) => match regle {
                None => {
                    regles.push(MESSAGE_MONNAIE_DU_PAYS.into());
                    None
                }
                Some(r) => match analyser_montant(p, r.monnaie.decimales) {
                    Ok(u) => Some(MontantDeLigne::relu(u, r.monnaie.code.clone())),
                    Err(e) => {
                        regles.push(phrase_prix(e));
                        None
                    }
                },
            },
        };
        let saisi = |v: &Option<String>| v.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(str::to_string);
        let traitement = saisi(&s.traitement);
        if let Some(t) = &traitement {
            match regle {
                Some(r) if r.impose.is_some() => regles.push(majuscule(MESSAGE_TRAITEMENT_IMPOSE)),
                Some(r) if r.traitements.contains(t) => {}
                _ => regles.push(majuscule(MESSAGE_TRAITEMENT)),
            }
        }
        let operation = saisi(&s.operation);
        if operation.as_ref().is_some_and(|o| !regle.is_some_and(|r| r.natures.contains(o))) {
            regles.push(majuscule(MESSAGE_NATURE));
        }
        match designation {
            Some(designation) if regles.is_empty() => Ok(Self { designation, unite, prix, traitement, operation }),
            _ => Err(regles),
        }
    }

    /// Relit une prestation gardée en base, sans revalider (une borne abaissée la laisse lisible).
    pub fn relue(designation: String, unite: Option<String>, prix: Option<MontantDeLigne>, traitement: Option<String>, operation: Option<String>) -> Self {
        Self { designation, unite, prix, traitement, operation }
    }

    pub fn designation(&self) -> &str {
        &self.designation
    }
    pub fn unite(&self) -> Option<&str> {
        self.unite.as_deref()
    }
    pub fn prix(&self) -> Option<&MontantDeLigne> {
        self.prix.as_ref()
    }
    pub fn traitement(&self) -> Option<&str> {
        self.traitement.as_deref()
    }
    pub fn operation(&self) -> Option<&str> {
        self.operation.as_deref()
    }
}

pub const AVERTISSEMENT_TRAITEMENT: &str = "Le traitement de taxe de cette prestation n'est pas offert à votre régime aujourd'hui : la ligne le laisse « non renseigné ».";
/// Un régime à traitement imposé donne le sien à la ligne (4.5) : l'avertissement le dit.
pub const AVERTISSEMENT_TRAITEMENT_IMPOSE: &str = "Le traitement de taxe de cette prestation n'est pas celui que votre régime impose aujourd'hui : la ligne reçoit celui du régime.";
pub const AVERTISSEMENT_NATURE: &str = "La nature de l'opération de cette prestation n'est pas prévue par la règle de votre pays aujourd'hui : la ligne la laisse « non renseignée ».";
pub const AVERTISSEMENT_MONNAIE: &str = "Le prix de cette prestation n'est pas dans la monnaie de votre pays aujourd'hui : la ligne le laisse « non renseigné ».";
pub const MESSAGE_QUANTITE: &str = "La quantité doit être un nombre plus grand que zéro, par exemple 2 ou 2,5.";

/// Une ligne copiée d'une prestation, et ce dont le professionnel est prévenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneCopiee {
    pub ligne: LigneDevis,
    pub avertissements: Vec<String>,
}

/// La ligne que donne une prestation, avec la quantité saisie, **selon la règle du jour** : une
/// copie. Une quantité qui n'est pas un nombre plus grand que zéro est refusée.
pub fn ligne_copiee(p: &Prestation, quantite: &str, regle: Option<&RegleDeSaisie>) -> Result<LigneCopiee, Vec<String>> {
    let quantite = QuantiteExacte::analyser(quantite).map_err(|_| vec![MESSAGE_QUANTITE.to_string()])?;
    let mut avertissements = Vec::new();
    let monnaie: Option<&MonnaieDuCompte> = regle.map(|r| &r.monnaie);
    let prix = match p.prix() {
        None => None,
        Some(m) if monnaie.is_some_and(|c| c.code == m.monnaie()) => Some(m.clone()),
        Some(_) => {
            avertissements.push(AVERTISSEMENT_MONNAIE.to_string());
            None
        }
    };
    let traitement = match (regle.and_then(|r| r.impose.clone()), p.traitement()) {
        // Un régime à traitement imposé le donne à toute ligne (4.5).
        (Some(impose), Some(t)) if t != impose => {
            avertissements.push(AVERTISSEMENT_TRAITEMENT_IMPOSE.to_string());
            Some(impose)
        }
        (Some(impose), _) => Some(impose),
        (None, Some(t)) if regle.is_some_and(|r| r.traitements.iter().any(|x| x == t)) => Some(t.to_string()),
        (None, Some(_)) => {
            avertissements.push(AVERTISSEMENT_TRAITEMENT.to_string());
            None
        }
        (None, None) => None,
    };
    let operation = match p.operation() {
        Some(o) if regle.is_some_and(|r| r.natures.iter().any(|x| x == o)) => Some(o.to_string()),
        Some(_) => {
            avertissements.push(AVERTISSEMENT_NATURE.to_string());
            None
        }
        None => None,
    };
    let ligne = LigneDevis::relue(p.designation().to_string(), quantite, p.unite().map(str::to_string)).avec_prix(prix, None).avec_traitement(traitement, operation);
    Ok(LigneCopiee { ligne, avertissements })
}

/// Une prestation en ligne : son identifiant, son contenu, sa version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrestationEnLigne {
    pub id: String,
    pub prestation: Versionnee<Prestation>,
}

/// Lectures des prestations, **vues du seul compte donné** (PRO1) : une prestation d'un autre compte
/// n'existe pas pour celui-ci. Les écritures passent par `DepotVersionne<Prestation>`.
pub trait LecturesPrestations {
    /// Toutes les prestations du compte, rangées par désignation (ordre stable).
    async fn lister(&self, compte: &str) -> Result<Vec<PrestationEnLigne>, RepoError>;
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<PrestationEnLigne>, RepoError>;
    /// Story 4.13 : par une partie de la désignation, pliée comme 3.5 ; au plus `au_plus`.
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize) -> Result<Vec<PrestationEnLigne>, RepoError>;
}

/// Issue d'une suppression conditionnelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuppressionPrestation {
    Supprimee,
    /// La version en ligne a changé : rien n'est supprimé ; voici la version en ligne.
    Perimee(Versionnee<Prestation>),
    Absente,
}

/// Supprimer une prestation depuis une version connue, atomiquement. Aucune ligne n'est touchée.
pub trait SuppressionPrestations {
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<SuppressionPrestation, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une règle d'essai : aucune clé ni aucun code d'un pays (FIS1).
    fn regle(impose: Option<&str>) -> RegleDeSaisie {
        RegleDeSaisie {
            monnaie: MonnaieDuCompte { code: "ZZZ".into(), decimales: 2 },
            traitements: if impose.is_some() { vec![] } else { vec!["traitement_a".into(), "traitement_b".into()] },
            impose: impose.map(str::to_string),
            natures: vec!["nature_a".into()],
            exclusions: vec![],
        }
    }
    fn saisie(d: &str) -> SaisiePrestation {
        SaisiePrestation { designation: d.into(), ..Default::default() }
    }

    #[test] // @happy — désignation seule ; complète, prix posé dans la monnaie du compte ; ligne copiée
    fn happy_prestation_et_ligne() {
        let p = Prestation::selon(&saisie("  Pose de carrelage "), None).unwrap();
        assert_eq!((p.designation(), p.prix()), ("Pose de carrelage", None));
        let r = regle(None);
        let s = SaisiePrestation { unite: Some("m²".into()), prix_unitaire: Some("12,50".into()), traitement: Some("traitement_a".into()), operation: Some("nature_a".into()), ..saisie("Pose") };
        let p = Prestation::selon(&s, Some(&r)).unwrap();
        assert_eq!(p.prix(), Some(&MontantDeLigne::relu(1250, "ZZZ".into())));
        let c = ligne_copiee(&p, "3", Some(&r)).unwrap();
        assert!(c.avertissements.is_empty());
        assert_eq!((c.ligne.designation(), c.ligne.quantite().to_string(), c.ligne.unite()), ("Pose", "3".into(), Some("m²")));
        assert_eq!((c.ligne.prix().map(|m| m.unites()), c.ligne.traitement(), c.ligne.operation()), (Some(1250), Some("traitement_a"), Some("nature_a")));
        assert_eq!(c.ligne.remise(), None);
    }

    #[test] // @negative — désignation vide ; prix négatif, trop fin, sans pays ; traitement hors liste ;
            // traitement envoyé sous un régime imposé ; nature inconnue ; quantité nulle à l'ajout
    fn negative_refus() {
        assert_eq!(Prestation::selon(&saisie("  "), None), Err(vec!["La désignation est obligatoire.".to_string()]));
        let r = regle(None);
        let prix = |p: &str| Prestation::selon(&SaisiePrestation { prix_unitaire: Some(p.into()), ..saisie("x") }, Some(&r)).unwrap_err();
        assert_eq!(prix("-5"), vec![phrase_prix(RefusMontant::Negatif)]);
        assert_eq!(prix("1,005"), vec![phrase_prix(RefusMontant::TropFin)]);
        assert_eq!(Prestation::selon(&SaisiePrestation { prix_unitaire: Some("5".into()), ..saisie("x") }, None).unwrap_err(), vec![MESSAGE_MONNAIE_DU_PAYS.to_string()]);
        let t = Prestation::selon(&SaisiePrestation { traitement: Some("inconnu".into()), operation: Some("autre".into()), ..saisie("x") }, Some(&r)).unwrap_err();
        assert_eq!(t.len(), 2, "{t:?}");
        assert!(Prestation::selon(&SaisiePrestation { traitement: Some("traitement_a".into()), ..saisie("x") }, Some(&regle(Some("impose")))).is_err());
        let p = Prestation::selon(&saisie("x"), None).unwrap();
        for q in ["0", "-1", "deux", ""] {
            assert_eq!(ligne_copiee(&p, q, Some(&r)).unwrap_err(), vec![MESSAGE_QUANTITE.to_string()], "{q}");
        }
    }

    #[test] // @edge — sans prix : « non renseigné » ; régime changé (traitement hors liste) ; régime
            // imposé ; prix d'une autre monnaie ; nature plus prévue ; bornes exactes
    fn edge_regle_du_jour() {
        let r = regle(None);
        let sans_prix = ligne_copiee(&Prestation::selon(&saisie("x"), None).unwrap(), "1", Some(&r)).unwrap();
        assert_eq!((sans_prix.ligne.prix(), sans_prix.ligne.traitement(), sans_prix.avertissements.len()), (None, None, 0));
        let gardee = Prestation::relue("x".into(), None, Some(MontantDeLigne::relu(500, "YYY".into())), Some("ancien".into()), Some("ancienne".into()));
        let c = ligne_copiee(&gardee, "1", Some(&r)).unwrap();
        assert_eq!((c.ligne.prix(), c.ligne.traitement(), c.ligne.operation()), (None, None, None));
        assert_eq!(c.avertissements, vec![AVERTISSEMENT_MONNAIE.to_string(), AVERTISSEMENT_TRAITEMENT.to_string(), AVERTISSEMENT_NATURE.to_string()]);
        let imposee = ligne_copiee(&gardee, "1", Some(&regle(Some("impose")))).unwrap();
        assert_eq!(imposee.ligne.traitement(), Some("impose"));
        assert!(imposee.avertissements.contains(&AVERTISSEMENT_TRAITEMENT_IMPOSE.to_string()), "l'avertissement dit le traitement imposé");
        let sans_traitement = Prestation::relue("x".into(), None, None, None, None);
        let imposee = ligne_copiee(&sans_traitement, "2,5", Some(&regle(Some("impose")))).unwrap();
        assert_eq!((imposee.ligne.traitement(), imposee.avertissements.len()), (Some("impose"), 0));
        let sans_pays = ligne_copiee(&gardee, "1", None).unwrap();
        assert_eq!(sans_pays.ligne.prix(), None);
        assert!(Prestation::selon(&saisie(&"é".repeat(DESIGNATION_MAX)), None).is_ok());
        assert_eq!(Prestation::selon(&saisie(&"é".repeat(DESIGNATION_MAX + 1)), None).unwrap_err(), vec![format!("La désignation ne peut dépasser {DESIGNATION_MAX} caractères.")]);
        assert!(Prestation::selon(&SaisiePrestation { unite: Some("u".repeat(UNITE_MAX + 1)), ..saisie("x") }, None).is_err());
    }

    #[test] // @security — un texte piégé est gardé tel quel, jamais interprété ; aucune monnaie n'entre
            // par la saisie (le type n'en porte pas) : elle vient de la règle
    fn security_texte_piege_et_monnaie() {
        let piege = "<img src=x onerror=alert(1)>";
        let p = Prestation::selon(&SaisiePrestation { unite: Some("u".into()), ..saisie(piege) }, None).unwrap();
        assert_eq!(p.designation(), piege);
        let r = regle(None);
        let p = Prestation::selon(&SaisiePrestation { prix_unitaire: Some("7".into()), ..saisie("x") }, Some(&r)).unwrap();
        assert_eq!(p.prix().map(MontantDeLigne::monnaie), Some("ZZZ"));
    }
}
