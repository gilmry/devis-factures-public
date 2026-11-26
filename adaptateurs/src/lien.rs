//! Persistance du lien d'un devis remis au client (story 5.5), SQL écrit à la main (ADR-006).
//!
//! `lien_document` est une **table globale** (database/tables-globales.txt) : la route ouverte au
//! client la lit par l'empreinte du jeton, dans un accès de plateforme énuméré
//! ([`AccesPlateforme::LienDocument`]), avant de connaître le compte ; elle n'y lit que le compte et
//! le document. Le devis se lit ensuite dans la **transaction du propriétaire** de ce compte.
//!
//! Tirer un lien : dans la transaction du propriétaire, le devis est lu (encore `envoye`, son
//! document émis), puis la ligne du lien est créée ou son empreinte remplacée (l'ancien jeton cesse
//! de valoir) — une ligne par document et par usage. Story 5.6 : un code en cours sur l'ancien lien
//! est effacé avec lui (il ne vaut pas pour le nouveau) ; les demandes de code restent comptées.
use domaine::envoi::EtatDuDevis;
use domaine::lien::{DevisParLien, IssueLien, LiensDocument, UsageDuLien};
use domaine::RepoError;
use sqlx::PgPool;

use crate::jetons::{empreinte, forme_valide, nouveau_secret};
use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

pub struct LiensDocumentSqlx {
    pool: PgPool,
}

impl LiensDocumentSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn etat(cle: &str) -> Result<EtatDuDevis, RepoError> {
    EtatDuDevis::lire(cle).ok_or_else(|| RepoError("état de devis inconnu".into()))
}

impl LiensDocument for LiensDocumentSqlx {
    async fn tirer(&self, compte: &str, devis: &str, usage: UsageDuLien, maintenant: i64) -> Result<IssueLien, RepoError> {
        let Ok(devis) = uuid::Uuid::parse_str(devis) else { return Ok(IssueLien::Absent) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let document: Option<Option<String>> = sqlx::query_scalar("SELECT document_id::text FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid AND etat <> 'brouillon' FOR UPDATE")
            .bind(&c)
            .bind(devis.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some(Some(document)) = document else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueLien::Absent);
        };
        let jeton = nouveau_secret();
        sqlx::query(
            "INSERT INTO lien_document (id, compte_id, document_id, usage, empreinte, cree_le) VALUES ($1::uuid, $2::uuid, $3::uuid, $4, $5, $6) \
             ON CONFLICT (compte_id, document_id, usage) DO UPDATE SET empreinte = EXCLUDED.empreinte, cree_le = EXCLUDED.cree_le, \
             code_empreinte = NULL, code_expire_le = NULL, code_essais = 0",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&c)
        .bind(&document)
        .bind(usage.cle())
        .bind(empreinte(&jeton))
        .bind(instant(maintenant))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueLien::Tire(jeton))
    }

    async fn lire(&self, jeton: &str, usage: UsageDuLien) -> Result<Option<DevisParLien>, RepoError> {
        // Une forme étrangère n'interroge pas la base.
        if !forme_valide(jeton) {
            return Ok(None);
        }
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::LienDocument).await?;
        let lien: Option<(String, String)> = sqlx::query_as("SELECT compte_id::text, document_id::text FROM lien_document WHERE empreinte = $1 AND usage = $2")
            .bind(empreinte(jeton))
            .bind(usage.cle())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let Some((compte, document)) = lien else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let lu: Option<(String, Option<chrono::NaiveDate>, String, Option<String>, Option<i64>, chrono::NaiveDate)> = sqlx::query_as(
            "SELECT d.etat, d.validite, e.instantane, e.serie, e.rang, e.emis_le FROM devis d \
             JOIN document_emis e ON e.compte_id = d.compte_id AND e.id = d.document_id \
             WHERE d.compte_id = $1::uuid AND d.document_id = $2::uuid",
        )
        .bind(&compte)
        .bind(&document)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let Some((e, validite, instantane, serie, rang, emis_le)) = lu else { return Ok(None) };
        let validite = validite
            .map(|v| coeur::commun::DateCalendaire::analyser(&v.to_string()).map_err(|_| RepoError("validité illisible".into())))
            .transpose()?;
        let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
            (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
            _ => None,
        };
        Ok(Some(DevisParLien { compte, etat: etat(&e)?, validite, instantane, reference, emis_le: emis_le.to_string() }))
    }
}
