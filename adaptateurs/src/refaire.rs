//! Story 4.12 : l'origine d'un devis à refaire, **vue du seul compte** (transaction du
//! propriétaire). Un brouillon donne ses lignes ; un devis émis, quel que soit son état, donne
//! celles de son **instantané**, lu en lecture seule (jamais écrit, jamais recalculé). Absent ou d'un
//! autre compte : `None`.
//!
//! Écart S7VB (4.12) : l'architecture veut l'instantané lu « par l'interface étroite du cœur » ; le
//! cœur n'expose pas encore de lecture des lignes scellées. Cet adaptateur lit les champs que le cœur
//! écrit (`lignes`, `montants.monnaie`, `notes`, `conditions`), comme la page du lien (5.5), sans
//! changer le cœur ni son empreinte.
use coeur::commun::QuantiteExacte;
use domaine::devis::{LecturesDevis, LigneDevis, MontantDeLigne};
use domaine::refaire::{OrigineDuDevis, OriginesDevis};
use domaine::RepoError;
use serde_json::Value;
use sqlx::PgPool;

use crate::compte::uuid;
use crate::devis::DepotDevisSqlx;
use crate::sonde::erreur_depot;
use crate::proprietaire::transaction_proprietaire;

pub struct OriginesDevisSqlx {
    pool: PgPool,
}

impl OriginesDevisSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn illisible() -> RepoError {
    RepoError("instantané illisible".into())
}

/// Les lignes, notes et conditions qu'un instantané a figées.
pub fn origine_scellee(instantane: &str) -> Result<OrigineDuDevis, RepoError> {
    let i: Value = serde_json::from_str(instantane).map_err(|_| illisible())?;
    let monnaie = i["montants"]["monnaie"].as_str().ok_or_else(illisible)?.to_string();
    let texte = |v: &Value| v.as_str().map(str::to_string);
    let montant = |v: &Value| v.as_i64().map(|u| MontantDeLigne::relu(u, monnaie.clone()));
    let lignes = i["lignes"]
        .as_array()
        .ok_or_else(illisible)?
        .iter()
        .map(|l| {
            let designation = texte(&l["designation"]).ok_or_else(illisible)?;
            let quantite = QuantiteExacte::analyser(l["quantite"].as_str().ok_or_else(illisible)?).map_err(|_| illisible())?;
            Ok(LigneDevis::relue(designation, quantite, texte(&l["unite"]))
                .avec_prix(montant(&l["prix_unitaire"]), montant(&l["remise"]))
                .avec_traitement(texte(&l["traitement"]), texte(&l["operation"])))
        })
        .collect::<Result<Vec<_>, RepoError>>()?;
    Ok(OrigineDuDevis { lignes, notes: texte(&i["notes"]), conditions: texte(&i["conditions"]) })
}

impl OriginesDevis for OriginesDevisSqlx {
    async fn origine(&self, compte: &str, id: &str) -> Result<Option<OrigineDuDevis>, RepoError> {
        let Ok(devis) = uuid(id) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, Option<String>)> = sqlx::query_as(
            "SELECT d.etat, e.instantane FROM devis d \
             LEFT JOIN document_emis e ON e.compte_id = d.compte_id AND e.id = d.document_id \
             WHERE d.compte_id = $1::uuid AND d.id = $2::uuid",
        )
        .bind(compte)
        .bind(devis)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        match lu {
            None => Ok(None),
            Some((_, Some(instantane))) => origine_scellee(&instantane).map(Some),
            Some((etat, None)) if etat == "brouillon" => Ok(DepotDevisSqlx::new(self.pool.clone()).lire(compte, id).await?.map(|b| {
                let d = &b.brouillon.donnee;
                OrigineDuDevis { lignes: d.lignes().to_vec(), notes: d.notes().map(str::to_string), conditions: d.conditions().map(str::to_string) }
            })),
            Some(_) => Err(RepoError("devis émis sans document".into())),
        }
    }
}
