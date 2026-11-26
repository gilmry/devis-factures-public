//! Suivre un devis envoyé (stories 4.8 et 4.9) : noter la réponse du client (accepté, refusé) ou
//! annuler un devis envoyé par erreur. Seules transitions : `envoye` → `accepte` | `refuse` | `annule`
//! (la base les tient aussi : déclencheur `devis_fige`, migration 0600). « Expiré » n'est pas un état :
//! il se déduit de la validité ([`crate::envoi::est_expire`]) ; un devis expiré ne reçoit plus de
//! réponse, il s'annule encore. La trace d'une réponse est écrite en ajout seul (`reponse_devis`,
//! ADR-017), rattachée au document émis du devis.
use coeur::commun::DateCalendaire;

use crate::envoi::{est_expire, EtatDuDevis};
use crate::version::Version;
use crate::RepoError;

/// La réponse que le professionnel note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensReponse {
    Accepte,
    Refuse,
}

impl SensReponse {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Accepte => "accepte",
            Self::Refuse => "refuse",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        [Self::Accepte, Self::Refuse].into_iter().find(|s| s.cle() == cle)
    }

    /// L'état où la réponse met le devis.
    pub fn etat(&self) -> EtatDuDevis {
        match self {
            Self::Accepte => EtatDuDevis::Accepte,
            Self::Refuse => EtatDuDevis::Refuse,
        }
    }
}

pub const REFUS_BROUILLON_REPONSE: &str = "Un brouillon n'a pas de réponse : envoyez-le d'abord.";
pub const REFUS_EXPIRE: &str = "Ce devis est expiré : sa date de validité est passée, sa réponse ne se note plus.";
pub const REFUS_DEJA_REPONDU: &str = "La réponse à ce devis est déjà notée : elle ne change plus.";
pub const REFUS_ANNULE: &str = "Ce devis est annulé : il ne change plus.";
pub const REFUS_CONVERTI: &str = "Ce devis est converti en facture : il ne change plus.";
pub const REFUS_BROUILLON_ANNULATION: &str = "Un brouillon ne s'annule pas : il se supprime.";

fn fige(etat: EtatDuDevis) -> Option<&'static str> {
    match etat {
        EtatDuDevis::Accepte | EtatDuDevis::Refuse => Some(REFUS_DEJA_REPONDU),
        EtatDuDevis::Annule => Some(REFUS_ANNULE),
        EtatDuDevis::Converti => Some(REFUS_CONVERTI),
        EtatDuDevis::Brouillon | EtatDuDevis::Envoye => None,
    }
}

/// Noter une réponse (4.8) : seulement sur un devis envoyé, et pas expiré. Le refus est nommé.
pub fn noter_permis(etat: EtatDuDevis, validite: Option<DateCalendaire>, aujourd_hui: DateCalendaire) -> Result<(), &'static str> {
    if let Some(r) = fige(etat) {
        return Err(r);
    }
    match etat {
        EtatDuDevis::Brouillon => Err(REFUS_BROUILLON_REPONSE),
        _ if est_expire(etat, validite, aujourd_hui) => Err(REFUS_EXPIRE),
        _ => Ok(()),
    }
}

/// Annuler (4.9) : un devis envoyé, expiré ou non. Un brouillon se supprime ; le reste est figé.
pub fn annuler_permis(etat: EtatDuDevis) -> Result<(), &'static str> {
    if let Some(r) = fige(etat) {
        return Err(r);
    }
    match etat {
        EtatDuDevis::Brouillon => Err(REFUS_BROUILLON_ANNULATION),
        _ => Ok(()),
    }
}

/// Issue d'une transition d'un devis envoyé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueSuivi {
    /// Faite : la version suivante du devis.
    Faite(Version),
    /// Le devis n'est plus envoyé, ou n'est plus à la version annoncée : rien n'est écrit.
    Perimee,
    Absent,
}

/// Une réponse notée, relue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReponseNotee {
    pub sens: SensReponse,
    /// Horodatage du service (ISO-8601, UTC).
    pub notee_le: String,
    /// Story 5.6 : la réponse a été donnée par le client, par le lien (avec le code), et non notée
    /// par le professionnel.
    pub par_le_lien: bool,
}

