//! Story 1.5 — la lecture de la copie (port `DonneesCopie`) : toutes les données d'un compte, lues
//! dans **une seule transaction du propriétaire, en lecture seule et répétable**
//! ([`transaction_proprietaire_lecture`]) : un seul instantané de la base, rien de ce qui s'écrit
//! pendant la lecture n'y entre à moitié. Chaque requête filtre aussi le compte (en plus de la
//! politique par ligne forcée). Rien n'est lu des tables globales (compte, sessions, liens), ni de la
//! file des courriels : aucun secret, aucune empreinte de mot de passe ou de jeton n'est atteignable
//! d'ici.
//!
//! Hors de la copie v1 (ajouts facultatifs du format, écart S11V2-E6) : l'image du logo (octets), le
//! réglage de numérotation et les compteurs, les demandes de certification, les échéances de
//! conservation.
use std::collections::HashMap;

use domaine::copie::*;
use domaine::RepoError;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::proprietaire::transaction_proprietaire_lecture;
use crate::sonde::erreur_depot;

pub struct DonneesCopieSqlx {
    pub pool: PgPool,
}

/// Un instant en UTC, ISO 8601 à la seconde (`2026-11-21T09:00:00Z`), comme `Clock::now`.
fn ts(colonne: &str) -> String {
    format!("to_char({colonne} AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')")
}

fn g<'r, T: sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>>(r: &'r PgRow, c: &str) -> Result<T, RepoError> {
    r.try_get(c).map_err(erreur_depot)
}

/// Une somme lue : un entier et sa monnaie ; un prix sans monnaie (jamais écrit ainsi) garde une
/// monnaie vide, et la copie n'en invente pas.
fn somme(u: Option<i64>, monnaie: Option<String>) -> Option<SommeLue> {
    u.map(|u| SommeLue { unites_mineures: u, monnaie: monnaie.unwrap_or_default() })
}

fn exclusions(r: &PgRow) -> Result<Vec<ExclusionCopiee>, RepoError> {
    let p: Vec<String> = g(r, "exclusions_prelevement")?;
    let s: Vec<String> = g(r, "exclusions_sorte")?;
    let m: Vec<String> = g(r, "exclusions_motif")?;
    Ok(p.into_iter().zip(s).zip(m).map(|((prelevement, sorte), motif)| ExclusionCopiee { prelevement, sorte, motif }).collect())
}

async fn lignes(tx: &mut PgConnection, compte: &str, table: &str, parent: &str) -> Result<HashMap<String, Vec<LigneCopiee<SommeLue>>>, RepoError> {
    // `table` et `parent` sont des constantes du code (deux appels ci-dessous), jamais une saisie.
    let sql = format!(
        "SELECT {parent}::text AS parent, rang, designation, quantite::text AS quantite, unite, prix_unitaire, remise, monnaie, traitement, operation \
         FROM {table} WHERE compte_id = $1::uuid ORDER BY {parent}, rang"
    );
    let mut par: HashMap<String, Vec<LigneCopiee<SommeLue>>> = HashMap::new();
    for r in sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)? {
        let monnaie: Option<String> = g(&r, "monnaie")?;
        let rang: i32 = g(&r, "rang")?;
        par.entry(g(&r, "parent")?).or_default().push(LigneCopiee {
            rang: u32::try_from(rang).map_err(|_| RepoError("rang de ligne négatif".into()))?,
            designation: g(&r, "designation")?,
            quantite: g(&r, "quantite")?,
            unite: g(&r, "unite")?,
            prix_unitaire: somme(g(&r, "prix_unitaire")?, monnaie.clone()),
            remise: somme(g(&r, "remise")?, monnaie),
            traitement: g(&r, "traitement")?,
            operation: g(&r, "operation")?,
        });
    }
    Ok(par)
}

async fn entreprise(tx: &mut PgConnection, compte: &str) -> Result<Option<EntrepriseCopiee>, RepoError> {
    let sql = format!(
        "SELECT nom, forme, activite, adresse, ville, telephone, courriel, references_bancaires, pays, regime, declarations, {} AS cree, {} AS modifie \
         FROM entreprise WHERE compte_id = $1::uuid",
        ts("cree_le"),
        ts("modifie_le")
    );
    let Some(r) = sqlx::query(&sql).bind(compte).fetch_optional(&mut *tx).await.map_err(erreur_depot)? else { return Ok(None) };
    Ok(Some(EntrepriseCopiee {
        nom: g(&r, "nom")?,
        forme: g(&r, "forme")?,
        activite: g(&r, "activite")?,
        adresse: g(&r, "adresse")?,
        ville: g(&r, "ville")?,
        telephone: g(&r, "telephone")?,
        courriel: g(&r, "courriel")?,
        references_bancaires: g(&r, "references_bancaires")?,
        pays: g(&r, "pays")?,
        regime: g(&r, "regime")?,
        declarations: g(&r, "declarations")?,
        cree_le: g(&r, "cree")?,
        modifie_le: g(&r, "modifie")?,
    }))
}

