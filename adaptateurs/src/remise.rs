//! Remises par courriel (story 5.4) : préparer (destinataire, entreprise, adresse de réponse, remises de
//! l'heure), déposer dans la file avec l'identifiant du document, lister. Tout dans la transaction du
//! propriétaire. La trace d'une remise faite (`trace_remise`, en ajout seul) est écrite par la tâche
//! d'envoi quand le message est parti (`courriel::vider_boite`).
use chrono::{DateTime, SecondsFormat, Utc};
use domaine::courriel::Message;
use domaine::remise::{DepotRemises, EtatRemise, PreparationRemise, Remise};
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

pub struct DepotRemisesSqlx {
    pool: PgPool,
}

impl DepotRemisesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn texte(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// L'adresse électronique du client figée par l'instantané (le client n'a plus de fiche).
fn adresse_figee(instantane: &str) -> Option<String> {
    let i: serde_json::Value = serde_json::from_str(instantane).ok()?;
    i["parties"]["client"]["champs"].as_array()?.iter().find(|c| c[0] == "adresse_electronique").and_then(|c| c[1].as_str()).map(str::to_string)
}

fn uuid(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de document illisible".into()))
}

impl DepotRemises for DepotRemisesSqlx {
    async fn preparer(&self, compte: &str, document: &str) -> Result<PreparationRemise, RepoError> {
        let c = crate::compte::uuid(compte)?;
        let d = uuid(document)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let (client, instantane): (Option<String>, String) = sqlx::query_as("SELECT client::text, instantane FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&c)
            .bind(&d)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        // Le destinataire : la fiche du client au jour de la demande (adresse changée après l'émission :
        // la nouvelle) ; une fiche disparue : l'adresse figée à l'émission.
        let destinataire = match &client {
            None => None,
            Some(id) => {
                let fiche: Option<Option<String>> = sqlx::query_scalar("SELECT adresse_electronique FROM client WHERE compte_id = $1::uuid AND id = $2::uuid")
                    .bind(&c)
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                match fiche {
                    Some(a) => a,
                    None => adresse_figee(&instantane),
                }
            }
        };
        let entreprise: Option<String> = sqlx::query_scalar("SELECT nom FROM entreprise WHERE compte_id = $1::uuid").bind(&c).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        let dans_l_heure: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE compte_id = $1::uuid AND document_id = $2::uuid AND depose_le > $3")
            .bind(&c)
            .bind(&d)
            .bind(instant(maintenant() - 3600))
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        // L'adresse de réponse : celle du compte, table globale (`compte`), lue hors de la transaction
        // du propriétaire, comme toute lecture du compte par son identifiant.
        let repondre_a: Option<String> =
            sqlx::query_scalar("SELECT adresse FROM compte WHERE id = $1::uuid AND etat = 'actif'").bind(&c).fetch_optional(&self.pool).await.map_err(erreur_depot)?.flatten();
        Ok(PreparationRemise {
            destinataire,
            a_un_client: client.is_some(),
            entreprise: entreprise.unwrap_or_default(),
            repondre_a,
            dans_l_heure: u32::try_from(dans_l_heure).unwrap_or(u32::MAX),
        })
    }

    async fn deposer(&self, compte: &str, document: &str, message: &Message, repondre_a: Option<&str>) -> Result<String, RepoError> {
        let d = uuid(document)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let id = crate::courriel::deposer_remise_dans(&mut tx, compte, message, maintenant(), &d, repondre_a).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(id)
    }

    async fn lister(&self, compte: &str, document: &str) -> Result<Vec<Remise>, RepoError> {
        let d = uuid(document)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        type Ligne = (String, DateTime<Utc>, String, Option<String>, Option<DateTime<Utc>>);
        let lignes: Vec<Ligne> = sqlx::query_as(
            "SELECT c.destinataire, c.depose_le, c.etat, c.categorie_erreur, t.remise_le FROM courriel_sortant c \
             LEFT JOIN trace_remise t ON t.compte_id = c.compte_id AND t.courriel_id = c.id \
             WHERE c.compte_id = $1::uuid AND c.document_id = $2::uuid ORDER BY c.depose_le DESC, c.id",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(&d)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(lignes
            .into_iter()
            .map(|(destinataire, depose, etat, categorie, remise)| Remise {
                destinataire,
                demandee_le: texte(depose),
                etat: match (etat.as_str(), remise) {
                    (_, Some(le)) => EtatRemise::Faite { le: texte(le) },
                    ("echoue", _) => EtatRemise::Echouee { raison: categorie.unwrap_or_else(|| "echec".into()) },
                    _ => EtatRemise::EnAttente,
                },
            })
            .collect())
    }
}
