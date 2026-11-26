//! Story 8.2 — extraire, avec trace, les documents conservés d'un compte fermé (FR-009 ; ADR-017,
//! point 7 ; ADR-018, point 6). **La capacité, pas la décision** : qui peut demander ces documents,
//! et par quelle procédure, reste une question ouverte (R18) ; en attendant, le titulaire seul, et
//! l'archive ne se remet qu'à l'adresse de contact du compte.
//!
//! Ici : les règles sans base ni fichier. Le motif saisi par l'exploitant (jamais vide, borné), ce
//! qu'on sait d'un compte avant d'extraire, l'échéance écrite de chaque document, la trace d'une
//! extraction, et le texte d'accompagnement de l'archive.
use crate::copie::{DOSSIER_DOCUMENTS, FICHIER_DONNEES, FICHIER_SCHEMA, FORMAT, VERSION_FORMAT};
use crate::RepoError;

/// Le `perimetre` d'une archive de documents conservés (ADR-018).
pub const PERIMETRE_CONSERVES: &str = "documents-conserves";
/// Le motif quand l'exploitant n'en saisit pas : le défaut de l'ADR-017, point 7.
pub const MOTIF_PAR_DEFAUT: &str = "demande du titulaire";
/// Longueur maximale du motif, en caractères.
pub const MOTIF_MAX: usize = 300;

/// Le motif tel qu'il sera tracé : espaces de bord retirés ; **jamais vide**, borné, sur une ligne.
/// Il s'écrit en ajout seul et ne s'efface jamais : l'exploitant n'y met aucun nom ni adresse.
pub fn valider_motif(saisi: &str) -> Result<String, &'static str> {
    let motif = saisi.trim();
    if motif.is_empty() {
        return Err("motif vide : une extraction se fait toujours pour un motif écrit");
    }
    if motif.chars().count() > MOTIF_MAX {
        return Err("motif trop long");
    }
    if motif.chars().any(char::is_control) {
        return Err("motif : une seule ligne, sans caractère de commande");
    }
    Ok(motif.to_string())
}

/// Ce qu'on sait d'un compte avant d'extraire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompteAExtraire {
    /// Aucun compte de cet identifiant, et aucun effacement à son nom.
    Inconnu,
    /// Le compte a été effacé entier à l'échéance de ses documents (1.7) : il n'en reste que les
    /// lignes du journal des effacements, comptées ici. Il n'y a plus rien à extraire.
    Efface { documents: u32 },
    /// Le compte n'est pas fermé (actif, ou en attente de confirmation) : son titulaire a sa copie (1.5).
    Ouvert,
    Ferme(CompteFerme),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompteFerme {
    /// Instant de la fermeture (ISO 8601, UTC).
    pub ferme_le: String,
    /// L'adresse gardée pour joindre le titulaire : la seule à qui l'archive se remet par défaut.
    pub adresse_de_contact: Option<String>,
    /// Les documents de ce compte déjà effacés à leur échéance : absents de l'archive.
    pub documents_effaces: u32,
}

/// L'échéance de conservation écrite d'un document (la plus tardive : une échéance ne recule jamais).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcheanceEcrite {
    pub document_id: String,
    /// Date ISO 8601.
    pub echeance: String,
}

/// Ce qu'une extraction laisse derrière elle. L'adresse de remise est donnée ici **en clair** au
/// port, qui n'en garde que l'empreinte ; l'archive de même.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extraction<'a> {
    pub compte: &'a str,
    /// Secondes Unix.
    pub extrait_le: i64,
    pub motif: &'a str,
    /// La date de la demande (ISO 8601).
    pub demande_du: &'a str,
    pub adresse_de_remise: Option<&'a str>,
    pub documents: u32,
    pub archive: &'a [u8],
}

