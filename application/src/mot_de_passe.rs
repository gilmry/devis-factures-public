//! Cas d'usage du mot de passe (story 1.3, FR-003 et FR-006) : demander un lien quand on l'a oublié,
//! choisir le nouveau par ce lien, changer le sien depuis « Mon compte » en donnant l'actuel.
//!
//! `MotDePasseOublie` est écrit à neuf sur le modèle de celui de Carnet (`application/src/identite.rs`,
//! commit `0599224c`, lu, non recopié : réponse identique dans tous les cas, lien d'une heure pour un
//! compte actif, liens précédents retirés), sans établissement ni journal d'audit (ADR-015, point 3),
//! et avec le garde-fou d'envoi compté en base (ADR-005, amendement 2), que Carnet n'a pas. Choisir le
//! nouveau mot de passe par le lien, c'est `NouveauMotDePasseParLien` (S0.8), que l'architecture
//! appelle `ReinitialiserMotDePasse` : un seul cas d'usage, deux noms (alias ci-dessous).
//! `ChangerMotDePasse` est neuf.

use domaine::identite::{valider_mot_de_passe, Adresse, DepotComptes, Hacheur};
use domaine::mot_de_passe::{ChangementsDeMotDePasse, OublisDeMotDePasse};
use domaine::reglages;

use crate::identite::{Contexte, NouveauMotDePasseParLien};
use crate::inscription::MESSAGE_ADRESSE_OBLIGATOIRE;
use crate::ErreurApplication;

/// Le nom que l'architecture (Couche 2) donne au choix d'un nouveau mot de passe par le lien.
pub type ReinitialiserMotDePasse<'a, D, L, H> = NouveauMotDePasseParLien<'a, D, L, H>;

pub const MESSAGE_ACTUEL_OBLIGATOIRE: &str = "Donnez votre mot de passe actuel.";
pub const MESSAGE_ACTUEL_FAUX: &str = "Le mot de passe actuel n'est pas le bon.";

/// Demander un lien « nouveau mot de passe ». `base` : l'adresse publique du service (configuration) ;
/// sans elle, refus `Indisponible`, jamais un succès muet. Une adresse bien formée rend **toujours**
/// `Ok`, qu'elle ait un compte ou non, garde-fou atteint ou non ; `Some(id)` nomme le message déposé,
/// à l'usage du seul appelant (le signal d'envoi), jamais de l'écran. La validité du lien et les
/// plafonds d'envoi sont les réglages en vigueur (`domaine::reglages::identite()`, E68).
pub struct MotDePasseOublie<'a, O: OublisDeMotDePasse> {
    pub oublis: &'a O,
    pub base: Option<&'a str>,
}

impl<O: OublisDeMotDePasse> MotDePasseOublie<'_, O> {
    pub async fn executer(&self, adresse: &str, maintenant: i64) -> Result<Option<String>, ErreurApplication> {
        if adresse.trim().is_empty() {
            return Err(ErreurApplication::Validation(vec![MESSAGE_ADRESSE_OBLIGATOIRE.into()]));
        }
        let adresse = Adresse::new(adresse).map_err(ErreurApplication::Validation)?;
        let base = self.base.ok_or(ErreurApplication::Indisponible)?;
        Ok(self.oublis.demander(&adresse, base, maintenant, maintenant + reglages::identite().lien_mot_de_passe_s).await?)
    }
}

/// Changer son mot de passe depuis « Mon compte », en donnant l'actuel (FR-006). Le compte est celui
/// du contexte, jamais un autre. L'actuel faux compte comme un échec de connexion (verrou au 5e,
/// freine les essais répétés) et répond `Validation`, jamais `NonIdentifie` : la session reste
/// ouverte. Compte verrouillé : `TropDEssais`, sans rien vérifier d'autre qu'une vérification factice.
/// Le nouveau remplace l'ancien, les **autres** sessions du compte sont fermées.
pub struct ChangerMotDePasse<'a, D: DepotComptes, C: ChangementsDeMotDePasse, H: Hacheur> {
    pub comptes: &'a D,
    pub changements: &'a C,
    pub hacheur: &'a H,
}

impl<D: DepotComptes, C: ChangementsDeMotDePasse, H: Hacheur> ChangerMotDePasse<'_, D, C, H> {
    pub async fn executer(&self, ctx: &Contexte, actuel: &str, nouveau: &str, maintenant: i64) -> Result<(), ErreurApplication> {
        let compte = self.comptes.par_id(&ctx.compte_id).await?.ok_or(ErreurApplication::NonIdentifie)?;
        if compte.est_verrouille(maintenant) {
            self.hacheur.verifier(actuel, None).await;
            return Err(ErreurApplication::TropDEssais);
        }
        let mut regles = Vec::new();
        if actuel.is_empty() {
            regles.push(MESSAGE_ACTUEL_OBLIGATOIRE.to_string());
        }
        if let Err(r) = valider_mot_de_passe(nouveau) {
            regles.extend(r);
        }
        if !regles.is_empty() {
            return Err(ErreurApplication::Validation(regles));
        }
        let empreinte = self.changements.empreinte_actuelle(&compte.id).await?;
        if !self.hacheur.verifier(actuel, empreinte.as_deref()).await {
            self.comptes.noter_echec(&compte.id, maintenant).await?;
            return Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_FAUX.into()]));
        }
        let nouvelle = self.hacheur.hacher(nouveau).await?;
        Ok(self.changements.remplacer(&compte.id, &nouvelle, &ctx.session_id, maintenant).await?)
    }
}

// Tests : application/tests/mot_de_passe.rs (quatre classes, faux adaptateurs en mémoire).
