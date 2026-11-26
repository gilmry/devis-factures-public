//! Une valeur de profil et sa forme (ADR-016, point 5) : origine, source, confiance, nature de la
//! source, réserve, dates, `decide_par`, état d'un prélèvement (P9), proposition d'un traitement
//! (P4). « Non renseigné » est une valeur du type, jamais zéro ni vide.
use super::brut::Brut;
use crate::commun::DateCalendaire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origine {
    /// Valeur réglementaire ou géographique, tirée d'une source.
    Source,
    /// Choix marqué **[Choix]**, ou choix d'une fixture.
    Choix,
    /// Défaut du socle (standard de l'industrie), là où le droit se tait.
    DefautDuSocle,
    /// Texte ou état du service (P12).
    Produit,
}

/// Les trois seules confiances. Elle ne change aucun calcul, sauf `NonRenseigne` (G7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confiance {
    Etabli,
    Recoupe,
    NonRenseigne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatureSource {
    Texte2026,
    TexteAnterieur,
    Support,
    Usage,
    Referentiel,
    Extrait,
    Norme,
}

/// État d'un prélèvement (P9) : **ce n'est pas une confiance**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatPrelevement {
    Actif,
    DeclareInactif,
}

impl Origine {
    pub(crate) fn lire(t: &str) -> Option<Self> {
        Some(match t {
            "source" => Self::Source,
            "choix" => Self::Choix,
            "defaut_du_socle" => Self::DefautDuSocle,
            "produit" => Self::Produit,
            _ => return None,
        })
    }
}
impl Confiance {
    pub(crate) fn lire(t: &str) -> Option<Self> {
        Some(match t {
            "etabli" => Self::Etabli,
            "recoupe" => Self::Recoupe,
            "non_renseigne" => Self::NonRenseigne,
            _ => return None,
        })
    }
}
impl NatureSource {
    pub(crate) fn lire(t: &str) -> Option<Self> {
        Some(match t {
            "texte_2026" => Self::Texte2026,
            "texte_anterieur" => Self::TexteAnterieur,
            "support" => Self::Support,
            "usage" => Self::Usage,
            "referentiel" => Self::Referentiel,
            "extrait" => Self::Extrait,
            "norme" => Self::Norme,
            _ => return None,
        })
    }
}

/// Ce qu'une source dit de la date : une entrée en vigueur, ou la date de l'état lu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Datation {
    pub en_vigueur_du: Option<DateCalendaire>,
    pub en_vigueur_au: Option<DateCalendaire>,
    pub constatee_au: Option<DateCalendaire>,
    /// Pour information : **jamais** employée pour résoudre une valeur.
    pub texte_du: Option<DateCalendaire>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valeur {
    pub(crate) parametre: String,
    pub(crate) cle: String,
    pub(crate) id: Option<String>,
    pub(crate) contenu: Brut,
    pub(crate) origine: Origine,
    pub(crate) source: Option<String>,
    pub(crate) confiance: Option<Confiance>,
    pub(crate) nature_source: Option<NatureSource>,
    pub(crate) reserve: Option<String>,
    pub(crate) datation: Datation,
    pub(crate) decide_par: Option<String>,
    pub(crate) etat: Option<EtatPrelevement>,
    pub(crate) propose: Option<bool>,
    pub(crate) etat_adr: Vec<String>,
}

impl Valeur {
    pub fn parametre(&self) -> &str {
        &self.parametre
    }
    pub fn cle(&self) -> &str {
        &self.cle
    }
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }
    pub fn contenu(&self) -> &Brut {
        &self.contenu
    }
    pub fn origine(&self) -> Origine {
        self.origine
    }
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }
    /// Une valeur `choix`, `defaut_du_socle` ou `produit` n'a pas de confiance.
    pub fn confiance(&self) -> Option<Confiance> {
        self.confiance
    }
    pub fn nature_source(&self) -> Option<NatureSource> {
        self.nature_source
    }
    pub fn reserve(&self) -> Option<&str> {
        self.reserve.as_deref()
    }
    pub fn datation(&self) -> Datation {
        self.datation
    }
    pub fn decide_par(&self) -> Option<&str> {
        self.decide_par.as_deref()
    }
    pub fn etat(&self) -> Option<EtatPrelevement> {
        self.etat
    }
    pub fn propose(&self) -> Option<bool> {
        self.propose
    }
    pub fn etat_adr(&self) -> &[String] {
        &self.etat_adr
    }
    /// Seule `confiance = non_renseigne` fait d'une valeur une valeur « non renseignée » (G7).
    pub fn est_non_renseignee(&self) -> bool {
        self.confiance == Some(Confiance::NonRenseigne)
    }
    /// Début de validité : `en_vigueur_du`, ou aucun (`constatee_au` n'a pas de borne basse).
    pub(crate) fn debut(&self) -> Option<DateCalendaire> {
        self.datation.en_vigueur_du
    }
}
