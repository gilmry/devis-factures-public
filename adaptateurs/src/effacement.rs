//! Effacer à l'échéance (story 1.7, ADR-017, points 4 à 6), SQL écrit à la main (ADR-006) : **une
//! transaction par compte**, tout ou rien.
//!
//! La transaction est ouverte par un **accès de plateforme énuméré**
//! ([`AccesPlateforme::EffacementAEcheance`]) : il liste les comptes fermés (`compte`, table
//! globale), écrit `journal_effacement` (table globale, que lui seul écrit) et efface la ligne
//! `compte` avec le dernier document. **Le compte y est posé** (`df.compte`) : les tables du
//! propriétaire ne montrent que ses lignes.
//!
//! Le programme ne décide pas seul : il **emprunte le seul chemin de suppression** que les
//! déclencheurs d'ajout seul laissent ouvert (compte fermé, lendemain de la plus tardive des
//! échéances, ligne plus citée). « Échu » est lu dans la base, à sa date du jour en temps universel
//! (celle que la fonction `ajout_seul` compare) ; si le programme se trompait, la base refuserait
//! et la transaction du compte ne ferait rien.
//!
//! Ordre (point 6) : lignes rattachées (`droit_encaissement` avant `paiement`, les contre-passations
//! avant les paiements qu'elles citent, `certification`, `trace_remise`, `reponse_devis`,
//! `image_document`), puis les documents, citants d'abord, chacun laissant sa ligne de journal ; puis
//! leurs échéances ; puis les images plus citées ; enfin, sans document restant, la ligne du compte.
use chrono::NaiveDate;
use domaine::effacement::{plan, BilanCompte, DocumentConserve, EffacementsAEcheance};
use domaine::fermeture::Echeance;
use domaine::RepoError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::compte::uuid;
use crate::fermeture::{date, duree_du_profil, jour, jour_au_fuseau};
use crate::proprietaire::{transaction_plateforme, AccesPlateforme};
use crate::sonde::erreur_depot;

/// Les lignes **rattachées** à un document, dans l'ordre où elles s'effacent avant lui. Toutes
/// nomment leur document par `document_id` ; `droit_encaissement`, qui nomme son paiement, et
/// `paiement`, qui peut citer un autre paiement, sont effacés avant, à part.
pub const RATTACHEES: &[&str] = &["certification", "trace_remise", "reponse_devis", "image_document"];

/// La table **jamais effacée** : ni à la fermeture, ni à l'échéance. Elle est globale, sans colonne
/// `compte_id` : elle n'entre dans aucune des deux listes de la fermeture.
pub const JAMAIS_EFFACEE: &str = "journal_effacement";

/// La date du jour de la base en temps universel : celle que les déclencheurs comparent.
const JOUR_DE_LA_BASE: &str = "(CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date";

pub struct EffacementsSqlx {
    pool: PgPool,
}

impl EffacementsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type Ligne = (String, Option<String>, String, String, String, Option<NaiveDate>, Option<i32>, Option<NaiveDate>, bool);

/// Ouvre la transaction d'un compte : accès de plateforme de la tâche, le compte posé.
pub async fn ouvrir(pool: &PgPool, compte_id: &str) -> Result<Transaction<'static, Postgres>, RepoError> {
    let id = uuid(compte_id)?;
    let mut tx = transaction_plateforme(pool, AccesPlateforme::EffacementAEcheance).await?;
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(&id).execute(&mut *tx).await.map_err(erreur_depot)?;
    Ok(tx)
}

