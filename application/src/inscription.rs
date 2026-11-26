//! Cas d'usage de l'inscription (story 1.1, ADR-005 amendée, décision O3) : demander une
//! inscription (adresse seule, réponse toujours identique), confirmer son adresse en choisissant son
//! mot de passe (le compte devient actif, la session s'ouvre), effacer les comptes en attente échus.
//!
//! Neuf : Carnet n'a que des comptes invités ; le déroulé suit l'activation d'un compte invité de
//! Carnet (`application/src/identite.rs`, lu, non repris : lien à usage unique, choix du mot de passe,
//! session ouverte), sans rôle ni second facteur. Les règles (décision, garde-fou) sont dans le
//! domaine ; l'adaptateur les applique en une écriture.

use domaine::identite::{valider_mot_de_passe, Adresse, Hacheur, Sessions};
use domaine::inscription::{Inscriptions, IssueDemande};

use crate::identite::EtatConnexion;
use domaine::reglages;
use crate::ErreurApplication;

pub const MESSAGE_ADRESSE_OBLIGATOIRE: &str = "L'adresse électronique est obligatoire.";

/// Demander une inscription. `base` : l'adresse publique du service (configuration) ; sans elle,
/// aucun lien ne peut être écrit : refus `Indisponible`, jamais un succès muet. Une adresse bien
/// formée rend **toujours** `Ok`, compte ou non, garde-fou atteint ou non ; `Some(id)` nomme le
/// message déposé (à envoyer aussitôt), à l'usage du seul appelant, jamais de l'écran.
pub struct DemanderInscription<'a, I: Inscriptions> {
    pub inscriptions: &'a I,
    pub base: Option<&'a str>,
}

impl<I: Inscriptions> DemanderInscription<'_, I> {
    pub async fn executer(&self, adresse: &str, maintenant: i64) -> Result<Option<String>, ErreurApplication> {
        if adresse.trim().is_empty() {
            return Err(ErreurApplication::Validation(vec![MESSAGE_ADRESSE_OBLIGATOIRE.into()]));
        }
        let adresse = Adresse::new(adresse).map_err(ErreurApplication::Validation)?;
        let base = self.base.ok_or(ErreurApplication::Indisponible)?;
        match self.inscriptions.demander(&adresse, base, maintenant, maintenant + reglages::identite().lien_confirmation_s).await? {
            IssueDemande::Deposee(id) => Ok(Some(id)),
            IssueDemande::Freinee => Ok(None),
        }
    }
}

/// Confirmer son adresse par le lien reçu et choisir son mot de passe : le lien est consommé une
/// seule fois, le compte en attente devient actif, une session s'ouvre (rend son secret, à poser dans
/// un cookie). Lien inconnu, échu, déjà utilisé : `Introuvable`. Le mot de passe est vérifié
/// **avant** de toucher au lien : un mot de passe refusé ne le consomme pas.
pub struct ConfirmerAdresse<'a, I: Inscriptions, S: Sessions, H: Hacheur> {
    pub inscriptions: &'a I,
    pub sessions: &'a S,
    pub hacheur: &'a H,
}

impl<I: Inscriptions, S: Sessions, H: Hacheur> ConfirmerAdresse<'_, I, S, H> {
    pub async fn executer(&self, secret: &str, mdp: &str, maintenant: i64) -> Result<(EtatConnexion, String), ErreurApplication> {
        valider_mot_de_passe(mdp).map_err(ErreurApplication::Validation)?;
        let empreinte = self.hacheur.hacher(mdp).await?;
        let compte = self.inscriptions.activer(secret, &empreinte, maintenant).await?.ok_or(ErreurApplication::Introuvable)?;
        let session = self.sessions.ouvrir(&compte, maintenant, maintenant + reglages::identite().session_duree_s).await?;
        Ok((EtatConnexion::Complete, session))
    }
}

/// Effacer les comptes en attente dont le lien est échu (tâche du serveur ; la demande suivante pour
/// la même adresse le fait aussi, pour elle seule).
pub struct EffacerComptesEnAttente<'a, I: Inscriptions> {
    pub inscriptions: &'a I,
}

impl<I: Inscriptions> EffacerComptesEnAttente<'_, I> {
    pub async fn executer(&self, maintenant: i64) -> Result<u64, ErreurApplication> {
        Ok(self.inscriptions.effacer_en_attente_echus(maintenant).await?)
    }
}
