//! Cas d'usage du suivi d'activité (story 7.1, FR-060) : `LireAccueil`, lecture seule, protégée
//! (le [`Contexte`] en premier argument) : les plus récents de mes brouillons et de mes clients, et
//! ce qu'il faut pour guider un compte neuf. Rien d'un autre compte.
//!
//! Story 7.2 (FR-061) : `ListerDocuments`, mes documents émis avec leur état du jour (« expiré » se lit
//! à la date donnée par l'appelant), filtrés par type, par état, ou par les deux.
use coeur::commun::DateCalendaire;
use domaine::suivi::{Accueil, DocumentSuivi, EtatSuivi, LecturesAccueil, LecturesDocuments, SommesEnJeu, RECENTS, TYPES_DE_DOCUMENT};

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Story 7.4 : l'accueil dit aussi ce qui attend une action (les devis envoyés sans réponse, ni
/// expirés à `aujourd_hui`) et les documents émis les plus récents, lus par le suivi (7.2).
pub struct LireAccueil<'a, L: LecturesAccueil + LecturesDocuments> {
    pub lectures: &'a L,
    pub aujourd_hui: DateCalendaire,
}

impl<L: LecturesAccueil + LecturesDocuments> LireAccueil<'_, L> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Accueil, ErreurApplication> {
        let mut a = self.lectures.accueil(&ctx.compte_id, RECENTS).await?;
        // Le port promet `RECENTS` au plus ; le cas d'usage le tient quoi qu'il rende.
        a.brouillons.truncate(RECENTS);
        a.clients.truncate(RECENTS);
        let documents = ListerDocuments { documents: self.lectures, aujourd_hui: self.aujourd_hui }.executer(ctx, &FiltreSuivi::default()).await?;
        a.completer(&documents, RECENTS);
        Ok(a)
    }
}

/// Story 7.2 : un type de document inconnu du filtre (refus nommé, 400 ; rien n'est lu).
pub const MESSAGE_TYPE_INCONNU: &str = "Ce type de document n'existe pas.";
/// Story 7.2 : un état inconnu du filtre.
pub const MESSAGE_ETAT_INCONNU: &str = "Cet état de document n'existe pas.";

/// Le filtre du suivi : un type, un état, les deux ou aucun (tout).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FiltreSuivi {
    pub type_document: Option<String>,
    pub etat: Option<String>,
}

/// Mes documents émis, le plus récent d'abord, chacun avec son état à la date `aujourd_hui`.
pub struct ListerDocuments<'a, D: LecturesDocuments> {
    pub documents: &'a D,
    pub aujourd_hui: DateCalendaire,
}

impl<D: LecturesDocuments> ListerDocuments<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, filtre: &FiltreSuivi) -> Result<Vec<DocumentSuivi>, ErreurApplication> {
        let mut regles = Vec::new();
        let type_document = filtre.type_document.as_deref().filter(|t| !t.is_empty());
        if type_document.is_some_and(|t| !TYPES_DE_DOCUMENT.contains(&t)) {
            regles.push(MESSAGE_TYPE_INCONNU.to_string());
        }
        let etat = match filtre.etat.as_deref().filter(|e| !e.is_empty()) {
            None => None,
            Some(e) => match EtatSuivi::lire(e) {
                Some(e) => Some(e),
                None => {
                    regles.push(MESSAGE_ETAT_INCONNU.to_string());
                    None
                }
            },
        };
        if !regles.is_empty() {
            return Err(ErreurApplication::Validation(regles));
        }
        Ok(self
            .documents
            .documents(&ctx.compte_id)
            .await?
            .into_iter()
            .map(|document| DocumentSuivi { etat: EtatSuivi::de(&document, self.aujourd_hui), document })
            .filter(|d| type_document.is_none_or(|t| d.document.type_document == t) && etat.is_none_or(|e| d.etat == e))
            .collect())
    }
}

// Tests : application/tests/suivi.rs (faux adaptateur).

/// Story 7.3 (FR-062) : les sommes en jeu du compte, calculées par le service seul sur ses documents
/// émis (état du jour à `aujourd_hui`), dans `monnaie`, celle du profil du compte (lue par l'appelant
/// dans le réglage gardé, jamais reçue de l'écran) ; aucune : rien n'est compté.
pub struct LireSommesEnJeu<'a, D: LecturesDocuments> {
    pub documents: &'a D,
    pub aujourd_hui: DateCalendaire,
    pub monnaie: Option<&'a str>,
}

impl<D: LecturesDocuments> LireSommesEnJeu<'_, D> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<SommesEnJeu, ErreurApplication> {
        let documents = ListerDocuments { documents: self.documents, aujourd_hui: self.aujourd_hui }.executer(ctx, &FiltreSuivi::default()).await?;
        Ok(SommesEnJeu::de(&documents, self.monnaie))
    }
}
