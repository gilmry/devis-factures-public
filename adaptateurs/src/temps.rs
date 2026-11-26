//! Instants (S0.8) : secondes Unix ↔ horodatage de la base. Le domaine compte en secondes.
use chrono::{DateTime, Utc};

/// Secondes Unix du moment présent (horloge du système).
pub fn maintenant() -> i64 {
    Utc::now().timestamp()
}

pub fn instant(secondes: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(secondes, 0).unwrap_or_default()
}

/// Lit un horodatage ISO 8601 (RFC 3339, avec son décalage : `2026-11-23T08:30:00Z`) en secondes
/// Unix. Tout autre texte : rien (jamais une date devinée).
pub fn lire_instant(texte: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(texte.trim()).ok().map(|d| d.timestamp())
}


/// Écrit des secondes Unix en horodatage ISO 8601 (UTC, à la seconde : `2026-11-23T08:30:00Z`).
pub fn ecrire_instant(secondes: i64) -> String {
    instant(secondes).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
