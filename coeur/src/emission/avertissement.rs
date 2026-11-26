//! L'avertissement de non-certification (story 6.10 ; ADR-016, point 6 ; FR-072, part
//! « avertissement »).
//!
//! **Règle « avertissement vu »**, par type de document et par état du dispositif (P12) : tant que le
//! dispositif d'émission certifiée du profil est « requis, non raccordé », une facture, une facture
//! d'acompte ou un avoir ne s'émet qu'**après** que l'avertissement du profil a été montré à
//! l'émetteur ; le scellement refuse un document dont la demande ne porte pas, mot pour mot, le texte
//! du jour (un appel direct, ou un texte révisé depuis). Le devis n'est jamais concerné (hors
//! certification, P7, P12) : il ne porte ni avertissement ni mention. **Tous les régimes** le sont :
//! le service ne dit jamais que l'obligation ne s'applique pas à un régime (aucun filtre par régime).
//!
//! Le texte est un **texte du produit rangé dans le profil** (P12 `avertissement_emission`, « à
//! valider », R1) : aucun texte de repli n'est écrit ici. Un état « requis, non raccordé » sans texte
//! est un refus nommé (on n'émet pas sans avoir pu prévenir).
//!
//! **Date d'obligation** (P12 `obligation`, valeurs datées, une par catégorie d'émetteur) : quand le
//! profil en porte, l'état « requis, non raccordé » ne vaut qu'à partir de la première date
//! commencée ; avant, l'obligation n'est pas encore en vigueur et rien n'est montré. Le service ne
//! connaît pas la catégorie de l'émetteur : **dès qu'une catégorie est obligée, tous sont prévenus**
//! (choix du socle, le plus prudent ; écart S8VA). Un profil sans valeur `obligation` (le Niger) est
//! obligé depuis toujours.
use super::{RefusEmission, TexteEcrit, TypeDocument};
use crate::commun::DateCalendaire;
use crate::profil::{Brut, Profil, Resolution};

/// Provenance du texte de l'avertissement, telle que l'instantané la garde.
pub const PROVENANCE_AVERTISSEMENT: &str = "P12 avertissement_emission";

/// Les trois états de raccordement du socle (ADR-016, point 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatRaccordement {
    SansObjet,
    RequisNonRaccorde,
    Raccorde,
}

impl EtatRaccordement {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::SansObjet => "sans_objet",
            Self::RequisNonRaccorde => "requis_non_raccorde",
            Self::Raccorde => "raccorde",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        [Self::SansObjet, Self::RequisNonRaccorde, Self::Raccorde].into_iter().find(|e| e.cle() == cle)
    }
}

/// L'état du dispositif du profil à `date` (P12 `etat_raccordement`), date d'obligation comprise :
/// « requis, non raccordé » avant la première obligation commencée se lit « sans objet ». `None` :
/// non renseigné, ou état inconnu du socle.
pub fn etat_raccordement(profil: &Profil, date: DateCalendaire) -> Option<EtatRaccordement> {
    let Resolution::Renseignee(v) = profil.resoudre("P12", "etat_raccordement", None, date) else { return None };
    let etat = EtatRaccordement::lire(v.contenu().champ("etat").and_then(Brut::texte)?)?;
    if etat == EtatRaccordement::RequisNonRaccorde && !obligation_en_vigueur(profil, date) {
        return Some(EtatRaccordement::SansObjet);
    }
    Some(etat)
}

/// Vrai si le profil ne date pas l'obligation (aucune valeur `P12 obligation`), ou si au moins une
/// de ses dates est commencée à `date`.
fn obligation_en_vigueur(profil: &Profil, date: DateCalendaire) -> bool {
    let ids = profil.ids("P12", "obligation");
    if ids.is_empty() && profil.emplacement("P12", "obligation", None).is_empty() {
        return true;
    }
    ids.into_iter().map(Some).chain(std::iter::once(None)).any(|id| matches!(profil.resoudre("P12", "obligation", id, date), Resolution::Renseignee(_)))
}

/// L'avertissement à montrer avant d'émettre ce type de document à `date` : `None` si le type n'est
/// pas concerné (un devis) ou si le dispositif n'est pas « requis, non raccordé » à cette date ;
/// sinon le texte du profil, avec sa provenance. Requis sans texte : refus nommé.
pub fn avertissement_d_emission(profil: &Profil, type_document: TypeDocument, date: DateCalendaire) -> Result<Option<TexteEcrit>, RefusEmission> {
    if type_document == TypeDocument::Devis {
        return Ok(None);
    }
    // Échoue fermé : un état renseigné que le socle ne connaît pas n'autorise pas à se taire.
    if let Resolution::Renseignee(v) = profil.resoudre("P12", "etat_raccordement", None, date) {
        let lu = v.contenu().champ("etat").and_then(Brut::texte);
        if lu.and_then(EtatRaccordement::lire).is_none() {
            return Err(RefusEmission::Profil(format!("P12 : état de raccordement inconnu du socle : « {} »", lu.unwrap_or(""))));
        }
    }
    if etat_raccordement(profil, date) != Some(EtatRaccordement::RequisNonRaccorde) {
        return Ok(None);
    }
    let texte = match profil.resoudre("P12", "avertissement_emission", None, date) {
        Resolution::Renseignee(v) => v.contenu().champ("texte").and_then(Brut::texte).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string),
        Resolution::NonRenseignee(_) => None,
    };
    match texte {
        Some(texte) => Ok(Some(TexteEcrit { texte, provenance: Some(PROVENANCE_AVERTISSEMENT.into()) })),
        None => Err(RefusEmission::Profil(
            "P12 : le dispositif est requis, non raccordé, et le profil ne porte pas l'avertissement à montrer avant l'émission".into(),
        )),
    }
}

/// Le contrôle du scellement : l'avertissement exigé à `date` doit avoir été vu, **mot pour mot** ;
/// un avertissement déclaré vu alors qu'aucun n'est exigé est refusé aussi (la trace dit vrai).
pub(crate) fn controler(profil: &Profil, type_document: TypeDocument, date: DateCalendaire, vu: Option<&str>) -> Result<Option<TexteEcrit>, RefusEmission> {
    match (avertissement_d_emission(profil, type_document, date)?, vu) {
        (Some(exige), Some(v)) if v == exige.texte => Ok(Some(exige)),
        (Some(_), _) => Err(RefusEmission::AvertissementNonVu(type_document.cle().into())),
        (None, None) => Ok(None),
        (None, Some(_)) => Err(RefusEmission::Incomplet("un avertissement déclaré vu alors qu'aucun n'est exigé pour ce document".into())),
    }
}
