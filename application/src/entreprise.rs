//! Cas d'usage de l'identité de l'entreprise (story 2.1) : `LireEntreprise`, `EnregistrerEntreprise`.
//! Protégés : le [`Contexte`] en premier argument, le compte n'est jamais lu ailleurs.
//!
//! **Enregistrer** dit de quelle version il part (S0.12, ADR-009) :
//! - sans version, c'est la première saisie : créée si le compte n'en a pas ; si une identité existe
//!   déjà (saisie ailleurs entre-temps), refus avec la version en ligne, rien n'est écrasé ; la même
//!   première saisie rejouée (double appui, réponse perdue) rend ce qu'elle a rendu ;
//! - avec une version, la modification ne passe que si c'est la version en ligne ; sinon refus avec
//!   la version en ligne ; aucune identité en ligne : introuvable ;
//! - enregistrer sans rien changer, depuis la version en ligne, n'écrit rien et ne fait pas monter la
//!   version (un autre appareil ouvert sur cette version n'est pas mis en conflit pour rien).
use domaine::ecriture::{Insertion, Remplacement, Versionnee};
use domaine::entreprise::{DepotEntreprises, Entreprise, SaisieEntreprise};
use domaine::version::Version;

use crate::ecriture::{RefusEcriture, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

/// L'identité de l'entreprise du compte ; aucune encore : introuvable.
pub struct LireEntreprise<'a, D: DepotEntreprises> {
    pub depot: &'a D,
}

impl<D: DepotEntreprises> LireEntreprise<'_, D> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Versionnee<Entreprise>, ErreurApplication> {
        self.depot.lire(&ctx.compte_id).await?.ok_or(ErreurApplication::Introuvable)
    }
}

/// Enregistrer l'identité de l'entreprise du compte (création ou modification, voir le module).
pub struct EnregistrerEntreprise<'a, D: DepotEntreprises> {
    pub depot: &'a D,
}

impl<D: DepotEntreprises> EnregistrerEntreprise<'_, D> {
    pub async fn executer(
        &self,
        ctx: &Contexte,
        depuis: Option<u64>,
        saisie: &SaisieEntreprise,
    ) -> Result<Versionnee<Entreprise>, RefusEcriture<Entreprise>> {
        let mut regles = Vec::new();
        let entreprise = Entreprise::new(saisie).map_err(|e| regles.extend(e)).ok();
        let depuis = match depuis {
            None => None,
            Some(v) => match Version::depuis(v) {
                Ok(v) => Some(v),
                Err(_) => {
                    regles.push(MESSAGE_VERSION.into());
                    None
                }
            },
        };
        let Some(entreprise) = entreprise.filter(|_| regles.is_empty()) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        let compte = ctx.compte_id.as_str();
        match depuis {
            None => match self.depot.inserer_si_absente(compte, &entreprise).await? {
                Insertion::Inseree(v) => Ok(v),
                Insertion::DejaLa(v) if v.version == Version::initiale() && v.donnee == entreprise => Ok(v),
                Insertion::DejaLa(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            },
            Some(depuis) => {
                if let Some(en_ligne) = self.depot.lire(compte).await? {
                    if en_ligne.version == depuis && en_ligne.donnee == entreprise {
                        return Ok(en_ligne);
                    }
                }
                match self.depot.remplacer_si_version(compte, depuis, &entreprise).await? {
                    Remplacement::Remplacee(v) => Ok(v),
                    Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
                    Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
                }
            }
        }
    }
}

// Tests : application/tests/entreprise.rs (quatre classes, faux dépôt en mémoire).
