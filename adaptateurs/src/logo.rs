//! Dépôt sqlx du logo de l'entreprise (story S4) : une ligne par compte, **remplacée** à chaque
//! dépôt. Table du propriétaire : chaque accès passe par une transaction du propriétaire (S0.9).
//!
//! Repris de Carnet (`adaptateurs/src/logo.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **transposé** de l'établissement au compte, sans journal (le projet n'en a pas), avec
//! l'empreinte et les dimensions de l'image ré-encodée ; SQL de la table du projet (`0301_logo`).
//!
//! Story S4, au Sprint 8 : la lecture d'une **image figée** (`image_emise`) par son empreinte, pour le
//! rendu d'un document émis (5.1), dans la transaction du propriétaire (écrit à neuf).
use domaine::logo::{DepotLogos, ImageFigee, ImagesFigees, Logo, TypeImage};
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

pub struct DepotLogosSqlx {
    pool: PgPool,
}

impl DepotLogosSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotLogos for DepotLogosSqlx {
    async fn lire(&self, compte: &str) -> Result<Option<Logo>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let l: Option<(String, Vec<u8>, String, i32, i32)> = sqlx::query_as(
            "SELECT type_image, octets, empreinte, largeur, hauteur FROM logo_entreprise WHERE compte_id = $1::uuid",
        )
        .bind(crate::compte::uuid(compte)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        l.map(|(t, octets, empreinte, largeur, hauteur)| {
            let type_image = TypeImage::depuis_mime(&t).ok_or_else(|| RepoError("type d'image illisible".into()))?;
            Ok(Logo { type_image, octets, empreinte: empreinte.trim().to_string(), largeur: largeur as u32, hauteur: hauteur as u32 })
        })
        .transpose()
    }

    async fn deposer(&self, compte: &str, logo: &Logo) -> Result<(), RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        sqlx::query(
            "INSERT INTO logo_entreprise (compte_id, type_image, octets, empreinte, largeur, hauteur, depose_le) \
             VALUES ($1::uuid, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (compte_id) DO UPDATE SET type_image = EXCLUDED.type_image, octets = EXCLUDED.octets, \
             empreinte = EXCLUDED.empreinte, largeur = EXCLUDED.largeur, hauteur = EXCLUDED.hauteur, depose_le = EXCLUDED.depose_le",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(logo.type_image.mime())
        .bind(&logo.octets)
        .bind(&logo.empreinte)
        .bind(logo.largeur as i32)
        .bind(logo.hauteur as i32)
        .bind(instant(maintenant()))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)
    }

    async fn retirer(&self, compte: &str) -> Result<bool, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let r = sqlx::query("DELETE FROM logo_entreprise WHERE compte_id = $1::uuid")
            .bind(crate::compte::uuid(compte)?)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(r.rows_affected() > 0)
    }
}

/// Images figées à l'émission (`image_emise`, en ajout seul) : lecture seule, par l'empreinte que
/// l'instantané d'un document cite.
pub struct ImagesFigeesSqlx {
    pool: PgPool,
}

impl ImagesFigeesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Lit l'image figée sous `empreinte`, dans la transaction ouverte (celle du propriétaire du compte).
pub(crate) async fn image_figee_dans(tx: &mut sqlx::PgConnection, compte: &str, empreinte: &str) -> Result<Option<ImageFigee>, RepoError> {
    let l: Option<(String, Vec<u8>)> = sqlx::query_as("SELECT type_image, octets FROM image_emise WHERE compte_id = $1::uuid AND empreinte = $2")
        .bind(crate::compte::uuid(compte)?)
        .bind(empreinte)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(|(t, octets)| {
        let type_image = TypeImage::depuis_mime(&t).ok_or_else(|| RepoError("type d'image figée illisible".into()))?;
        Ok(ImageFigee { type_image, octets })
    })
    .transpose()
}

impl ImagesFigees for ImagesFigeesSqlx {
    async fn image_figee(&self, compte: &str, empreinte: &str) -> Result<Option<ImageFigee>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let i = image_figee_dans(&mut tx, compte, empreinte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(i)
    }
}
