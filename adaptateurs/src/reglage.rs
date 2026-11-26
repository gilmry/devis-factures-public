//! Persistance du pays, du régime et des déclarations (story 2.2), SQL écrit à la main (ADR-006),
//! sur la ligne de l'entreprise du compte (colonnes ajoutées par la migration 0201). Transaction du
//! propriétaire (S0.9) ; chaque requête nomme le compte. Écriture conditionnelle à la **version du
//! réglage** (`reglage_version`, S0.12) : seules les colonnes du réglage changent, l'identité (2.1)
//! et sa version ne sont pas touchées ; zéro ligne touchée distingué par une relecture (périmée ou
//! absente). Écrit à neuf.

use std::sync::OnceLock;

use coeur_adaptateurs::catalogue::CatalogueEmbarque;
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

/// Le catalogue des profils livrés, lu une fois : il a été validé au démarrage du serveur
/// (`profils::catalogue_au_demarrage`, refus de démarrer sinon). Jamais une fixture.
pub fn catalogue_livre() -> &'static CatalogueEmbarque {
    static CATALOGUE: OnceLock<CatalogueEmbarque> = OnceLock::new();
    CATALOGUE.get_or_init(|| CatalogueEmbarque::livre().expect("catalogue validé au démarrage"))
}

type Ligne = (Option<String>, Option<String>, Vec<String>, i64);

fn en_ligne(l: Ligne) -> Result<ReglageEnLigne, RepoError> {
    let (pays, regime, declarations, version) = l;
    let version = Version::depuis(u64::try_from(version).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))?;
    let donnee = match (pays, regime) {
        (Some(p), Some(r)) => Some(ReglageFiscal::relu(p, r, declarations)),
        _ => None,
    };
    Ok(Versionnee { donnee, version })
}

async fn relire(tx: &mut PgConnection, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
    let l: Option<Ligne> = sqlx::query_as("SELECT pays, regime, declarations, reglage_version FROM entreprise WHERE compte_id = $1::uuid")
        .bind(crate::compte::uuid(compte)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(en_ligne).transpose()
}

pub struct DepotReglagesSqlx {
    pool: PgPool,
}

impl DepotReglagesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotReglages for DepotReglagesSqlx {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let r = relire(&mut tx, compte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(r)
    }

    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(
            "UPDATE entreprise SET pays = $2, regime = $3, declarations = $4, reglage_version = $6, modifie_le = $7 \
             WHERE compte_id = $1::uuid AND reglage_version = $5 RETURNING reglage_version",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(r.pays())
        .bind(r.regime())
        .bind(r.declarations())
        .bind(i64::try_from(depuis.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
        .bind(i64::try_from(suivante.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
        .bind(instant(maintenant()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => Remplacement::Remplacee(Versionnee { donnee: Some(r.clone()), version: suivante }),
            None => match relire(&mut tx, compte).await? {
                Some(en_ligne) => Remplacement::Perimee(en_ligne),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}
