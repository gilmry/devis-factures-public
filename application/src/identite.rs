//! Cas d'usage de l'identité (S0.8) : ouvrir, lire et fermer une session ; liens à usage unique ;
//! nouveau mot de passe par un lien.
//!
//! Repris de Carnet (`application/src/identite.rs`, commit `0599224c`, licence MIT,
//! AVIS-TIERS.md), **réduit** : sans établissement, invitation, rôle, second facteur, codes de
//! récupération ni journal d'audit (ADR-015, point 3) ; un seul état de session. Gardé de Carnet :
//! toute réponse d'échec de connexion est **identique** et de même coût (vérification factice
//! quand le compte n'existe pas, ou qu'il est verrouillé, en attente ou fermé) ; 5 échecs
//! verrouillent le compte, de plus en plus longtemps, verrou gardé en base ; un nouveau mot de
//! passe choisi par le lien lève le verrou et ferme les sessions. L'identité d'une requête est un
//! [`Contexte`] construit depuis la session **seule**. L'inscription libre est la story 1.1.

use domaine::identite::{valider_mot_de_passe, Adresse, DepotComptes, Hacheur, LiensUniques, Sessions, UsageLien};

use crate::ErreurApplication;

use domaine::reglages::{self, ReglagesIdentite};

/// Durée d'une session : 30 jours **glissants**, révocable (défaut O9, ADR-005 amendée). Défaut
/// seulement : la durée en vigueur est un réglage (`DF_SESSION_DUREE_S`, E68), lue par
/// `domaine::reglages::identite()`.
pub const SESSION_DUREE_S: i64 = ReglagesIdentite::ADR_005.session_duree_s;
/// Lien de confirmation de l'adresse : 24 heures (ADR-005, amendement 2). Défaut, idem.
pub const CONFIRMATION_DUREE_S: i64 = ReglagesIdentite::ADR_005.lien_confirmation_s;
/// Lien de nouveau mot de passe : une heure (ADR-005). Défaut, idem.
pub const NOUVEAU_MOT_DE_PASSE_DUREE_S: i64 = ReglagesIdentite::ADR_005.lien_mot_de_passe_s;

/// Identité d'une requête : **toujours** tirée de la session, jamais du corps ni de l'adresse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contexte {
    pub compte_id: String,
    pub session_id: String,
}

/// État rendu par la connexion : une seule valeur aujourd'hui, la place du second facteur est
/// gardée sans rupture du contrat (ADR-014).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatConnexion {
    Complete,
}

impl EtatConnexion {
    pub fn as_str(&self) -> &'static str {
        "complete"
    }
}

/// Ouvrir une session : adresse et mot de passe. Tout échec répond `NonIdentifie`, au même coût,
/// que le compte existe ou non, qu'il soit verrouillé ou non.
pub struct SeConnecter<'a, D: DepotComptes, S: Sessions, H: Hacheur> {
    pub comptes: &'a D,
    pub sessions: &'a S,
    pub hacheur: &'a H,
}

impl<D: DepotComptes, S: Sessions, H: Hacheur> SeConnecter<'_, D, S, H> {
    /// Rend l'état de la connexion et le **secret** de la session, à poser dans un cookie.
    pub async fn executer(&self, adresse: &str, mdp: &str, maintenant: i64) -> Result<(EtatConnexion, String), ErreurApplication> {
        // Un mot de passe hors bornes (moins de 12, plus de 128 caractères) ne peut être celui
        // d'aucun compte : il échoue à la vérification comme un autre, au même coût.
        let trouve = match Adresse::new(adresse) {
            Ok(a) => self.comptes.par_adresse(&a).await?,
            Err(_) => None,
        };
        let Some((compte, empreinte)) = trouve else {
            self.hacheur.verifier(mdp, None).await;
            return Err(ErreurApplication::NonIdentifie);
        };
        if compte.est_verrouille(maintenant) || !compte.peut_se_connecter() {
            self.hacheur.verifier(mdp, None).await;
            return Err(ErreurApplication::NonIdentifie);
        }
        if !self.hacheur.verifier(mdp, empreinte.as_deref()).await {
            self.comptes.noter_echec(&compte.id, maintenant).await?;
            return Err(ErreurApplication::NonIdentifie);
        }
        self.comptes.noter_succes(&compte.id).await?;
        let secret = self.sessions.ouvrir(&compte.id, maintenant, maintenant + reglages::identite().session_duree_s).await?;
        Ok((EtatConnexion::Complete, secret))
    }
}

