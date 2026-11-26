//! Story 8.1 — les comptes qu'une violation touche, et leur avertissement, SQL écrit à la main
//! (ADR-006). **Accès hors propriétaire énuméré** ([`AccesPlateforme::Violation`]) : la liste des
//! comptes se lit dans `compte` (table globale) ; puis **chaque compte est posé à son tour**
//! (`df.compte`) et les tables du périmètre ne montrent que ses lignes. Aucune politique ne laisse
//! lire deux comptes à la fois : la commande coûte une lecture par compte et par élément, et c'est
//! voulu (une commande d'exploitation, rare ; l'accès le plus étroit).
//!
//! Les noms de tables et de colonnes qui entrent dans les requêtes viennent **du seul registre du
//! domaine** (`domaine::violation::TABLES`), jamais du fichier du périmètre ; toute valeur est liée.
//!
//! L'avertissement est un message de la file des courriels (S0.10) : cette commande **dépose**, la
//! tâche d'envoi du serveur envoie. Une contrainte d'unicité de la base (compte, signalement) fait
//! qu'un compte n'est prévenu qu'une fois par signalement.
use std::collections::HashSet;

use chrono::{DateTime, Utc};
use domaine::courriel::message_violation;
use domaine::identite::Adresse;
use domaine::violation::{Appartenance, Avertissement, CompteTouche, Ecriture, EtatAvertissement, EtatCompte, Perimetre, Portee, Releve, Violations};
use domaine::RepoError;
use sqlx::{PgPool, Postgres, Transaction};

use crate::compte::uuid;
use crate::courriel::FRAICHEUR_S;
use crate::proprietaire::{transaction_plateforme, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

pub struct ViolationsSqlx {
    pool: PgPool,
}

impl ViolationsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

async fn poser(tx: &mut Transaction<'static, Postgres>, compte: &str) -> Result<(), RepoError> {
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut **tx).await.map_err(erreur_depot)?;
    Ok(())
}

/// La condition « écrite dans la période » d'une table : `$2` et `$3` sont les bornes.
fn dans_la_periode(ecriture: Ecriture) -> Option<String> {
    match ecriture {
        Ecriture::Instants(colonnes) => Some(colonnes.iter().map(|c| format!("({c} >= $2 AND {c} <= $3)")).collect::<Vec<_>>().join(" OR ")),
        Ecriture::Jours(colonnes) => {
            Some(colonnes.iter().map(|c| format!("({c} >= ($2 AT TIME ZONE 'UTC')::date AND {c} <= ($3 AT TIME ZONE 'UTC')::date)")).collect::<Vec<_>>().join(" OR "))
        }
        Ecriture::NonDatee => None,
    }
}

