//! Story 6.9 — la facture d'acompte (FR-057) : une facture d'un autre **type**, préparée et émise
//! comme une facture (6.2, 6.3), demandée depuis un devis accepté (sa trace est gardée) ou sans devis.
//!
//! Ce module ne porte **aucune règle de pays** : que le type soit offert se lit au profil (P7,
//! `types_offerts`, par le cœur) ; ce que le profil dit de la reprise des acomptes sur la facture
//! finale aussi. Tant que rien n'est dit, **rien n'est déduit par calcul** : le service garde les
//! liens (chaque facture née d'un devis cite ce devis) et prévient.
//!
//! Ce qui change par rapport à 6.1 : **un devis peut avoir plusieurs factures** — autant de factures
//! d'acompte qu'on veut, et au plus une facture finale (sa transformation).
use crate::envoi::EtatDuDevis;
use crate::factures::EtatDeLaFacture;
use crate::RepoError;

/// Clé générique du type « facture » (la facture finale, ou une facture sans devis).
pub const TYPE_FACTURE: &str = "facture";
/// Clé générique du type « facture d'acompte ».
pub const TYPE_ACOMPTE: &str = "facture_acompte";

/// Les types qu'un brouillon de facture peut porter. Tout autre mot n'est le type d'aucune facture.
pub fn type_de_facture(cle: &str) -> Option<&'static str> {
    [TYPE_FACTURE, TYPE_ACOMPTE].into_iter().find(|t| *t == cle)
}

/// Seul un devis accepté permet de demander un acompte.
pub const MESSAGE_ACOMPTE_NON_ACCEPTE: &str = "Seul un devis accepté permet de demander un acompte.";
/// Le devis est déjà transformé en facture : l'acompte ne se demande plus dessus.
pub const MESSAGE_ACOMPTE_DEJA_CONVERTI: &str = "Ce devis est déjà transformé en facture : un acompte ne se demande plus dessus.";
/// Le pays de l'entreprise n'offre pas ce type (ou n'est pas encore choisi).
pub const MESSAGE_ACOMPTE_NON_OFFERT: &str = "La facture d'acompte n'est pas proposée pour le pays de votre entreprise.";

/// La règle « acompte demandable » : un devis accepté, et lui seul. Une fois le devis transformé en
/// facture finale, l'acompte ne se demande plus (défaut réversible, écart S14V1).
pub fn acompte_demandable(etat: EtatDuDevis) -> Result<(), &'static str> {
    match etat {
        EtatDuDevis::Accepte => Ok(()),
        EtatDuDevis::Converti => Err(MESSAGE_ACOMPTE_DEJA_CONVERTI),
        _ => Err(MESSAGE_ACOMPTE_NON_ACCEPTE),
    }
}

/// L'issue de la création d'un brouillon de facture d'acompte, dite par le dépôt (une transaction :
/// le devis, s'il y en a un, verrouillé et son état relu ; le brouillon écrit avec son type).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemandeAcompte {
    /// Le brouillon est créé sous l'identifiant demandé.
    Creee,
    /// La même demande rejouée (même identifiant, même type, même devis) : rien de plus n'est écrit.
    DejaCreee,
    /// Le devis n'est pas dans un état qui permet un acompte.
    Refusee(EtatDuDevis),
    /// L'identifiant demandé porte déjà une autre facture.
    IdentifiantPris,
    /// Aucun devis de ce compte sous cet identifiant.
    Absent,
}

/// Une facture née d'un devis, vue depuis une autre facture du même devis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactureDuDevis {
    pub facture_id: String,
    pub etat: EtatDeLaFacture,
    /// La référence de son document émis ; aucune en brouillon.
    pub reference: Option<String>,
}