async fn identifiants(tx: &mut PgConnection, compte: &str) -> Result<(Vec<IdentifiantCopie>, HashMap<String, Vec<IdentifiantCopie>>), RepoError> {
    let mut entreprise = Vec::new();
    let mut clients: HashMap<String, Vec<IdentifiantCopie>> = HashMap::new();
    let rows = sqlx::query("SELECT client_id::text AS client, type_identifiant, valeur FROM identifiant_legal WHERE compte_id = $1::uuid ORDER BY client_id NULLS FIRST, rang")
        .bind(compte)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    for r in rows {
        let i = IdentifiantCopie { type_identifiant: g(&r, "type_identifiant")?, valeur: g(&r, "valeur")? };
        match g::<Option<String>>(&r, "client")? {
            None => entreprise.push(i),
            Some(c) => clients.entry(c).or_default().push(i),
        }
    }
    Ok((entreprise, clients))
}

async fn clients(tx: &mut PgConnection, compte: &str, mut identifiants: HashMap<String, Vec<IdentifiantCopie>>) -> Result<Vec<ClientCopie>, RepoError> {
    let sql = format!(
        "SELECT id::text AS id, nom, type_client, adresse, ville, telephone, adresse_electronique, notes, qualites, {} AS archive, {} AS cree, {} AS modifie \
         FROM client WHERE compte_id = $1::uuid ORDER BY cree_le, id",
        ts("archive_le"),
        ts("cree_le"),
        ts("modifie_le")
    );
    let rows = sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)?;
    rows.iter()
        .map(|r| {
            let id: String = g(r, "id")?;
            Ok(ClientCopie {
                identifiants: identifiants.remove(&id).unwrap_or_default(),
                id,
                nom: g(r, "nom")?,
                type_client: g(r, "type_client")?,
                adresse: g(r, "adresse")?,
                ville: g(r, "ville")?,
                telephone: g(r, "telephone")?,
                adresse_electronique: g(r, "adresse_electronique")?,
                notes: g(r, "notes")?,
                qualites: g(r, "qualites")?,
                archive_le: g(r, "archive")?,
                cree_le: g(r, "cree")?,
                modifie_le: g(r, "modifie")?,
            })
        })
        .collect()
}

async fn prestations(tx: &mut PgConnection, compte: &str) -> Result<Vec<PrestationCopiee<SommeLue>>, RepoError> {
    let sql = format!(
        "SELECT id::text AS id, designation, unite, prix_unitaire, monnaie, traitement, operation, {} AS cree, {} AS modifie \
         FROM prestation WHERE compte_id = $1::uuid ORDER BY cree_le, id",
        ts("cree_le"),
        ts("modifie_le")
    );
    let rows = sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)?;
    rows.iter()
        .map(|r| {
            Ok(PrestationCopiee {
                id: g(r, "id")?,
                designation: g(r, "designation")?,
                unite: g(r, "unite")?,
                prix_unitaire: somme(g(r, "prix_unitaire")?, g(r, "monnaie")?),
                traitement: g(r, "traitement")?,
                operation: g(r, "operation")?,
                cree_le: g(r, "cree")?,
                modifie_le: g(r, "modifie")?,
            })
        })
        .collect()
}

