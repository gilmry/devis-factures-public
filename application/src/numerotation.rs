//! Cas d'usage de la numérotation (story 2.3, FR-012 ; P8, G1, G3).
//!
//! - `LireNumerotation` : comment les documents seront numérotés, sous le profil du **pays de
//!   l'entreprise** (table 0201) à la date du jour : la forme de chaque type offert, le réglage en
//!   ligne et sa version, et si le profil permet un réglage. Sans pays choisi : la vue le dit
//!   (`pays_choisi` faux, aucune série) ; l'écran invite à choisir d'abord son pays.
//! - `ReglerNumerotation` : depuis la version du réglage ; la règle du cœur décide
//!   (`controler_reglage`) : un profil sans séries distinctes ne permet rien, un préfixe hors des
//!   bornes du socle ou deux types sous le même préfixe sont refusés, nommés ; rien n'est écrit.
//!   Le réglage vaut pour les documents émis **ensuite** : un document émis garde son numéro et son
//!   instantané (ajout seul). **Aucun numéro n'est choisi** : la demande ne porte que des préfixes.
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Profil};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::numerotation::{controler_reglage, forme, reglage_permis, DepotNumerotation, FormeSerie, NumerotationEnLigne, RefusReglage, ReglageNumerotation, PREFIXE_MAX};
use domaine::reglage::DepotReglages;
use domaine::version::Version;

use crate::ecriture::{RefusEcriture, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const MESSAGE_NON_PERMIS: &str =
    "La règle de votre pays ne permet aucun réglage de la numérotation : une suite par type de document, sans remise à zéro.";
pub const MESSAGE_PREFIXE: &str = "Un préfixe a de 1 à 8 caractères : lettres capitales sans accent, chiffres, tiret, barre oblique ou point ; il commence par une lettre ou un chiffre et ne finit pas par un chiffre.";
pub const MESSAGE_TYPE: &str = "Ce type de document n'est pas offert par votre pays, ou il est réglé deux fois.";
pub const MESSAGE_DOUBLON: &str = "Deux types de documents ne peuvent pas porter le même préfixe : leurs numéros se confondraient.";

const _: () = assert!(PREFIXE_MAX == 8, "MESSAGE_PREFIXE dit 8 caractères");

/// Ce que l'écran montre de la numérotation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueNumerotation {
    /// Le pays de l'entreprise est-il choisi ? Sans lui, aucune forme ne se lit.
    pub pays_choisi: bool,
    /// Le profil permet-il un réglage (séries distinctes, P8) à la date du jour ?
    pub reglable: bool,
    /// La forme des numéros de chaque type offert, sous le réglage en ligne.
    pub series: Vec<FormeSerie>,
    pub reglage: ReglageNumerotation,
}

fn vue(profil: &Profil, date: DateCalendaire, en_ligne: NumerotationEnLigne) -> Versionnee<VueNumerotation> {
    Versionnee {
        donnee: VueNumerotation { pays_choisi: true, reglable: reglage_permis(profil, date), series: forme(profil, date, &en_ligne.donnee), reglage: en_ligne.donnee },
        version: en_ligne.version,
    }
}

/// Le profil du pays de l'entreprise du compte ; sans entreprise ou sans pays : introuvable.
async fn profil_du_compte<'c, R: DepotReglages, C: CatalogueProfils>(reglages: &R, catalogue: &'c C, ctx: &Contexte) -> Result<&'c Profil, ErreurApplication> {
    let pays = reglages.lire(&ctx.compte_id).await?.and_then(|r| r.donnee).ok_or(ErreurApplication::Introuvable)?;
    catalogue.profil(pays.pays()).ok_or(ErreurApplication::Introuvable)
}

fn message(r: &RefusReglage) -> &'static str {
    match r {
        RefusReglage::NonPermis => MESSAGE_NON_PERMIS,
        RefusReglage::Prefixe(_) => MESSAGE_PREFIXE,
        RefusReglage::Type(_) => MESSAGE_TYPE,
        RefusReglage::Doublon(_) => MESSAGE_DOUBLON,
    }
}

/// Lire la numérotation du compte.
pub struct LireNumerotation<'a, N, R, C> {
    pub numerotations: &'a N,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<N: DepotNumerotation, R: DepotReglages, C: CatalogueProfils> LireNumerotation<'_, N, R, C> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Versionnee<VueNumerotation>, ErreurApplication> {
        let en_ligne = self.numerotations.lire(&ctx.compte_id).await?;
        match profil_du_compte(self.reglages, self.catalogue, ctx).await {
            Ok(profil) => Ok(vue(profil, self.date, en_ligne)),
            Err(ErreurApplication::Introuvable) => Ok(Versionnee {
                donnee: VueNumerotation { pays_choisi: false, reglable: false, series: Vec::new(), reglage: en_ligne.donnee },
                version: en_ligne.version,
            }),
            Err(e) => Err(e),
        }
    }
}

/// Régler la numérotation, depuis la version du réglage. `demande` : (clé du type, préfixe) ; vide,
/// elle remet la forme du socle.
pub struct ReglerNumerotation<'a, N, R, C> {
    pub numerotations: &'a N,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<N: DepotNumerotation, R: DepotReglages, C: CatalogueProfils> ReglerNumerotation<'_, N, R, C> {
    pub async fn executer(&self, ctx: &Contexte, depuis: Option<u64>, demande: &[(String, String)]) -> Result<Versionnee<VueNumerotation>, RefusEcriture<VueNumerotation>> {
        let mut regles: Vec<String> = Vec::new();
        let depuis = match depuis {
            None => {
                regles.push(MESSAGE_SANS_VERSION.to_string());
                None
            }
            Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
        };
        let profil = profil_du_compte(self.reglages, self.catalogue, ctx).await?;
        let reglage = match controler_reglage(profil, self.date, demande) {
            Ok(r) => Some(r),
            Err(refus) => {
                for r in &refus {
                    let m = message(r).to_string();
                    if !regles.contains(&m) {
                        regles.push(m);
                    }
                }
                None
            }
        };
        let (Some(depuis), Some(reglage), true) = (depuis, reglage, regles.is_empty()) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        match self.numerotations.remplacer_si_version(&ctx.compte_id, depuis, &reglage).await? {
            Remplacement::Remplacee(v) => Ok(vue(profil, self.date, v)),
            Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(vue(profil, self.date, en_ligne))),
            Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

// Tests : application/tests/numerotation.rs (profil livré et fixture en essai, faux dépôts en mémoire).
