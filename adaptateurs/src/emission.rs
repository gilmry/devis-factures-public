//! Persistance des documents émis (S0.19), SQL écrit à la main (ADR-006). Table `document_emis`
//! **en ajout seul** (la base refuse toute modification et toute suppression hors du seul chemin de
//! l'ADR-017 : migration 0300) ; compteur `compteur_numero` verrouillé dans la transaction de
//! l'émission (G3). Tables du propriétaire : chaque opération ouvre une transaction du propriétaire.
//!
//! L'émission, dans **une** transaction : la ligne du compteur de la série est posée si elle manque,
//! puis **verrouillée** (`SELECT … FOR UPDATE`) ; le scellement est appelé sous le verrou avec le rang
//! suivant ; refusé, la transaction est abandonnée (aucune référence consommée) ; sinon le document
//! est inséré et le compteur avance. Une date antérieure à la dernière émission de la série, ou un
//! numéro qui ne suit pas le compteur, abandonne tout (erreur de dépôt). Story S4 : dans la même
//! transaction, le logo du jour est figé dans `image_emise` (s'il n'y est pas déjà) et le document
//! reçoit sa ligne `image_document`.
use chrono::NaiveDate;
use coeur::commun::DateCalendaire;
use domaine::emission::{DepotDocumentsEmis, DocumentEmis, DocumentRelu, RefusEmission};
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

fn naive(d: DateCalendaire) -> NaiveDate {
    NaiveDate::from_ymd_opt(i32::from(d.annee()), u32::from(d.mois()), u32::from(d.jour())).expect("date calendaire valide")
}

fn identifiant(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de document illisible".into()))
}

pub struct DepotDocumentsEmisSqlx {
    pool: PgPool,
}

