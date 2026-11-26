//! Persistance des fiches client (stories 3.1 à 3.3), SQL écrit à la main (ADR-006). Table `client`
//! du propriétaire : chaque opération ouvre une **transaction du propriétaire** (S0.9) qui pose le
//! compte ; la politique forcée de la table est la seconde barrière, chaque requête nomme en plus le
//! compte (architecture, « Concurrence » : `… WHERE id = … AND compte_id = …`).
//!
//! Écritures sûres (S0.12, ADR-009) : l'insertion est `INSERT … ON CONFLICT DO NOTHING` (deux
//! créations au même instant sous le même identifiant : une seule ligne) ; le remplacement est
//! `UPDATE … WHERE version = $depuis` (deux enregistrements depuis la même version : un seul passe),
//! zéro ligne touchée étant distingué par une relecture (périmée ou absente). Écrit à neuf.
//!
//! Story 3.5 (FR-025) : chaque écriture d'une fiche écrit aussi sa **clé pliée** (`nom_cle`, voir
//! [`plier`]) ; la recherche plie le texte de la même façon et le cherche comme une suite de
//! caractères (`%`, `_` et `\` échappés), dans la transaction du propriétaire. Les fiches d'avant 3.5
//! reçoivent leur clé par la tâche de démarrage [`completer_cles`], en accès de plateforme énuméré.
//!
//! Story 3.7 (FR-027) : `archive_le` (migration 0700) distingue un client archivé ; retirer et
//! rétablir sont chacun **une** transaction du propriétaire qui lit la fiche en la verrouillant
//! (`FOR UPDATE`), vérifie sa version, puis écrit. « Cité par un document » se lit sur `devis`
//! (brouillon ou devis émis), sur `brouillon_facture` (6.2) et sur `document_emis.client` (S0.19). Le verrou de la fiche et la clé
//! étrangère de `devis` ordonnent un retrait et un rattachement au même instant.

use chrono::{DateTime, SecondsFormat, Utc};
use domaine::clients::{ClientEnLigne, FicheClient, LecturesClients, RechercheClients, Retablissement, Retrait, RetraitClients, TypeDeClient};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;
use sqlx::{PgConnection, PgPool};

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::{instant, maintenant};

/// Le pliage de la recherche (architecture, « Clients : chercher, retirer ») : le texte décomposé
/// (NFKD), ses marques diacritiques retirées, en minuscules, espaces de tête et de fin retirés,
/// espaces intérieurs réduits à un. **Limite nommée** : une lettre qui ne se décompose pas (lettre à
/// crochet, par exemple) reste distincte de sa voisine.
pub fn plier(texte: &str) -> String {
    let sans_marques: String = texte.to_lowercase().nfkd().filter(|c| !is_combining_mark(*c)).collect();
    sans_marques.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Le texte cherché comme une suite de caractères : `\`, `%` et `_` échappés pour `LIKE … ESCAPE '\'`.
fn echapper(texte: &str) -> String {
    let mut s = String::with_capacity(texte.len());
    for c in texte.chars() {
        if matches!(c, '\\' | '%' | '_') {
            s.push('\\');
        }
        s.push(c);
    }
    s
}

const COLONNES: &str = "id::text, nom, type_client, adresse, ville, telephone, adresse_electronique, notes, version, archive_le";

type Ligne = (String, String, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, i64, Option<DateTime<Utc>>);

fn en_ligne(l: Ligne) -> Result<ClientEnLigne, RepoError> {
    let (id, nom, type_client, adresse, ville, telephone, adresse_electronique, notes, version, archive_le) = l;
    let type_client = TypeDeClient::parse(&type_client).ok_or_else(|| RepoError("type de client illisible".into()))?;
    let version = Version::depuis(u64::try_from(version).unwrap_or(0)).map_err(|_| RepoError("version illisible".into()))?;
    let donnee = FicheClient::relue(nom, type_client, adresse, ville, telephone, adresse_electronique, notes);
    let archive_le = archive_le.map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true));
    Ok(ClientEnLigne { id, fiche: Versionnee { donnee, version }, archive_le })
}

