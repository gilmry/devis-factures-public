//! Persistance des brouillons de devis (stories 4.1 et 4.2), SQL écrit à la main (ADR-006). Tables
//! `devis` et `ligne_devis` du propriétaire : chaque opération ouvre une **transaction du
//! propriétaire** (S0.9) ; chaque requête nomme en plus le compte (architecture, « Concurrence »).
//!
//! **Un brouillon et ses lignes s'enregistrent dans une seule transaction** (architecture, Couche 3) :
//! l'en-tête puis ses lignes, en une instruction (`UNNEST`) ; une erreur sur une ligne annule tout.
//! Écritures sûres (S0.12) : insertion `ON CONFLICT DO NOTHING`, remplacement `WHERE version =
//! $depuis` (les lignes sont alors réécrites), zéro ligne touchée distingué par une relecture. La
//! lecture joint la fiche du client : le brouillon montre toujours la fiche à jour (4.1). Les
//! horodatages sont posés par le service, à la microseconde (ordre des brouillons). Écrit à neuf.
//! Story 6.2 : le même dépôt tient les brouillons de facture ([`DepotDevisSqlx::factures`], [`FACTURES`]).

use std::collections::HashMap;

use chrono::{DateTime, SecondsFormat, Utc};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, ClientDuBrouillon, Exclusion, LecturesDevis, LigneDevis, MontantDeLigne, Suppression, SuppressionDevis};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

/// Les tables d'une sorte de brouillon (story 6.2) : le brouillon de devis (`devis`, `ligne_devis`,
/// date de validité) et le brouillon de facture (`brouillon_facture`, `ligne_brouillon_facture`, date
/// d'échéance) se lisent et s'écrivent par le même SQL ; seuls les noms changent. Des constantes, jamais
/// une saisie.
pub struct Tables {
    pub entete: &'static str,
    pub lignes: &'static str,
    /// Colonne des lignes qui cite l'en-tête.
    pub parent: &'static str,
    /// Colonne de la date portée (validité, échéance).
    pub date: &'static str,
}

pub const DEVIS: Tables = Tables { entete: "devis", lignes: "ligne_devis", parent: "devis_id", date: "validite" };
pub const FACTURES: Tables = Tables { entete: "brouillon_facture", lignes: "ligne_brouillon_facture", parent: "facture_id", date: "echeance" };

impl Tables {
    fn colonnes(&self) -> String {
        format!("d.id::text, d.client_id::text, d.{}::text, d.notes, d.conditions, d.version, d.cree_le, d.modifie_le, c.nom, d.exclusions_prelevement, d.exclusions_sorte, d.exclusions_motif", self.date)
    }
    fn depuis(&self) -> String {
        format!("FROM {} d LEFT JOIN client c ON c.compte_id = d.compte_id AND c.id = d.client_id", self.entete)
    }
    fn colonnes_ligne(&self) -> String {
        format!("{}::text, rang, designation, quantite::text, unite, prix_unitaire, remise, monnaie, traitement, operation", self.parent)
    }
}

type Entete = (String, Option<String>, Option<String>, Option<String>, Option<String>, i64, DateTime<Utc>, DateTime<Utc>, Option<String>, Vec<String>, Vec<String>, Vec<String>);
type Ligne = (String, i32, String, String, Option<String>, Option<i64>, Option<i64>, Option<String>, Option<String>, Option<String>);


fn uuid(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de brouillon illisible".into()))
}

fn horodatage(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn version(v: Version) -> Result<i64, RepoError> {
    i64::try_from(v.valeur()).map_err(|_| RepoError("version hors bornes".into()))
}

fn ligne_relue(l: Ligne) -> Result<LigneDevis, RepoError> {
    let (_, _, designation, quantite, unite, prix, remise, monnaie, traitement, operation) = l;
    let q = QuantiteExacte::analyser(&quantite).map_err(|_| RepoError("quantité illisible".into()))?;
    let montant = |u: Option<i64>| u.zip(monnaie.clone()).map(|(u, m)| MontantDeLigne::relu(u, m));
    Ok(LigneDevis::relue(designation, q, unite).avec_prix(montant(prix), montant(remise)).avec_traitement(traitement, operation))
}

fn en_ligne(e: Entete, lignes: Vec<LigneDevis>) -> Result<BrouillonEnLigne, RepoError> {
    let (id, client_id, validite, notes, conditions, version, cree_le, modifie_le, nom, prelevements, sortes, motifs) = e;
    let exclusions = prelevements.into_iter().zip(sortes).zip(motifs).map(|((prelevement, sorte), motif)| Exclusion { prelevement, sorte, motif }).collect();
    let validite = validite.map(|d| DateCalendaire::analyser(&d)).transpose().map_err(|_| RepoError("validité illisible".into()))?;
    let version = Version::depuis(u64::try_from(version).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))?;
    let client = match (&client_id, nom) {
        (Some(c), Some(nom)) => Some(ClientDuBrouillon { id: c.clone(), nom }),
        _ => None,
    };
    let brouillon = BrouillonDeDevis::relu(client_id, lignes, validite, notes, conditions).avec_exclusions(exclusions);
    Ok(BrouillonEnLigne { id, brouillon: Versionnee { donnee: brouillon, version }, client, cree_le: horodatage(cree_le), modifie_le: horodatage(modifie_le) })
}

