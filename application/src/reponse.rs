//! Suivre un devis envoyé : noter la réponse du client (story 4.8), annuler un devis envoyé par
//! erreur (story 4.9). Le devis est lu (sa validité, figée à l'envoi), son état contrôlé par la règle
//! du domaine (`noter_permis`, `annuler_permis` : chaque refus nommé), puis **une** écriture, depuis
//! la version que l'écran a montrée : le dépôt la refait sous le verrou du devis (périmé : rien n'est
//! écrit). Le contenu et la référence du devis ne changent jamais ; la réponse laisse sa trace en
//! ajout seul.
use coeur::commun::{DateCalendaire, Identifiant};
use domaine::devis::LecturesDevis;
use domaine::envoi::EnvoiDevis;
use domaine::reponse::{annuler_permis, noter_permis, IssueSuivi, SensReponse, SuiviDevis};
use domaine::version::Version;

use crate::ecriture::{MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const MESSAGE_SENS_INCONNU: &str = "La réponse doit être « accepte » ou « refuse ».";
pub const MESSAGE_NON_CONFIRMEE: &str = "L'annulation d'un devis envoyé doit être confirmée.";
pub const MESSAGE_SUIVI_PERIME: &str = "Ce devis a changé entre-temps : rien n'est noté. Voici le devis en ligne.";

/// Refus d'une transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurSuivi {
    /// L'état du devis ne le permet pas, ou il a changé entre-temps : le message, rien n'est écrit.
    Refusee(String),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurSuivi {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurSuivi {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

fn version(depuis: Option<u64>) -> Result<Version, ErreurSuivi> {
    match depuis {
        None => Err(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()]).into()),
        Some(v) => Version::depuis(v).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_VERSION.into()]).into()),
    }
}

fn issue(i: IssueSuivi) -> Result<Version, ErreurSuivi> {
    match i {
        IssueSuivi::Faite(v) => Ok(v),
        IssueSuivi::Perimee => Err(ErreurSuivi::Refusee(MESSAGE_SUIVI_PERIME.into())),
        IssueSuivi::Absent => Err(ErreurApplication::Introuvable.into()),
    }
}

/// Noter la réponse à un devis envoyé (4.8), à la date du jour du profil (`aujourd_hui`, P14).
pub struct NoterReponse<'a, D: LecturesDevis, E: EnvoiDevis, S: SuiviDevis> {
    pub devis: &'a D,
    pub etats: &'a E,
    pub suivi: &'a S,
    pub aujourd_hui: DateCalendaire,
}

impl<D: LecturesDevis, E: EnvoiDevis, S: SuiviDevis> NoterReponse<'_, D, E, S> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, sens: &str) -> Result<Version, ErreurSuivi> {
        let depuis = version(depuis)?;
        let sens = SensReponse::lire(sens).ok_or_else(|| ErreurApplication::Validation(vec![MESSAGE_SENS_INCONNU.into()]))?;
        // Un identifiant illisible désigne un devis qui n'existe pas (même réponse qu'un absent).
        Identifiant::analyser(id).map_err(|_| ErreurApplication::Introuvable)?;
        let compte = ctx.compte_id.as_str();
        let b = self.devis.lire(compte, id).await?.ok_or(ErreurApplication::Introuvable)?;
        let e = self.etats.etat(compte, id).await?.ok_or(ErreurApplication::Introuvable)?;
        noter_permis(e.etat, b.brouillon.donnee.validite(), self.aujourd_hui).map_err(|m| ErreurSuivi::Refusee(m.into()))?;
        issue(self.suivi.noter_reponse(compte, id, depuis, sens).await?)
    }
}

/// Annuler un devis envoyé (4.9), après confirmation ; il reste consultable, sa référence gardée.
pub struct AnnulerDevis<'a, E: EnvoiDevis, S: SuiviDevis> {
    pub etats: &'a E,
    pub suivi: &'a S,
}

impl<E: EnvoiDevis, S: SuiviDevis> AnnulerDevis<'_, E, S> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, confirmation: bool) -> Result<Version, ErreurSuivi> {
        let depuis = version(depuis)?;
        if !confirmation {
            return Err(ErreurApplication::Validation(vec![MESSAGE_NON_CONFIRMEE.into()]).into());
        }
        Identifiant::analyser(id).map_err(|_| ErreurApplication::Introuvable)?;
        let compte = ctx.compte_id.as_str();
        let e = self.etats.etat(compte, id).await?.ok_or(ErreurApplication::Introuvable)?;
        annuler_permis(e.etat).map_err(|m| ErreurSuivi::Refusee(m.into()))?;
        issue(self.suivi.annuler(compte, id, depuis).await?)
    }
}
