//! Persistance du réglage de la numérotation (story 2.3), SQL écrit à la main (ADR-006), table
//! `numerotation` (migration 0500), une ligne par compte, créée au premier réglage. Transaction du
//! propriétaire (S0.9) ; chaque requête nomme le compte. Sans ligne : le réglage vide sous la
//! version 1 ; le premier réglage part de la version 1 et l'insère sous la version 2 ; ensuite, une
//! écriture conditionnelle à la version (S0.12). Zéro ligne touchée : relecture (périmée). Écrit à
//! neuf.
//!
//! [`prefixe_sous_le_verrou`] : ce que l'émission lit, **dans sa transaction**, après avoir
//! verrouillé le compteur : le préfixe en ligne pour un type, sous un verrou partagé de la ligne du
//! réglage (`FOR SHARE`) ; un réglage ne peut pas changer pendant qu'un document de ce compte se
//! scelle.

use domaine::ecriture::{Remplacement, Versionnee};
use domaine::numerotation::{DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

type Ligne = (Vec<String>, Vec<String>, i64);

fn en_ligne(l: Option<Ligne>) -> Result<NumerotationEnLigne, RepoError> {
    let Some((types, prefixes, version)) = l else {
        return Ok(Versionnee { donnee: ReglageNumerotation::vide(), version: Version::initiale() });
    };
    let version = Version::depuis(u64::try_from(version).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))?;
    let paires: Vec<(String, String)> = types.into_iter().zip(prefixes).collect();
    Ok(Versionnee { donnee: ReglageNumerotation::relu(&paires), version })
}

const LIRE: &str = "SELECT types, prefixes, version FROM numerotation WHERE compte_id = $1::uuid";
const LIRE_SOUS_VERROU: &str = "SELECT types, prefixes, version FROM numerotation WHERE compte_id = $1::uuid FOR SHARE";

async fn relire(tx: &mut PgConnection, compte: &str, verrou: bool) -> Result<NumerotationEnLigne, RepoError> {
    let q = if verrou { LIRE_SOUS_VERROU } else { LIRE };
    let l: Option<Ligne> = sqlx::query_as(q).bind(crate::compte::uuid(compte)?).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
    en_ligne(l)
}

/// Le préfixe en ligne pour le type `type_cle`, lu dans la transaction de l'émission, sous un verrou
/// partagé de la ligne du réglage.
pub async fn prefixe_sous_le_verrou(tx: &mut PgConnection, compte: &str, type_cle: &str) -> Result<Option<String>, RepoError> {
    let r = relire(tx, compte, true).await?;
    Ok(coeur::emission::TypeDocument::lire(type_cle).and_then(|t| r.donnee.prefixe(t)).map(str::to_string))
}

fn colonnes(r: &ReglageNumerotation) -> (Vec<String>, Vec<String>) {
    r.prefixes().iter().map(|(t, p)| (t.cle().to_string(), p.clone())).unzip()
}

pub struct DepotNumerotationSqlx {
    pool: PgPool,
}

impl DepotNumerotationSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotNumerotation for DepotNumerotationSqlx {
    async fn lire(&self, compte: &str) -> Result<NumerotationEnLigne, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let r = relire(&mut tx, compte, false).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(r)
    }

    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let (types, prefixes) = colonnes(r);
        let suivante_i = i64::try_from(suivante.valeur()).map_err(|_| RepoError("version hors bornes".into()))?;
        let touchee: Option<i64> = if depuis == Version::initiale() {
            sqlx::query_scalar(
                "INSERT INTO numerotation (compte_id, types, prefixes, version, modifie_le) VALUES ($1::uuid, $2, $3, $4, $5) \
                 ON CONFLICT (compte_id) DO NOTHING RETURNING version",
            )
            .bind(crate::compte::uuid(compte)?)
            .bind(&types)
            .bind(&prefixes)
            .bind(suivante_i)
            .bind(instant(maintenant()))
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?
        } else {
            sqlx::query_scalar(
                "UPDATE numerotation SET types = $2, prefixes = $3, version = $5, modifie_le = $6 \
                 WHERE compte_id = $1::uuid AND version = $4 RETURNING version",
            )
            .bind(crate::compte::uuid(compte)?)
            .bind(&types)
            .bind(&prefixes)
            .bind(i64::try_from(depuis.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
            .bind(suivante_i)
            .bind(instant(maintenant()))
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?
        };
        let issue = match touchee {
            Some(_) => Remplacement::Remplacee(Versionnee { donnee: r.clone(), version: suivante }),
            None => Remplacement::Perimee(relire(&mut tx, compte, false).await?),
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}
