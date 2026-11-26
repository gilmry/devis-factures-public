//! Erreurs des briques communes : chacune a un code stable, que les couches extérieures
//! traduisent (refus `Validation`, architecture, « Longueurs maximales des textes »).
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurCommun {
    IdentifiantMalForme,
    DateImpossible,
    HorodatageMalForme,
    TexteObligatoire { champ: &'static str },
    TexteTropLong { champ: &'static str, max: usize },
    TexteSurPlusieursLignes { champ: &'static str },
    QuantiteMalFormee,
    QuantiteNulle,
    QuantiteNegative,
    QuantiteHorsBornes,
    MonnaieMalFormee,
    MonnaiesDifferentes { gauche: String, droite: String },
    MontantHorsBornes,
    TauxMalForme,
    TauxHorsEchelle,
}

impl ErreurCommun {
    /// Code stable, celui que verra le contrat.
    pub fn code(&self) -> &'static str {
        match self {
            Self::IdentifiantMalForme => "identifiant_mal_forme",
            Self::DateImpossible => "date_impossible",
            Self::HorodatageMalForme => "horodatage_mal_forme",
            Self::TexteObligatoire { .. } => "texte_obligatoire",
            Self::TexteTropLong { .. } => "texte_trop_long",
            Self::TexteSurPlusieursLignes { .. } => "texte_une_ligne",
            Self::QuantiteMalFormee => "quantite_mal_formee",
            Self::QuantiteNulle => "quantite_nulle",
            Self::QuantiteNegative => "quantite_negative",
            Self::QuantiteHorsBornes => "quantite_hors_bornes",
            Self::MonnaieMalFormee => "monnaie_mal_formee",
            Self::MonnaiesDifferentes { .. } => "monnaies_differentes",
            Self::MontantHorsBornes => "montant_hors_bornes",
            Self::TauxMalForme => "taux_mal_forme",
            Self::TauxHorsEchelle => "taux_hors_echelle",
        }
    }
}

impl fmt::Display for ErreurCommun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TexteObligatoire { champ } => write!(f, "{} : {champ}", self.code()),
            Self::TexteTropLong { champ, max } => write!(f, "{} : {champ} (au plus {max})", self.code()),
            Self::TexteSurPlusieursLignes { champ } => write!(f, "{} : {champ}", self.code()),
            Self::MonnaiesDifferentes { gauche, droite } => write!(f, "{} : {gauche} et {droite}", self.code()),
            _ => f.write_str(self.code()),
        }
    }
}

impl std::error::Error for ErreurCommun {}
