//! Story 8.2 — ce que l'extraction des documents conservés lit et écrit hors de la copie de 1.5
//! (ADR-017, point 7). Trois gestes :
//! - **l'état du compte désigné**, sous l'accès de plateforme énuméré
//!   ([`AccesPlateforme::Extraction`]) : la ligne `compte` (table globale) et, pour un compte qui
//!   n'existe plus, ses lignes au journal des effacements (lecture seule) ;
//! - **l'échéance écrite de chaque document conservé**, dans la transaction du compte, en lecture
//!   seule (la plus tardive : une échéance ne recule jamais) ;
//! - **la trace**, dans `trace_extraction` (migration 1301) : table globale **en ajout seul, jamais
//!   effacée**, qui survit au compte. Elle ne garde de l'adresse de remise et de l'archive que leur
//!   **empreinte** (SHA-256) ; l'adresse en clair s'arrête ici.
use chrono::{DateTime, NaiveDate, Utc};
use domaine::extraction::{CompteAExtraire, CompteFerme, EcheanceEcrite, Extraction, Extractions};
use domaine::RepoError;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::proprietaire::{transaction_plateforme, transaction_proprietaire_lecture, AccesPlateforme};
use crate::sonde::erreur_depot;

pub struct ExtractionsSqlx {
    pool: PgPool,
}

impl ExtractionsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// L'empreinte gardée à la place d'une donnée : SHA-256, en hexadécimal.
pub fn empreinte(octets: &[u8]) -> String {
    Sha256::digest(octets).iter().map(|b| format!("{b:02x}")).collect()
}

impl Extractions for ExtractionsSqlx {
    async fn compte(&self, compte: &str) -> Result<CompteAExtraire, RepoError> {
        // Un identifiant mal formé n'est le compte de personne.
        let Ok(id) = crate::compte::uuid(compte) else { return Ok(CompteAExtraire::Inconnu) };
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Extraction).await?;
        let ligne: Option<(String, Option<DateTime<Utc>>, Option<String>)> =
            sqlx::query_as("SELECT etat::text, ferme_le, adresse_de_contact::text FROM compte WHERE id = $1::uuid").bind(&id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        let effaces: i64 = sqlx::query_scalar("SELECT count(*) FROM journal_effacement WHERE compte = $1::uuid").bind(&id).fetch_one(&mut *tx).await.map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let effaces = u32::try_from(effaces).unwrap_or(u32::MAX);
        Ok(match ligne {
            None if effaces > 0 => CompteAExtraire::Efface { documents: effaces },
            None => CompteAExtraire::Inconnu,
            Some((etat, Some(ferme_le), adresse_de_contact)) if etat == "ferme" => {
                CompteAExtraire::Ferme(CompteFerme { ferme_le: ferme_le.to_rfc3339_opts(chrono::SecondsFormat::Secs, true), adresse_de_contact, documents_effaces: effaces })
            }
            Some((etat, _, _)) if etat == "ferme" => return Err(RepoError("compte fermé sans date de fermeture".into())),
            Some(_) => CompteAExtraire::Ouvert,
        })
    }

    async fn echeances(&self, compte: &str) -> Result<Vec<EcheanceEcrite>, RepoError> {
        let mut tx = transaction_proprietaire_lecture(&self.pool, compte).await?;
        let id = crate::compte::uuid(compte)?;
        let lignes: Vec<(String, NaiveDate)> = sqlx::query_as(
            "SELECT e.document_id::text, max(e.echeance) FROM echeance_conservation e \
             WHERE e.compte_id = $1::uuid AND EXISTS (SELECT 1 FROM document_emis d WHERE d.compte_id = e.compte_id AND d.id = e.document_id) \
             GROUP BY e.document_id ORDER BY 1",
        )
        .bind(&id)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(lignes.into_iter().map(|(document_id, e)| EcheanceEcrite { document_id, echeance: e.to_string() }).collect())
    }

    async fn tracer(&self, e: &Extraction<'_>) -> Result<String, RepoError> {
        let compte = crate::compte::uuid(e.compte)?;
        let demande_du = NaiveDate::parse_from_str(e.demande_du, "%Y-%m-%d").map_err(|_| RepoError("trace d'extraction : date de la demande illisible".into()))?;
        let id = uuid::Uuid::new_v4().to_string();
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Extraction).await?;
        sqlx::query(
            "INSERT INTO trace_extraction (id, compte, extrait_le, motif, demande_du, empreinte_adresse, documents, empreinte_archive) \
             VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8)",
        )
        .bind(&id)
        .bind(&compte)
        .bind(crate::temps::instant(e.extrait_le))
        .bind(e.motif)
        .bind(demande_du)
        .bind(e.adresse_de_remise.map(|a| empreinte(a.as_bytes())))
        .bind(i32::try_from(e.documents).unwrap_or(i32::MAX))
        .bind(empreinte(e.archive))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // l'empreinte est celle de SHA-256 (valeur connue), jamais la donnée
    fn empreinte_connue() {
        assert_eq!(empreinte(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(empreinte(b"awa@exemple.invalid").len(), 64);
        assert!(!empreinte(b"awa@exemple.invalid").contains('@'));
    }
}
