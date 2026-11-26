//! Story 6.9 : la facture d'acompte, SQL écrit à la main (ADR-006). Aucune table nouvelle : le type
//! vit sur `brouillon_facture.type_document` (migration 1400), la trace du devis sur `devis_origine`.
//!
//! **Une transaction du propriétaire** par création : le devis (s'il y en a un) est lu **verrouillé**
//! (`FOR UPDATE`), son état jugé par la règle du domaine (`acompte_demandable`), puis le brouillon est
//! inséré avec son type — client, notes et conditions du devis, **aucune ligne** : aucun montant n'est
//! calculé, le professionnel écrit ce qu'il demande. Le devis ne change pas d'état : seule sa
//! transformation (6.1) le rend « converti ». Le verrou range la demande d'acompte et la
//! transformation du même devis l'une après l'autre.
use chrono::Utc;
use domaine::acompte::{acompte_demandable, DemandeAcompte, FactureDuDevis, FacturesAcompte, LiensDeLaFacture, TYPE_ACOMPTE};
use domaine::envoi::EtatDuDevis;
use domaine::factures::EtatDeLaFacture;
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

fn uuid(id: &str) -> Option<String> {
    uuid::Uuid::parse_str(id).ok().map(|u| u.to_string())
}

pub struct DepotAcomptesSqlx {
    pool: PgPool,
}

impl DepotAcomptesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl FacturesAcompte for DepotAcomptesSqlx {
    async fn creer(&self, compte: &str, facture: &str, devis: Option<&str>) -> Result<DemandeAcompte, RepoError> {
        let Some(facture) = uuid(facture) else { return Ok(DemandeAcompte::IdentifiantPris) };
        let devis = match devis {
            None => None,
            Some(d) => match uuid(d) {
                Some(d) => Some(d),
                None => return Ok(DemandeAcompte::Absent),
            },
        };
        let compte = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let mut etat_du_devis = None;
        if let Some(d) = &devis {
            let etat: Option<String> =
                sqlx::query_scalar("SELECT etat FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE").bind(&compte).bind(d).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
            let Some(etat) = etat else { return Ok(DemandeAcompte::Absent) };
            etat_du_devis = Some(EtatDuDevis::lire(&etat).ok_or_else(|| RepoError(format!("état de devis illisible : {etat}")))?);
        }
        // La même demande rejouée : même identifiant, même type, même devis — rien de plus n'est écrit,
        // même si le devis a changé d'état depuis. Tout autre occupant de l'identifiant : pris.
        let deja: Option<(String, Option<String>)> = sqlx::query_as("SELECT type_document, devis_origine::text FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&compte)
            .bind(&facture)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        if let Some((type_document, origine)) = deja {
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(if type_document == TYPE_ACOMPTE && origine == devis { DemandeAcompte::DejaCreee } else { DemandeAcompte::IdentifiantPris });
        }
        if let Some(etat) = etat_du_devis.filter(|e| acompte_demandable(*e).is_err()) {
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(DemandeAcompte::Refusee(etat));
        }
        let maintenant = Utc::now();
        let inseree: Option<String> = match &devis {
            Some(d) => sqlx::query_scalar(
                "INSERT INTO brouillon_facture (id, compte_id, client_id, etat, echeance, notes, conditions, devis_origine, type_document, version, cree_le, modifie_le) \
                 SELECT $3::uuid, d.compte_id, d.client_id, 'brouillon', NULL, d.notes, d.conditions, d.id, $5, 1, $4, $4 \
                 FROM devis d WHERE d.compte_id = $1::uuid AND d.id = $2::uuid \
                 ON CONFLICT (compte_id, id) DO NOTHING RETURNING id::text",
            )
            .bind(&compte)
            .bind(d)
            .bind(&facture)
            .bind(maintenant)
            .bind(TYPE_ACOMPTE)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?,
            None => sqlx::query_scalar(
                "INSERT INTO brouillon_facture (id, compte_id, client_id, etat, echeance, notes, conditions, devis_origine, type_document, version, cree_le, modifie_le) \
                 VALUES ($2::uuid, $1::uuid, NULL, 'brouillon', NULL, NULL, NULL, NULL, $4, 1, $3, $3) \
                 ON CONFLICT (compte_id, id) DO NOTHING RETURNING id::text",
            )
            .bind(&compte)
            .bind(&facture)
            .bind(maintenant)
            .bind(TYPE_ACOMPTE)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?,
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(if inseree.is_some() { DemandeAcompte::Creee } else { DemandeAcompte::IdentifiantPris })
    }

    async fn liens(&self, compte: &str, facture: &str) -> Result<Option<LiensDeLaFacture>, RepoError> {
        let Some(facture) = uuid(facture) else { return Ok(None) };
        let compte = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let lue: Option<(String, Option<String>)> = sqlx::query_as("SELECT type_document, devis_origine::text FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&compte)
            .bind(&facture)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((type_document, devis)) = lue else { return Ok(None) };
        let mut liens = LiensDeLaFacture { type_document, devis, acomptes: vec![], finale: None };
        if let Some(d) = &liens.devis {
            let autres: Vec<(String, String, String, Option<String>, Option<i64>)> = sqlx::query_as(
                "SELECT f.id::text, f.type_document, f.etat, e.serie, e.rang FROM brouillon_facture f \
                 LEFT JOIN document_emis e ON e.compte_id = f.compte_id AND e.id = f.document_id \
                 WHERE f.compte_id = $1::uuid AND f.devis_origine = $2::uuid AND f.id <> $3::uuid ORDER BY f.cree_le, f.id",
            )
            .bind(&compte)
            .bind(d)
            .bind(&facture)
            .fetch_all(&mut *tx)
            .await
            .map_err(erreur_depot)?;
            for (id, sorte, etat, serie, rang) in autres {
                let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
                    (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
                    _ => None,
                };
                let f = FactureDuDevis { facture_id: id, etat: EtatDeLaFacture::lire(&etat).ok_or_else(|| RepoError("état de facture inconnu".into()))?, reference };
                if sorte == TYPE_ACOMPTE {
                    liens.acomptes.push(f);
                } else {
                    liens.finale = Some(f);
                }
            }
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Some(liens))
    }

    async fn types(&self, compte: &str) -> Result<Vec<(String, String)>, RepoError> {
        let compte = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let lus: Vec<(String, String)> = sqlx::query_as("SELECT id::text, type_document FROM brouillon_facture WHERE compte_id = $1::uuid").bind(&compte).fetch_all(&mut *tx).await.map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(lus)
    }
}