/// Les transitions d'un devis envoyé, chacune en **une** transaction : devis verrouillé, encore
/// `envoye` à la version annoncée, puis son état ; pour une réponse, sa trace en ajout seul.
#[allow(async_fn_in_trait)]
pub trait SuiviDevis {
    async fn noter_reponse(&self, compte: &str, id: &str, depuis: Version, sens: SensReponse) -> Result<IssueSuivi, RepoError>;
    async fn annuler(&self, compte: &str, id: &str, depuis: Version) -> Result<IssueSuivi, RepoError>;
    /// La réponse notée sur le document émis d'un devis, s'il y en a une.
    async fn reponse(&self, compte: &str, document: &str) -> Result<Option<ReponseNotee>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> DateCalendaire {
        DateCalendaire::analyser(t).unwrap()
    }

    #[test] // @happy — un devis envoyé reçoit sa réponse, l'un ou l'autre sens ; il s'annule
    fn happy_envoye() {
        for s in [SensReponse::Accepte, SensReponse::Refuse] {
            assert_eq!(noter_permis(EtatDuDevis::Envoye, Some(j("2026-12-31")), j("2026-11-19")), Ok(()));
            assert_eq!(SensReponse::lire(s.cle()), Some(s));
            assert_ne!(s.etat(), EtatDuDevis::Envoye);
        }
        assert_eq!(annuler_permis(EtatDuDevis::Envoye), Ok(()));
    }

    #[test] // @negative — brouillon accepté, converti refusé, expiré accepté, réponse déjà notée,
            // annulé ; annuler un brouillon (il se supprime), un converti, un accepté
    fn negative_transitions_interdites() {
        let (v, d) = (Some(j("2026-11-01")), j("2026-11-19"));
        assert_eq!(noter_permis(EtatDuDevis::Brouillon, None, d), Err(REFUS_BROUILLON_REPONSE));
        assert_eq!(noter_permis(EtatDuDevis::Converti, None, d), Err(REFUS_CONVERTI));
        assert_eq!(noter_permis(EtatDuDevis::Envoye, v, d), Err(REFUS_EXPIRE));
        assert_eq!(noter_permis(EtatDuDevis::Accepte, None, d), Err(REFUS_DEJA_REPONDU));
        assert_eq!(noter_permis(EtatDuDevis::Annule, None, d), Err(REFUS_ANNULE));
        assert_eq!(annuler_permis(EtatDuDevis::Brouillon), Err(REFUS_BROUILLON_ANNULATION));
        assert_eq!(annuler_permis(EtatDuDevis::Converti), Err(REFUS_CONVERTI));
        assert_eq!(annuler_permis(EtatDuDevis::Accepte), Err(REFUS_DEJA_REPONDU));
        assert_eq!(annuler_permis(EtatDuDevis::Annule), Err(REFUS_ANNULE));
    }

    #[test] // @edge — validité atteinte le jour même : pas expiré, la réponse se note ; sans validité :
            // jamais expiré ; un devis expiré s'annule
    fn edge_jour_meme_et_sans_validite() {
        assert_eq!(noter_permis(EtatDuDevis::Envoye, Some(j("2026-11-19")), j("2026-11-19")), Ok(()));
        assert_eq!(noter_permis(EtatDuDevis::Envoye, Some(j("2026-11-18")), j("2026-11-19")), Err(REFUS_EXPIRE));
        assert_eq!(noter_permis(EtatDuDevis::Envoye, None, j("2099-01-01")), Ok(()));
        assert!(est_expire(EtatDuDevis::Envoye, Some(j("2026-11-18")), j("2026-11-19")));
        assert_eq!(annuler_permis(EtatDuDevis::Envoye), Ok(()), "expiré : il s'annule encore");
    }

    #[test] // @security — un sens inconnu (une saisie, un état qui n'est pas une réponse) n'est pas lu
    fn security_sens_inconnu() {
        for x in ["", "ACCEPTE", "annule", "envoye", "accepte ", "converti"] {
            assert_eq!(SensReponse::lire(x), None, "{x}");
        }
    }
}
