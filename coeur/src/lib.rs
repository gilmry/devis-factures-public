//! Cœur de facturation homologable — domaine et application (ADR-016, point 6 bis).
//!
//! Les briques communes dont le calcul et l'émission ont besoin (S0.11, module `commun`), puis le
//! profil, la chaîne de calcul, l'émission et la facturation. **Bibliothèque standard seule**, et
//! aucune dépendance vers le reste du dépôt : c'est le reste qui reprend le cœur, jamais l'inverse
//! (contrôle D1 de `verify`).

/// Briques communes : identifiants, dates, textes bornés, quantité exacte, types monétaires.
pub mod commun;

/// Le profil d'un pays : structure, forme d'une valeur, résolution à une date (S0.15).
pub mod profil;

/// La chaîne de calcul du socle, en neuf étapes (S0.16).
pub mod calcul;

/// L'émission : sceller un document, son instantané, ses états ; port `EmissionCertifiee` (S0.19).
pub mod emission;

/// Paiements reçus : les moyens de paiement du profil (story 6.6).
pub mod paiement;