/// Le type d'une facture et ses liens : le devis dont elle vient, et les autres factures de ce devis.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiensDeLaFacture {
    /// `facture` ou `facture_acompte`, tel que la base le garde (jamais repris de l'écran).
    pub type_document: String,
    pub devis: Option<String>,
    /// Les factures d'acompte du même devis (elle-même exceptée), de la plus ancienne à la plus récente.
    pub acomptes: Vec<FactureDuDevis>,
    /// La facture finale du même devis (sa transformation), si elle existe et que ce n'est pas elle.
    pub finale: Option<FactureDuDevis>,
}

impl LiensDeLaFacture {
    pub fn est_acompte(&self) -> bool {
        self.type_document == TYPE_ACOMPTE
    }

    /// Les factures d'acompte **émises** du même devis : celles qui demandent déjà une somme au client.
    /// Un brouillon d'acompte ne demande encore rien.
    pub fn acomptes_emis(&self) -> Vec<&FactureDuDevis> {
        self.acomptes.iter().filter(|a| a.etat != EtatDeLaFacture::Brouillon).collect()
    }
}

/// L'avertissement d'une facture **finale** dont le devis a des factures d'acompte émises : rien n'est
/// déduit par calcul. `reprise_dite` : le profil du compte dit-il comment la facture finale reprend
/// les acomptes ? Même alors, le service ne calcule rien (aucune règle de reprise n'est fabriquée) :
/// seul le texte change. Aucun avertissement pour une facture d'acompte, ni sans acompte émis.
pub fn avertissement_acomptes(liens: &LiensDeLaFacture, reprise_dite: bool) -> Option<String> {
    if liens.est_acompte() {
        return None;
    }
    let emis = liens.acomptes_emis();
    if emis.is_empty() {
        return None;
    }
    let references: Vec<&str> = emis.iter().filter_map(|a| a.reference.as_deref()).collect();
    let lesquelles = if references.is_empty() { String::new() } else { format!(" ({})", references.join(", ")) };
    let combien = if emis.len() == 1 { "une facture d'acompte émise".to_string() } else { format!("{} factures d'acompte émises", emis.len()) };
    let raison = if reprise_dite {
        "le service ne sait pas encore appliquer la règle de reprise des acomptes de votre pays"
    } else {
        "la façon de reprendre les acomptes sur la facture finale n'est pas renseignée pour votre pays"
    };
    Some(format!("Le devis de cette facture a {combien}{lesquelles}. Rien n'est déduit par calcul : {raison}. Vérifiez vous-même les montants de cette facture avant de l'émettre."))
}

/// Story 6.9 : la persistance propre à la facture d'acompte.
pub trait FacturesAcompte {
    /// Crée un brouillon de facture d'acompte sous l'identifiant `facture`. Avec un devis : son état
    /// est relu sous verrou ([`acompte_demandable`]), le brouillon reprend son client, ses notes et
    /// ses conditions, **aucune ligne** (aucun montant n'est calculé : le professionnel écrit la
    /// part qu'il demande), et garde sa trace ; le devis ne change pas d'état.
    async fn creer(&self, compte: &str, facture: &str, devis: Option<&str>) -> Result<DemandeAcompte, RepoError>;

    /// Le type d'une facture du compte et ses liens ; `None` : aucune facture sous cet identifiant.
    async fn liens(&self, compte: &str, facture: &str) -> Result<Option<LiensDeLaFacture>, RepoError>;

