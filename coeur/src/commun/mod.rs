//! Briques communes du métier (S0.11) : identifiants, dates, textes bornés, quantité exacte, et
//! les types monétaires de l'ADR-016, point 4 (`Monnaie`, `Montant`, `Taux`). Rust pur,
//! bibliothèque standard seule, **aucun nombre flottant**.
//!
//! Bornes techniques (architecture v0.5, Couche 1 ; ce ne sont pas des règles fiscales) :
//! quantité au plus 9 chiffres avant la virgule et 6 après ; montant au plus 15 chiffres
//! d'unités mineures ; taux jusqu'à 6 décimales.
pub(crate) mod arithmetique;
mod empreinte;
mod erreur;
mod identifiant;
mod monnaie;
mod quantite;
mod taux;
mod temps;
mod texte;

pub use arithmetique::ModeArrondi;
pub use empreinte::sha256_hex;
pub use erreur::ErreurCommun;
pub use identifiant::Identifiant;
pub use monnaie::{Monnaie, Montant, MONTANT_MAX};
pub use quantite::QuantiteExacte;
pub use taux::Taux;
pub use temps::{DateCalendaire, Horodatage};
pub use texte::{RegleTexte, TexteBorne};

#[cfg(test)]
mod tests;
