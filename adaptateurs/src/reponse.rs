//! Persistance du suivi d'un devis envoyé (stories 4.8 et 4.9), SQL écrit à la main (ADR-006). Une
//! transaction du propriétaire par opération (PRO1) : le devis est verrouillé (`FOR UPDATE`), encore
//! `envoye` à la version annoncée, sinon rien n'est écrit ; puis son état et sa version suivante ;
//! pour une réponse, sa trace dans `reponse_devis` (ajout seul, rattachée au document émis).
use chrono::{DateTime, Utc};
use domaine::envoi::EtatDuDevis;
use domaine::reponse::{IssueSuivi, ReponseNotee, SensReponse, SuiviDevis};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

pub struct DepotSuiviSqlx {
    pool: PgPool,
}

impl DepotSuiviSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// La transition `envoye` → `vers`, depuis `depuis` ; rend aussi le document émis du devis.
    async fn transition(&self, compte: &str, id: &str, depuis: Version, vers: EtatDuDevis, reponse: Option<SensReponse>) -> Result<IssueSuivi, RepoError> {
        let Ok(id) = uuid::Uuid::parse_str(id) else { return Ok(IssueSuivi::Absent) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, i64, Option<String>)> = sqlx::query_as("SELECT etat, version, document_id::text FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE")
            .bind(&c)
            .bind(id.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((etat, version, document)) = lu else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueSuivi::Absent);
        };
        if etat != EtatDuDevis::Envoye.cle() || version != depuis.valeur() as i64 {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueSuivi::Perimee);
        }
        let document = document.ok_or_else(|| RepoError("devis envoyé sans document".into()))?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version au plafond".into()))?;
        let maintenant = Utc::now();
        sqlx::query("UPDATE devis SET etat = $3, version = $4, modifie_le = $5 WHERE compte_id = $1::uuid AND id = $2::uuid AND etat = 'envoye'")
            .bind(&c)
            .bind(id.to_string())
            .bind(vers.cle())
            .bind(suivante.valeur() as i64)
            .bind(maintenant)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        if let Some(sens) = reponse {
            sqlx::query("INSERT INTO reponse_devis (compte_id, document_id, reponse, notee_le, notee_par) VALUES ($1::uuid, $2::uuid, $3, $4, 'professionnel')")
                .bind(&c)
                .bind(&document)
                .bind(sens.cle())
                .bind(maintenant)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueSuivi::Faite(suivante))
    }
}

impl SuiviDevis for DepotSuiviSqlx {
    async fn noter_reponse(&self, compte: &str, id: &str, depuis: Version, sens: SensReponse) -> Result<IssueSuivi, RepoError> {
        self.transition(compte, id, depuis, sens.etat(), Some(sens)).await
    }

    async fn annuler(&self, compte: &str, id: &str, depuis: Version) -> Result<IssueSuivi, RepoError> {
        self.transition(compte, id, depuis, EtatDuDevis::Annule, None).await
    }

    async fn reponse(&self, compte: &str, document: &str) -> Result<Option<ReponseNotee>, RepoError> {
        let Ok(document) = uuid::Uuid::parse_str(document) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, DateTime<Utc>, String)> = sqlx::query_as("SELECT reponse, notee_le, notee_par FROM reponse_devis WHERE compte_id = $1::uuid AND document_id = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(document.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lu.map(|(r, t, par)| {
            let sens = SensReponse::lire(&r).ok_or_else(|| RepoError("réponse inconnue".into()))?;
            Ok(ReponseNotee { sens, notee_le: t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true), par_le_lien: par == "client" })
        })
        .transpose()
    }
}
