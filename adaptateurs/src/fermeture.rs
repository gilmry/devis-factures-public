//! Fermer son compte (story 1.6, ADR-017, points 2, 3 et 5), SQL écrit à la main (ADR-006) :
//! **une seule transaction**, tout ou rien.
//!
//! Comme l'inscription et le mot de passe oublié (E48), la transaction est ouverte par un **accès de
//! plateforme énuméré** ([`AccesPlateforme::FermetureCompte`]) pour les tables globales (`compte`,
//! `session`, `jeton_lien`, `lien_document`), puis **le compte y est posé** (`df.compte`) : les
//! tables du propriétaire ne montrent que ses lignes, et rien de celles d'un autre.
//!
//! Ordre : le compte passe « fermé » d'abord (la base ne laisse effacer un devis envoyé ou une
//! facture émise, et n'accepte une échéance, que pour un compte fermé) ; puis les tables effaçables,
//! dans l'ordre de leurs clés ; puis une échéance par document émis ; enfin, sans document émis, la
//! ligne du compte. Les tables en ajout seul ne sont pas touchées.
use chrono::NaiveDate;
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use domaine::fermeture::{echeance, ApercuFermeture, DocumentAConserver, Fermeture, FermeturesDeCompte};
use domaine::RepoError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::compte::uuid;
use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::reglage::catalogue_livre;
use crate::sonde::erreur_depot;
use crate::temps::instant;

/// Les tables **effacées** à la fermeture, dans l'ordre où elles le sont (une table qui en cite une
/// autre passe avant elle). Toute table qui porte `compte_id` est ici ou dans [`GARDEES`] : le gate
/// `integration` le vérifie contre le catalogue de la base, une table nouvelle oubliée est un rouge.
pub const EFFACEES: &[&str] = &[
    "ligne_brouillon_facture",
    "brouillon_facture",
    "ligne_devis",
    "devis",
    "identifiant_legal",
    "client",
    "prestation",
    "logo_entreprise",
    "numerotation",
    "avertissement_presente",
    "entreprise",
    "courriel_sortant",
    "compteur_numero",
    "lien_document",
    "session",
    "jeton_lien",
];

/// Les tables **gardées, inchangées** : les documents émis et ce qui s'y rattache (en ajout seul),
/// et les échéances que la fermeture écrit.
pub const GARDEES: &[&str] =
    &["document_emis", "certification", "paiement", "droit_encaissement", "trace_remise", "reponse_devis", "image_document", "image_emise", "echeance_conservation"];

pub struct FermeturesSqlx {
    pool: PgPool,
}

impl FermeturesSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

pub(crate) fn date(d: NaiveDate) -> Result<DateCalendaire, RepoError> {
    DateCalendaire::analyser(&d.to_string()).map_err(|_| RepoError("date illisible".into()))
}

pub(crate) fn jour(d: DateCalendaire) -> Result<NaiveDate, RepoError> {
    NaiveDate::parse_from_str(&d.to_string(), "%Y-%m-%d").map_err(|_| RepoError("date illisible".into()))
}

/// La date calendaire de l'instant donné dans un fuseau nommé (base IANA embarquée, comme l'horloge
/// de l'émission) : celle du calcul d'une échéance, au fuseau que le document a figé (P14).
pub fn jour_au_fuseau(fuseau: &str, maintenant: i64) -> Result<DateCalendaire, RepoError> {
    let zone = jiff::tz::db().get(fuseau).map_err(|_| RepoError("fuseau d'un document inconnu de la base embarquée".into()))?;
    let instant = jiff::Timestamp::from_second(maintenant).map_err(|_| RepoError("instant hors bornes".into()))?;
    DateCalendaire::analyser(&instant.to_zoned(zone).date().to_string()).map_err(|_| RepoError("date illisible".into()))
}

/// La durée de conservation (P11) du profil nommé, à la date donnée ; rien si le profil n'est pas au
/// catalogue livré ou si la durée n'y est pas renseignée (jamais une durée inventée).
pub(crate) fn duree_du_profil(code: &str, a: DateCalendaire) -> Option<(u32, u32)> {
    let profil = catalogue_livre().profil(code)?;
    coeur::emission::conservation_mois(profil, a).ok().flatten().map(|mois| (mois, profil.revision()))
}

type Document = (String, NaiveDate, Option<i32>, String, String, Option<NaiveDate>, Option<NaiveDate>);