/// Un identifiant de fiche bien formé (UUID), lié en texte et converti par la base (`::uuid`).
fn uuid(id: &str) -> Result<String, RepoError> {
    uuid::Uuid::parse_str(id).map(|u| u.to_string()).map_err(|_| RepoError("identifiant de fiche illisible".into()))
}

async fn relire(tx: &mut PgConnection, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
    let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM client WHERE compte_id = $1::uuid AND id = $2::uuid"))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(en_ligne).transpose()
}

pub struct DepotClientsSqlx {
    pool: PgPool,
}

impl DepotClientsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DepotVersionne<FicheClient> for DepotClientsSqlx {
    async fn inserer_si_absente(&self, compte: &str, id: &str, f: &FicheClient) -> Result<Insertion<FicheClient>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let t = instant(maintenant());
        let inseree: Option<i64> = sqlx::query_scalar(
            "INSERT INTO client (id, compte_id, nom, type_client, adresse, ville, telephone, adresse_electronique, notes, version, cree_le, modifie_le, nom_cle) \
             VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8, $9, 1, $10, $10, $11) ON CONFLICT (compte_id, id) DO NOTHING RETURNING version",
        )
        .bind(uuid(id)?)
        .bind(crate::compte::uuid(compte)?)
        .bind(f.nom())
        .bind(f.type_client().as_str())
        .bind(f.adresse())
        .bind(f.ville())
        .bind(f.telephone())
        .bind(f.adresse_electronique())
        .bind(f.notes())
        .bind(t)
        .bind(plier(f.nom()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match inseree {
            Some(_) => Insertion::Inseree(Versionnee { donnee: f.clone(), version: Version::initiale() }),
            None => {
                let deja = relire(&mut tx, compte, id).await?.ok_or_else(|| RepoError("fiche ni insérée ni relue".into()))?;
                Insertion::DejaLa(deja.fiche)
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, f: &FicheClient) -> Result<Remplacement<FicheClient>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let suivante = depuis.suivante().map_err(|_| RepoError("version épuisée".into()))?;
        let touchee: Option<i64> = sqlx::query_scalar(
            "UPDATE client SET nom = $3, type_client = $4, adresse = $5, ville = $6, telephone = $7, adresse_electronique = $8, notes = $9, \
             version = $11, modifie_le = $12, nom_cle = $13 WHERE compte_id = $1::uuid AND id = $2::uuid AND version = $10 RETURNING version",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .bind(f.nom())
        .bind(f.type_client().as_str())
        .bind(f.adresse())
        .bind(f.ville())
        .bind(f.telephone())
        .bind(f.adresse_electronique())
        .bind(f.notes())
        .bind(i64::try_from(depuis.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
        .bind(i64::try_from(suivante.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
        .bind(instant(maintenant()))
        .bind(plier(f.nom()))
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = match touchee {
            Some(_) => Remplacement::Remplacee(Versionnee { donnee: f.clone(), version: suivante }),
            None => match relire(&mut tx, compte, id).await? {
                Some(en_ligne) => Remplacement::Perimee(en_ligne.fiche),
                None => Remplacement::Absente,
            },
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

impl LecturesClients for DepotClientsSqlx {
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lignes: Vec<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM client WHERE compte_id = $1::uuid ORDER BY lower(nom), nom, id"))
            .bind(crate::compte::uuid(compte)?)
            .fetch_all(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lignes.into_iter().map(en_ligne).collect()
    }

    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        if uuid(id).is_err() {
            return Ok(None);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let l = relire(&mut tx, compte, id).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(l)
    }
}

impl RechercheClients for DepotClientsSqlx {
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize, archives: bool) -> Result<Vec<ClientEnLigne>, RepoError> {
        let plie = plier(texte);
        if plie.is_empty() {
            return Ok(Vec::new());
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lignes: Vec<Ligne> = sqlx::query_as(&format!(
            "SELECT {COLONNES} FROM client WHERE compte_id = $1::uuid AND nom_cle <> '' \
             AND nom_cle LIKE '%' || $2 || '%' ESCAPE '\\' AND (archive_le IS NOT NULL) = $4 ORDER BY nom_cle, id LIMIT $3"
        ))
        .bind(crate::compte::uuid(compte)?)
        .bind(echapper(&plie))
        .bind(i64::try_from(au_plus).unwrap_or(i64::MAX))
        .bind(archives)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lignes.into_iter().map(en_ligne).collect()
    }
}

/// La fiche lue **en la verrouillant** (story 3.7) : un rattachement au même instant attend la fin
/// de la transaction (la clé étrangère de `devis` prend un verrou partagé sur la fiche).
async fn verrouiller(tx: &mut PgConnection, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
    let l: Option<Ligne> = sqlx::query_as(&format!("SELECT {COLONNES} FROM client WHERE compte_id = $1::uuid AND id = $2::uuid FOR UPDATE"))
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .fetch_optional(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    l.map(en_ligne).transpose()
}

/// Story 3.7 : la fiche passe à la version suivante, `archive_le` posé (archiver) ou vidé (rétablir).
async fn changer_archive(tx: &mut PgConnection, compte: &str, en_ligne: &ClientEnLigne, archiver: bool) -> Result<ClientEnLigne, RepoError> {
    let suivante = en_ligne.fiche.version.suivante().map_err(|_| RepoError("version épuisée".into()))?;
    let t = instant(maintenant());
    sqlx::query("UPDATE client SET archive_le = $3, version = $4, modifie_le = $5 WHERE compte_id = $1::uuid AND id = $2::uuid")
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(&en_ligne.id)?)
        .bind(archiver.then_some(t))
        .bind(i64::try_from(suivante.valeur()).map_err(|_| RepoError("version hors bornes".into()))?)
        .bind(t)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    relire(tx, compte, &en_ligne.id).await?.ok_or_else(|| RepoError("fiche écrite puis introuvable".into()))
}

impl RetraitClients for DepotClientsSqlx {
    async fn retirer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Retrait, RepoError> {
        if uuid(id).is_err() {
            return Ok(Retrait::Absent);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let Some(fiche) = verrouiller(&mut tx, compte, id).await? else { return Ok(Retrait::Absent) };
        if fiche.fiche.version != depuis {
            return Ok(Retrait::Perime(fiche));
        }
        let cite: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM devis WHERE compte_id = $1::uuid AND client_id = $2::uuid) \
             OR EXISTS (SELECT 1 FROM brouillon_facture WHERE compte_id = $1::uuid AND client_id = $2::uuid) \
             OR EXISTS (SELECT 1 FROM document_emis WHERE compte_id = $1::uuid AND client = $2::uuid)",
        )
        .bind(crate::compte::uuid(compte)?)
        .bind(uuid(id)?)
        .fetch_one(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let issue = if cite {
            // Déjà archivé : rien à écrire, l'issue est la même.
            let fiche = if fiche.est_archive() { fiche } else { changer_archive(&mut tx, compte, &fiche, true).await? };
            Retrait::Archive(fiche)
        } else {
            sqlx::query("DELETE FROM identifiant_legal WHERE compte_id = $1::uuid AND client_id = $2::uuid")
                .bind(crate::compte::uuid(compte)?)
                .bind(uuid(id)?)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
            sqlx::query("DELETE FROM client WHERE compte_id = $1::uuid AND id = $2::uuid")
                .bind(crate::compte::uuid(compte)?)
                .bind(uuid(id)?)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
            Retrait::Supprime
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn retablir_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Retablissement, RepoError> {
        if uuid(id).is_err() {
            return Ok(Retablissement::Absent);
        }
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let Some(fiche) = verrouiller(&mut tx, compte, id).await? else { return Ok(Retablissement::Absent) };
        let issue = if fiche.fiche.version != depuis {
            Retablissement::Perime(fiche)
        } else if !fiche.est_archive() {
            Retablissement::PasArchive(fiche)
        } else {
            Retablissement::Retabli(changer_archive(&mut tx, compte, &fiche, false).await?)
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }
}

/// Tâche de démarrage de la recherche (story 3.5) : complète la clé pliée des fiches qui n'en ont
/// pas (créées avant 3.5), **par paquets**, chaque paquet dans sa transaction, en accès de plateforme
/// énuméré (`CleDeRecherche`). Elle n'écrit que `nom_cle` (ni la version, ni la date de
/// modification), ne réécrit pas une clé déjà posée (idempotente), et supporte un arrêt : ce qui est
/// validé reste, le reste se fait au démarrage suivant. Chaque fiche n'est visitée qu'une fois par
/// passage (parcours par clé), même celle dont le nom se plie en rien. `paquets_max` borne le passage
/// (tests : arrêt au milieu). Rend le nombre de clés écrites.
pub async fn completer_cles(pool: &PgPool, paquet: i64, paquets_max: Option<usize>) -> Result<usize, RepoError> {
    let mut apres: (String, String) = (String::from("00000000-0000-0000-0000-000000000000"), String::from("00000000-0000-0000-0000-000000000000"));
    let mut ecrites = 0;
    let mut paquets = 0;
    loop {
        if paquets_max.is_some_and(|m| paquets >= m) {
            break;
        }
        let mut tx = transaction_plateforme(pool, AccesPlateforme::CleDeRecherche).await?;
        let fiches: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT compte_id::text, id::text, nom FROM client WHERE nom_cle = '' AND (compte_id, id) > ($1::uuid, $2::uuid) \
             ORDER BY compte_id, id LIMIT $3 FOR UPDATE SKIP LOCKED",
        )
        .bind(&apres.0)
        .bind(&apres.1)
        .bind(paquet)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let Some(derniere) = fiches.last() else { break };
        apres = (derniere.0.clone(), derniere.1.clone());
        for (compte, id, nom) in &fiches {
            let cle = plier(nom);
            if cle.is_empty() {
                continue;
            }
            let n = sqlx::query("UPDATE client SET nom_cle = $3 WHERE compte_id = $1::uuid AND id = $2::uuid AND nom_cle = ''")
                .bind(compte)
                .bind(id)
                .bind(&cle)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?
                .rows_affected();
            ecrites += usize::try_from(n).unwrap_or(0);
        }
        tx.commit().await.map_err(erreur_depot)?;
        paquets += 1;
    }
    Ok(ecrites)
}

/// Lance la tâche de démarrage en arrière-plan (paquets de 200) ; une panne est dite au journal,
/// sans donnée, et la tâche reprendra au démarrage suivant.
pub fn lancer_completer_cles(pool: PgPool) {
    tokio::spawn(async move {
        match completer_cles(&pool, 200, None).await {
            Ok(0) => {}
            Ok(n) => eprintln!("recherche : {n} clé(s) de nom complétée(s)"),
            Err(_) => eprintln!("recherche : complétion des clés interrompue (reprise au prochain démarrage)"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy, @edge — accents, casse, espaces ; ligature décomposée ; lettre à crochet gardée
    fn pliage() {
        assert_eq!(plier("  Élodie   DUPRÉ "), "elodie dupre");
        assert_eq!(plier("Ateliers\tdu\nFleuve"), "ateliers du fleuve");
        assert_eq!(plier("ﬁl"), "fil", "NFKD décompose la ligature");
        assert_ne!(plier("Ɓello"), plier("Bello"), "limite nommée : la lettre à crochet ne se décompose pas");
        assert_eq!(plier("\u{301}"), "", "une marque seule se plie en rien");
    }

    #[test] // @security — %, _ et \ sont cherchés comme des caractères
    fn echappement() {
        assert_eq!(echapper("50%_a\\b"), "50\\%\\_a\\\\b");
    }
}
