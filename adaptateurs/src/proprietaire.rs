//! Transaction du propriétaire (S0.9, ADR-015 point 4) — la seconde barrière, **dans la base** :
//! toute table du propriétaire porte `compte_id`, sa clé étrangère vers `compte` et une politique
//! de sécurité par ligne **forcée** (elle vaut aussi pour le propriétaire des tables) ; chaque accès
//! ouvre une transaction qui pose le compte (`df.compte`) pour sa seule durée. Sans compte posé,
//! **aucune ligne ne passe** (fermé par défaut, dans les deux modes).
//!
//! Repris de Carnet (`adaptateurs/src/tenant.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **transposé** de l'établissement au compte. Deux modes, choisis par `DF_ISOLATION` (ADR-015,
//! point 5) :
//! - `role` : la transaction prend le rôle `devis_factures_proprietaire` (sans privilège, jamais
//!   propriétaire des tables, créé par l'administrateur de la base) ;
//! - `sans_role` (défaut annoncé, la cible n'est pas décidée) : aucun changement de rôle ; le login
//!   est propriétaire des tables et la politique forcée le soumet quand même.
//!
//! Écart à Carnet : l'**accès de plateforme** n'est jamais posé à l'ouverture d'une connexion. Il
//! n'existe que dans une [`transaction_plateforme`], ouverte pour un motif énuméré
//! ([`AccesPlateforme`]) ; une requête qui oublie la transaction du propriétaire ne voit rien.

use std::sync::OnceLock;

use domaine::RepoError;
use sqlx::{PgPool, Postgres, Transaction};

use crate::sonde::erreur_depot;

/// Rôle de la transaction du propriétaire en mode `role`.
pub const ROLE_PROPRIETAIRE: &str = "devis_factures_proprietaire";
/// Variable qui choisit le mode d'isolation.
pub const VARIABLE_ISOLATION: &str = "DF_ISOLATION";

/// Mode d'isolation, fixé au premier accès pour toute la vie du processus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    Role,
    SansRole,
}

impl Isolation {
    /// Lit une valeur de `DF_ISOLATION`. Une valeur inconnue est refusée : se tromper de mode en
    /// silence reviendrait à croire à une isolation qui n'est pas celle qu'on a choisie.
    pub fn lire(valeur: Option<&str>) -> Result<Self, String> {
        match valeur.map(str::trim) {
            None | Some("") | Some("sans_role") => Ok(Self::SansRole),
            Some("role") => Ok(Self::Role),
            Some(autre) => Err(format!("{VARIABLE_ISOLATION} : valeur inconnue « {autre} » (attendu : role, sans_role)")),
        }
    }
}

/// Le mode du processus, lu une fois dans l'environnement (refus de démarrer s'il est inconnu :
/// [`garde_au_demarrage`]).
pub fn isolation() -> Isolation {
    static MODE: OnceLock<Isolation> = OnceLock::new();
    *MODE.get_or_init(|| Isolation::lire(std::env::var(VARIABLE_ISOLATION).ok().as_deref()).unwrap_or(Isolation::SansRole))
}

