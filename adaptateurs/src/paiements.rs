//! Paiements reçus (story 6.6), SQL écrit à la main (ADR-006) : la table `paiement`, en ajout seul
//! (migration 1000), dans la transaction du propriétaire (S0.9) ; chaque requête nomme le compte.
//! La facture est lue par son brouillon (`brouillon_facture`, son état et son document) puis par son
//! instantané (`document_emis`) : profil, monnaie, décimales, net à payer attendu.
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use domaine::factures::EtatDeLaFacture;
use domaine::paiements::{DepotPaiements, DroitNe, FactureAEncaisser, FacturePourPaiement, IssueAjout, NouveauPaiement, Paiement};
use domaine::RepoError;
use sqlx::{PgPool, Postgres, Transaction};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

pub struct DepotPaiementsSqlx {
    pool: PgPool,
}

impl DepotPaiementsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn uuid(s: &str) -> Option<String> {
    uuid::Uuid::parse_str(s).ok().map(|u| u.to_string())
}

/// La facture vue pour l'encaisser, depuis son instantané. `None` : instantané illisible.
pub fn facture_de_l_instantane(document_id: &str, instantane: &str) -> Option<FactureAEncaisser> {
    let i: serde_json::Value = serde_json::from_str(instantane).ok()?;
    let m = &i["montants"];
    Some(FactureAEncaisser {
        document_id: document_id.into(),
        profil: i["profil"]["code"].as_str()?.into(),
        monnaie: m["monnaie"].as_str()?.into(),
        decimales: u8::try_from(m["decimales"].as_i64()?).ok()?,
        // Le net à payer attendu (avec une retenue) ; sans retenue, le total dû (règle de 6.7).
        attendu: m["net_a_payer"].as_i64().or_else(|| m["total_du"].as_i64()),
        total_toutes_taxes: m["total_toutes_taxes"].as_i64(),
    })
}

type Ligne = (String, NaiveDate, i64, String, Option<String>, Option<String>, DateTime<Utc>);

const COLONNES: &str = "id::text, date_paiement, montant, moyen, note, contre_passe::text, enregistre_le";

fn paiement((id, date, montant, moyen, note, contre_passe, le): Ligne) -> Paiement {
    Paiement { id, date: date.to_string(), montant, moyen, note, contre_passe, enregistre_le: le.to_rfc3339_opts(SecondsFormat::Secs, true), droits: Vec::new() }
}

/// Story 6.13 : les droits gardés avec ces paiements, rattachés à chacun.
async fn avec_droits(tx: &mut Transaction<'_, Postgres>, compte: &str, mut paiements: Vec<Paiement>) -> Result<Vec<Paiement>, RepoError> {
    let ids: Vec<String> = paiements.iter().map(|p| p.id.clone()).collect();
    if ids.is_empty() {
        return Ok(paiements);
    }
    let lus: Vec<(String, String, String, i64, Option<String>, String)> = sqlx::query_as(
        "SELECT paiement_id::text, prelevement, libelle, montant, regle_attente, valeurs FROM droit_encaissement \
         WHERE compte_id = $1::uuid AND paiement_id = ANY($2::uuid[]) ORDER BY paiement_id, prelevement",
    )
    .bind(compte)
    .bind(&ids)
    .fetch_all(&mut **tx)
    .await
    .map_err(erreur_depot)?;
    for (paiement, id, libelle, montant, regle_attente, valeurs) in lus {
        if let Some(p) = paiements.iter_mut().find(|p| p.id == paiement) {
            p.droits.push(DroitNe { id, libelle, montant, regle_attente, valeurs });
        }
    }
    Ok(paiements)
}

async fn lister(tx: &mut Transaction<'_, Postgres>, compte: &str, document: &str) -> Result<Vec<Paiement>, RepoError> {
    let lignes: Vec<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid ORDER BY date_paiement, rang"))
        .bind(compte)
        .bind(document)
        .fetch_all(&mut **tx)
        .await
        .map_err(erreur_depot)?;
    avec_droits(tx, compte, lignes.into_iter().map(paiement).collect()).await
}

/// 6.4 : verrouille la facture du document (comme l'émission d'un avoir) et dit si ses avoirs émis
/// couvrent tout son total dû.
async fn couverte_sous_verrou(tx: &mut Transaction<'_, Postgres>, c: &str, document: &str) -> Result<bool, RepoError> {
    let lu: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT e.total_du FROM brouillon_facture f JOIN document_emis e ON e.compte_id = f.compte_id AND e.id = f.document_id \
         WHERE f.compte_id = $1::uuid AND f.document_id = $2::uuid FOR UPDATE OF f",
    )
    .bind(c)
    .bind(document)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erreur_depot)?;
    let Some(Some(total_du)) = lu else { return Ok(false) };
    let avoirs = crate::avoirs::totaux_des_avoirs(&mut **tx, c, document).await?;
    Ok(!avoirs.is_empty() && avoirs.iter().filter_map(|(t, _)| *t).sum::<i64>() >= total_du)
}

/// N12 : l'attendu de la facture moins celui de ses avoirs émis.
async fn apres_avoirs(tx: &mut Transaction<'_, Postgres>, c: &str, mut f: FactureAEncaisser) -> Result<FactureAEncaisser, RepoError> {
    let avoirs = crate::avoirs::totaux_des_avoirs(&mut **tx, c, &f.document_id).await?;
    f.attendu = domaine::avoirs::attendu_apres_avoirs(f.attendu, avoirs.into_iter().map(|(t, n)| n.or(t)));
    Ok(f)
}

