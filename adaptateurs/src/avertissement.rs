//! Persistance de la trace « avertissement montré » (story 6.10), SQL écrit à la main (ADR-006), table
//! 0800. Transaction du propriétaire (S0.9) ; chaque requête nomme le compte. Un sujet qui n'est pas
//! un identifiant n'a jamais été montré (aucune erreur de forme ne fuit).
use domaine::avertissement::DepotAvertissements;
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

pub struct DepotAvertissementsSqlx {
    pool: PgPool,
}

impl DepotAvertissementsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn sujet(s: &str) -> Option<String> {
    uuid::Uuid::parse_str(s).ok().map(|u| u.to_string())
}

impl DepotAvertissements for DepotAvertissementsSqlx {
    async fn presenter(&self, compte: &str, s: &str, texte: &str) -> Result<(), RepoError> {
        let s = sujet(s).ok_or_else(|| RepoError("sujet d'avertissement illisible".into()))?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        sqlx::query(
            "INSERT INTO avertissement_presente (compte_id, sujet, texte, presente_le) VALUES ($1::uuid, $2::uuid, $3, $4) \
             ON CONFLICT (compte_id, sujet) DO UPDATE SET texte = EXCLUDED.texte, presente_le = EXCLUDED.presente_le",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(s)
        .bind(texte)
        .bind(instant(maintenant()))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)
    }

    async fn lire(&self, compte: &str, s: &str) -> Result<Option<String>, RepoError> {
        let Some(s) = sujet(s) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let t: Option<String> = sqlx::query_scalar("SELECT texte FROM avertissement_presente WHERE compte_id = $1::uuid AND sujet = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(s)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(t)
    }
}
