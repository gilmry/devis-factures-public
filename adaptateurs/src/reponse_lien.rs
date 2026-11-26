//! Persistance des réponses par le lien (story 5.6), SQL écrit à la main (ADR-006).
//!
//! Le compte se trouve par l'empreinte du jeton (table globale `lien_document`, accès de plateforme
//! énuméré) ; tout le reste se fait dans **une** transaction du propriétaire. Ordre des verrous, le
//! même partout (tirer un lien, noter une réponse, annuler, demander un code, répondre) : **le devis
//! d'abord** (`FOR UPDATE`), puis la ligne du lien. Deux demandes, deux réponses, ou une réponse et
//! une note du professionnel au même instant passent l'une après l'autre ; la seconde voit l'état.
//!
//! - Demander un code : le devis doit attendre une réponse, son client avoir une adresse figée à
//!   l'envoi ; les demandes sont comptées par fenêtre ; un code de 6 chiffres est tiré, seule son
//!   empreinte **lente** (celle des mots de passe) est gardée, avec son échéance et ses essais remis
//!   à zéro ; le courriel (gabarit fixe) est déposé dans la file **dans la même transaction**.
//! - Répondre : s'il n'attend plus de réponse, rien n'est écrit (aucun essai compté) ; un essai faux
//!   est compté et **validé** (le compteur ne s'efface pas avec le refus) ; un code juste fait la
//!   transition conditionnelle `envoye` → `accepte` | `refuse`, version suivante, écrit la trace dans
//!   `reponse_devis` (ajout seul : « client », adresse du code, version répondue) et efface le code.
use chrono::{DateTime, NaiveDate, Utc};
use coeur::commun::DateCalendaire;
use domaine::envoi::EtatDuDevis;
use domaine::identite::{Adresse, Hacheur};
use domaine::lien::{
    apres_echec, demande_permise, essai_permis, etat_par_lien, CodeEnCours, Demandes, EtatParLien, IssueDemandeCode, IssueReponseParLien, LiensDocument,
    ReponsesParLien, UsageDuLien, CODE_VALIDITE_SECONDES,
};
use domaine::reponse::SensReponse;
use domaine::RepoError;
use sqlx::{PgPool, Postgres, Transaction};

use crate::jetons::{empreinte, forme_valide};
use crate::lien::LiensDocumentSqlx;
use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

pub struct ReponsesParLienSqlx<'a, H: Hacheur> {
    pool: PgPool,
    hacheur: &'a H,
}

impl<'a, H: Hacheur> ReponsesParLienSqlx<'a, H> {
    pub fn new(pool: PgPool, hacheur: &'a H) -> Self {
        Self { pool, hacheur }
    }

    /// Le compte d'un jeton, par son empreinte (table globale) ; forme étrangère : rien, sans base.
    async fn compte(&self, jeton: &str) -> Result<Option<String>, RepoError> {
        if !forme_valide(jeton) {
            return Ok(None);
        }
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::LienDocument).await?;
        let c: Option<String> = sqlx::query_scalar("SELECT compte_id::text FROM lien_document WHERE empreinte = $1 AND usage = $2")
            .bind(empreinte(jeton))
            .bind(UsageDuLien::Acceptation.cle())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(c)
    }
}

/// Le devis d'un lien, verrouillé, dans la transaction du propriétaire ouverte : l'ordre est le
/// devis, puis la ligne du lien (relue sous verrou : un lien remplacé entre-temps ne mène à rien).
struct Verrouille {
    devis_id: String,
    document: String,
    etat: EtatDuDevis,
    validite: Option<DateCalendaire>,
    version: i64,
    instantane: String,
    code_empreinte: Option<String>,
    code_expire_le: Option<DateTime<Utc>>,
    code_essais: i32,
    demandes_depuis: Option<DateTime<Utc>>,
    demandes: i32,
}

type LigneDevis = (String, String, Option<NaiveDate>, i64, String);
type LigneLien = (Option<String>, Option<DateTime<Utc>>, i32, Option<DateTime<Utc>>, i32);