impl DepotPaiementsSqlx {
    /// Le paiement `id` du compte s'il est celui que la demande rejoue (même document, même somme,
    /// même moyen, même paiement cité) ; sinon `None`.
    async fn rejoue(&self, c: &str, compte: &str, document: &str, id: &str, n: &NouveauPaiement) -> Result<Option<Paiement>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        type Relue = (String, String, NaiveDate, i64, String, Option<String>, Option<String>, DateTime<Utc>);
        let lu: Option<Relue> = sqlx::query_as(&format!("SELECT document_id::text, {COLONNES} FROM paiement WHERE compte_id = $1::uuid AND id = $2::uuid"))
            .bind(c)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let attendu = n.contre_passe.as_deref().and_then(uuid);
        Ok(lu
            .filter(|(d, _, _, montant, moyen, _, cite, _)| d == document && *montant == n.montant && moyen == &n.moyen && cite == &attendu)
            .map(|(_, i, date, montant, moyen, note, cite, le)| paiement((i, date, montant, moyen, note, cite, le))))
    }
}

impl DepotPaiements for DepotPaiementsSqlx {
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourPaiement>, RepoError> {
        let Some(id) = uuid(id) else { return Ok(None) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT f.etat, f.document_id::text, e.instantane FROM brouillon_facture f \
             LEFT JOIN document_emis e ON e.compte_id = f.compte_id AND e.id = f.document_id \
             WHERE f.compte_id = $1::uuid AND f.id = $2::uuid",
        )
        .bind(&c)
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let Some((etat, document, instantane)) = lu else { return Ok(None) };
        let etat = EtatDeLaFacture::lire(&etat).ok_or_else(|| RepoError("état de facture inconnu".into()))?;
        let issue = match (etat, document, instantane) {
            (EtatDeLaFacture::Brouillon, _, _) => FacturePourPaiement::Brouillon,
            (etat, Some(d), Some(i)) => {
                let facture = facture_de_l_instantane(&d, &i).ok_or_else(|| RepoError("instantané de facture illisible".into()))?;
                FacturePourPaiement::Emise { etat, facture: apres_avoirs(&mut tx, &c, facture).await? }
            }
            _ => return Err(RepoError("facture émise sans document".into())),
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Some(issue))
    }

    async fn paiements(&self, compte: &str, document: &str) -> Result<Vec<Paiement>, RepoError> {
        let Some(d) = uuid(document) else { return Ok(Vec::new()) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let p = lister(&mut tx, &c, &d).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(p)
    }

    async fn ajouter(&self, compte: &str, document: &str, monnaie: &str, n: &NouveauPaiement) -> Result<IssueAjout, RepoError> {
        let d = uuid(document).ok_or_else(|| RepoError("identifiant de document illisible".into()))?;
        let id = uuid(&n.id).ok_or_else(|| RepoError("identifiant de paiement illisible".into()))?;
        let date = NaiveDate::parse_from_str(&n.date, "%Y-%m-%d").map_err(|_| RepoError("date de paiement illisible".into()))?;
        let contre_passe = n.contre_passe.as_deref().map(|x| uuid(x).ok_or_else(|| RepoError("paiement cité illisible".into()))).transpose()?;
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        // 6.4 : un paiement (pas une contre-passation) sur une facture couverte par ses avoirs est
        // refusé, sous le verrou de la facture — celui que prend l'émission d'un avoir.
        if contre_passe.is_none() && couverte_sous_verrou(&mut tx, &c, &d).await? {
            return Ok(IssueAjout::FactureCouverte);
        }
        let r = sqlx::query(
            "INSERT INTO paiement (id, compte_id, document_id, date_paiement, montant, monnaie, moyen, note, contre_passe, enregistre_le) \
             VALUES ($1::uuid, $2::uuid, $3::uuid, $4, $5, $6, $7, $8, $9::uuid, $10)",
        )
        .bind(&id)
        .bind(&c)
        .bind(&d)
        .bind(date)
        .bind(n.montant)
        .bind(monnaie)
        .bind(&n.moyen)
        .bind(&n.note)
        .bind(&contre_passe)
        .bind(instant(maintenant()))
        .execute(&mut *tx)
        .await;
        match r {
            Err(sqlx::Error::Database(e)) if e.constraint() == Some("paiement_contre_passe_une_fois") => {
                drop(tx);
                // Rejouée : la contre-passation déjà écrite sous cet identifiant est le même paiement.
                return self.rejoue(&c, compte, &d, &id, n).await.map(|p| p.map_or(IssueAjout::DejaContrePasse, IssueAjout::Ajoute));
            }
            Err(sqlx::Error::Database(e)) if e.constraint() == Some("paiement_pkey") => {
                drop(tx);
                return self.rejoue(&c, compte, &d, &id, n).await.map(|p| p.map_or(IssueAjout::IdentifiantPris, IssueAjout::Ajoute));
            }
            Err(e) => return Err(erreur_depot(e)),
            Ok(_) => {}
        }
        // 6.13 : les droits nés de ce paiement, gardés avec lui, dans la même transaction.
        for d in &n.droits {
            sqlx::query("INSERT INTO droit_encaissement (compte_id, paiement_id, prelevement, libelle, montant, regle_attente, valeurs) VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7)")
                .bind(&c)
                .bind(&id)
                .bind(&d.id)
                .bind(&d.libelle)
                .bind(d.montant)
                .bind(&d.regle_attente)
                .bind(&d.valeurs)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
        }
        let lu: Ligne = sqlx::query_as(&format!("SELECT {COLONNES} FROM paiement WHERE compte_id = $1::uuid AND id = $2::uuid"))
            .bind(&c)
            .bind(&id)
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let ajoute = avec_droits(&mut tx, &c, vec![paiement(lu)]).await?.remove(0);
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueAjout::Ajoute(ajoute))
    }
}
