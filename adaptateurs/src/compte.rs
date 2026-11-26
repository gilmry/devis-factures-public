//! Comptes et sessions (S0.8), SQL écrit à la main (ADR-006). Tables **globales** `compte` et
//! `session` (consultées avant de connaître le compte : ADR-015, point 4).
//!
//! Repris de Carnet (`adaptateurs/src/compte.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduit** : sans établissement, rôles, second facteur, invitations ni journal ; la session n'a
//! qu'un état ; son ouverture, sa résolution par l'empreinte et sa révocation par marquage suivent
//! Carnet. Ajouté : l'échec de connexion compté dans une transaction qui verrouille la ligne
//! (`FOR UPDATE`), pour que deux échecs simultanés comptent pour deux ; l'échéance glissante.

use domaine::identite::{Adresse, Compte, DepotComptes, EtatCompte, EtatSession, Session, Sessions};
use domaine::RepoError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::jetons::{empreinte, forme_valide, nouveau_secret};
use crate::sonde::erreur_depot;
use crate::temps::instant;

/// Un identifiant de compte bien formé (UUID), lié en texte et converti par la base (`::uuid`) :
/// sqlx est compilé sans le type UUID.
pub(crate) fn uuid(id: &str) -> Result<String, RepoError> {
    Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de compte illisible".into()))
}

type Ligne = (String, Option<String>, String, i32, Option<chrono::DateTime<chrono::Utc>>, Option<String>);

fn compte_de(l: Ligne) -> Option<(Compte, Option<String>)> {
    let (id, adresse, etat, echecs, verrou, empreinte) = l;
    Some((
        Compte {
            id,
            adresse: Adresse::new(&adresse?).ok()?,
            etat: EtatCompte::parse(&etat)?,
            echecs: echecs.max(0) as u32,
            verrouille_jusqua: verrou.map(|v| v.timestamp()),
        },
        empreinte,
    ))
}

const COLONNES: &str = "id::text, adresse, etat, echecs, verrouille_jusqua, empreinte_mot_de_passe";

pub struct DepotComptesSqlx {
    pool: PgPool,
}

impl DepotComptesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Le pool, pour les écritures du compte rangées dans d'autres modules (story 1.3).
    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Pose un compte **actif** avec son mot de passe : réservé aux tests et au harnais (aucune
    /// route ne l'appelle ; l'inscription libre est la story 1.1). Aucun compte n'est créé par une
    /// migration.
    pub async fn creer_actif_pour_essai(&self, adresse: &Adresse, empreinte: &str, maintenant: i64) -> Result<String, RepoError> {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO compte (id, adresse, empreinte_mot_de_passe, etat, echecs, cree_le) VALUES ($1::uuid, $2, $3, 'actif', 0, $4)")
            .bind(id.to_string())
            .bind(adresse.as_str())
            .bind(empreinte)
            .bind(instant(maintenant))
            .execute(&self.pool)
            .await
            .map_err(erreur_depot)?;
        Ok(id.to_string())
    }
}

impl DepotComptes for DepotComptesSqlx {
    async fn par_adresse(&self, adresse: &Adresse) -> Result<Option<(Compte, Option<String>)>, RepoError> {
        let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM compte WHERE adresse = $1"))
            .bind(adresse.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(erreur_depot)?;
        Ok(l.and_then(compte_de))
    }

    async fn par_id(&self, id: &str) -> Result<Option<Compte>, RepoError> {
        let Ok(id) = uuid(id) else { return Ok(None) };
        let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM compte WHERE id = $1::uuid"))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(erreur_depot)?;
        Ok(l.and_then(compte_de).map(|(c, _)| c))
    }

    async fn noter_echec(&self, id: &str, maintenant: i64) -> Result<(), RepoError> {
        let mut tx = self.pool.begin().await.map_err(erreur_depot)?;
        let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM compte WHERE id = $1::uuid FOR UPDATE"))
            .bind(uuid(id)?)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((mut compte, _)) = l.and_then(compte_de) else { return Ok(()) };
        compte.echec(maintenant);
        sqlx::query("UPDATE compte SET echecs = $2, verrouille_jusqua = $3 WHERE id = $1::uuid")
            .bind(uuid(id)?)
            .bind(compte.echecs as i32)
            .bind(compte.verrouille_jusqua.map(instant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)
    }

    async fn noter_succes(&self, id: &str) -> Result<(), RepoError> {
        sqlx::query("UPDATE compte SET echecs = 0, verrouille_jusqua = NULL WHERE id = $1::uuid AND (echecs <> 0 OR verrouille_jusqua IS NOT NULL)")
            .bind(uuid(id)?)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(erreur_depot)
    }

    async fn changer_mot_de_passe(&self, id: &str, empreinte: &str, maintenant: i64) -> Result<(), RepoError> {
        let mut tx = self.pool.begin().await.map_err(erreur_depot)?;
        sqlx::query("UPDATE compte SET empreinte_mot_de_passe = $2, echecs = 0, verrouille_jusqua = NULL WHERE id = $1::uuid")
            .bind(uuid(id)?)
            .bind(empreinte)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        sqlx::query("UPDATE session SET revoquee_le = $2 WHERE compte_id = $1::uuid AND revoquee_le IS NULL")
            .bind(uuid(id)?)
            .bind(instant(maintenant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)
    }
}

pub struct SessionsSqlx {
    pool: PgPool,
}

impl SessionsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Sessions for SessionsSqlx {
    async fn ouvrir(&self, compte_id: &str, maintenant: i64, expire_le: i64) -> Result<String, RepoError> {
        let secret = nouveau_secret();
        sqlx::query("INSERT INTO session (id, empreinte, compte_id, etat, cree_le, expire_le) VALUES ($1::uuid, $2, $3::uuid, $4, $5, $6)")
            .bind(Uuid::new_v4().to_string())
            .bind(empreinte(&secret))
            .bind(uuid(compte_id)?)
            .bind(EtatSession::Complete.as_str())
            .bind(instant(maintenant))
            .bind(instant(expire_le))
            .execute(&self.pool)
            .await
            .map_err(erreur_depot)?;
        Ok(secret)
    }

    async fn resoudre(&self, secret: &str, maintenant: i64) -> Result<Option<Session>, RepoError> {
        if !forme_valide(secret) {
            return Ok(None);
        }
        let l: Option<(String, String, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
            "SELECT id::text, compte_id::text, etat, expire_le FROM session WHERE empreinte = $1 AND revoquee_le IS NULL AND expire_le > $2",
        )
        .bind(empreinte(secret))
        .bind(instant(maintenant))
        .fetch_optional(&self.pool)
        .await
        .map_err(erreur_depot)?;
        Ok(l.and_then(|(id, compte, etat, exp)| {
            Some(Session { id, compte_id: compte, etat: EtatSession::parse(&etat)?, expire_le: exp.timestamp() })
        }))
    }

    async fn prolonger(&self, id: &str, expire_le: i64) -> Result<(), RepoError> {
        sqlx::query("UPDATE session SET expire_le = $2 WHERE id = $1::uuid AND revoquee_le IS NULL AND expire_le < $2")
            .bind(uuid(id)?)
            .bind(instant(expire_le))
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(erreur_depot)
    }

    async fn fermer(&self, id: &str, maintenant: i64) -> Result<(), RepoError> {
        sqlx::query("UPDATE session SET revoquee_le = $2 WHERE id = $1::uuid AND revoquee_le IS NULL")
            .bind(uuid(id)?)
            .bind(instant(maintenant))
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(erreur_depot)
    }
}
