//! Secrets à usage de jeton (S0.8) : 32 octets tirés au hasard (générateur du système), remis une
//! seule fois en hexadécimal ; en base, **seulement leur empreinte SHA-256** (une fuite de la table
//! ne donne aucun jeton utilisable). Liens à usage unique (`jeton_lien`).
//!
//! Repris de Carnet (`adaptateurs/src/jetons.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduit** : `empreinte` et `nouveau_secret` gardés tels quels ; retirés le jeton de service du
//! superviseur et le jeton d'assistant (ADR-015, point 3) ; ajouté le dépôt des liens à usage unique
//! (sur le modèle des liens de Carnet, table écrite à neuf).

use domaine::identite::{LiensUniques, UsageLien};
use domaine::RepoError;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::sonde::erreur_depot;
use crate::temps::instant;

fn hex(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{o:02x}")).collect()
}

/// Empreinte SHA-256 hexadécimale d'un secret (64 caractères).
pub fn empreinte(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))
}

/// Nouveau secret aléatoire (64 caractères hexadécimaux, 256 bits d'entropie).
pub fn nouveau_secret() -> String {
    hex(&rand::random::<[u8; 32]>())
}

/// Un secret a la forme de ceux que l'on remet : 64 caractères hexadécimaux. Tout autre est refusé
/// avant d'interroger la base.
pub fn forme_valide(secret: &str) -> bool {
    secret.len() == 64 && secret.bytes().all(|b| b.is_ascii_hexdigit())
}

pub struct LiensSqlx {
    pool: PgPool,
}

impl LiensSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl LiensUniques for LiensSqlx {
    async fn creer(&self, compte_id: &str, usage: UsageLien, maintenant: i64, expire_le: i64) -> Result<String, RepoError> {
        let secret = nouveau_secret();
        sqlx::query(
            "INSERT INTO jeton_lien (id, empreinte, compte_id, usage, cree_le, expire_le) VALUES ($1::uuid, $2, $3::uuid, $4, $5, $6)",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(empreinte(&secret))
        .bind(crate::compte::uuid(compte_id)?)
        .bind(usage.as_str())
        .bind(instant(maintenant))
        .bind(instant(expire_le))
        .execute(&self.pool)
        .await
        .map_err(erreur_depot)?;
        Ok(secret)
    }

    async fn consommer(&self, secret: &str, usage: UsageLien, maintenant: i64) -> Result<Option<String>, RepoError> {
        if !forme_valide(secret) {
            return Ok(None);
        }
        // Une seule écriture conditionnelle : deux consommations au même instant, une seule passe.
        let compte: Option<String> = sqlx::query_scalar(
            "UPDATE jeton_lien SET utilise_le = $3 WHERE empreinte = $1 AND usage = $2 AND utilise_le IS NULL \
             AND expire_le > $3 RETURNING compte_id::text",
        )
        .bind(empreinte(secret))
        .bind(usage.as_str())
        .bind(instant(maintenant))
        .fetch_optional(&self.pool)
        .await
        .map_err(erreur_depot)?;
        Ok(compte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @security — secret de 256 bits, empreinte SHA-256, deux secrets jamais égaux
    fn secrets_et_empreintes() {
        let a = nouveau_secret();
        assert!(forme_valide(&a));
        assert_ne!(a, nouveau_secret());
        assert_eq!(empreinte("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_ne!(empreinte(&a), a);
        assert!(!forme_valide("trop-court") && !forme_valide(&"z".repeat(64)));
    }
}