/// Les accès **hors propriétaire**, énumérés, chacun avec sa raison (S0.9). Seuls ceux qui lisent
/// une table du propriétaire passent par [`transaction_plateforme`] ; les autres ne lisent que des
/// tables globales (`database/tables-globales.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccesPlateforme {
    /// Connexion, lecture de la session, nouveau mot de passe : tables globales seulement
    /// (`compte`, `session`, `jeton_lien`), lues par l'empreinte avant de connaître le compte.
    Identite,
    /// Inscription (story 1.1) : création du compte en attente, table globale.
    Inscription,
    /// Tâche d'envoi des courriels (S0.10) : lit et met à jour la file de tous les comptes.
    EnvoiCourriels,
    /// Tâche de démarrage de la recherche (story 3.5) : complète la clé pliée (`nom_cle`) des fiches
    /// client de tous les comptes, et rien d'autre.
    CleDeRecherche,
    /// Lien d'un document remis au client (story 5.5) : `lien_document`, table globale, lue par
    /// l'empreinte du jeton avant de connaître le compte ; rien d'autre (le devis se lit ensuite dans
    /// la transaction du propriétaire). Story 5.7 : le lien de consultation d'une facture ou d'un
    /// avoir se lit de même ; **seule écriture** de cet accès : le compteur des fichiers fabriqués
    /// par un lien de consultation (`fichiers_compte`, `fichiers_depuis`), la ligne verrouillée.
    LienDocument,
    /// Fermeture d'un compte par son propriétaire (story 1.6, ADR-017) : la ligne `compte` et les
    /// tables globales qui la nomment (`session`, `jeton_lien`, `lien_document`), dans la même
    /// transaction que l'effacement des données du compte, le compte posé (`df.compte`) : aucune
    /// ligne d'un autre compte n'est visible des tables à propriétaire.
    FermetureCompte,
    /// Tâche d'effacement à l'échéance (story 1.7, ADR-017, point 6), **éteinte par défaut** : la
    /// liste des comptes fermés (`compte`, table globale), `journal_effacement` (table globale, que
    /// cet accès seul écrit) et la ligne `compte` effacée avec son dernier document ; les documents
    /// d'un compte s'effacent dans une transaction où ce compte est posé (`df.compte`).
    EffacementAEcheance,
    /// Commande d'exploitation « violation » (story 8.1), **sans route** : la liste des comptes
    /// (`compte`, table globale) ; puis, les comptes un à un, chacun posé (`df.compte`), ce que le
    /// périmètre touche chez lui et le dépôt de son avertissement dans la file des courriels. Aucune
    /// politique transversale : cet accès ne voit jamais deux comptes à la fois dans une table du
    /// propriétaire. Seule lecture ouverte hors de là : `trace_extraction` (table globale, story
    /// 8.2), pour dire quel compte une violation de cette table touche.
    Violation,
    /// Commande d'exploitation « extraire » (story 8.2, ADR-017, point 7), **sans route** : la ligne
    /// `compte` du compte désigné (son état, sa date de fermeture, son adresse de contact), le
    /// nombre de ses lignes au `journal_effacement` (lecture seule), et `trace_extraction` (table
    /// globale en ajout seul, que cet accès seul écrit). Les documents et leurs échéances se lisent
    /// dans la transaction du compte, comme la copie de 1.5 : cet accès ne voit aucune table du
    /// propriétaire.
    Extraction,
}

impl AccesPlateforme {
    pub fn raison(&self) -> &'static str {
        match self {
            AccesPlateforme::Identite => "connexion et session : avant de connaître le compte, tables globales seules",
            AccesPlateforme::Inscription => "inscription : le compte n'existe pas encore",
            AccesPlateforme::EnvoiCourriels => "tâche d'envoi : la file des courriels de tous les comptes",
            AccesPlateforme::CleDeRecherche => "tâche de démarrage : la clé pliée des fiches client de tous les comptes",
            AccesPlateforme::EffacementAEcheance => "tâche d'effacement à l'échéance : les comptes fermés un à un, chacun posé dans sa transaction ; le journal des effacements, table globale ; la ligne du compte avec son dernier document",
            AccesPlateforme::Violation => "commande d'exploitation, violation de données : la liste des comptes, table globale ; puis les comptes un à un, chacun posé dans la transaction, pour dire s'il est touché et déposer son avertissement dans la file",
            AccesPlateforme::Extraction => "commande d'exploitation, documents conservés d'un compte fermé : la ligne du compte désigné, table globale ; ses lignes au journal des effacements, en lecture ; la trace des extractions, table globale en ajout seul",
            AccesPlateforme::FermetureCompte => "fermeture d'un compte : sa ligne et les tables globales qui la nomment, dans la transaction qui efface ses données, le compte posé",
            AccesPlateforme::LienDocument => "lien d'un document : lu par l'empreinte avant de connaître le compte, table globale seule ; seule écriture, le compteur des fichiers d'un lien de consultation",
        }
    }
}

/// Ouvre une transaction où seules les lignes de `compte_id` sont visibles et modifiables.
pub async fn transaction_proprietaire(pool: &PgPool, compte_id: &str) -> Result<Transaction<'static, Postgres>, RepoError> {
    let compte = crate::compte::uuid(compte_id)?;
    let tx = pool.begin().await.map_err(erreur_depot)?;
    poser_le_compte(tx, compte).await
}