impl Violations for ViolationsSqlx {
    async fn relever(&self, perimetre: &Perimetre) -> Result<Releve, RepoError> {
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Violation).await?;
        let comptes: Vec<(String, String, Option<String>)> =
            sqlx::query_as("SELECT id::text, etat::text, COALESCE(adresse, adresse_de_contact)::text FROM compte ORDER BY id").fetch_all(&mut *tx).await.map_err(erreur_depot)?;
        let mut trouves: Vec<HashSet<String>> = perimetre.elements.iter().map(|_| HashSet::new()).collect();
        let mut touches = Vec::new();
        for (id, etat, adresse) in comptes {
            poser(&mut tx, &id).await?;
            let mut touche = false;
            for (i, e) in perimetre.elements.iter().enumerate() {
                let Appartenance::Colonne(du_compte) = e.table.compte else { continue };
                let t = e.table.nom;
                match &e.portee {
                    Portee::Tout => {
                        let la: bool = sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM {t} WHERE {du_compte} = $1::uuid)")).bind(&id).fetch_one(&mut *tx).await.map_err(erreur_depot)?;
                        touche |= la;
                    }
                    Portee::Lignes(lignes) => {
                        let Some(ligne) = e.table.ligne else { return Err(RepoError(format!("{t} : identifiants sans colonne d'identifiant"))) };
                        let vues: Vec<String> = sqlx::query_scalar(&format!("SELECT {ligne}::text FROM {t} WHERE {du_compte} = $1::uuid AND {ligne} = ANY($2::uuid[])"))
                            .bind(&id)
                            .bind(lignes)
                            .fetch_all(&mut *tx)
                            .await
                            .map_err(erreur_depot)?;
                        touche |= !vues.is_empty();
                        trouves[i].extend(vues);
                    }
                    Portee::Periode { debut, fin } => {
                        let Some(condition) = dans_la_periode(e.table.ecriture) else { return Err(RepoError(format!("{t} : période sur une table non datée"))) };
                        let la: bool = sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM {t} WHERE {du_compte} = $1::uuid AND ({condition}))"))
                            .bind(&id)
                            .bind(instant(*debut))
                            .bind(instant(*fin))
                            .fetch_one(&mut *tx)
                            .await
                            .map_err(erreur_depot)?;
                        touche |= la;
                    }
                }
            }
            if !touche {
                continue;
            }
            // Le profil qui gouverne le compte : le pays de son entreprise ; à défaut (compte fermé,
            // entreprise effacée), ceux qui ont scellé ses documents.
            let pays: Option<String> = sqlx::query_scalar("SELECT pays::text FROM entreprise WHERE compte_id = $1::uuid").bind(&id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?.flatten();
            let profils = match pays {
                Some(p) => vec![p],
                None => sqlx::query_scalar("SELECT DISTINCT profil_code::text FROM document_emis WHERE compte_id = $1::uuid ORDER BY 1").bind(&id).fetch_all(&mut *tx).await.map_err(erreur_depot)?,
            };
            let etat = match etat.as_str() {
                "actif" => EtatCompte::Actif,
                "ferme" => EtatCompte::Ferme,
                _ => EtatCompte::EnAttente,
            };
            touches.push(CompteTouche { id, etat, adresse, profils });
        }
        tx.rollback().await.map_err(erreur_depot)?;
        let introuvables: usize = perimetre
            .elements
            .iter()
            .zip(&trouves)
            .map(|(e, vus)| match (&e.portee, e.table.compte) {
                (Portee::Lignes(lignes), Appartenance::Colonne(_)) => lignes.len().saturating_sub(vus.len()),
                _ => 0,
            })
            .sum();
        Ok(Releve { comptes: touches, identifiants_introuvables: u32::try_from(introuvables).unwrap_or(u32::MAX) })
    }

    async fn prevenir(&self, compte_id: &str, signalement: &str, maintenant: i64) -> Result<Option<Avertissement>, RepoError> {
        let Ok(id) = uuid(compte_id) else { return Ok(None) };
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::Violation).await?;
        poser(&mut tx, &id).await?;
        // La ligne du compte tenue le temps du dépôt : une fermeture ou un effacement attendent.
        let adresse: Option<Option<String>> =
            sqlx::query_scalar("SELECT COALESCE(adresse, adresse_de_contact)::text FROM compte WHERE id = $1::uuid FOR SHARE").bind(&id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        let Some(Ok(adresse)) = adresse.flatten().map(|a| Adresse::new(&a)) else { return Ok(None) };
        let m = message_violation(adresse, signalement)?;
        let depose = sqlx::query(
            "INSERT INTO courriel_sortant (id, compte_id, sorte, destinataire, sujet, corps, etat, tentatives, depose_le, prochain_essai_le, signalement) \
             VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, 'en_attente', 0, $7, $7, $8) ON CONFLICT (compte_id, signalement) DO NOTHING",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&id)
        .bind(m.sorte.as_str())
        .bind(m.destinataire.as_str())
        .bind(&m.sujet)
        .bind(&m.corps)
        .bind(instant(maintenant))
        .bind(signalement)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let (etat, depose_le): (String, DateTime<Utc>) = sqlx::query_as("SELECT etat::text, depose_le FROM courriel_sortant WHERE compte_id = $1::uuid AND signalement = $2")
            .bind(&id)
            .bind(signalement)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let depose_le = depose_le.timestamp();
        let etat = match etat.as_str() {
            "envoye" => EtatAvertissement::Envoye,
            "echoue" => EtatAvertissement::Echoue,
            // La tâche d'envoi ne reprend pas un message plus ancien que sa fraîcheur.
            _ if depose_le <= maintenant - FRAICHEUR_S => EtatAvertissement::Perime,
            _ => EtatAvertissement::EnAttente,
        };
        Ok(Some(Avertissement { compte: id, nouveau: depose.rows_affected() == 1, etat, depose_le }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domaine::violation::TABLES;

    #[test] // la condition de période n'est faite que de noms du registre et de paramètres liés
    fn condition_de_periode() {
        assert_eq!(dans_la_periode(Ecriture::Instants(&["cree_le", "modifie_le"])).unwrap(), "(cree_le >= $2 AND cree_le <= $3) OR (modifie_le >= $2 AND modifie_le <= $3)");
        assert!(dans_la_periode(Ecriture::Jours(&["emis_le"])).unwrap().contains("emis_le <= ($3 AT TIME ZONE 'UTC')::date"));
        assert_eq!(dans_la_periode(Ecriture::NonDatee), None);
        for t in TABLES {
            if let Some(c) = dans_la_periode(t.ecriture) {
                assert!(c.chars().all(|x| x.is_ascii_lowercase() || " _()$23>=<ANDORTIMEZUC':".contains(x)), "{} : {c}", t.nom);
            }
        }
    }
}
