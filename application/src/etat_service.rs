//! Requête `EtatService` — état de santé du service (route `GET /api/v1/sante`).
//!
//! Reprise de Carnet (`application/src/etat_plateforme.rs`, commit `0599224c`, licence MIT,
//! AVIS-TIERS.md), adaptée : le composant A de Carnet devient « le service » ; **la version n'est
//! plus rendue** (S0.5, `@security` : la route de santé ne révèle ni version ni configuration) ; le
//! port d'horloge est celui du domaine (`Clock`) ; la sonde est déclarée ici, à côté de son seul
//! usage. Elle n'expose **aucun** détail d'infrastructure : ni adresse, ni message d'erreur brut.
#![allow(async_fn_in_trait)]

use domaine::{Clock, RepoError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statut {
    Ok,
    Degrade,
}

impl Statut {
    pub fn as_str(&self) -> &'static str {
        match self {
            Statut::Ok => "ok",
            Statut::Degrade => "degrade",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Etat {
    pub statut: Statut,
    pub base: bool,
    pub horodatage: String,
}

/// Sonde de la persistance : répond si la base est joignable et prête.
pub trait SondePersistance {
    async fn verifier(&self) -> Result<(), RepoError>;
}

pub struct EtatService<'a, S: SondePersistance> {
    pub sonde: &'a S,
    pub horloge: &'a dyn Clock,
}

impl<S: SondePersistance> EtatService<'_, S> {
    pub async fn executer(&self) -> Etat {
        let base = self.sonde.verifier().await.is_ok();
        Etat {
            statut: if base { Statut::Ok } else { Statut::Degrade },
            base,
            horodatage: self.horloge.now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sonde(bool);
    impl SondePersistance for Sonde {
        async fn verifier(&self) -> Result<(), RepoError> {
            if self.0 { Ok(()) } else { Err(RepoError::indisponible()) }
        }
    }
    struct Horloge;
    impl Clock for Horloge {
        fn now(&self) -> String { "2026-11-19T00:00:00Z".into() }
    }

    fn bloquer<F: std::future::Future>(f: F) -> F::Output {
        // Exécuteur minimal (bibliothèque standard seule, contrôle H1) : la sonde d'essai ne suspend jamais.
        use std::task::{Context, Poll, Waker};
        let mut cx = Context::from_waker(Waker::noop());
        let mut f = std::pin::pin!(f);
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    #[test] // @happy — base joignable : ok
    fn base_joignable() {
        let e = bloquer(EtatService { sonde: &Sonde(true), horloge: &Horloge }.executer());
        assert_eq!(e, Etat { statut: Statut::Ok, base: true, horodatage: "2026-11-19T00:00:00Z".into() });
    }

    #[test] // @negative — base injoignable : dégradé, sans détail
    fn base_injoignable() {
        let e = bloquer(EtatService { sonde: &Sonde(false), horloge: &Horloge }.executer());
        assert_eq!(e.statut, Statut::Degrade);
        assert!(!e.base);
    }
}
