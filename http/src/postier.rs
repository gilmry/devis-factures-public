//! Tâche d'envoi des courriels (S0.10) : vit dans le programme (ADR-010). Sans `DF_SMTP_HOTE`, elle
//! ne démarre pas et les messages restent dans la file (ce que lisent les tests). Avec : un passage
//! par minute, et un passage aussitôt quand un cas d'usage le signale après un dépôt
//! ([`Postier::signaler`] ; la boucle est `adaptateurs::courriel::lancer_tache`).

use std::sync::Arc;

use adaptateurs::courriel::{lancer_tache, ConfigSmtp, FacteurSmtp};
use sqlx::PgPool;
use tokio::sync::Notify;

/// Le signal « un message vient d'être déposé » ; sans tâche, il ne fait rien.
#[derive(Clone, Default)]
pub struct Postier {
    signal: Option<Arc<Notify>>,
}

impl Postier {
    /// Demande un passage aussitôt (sans attendre la minute).
    pub fn signaler(&self) {
        if let Some(s) = &self.signal {
            s.notify_one();
        }
    }
}

/// Démarre la tâche si l'envoi est configuré ; refus nommé si la configuration est fautive (liaison
/// en clair vers une autre machine, port illisible, expéditeur absent). Aucun domaine fictif servi.
pub fn demarrer(pool: PgPool) -> Result<Postier, String> {
    let Some(conf) = ConfigSmtp::depuis_env()? else {
        eprintln!("courriels : aucun envoi configuré (DF_SMTP_HOTE absente), les messages restent dans la file");
        return Ok(Postier::default());
    };
    let facteur = FacteurSmtp::new(&conf)?;
    Ok(Postier { signal: Some(lancer_tache(pool, facteur, false)) })
}