/// Le passage d'un compte, **dans la transaction donnée** (ouverte par [`ouvrir`]) : rien n'est
/// validé ici. Abandonnée, la transaction n'a rien fait ; c'est ce que la reprise après un arrêt
/// retrouve.
pub async fn effacer_dans(tx: &mut Transaction<'static, Postgres>, compte_id: &str, maintenant: i64) -> Result<BilanCompte, RepoError> {
    let id = uuid(compte_id)?;
    // La ligne du compte verrouillée : deux passages simultanés ne se croisent pas.
    let etat: Option<String> = sqlx::query_scalar("SELECT etat FROM compte WHERE id = $1::uuid FOR UPDATE").bind(&id).fetch_optional(&mut **tx).await.map_err(erreur_depot)?;
    if etat.as_deref() != Some("ferme") {
        return Ok(BilanCompte::default());
    }
    let lignes: Vec<Ligne> = sqlx::query_as(&format!(
        "SELECT d.id::text, d.document_origine::text, d.type_document::text, d.profil_code::text, d.fuseau, e.echeance, e.duree_mois, e.depart, \
         COALESCE(e.echeance < {JOUR_DE_LA_BASE}, false) \
         FROM document_emis d LEFT JOIN LATERAL (SELECT c.echeance, c.duree_mois, c.depart FROM echeance_conservation c \
             WHERE c.compte_id = d.compte_id AND c.document_id = d.id ORDER BY c.echeance DESC, c.duree_mois DESC LIMIT 1) e ON true \
         WHERE d.compte_id = $1::uuid ORDER BY d.emis_le, d.id"
    ))
    .bind(&id)
    .fetch_all(&mut **tx)
    .await
    .map_err(erreur_depot)?;

    let mut documents = Vec::with_capacity(lignes.len());
    for (document, cite, _, profil_code, fuseau, echeance, duree_mois, depart, echu) in &lignes {
        let ecrite = match (echeance, duree_mois, depart) {
            (Some(e), Some(m), Some(d)) => Some(Echeance { echeance: date(*e)?, duree_mois: u32::try_from(*m).map_err(|_| RepoError("durée hors bornes".into()))?, depart: date(*d)? }),
            _ => None,
        };
        // P11 relue au jour du passage, au fuseau que le document a figé.
        let duree_du_jour = duree_du_profil(profil_code, jour_au_fuseau(fuseau, maintenant)?).map(|(mois, _)| mois);
        documents.push(DocumentConserve { id: document.clone(), cite: cite.clone(), echeance: ecrite, echu: *echu, duree_du_jour });
    }
    let plan = plan(&documents);

    for (document, nouvelle) in &plan.a_allonger {
        let Some((_, _, _, profil_code, fuseau, ..)) = lignes.iter().find(|l| &l.0 == document) else { continue };
        let calculee_le = jour_au_fuseau(fuseau, maintenant)?;
        let Some((_, revision)) = duree_du_profil(profil_code, calculee_le) else { continue };
        sqlx::query(
            "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
             VALUES ($1::uuid, $2::uuid, $3::uuid, $4, $5, $6, $7, $8, $9)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(document)
        .bind(jour(nouvelle.echeance)?)
        .bind(i32::try_from(nouvelle.duree_mois).map_err(|_| RepoError("durée hors bornes".into()))?)
        .bind(jour(nouvelle.depart)?)
        .bind(profil_code)
        .bind(i32::try_from(revision).map_err(|_| RepoError("révision hors bornes".into()))?)
        .bind(jour(calculee_le)?)
        .execute(&mut **tx)
        .await
        .map_err(erreur_depot)?;
    }
    if plan.a_effacer.is_empty() {
        return Ok(BilanCompte { documents_effaces: 0, echeances_allongees: u32::try_from(plan.a_allonger.len()).unwrap_or(u32::MAX), compte_efface: false });
    }

    // 1. Les lignes rattachées de tous les documents à effacer.
    for document in &plan.a_effacer {
        for requete in [
            "DELETE FROM droit_encaissement WHERE compte_id = $1::uuid AND paiement_id IN (SELECT p.id FROM paiement p WHERE p.compte_id = $1::uuid AND p.document_id = $2::uuid)",
            "DELETE FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid AND contre_passe IS NOT NULL",
            "DELETE FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid",
        ] {
            sqlx::query(requete).bind(&id).bind(document).execute(&mut **tx).await.map_err(erreur_depot)?;
        }
        for table in RATTACHEES {
            // Le nom vient de la liste ci-dessus, jamais d'une entrée.
            sqlx::query(&format!("DELETE FROM {table} WHERE compte_id = $1::uuid AND document_id = $2::uuid")).bind(&id).bind(document).execute(&mut **tx).await.map_err(erreur_depot)?;
        }
    }
    // 2. Les documents, citants d'abord ; chacun laisse sa ligne au journal (aucun contenu).
    for document in &plan.a_effacer {
        let Some((_, _, type_document, _, _, Some(echeance), ..)) = lignes.iter().find(|l| &l.0 == document) else {
            return Err(RepoError("document à effacer sans échéance".into()));
        };
        sqlx::query(&format!("INSERT INTO journal_effacement (compte, document, type_document, echeance, efface_le) VALUES ($1::uuid, $2::uuid, $3, $4, {JOUR_DE_LA_BASE})"))
            .bind(&id)
            .bind(document)
            .bind(type_document)
            .bind(echeance)
            .execute(&mut **tx)
            .await
            .map_err(erreur_depot)?;
        let efface = sqlx::query("DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&id).bind(document).execute(&mut **tx).await.map_err(erreur_depot)?;
        if efface.rows_affected() != 1 {
            return Err(RepoError("document à effacer introuvable".into()));
        }
    }
    // 3. Leurs échéances (la base ne les laisse partir qu'une fois le document disparu).
    for document in &plan.a_effacer {
        sqlx::query("DELETE FROM echeance_conservation WHERE compte_id = $1::uuid AND document_id = $2::uuid").bind(&id).bind(document).execute(&mut **tx).await.map_err(erreur_depot)?;
    }
    // 4. Les images figées que plus aucun document n'imprime.
    sqlx::query(
        "DELETE FROM image_emise i WHERE i.compte_id = $1::uuid \
         AND NOT EXISTS (SELECT 1 FROM image_document c WHERE c.compte_id = i.compte_id AND c.empreinte = i.empreinte)",
    )
    .bind(&id)
    .execute(&mut **tx)
    .await
    .map_err(erreur_depot)?;
    // 5. Plus aucun document : la ligne du compte, et son adresse de contact, partent aussi.
    let restent: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&id).fetch_one(&mut **tx).await.map_err(erreur_depot)?;
    let compte_efface = restent == 0;
    if compte_efface {
        sqlx::query("DELETE FROM compte WHERE id = $1::uuid").bind(&id).execute(&mut **tx).await.map_err(erreur_depot)?;
    }
    Ok(BilanCompte {
        documents_effaces: u32::try_from(plan.a_effacer.len()).unwrap_or(u32::MAX),
        echeances_allongees: u32::try_from(plan.a_allonger.len()).unwrap_or(u32::MAX),
        compte_efface,
    })
}

impl EffacementsAEcheance for EffacementsSqlx {
    async fn comptes_fermes(&self) -> Result<Vec<String>, RepoError> {
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::EffacementAEcheance).await?;
        let comptes: Vec<String> = sqlx::query_scalar("SELECT id::text FROM compte WHERE etat = 'ferme' ORDER BY ferme_le, id").fetch_all(&mut *tx).await.map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(comptes)
    }

    async fn effacer_echus(&self, compte_id: &str, maintenant: i64) -> Result<BilanCompte, RepoError> {
        if uuid(compte_id).is_err() {
            return Ok(BilanCompte::default());
        }
        let mut tx = ouvrir(&self.pool, compte_id).await?;
        let bilan = effacer_dans(&mut tx, compte_id, maintenant).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(bilan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fermeture::{EFFACEES, GARDEES};

    #[test] // @happy — toute table gardée à la fermeture a son tour dans l'effacement à l'échéance
    fn happy_chaque_table_gardee_a_son_tour() {
        let a_part = ["document_emis", "paiement", "droit_encaissement", "image_emise", "echeance_conservation"];
        for t in GARDEES {
            assert!(RATTACHEES.contains(t) != a_part.contains(t), "{t} : ni rattachée ni traitée à part");
        }
        assert_eq!(RATTACHEES.len() + a_part.len(), GARDEES.len());
    }

    #[test] // @negative — un identifiant qui n'en est pas un : refusé avant toute requête
    fn negative_identifiant_illisible() {
        assert!(uuid("pas-un-identifiant").is_err());
        assert!(uuid("' OR 1=1 --").is_err());
    }

    #[test] // @edge — les lignes rattachées nomment toutes leur document ; le droit et le paiement passent avant, à part
    fn edge_rattachees_sans_droit_ni_paiement() {
        assert!(!RATTACHEES.contains(&"droit_encaissement") && !RATTACHEES.contains(&"paiement"));
        assert!(RATTACHEES.iter().all(|t| t.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')), "un nom de table, rien d'autre");
    }

    #[test] // @security — le journal n'est ni effacé ni gardé « avec le compte » : il ne s'efface jamais ; la date comparée est celle de la base
    fn security_journal_hors_des_listes() {
        assert!(!EFFACEES.contains(&JAMAIS_EFFACEE) && !GARDEES.contains(&JAMAIS_EFFACEE) && !RATTACHEES.contains(&JAMAIS_EFFACEE));
        assert!(crate::proprietaire::tables_globales().iter().any(|(t, _)| *t == JAMAIS_EFFACEE), "déclarée globale, avec sa raison");
        assert!(JOUR_DE_LA_BASE.contains("CURRENT_TIMESTAMP") && JOUR_DE_LA_BASE.contains("UTC"));
    }
}
