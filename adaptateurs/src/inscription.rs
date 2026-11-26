//! Inscription libre (story 1.1, ADR-005) : chaque opération du port est **une seule transaction**.
//! Neuf (Carnet n'a que des comptes invités) ; SQL écrit à la main (ADR-006).
//!
//! Une demande est un **accès de plateforme énuméré** (`AccesPlateforme::Inscription` : le compte
//! peut ne pas exister encore) : elle lit et écrit les tables globales `compte` et `jeton_lien` en
//! tant que login, puis pose le compte de l'adresse dans la transaction (`df.compte`) pour compter
//! ses messages et déposer le sien dans la file (table du propriétaire, politique forcée). Aucun
//! changement de rôle ici, dans les deux modes d'isolation : le rôle du propriétaire n'a pas de droit
//! sur les tables globales de l'identité (créées avant ses droits par défaut, migration 0003).
//!
//! Le compte de l'adresse est **verrouillé** (`FOR UPDATE`) le temps de la décision : deux demandes
//! au même instant pour la même adresse donnent un seul compte en attente et un seul message.

use domaine::courriel::{message, message_compte_existant, SorteCourriel};
use domaine::identite::{Adresse, EtatCompte};
use domaine::inscription::{decider, Decision, Inscriptions, IssueDemande, JOUR_S};
use domaine::RepoError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::courriel::deposer_dans;
use crate::jetons::{empreinte, forme_valide, nouveau_secret};
use crate::proprietaire::{transaction_plateforme, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

/// Un compte en attente sans lien de confirmation encore valable.
const SANS_LIEN_VIVANT: &str = "NOT EXISTS (SELECT 1 FROM jeton_lien j WHERE j.compte_id = c.id AND j.usage = 'confirmation' \
     AND j.utilise_le IS NULL AND j.expire_le > $2)";

pub struct InscriptionsSqlx {
    pool: PgPool,
}

impl InscriptionsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Inscriptions for InscriptionsSqlx {
    async fn demander(&self, adresse: &Adresse, base: &str, maintenant: i64, lien_expire_le: i64) -> Result<IssueDemande, RepoError> {
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Inscription).await?;
        // Le compte en attente de cette adresse dont le lien est échu est effacé d'abord (ses
        // messages avec lui) : la demande repart d'un compte neuf.
        sqlx::query(&format!("DELETE FROM compte c WHERE c.adresse = $1 AND c.etat = 'en_attente' AND {SANS_LIEN_VIVANT}"))
            .bind(adresse.as_str())
            .bind(instant(maintenant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        sqlx::query("INSERT INTO compte (id, adresse, etat, echecs, cree_le) VALUES ($1::uuid, $2, 'en_attente', 0, $3) ON CONFLICT (adresse) DO NOTHING")
            .bind(Uuid::new_v4().to_string())
            .bind(adresse.as_str())
            .bind(instant(maintenant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let (compte, etat): (String, String) = sqlx::query_as("SELECT id::text, etat FROM compte WHERE adresse = $1 FOR UPDATE")
            .bind(adresse.as_str())
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let etat = EtatCompte::parse(&etat).ok_or_else(|| RepoError("état de compte illisible".into()))?;
        // Le compte posé pour la seule transaction : la file ne montre que ses messages.
        sqlx::query("SELECT set_config('df.compte', $1, true)").bind(&compte).execute(&mut *tx).await.map_err(erreur_depot)?;
        let deposes: Vec<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar(
            "SELECT depose_le FROM courriel_sortant WHERE compte_id = $1::uuid AND destinataire = $2 \
             AND sorte IN ('confirmation', 'compte_existant') AND depose_le > $3",
        )
        .bind(&compte)
        .bind(adresse.as_str())
        .bind(instant(maintenant - JOUR_S))
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let deposes: Vec<i64> = deposes.iter().map(|d| d.timestamp()).collect();
        let m = match decider(etat, &deposes, maintenant) {
            Decision::Rien => {
                tx.commit().await.map_err(erreur_depot)?;
                return Ok(IssueDemande::Freinee);
            }
            Decision::EnvoyerCompteExistant => message_compte_existant(adresse.clone(), base)?,
            Decision::EnvoyerConfirmation => {
                // Seul le dernier lien vaut : les précédents de ce compte sont retirés.
                sqlx::query("DELETE FROM jeton_lien WHERE compte_id = $1::uuid AND usage = 'confirmation'")
                    .bind(&compte)
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                let secret = nouveau_secret();
                sqlx::query(
                    "INSERT INTO jeton_lien (id, empreinte, compte_id, usage, cree_le, expire_le) VALUES ($1::uuid, $2, $3::uuid, 'confirmation', $4, $5)",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(empreinte(&secret))
                .bind(&compte)
                .bind(instant(maintenant))
                .bind(instant(lien_expire_le))
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
                message(SorteCourriel::Confirmation, adresse.clone(), base, &secret)?
            }
        };
        let id = deposer_dans(&mut tx, &compte, &m, maintenant).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueDemande::Deposee(id))
    }

    async fn activer(&self, secret: &str, empreinte_mdp: &str, maintenant: i64) -> Result<Option<String>, RepoError> {
        if !forme_valide(secret) {
            return Ok(None);
        }
        let mut tx = self.pool.begin().await.map_err(erreur_depot)?;
        // Une seule écriture conditionnelle : deux ouvertures du lien au même instant, une seule passe.
        let compte: Option<String> = sqlx::query_scalar(
            "UPDATE jeton_lien SET utilise_le = $2 WHERE empreinte = $1 AND usage = 'confirmation' AND utilise_le IS NULL \
             AND expire_le > $2 RETURNING compte_id::text",
        )
        .bind(empreinte(secret))
        .bind(instant(maintenant))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let Some(compte) = compte else { return Ok(None) };
        let active: Option<String> = sqlx::query_scalar(
            "UPDATE compte SET empreinte_mot_de_passe = $2, etat = 'actif', echecs = 0, verrouille_jusqua = NULL \
             WHERE id = $1::uuid AND etat = 'en_attente' RETURNING id::text",
        )
        .bind(&compte)
        .bind(empreinte_mdp)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        if active.is_none() {
            // Le compte n'est plus en attente : rien n'est changé, pas même le lien.
            return Ok(None);
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(active)
    }

    async fn effacer_en_attente_echus(&self, maintenant: i64) -> Result<u64, RepoError> {
        // Créé depuis plus longtemps que la validité d'un lien de confirmation (24 heures par défaut,
        // un réglage : E68), et sans lien vivant.
        let validite = domaine::reglages::identite().lien_confirmation_s;
        sqlx::query(&format!("DELETE FROM compte c WHERE c.etat = 'en_attente' AND c.cree_le <= $1 AND {SANS_LIEN_VIVANT}"))
            .bind(instant(maintenant - validite))
            .bind(instant(maintenant))
            .execute(&self.pool)
            .await
            .map(|r| r.rows_affected())
            .map_err(erreur_depot)
    }
}
