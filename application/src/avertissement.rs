//! Story 6.10 — l'avertissement de non-certification, du côté de l'application (ADR-016, point 6).
//!
//! - [`PresenterAvertissement`] : avant la confirmation d'une émission, le service lit dans le profil
//!   de l'entreprise l'avertissement exigé pour ce type de document à la date du jour, **en garde la
//!   trace** pour ce document (le texte montré), et le rend à l'écran. Rien à montrer : `None`, et
//!   aucune trace.
//! - L'émission ([`crate::emission::EmettrePourLEntreprise::executer_avertie`]) relit la trace et la
//!   donne au cœur, qui la compare au texte du jour : sans trace (appel direct), ou texte révisé
//!   depuis, refus nommé, rien n'est émis.
//! - [`LireDispositif`] : l'état du dispositif et l'avertissement, pour les réglages et la page
//!   d'information du service ; rien n'est gardé.
//!
//! Aucun texte n'est écrit ici : tout vient du profil (P12, R1).
use coeur::emission::{avertissement_d_emission, etat_raccordement, EtatRaccordement, RefusEmission, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::avertissement::DepotAvertissements;
use domaine::emission::HorlogeCalendaire;
use domaine::reglage::DepotReglages;

use crate::emission::MESSAGE_SANS_PAYS;
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Code stable d'un profil qui exige un avertissement sans en porter le texte (refus, 422).
pub const CODE_PROFIL_SANS_AVERTISSEMENT: &str = "profil_incomplet";

fn refus(r: RefusEmission) -> ErreurApplication {
    ErreurApplication::Refusee { code: CODE_PROFIL_SANS_AVERTISSEMENT, message: r.to_string() }
}

/// Le profil du pays de l'entreprise ; `None` : pays non choisi.
async fn profil_de<'c, C: CatalogueProfils, R: DepotReglages>(ctx: &Contexte, reglages: &R, catalogue: &'c C) -> Result<Option<&'c Profil>, ErreurApplication> {
    let Some(fiscal) = reglages.lire(&ctx.compte_id).await?.and_then(|r| r.donnee) else { return Ok(None) };
    let p = catalogue
        .profil(fiscal.pays())
        .ok_or_else(|| ErreurApplication::Validation(vec![format!("Profil inconnu du catalogue : « {} ».", fiscal.pays())]))?;
    Ok(Some(p))
}

pub struct PresenterAvertissement<'a, C, H, R, A> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub reglages: &'a R,
    pub avertissements: &'a A,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, R: DepotReglages, A: DepotAvertissements> PresenterAvertissement<'_, C, H, R, A> {
    /// L'avertissement à montrer avant d'émettre le document `sujet` de type `type_document` ; sa
    /// trace est gardée avant d'être rendue. Pays non choisi : refus nommé (rien ne s'émet).
    pub async fn executer(&self, ctx: &Contexte, sujet: &str, type_document: TypeDocument) -> Result<Option<String>, ErreurApplication> {
        let Some(profil) = profil_de(ctx, self.reglages, self.catalogue).await? else {
            return Err(ErreurApplication::Validation(vec![MESSAGE_SANS_PAYS.into()]));
        };
        let date = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?.date;
        let Some(a) = avertissement_d_emission(profil, type_document, date).map_err(refus)? else { return Ok(None) };
        self.avertissements.presenter(&ctx.compte_id, sujet, &a.texte).await?;
        Ok(Some(a.texte))
    }
}

/// L'état du dispositif du pays de l'entreprise, et l'avertissement qu'il impose avant une facture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispositif {
    /// `None` : pays non choisi, ou état non renseigné par le profil.
    pub etat: Option<EtatRaccordement>,
    pub avertissement: Option<String>,
}

pub struct LireDispositif<'a, C, H, R> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub reglages: &'a R,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, R: DepotReglages> LireDispositif<'_, C, H, R> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Dispositif, ErreurApplication> {
        let Some(profil) = profil_de(ctx, self.reglages, self.catalogue).await? else {
            return Ok(Dispositif { etat: None, avertissement: None });
        };
        let date = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?.date;
        let avertissement = avertissement_d_emission(profil, TypeDocument::Facture, date).map_err(refus)?.map(|t| t.texte);
        Ok(Dispositif { etat: etat_raccordement(profil, date), avertissement })
    }
}
