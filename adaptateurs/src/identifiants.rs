//! Persistance des identifiants de l'entreprise et de ses références bancaires (story 2.4), SQL écrit
//! à la main (ADR-006) : table `identifiant_legal` (porteur : l'entreprise, `client_id` vide) et
//! colonnes `references_bancaires`, `identifiants_version` de l'entreprise (migration 0400).
//! Transaction du propriétaire (S0.9) ; chaque requête nomme le compte. Écriture conditionnelle à la
//! **version des identifiants** (S0.12) : l'identité, le réglage et leurs versions ne sont pas
//! touchés ; zéro ligne touchée distingué par une relecture (périmée ou absente). Écrit à neuf.

use domaine::ecriture::{Remplacement, Versionnee};
use domaine::clients::TypeDeClient;
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur, IdentifiantLegal, IdentifiantsClient, IdentifiantsClientEnLigne, IdentifiantsEmetteur, IdentifiantsEnLigne};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

fn version(v: i64) -> Result<Version, RepoError> {
    Version::depuis(u64::try_from(v).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))
}

fn entier(v: Version) -> Result<i64, RepoError> {
    i64::try_from(v.valeur()).map_err(|_| RepoError("version hors bornes".into()))
}

async fn relire(tx: &mut PgConnection, compte: &str) -> Result<Option<IdentifiantsEnLigne>, RepoError> {
    let compte = crate::compte::uuid(compte)?;
    let tete: Option<(String, i64)> = sqlx::query_as("SELECT references_bancaires, identifiants_version FROM entreprise WHERE compte_id = $1::uuid")
        .bind(&compte)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    let Some((references, v)) = tete else { return Ok(None) };
    let lignes: Vec<(String, String)> = sqlx::query_as(
        "SELECT type_identifiant, valeur FROM identifiant_legal WHERE compte_id = $1::uuid AND client_id IS NULL ORDER BY rang",
    )
    .bind(&compte)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    let ids = lignes.into_iter().map(|(t, v)| IdentifiantLegal::relu(t, v)).collect();
    Ok(Some(Versionnee { donnee: IdentifiantsEmetteur::relu(ids, references), version: version(v)? }))
}

pub struct DepotIdentifiantsSqlx {
    pool: PgPool,
}

impl DepotIdentifiantsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotIdentifiantsEmetteur for DepotIdentifiantsSqlx {
    async fn lire(&self, compte: &str) -> Result<Option<IdentifiantsEnLigne>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let r = relire(&mut tx, compte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(r)
    }