impl FermeturesDeCompte for FermeturesSqlx {
    async fn apercu(&self, compte_id: &str) -> Result<ApercuFermeture, RepoError> {
        let id = uuid(compte_id)?;
        let mut tx = transaction_proprietaire(&self.pool, compte_id).await?;
        let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.map_err(erreur_depot)?;
        let pays: Option<Option<String>> = sqlx::query_scalar("SELECT pays FROM entreprise WHERE compte_id = $1::uuid").bind(&id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        let conservation_mois = pays.flatten().and_then(|code| duree_du_profil(&code, crate::profils::date_du_jour())).map(|(mois, _)| mois);
        Ok(ApercuFermeture { documents_emis: u32::try_from(documents).unwrap_or(u32::MAX), conservation_mois })
    }

    async fn fermer(&self, compte_id: &str, maintenant: i64) -> Result<Option<Fermeture>, RepoError> {
        let Ok(id) = uuid(compte_id) else { return Ok(None) };
        let mut tx = transaction_plateforme(&self.pool, AccesPlateforme::FermetureCompte).await?;
        // Le compte posé pour la seule transaction : les tables du propriétaire ne montrent que les siennes.
        sqlx::query("SELECT set_config('df.compte', $1, true)").bind(&id).execute(&mut *tx).await.map_err(erreur_depot)?;
        let etat: Option<String> = sqlx::query_scalar("SELECT etat FROM compte WHERE id = $1::uuid FOR UPDATE").bind(&id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        if etat.as_deref() != Some("actif") {
            return Ok(None);
        }
        let documents: Vec<Document> = sqlx::query_as(
            "SELECT d.id::text, d.emis_le, d.conservation_mois, d.profil_code, d.fuseau, \
             (SELECT max(p.date_paiement) FROM paiement p WHERE p.compte_id = d.compte_id AND p.document_id = d.id), \
             (SELECT max(c.emis_le) FROM document_emis c WHERE c.compte_id = d.compte_id AND c.document_origine = d.id) \
             FROM document_emis d WHERE d.compte_id = $1::uuid ORDER BY d.emis_le, d.id",
        )
        .bind(&id)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        // « Fermé » d'abord : l'adresse quitte la colonne unique, plus rien ne permet de se connecter.
        sqlx::query(
            "UPDATE compte SET etat = 'ferme', ferme_le = $2, empreinte_mot_de_passe = NULL, echecs = 0, verrouille_jusqua = NULL, \
             adresse_de_contact = adresse, adresse = NULL WHERE id = $1::uuid",
        )
        .bind(&id)
        .bind(instant(maintenant))
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        for table in EFFACEES {
            // Le nom vient de la liste ci-dessus, jamais d'une entrée.
            sqlx::query(&format!("DELETE FROM {table} WHERE compte_id = $1::uuid")).bind(&id).execute(&mut *tx).await.map_err(erreur_depot)?;
        }
        let mut echeances = 0u32;
        for (document, emis_le, conservation, profil_code, fuseau, paiement, citant) in &documents {
            let calculee_le = jour_au_fuseau(fuseau, maintenant)?;
            let a_conserver = DocumentAConserver {
                emis_le: date(*emis_le)?,
                conservation_mois: conservation.and_then(|c| u32::try_from(c).ok()),
                dernier_paiement: paiement.map(date).transpose()?,
                dernier_citant: citant.map(date).transpose()?,
            };
            let du_profil = duree_du_profil(profil_code, calculee_le);
            let (Some(e), Some((_, revision))) = (echeance(&a_conserver, du_profil.map(|(mois, _)| mois)), du_profil) else { continue };
            sqlx::query(
                "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
                 VALUES ($1::uuid, $2::uuid, $3::uuid, $4, $5, $6, $7, $8, $9)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&id)
            .bind(document)
            .bind(jour(e.echeance)?)
            .bind(i32::try_from(e.duree_mois).map_err(|_| RepoError("durée hors bornes".into()))?)
            .bind(jour(e.depart)?)
            .bind(profil_code)
            .bind(i32::try_from(revision).map_err(|_| RepoError("révision hors bornes".into()))?)
            .bind(jour(calculee_le)?)
            .execute(&mut *tx)
            .await
            .map_err(erreur_depot)?;
            echeances += 1;
        }
        let compte_efface = documents.is_empty();
        if compte_efface {
            sqlx::query("DELETE FROM compte WHERE id = $1::uuid").bind(&id).execute(&mut *tx).await.map_err(erreur_depot)?;
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(Some(Fermeture { documents_conserves: u32::try_from(documents.len()).unwrap_or(u32::MAX), echeances_ecrites: echeances, compte_efface }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — la date du calcul est celle du fuseau du document, pas celle du serveur
    fn happy_jour_au_fuseau() {
        // 2026-11-23 23:30 en temps universel : déjà le 24 une heure plus à l'est.
        let t = 1_795_476_600;
        assert_eq!(jour_au_fuseau("UTC", t).unwrap().to_string(), "2026-11-23");
        assert_eq!(jour_au_fuseau("Etc/GMT-1", t).unwrap().to_string(), "2026-11-24");
    }

    #[test] // @negative — fuseau inconnu : une erreur, jamais une date au hasard
    fn negative_fuseau_inconnu() {
        assert!(jour_au_fuseau("Zone/Inconnue", 1_795_476_600).is_err());
        assert!(jour_au_fuseau("", 1_795_476_600).is_err());
    }

    #[test] // @edge — profil absent du catalogue : aucune durée, donc aucune échéance
    fn edge_profil_absent() {
        assert_eq!(duree_du_profil("zz", DateCalendaire::analyser("2026-11-23").unwrap()), None);
    }

    #[test] // @security — aucune table n'est à la fois effacée et gardée ; les tables en ajout seul sont gardées
    fn security_listes_disjointes() {
        assert!(EFFACEES.iter().all(|t| !GARDEES.contains(t)));
        for t in ["document_emis", "paiement", "trace_remise", "reponse_devis", "image_document", "image_emise", "certification"] {
            assert!(GARDEES.contains(&t), "{t}");
        }
        assert!(EFFACEES.iter().all(|t| t.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')), "un nom de table, rien d'autre");
    }
}