/// Story 1.5 : une transaction du propriétaire **de lecture seule, en lecture répétable** (un seul
/// instantané de la base pour toutes ses lectures : la copie des données d'un compte ne voit rien
/// de ce qui s'écrit pendant qu'elle lit). Le niveau est posé **avant la première lecture** (au-delà,
/// PostgreSQL le refuse) ; le compte est posé ensuite, comme dans [`transaction_proprietaire`].
pub async fn transaction_proprietaire_lecture(pool: &PgPool, compte_id: &str) -> Result<Transaction<'static, Postgres>, RepoError> {
    let compte = crate::compte::uuid(compte_id)?;
    let mut tx = pool.begin().await.map_err(erreur_depot)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY").execute(&mut *tx).await.map_err(erreur_depot)?;
    poser_le_compte(tx, compte).await
}

async fn poser_le_compte(mut tx: Transaction<'static, Postgres>, compte: String) -> Result<Transaction<'static, Postgres>, RepoError> {
    if isolation() == Isolation::Role {
        // `SET ROLE` n'admet pas de paramètre lié : la valeur est une constante du code.
        sqlx::query("SET LOCAL ROLE devis_factures_proprietaire").execute(&mut *tx).await.map_err(erreur_depot)?;
    }
    // Local à la transaction (troisième argument) : rien ne reste posé sur la connexion rendue au
    // pool, ni après une validation, ni après un abandon.
    sqlx::query("SELECT set_config('df.compte', $1, true), set_config('df.plateforme', '', true)")
        .bind(compte)
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    Ok(tx)
}

/// Ouvre une transaction d'**accès de plateforme**, pour un motif énuméré : les politiques qui le
/// permettent (et elles seules) laissent passer les lignes de tous les comptes.
pub async fn transaction_plateforme(pool: &PgPool, acces: AccesPlateforme) -> Result<Transaction<'static, Postgres>, RepoError> {
    let mut tx = pool.begin().await.map_err(erreur_depot)?;
    sqlx::query("SELECT set_config('df.compte', '', true), set_config('df.plateforme', $1, true)")
        .bind(match acces {
            AccesPlateforme::EnvoiCourriels => "envoi_courriels",
            AccesPlateforme::Identite => "identite",
            AccesPlateforme::Inscription => "inscription",
            AccesPlateforme::CleDeRecherche => "cle_recherche",
            AccesPlateforme::LienDocument => "lien_document",
            AccesPlateforme::FermetureCompte => "fermeture",
            AccesPlateforme::EffacementAEcheance => "effacement",
            AccesPlateforme::Violation => "violation",
            AccesPlateforme::Extraction => "extraction",
        })
        .execute(&mut *tx)
        .await
        .map_err(erreur_depot)?;
    Ok(tx)
}

/// Garde au démarrage (S0.9) : le login de la base ne doit être **ni superutilisateur, ni dispensé
/// de la sécurité par ligne** (sinon les politiques ne s'appliquent pas) ; en mode `role`, il doit
/// pouvoir prendre le rôle du propriétaire. Rend la raison du refus, sans aucun secret.
pub async fn garde_au_demarrage(pool: &PgPool) -> Result<(), String> {
    let mode = Isolation::lire(std::env::var(VARIABLE_ISOLATION).ok().as_deref())?;
    let (superutilisateur, contourne): (bool, bool) =
        sqlx::query_as("SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = current_user")
            .fetch_one(pool)
            .await
            .map_err(|_| "garde : rôle du login illisible".to_string())?;
    if superutilisateur || contourne {
        return Err("le login de la base est superutilisateur ou contourne la sécurité par ligne (BYPASSRLS) : les politiques du propriétaire ne s'appliqueraient pas".into());
    }
    if mode == Isolation::Role {
        let membre: bool = sqlx::query_scalar("SELECT pg_has_role(current_user, $1, 'MEMBER')")
            .bind(ROLE_PROPRIETAIRE)
            .fetch_one(pool)
            .await
            .unwrap_or(false);
        if !membre {
            return Err(format!("{VARIABLE_ISOLATION}=role : le login ne peut pas prendre le rôle {ROLE_PROPRIETAIRE}"));
        }
    }
    Ok(())
}

