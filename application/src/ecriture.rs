//! Cas d'usage des écritures sûres (S0.12, ADR-009), génériques sur le port
//! `domaine::ecriture::DepotVersionne` : toute donnée modifiable s'en sert (2.1, 3.1 et suivantes).
//!
//! - **Créer est rejouable** : la création porte son identifiant, tiré par l'écran. Rejouée à
//!   l'identique, elle ne crée rien de plus et rend la même réponse que la première fois ; le même
//!   identifiant avec un autre contenu est un **conflit**, jamais un écrasement.
//! - **Modifier dit de quelle version on part** : appliquée seulement si c'est la version en ligne ;
//!   sinon conflit (409), avec **la version en ligne** ; donnée absente : introuvable (404).
use domaine::ecriture::{DepotVersionne, IdentifiantDeCreation, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;

use crate::ErreurApplication;

/// Refus d'une écriture : un conflit porte la version en ligne (celle du compte, et elle seule) ;
/// tout autre refus est une erreur d'application ordinaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusEcriture<T> {
    Conflit(Versionnee<T>),
    Autre(ErreurApplication),
}

impl<T> From<RepoError> for RefusEcriture<T> {
    fn from(e: RepoError) -> Self {
        RefusEcriture::Autre(ErreurApplication::from(e))
    }
}

impl<T> From<ErreurApplication> for RefusEcriture<T> {
    fn from(e: ErreurApplication) -> Self {
        RefusEcriture::Autre(e)
    }
}

pub const MESSAGE_IDENTIFIANT: &str = "L'identifiant de création doit être un UUID (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx).";
pub const MESSAGE_SANS_VERSION: &str = "Une modification doit dire de quelle version elle part.";
pub const MESSAGE_VERSION: &str = "La version de départ doit être un entier positif.";

fn identifiant(id: &str) -> Result<IdentifiantDeCreation, ErreurApplication> {
    IdentifiantDeCreation::analyser(id).ok_or_else(|| ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]))
}

/// Créer sous l'identifiant tiré par l'écran. Rejouer la même création rend ce qu'a rendu la
/// première (tant que la donnée n'a pas été modifiée depuis) ; un autre contenu est un conflit.
pub async fn creer_rejouable<T, D>(depot: &D, compte: &str, id: &str, donnee: T) -> Result<Versionnee<T>, RefusEcriture<T>>
where
    T: PartialEq,
    D: DepotVersionne<T>,
{
    let id = identifiant(id)?;
    match depot.inserer_si_absente(compte, id.as_str(), &donnee).await? {
        Insertion::Inseree(v) => Ok(v),
        Insertion::DejaLa(v) if v.version == Version::initiale() && v.donnee == donnee => Ok(v),
        Insertion::DejaLa(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
    }
}

/// Modifier depuis une version annoncée : la seule écriture qui remplace une donnée.
pub async fn modifier_depuis_version<T, D>(
    depot: &D,
    compte: &str,
    id: &str,
    depuis: Option<u64>,
    donnee: T,
) -> Result<Versionnee<T>, RefusEcriture<T>>
where
    D: DepotVersionne<T>,
{
    let mut regles = Vec::new();
    let id = identifiant(id).map_err(|_| regles.push(MESSAGE_IDENTIFIANT.to_string())).ok();
    let depuis = match depuis {
        None => {
            regles.push(MESSAGE_SANS_VERSION.into());
            None
        }
        Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
    };
    let (Some(id), Some(depuis)) = (id, depuis) else {
        return Err(ErreurApplication::Validation(regles).into());
    };
    match depot.remplacer_si_version(compte, id.as_str(), depuis, &donnee).await? {
        Remplacement::Remplacee(v) => Ok(v),
        Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
        Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
    }
}

// Tests : application/tests/ecriture.rs (quatre classes, faux adaptateur en mémoire).
