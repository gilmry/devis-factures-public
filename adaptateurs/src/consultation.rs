//! Persistance du lien de consultation d'un document émis (story 5.7, ADR-019), SQL écrit à la main.
//!
//! Même table que le lien d'acceptation (`lien_document`, **globale**), usage `consultation` : la
//! route ouverte au client la lit par l'empreinte du jeton, dans l'accès de plateforme énuméré
//! ([`AccesPlateforme::LienDocument`]), avant de connaître le compte ; le document se lit ensuite
//! dans la **transaction du propriétaire** de ce compte (politique par ligne de `document_emis`).
//!
//! Tirer un lien : dans la transaction du propriétaire, le document émis est lu (son type, son
//! état : la règle du domaine est rejouée sous la transaction), la ligne du lien est créée ou
//! remplacée (empreinte, dates, compteur des fichiers remis à zéro : l'ancien jeton cesse de valoir),
//! et une ligne `trace_remise` de voie « lien » est écrite — tout ou rien. Le compteur des fichiers
//! s'incrémente dans la transaction qui le vérifie, la ligne verrouillée : c'est la seule écriture
//! que l'accès de plateforme `lien_document` fasse.
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use coeur::commun::DateCalendaire;
use domaine::consultation::{consultation_permise, fichier_permis, DocumentParLien, DocumentVise, FichiersComptes, IssueFichier, IssueTirage, LienEnCours, LiensDeConsultation};
use domaine::lien::UsageDuLien;
use domaine::rendu::DocumentsARemettre;
use domaine::RepoError;
use sqlx::PgPool;

use crate::jetons::{empreinte, forme_valide, nouveau_secret};
use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::rendu::DocumentsARemettreSqlx;
use crate::sonde::erreur_depot;
use crate::temps::instant;

pub struct LiensDeConsultationSqlx {
    pool: PgPool,
}

impl LiensDeConsultationSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const USAGE: &str = "consultation";

fn jour(d: DateCalendaire) -> Result<NaiveDate, RepoError> {
    NaiveDate::parse_from_str(&d.to_string(), "%Y-%m-%d").map_err(|_| RepoError("date illisible".into()))
}

fn date(d: NaiveDate) -> Result<DateCalendaire, RepoError> {
    DateCalendaire::analyser(&d.to_string()).map_err(|_| RepoError("date illisible".into()))
}

/// Durée de validité d'un lien de consultation : `DF_LIEN_CONSULTATION_DUREE_J` (jours), 30 par
/// défaut (ADR-019, question R20) ; une valeur illisible, nulle ou de plus de dix ans garde le défaut.
pub fn validite_jours() -> u32 {
    lire_borne(std::env::var("DF_LIEN_CONSULTATION_DUREE_J").ok().as_deref(), domaine::consultation::VALIDITE_JOURS_DEFAUT, 3660)
}

/// Fichiers fabriqués au plus par lien et par fenêtre de 24 heures :
/// `DF_LIEN_CONSULTATION_FICHIERS_PAR_JOUR`, 20 par défaut (ADR-019, point 4) ; une valeur
/// illisible, nulle ou de plus de 1 000 garde le défaut.
pub fn fichiers_par_fenetre() -> u32 {
    lire_borne(
        std::env::var("DF_LIEN_CONSULTATION_FICHIERS_PAR_JOUR").ok().as_deref(),
        domaine::consultation::FICHIERS_PAR_FENETRE_DEFAUT,
        1000,
    )
}

/// Un entier de 1 à `max` ; toute autre valeur (absente, vide, signe, virgule, zéro, trop grande)
/// garde le défaut : un réglage mal écrit ne desserre jamais une borne en silence.
pub fn lire_borne(brut: Option<&str>, defaut: u32, max: u32) -> u32 {
    brut.map(str::trim).filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())).and_then(|t| t.parse::<u32>().ok()).filter(|n| (1..=max).contains(n)).unwrap_or(defaut)
}

