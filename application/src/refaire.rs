//! Refaire un devis à partir d'un ancien (story 4.12, FR-080) : `RefaireDevis` lit l'origine du
//! compte (un brouillon, ou l'instantané d'un devis émis, quel que soit son état), en tire un
//! nouveau brouillon selon la règle **du jour** ([`domaine::refaire::refaire`]) et l'écrit sous
//! l'identifiant tiré par l'écran, **rejouable** : le même appui rejoué (réponse perdue, double
//! appui) ne crée rien de plus et rend le même brouillon. L'origine n'est jamais écrite. Origine
//! absente ou d'un autre compte : `Introuvable`, à l'identique, et rien n'est écrit.
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis, RegleDeSaisie};
use domaine::ecriture::{DepotVersionne, IdentifiantDeCreation};
use domaine::refaire::{refaire, OriginesDevis, MESSAGE_MEME_IDENTIFIANT};

use crate::ecriture::{creer_rejouable, RefusEcriture, MESSAGE_IDENTIFIANT};
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Le nouveau brouillon, et ce qui n'a pas été repris de l'origine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refait {
    pub brouillon: BrouillonEnLigne,
    pub avertissements: Vec<String>,
}

pub struct RefaireDevis<'a, D, O>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    O: OriginesDevis,
{
    pub devis: &'a D,
    pub origines: &'a O,
    /// La règle de saisie du compte, celle du jour ; `None` : pays non choisi.
    pub regle: Option<RegleDeSaisie>,
}

impl<D, O> RefaireDevis<'_, D, O>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    O: OriginesDevis,
{
    pub async fn executer(&self, ctx: &Contexte, origine: &str, id: &str) -> Result<Refait, RefusEcriture<BrouillonDeDevis>> {
        let Some(nouveau) = IdentifiantDeCreation::analyser(id) else {
            return Err(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]).into());
        };
        let Some(origine) = IdentifiantDeCreation::analyser(origine) else { return Err(ErreurApplication::Introuvable.into()) };
        if origine.as_str() == nouveau.as_str() {
            return Err(ErreurApplication::Validation(vec![MESSAGE_MEME_IDENTIFIANT.into()]).into());
        }
        let lue = self.origines.origine(&ctx.compte_id, origine.as_str()).await.map_err(ErreurApplication::from)?.ok_or(ErreurApplication::Introuvable)?;
        let r = refaire(&lue, self.regle.as_ref());
        creer_rejouable(self.devis, &ctx.compte_id, nouveau.as_str(), r.brouillon).await?;
        let brouillon = self
            .devis
            .lire(&ctx.compte_id, nouveau.as_str())
            .await
            .map_err(ErreurApplication::from)?
            .ok_or_else(|| ErreurApplication::Depot("brouillon refait puis introuvable".into()))?;
        Ok(Refait { brouillon, avertissements: r.avertissements })
    }
}

// Tests : application/tests/refaire.rs (quatre classes, faux adaptateur en mémoire).
