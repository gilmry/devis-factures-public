//! Adaptateurs du cœur de facturation homologable (ADR-016, point 6 bis) : profils embarqués,
//! rendu de la facture, émission certifiée. Ne dépend que du cœur (contrôle D1 de `verify`).

/// Catalogue des profils embarqués dans le programme (S0.15), derrière le port `CatalogueProfils`.
pub mod catalogue;
