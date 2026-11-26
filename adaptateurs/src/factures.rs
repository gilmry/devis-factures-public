//! Story 6.1 : transformer un devis accepté en brouillon de facture, SQL écrit à la main (ADR-006).
//! **Une transaction du propriétaire** : le devis est lu **verrouillé** (`FOR UPDATE`), son état
//! jugé par la règle du domaine (`transformable`), puis le brouillon de facture est inséré (client,
//! notes, conditions, exclusions et trace du devis copiés depuis la ligne du devis), ses lignes copiées
//! telles quelles (prix, remises, monnaie, traitements, natures), et le devis passe à `converti`. Deux
//! transformations au même instant : la seconde attend le verrou, relit « converti » et rend le
//! brouillon déjà né ; l'index unique sur `devis_origine` le revérifie. Rien n'est recalculé ici :
//! les montants le seront à l'émission (6.3), avec le profil du jour.
//!
//! Les brouillons de facture se lisent et s'écrivent par le dépôt des brouillons
//! (`DepotDevisSqlx::factures`) ; ce module ne tient que la transformation et la trace d'origine.
use chrono::Utc;
use domaine::envoi::EtatDuDevis;
use domaine::factures::{transformable, Conversion, ConversionsDevis, OriginesFactures};
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

/// Story 6.3 : l'émission d'une facture et « marquer envoyée ».
pub mod emission;
/// Story 6.9 : la facture d'acompte (son type, sa demande depuis un devis, ses liens).
pub mod acompte;

fn uuid(id: &str) -> Option<String> {
    uuid::Uuid::parse_str(id).ok().map(|u| u.to_string())
}

pub struct DepotConversionsSqlx {
    pool: PgPool,
}

impl DepotConversionsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ConversionsDevis for DepotConversionsSqlx {
    async fn convertir(&self, compte: &str, devis: &str, facture: &str) -> Result<Conversion, RepoError> {
        let (Some(devis), Some(facture)) = (uuid(devis), uuid(facture)) else { return Ok(Conversion::Absent) };
        let compte = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let etat: Option<String> = sqlx::query_scalar("SELECT etat FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE")
            .bind(&compte)
            .bind(&devis)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some(etat) = etat else { return Ok(Conversion::Absent) };
        let etat = EtatDuDevis::lire(&etat).ok_or_else(|| RepoError(format!("état de devis illisible : {etat}")))?;
        if transformable(etat).is_err() {
            let issue = if etat == EtatDuDevis::Converti {
                let ne: Option<String> = sqlx::query_scalar("SELECT id::text FROM brouillon_facture WHERE compte_id = $1::uuid AND devis_origine = $2::uuid AND type_document = 'facture'")
                    .bind(&compte)
                    .bind(&devis)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                ne.map_or(Conversion::Refusee(etat), Conversion::DejaConvertie)
            } else {
                Conversion::Refusee(etat)
            };
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(issue);
        }
        let maintenant = Utc::now();
        let inseree: Option<String> = sqlx::query_scalar(
            "INSERT INTO brouillon_facture (id, compte_id, client_id, etat, echeance, notes, conditions, \
               exclusions_prelevement, exclusions_sorte, exclusions_motif, devis_origine, version, cree_le, modifie_le) \
             SELECT $3::uuid, d.compte_id, d.client_id, 'brouillon', NULL, d.notes, d.conditions, \
               d.exclusions_prelevement, d.exclusions_sorte, d.exclusions_motif, d.id, 1, $4, $4 \
             FROM devis d WHERE d.compte_id = $1::uuid AND d.id = $2::uuid \
             ON CONFLICT (compte_id, id) DO NOTHING RETURNING id::text",
        )
        .bind(&compte)
        .bind(&devis)
        .bind(&facture)
        .bind(maintenant)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        if inseree.is_none() {
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(Conversion::IdentifiantPris);
        }
        sqlx::query(
            "INSERT INTO ligne_brouillon_facture (compte_id, facture_id, rang, designation, quantite, unite, prix_unitaire, remise, monnaie, traitement, operation) \
             SELECT compte_id, $3::uuid, rang, designation, quantite, unite, prix_unitaire, remise, monnaie, traitement, operation \
             FROM ligne_devis WHERE compte_id = $1::uuid AND devis_id = $2::uuid",
        )
        .bind(&compte)
        .bind(&devis)
        .bind(&facture)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        sqlx::query("UPDATE devis SET etat = 'converti', version = version + 1, modifie_le = $3 WHERE compte_id = $1::uuid AND id = $2::uuid AND etat = 'accepte'")
            .bind(&compte)
            .bind(&devis)
            .bind(maintenant)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Conversion::Convertie)
    }
}

impl OriginesFactures for DepotConversionsSqlx {
    async fn origine(&self, compte: &str, id: &str) -> Result<Option<String>, RepoError> {
        let Some(id) = uuid(id) else { return Ok(None) };
        let compte = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let o: Option<Option<String>> = sqlx::query_scalar("SELECT devis_origine::text FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&compte)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(o.flatten())
    }
}
