//! Lecture de l'accueil (story 7.1), SQL écrit à la main (ADR-006) : trois requêtes dans **une**
//! transaction du propriétaire (S0.9), donc une vue cohérente et du seul compte posé ; chaque requête
//! nomme en plus le compte. Écrit à neuf.
//!
//! Story 7.2 : les documents émis du compte, chacun avec son devis (état, validité) s'il en a un ; le
//! client est lu **dans l'instantané** (tel qu'il a été figé à l'émission), jamais dans la fiche.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use coeur::commun::DateCalendaire;
use domaine::devis::ClientDuBrouillon;
use domaine::envoi::EtatDuDevis;
use domaine::suivi::{Accueil, BrouillonRecent, ClientRecent, DevisDuDocument, DocumentLu, EncaissementDuDocument, LecturesAccueil, LecturesDocuments, MontantsDuDocument};
use domaine::RepoError;
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

pub struct AccueilSqlx {
    pool: PgPool,
}

impl AccueilSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type Brouillon = (String, Option<String>, Option<String>, i64, DateTime<Utc>);

impl LecturesAccueil for AccueilSqlx {
    async fn accueil(&self, compte: &str, combien: usize) -> Result<Accueil, RepoError> {
        let limite = i64::try_from(combien).unwrap_or(i64::MAX);
        let compte_uuid = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let brouillons: Vec<Brouillon> = sqlx::query_as(
            "SELECT d.id::text, d.client_id::text, c.nom, \
             (SELECT count(*) FROM ligne_devis l WHERE l.compte_id = d.compte_id AND l.devis_id = d.id), d.cree_le \
             FROM devis d LEFT JOIN client c ON c.compte_id = d.compte_id AND c.id = d.client_id \
             WHERE d.compte_id = $1::uuid AND d.etat = 'brouillon' ORDER BY d.cree_le DESC, d.id LIMIT $2",
        )
        .bind(&compte_uuid)
        .bind(limite)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let clients: Vec<(String, String)> = sqlx::query_as(
            "SELECT id::text, nom FROM client WHERE compte_id = $1::uuid AND archive_le IS NULL ORDER BY modifie_le DESC, cree_le DESC, lower(nom), id LIMIT $2",
        )
        .bind(&compte_uuid)
        .bind(limite)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let (entreprise_decrite, pays_choisi): (bool, bool) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM entreprise WHERE compte_id = $1::uuid), \
             EXISTS (SELECT 1 FROM entreprise WHERE compte_id = $1::uuid AND pays IS NOT NULL)",
        )
            .bind(&compte_uuid)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Accueil {
            brouillons: brouillons
                .into_iter()
                .map(|(id, client_id, nom, lignes, cree_le)| BrouillonRecent {
                    id,
                    client: match (client_id, nom) {
                        (Some(id), Some(nom)) => Some(ClientDuBrouillon { id, nom }),
                        _ => None,
                    },
                    lignes: usize::try_from(lignes).unwrap_or(0),
                    cree_le: cree_le.to_rfc3339_opts(SecondsFormat::Secs, true),
                })
                .collect(),
            clients: clients.into_iter().map(|(id, nom)| ClientRecent { id, nom }).collect(),
            entreprise_decrite,
            pays_choisi,
            // Story 7.4 : posés par le cas d'usage, depuis la lecture des documents (7.2).
            ..Default::default()
        })
    }
}

/// Story 7.2 : le nom du client tel que l'instantané l'a figé (`parties.client.champs`, paire « nom »).
fn client_de_l_instantane(instantane: &str) -> Option<String> {
    let i: serde_json::Value = serde_json::from_str(instantane).ok()?;
    i["parties"]["client"]["champs"].as_array()?.iter().find(|c| c[0] == "nom").and_then(|c| c[1].as_str().map(str::to_string))
}

type DocumentLigne = (String, String, Option<String>, Option<i64>, NaiveDate, String, Option<String>, Option<String>, Option<NaiveDate>, i64, Option<String>, i64, i64, i64);

/// Story 7.3 : la monnaie et le total dû de l'instantané (`montants`), tels que l'émission les a figés.
fn montants_de_l_instantane(instantane: &str) -> Option<MontantsDuDocument> {
    let i: serde_json::Value = serde_json::from_str(instantane).ok()?;
    let m = &i["montants"];
    Some(MontantsDuDocument { monnaie: m["monnaie"].as_str()?.into(), total_du: m["total_du"].as_i64() })
}

/// Story 6.7 : les documents qui s'encaissent (une facture, une facture d'acompte).
const ENCAISSABLES: [&str; 2] = ["facture", "facture_acompte"];

impl LecturesDocuments for AccueilSqlx {
    async fn documents(&self, compte: &str) -> Result<Vec<DocumentLu>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lus: Vec<DocumentLigne> = sqlx::query_as(
            "SELECT e.id::text, e.type_document, e.serie, e.rang, e.emis_le, e.instantane, d.id::text, d.etat, d.validite, \
             (SELECT COALESCE(sum(p.montant), 0)::bigint FROM paiement p WHERE p.compte_id = e.compte_id AND p.document_id = e.id), \
             (SELECT f.id::text FROM brouillon_facture f WHERE f.compte_id = e.compte_id AND f.document_id = e.id), \
             (SELECT count(*)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir'), \
             (SELECT COALESCE(sum(a.total_du), 0)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir'), \
             (SELECT COALESCE(sum(COALESCE(a.net_a_payer, a.total_du)), 0)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir') \
             FROM document_emis e LEFT JOIN devis d ON d.compte_id = e.compte_id AND d.document_id = e.id \
             WHERE e.compte_id = $1::uuid ORDER BY e.emis_le DESC, e.serie DESC NULLS LAST, e.rang DESC NULLS LAST, e.id",
        )
        .bind(crate::compte::uuid(compte)?)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lus.into_iter()
            .map(|(id, type_document, serie, rang, emis_le, instantane, devis_id, etat, validite, recu, facture_id, avoirs, avoirs_total_du, avoirs_attendu)| {
                let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
                    (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
                    _ => None,
                };
                let devis = match (devis_id, etat) {
                    (Some(id), Some(etat)) => Some(DevisDuDocument {
                        id,
                        etat: EtatDuDevis::lire(&etat).ok_or_else(|| RepoError("état de devis illisible".into()))?,
                        validite: validite.and_then(|v| DateCalendaire::analyser(&v.format("%Y-%m-%d").to_string()).ok()),
                    }),
                    _ => None,
                };
                // Story 6.7 : l'attendu se lit dans l'instantané (comme pour noter un paiement), le reçu
                // se somme ; rien n'est gardé.
                let encaissement = if ENCAISSABLES.contains(&type_document.as_str()) {
                    // N12 et 6.4 : l'attendu après les avoirs émis, la facture couverte dite annulée.
                    let total_du = montants_de_l_instantane(&instantane).and_then(|m| m.total_du);
                    let annulee = avoirs > 0 && total_du.is_some_and(|t| avoirs_total_du >= t);
                    crate::paiements::facture_de_l_instantane(&id, &instantane)
                        .map(|f| EncaissementDuDocument { monnaie: f.monnaie, attendu: f.attendu.map(|a| (a - avoirs_attendu).max(0)), recu, annulee })
                } else {
                    None
                };
                Ok(DocumentLu {
                    id,
                    type_document,
                    reference,
                    client: client_de_l_instantane(&instantane),
                    montants: montants_de_l_instantane(&instantane),
                    emis_le: emis_le.format("%Y-%m-%d").to_string(),
                    devis,
                    encaissement,
                    facture_id,
                })
            })
            .collect()
    }
}