/// Port des extractions. Accès hors propriétaire énuméré (S0.9) pour l'état du compte et la trace ;
/// les échéances se lisent dans la transaction du compte.
#[allow(async_fn_in_trait)]
pub trait Extractions {
    async fn compte(&self, compte: &str) -> Result<CompteAExtraire, RepoError>;
    /// L'échéance écrite de chaque document conservé du compte qui en a une.
    async fn echeances(&self, compte: &str) -> Result<Vec<EcheanceEcrite>, RepoError>;
    /// Écrit la trace (en ajout seul, jamais effacée) ; rend son identifiant.
    async fn tracer(&self, extraction: &Extraction<'_>) -> Result<String, RepoError>;
}

/// Le texte de `LISEZMOI.txt` d'une archive de documents conservés. Aucune donnée du compte.
pub fn lisezmoi(produite_le: &str, compte_ferme_le: &str) -> String {
    format!(
        "Documents conservés d'un compte fermé — Devis-Factures\n\
         =======================================================\n\n\
         Produite le {produite_le} (temps universel). Compte fermé le {compte_ferme_le}.\n\
         Format « {FORMAT} », version {VERSION_FORMAT}, périmètre « {PERIMETRE_CONSERVES} ».\n\n\
         Ce que contient cette archive :\n\
         - {FICHIER_DONNEES} : chaque document émis encore conservé, avec son contenu figé tel qu'il est\n\
           gardé, ses paiements et ses envois ; et, dans « echeances », l'échéance de conservation écrite\n\
           de chacun. L'entreprise, ses identifiants, les clients, les prestations et les brouillons ont\n\
           été effacés à la fermeture du compte : ces sections n'existent pas dans ce fichier.\n\
           Un document effacé à son échéance n'y est plus.\n\
         - {FICHIER_SCHEMA} : la description de {FICHIER_DONNEES} (schéma JSON, version 2020-12).\n\
         - {DOSSIER_DOCUMENTS} : le fichier PDF de chaque document, refait depuis son contenu figé.\n\
           Un document qui n'a pas de fichier le dit dans {FICHIER_DONNEES} (« fichier » vide, et son motif).\n\
         - manifeste.json : écrit en dernier, la liste de chaque fichier de l'archive avec sa taille et\n\
           son empreinte SHA-256, et la marque « complet ». Une archive sans manifeste, ou dont une\n\
           taille ou une empreinte ne correspond pas, est incomplète.\n\n\
         Règles de forme : un montant est un nombre entier d'unités mineures, avec le code de sa monnaie\n\
         et son nombre de décimales ; les dates et les instants sont écrits selon la norme ISO 8601 ; les\n\
         identifiants sont des UUID ; une valeur « non renseignée » est absente, jamais zéro.\n\
         L'empreinte « empreinte_contenu » d'un document émis est le SHA-256 de son « instantane », tel\n\
         qu'il est écrit : elle se recalcule.\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — un motif écrit est gardé tel quel, bords retirés ; le défaut est recevable
    fn happy_motif() {
        assert_eq!(valider_motif("  décision écrite de l'éditeur, dossier 12  "), Ok("décision écrite de l'éditeur, dossier 12".to_string()));
        assert_eq!(valider_motif(MOTIF_PAR_DEFAUT), Ok(MOTIF_PAR_DEFAUT.to_string()));
        let t = lisezmoi("2026-11-23T10:00:00Z", "2026-11-01T08:00:00Z");
        assert!(t.contains(PERIMETRE_CONSERVES) && t.contains("2026-11-23T10:00:00Z") && t.contains("2026-11-01T08:00:00Z") && t.contains("version 1"));
    }

    #[test] // @negative — motif vide, ou fait d'espaces : refusé, nommé
    fn negative_motif_vide() {
        for vide in ["", " ", "\t", "   \n  "] {
            assert!(valider_motif(vide).unwrap_err().contains("motif vide"), "{vide:?}");
        }
    }

    #[test] // @edge — borne de longueur comptée en caractères, pas en octets ; juste à la borne : admis
    fn edge_motif_borne() {
        assert!(valider_motif(&"é".repeat(MOTIF_MAX)).is_ok());
        assert_eq!(valider_motif(&"é".repeat(MOTIF_MAX + 1)), Err("motif trop long"));
        assert!(valider_motif(&format!("  {}  ", "a".repeat(MOTIF_MAX))).is_ok(), "les bords ne comptent pas");
    }

    #[test] // @security — le motif tient sur une ligne (rien qui imite une autre ligne d'un journal) ; le texte d'accompagnement ne porte aucune donnée
    fn security_motif_une_ligne_et_lisezmoi_sans_donnee() {
        for piege in ["demande\ndu titulaire", "a\rb", "a\u{0}b", "a\u{1b}[31mb"] {
            assert!(valider_motif(piege).is_err(), "{piege:?}");
        }
        let (a, b) = (lisezmoi("X", "Z"), lisezmoi("Y", "W"));
        assert_eq!(a.replace(['X', 'Z'], ""), b.replace(['Y', 'W'], ""));
        assert!(!a.contains('@') && a.chars().all(|c| !c.is_control() || c == '\n'));
    }
}
