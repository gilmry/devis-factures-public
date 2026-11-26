//! Émission (S0.19) : les ports que l'émission générique emploie. Le domaine de l'émission est dans
//! le cœur homologable (`coeur::emission` : sceller, instantané, états) ; il est repris ici, jamais
//! recopié.
//!
//! - [`HorlogeCalendaire`] : la date calendaire d'émission dans le fuseau P14 du profil de
//!   l'émetteur, avec le nom du fuseau et la version de la base des fuseaux (adaptateur hors du
//!   cœur, ADR-016 point 3). Le cœur ne lit pas l'horloge.
//! - [`DepotDocumentsEmis`] : la table en ajout seul et le **compteur verrouillé** (port
//!   `Numeroteur` de l'architecture, tenu dans la même transaction que l'insertion : ADR-016,
//!   point 7) ; un refus de sceller ne consomme aucune référence.
pub use coeur::emission::{
    DateEmission, DemandeEmission, DocumentEmis, EtatEmission, IdentiteCoeur, Numero, RefusEmission, TypeDocument,
};
use coeur::profil::Profil;

use crate::logo::Logo;

use crate::RepoError;

/// Port d'horloge calendaire (P14).
pub trait HorlogeCalendaire {
    /// La date d'émission, maintenant, dans le fuseau du profil. Un fuseau inconnu de la base
    /// embarquée est une erreur nommée (le démarrage l'a déjà refusé, S0.15).
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String>;
}

/// Ce que le dépôt rend d'un document émis relu : l'instantané et les colonnes figées.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRelu {
    pub id: String,
    pub type_document: String,
    pub serie: Option<String>,
    pub rang: Option<u64>,
    pub emis_le: String,
    pub conservation_mois: Option<u32>,
    pub client: Option<String>,
    pub instantane: String,
    pub empreinte_contenu: String,
    pub coeur_version: String,
    pub coeur_empreinte: String,
    pub logo: Option<String>,
}

/// Port de la table des documents émis, **en ajout seul**.
pub trait DepotDocumentsEmis {
    /// Ouvre la transaction de l'émission, **verrouille** le compteur de la série du compte et
    /// appelle `sceller` avec le rang suivant (dernier + 1), sous le verrou. Si `sceller` refuse,
    /// rien n'est écrit (aucune référence consommée) et le refus est rendu tel quel. Sinon le
    /// document est inséré et, s'il porte un numéro, le compteur avance jusqu'à lui ; un numéro qui
    /// ne suit pas le compteur, ou une date antérieure à la dernière émission de la série, est une
    /// erreur de dépôt (rien n'est écrit). Story S4 : `logo`, le logo du jour, est figé dans la même
    /// transaction (`image_emise`, une ligne par image distincte, et la ligne `image_document` du
    /// document) quand le document scellé le cite par son empreinte.
    async fn emettre<F>(&self, compte: &str, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>;

    /// Relit un document émis du compte (aucun d'un autre : même réponse qu'un document absent).
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<DocumentRelu>, RepoError>;
}