    async fn remplacer_si_version(&self, compte: &str, depuis: Version, i: &IdentifiantsEmetteur) -> Result<Remplacement<IdentifiantsEmetteur>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let id = crate::compte::uuid(compte)?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(
            "UPDATE entreprise SET references_bancaires = $2, identifiants_version = $4, modifie_le = $5 \
             WHERE compte_id = $1::uuid AND identifiants_version = $3 RETURNING identifiants_version",
        )
        .bind(&id)
        .bind(i.references_bancaires())
        .bind(entier(depuis)?)
        .bind(entier(suivante)?)
        .bind(instant(maintenant()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => {
                sqlx::query("DELETE FROM identifiant_legal WHERE compte_id = $1::uuid AND client_id IS NULL")
                    .bind(&id)
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                for (rang, x) in i.identifiants().iter().enumerate() {
                    sqlx::query("INSERT INTO identifiant_legal (compte_id, client_id, type_identifiant, valeur, rang) VALUES ($1::uuid, NULL, $2, $3, $4)")
                        .bind(&id)
                        .bind(x.type_())
                        .bind(x.valeur())
                        .bind(i32::try_from(rang).map_err(|_| RepoError("rang hors bornes".into()))?)
                        .execute(&mut *tx)
                        .await
                        .map_err(erreur_depot)?;
                }
                Remplacement::Remplacee(Versionnee { donnee: i.clone(), version: suivante })
            }
            None => match relire(&mut tx, compte).await? {
                Some(en_ligne) => Remplacement::Perimee(en_ligne),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

// --- Story 3.4 : identifiants et qualités d'une fiche client ---------------------------------------
//
// Porteur : la fiche (`client_id` posé) ; qualités et version sur la ligne de la fiche (migration
// 0401). La fiche est nommée par son compte **et** son identifiant ; celle d'un autre compte n'existe
// pas pour celui-ci (politique forcée en plus).

fn fiche(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de fiche illisible".into()))
}

async fn relire_client(tx: &mut PgConnection, compte: &str, client: &str) -> Result<Option<(TypeDeClient, IdentifiantsClientEnLigne)>, RepoError> {
    let compte = crate::compte::uuid(compte)?;
    let Ok(client) = fiche(client) else { return Ok(None) };
    let tete: Option<(String, Vec<String>, i64)> = sqlx::query_as("SELECT type_client, qualites, identifiants_version FROM client WHERE compte_id = $1::uuid AND id = $2::uuid")
        .bind(&compte)
        .bind(&client)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    let Some((type_client, qualites, v)) = tete else { return Ok(None) };
    let type_client = TypeDeClient::parse(&type_client).ok_or_else(|| RepoError("type de client illisible".into()))?;
    let lignes: Vec<(String, String)> = sqlx::query_as(
        "SELECT type_identifiant, valeur FROM identifiant_legal WHERE compte_id = $1::uuid AND client_id = $2::uuid ORDER BY rang",
    )
    .bind(&compte)
    .bind(&client)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    let ids = lignes.into_iter().map(|(t, v)| IdentifiantLegal::relu(t, v)).collect();
    Ok(Some((type_client, Versionnee { donnee: IdentifiantsClient::relu(ids, qualites), version: version(v)? })))
}

impl DepotIdentifiantsClients for DepotIdentifiantsSqlx {
    async fn lire(&self, compte: &str, client: &str) -> Result<Option<(TypeDeClient, IdentifiantsClientEnLigne)>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let r = relire_client(&mut tx, compte, client).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(r)
    }

    async fn remplacer_si_version(&self, compte: &str, client: &str, depuis: Version, i: &IdentifiantsClient) -> Result<Remplacement<IdentifiantsClient>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let id = crate::compte::uuid(compte)?;
        let Ok(c) = fiche(client) else { return Ok(Remplacement::Absente) };
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(
            "UPDATE client SET qualites = $3, identifiants_version = $5, modifie_le = $6 \
             WHERE compte_id = $1::uuid AND id = $2::uuid AND identifiants_version = $4 RETURNING identifiants_version",
        )
        .bind(&id)
        .bind(&c)
        .bind(i.qualites())
        .bind(entier(depuis)?)
        .bind(entier(suivante)?)
        .bind(instant(maintenant()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => {
                sqlx::query("DELETE FROM identifiant_legal WHERE compte_id = $1::uuid AND client_id = $2::uuid")
                    .bind(&id)
                    .bind(&c)
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                for (rang, x) in i.identifiants().iter().enumerate() {
                    sqlx::query("INSERT INTO identifiant_legal (compte_id, client_id, type_identifiant, valeur, rang) VALUES ($1::uuid, $2::uuid, $3, $4, $5)")
                        .bind(&id)
                        .bind(&c)
                        .bind(x.type_())
                        .bind(x.valeur())
                        .bind(i32::try_from(rang).map_err(|_| RepoError("rang hors bornes".into()))?)
                        .execute(&mut *tx)
                        .await
                        .map_err(erreur_depot)?;
                }
                Remplacement::Remplacee(Versionnee { donnee: i.clone(), version: suivante })
            }
            None => match relire_client(&mut tx, compte, client).await? {
                Some((_, en_ligne)) => Remplacement::Perimee(en_ligne),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}