impl DepotDocumentsEmisSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Insère le document scellé dans la transaction donnée (S4 y ajoutera le logo figé).
pub(crate) async fn inserer(tx: &mut sqlx::PgConnection, compte: &str, doc: &DocumentEmis) -> Result<(), RepoError> {
    sqlx::query(
        "INSERT INTO document_emis (id, compte_id, type_document, etat, serie, rang, document_origine, client, emis_le, \
         conservation_mois, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, \
         coeur_empreinte, monnaie, total_du, net_a_payer, logo, instantane, empreinte_contenu) \
         VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7::uuid, $8::uuid, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, \
         $20, $21, $22, $23)",
    )
    .bind(doc.id().as_str())
    .bind(crate::compte::uuid(compte)?)
    .bind(doc.type_document().cle())
    .bind(doc.etat().cle())
    .bind(doc.numero().map(|n| n.serie.clone()))
    .bind(doc.numero().map(|n| n.rang as i64))
    .bind(doc.document_origine().map(|i| i.as_str().to_string()))
    .bind(doc.client().map(|i| i.as_str().to_string()))
    .bind(naive(doc.emis_le()))
    .bind(doc.conservation_mois().map(|m| m as i32))
    .bind(doc.fuseau())
    .bind(doc.base_des_fuseaux())
    .bind(doc.profil_code())
    .bind(doc.profil_revision() as i32)
    .bind(doc.profil_empreinte())
    .bind(&doc.coeur().version)
    .bind(&doc.coeur().empreinte)
    .bind(doc.monnaie())
    .bind(doc.total_du())
    .bind(doc.net_a_payer())
    .bind(doc.logo())
    .bind(doc.instantane())
    .bind(doc.empreinte_contenu())
    .execute(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    Ok(())
}

/// Le corps de l'émission, **dans la transaction donnée** (S0.19 ; story 4.7 : l'envoi d'un devis le
/// joue dans sa propre transaction, après avoir verrouillé le devis). Compteur posé puis verrouillé,
/// réglage de la numérotation relu sous le verrou, `sceller` appelé avec le rang suivant, document
/// inséré, logo figé, compteur avancé. Un refus de sceller est rendu tel quel : **rien n'est écrit,
/// l'appelant abandonne la transaction** ; aucun `commit` ici.
pub(crate) async fn emettre_dans<F>(tx: &mut sqlx::PgConnection, compte: &str, serie: &str, logo: Option<&domaine::logo::Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
where
    F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
{
    let c = crate::compte::uuid(compte)?;
    sqlx::query("INSERT INTO compteur_numero (compte_id, serie, dernier) VALUES ($1::uuid, $2, 0) ON CONFLICT (compte_id, serie) DO NOTHING")
        .bind(&c)
        .bind(serie)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    let (dernier, derniere_date): (i64, Option<NaiveDate>) =
        sqlx::query_as("SELECT dernier, dernier_emis_le FROM compteur_numero WHERE compte_id = $1::uuid AND serie = $2 FOR UPDATE")
            .bind(&c)
            .bind(serie)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
    let suivant = u64::try_from(dernier).map_err(|_| RepoError("compteur illisible".into()))? + 1;
    // Story 2.3 : le réglage de la numérotation, lu sous le verrou du compteur (et sous un verrou
    // partagé de sa ligne) ; la série demandée doit porter le préfixe en ligne pour son type,
    // sinon le réglage a changé entre-temps : refus, rien n'est consommé.
    let (type_cle, prefixe_demande) = serie.split_once(':').map_or((serie, None), |(t, p)| (t, Some(p)));
    let prefixe_en_ligne = crate::numerotation::prefixe_sous_le_verrou(&mut *tx, compte, type_cle).await?;
    if prefixe_en_ligne.as_deref() != prefixe_demande {
        return Ok(Err(RefusEmission::Profil("le réglage de la numérotation a changé pendant l'émission : rien n'est émis, réessayez".into())));
    }
    let doc = match sceller(suivant) {
        Ok(d) => d,
        Err(refus) => return Ok(Err(refus)),
    };
    if derniere_date.is_some_and(|d| naive(doc.emis_le()) < d) {
        return Err(RepoError("émission datée avant la dernière émission de la série : rien n'est écrit".into()));
    }
    let rang = match doc.numero() {
        Some(n) if n.rang != suivant || n.serie != serie => return Err(RepoError("numéro hors du compteur verrouillé : rien n'est écrit".into())),
        Some(n) => n.rang as i64,
        None => dernier,
    };
    inserer(&mut *tx, compte, &doc).await?;
    // Story S4 : le logo du jour, figé (une ligne par image distincte) et cité par le document.
    match (logo, doc.logo()) {
        (None, None) => {}
        (Some(l), Some(e)) if l.empreinte == e => {
            sqlx::query(
                "INSERT INTO image_emise (compte_id, empreinte, type_image, octets) VALUES ($1::uuid, $2, $3, $4) \
                 ON CONFLICT (compte_id, empreinte) DO NOTHING",
            )
            .bind(&c)
            .bind(&l.empreinte)
            .bind(l.type_image.mime())
            .bind(&l.octets)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
            sqlx::query("INSERT INTO image_document (compte_id, document_id, empreinte) VALUES ($1::uuid, $2::uuid, $3)")
                .bind(&c)
                .bind(doc.id().as_str())
                .bind(&l.empreinte)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
        }
        _ => return Err(RepoError("le document ne cite pas le logo figé avec lui : rien n'est écrit".into())),
    }
    sqlx::query("UPDATE compteur_numero SET dernier = $3, dernier_emis_le = $4 WHERE compte_id = $1::uuid AND serie = $2")
        .bind(&c)
        .bind(serie)
        .bind(rang)
        .bind(naive(doc.emis_le()))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    Ok(Ok(doc))
}

impl DepotDocumentsEmis for DepotDocumentsEmisSqlx {
    async fn emettre<F>(&self, compte: &str, serie: &str, logo: Option<&domaine::logo::Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let issue = emettre_dans(&mut tx, compte, serie, logo, sceller).await?;
        match issue {
            Ok(_) => tx.commit().await.map_err(erreur_depot)?,
            Err(_) => tx.rollback().await.map_err(erreur_depot)?,
        }
        Ok(issue)
    }

    async fn lire(&self, compte: &str, id: &str) -> Result<Option<DocumentRelu>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        type Ligne = (String, String, Option<String>, Option<i64>, NaiveDate, Option<i32>, Option<String>, String, String, String, String, Option<String>);
        let l: Option<Ligne> = sqlx::query_as(
            "SELECT id::text, type_document, serie, rang, emis_le, conservation_mois, client::text, instantane, empreinte_contenu, \
             coeur_version, coeur_empreinte, logo FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(identifiant(id)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(l.map(|(id, t, serie, rang, emis_le, conservation, client, instantane, empreinte, cv, ce, logo)| DocumentRelu {
            id,
            type_document: t,
            serie,
            rang: rang.map(|r| r as u64),
            emis_le: emis_le.to_string(),
            conservation_mois: conservation.map(|m| m as u32),
            client,
            instantane,
            empreinte_contenu: empreinte.trim().to_string(),
            coeur_version: cv,
            coeur_empreinte: ce.trim().to_string(),
            logo: logo.map(|l| l.trim().to_string()),
        }))
    }
}

/// Story 4.7 (R6) : le compte a-t-il émis un document ? (Le pays ne se change plus après.)
impl domaine::envoi::DocumentsDuCompte for DepotDocumentsEmisSqlx {
    async fn a_emis(&self, compte: &str) -> Result<bool, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let (oui,): (bool,) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM document_emis WHERE compte_id = $1::uuid)")
            .bind(crate::compte::uuid(compte)?)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(oui)
    }
}
