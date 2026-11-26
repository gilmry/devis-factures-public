//! Identité de l'entreprise (story 2.1) : table `entreprise`, une ligne par compte, **clé : le compte
//! seul** (E46). Chaque accès ouvre la transaction du propriétaire (S0.9) : la politique forcée de
//! la table ne laisse voir que la ligne du compte posé.
//!
//! Écriture conditionnelle (S0.12, ADR-009) : l'insertion est `ON CONFLICT DO NOTHING`, le
//! remplacement `UPDATE … WHERE version = $depuis` ; sous la lecture validée de PostgreSQL, de deux
//! écritures simultanées depuis la même version, la seconde attend la première puis ne trouve plus
//! sa version : elle est refusée avec la version en ligne.
use domaine::ecriture::{Insertion, Remplacement, Versionnee};
use domaine::entreprise::{DepotEntreprises, Entreprise, SaisieEntreprise};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::postgres::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

pub struct DepotEntreprisesSqlx {
    pool: PgPool,
}

impl DepotEntreprisesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const COLONNES: &str = "nom, forme, activite, adresse, ville, telephone, courriel, version";

type Ligne = (String, String, String, String, String, String, String, i64);

fn versionnee(l: Ligne) -> Result<Versionnee<Entreprise>, RepoError> {
    let (nom, forme, activite, adresse, ville, telephone, courriel, version) = l;
    let version = u64::try_from(version)
        .ok()
        .and_then(|v| Version::depuis(v).ok())
        .ok_or_else(|| RepoError("version d'entreprise illisible".into()))?;
    let donnee = Entreprise::relire(SaisieEntreprise { nom, forme, activite, adresse, ville, telephone, courriel });
    Ok(Versionnee { donnee, version })
}

async fn en_ligne(tx: &mut PgConnection, compte: &str) -> Result<Option<Versionnee<Entreprise>>, RepoError> {
    let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM entreprise WHERE compte_id = $1::uuid"))
        .bind(compte)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(versionnee).transpose()
}

fn version_sql(v: Version) -> Result<i64, RepoError> {
    i64::try_from(v.valeur()).map_err(|_| RepoError("version d'entreprise hors bornes".into()))
}

impl DepotEntreprises for DepotEntreprisesSqlx {
    async fn lire(&self, compte: &str) -> Result<Option<Versionnee<Entreprise>>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let v = en_ligne(&mut tx, compte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(v)
    }

    async fn inserer_si_absente(&self, compte: &str, e: &Entreprise) -> Result<Insertion<Entreprise>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let t = instant(maintenant());
        let creee = sqlx::query(
            "INSERT INTO entreprise (compte_id, nom, forme, activite, adresse, ville, telephone, courriel, version, cree_le, modifie_le) \
             VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, 1, $9, $9) ON CONFLICT (compte_id) DO NOTHING",
        )
        .bind(compte)
        .bind(e.nom())
        .bind(e.forme())
        .bind(e.activite())
        .bind(e.adresse())
        .bind(e.ville())
        .bind(e.telephone())
        .bind(e.courriel())
        .bind(t)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?
        .rows_affected()
            == 1;
        let v = en_ligne(&mut tx, compte).await?.ok_or_else(|| RepoError("identité d'entreprise absente après insertion".into()))?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(if creee { Insertion::Inseree(v) } else { Insertion::DejaLa(v) })
    }

    async fn remplacer_si_version(&self, compte: &str, depuis: Version, e: &Entreprise) -> Result<Remplacement<Entreprise>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version d'entreprise épuisée".into()))?;
        let remplacee = sqlx::query(
            "UPDATE entreprise SET nom = $3, forme = $4, activite = $5, adresse = $6, ville = $7, telephone = $8, courriel = $9, \
             version = $10, modifie_le = $11 WHERE compte_id = $1::uuid AND version = $2",
        )
        .bind(compte)
        .bind(version_sql(depuis)?)
        .bind(e.nom())
        .bind(e.forme())
        .bind(e.activite())
        .bind(e.adresse())
        .bind(e.ville())
        .bind(e.telephone())
        .bind(e.courriel())
        .bind(version_sql(suivante)?)
        .bind(instant(maintenant()))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?
        .rows_affected()
            == 1;
        let v = en_ligne(&mut tx, compte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(match (remplacee, v) {
            (true, Some(v)) => Remplacement::Remplacee(v),
            (false, Some(v)) => Remplacement::Perimee(v),
            (_, None) => Remplacement::Absente,
        })
    }
}