/// Le contexte d'une requête depuis le secret de sa session : `NonIdentifie` si la session est
/// inconnue, fermée, échue, ou si son compte n'est plus actif. L'échéance est repoussée à l'usage.
pub struct ContexteDeSession<'a, D: DepotComptes, S: Sessions> {
    pub comptes: &'a D,
    pub sessions: &'a S,
}

impl<D: DepotComptes, S: Sessions> ContexteDeSession<'_, D, S> {
    pub async fn executer(&self, secret: &str, maintenant: i64) -> Result<Contexte, ErreurApplication> {
        let session = self.sessions.resoudre(secret, maintenant).await?.ok_or(ErreurApplication::NonIdentifie)?;
        let compte = self.comptes.par_id(&session.compte_id).await?.ok_or(ErreurApplication::NonIdentifie)?;
        if !compte.peut_se_connecter() {
            return Err(ErreurApplication::NonIdentifie);
        }
        // Glissante : une session utilisée vit encore sa durée entière (30 jours par défaut), écrite au
        // plus une fois par pas (une heure ; moins pour une session courte, E68).
        let r = reglages::identite();
        if session.expire_le - maintenant < r.session_duree_s - r.pas_de_prolongation_s() {
            self.sessions.prolonger(&session.id, maintenant + r.session_duree_s).await?;
        }
        Ok(Contexte { compte_id: compte.id, session_id: session.id })
    }
}

/// L'adresse du compte du contexte (« Mon compte », story 1.2). Un compte disparu depuis l'ouverture
/// de la session : `NonIdentifie`, comme une session qui ne vaut plus.
pub struct AdresseDuCompte<'a, D: DepotComptes> {
    pub comptes: &'a D,
}

impl<D: DepotComptes> AdresseDuCompte<'_, D> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Adresse, ErreurApplication> {
        let compte = self.comptes.par_id(&ctx.compte_id).await?.ok_or(ErreurApplication::NonIdentifie)?;
        Ok(compte.adresse)
    }
}

/// Fermer la session du contexte : son cookie rejoué ensuite est refusé.
pub struct SeDeconnecter<'a, S: Sessions> {
    pub sessions: &'a S,
}

impl<S: Sessions> SeDeconnecter<'_, S> {
    pub async fn executer(&self, ctx: &Contexte, maintenant: i64) -> Result<(), ErreurApplication> {
        Ok(self.sessions.fermer(&ctx.session_id, maintenant).await?)
    }
}

/// Émettre un lien à usage unique pour un compte : rend le secret, à remettre une seule fois (dans
/// un courriel de la file, S0.10). La durée dépend de l'usage.
pub struct EmettreLien<'a, L: LiensUniques> {
    pub liens: &'a L,
}

impl<L: LiensUniques> EmettreLien<'_, L> {
    pub async fn executer(&self, compte_id: &str, usage: UsageLien, maintenant: i64) -> Result<String, ErreurApplication> {
        let r = reglages::identite();
        let duree = match usage {
            UsageLien::Confirmation => r.lien_confirmation_s,
            UsageLien::NouveauMotDePasse => r.lien_mot_de_passe_s,
        };
        Ok(self.liens.creer(compte_id, usage, maintenant, maintenant + duree).await?)
    }
}

/// Choisir un nouveau mot de passe par le lien : le lien est consommé (une seule fois), le verrou
/// levé, les sessions du compte fermées. Lien inconnu, échu ou déjà utilisé : `Introuvable`.
pub struct NouveauMotDePasseParLien<'a, D: DepotComptes, L: LiensUniques, H: Hacheur> {
    pub comptes: &'a D,
    pub liens: &'a L,
    pub hacheur: &'a H,
}

impl<D: DepotComptes, L: LiensUniques, H: Hacheur> NouveauMotDePasseParLien<'_, D, L, H> {
    pub async fn executer(&self, secret: &str, mdp: &str, maintenant: i64) -> Result<(), ErreurApplication> {
        valider_mot_de_passe(mdp).map_err(ErreurApplication::Validation)?;
        let empreinte = self.hacheur.hacher(mdp).await?;
        let compte_id = self
            .liens
            .consommer(secret, UsageLien::NouveauMotDePasse, maintenant)
            .await?
            .ok_or(ErreurApplication::Introuvable)?;
        Ok(self.comptes.changer_mot_de_passe(&compte_id, &empreinte, maintenant).await?)
    }
}
