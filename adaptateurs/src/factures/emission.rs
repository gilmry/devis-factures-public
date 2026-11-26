//! Persistance de l'émission d'une facture (story 6.3), SQL écrit à la main (ADR-006) : comme
//! l'envoi d'un devis (`crate::envoi`), une transaction du propriétaire (S0.9), chaque requête nomme
//! le compte. La base refuse ensuite toute modification d'une facture émise (migration 0803).
use chrono::Utc;
use domaine::emission::{DocumentEmis, RefusEmission};
use domaine::envoi::IssueEnvoi;
use domaine::factures::{EmissionFactures, EtatDeFactureEnLigne, EtatDeLaFacture, IssueMarquage};
use domaine::logo::Logo;
use domaine::version::Version;
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

fn uuid(s: &str) -> Option<String> {
    uuid::Uuid::parse_str(s).ok().map(|u| u.to_string())
}

fn identifiant(id: &str) -> Result<String, RepoError> {
    uuid(id).ok_or_else(|| RepoError("identifiant de facture illisible".into()))
}

fn etat_facture(cle: &str) -> Result<EtatDeLaFacture, RepoError> {
    EtatDeLaFacture::lire(cle).ok_or_else(|| RepoError("état de facture inconnu".into()))
}

fn version(v: i64) -> Result<Version, RepoError> {
    u64::try_from(v).ok().and_then(|v| Version::depuis(v).ok()).ok_or_else(|| RepoError("version illisible".into()))
}

/// Story 6.3 : l'émission d'une facture, comme l'envoi d'un devis (`crate::envoi`) : **une**
/// transaction du propriétaire ; la facture verrouillée (`FOR UPDATE`) ; plus un brouillon à la
/// version annoncée : rien n'est écrit ; sinon le corps de l'émission de S0.19 est joué dans la même
/// transaction (`emission::emettre_dans`) ; puis la facture passe à `emise`, cite son document et
/// prend sa version suivante. La base refuse ensuite toute modification (migration 0803).
pub struct DepotFacturesSqlx {
    pool: PgPool,
}

impl DepotFacturesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl EmissionFactures for DepotFacturesSqlx {
    async fn emettre<F>(&self, compte: &str, id: &str, depuis: Version, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        let c = crate::compte::uuid(compte)?;
        let id = identifiant(id)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, i64)> = sqlx::query_as("SELECT etat, version FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE")
            .bind(&c)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((e, v)) = lu else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueEnvoi::Absent);
        };
        if etat_facture(&e)? != EtatDeLaFacture::Brouillon || version(v)? != depuis {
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
            "UPDATE brouillon_facture SET etat = 'emise', document_id = $3::uuid, version = $4, modifie_le = $5 \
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
            return Err(RepoError("la facture verrouillée a changé pendant l'émission : rien n'est écrit".into()));
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueEnvoi::Envoye(doc))
    }

    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatDeFactureEnLigne>, RepoError> {
        let Some(id) = uuid(id) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, i64, Option<String>, String)> = sqlx::query_as("SELECT etat, version, document_id::text, type_document FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lu.map(|(e, v, d, t)| {
            // 6.9 : le type gardé par la base ; un mot que le service ne connaît pas n'émet rien.
            let type_document = domaine::acompte::type_de_facture(&t).and_then(coeur::emission::TypeDocument::lire).ok_or_else(|| RepoError("type de facture inconnu".into()))?;
            Ok(EtatDeFactureEnLigne { etat: etat_facture(&e)?, version: version(v)?, document: d, type_document })
        })
        .transpose()
    }

    async fn etats(&self, compte: &str) -> Result<Vec<(String, EtatDeLaFacture, Option<String>)>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lus: Vec<(String, String, Option<String>, Option<i64>)> = sqlx::query_as(
            "SELECT f.id::text, f.etat, e.serie, e.rang FROM brouillon_facture f \
             LEFT JOIN document_emis e ON e.compte_id = f.compte_id AND e.id = f.document_id WHERE f.compte_id = $1::uuid",
        )
        .bind(crate::compte::uuid(compte)?)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lus.into_iter()
            .map(|(id, e, serie, rang)| {
                let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
                    (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
                    _ => None,
                };
                Ok((id, etat_facture(&e)?, reference))
            })
            .collect()
    }

    async fn marquer_envoyee(&self, compte: &str, id: &str, depuis: Version) -> Result<IssueMarquage, RepoError> {
        let Some(id) = uuid(id) else { return Ok(IssueMarquage::Absent) };
        let c = crate::compte::uuid(compte)?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version au plafond".into()))?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let n = sqlx::query(
            "UPDATE brouillon_facture SET etat = 'envoyee', version = $3, modifie_le = $4 \
             WHERE compte_id = $1::uuid AND id = $2::uuid AND etat = 'emise' AND version = $5",
        )
        .bind(&c)
        .bind(&id)
        .bind(suivante.valeur() as i64)
        .bind(Utc::now())
        .bind(depuis.valeur() as i64)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?
        .rows_affected();
        let issue = if n == 1 {
            IssueMarquage::Marquee(suivante)
        } else {
            let existe: Option<i32> = sqlx::query_scalar("SELECT 1 FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
                .bind(&c)
                .bind(&id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(erreur_depot)?;
            if existe.is_some() { IssueMarquage::Perime } else { IssueMarquage::Absent }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}