/// Les brouillons (rien d'émis encore) : devis et factures sans document émis.
async fn brouillons(tx: &mut PgConnection, compte: &str) -> Result<Vec<BrouillonCopie<SommeLue>>, RepoError> {
    let mut lignes_devis = lignes(tx, compte, "ligne_devis", "devis_id").await?;
    let mut lignes_factures = lignes(tx, compte, "ligne_brouillon_facture", "facture_id").await?;
    let commun = format!("id::text AS id, client_id::text AS client, notes, conditions, exclusions_prelevement, exclusions_sorte, exclusions_motif, version, {} AS cree, {} AS modifie", ts("cree_le"), ts("modifie_le"));
    let sql = format!(
        "SELECT 'devis' AS sorte, {commun}, validite::text AS validite, NULL::text AS echeance, NULL::text AS origine, cree_le AS tri FROM devis WHERE compte_id = $1::uuid AND document_id IS NULL \
         UNION ALL \
         SELECT type_document, {commun}, NULL::text, echeance::text, devis_origine::text, cree_le FROM brouillon_facture WHERE compte_id = $1::uuid AND document_id IS NULL \
         ORDER BY tri, id"
    );
    let rows = sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)?;
    rows.iter()
        .map(|r| {
            let id: String = g(r, "id")?;
            let sorte: String = g(r, "sorte")?;
            let lignes = if sorte == "devis" { lignes_devis.remove(&id) } else { lignes_factures.remove(&id) }.unwrap_or_default();
            let version: i64 = g(r, "version")?;
            Ok(BrouillonCopie {
                lignes,
                id,
                type_document: sorte,
                client_id: g(r, "client")?,
                validite: g(r, "validite")?,
                echeance: g(r, "echeance")?,
                notes: g(r, "notes")?,
                conditions: g(r, "conditions")?,
                exclusions: exclusions(r)?,
                devis_origine: g(r, "origine")?,
                version: u64::try_from(version).map_err(|_| RepoError("version négative".into()))?,
                cree_le: g(r, "cree")?,
                modifie_le: g(r, "modifie")?,
            })
        })
        .collect()
}

async fn paiements(tx: &mut PgConnection, compte: &str) -> Result<HashMap<String, Vec<PaiementCopie<SommeLue>>>, RepoError> {
    let mut droits: HashMap<String, Vec<DroitCopie<SommeLue>>> = HashMap::new();
    let rows = sqlx::query(
        "SELECT d.paiement_id::text AS paiement, d.prelevement, d.libelle, d.montant, p.monnaie, d.regle_attente, d.valeurs \
         FROM droit_encaissement d JOIN paiement p ON p.id = d.paiement_id AND p.compte_id = d.compte_id \
         WHERE d.compte_id = $1::uuid ORDER BY d.paiement_id, d.prelevement",
    )
    .bind(compte)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    for r in rows {
        droits.entry(g(&r, "paiement")?).or_default().push(DroitCopie {
            prelevement: g(&r, "prelevement")?,
            libelle: g(&r, "libelle")?,
            montant: SommeLue { unites_mineures: g(&r, "montant")?, monnaie: g(&r, "monnaie")? },
            regle_attente: g(&r, "regle_attente")?,
            valeurs: g(&r, "valeurs")?,
        });
    }
    let sql = format!(
        "SELECT id::text AS id, document_id::text AS document, date_paiement::text AS date, montant, monnaie, moyen, note, contre_passe::text AS contre_passe, {} AS enregistre \
         FROM paiement WHERE compte_id = $1::uuid ORDER BY rang",
        ts("enregistre_le")
    );
    let mut par: HashMap<String, Vec<PaiementCopie<SommeLue>>> = HashMap::new();
    for r in sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)? {
        let id: String = g(&r, "id")?;
        par.entry(g(&r, "document")?).or_default().push(PaiementCopie {
            droits: droits.remove(&id).unwrap_or_default(),
            id,
            date: g(&r, "date")?,
            montant: SommeLue { unites_mineures: g(&r, "montant")?, monnaie: g(&r, "monnaie")? },
            moyen: g(&r, "moyen")?,
            note: g(&r, "note")?,
            contre_passe: g(&r, "contre_passe")?,
            enregistre_le: g(&r, "enregistre")?,
        });
    }
    Ok(par)
}

async fn remises(tx: &mut PgConnection, compte: &str) -> Result<HashMap<String, Vec<RemiseCopiee>>, RepoError> {
    let sql = format!("SELECT id::text AS id, document_id::text AS document, voie, destinataire, {} AS remise FROM trace_remise WHERE compte_id = $1::uuid ORDER BY remise_le, id", ts("remise_le"));
    let mut par: HashMap<String, Vec<RemiseCopiee>> = HashMap::new();
    for r in sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)? {
        par.entry(g(&r, "document")?).or_default().push(RemiseCopiee { id: g(&r, "id")?, voie: g(&r, "voie")?, destinataire: g(&r, "destinataire")?, remise_le: g(&r, "remise")? });
    }
    Ok(par)
}

async fn reponses(tx: &mut PgConnection, compte: &str) -> Result<HashMap<String, ReponseCopiee>, RepoError> {
    let sql = format!("SELECT document_id::text AS document, reponse, {} AS notee, notee_par, adresse_code, version_devis FROM reponse_devis WHERE compte_id = $1::uuid", ts("notee_le"));
    let mut par = HashMap::new();
    for r in sqlx::query(&sql).bind(compte).fetch_all(&mut *tx).await.map_err(erreur_depot)? {
        let v: Option<i64> = g(&r, "version_devis")?;
        par.insert(
            g(&r, "document")?,
            ReponseCopiee { reponse: g(&r, "reponse")?, notee_le: g(&r, "notee")?, notee_par: g(&r, "notee_par")?, adresse_code: g(&r, "adresse_code")?, version_devis: v.and_then(|v| u64::try_from(v).ok()) },
        );
    }
    Ok(par)
}