async fn relire(t: &Tables, tx: &mut PgConnection, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
    let e: Option<Entete> = sqlx::query_as(&format!("SELECT {} {} WHERE d.compte_id = $1::uuid AND d.id = $2::uuid", t.colonnes(), t.depuis()))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    let Some(e) = e else { return Ok(None) };
    let lignes: Vec<Ligne> = sqlx::query_as(
        &format!("SELECT {} FROM {} WHERE compte_id = $1::uuid AND {} = $2::uuid ORDER BY rang", t.colonnes_ligne(), t.lignes, t.parent),
    )
    .bind(crate::compte::uuid(compte)?)
    .bind(uuid(id)?)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    let lignes = lignes.into_iter().map(ligne_relue).collect::<Result<Vec<_>, _>>()?;
    en_ligne(e, lignes).map(Some)
}

/// Story 4.11 : écrit les exclusions déclarées d'un brouillon (trois tableaux alignés).
async fn ecrire_exclusions(t: &Tables, tx: &mut PgConnection, compte: &str, id: &str, b: &BrouillonDeDevis) -> Result<(), RepoError> {
    let e = b.exclusions();
    sqlx::query(&format!("UPDATE {} SET exclusions_prelevement = $3, exclusions_sorte = $4, exclusions_motif = $5 WHERE compte_id = $1::uuid AND id = $2::uuid", t.entete))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .bind(e.iter().map(|x| x.prelevement.clone()).collect::<Vec<_>>())
        .bind(e.iter().map(|x| x.sorte.clone()).collect::<Vec<_>>())
        .bind(e.iter().map(|x| x.motif.clone()).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    Ok(())
}

/// Écrit les lignes d'un brouillon, dans leur ordre, en une instruction.
async fn ecrire_lignes(t: &Tables, tx: &mut PgConnection, compte: &str, id: &str, b: &BrouillonDeDevis) -> Result<(), RepoError> {
    let n = b.lignes().len();
    let rangs: Vec<i32> = (0..n).map(|r| i32::try_from(r).unwrap_or(i32::MAX)).collect();
    let designations: Vec<String> = b.lignes().iter().map(|l| l.designation().to_string()).collect();
    let quantites: Vec<String> = b.lignes().iter().map(|l| l.quantite().to_string()).collect();
    let unites: Vec<Option<String>> = b.lignes().iter().map(|l| l.unite().map(str::to_string)).collect();
    let prix: Vec<Option<i64>> = b.lignes().iter().map(|l| l.prix().map(MontantDeLigne::unites)).collect();
    let remises: Vec<Option<i64>> = b.lignes().iter().map(|l| l.remise().map(MontantDeLigne::unites)).collect();
    let monnaies: Vec<Option<String>> = b.lignes().iter().map(|l| l.prix().map(|p| p.monnaie().to_string())).collect();
    let traitements: Vec<Option<String>> = b.lignes().iter().map(|l| l.traitement().map(str::to_string)).collect();
    let operations: Vec<Option<String>> = b.lignes().iter().map(|l| l.operation().map(str::to_string)).collect();
    sqlx::query(&format!(
        "INSERT INTO {} (compte_id, {}, rang, designation, quantite, unite, prix_unitaire, remise, monnaie, traitement, operation) \
         SELECT $1::uuid, $2::uuid, t.rang, t.designation, t.quantite::numeric, t.unite, t.prix, t.remise, t.monnaie, t.traitement, t.operation \
         FROM UNNEST($3::int[], $4::text[], $5::text[], $6::text[], $7::bigint[], $8::bigint[], $9::text[], $10::text[], $11::text[]) \
         AS t(rang, designation, quantite, unite, prix, remise, monnaie, traitement, operation)",
        t.lignes, t.parent
    ))
    .bind(crate::compte::uuid(compte)?)
    .bind(uuid(id)?)
    .bind(rangs)
    .bind(designations)
    .bind(quantites)
    .bind(unites)
    .bind(prix)
    .bind(remises)
    .bind(monnaies)
    .bind(traitements)
    .bind(operations)
    .execute(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    Ok(())
}

pub struct DepotDevisSqlx {
    pool: PgPool,
    t: &'static Tables,
}

impl DepotDevisSqlx {
    /// Les brouillons de devis.
    pub fn new(pool: PgPool) -> Self {
        Self { pool, t: &DEVIS }
    }

    /// Story 6.2 : les brouillons de facture, mêmes règles, leurs tables.
    pub fn factures(pool: PgPool) -> Self {
        Self { pool, t: &FACTURES }
    }
}

impl DepotVersionne<BrouillonDeDevis> for DepotDevisSqlx {
    async fn inserer_si_absente(&self, compte: &str, id: &str, b: &BrouillonDeDevis) -> Result<Insertion<BrouillonDeDevis>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let maintenant = Utc::now();
        let inseree: Option<i64> = sqlx::query_scalar(&format!(
            "INSERT INTO {} (id, compte_id, client_id, etat, {}, notes, conditions, version, cree_le, modifie_le) \
             VALUES ($1::uuid, $2::uuid, $3::uuid, 'brouillon', $4::date, $5, $6, 1, $7, $7) ON CONFLICT (compte_id, id) DO NOTHING RETURNING version",
            self.t.entete, self.t.date
        ))
        .bind(uuid(id)?)
        .bind(crate::compte::uuid(compte)?)
        .bind(b.client())
        .bind(b.validite().map(|d| d.to_string()))
        .bind(b.notes())
        .bind(b.conditions())
        .bind(maintenant)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match inseree {
            Some(_) => {
                ecrire_lignes(self.t, &mut tx, compte, id, b).await?;
                ecrire_exclusions(self.t, &mut tx, compte, id, b).await?;
                Insertion::Inseree(Versionnee { donnee: b.clone(), version: Version::initiale() })
            }
            None => {
                let deja = relire(self.t, &mut tx, compte, id).await?.ok_or_else(|| RepoError("brouillon ni inséré ni relu".into()))?;
                Insertion::DejaLa(deja.brouillon)
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, b: &BrouillonDeDevis) -> Result<Remplacement<BrouillonDeDevis>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(&format!(
            "UPDATE {} SET client_id = $3::uuid, {} = $4::date, notes = $5, conditions = $6, version = $8, modifie_le = $9 \
             WHERE compte_id = $1::uuid AND id = $2::uuid AND version = $7 AND etat = 'brouillon' RETURNING version",
            self.t.entete, self.t.date
        ))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .bind(b.client())
        .bind(b.validite().map(|d| d.to_string()))
        .bind(b.notes())
        .bind(b.conditions())
        .bind(version(depuis)?)
        .bind(version(suivante)?)
        .bind(Utc::now())
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => {
                sqlx::query(&format!("DELETE FROM {} WHERE compte_id = $1::uuid AND {} = $2::uuid", self.t.lignes, self.t.parent))
                    .bind(crate::compte::uuid(compte)?)
                    .bind(uuid(id)?)
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                ecrire_lignes(self.t, &mut tx, compte, id, b).await?;
                ecrire_exclusions(self.t, &mut tx, compte, id, b).await?;
                Remplacement::Remplacee(Versionnee { donnee: b.clone(), version: suivante })
            }
            None => match relire(self.t, &mut tx, compte, id).await? {
                Some(en_ligne) => Remplacement::Perimee(en_ligne.brouillon),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

impl LecturesDevis for DepotDevisSqlx {
    async fn lister(&self, compte: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let entetes: Vec<Entete> = sqlx::query_as(&format!("SELECT {} {} WHERE d.compte_id = $1::uuid ORDER BY d.cree_le DESC, d.id", self.t.colonnes(), self.t.depuis()))
            .bind(crate::compte::uuid(compte)?)
            .fetch_all(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let lignes: Vec<Ligne> = sqlx::query_as(
            &format!("SELECT {} FROM {} WHERE compte_id = $1::uuid ORDER BY {}, rang", self.t.colonnes_ligne(), self.t.lignes, self.t.parent),
        )
        .bind(crate::compte::uuid(compte)?)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let mut par_devis: HashMap<String, Vec<LigneDevis>> = HashMap::new();
        for l in lignes {
            par_devis.entry(l.0.clone()).or_default().push(ligne_relue(l)?);
        }
        entetes.into_iter().map(|e| { let l = par_devis.remove(&e.0).unwrap_or_default(); en_ligne(e, l) }).collect()
    }

    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        if uuid(id).is_err() {
            return Ok(None);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let l = relire(self.t, &mut tx, compte, id).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(l)
    }
}

impl SuppressionDevis for DepotDevisSqlx {
    /// Story 4.2 : `DELETE … WHERE version = $depuis` (ses lignes partent avec lui, en cascade) ; zéro
    /// ligne touchée distingué par une relecture (modifié ailleurs, ou absent).
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Suppression, RepoError> {
        if uuid(id).is_err() {
            return Ok(Suppression::Absent);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let supprime: Option<String> = sqlx::query_scalar(&format!("DELETE FROM {} WHERE compte_id = $1::uuid AND id = $2::uuid AND version = $3 AND etat = 'brouillon' RETURNING id::text", self.t.entete))
            .bind(crate::compte::uuid(compte)?)
            .bind(uuid(id)?)
            .bind(version(depuis)?)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let issue = match supprime {
            Some(_) => Suppression::Supprime,
            None => match relire(self.t, &mut tx, compte, id).await? {
                Some(en_ligne) => Suppression::Perimee(en_ligne.brouillon),
                None => Suppression::Absent,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}
