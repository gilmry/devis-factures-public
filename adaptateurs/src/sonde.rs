//! Sonde de la base et classement des pannes de persistance (S0.5). Écrit à neuf, sur le modèle de
//! `SondeSqlx` de Carnet (`adaptateurs/src/persistance.rs`) : une requête `SELECT 1`.

use application::etat_service::SondePersistance;
use domaine::RepoError;
use sqlx::postgres::PgPool;

/// Une panne de la base : **injoignable** (connexion refusée, délai d'attente d'une connexion
/// dépassé, pool fermé, liaison chiffrée rompue) devient [`RepoError::indisponible`], que
/// l'application traduit en 503 ; toute autre erreur garde son détail, qui n'ira qu'au journal
/// du serveur sous forme de catégorie.
pub fn erreur_depot(e: sqlx::Error) -> RepoError {
    match e {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) | sqlx::Error::Tls(_) => {
            RepoError::indisponible()
        }
        autre => RepoError(autre.to_string()),
    }
}

pub struct SondeSqlx {
    pool: PgPool,
}

impl SondeSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl SondePersistance for SondeSqlx {
    async fn verifier(&self) -> Result<(), RepoError> {
        sqlx::query("SELECT 1").execute(&self.pool).await.map(|_| ()).map_err(erreur_depot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @negative — base injoignable : indisponible, pas une panne interne
    fn injoignable_devient_indisponible() {
        assert!(erreur_depot(sqlx::Error::PoolTimedOut).est_indisponible());
        assert!(erreur_depot(sqlx::Error::Io(std::io::Error::from(std::io::ErrorKind::ConnectionRefused))).est_indisponible());
        assert!(!erreur_depot(sqlx::Error::RowNotFound).est_indisponible());
    }
}