impl LiensDeConsultation for LiensDeConsultationSqlx {
    async fn viser(&self, compte: &str, facture: &str, avoir: Option<&str>) -> Result<DocumentVise, RepoError> {
        let Ok(facture) = uuid::Uuid::parse_str(facture) else { return Ok(DocumentVise::Absent) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, Option<String>)> = sqlx::query_as("SELECT etat, document_id::text FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&c)
            .bind(facture.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let issue = match lu {
            None => DocumentVise::Absent,
            Some((etat, _)) if etat == "brouillon" => DocumentVise::Brouillon,
            Some((_, None)) => return Err(RepoError("facture émise sans document".into())),
            Some((_, Some(de_la_facture))) => {
                let vise: Option<(String, String, String)> = match avoir {
                    None => sqlx::query_as("SELECT id::text, type_document, etat FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
                        .bind(&c)
                        .bind(&de_la_facture)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(erreur_depot)?,
                    Some(a) => match uuid::Uuid::parse_str(a) {
                        Err(_) => None,
                        Ok(a) => sqlx::query_as(
                            "SELECT id::text, type_document, etat FROM document_emis \
                             WHERE compte_id = $1::uuid AND id = $2::uuid AND document_origine = $3::uuid AND type_document = 'avoir'",
                        )
                        .bind(&c)
                        .bind(a.to_string())
                        .bind(&de_la_facture)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(erreur_depot)?,
                    },
                };
                match vise {
                    None => DocumentVise::Absent,
                    Some((document, type_document, etat)) => DocumentVise::Emis { document, type_document, etat },
                }
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn tirer(&self, compte: &str, document: &str, valable_jusqu_au: DateCalendaire, maintenant: i64) -> Result<IssueTirage, RepoError> {
        let Ok(document) = uuid::Uuid::parse_str(document) else { return Ok(IssueTirage::Absent) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, String)> = sqlx::query_as("SELECT type_document, etat FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&c)
            .bind(document.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((type_document, etat)) = lu else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueTirage::Absent);
        };
        if let Err(refus) = consultation_permise(&type_document, &etat) {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueTirage::Refuse(refus));
        }
        let jeton = nouveau_secret();
        sqlx::query(
            "INSERT INTO lien_document (id, compte_id, document_id, usage, empreinte, cree_le, valable_jusqu_au) VALUES ($1::uuid, $2::uuid, $3::uuid, $4, $5, $6, $7) \
             ON CONFLICT (compte_id, document_id, usage) DO UPDATE SET empreinte = EXCLUDED.empreinte, cree_le = EXCLUDED.cree_le, \
             valable_jusqu_au = EXCLUDED.valable_jusqu_au, fichiers_compte = 0, fichiers_depuis = NULL",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&c)
        .bind(document.to_string())
        .bind(USAGE)
        .bind(empreinte(&jeton))
        .bind(instant(maintenant))
        .bind(jour(valable_jusqu_au)?)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        // La trace de la remise par le lien (ADR-019, point 2) : elle survit au remplacement et au
        // retrait du lien ; sans destinataire, sans message de la file.
        sqlx::query("INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, courriel_id, remise_le) VALUES ($1::uuid, $2::uuid, $3::uuid, 'lien', '', NULL, $4)")
            .bind(uuid::Uuid::new_v4().to_string())
            .bind(&c)
            .bind(document.to_string())
            .bind(instant(maintenant))
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueTirage::Tire(jeton))
    }

    async fn retirer(&self, compte: &str, document: &str) -> Result<bool, RepoError> {
        let Ok(document) = uuid::Uuid::parse_str(document) else { return Ok(false) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let n = sqlx::query("DELETE FROM lien_document WHERE compte_id = $1::uuid AND document_id = $2::uuid AND usage = $3")
            .bind(crate::compte::uuid(compte)?)
            .bind(document.to_string())
            .bind(USAGE)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?
            .rows_affected();
        tx.commit().await.map_err(erreur_depot)?;
        Ok(n > 0)
    }

    async fn en_cours(&self, compte: &str, facture: &str) -> Result<Vec<LienEnCours>, RepoError> {
        let Ok(facture) = uuid::Uuid::parse_str(facture) else { return Ok(Vec::new()) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lignes: Vec<(String, bool, DateTime<Utc>, NaiveDate)> = sqlx::query_as(
            "SELECT e.id::text, e.id = f.document_id, l.cree_le, l.valable_jusqu_au FROM brouillon_facture f \
             JOIN document_emis e ON e.compte_id = f.compte_id AND (e.id = f.document_id OR (e.document_origine = f.document_id AND e.type_document = 'avoir')) \
             JOIN lien_document l ON l.compte_id = e.compte_id AND l.document_id = e.id AND l.usage = $3 \
             WHERE f.compte_id = $1::uuid AND f.id = $2::uuid ORDER BY l.cree_le, e.id",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(facture.to_string())
        .bind(USAGE)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lignes
            .into_iter()
            .map(|(document, de_la_facture, cree, fin)| {
                Ok(LienEnCours { avoir: (!de_la_facture).then_some(document), cree_le: cree.to_rfc3339_opts(SecondsFormat::Secs, true), valable_jusqu_au: date(fin)? })
            })
            .collect()
    }

    async fn lire(&self, jeton: &str) -> Result<Option<DocumentParLien>, RepoError> {
        // Une forme étrangère n'interroge pas la base.
        if !forme_valide(jeton) {
            return Ok(None);
        }
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::LienDocument).await?;
        let lien: Option<(String, String, NaiveDate)> = sqlx::query_as("SELECT compte_id::text, document_id::text, valable_jusqu_au FROM lien_document WHERE empreinte = $1 AND usage = $2")
            .bind(empreinte(jeton))
            .bind(UsageDuLien::Consultation.cle())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let Some((compte, document_id, fin)) = lien else { return Ok(None) };
        // Le document, son image figée : par la lecture du rendu, dans la transaction du propriétaire.
        let Some(document) = DocumentsARemettreSqlx::new(self.pool.clone()).document(&compte, &document_id).await? else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, &compte).await?;
        let (emis_le, avoirs): (NaiveDate, i64) = sqlx::query_as(
            "SELECT e.emis_le, (SELECT count(*) FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir' AND a.etat = 'emis') \
             FROM document_emis e WHERE e.compte_id = $1::uuid AND e.id = $2::uuid",
        )
        .bind(&compte)
        .bind(&document_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Some(DocumentParLien { compte, document, emis_le: emis_le.to_string(), avoirs: u32::try_from(avoirs).unwrap_or(u32::MAX), valable_jusqu_au: date(fin)? }))
    }

    async fn compter_fichier(&self, jeton: &str, maintenant: i64, max: u32) -> Result<IssueFichier, RepoError> {
        if !forme_valide(jeton) {
            return Ok(IssueFichier::Absent);
        }
        let emp = empreinte(jeton);
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::LienDocument).await?;
        let ligne: Option<(i32, Option<DateTime<Utc>>)> = sqlx::query_as("SELECT fichiers_compte, fichiers_depuis FROM lien_document WHERE empreinte = $1 AND usage = $2 FOR UPDATE")
            .bind(&emp)
            .bind(USAGE)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let Some((nombre, depuis)) = ligne else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueFichier::Absent);
        };
        let avant = FichiersComptes { depuis: depuis.map(|d| d.timestamp()), nombre: u32::try_from(nombre).unwrap_or(u32::MAX) };
        let Some(apres) = fichier_permis(avant, maintenant, max) else {
            tx.rollback().await.map_err(erreur_depot)?;
            return Ok(IssueFichier::Epuise);
        };
        sqlx::query("UPDATE lien_document SET fichiers_compte = $1, fichiers_depuis = $2 WHERE empreinte = $3 AND usage = $4")
            .bind(i32::try_from(apres.nombre).unwrap_or(i32::MAX))
            .bind(apres.depuis.map(instant))
            .bind(&emp)
            .bind(USAGE)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueFichier::Permis)
    }
}

#[cfg(test)]
mod tests {
    use super::lire_borne;