async fn documents(tx: &mut PgConnection, compte: &str) -> Result<Vec<DocumentCopie<SommeLue>>, RepoError> {
    let mut paiements = paiements(tx, compte).await?;
    let mut remises = remises(tx, compte).await?;
    let mut reponses = reponses(tx, compte).await?;
    let rows = sqlx::query(
        "SELECT e.id::text AS id, e.type_document, e.etat, COALESCE(d.etat, f.etat) AS suivi, COALESCE(d.id, f.id)::text AS origine, \
                e.serie, e.rang, e.emis_le::text AS emis_le, e.document_origine::text AS document_origine, e.client::text AS client, \
                e.fuseau, e.base_des_fuseaux, e.profil_code, e.profil_revision, e.profil_empreinte, e.coeur_version, e.coeur_empreinte, \
                e.conservation_mois, e.instantane, e.empreinte_contenu, e.logo \
         FROM document_emis e \
         LEFT JOIN devis d ON d.compte_id = e.compte_id AND d.document_id = e.id \
         LEFT JOIN brouillon_facture f ON f.compte_id = e.compte_id AND f.document_id = e.id \
         WHERE e.compte_id = $1::uuid ORDER BY e.emis_le, e.serie NULLS LAST, e.rang NULLS LAST, e.id",
    )
    .bind(compte)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    let mut docs = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: String = g(r, "id")?;
        let serie: Option<String> = g(r, "serie")?;
        let rang: Option<i64> = g(r, "rang")?;
        let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
            (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
            _ => None,
        };
        let logo = match g::<Option<String>>(r, "logo")?.map(|l| l.trim().to_string()) {
            None => None,
            Some(e) => Some(crate::logo::image_figee_dans(tx, compte, &e).await?.ok_or_else(|| RepoError("le document cite une image qui n'est pas figée".into()))?),
        };
        let revision: i32 = g(r, "profil_revision")?;
        let conservation: Option<i32> = g(r, "conservation_mois")?;
        docs.push(DocumentCopie {
            paiements: paiements.remove(&id).unwrap_or_default(),
            remises: remises.remove(&id).unwrap_or_default(),
            reponse: reponses.remove(&id),
            type_document: g(r, "type_document")?,
            etat_emission: g(r, "etat")?,
            etat_suivi: g(r, "suivi")?,
            origine_id: g(r, "origine")?,
            reference,
            emis_le: g(r, "emis_le")?,
            document_origine: g(r, "document_origine")?,
            client: g(r, "client")?,
            fuseau: g(r, "fuseau")?,
            base_des_fuseaux: g(r, "base_des_fuseaux")?,
            profil_code: g(r, "profil_code")?,
            profil_revision: u32::try_from(revision).map_err(|_| RepoError("révision de profil négative".into()))?,
            profil_empreinte: g::<String>(r, "profil_empreinte")?.trim().to_string(),
            coeur_version: g(r, "coeur_version")?,
            coeur_empreinte: g::<String>(r, "coeur_empreinte")?.trim().to_string(),
            conservation_mois: conservation.and_then(|c| u32::try_from(c).ok()),
            instantane: g(r, "instantane")?,
            empreinte_contenu: g::<String>(r, "empreinte_contenu")?.trim().to_string(),
            logo,
            id,
        });
    }
    Ok(docs)
}

impl DonneesCopie for DonneesCopieSqlx {
    async fn lire(&self, compte: &str) -> Result<DonneesDuCompte<SommeLue>, RepoError> {
        let mut tx = transaction_proprietaire_lecture(&self.pool, compte).await?;
        let compte = crate::compte::uuid(compte)?;
        let entreprise = entreprise(&mut tx, &compte).await?;
        let (identifiants_legaux, des_clients) = identifiants(&mut tx, &compte).await?;
        let clients = clients(&mut tx, &compte, des_clients).await?;
        let prestations = prestations(&mut tx, &compte).await?;
        let brouillons = brouillons(&mut tx, &compte).await?;
        let documents_emis = documents(&mut tx, &compte).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(DonneesDuCompte { entreprise, identifiants_legaux, clients, prestations, brouillons, documents_emis })
    }
}