    /// Le type de chaque facture du compte, par identifiant (pour la liste).
    async fn types(&self, compte: &str) -> Result<Vec<(String, String)>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, etat: EtatDeLaFacture, reference: Option<&str>) -> FactureDuDevis {
        FactureDuDevis { facture_id: id.into(), etat, reference: reference.map(str::to_string) }
    }

    fn finale(acomptes: Vec<FactureDuDevis>) -> LiensDeLaFacture {
        LiensDeLaFacture { type_document: TYPE_FACTURE.into(), devis: Some("d".into()), acomptes, finale: None }
    }

    #[test] // @happy — un devis accepté permet un acompte ; une facture finale après un acompte émis est prévenue, la référence dite, rien de déduit
    fn happy_demandable_et_prevenu() {
        assert_eq!(acompte_demandable(EtatDuDevis::Accepte), Ok(()));
        assert_eq!((type_de_facture("facture"), type_de_facture("facture_acompte")), (Some(TYPE_FACTURE), Some(TYPE_ACOMPTE)));
        let a = avertissement_acomptes(&finale(vec![f("a", EtatDeLaFacture::Emise, Some("FA-1"))]), false).unwrap();
        assert!(a.contains("une facture d'acompte émise (FA-1)") && a.contains("Rien n'est déduit par calcul") && a.contains("n'est pas renseignée"), "{a}");
    }

    #[test] // @negative — tout autre état du devis refuse l'acompte, nommé ; un type inconnu n'est le type d'aucune facture
    fn negative_non_accepte_et_type_inconnu() {
        for e in [EtatDuDevis::Brouillon, EtatDuDevis::Envoye, EtatDuDevis::Refuse, EtatDuDevis::Annule] {
            assert_eq!(acompte_demandable(e), Err(MESSAGE_ACOMPTE_NON_ACCEPTE), "{e:?}");
        }
        assert_eq!(acompte_demandable(EtatDuDevis::Converti), Err(MESSAGE_ACOMPTE_DEJA_CONVERTI));
        for t in ["avoir", "devis", "", "Facture", "facture-acompte", "facture_acompte "] {
            assert_eq!(type_de_facture(t), None, "{t:?}");
        }
    }

    #[test] // @edge — plusieurs acomptes : comptés, références dans l'ordre ; un brouillon d'acompte ne compte pas ; aucun acompte émis, ou facture sans devis : aucun avertissement
    fn edge_plusieurs_acomptes_et_brouillons() {
        let l = finale(vec![f("a", EtatDeLaFacture::Envoyee, Some("FA-1")), f("b", EtatDeLaFacture::Brouillon, None), f("c", EtatDeLaFacture::Emise, Some("FA-2"))]);
        assert_eq!(l.acomptes_emis().len(), 2);
        let a = avertissement_acomptes(&l, false).unwrap();
        assert!(a.contains("2 factures d'acompte émises (FA-1, FA-2)"), "{a}");
        assert_eq!(avertissement_acomptes(&finale(vec![f("b", EtatDeLaFacture::Brouillon, None)]), false), None);
        assert_eq!(avertissement_acomptes(&finale(vec![]), false), None);
        assert_eq!(avertissement_acomptes(&LiensDeLaFacture { type_document: TYPE_FACTURE.into(), ..Default::default() }, false), None);
        // Un acompte émis sans référence lisible : compté, sans parenthèse vide.
        let a = avertissement_acomptes(&finale(vec![f("a", EtatDeLaFacture::Emise, None)]), false).unwrap();
        assert!(a.contains("une facture d'acompte émise.") && !a.contains("()"), "{a}");
    }

    #[test] // @security — une facture d'acompte n'est jamais prévenue de déduire ; profil qui dirait la règle : toujours aucune déduction, et c'est dit ; aucun montant ni taux dans le texte (les mots propres à un pays : contrôle FIS1)
    fn security_aucune_deduction_meme_si_le_profil_parle() {
        let mut l = finale(vec![f("a", EtatDeLaFacture::Emise, Some("FA-1"))]);
        let dit = avertissement_acomptes(&l, true).unwrap();
        assert!(dit.contains("Rien n'est déduit par calcul") && dit.contains("ne sait pas encore appliquer"), "{dit}");
        for a in [&dit, &avertissement_acomptes(&l, false).unwrap()] {
            assert!(!a.chars().any(|c| c.is_ascii_digit() && c != '1') || a.contains("FA-1"), "{a}");
            assert!(!a.contains('%'), "{a}");
        }
        l.type_document = TYPE_ACOMPTE.into();
        assert!(l.est_acompte());
        assert_eq!(avertissement_acomptes(&l, false), None);
    }
}
