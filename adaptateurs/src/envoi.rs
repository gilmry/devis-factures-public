//! Persistance de l'envoi d'un devis (story 4.7), SQL écrit à la main (ADR-006). Table du
//! propriétaire : chaque opération ouvre une transaction du propriétaire (PRO1).
//!
//! L'envoi, dans **une** transaction : le devis est verrouillé (`SELECT … FOR UPDATE`) ; s'il n'est
//! plus un brouillon à la version annoncée, rien n'est écrit (périmé, ou absent) ; sinon le corps de
//! l'émission de S0.19 est joué dans la même transaction (`emission::emettre_dans` : compteur
//! verrouillé, scellement sous le verrou, document inséré, logo figé) ; puis le devis passe à
//! `envoye`, cite son document émis et prend sa version suivante. Un refus de sceller abandonne tout :
//! aucune référence consommée. La base refuse ensuite toute modification du devis envoyé et de ses
//! lignes (migration 0600).
use chrono::Utc;
use domaine::emission::{DocumentEmis, RefusEmission};
use domaine::envoi::{EnvoiDevis, EtatDuDevis, EtatEnLigne, IssueEnvoi};
use domaine::logo::Logo;
use domaine::version::Version;
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

pub struct DepotEnvoiSqlx {
    pool: PgPool,
}

impl DepotEnvoiSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// L'identifiant d'un document émis, tiré à l'envoi (UUID).
pub fn nouvel_identifiant() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// La référence d'un document émis, depuis sa série et son rang (préfixe de la série, puis rang).
pub fn reference(serie: &str, rang: u64) -> String {
    coeur::emission::numerotation::reference(serie, rang)
}

fn identifiant(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de devis illisible".into()))
}

fn etat(cle: &str) -> Result<EtatDuDevis, RepoError> {
    EtatDuDevis::lire(cle).ok_or_else(|| RepoError("état de devis inconnu".into()))
}

fn version(v: i64) -> Result<Version, RepoError> {
    u64::try_from(v).ok().and_then(|v| Version::depuis(v).ok()).ok_or_else(|| RepoError("version illisible".into()))
}

impl EnvoiDevis for DepotEnvoiSqlx {
    async fn envoyer<F>(&self, compte: &str, id: &str, depuis: Version, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        let c = crate::compte::uuid(compte)?;
        let id = identifiant(id)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, i64)> = sqlx::query_as("SELECT etat, version FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE")
            .bind(&c)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((e, v)) = lu else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueEnvoi::Absent);
        };
        if etat(&e)? != EtatDuDevis::Brouillon || version(v)? != depuis {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueEnvoi::Perime);
        }
        let doc = match crate::emission::emettre_dans(&mut tx, compte, serie, logo, sceller).await? {
            Ok(d) => d,
            Err(refus) => {
                tx.rollback().await.map_err(erreur_depot)?;
                return Ok(IssueEnvoi::Refuse(refus));
            }
        };
        let suivante = depuis.suivante().map_err(|_| RepoError("version au plafond".into()))?;
        let n = sqlx::query(
            "UPDATE devis SET etat = 'envoye', document_id = $3::uuid, version = $4, modifie_le = $5 \
             WHERE compte_id = $1::uuid AND id = $2::uuid AND etat = 'brouillon' AND version = $6",
        )
        .bind(&c)
        .bind(&id)
        .bind(doc.id().as_str())
        .bind(suivante.valeur() as i64)
        .bind(Utc::now())
        .bind(depuis.valeur() as i64)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?
        .rows_affected();
        if n != 1 {
            return Err(RepoError("le devis verrouillé a changé pendant l'envoi : rien n'est écrit".into()));
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueEnvoi::Envoye(doc))
    }

    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatEnLigne>, RepoError> {
        let Ok(id) = identifiant(id) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, i64, Option<String>)> = sqlx::query_as("SELECT etat, version, document_id::text FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lu.map(|(e, v, d)| Ok(EtatEnLigne { etat: etat(&e)?, version: version(v)?, document: d })).transpose()
    }

    async fn etats(&self, compte: &str) -> Result<Vec<(String, EtatDuDevis, Option<String>)>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lus: Vec<(String, String, Option<String>, Option<i64>)> = sqlx::query_as(
            "SELECT d.id::text, d.etat, e.serie, e.rang FROM devis d \
             LEFT JOIN document_emis e ON e.compte_id = d.compte_id AND e.id = d.document_id WHERE d.compte_id = $1::uuid",
        )
        .bind(crate::compte::uuid(compte)?)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lus.into_iter()
            .map(|(id, e, serie, rang)| {
                let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
                    (Some(s), Some(r)) => Some(reference(&s, r)),
                    _ => None,
                };
                Ok((id, etat(&e)?, reference))
            })
            .collect()
    }
}
