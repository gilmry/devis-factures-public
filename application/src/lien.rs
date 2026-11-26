//! Le lien d'un devis remis au client (story 5.5) : le professionnel le demande (un devis envoyé, pas
//! expiré : refus nommé sinon) ; le client l'ouvre sans compte. Un jeton inconnu, faux, remplacé par
//! une redemande, ou de forme étrangère répond exactement comme un devis absent (`Introuvable`).
use coeur::commun::{DateCalendaire, Identifiant};
use domaine::devis::LecturesDevis;
use domaine::envoi::EnvoiDevis;
use domaine::lien::{etat_par_lien, lien_permis, DevisParLien, EtatParLien, IssueLien, LiensDocument, UsageDuLien};

use crate::identite::Contexte;
use crate::reponse::ErreurSuivi;
use crate::ErreurApplication;

/// Demander le lien d'un devis envoyé, à la date du jour du profil (`aujourd_hui`, P14).
pub struct ObtenirLien<'a, D: LecturesDevis, E: EnvoiDevis, L: LiensDocument> {
    pub devis: &'a D,
    pub etats: &'a E,
    pub liens: &'a L,
    pub aujourd_hui: DateCalendaire,
}

impl<D: LecturesDevis, E: EnvoiDevis, L: LiensDocument> ObtenirLien<'_, D, E, L> {
    /// Rend le jeton tiré (remis une seule fois) et le devis tel que le lien le montre.
    pub async fn executer(&self, ctx: &Contexte, id: &str, maintenant: i64) -> Result<(String, DevisParLien), ErreurSuivi> {
        Identifiant::analyser(id).map_err(|_| ErreurApplication::Introuvable)?;
        let compte = ctx.compte_id.as_str();
        let b = self.devis.lire(compte, id).await?.ok_or(ErreurApplication::Introuvable)?;
        let e = self.etats.etat(compte, id).await?.ok_or(ErreurApplication::Introuvable)?;
        lien_permis(e.etat, b.brouillon.donnee.validite(), self.aujourd_hui).map_err(|m| ErreurSuivi::Refusee(m.into()))?;
        let IssueLien::Tire(jeton) = self.liens.tirer(compte, id, UsageDuLien::Acceptation, maintenant).await? else {
            return Err(ErreurApplication::Introuvable.into());
        };
        let lu = self.liens.lire(&jeton, UsageDuLien::Acceptation).await?.ok_or_else(|| ErreurApplication::Depot("lien tiré illisible".into()))?;
        Ok((jeton, lu))
    }
}

/// Ouvrir un devis par son lien, sans compte.
pub struct ConsulterParLien<'a, L: LiensDocument> {
    pub liens: &'a L,
    pub aujourd_hui: DateCalendaire,
}

impl<L: LiensDocument> ConsulterParLien<'_, L> {
    pub async fn executer(&self, jeton: &str) -> Result<(EtatParLien, DevisParLien), ErreurApplication> {
        let lu = self.liens.lire(jeton, UsageDuLien::Acceptation).await?.ok_or(ErreurApplication::Introuvable)?;
        let vu = etat_par_lien(lu.etat, lu.validite, self.aujourd_hui).ok_or(ErreurApplication::Introuvable)?;
        Ok((vu, lu))
    }
}

// --- Story 5.6 : le client accepte ou refuse par le lien, avec un code ---------------------------

use domaine::lien::{code_bien_forme, message_ne_vaut_plus, IssueDemandeCode, IssueReponseParLien, RefusCode, ReponsesParLien, REFUS_SANS_ADRESSE};
use domaine::reponse::SensReponse;

/// Pourquoi une demande de code ou une réponse par le lien n'aboutit pas.
#[derive(Debug)]
pub enum ErreurParLien {
    /// Le devis n'attend plus de réponse (répondu, annulé, expiré, ou sans adresse pour le code) : le
    /// message ; rien n'est écrit, aucun essai compté.
    Refusee(String),
    /// Trop de codes demandés pour ce lien dans l'heure.
    TropDeDemandes,
    /// Le code ne mène pas à la réponse : rien n'est écrit, sauf l'essai compté.
    Code(RefusCode),
    /// Le code n'a pas la forme d'un code (six chiffres) : aucun essai compté.
    CodeMalForme,
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurParLien {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurParLien {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

/// Demander un code, envoyé à l'adresse électronique du client que le devis a figée à l'envoi.
pub struct DemanderCode<'a, R: ReponsesParLien> {
    pub reponses: &'a R,
    pub aujourd_hui: DateCalendaire,
}

impl<R: ReponsesParLien> DemanderCode<'_, R> {
    pub async fn executer(&self, jeton: &str, maintenant: i64) -> Result<(), ErreurParLien> {
        match self.reponses.demander_code(jeton, self.aujourd_hui, maintenant).await? {
            IssueDemandeCode::Deposee => Ok(()),
            IssueDemandeCode::Absent => Err(ErreurApplication::Introuvable.into()),
            IssueDemandeCode::NeVautPlus(vu) => Err(ErreurParLien::Refusee(message_ne_vaut_plus(vu).into())),
            IssueDemandeCode::SansAdresse => Err(ErreurParLien::Refusee(REFUS_SANS_ADRESSE.into())),
            IssueDemandeCode::TropDeDemandes => Err(ErreurParLien::TropDeDemandes),
        }
    }
}

/// Accepter ou refuser le devis par son lien, avec le code reçu. Rend le devis tel que le lien le
/// montre après la réponse.
pub struct RepondreParLien<'a, R: ReponsesParLien> {
    pub reponses: &'a R,
    pub aujourd_hui: DateCalendaire,
}

impl<R: ReponsesParLien> RepondreParLien<'_, R> {
    pub async fn executer(&self, jeton: &str, code: &str, sens: SensReponse, maintenant: i64) -> Result<(EtatParLien, DevisParLien), ErreurParLien> {
        if !code_bien_forme(code) {
            return Err(ErreurParLien::CodeMalForme);
        }
        match self.reponses.repondre(jeton, code, sens, self.aujourd_hui, maintenant).await? {
            IssueReponseParLien::Faite(lu) => {
                let vu = etat_par_lien(lu.etat, lu.validite, self.aujourd_hui).ok_or_else(|| ErreurApplication::Depot("devis répondu sans état vu".into()))?;
                Ok((vu, lu))
            }
            IssueReponseParLien::Absent => Err(ErreurApplication::Introuvable.into()),
            IssueReponseParLien::NeVautPlus(vu) => Err(ErreurParLien::Refusee(message_ne_vaut_plus(vu).into())),
            IssueReponseParLien::Code(r) => Err(ErreurParLien::Code(r)),
        }
    }
}