async fn verrouiller(tx: &mut Transaction<'static, Postgres>, compte: &str, emp: &str) -> Result<Option<Verrouille>, RepoError> {
    let document: Option<String> = sqlx::query_scalar("SELECT document_id::text FROM lien_document WHERE compte_id = $1::uuid AND empreinte = $2")
        .bind(compte)
        .bind(emp)
        .fetch_optional(&mut **tx)
        .await
        .map_err(erreur_depot)?;
    let Some(document) = document else { return Ok(None) };
    let devis: Option<LigneDevis> = sqlx::query_as(
        "SELECT d.id::text, d.etat, d.validite, d.version, e.instantane FROM devis d \
         JOIN document_emis e ON e.compte_id = d.compte_id AND e.id = d.document_id \
         WHERE d.compte_id = $1::uuid AND d.document_id = $2::uuid FOR UPDATE OF d",
    )
    .bind(compte)
    .bind(&document)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erreur_depot)?;
    let Some((devis_id, etat, validite, version, instantane)) = devis else { return Ok(None) };
    let lien: Option<LigneLien> = sqlx::query_as(
        "SELECT code_empreinte, code_expire_le, code_essais, demandes_depuis, demandes FROM lien_document \
         WHERE compte_id = $1::uuid AND empreinte = $2 AND document_id = $3::uuid FOR UPDATE",
    )
    .bind(compte)
    .bind(emp)
    .bind(&document)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erreur_depot)?;
    let Some((code_empreinte, code_expire_le, code_essais, demandes_depuis, demandes)) = lien else { return Ok(None) };
    let validite = validite.map(|v| DateCalendaire::analyser(&v.to_string()).map_err(|_| RepoError("validité illisible".into()))).transpose()?;
    let etat = EtatDuDevis::lire(&etat).ok_or_else(|| RepoError("état de devis inconnu".into()))?;
    Ok(Some(Verrouille { devis_id, document, etat, validite, version, instantane, code_empreinte, code_expire_le, code_essais, demandes_depuis, demandes }))
}

/// Un code de 6 chiffres tiré au hasard, sans biais de modulo.
fn tirer_code() -> String {
    let borne = u32::MAX - (u32::MAX % 1_000_000);
    loop {
        let x = rand::random::<u32>();
        if x < borne {
            return format!("{:06}", x % 1_000_000);
        }
    }
}

/// L'adresse électronique du client, telle que l'instantané l'a figée à l'envoi.
fn adresse_figee(instantane: &str) -> Option<String> {
    let i: serde_json::Value = serde_json::from_str(instantane).ok()?;
    i["parties"]["client"]["champs"].as_array()?.iter().find(|c| c[0] == "adresse_electronique").and_then(|c| c[1].as_str()).map(str::to_string)
}

/// L'état vu par le lien : `None` pour un brouillon (sans lien).
fn vu(v: &Verrouille, aujourd_hui: DateCalendaire) -> Option<EtatParLien> {
    etat_par_lien(v.etat, v.validite, aujourd_hui)
}

