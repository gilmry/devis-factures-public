//! Mot de passe oublié et changement du mot de passe (story 1.3), SQL écrit à la main (ADR-006) :
//! chaque opération est **une seule transaction**.
//!
//! La demande suit l'inscription (story 1.1, E48) : accès de plateforme énuméré `Identite` (tables
//! globales `compte` et `jeton_lien`, lues par l'adresse avant de connaître le compte), puis le
//! compte posé dans la transaction (`df.compte`) pour compter ses messages et déposer le sien dans la
//! file (politique forcée de `courriel_sortant`). Le compte de l'adresse est **verrouillé** (`FOR
//! UPDATE`) le temps de la décision : deux demandes au même instant ne font partir qu'un message.
//! Le lien et le message suivent le modèle de Carnet (`application/src/identite.rs`, `MotDePasseOublie`,
//! commit `0599224c`, lu, non recopié : liens précédents retirés, lien d'une heure) ; écrits à neuf.

use domaine::courriel::{message, SorteCourriel};
use domaine::identite::{Adresse, EtatCompte};
use domaine::inscription::JOUR_S;
use domaine::mot_de_passe::{message_permis, ChangementsDeMotDePasse, OublisDeMotDePasse};
use domaine::RepoError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::compte::{uuid, DepotComptesSqlx};
use crate::courriel::deposer_dans;
use crate::jetons::{empreinte, nouveau_secret};
use crate::proprietaire::{transaction_plateforme, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

pub struct OublisSqlx {
    pool: PgPool,
}

impl OublisSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl OublisDeMotDePasse for OublisSqlx {
    async fn demander(&self, adresse: &Adresse, base: &str, maintenant: i64, lien_expire_le: i64) -> Result<Option<String>, RepoError> {
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Identite).await?;
        let trouve: Option<(String, String)> = sqlx::query_as("SELECT id::text, etat FROM compte WHERE adresse = $1 FOR UPDATE")
            .bind(adresse.as_str())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((compte, etat)) = trouve else {
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(None);
        };
        let etat = EtatCompte::parse(&etat).ok_or_else(|| RepoError("état de compte illisible".into()))?;
        // Le compte posé pour la seule transaction : la file ne montre que ses messages.
        sqlx::query("SELECT set_config('df.compte', $1, true)").bind(&compte).execute(&mut *tx).await.map_err(erreur_depot)?;
        let deposes: Vec<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar(
            "SELECT depose_le FROM courriel_sortant WHERE compte_id = $1::uuid AND destinataire = $2 \
             AND sorte = 'nouveau_mot_de_passe' AND depose_le > $3",
        )
        .bind(&compte)
        .bind(adresse.as_str())
        .bind(instant(maintenant - JOUR_S))
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let deposes: Vec<i64> = deposes.iter().map(|d| d.timestamp()).collect();
        if !message_permis(Some(etat), &deposes, maintenant) {
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(None);
        }
        // Seul le dernier lien vaut : les précédents de ce compte sont retirés.
        sqlx::query("DELETE FROM jeton_lien WHERE compte_id = $1::uuid AND usage = 'nouveau_mot_de_passe'")
            .bind(&compte)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let secret = nouveau_secret();
        sqlx::query(
            "INSERT INTO jeton_lien (id, empreinte, compte_id, usage, cree_le, expire_le) VALUES ($1::uuid, $2, $3::uuid, 'nouveau_mot_de_passe', $4, $5)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(empreinte(&secret))
        .bind(&compte)
        .bind(instant(maintenant))
        .bind(instant(lien_expire_le))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let m = message(SorteCourriel::NouveauMotDePasse, adresse.clone(), base, &secret)?;
        let id = deposer_dans(&mut tx, &compte, &m, maintenant).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Some(id))
    }
}

/// Le changement depuis « Mon compte » : sur le dépôt des comptes (tables globales `compte` et
/// `session`, comme `changer_mot_de_passe` de S0.8, qui ferme, lui, toutes les sessions).
impl ChangementsDeMotDePasse for DepotComptesSqlx {
    async fn empreinte_actuelle(&self, compte_id: &str) -> Result<Option<String>, RepoError> {
        let Ok(id) = uuid(compte_id) else { return Ok(None) };
        let e: Option<Option<String>> = sqlx::query_scalar("SELECT empreinte_mot_de_passe FROM compte WHERE id = $1::uuid AND etat = 'actif'")
            .bind(id)
            .fetch_optional(self.pool())
            .await
            .map_err(erreur_depot)?;
        Ok(e.flatten())
    }

    async fn remplacer(&self, compte_id: &str, empreinte_mdp: &str, session_gardee: &str, maintenant: i64) -> Result<(), RepoError> {
        let mut tx = self.pool().begin().await.map_err(erreur_depot)?;
        sqlx::query("UPDATE compte SET empreinte_mot_de_passe = $2, echecs = 0, verrouille_jusqua = NULL WHERE id = $1::uuid AND etat = 'actif'")
            .bind(uuid(compte_id)?)
            .bind(empreinte_mdp)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        sqlx::query("UPDATE session SET revoquee_le = $3 WHERE compte_id = $1::uuid AND id <> $2::uuid AND revoquee_le IS NULL")
            .bind(uuid(compte_id)?)
            .bind(uuid(session_gardee)?)
            .bind(instant(maintenant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)
    }
}
