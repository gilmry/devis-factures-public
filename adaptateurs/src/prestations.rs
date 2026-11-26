//! Persistance des prestations habituelles (story 4.13), SQL écrit à la main (ADR-006). Table
//! `prestation` du propriétaire : chaque opération ouvre une **transaction du propriétaire** (S0.9) qui
//! pose le compte ; la politique forcée de la table est la seconde barrière, chaque requête nomme en
//! plus le compte. Écritures sûres (S0.12) : insertion `ON CONFLICT DO NOTHING`, remplacement et
//! suppression `… WHERE version = $depuis`, zéro ligne touchée distingué par une relecture. Chaque
//! écriture pose la **désignation pliée** (`designation_cle`), avec le pliage de la recherche des
//! clients ([`crate::clients::plier`], 3.5) ; la recherche plie le texte de la même façon et le cherche
//! comme une suite de caractères. Écrit à neuf.

use domaine::devis::MontantDeLigne;
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::prestations::{LecturesPrestations, Prestation, PrestationEnLigne, SuppressionPrestation, SuppressionPrestations};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use crate::clients::plier;
use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

const COLONNES: &str = "id::text, designation, unite, prix_unitaire, monnaie, traitement, operation, version";

type Ligne = (String, String, Option<String>, Option<i64>, Option<String>, Option<String>, Option<String>, i64);

fn en_ligne(l: Ligne) -> Result<PrestationEnLigne, RepoError> {
    let (id, designation, unite, prix, monnaie, traitement, operation, version) = l;
    let version = Version::depuis(u64::try_from(version).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))?;
    let prix = match (prix, monnaie) {
        (Some(u), Some(m)) => Some(MontantDeLigne::relu(u, m)),
        (None, None) => None,
        _ => return Err(RepoError("prix sans monnaie".into())),
    };
    Ok(PrestationEnLigne { id, prestation: Versionnee { donnee: Prestation::relue(designation, unite, prix, traitement, operation), version } })
}

fn uuid(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de prestation illisible".into()))
}

/// `%`, `_` et `\` cherchés comme des caractères (`LIKE … ESCAPE '\'`).
fn echapper(texte: &str) -> String {
    let mut s = String::with_capacity(texte.len());
    for c in texte.chars() {
        if matches!(c, '\\' | '%' | '_') {
            s.push('\\');
        }
        s.push(c);
    }
    s
}

fn version_sql(v: Version) -> Result<i64, RepoError> {
    i64::try_from(v.valeur()).map_err(|_| RepoError("version hors bornes".into()))
}

async fn relire(tx: &mut PgConnection, compte: &str, id: &str) -> Result<Option<PrestationEnLigne>, RepoError> {
    let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM prestation WHERE compte_id = $1::uuid AND id = $2::uuid"))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(en_ligne).transpose()
}

pub struct DepotPrestationsSqlx {
    pool: PgPool,
}

impl DepotPrestationsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotVersionne<Prestation> for DepotPrestationsSqlx {
    async fn inserer_si_absente(&self, compte: &str, id: &str, p: &Prestation) -> Result<Insertion<Prestation>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let t = instant(maintenant());
        let inseree: Option<i64> = sqlx::query_scalar(
            "INSERT INTO prestation (id, compte_id, designation, designation_cle, unite, prix_unitaire, monnaie, traitement, operation, version, cree_le, modifie_le) \
             VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8, $9, 1, $10, $10) ON CONFLICT (compte_id, id) DO NOTHING RETURNING version",
        )
        .bind(uuid(id)?)
        .bind(crate::compte::uuid(compte)?)
        .bind(p.designation())
        .bind(plier(p.designation()))
        .bind(p.unite())
        .bind(p.prix().map(MontantDeLigne::unites))
        .bind(p.prix().map(MontantDeLigne::monnaie))
        .bind(p.traitement())
        .bind(p.operation())
        .bind(t)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match inseree {
            Some(_) => Insertion::Inseree(Versionnee { donnee: p.clone(), version: Version::initiale() }),
            None => Insertion::DejaLa(relire(&mut tx, compte, id).await?.ok_or_else(|| RepoError("prestation ni insérée ni relue".into()))?.prestation),
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, p: &Prestation) -> Result<Remplacement<Prestation>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(
            "UPDATE prestation SET designation = $3, designation_cle = $4, unite = $5, prix_unitaire = $6, monnaie = $7, traitement = $8, operation = $9, \
             version = $11, modifie_le = $12 WHERE compte_id = $1::uuid AND id = $2::uuid AND version = $10 RETURNING version",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .bind(p.designation())
        .bind(plier(p.designation()))
        .bind(p.unite())
        .bind(p.prix().map(MontantDeLigne::unites))
        .bind(p.prix().map(MontantDeLigne::monnaie))
        .bind(p.traitement())
        .bind(p.operation())
        .bind(version_sql(depuis)?)
        .bind(version_sql(suivante)?)
        .bind(instant(maintenant()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => Remplacement::Remplacee(Versionnee { donnee: p.clone(), version: suivante }),
            None => match relire(&mut tx, compte, id).await? {
                Some(en_ligne) => Remplacement::Perimee(en_ligne.prestation),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

impl SuppressionPrestations for DepotPrestationsSqlx {
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<SuppressionPrestation, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let n = sqlx::query("DELETE FROM prestation WHERE compte_id = $1::uuid AND id = $2::uuid AND version = $3")
            .bind(crate::compte::uuid(compte)?)
            .bind(uuid(id)?)
            .bind(version_sql(depuis)?)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?
            .rows_affected();
        let issue = if n == 1 {
            SuppressionPrestation::Supprimee
        } else {
            match relire(&mut tx, compte, id).await? {
                Some(en_ligne) => SuppressionPrestation::Perimee(en_ligne.prestation),
                None => SuppressionPrestation::Absente,
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

impl LecturesPrestations for DepotPrestationsSqlx {
    async fn lister(&self, compte: &str) -> Result<Vec<PrestationEnLigne>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lignes: Vec<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM prestation WHERE compte_id = $1::uuid ORDER BY designation_cle, designation, id"))
            .bind(crate::compte::uuid(compte)?)
            .fetch_all(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lignes.into_iter().map(en_ligne).collect()
    }

    async fn lire(&self, compte: &str, id: &str) -> Result<Option<PrestationEnLigne>, RepoError> {
        if uuid(id).is_err() {
            return Ok(None);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let l = relire(&mut tx, compte, id).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(l)
    }

    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize) -> Result<Vec<PrestationEnLigne>, RepoError> {
        let plie = plier(texte);
        if plie.is_empty() {
            return Ok(Vec::new());
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lignes: Vec<Ligne> = sqlx::query_as(&format!(
            "SELECT {COLONNES} FROM prestation WHERE compte_id = $1::uuid AND designation_cle LIKE '%' || $2 || '%' ESCAPE '\\' \
             ORDER BY designation_cle, id LIMIT $3"
        ))
        .bind(crate::compte::uuid(compte)?)
        .bind(echapper(&plie))
        .bind(i64::try_from(au_plus).unwrap_or(i64::MAX))
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lignes.into_iter().map(en_ligne).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @security — %, _ et \ sont cherchés comme des caractères
    fn echappement() {
        assert_eq!(echapper("50%_a\\b"), "50\\%\\_a\\\\b");
    }
}