impl<H: Hacheur> ReponsesParLien for ReponsesParLienSqlx<'_, H> {
    async fn demander_code(&self, jeton: &str, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueDemandeCode, RepoError> {
        let Some(compte) = self.compte(jeton).await? else { return Ok(IssueDemandeCode::Absent) };
        let emp = empreinte(jeton);
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let issue = async {
            let Some(v) = verrouiller(&mut tx, &compte, &emp).await? else { return Ok(Err(IssueDemandeCode::Absent)) };
            let Some(e) = vu(&v, aujourd_hui) else { return Ok(Err(IssueDemandeCode::Absent)) };
            if !e.vaut() {
                return Ok(Err(IssueDemandeCode::NeVautPlus(e)));
            }
            let Some(adresse) = adresse_figee(&v.instantane).and_then(|a| Adresse::new(&a).ok()) else { return Ok(Err(IssueDemandeCode::SansAdresse)) };
            let avant = Demandes { depuis: v.demandes_depuis.map(|d| d.timestamp()), nombre: u32::try_from(v.demandes).unwrap_or(u32::MAX) };
            let Some(apres) = demande_permise(avant, maintenant) else { return Ok(Err(IssueDemandeCode::TropDeDemandes)) };
            Ok::<_, RepoError>(Ok((adresse, apres)))
        }
        .await?;
        let (adresse, apres) = match issue {
            Ok(x) => x,
            Err(refus) => {
                tx.rollback().await.map_err(erreur_depot)?;
                return Ok(refus);
            }
        };
        let code = tirer_code();
        let empreinte_code = self.hacheur.hacher(&code).await?;
        sqlx::query(
            "UPDATE lien_document SET code_empreinte = $3, code_expire_le = $4, code_essais = 0, demandes_depuis = $5, demandes = $6 \
             WHERE compte_id = $1::uuid AND empreinte = $2",
        )
        .bind(&compte)
        .bind(&emp)
        .bind(&empreinte_code)
        .bind(instant(maintenant + CODE_VALIDITE_SECONDES))
        .bind(apres.depuis.map(instant))
        .bind(i32::try_from(apres.nombre).unwrap_or(i32::MAX))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let message = domaine::courriel::message_code(adresse, &code)?;
        crate::courriel::deposer_dans(&mut *tx, &compte, &message, maintenant).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueDemandeCode::Deposee)
    }

    async fn repondre(&self, jeton: &str, code: &str, sens: SensReponse, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueReponseParLien, RepoError> {
        let Some(compte) = self.compte(jeton).await? else { return Ok(IssueReponseParLien::Absent) };
        let emp = empreinte(jeton);
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let Some(v) = verrouiller(&mut tx, &compte, &emp).await? else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueReponseParLien::Absent);
        };
        let Some(e) = vu(&v, aujourd_hui) else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueReponseParLien::Absent);
        };
        if !e.vaut() {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueReponseParLien::NeVautPlus(e));
        }
        let essais = u32::try_from(v.code_essais).unwrap_or(u32::MAX);
        let en_cours = match (&v.code_empreinte, v.code_expire_le) {
            (Some(_), Some(x)) => Some(CodeEnCours { expire_le: x.timestamp(), essais }),
            _ => None,
        };
        if let Err(refus) = essai_permis(en_cours.as_ref(), maintenant) {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueReponseParLien::Code(refus));
        }
        if !self.hacheur.verifier(code, v.code_empreinte.as_deref()).await {
            // L'essai faux est compté, et validé : le refus n'efface pas le compteur.
            sqlx::query("UPDATE lien_document SET code_essais = code_essais + 1 WHERE compte_id = $1::uuid AND empreinte = $2")
                .bind(&compte)
                .bind(&emp)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
            tx.commit().await.map_err(erreur_depot)?;
            return Ok(IssueReponseParLien::Code(apres_echec(essais.saturating_add(1))));
        }
        let adresse = adresse_figee(&v.instantane).ok_or_else(|| RepoError("code servi sans adresse figée".into()))?;
        let t = instant(maintenant);
        let n = sqlx::query(
            "UPDATE devis SET etat = $3, version = version + 1, modifie_le = $4 \
             WHERE compte_id = $1::uuid AND id = $2::uuid AND etat = 'envoye' AND version = $5",
        )
        .bind(&compte)
        .bind(&v.devis_id)
        .bind(sens.etat().cle())
        .bind(t)
        .bind(v.version)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?
        .rows_affected();
        if n != 1 {
            return Err(RepoError("le devis verrouillé a changé pendant la réponse : rien n'est écrit".into()));
        }
        sqlx::query(
            "INSERT INTO reponse_devis (compte_id, document_id, reponse, notee_le, notee_par, adresse_code, version_devis) \
             VALUES ($1::uuid, $2::uuid, $3, $4, 'client', $5, $6)",
        )
        .bind(&compte)
        .bind(&v.document)
        .bind(sens.cle())
        .bind(t)
        .bind(&adresse)
        .bind(v.version)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        sqlx::query("UPDATE lien_document SET code_empreinte = NULL, code_expire_le = NULL, code_essais = 0 WHERE compte_id = $1::uuid AND empreinte = $2")
            .bind(&compte)
            .bind(&emp)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let lu = LiensDocumentSqlx::new(self.pool.clone()).lire(jeton, UsageDuLien::Acceptation).await?.ok_or_else(|| RepoError("devis répondu illisible".into()))?;
        Ok(IssueReponseParLien::Faite(lu))
    }
}
