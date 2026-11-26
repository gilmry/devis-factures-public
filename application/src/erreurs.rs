//! Erreurs d'application — **une seule liste**, celle de l'architecture (Couche 2, « Erreurs
//! d'application ») : `Validation`, `Introuvable`, `NonIdentifie`, `Conflit`, `TropDEssais`,
//! `Indisponible`, `Depot`. L'adaptateur HTTP les traduit en codes, **une seule fois**, dans un seul
//! module (`http/src/erreurs.rs`). Écrit à neuf (S0.5) : la liste de Carnet porte des cas propres à
//! son modèle (droits, second facteur, délégations), qui ne sont pas repris (ADR-015, point 3).

use domaine::RepoError;

/// Erreur d'un cas d'usage. « Introuvable » couvre **à l'identique** ce qui n'existe pas et ce qui
/// appartient à un autre compte (FR-004) : elle ne porte donc aucun identifiant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurApplication {
    /// Une ou plusieurs règles de saisie non tenues, toutes listées (400).
    Validation(Vec<String>),
    /// Aucune identité, ou une identité qui ne vaut plus (401).
    NonIdentifie,
    /// Ressource absente, ou d'un autre compte (404).
    Introuvable,
    /// Écriture refusée : la donnée a changé entre-temps (409). Le message dit quoi faire.
    Conflit(String),
    /// Trop d'essais en peu de temps (429).
    TropDEssais,
    /// Un service dont dépend la réponse ne répond pas : la base, le service de clés (503).
    Indisponible,
    /// Panne de la persistance : le détail va au journal du serveur, jamais au client (500).
    Depot(String),
    /// Story 3.7 (écart S7VA-E2) : une règle d'état refuse l'écriture, sous un code stable que l'écran
    /// reconnaît (`client_archive`), avec la phrase qui dit quoi faire (422).
    Refusee { code: &'static str, message: String },
}

impl From<RepoError> for ErreurApplication {
    fn from(e: RepoError) -> Self {
        if e.est_indisponible() {
            ErreurApplication::Indisponible
        } else {
            ErreurApplication::Depot(e.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — chaque erreur de dépôt devient une erreur d'application
    fn depot_et_indisponible() {
        assert_eq!(ErreurApplication::from(RepoError("x".into())), ErreurApplication::Depot("x".into()));
        assert_eq!(ErreurApplication::from(RepoError::indisponible()), ErreurApplication::Indisponible);
    }
}