/// Tables globales déclarées (sans propriétaire), chacune avec sa raison : `database/tables-globales.txt`.
pub fn tables_globales() -> Vec<(&'static str, &'static str)> {
    include_str!("../../database/tables-globales.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(':').map(|(t, r)| (t.trim(), r.trim())))
        .collect()
}

/// **PRO1** (S0.9) : toute table du schéma qui n'est pas déclarée globale porte `compte_id` (UUID,
/// non nul), une clé étrangère vers `compte`, la sécurité par ligne **activée et forcée**, et une
/// politique qui lit le compte posé. Rend la liste des manquements (vide : vert).
pub async fn pro1(connexion: &mut sqlx::PgConnection) -> Result<Vec<String>, RepoError> {
    let globales = tables_globales();
    let tables: Vec<(String, bool, bool)> = sqlx::query_as(
        "SELECT c.relname::text, c.relrowsecurity, c.relforcerowsecurity FROM pg_class c \
         JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = current_schema() AND c.relkind = 'r' ORDER BY 1",
    )
    .fetch_all(&mut *connexion)
    .await
    .map_err(erreur_depot)?;
    let mut manques = Vec::new();
    for (table, rls, forcee) in tables {
        if globales.iter().any(|(g, _)| *g == table) {
            continue;
        }
        let colonne: Option<(String, String)> = sqlx::query_as(
            "SELECT data_type::text, is_nullable::text FROM information_schema.columns \
             WHERE table_schema = current_schema() AND table_name = $1 AND column_name = 'compte_id'",
        )
        .bind(&table)
        .fetch_optional(&mut *connexion)
        .await
        .map_err(erreur_depot)?;
        match colonne {
            Some((t, n)) if t == "uuid" && n == "NO" => {}
            Some(_) => manques.push(format!("{table} : compte_id doit être un UUID non nul")),
            None => {
                manques.push(format!("{table} : ni compte_id, ni déclarée globale (database/tables-globales.txt)"));
                continue;
            }
        }
        let cle: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_constraint k JOIN pg_class c ON c.oid = k.conrelid JOIN pg_class r ON r.oid = k.confrelid \
             JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = ANY (k.conkey) \
             WHERE k.contype = 'f' AND c.relname = $1 AND r.relname = 'compte' AND a.attname = 'compte_id')",
        )
        .bind(&table)
        .fetch_one(&mut *connexion)
        .await
        .map_err(erreur_depot)?;
        if !cle {
            manques.push(format!("{table} : pas de clé étrangère compte_id → compte"));
        }
        if !rls || !forcee {
            manques.push(format!("{table} : sécurité par ligne non activée ou non forcée"));
        }
        let politique: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_policies WHERE schemaname = current_schema() AND tablename = $1 \
             AND qual LIKE '%df.compte%' AND with_check LIKE '%df.compte%')",
        )
        .bind(&table)
        .fetch_one(&mut *connexion)
        .await
        .map_err(erreur_depot)?;
        if !politique {
            manques.push(format!("{table} : aucune politique sur le compte posé (df.compte), en lecture et en écriture"));
        }
    }
    Ok(manques)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — absente, vide ou « sans_role » : sans rôle (défaut annoncé) ; « role »
    fn mode_lu() {
        assert_eq!(Isolation::lire(None), Ok(Isolation::SansRole));
        assert_eq!(Isolation::lire(Some("")), Ok(Isolation::SansRole));
        assert_eq!(Isolation::lire(Some(" role ")), Ok(Isolation::Role));
    }

    #[test] // @negative — une faute de frappe ne bascule jamais de mode en silence
    fn mode_inconnu_refuse() {
        for v in ["sans-role", "ROLE", "aucun", "1"] {
            assert!(Isolation::lire(Some(v)).unwrap_err().contains(v));
        }
    }

    #[test] // @security — chaque table globale déclarée a sa raison ; compte, session, jeton_lien, lien_document (5.5) y sont
    fn tables_globales_raisonnees() {
        let g = tables_globales();
        for t in ["compte", "session", "jeton_lien", "lien_document", "journal_effacement"] {
            assert!(g.iter().any(|(n, _)| *n == t), "{t}");
        }
        assert!(g.iter().all(|(_, r)| r.len() > 10), "une raison par table");
    }
}
