//! Le logo de l'entreprise (story S4) : déposer, retirer, relire. Le dépôt contrôle le type annoncé,
//! le poids et la signature (domaine), puis fait **ré-encoder** l'image (adaptateur : réduite,
//! sans ses métadonnées) ; l'empreinte est celle des octets ré-encodés. L'émission fige le logo du
//! jour (`application::emission`).
use coeur::commun::sha256_hex;
use domaine::logo::{verifier, DepotLogos, Logo, RefusLogo, TraitementImage};

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Refus d'un dépôt : nommé (saisie), ou erreur d'application (dépôt, base).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurLogo {
    Refus(RefusLogo),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurLogo {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

pub struct DeposerLogo<'a, L, T> {
    pub logos: &'a L,
    pub traitement: &'a T,
}

impl<L: DepotLogos, T: TraitementImage> DeposerLogo<'_, L, T> {
    /// Dépose (ou remplace) le logo du compte. `mime` : le type annoncé.
    pub async fn executer(&self, ctx: &Contexte, mime: &str, octets: &[u8]) -> Result<Logo, ErreurLogo> {
        let reel = verifier(mime, octets).map_err(ErreurLogo::Refus)?;
        let image = self.traitement.preparer(octets, reel).map_err(ErreurLogo::Refus)?;
        let logo = Logo { empreinte: sha256_hex(&image.octets), type_image: image.type_image, octets: image.octets, largeur: image.largeur, hauteur: image.hauteur };
        self.logos.deposer(&ctx.compte_id, &logo).await.map_err(ErreurApplication::from)?;
        Ok(logo)
    }
}

pub struct RetirerLogo<'a, L> {
    pub logos: &'a L,
}

impl<L: DepotLogos> RetirerLogo<'_, L> {
    /// Retire le logo ; sans logo, introuvable.
    pub async fn executer(&self, ctx: &Contexte) -> Result<(), ErreurApplication> {
        if self.logos.retirer(&ctx.compte_id).await? {
            Ok(())
        } else {
            Err(ErreurApplication::Introuvable)
        }
    }
}

pub struct LireLogo<'a, L> {
    pub logos: &'a L,
}

impl<L: DepotLogos> LireLogo<'_, L> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Logo, ErreurApplication> {
        self.logos.lire(&ctx.compte_id).await?.ok_or(ErreurApplication::Introuvable)
    }
}