    #[test] // @happy — absente : le défaut ; posée : prise
    fn happy_defaut_et_valeur() {
        assert_eq!(lire_borne(None, 30, 3660), 30);
        assert_eq!(lire_borne(Some(" 45 "), 30, 3660), 45);
        assert_eq!(lire_borne(Some("1"), 20, 1000), 1);
    }

    #[test] // @negative — illisible, vide, nulle : le défaut
    fn negative_illisible() {
        for v in ["", "  ", "zéro", "0", "-3", "+3", "2,5", "2.5", "1e3"] {
            assert_eq!(lire_borne(Some(v), 30, 3660), 30, "{v:?}");
        }
    }

    #[test] // @edge — la borne haute est comprise, au-delà : le défaut
    fn edge_borne_haute() {
        assert_eq!(lire_borne(Some("3660"), 30, 3660), 3660);
        assert_eq!(lire_borne(Some("3661"), 30, 3660), 30);
        assert_eq!(lire_borne(Some("99999999999999999999"), 30, 3660), 30);
    }

    #[test] // @security — un réglage mal écrit ne desserre jamais la borne des fichiers en silence
    fn security_jamais_desserree() {
        for v in ["100000", "4294967296", "١٢", "20 ; 9999"] {
            assert_eq!(lire_borne(Some(v), 20, 1000), 20, "{v:?}");
        }
    }
}
