//! Le document présentable (stories 5.1 à 5.4 ; ADR-012, décision T13). **Une seule source de
//! rendu** : le service fabrique un fichier PDF depuis l'**instantané** du document émis, et de lui
//! seul (avec l'image que l'instantané cite, figée à l'émission, S4). Imprimer (5.2), enregistrer ou
//! partager (5.3), joindre au courriel (5.4) : le même fichier, refabriqué à chaque demande, jamais
//! gardé ; deux demandes donnent le même fichier, au bit près.
//!
//! Ce que le domaine en sait : ce qui se remet (un document **émis**, jamais un brouillon), la borne
//! de taille, le nom du fichier, et deux ports : la lecture du document à remettre, et le rendu.
use crate::logo::ImageFigee;
use crate::RepoError;

/// Borne de taille d'un fichier fabriqué, par défaut (ADR-012 : 5 Mo, réglable par
/// l'environnement, `DF_FICHIER_OCTETS_MAX`). Une borne de sûreté, très au-dessus d'un document
/// ordinaire : au-delà, le fichier n'est ni remis ni envoyé, et le refus est nommé.
pub const FICHIER_OCTETS_MAX_DEFAUT: usize = 5 * 1024 * 1024;

pub const REFUS_BROUILLON: &str = "Un brouillon n'a pas de version à remettre : envoyez d'abord le devis, sa version à remettre sera alors celle qu'il a figée.";
/// Story 6.11 : un brouillon de facture n'a pas de version à remettre.
pub const REFUS_BROUILLON_FACTURE: &str = "Un brouillon de facture n'a pas de version à remettre : émettez d'abord la facture, sa version à remettre sera alors celle qu'elle a figée.";
pub const REFUS_NON_EMIS: &str = "Ce document n'est pas émis (il attend sa certification) : il ne se remet pas encore.";

/// Le refus d'un fichier qui dépasse la borne, nommé au professionnel.
pub fn refus_trop_lourd(max: usize) -> String {
    format!("Le fichier de ce document dépasserait la taille permise ({} Kio) : il n'est ni fabriqué ni envoyé. Raccourcissez le document, ou signalez-le.", max / 1024)
}

/// Un document émis, prêt à rendre : ce que la table des documents émis a figé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentARemettre {
    pub id: String,
    /// Clé générique du type (`devis`, `facture`…), jamais un libellé de pays.
    pub type_document: String,
    /// État d'émission (`emis`, `en_attente_de_certification`…) : seul un document « émis » se remet.
    pub etat: String,
    /// La référence visible (préfixe et rang), si le service l'a attribuée.
    pub reference: Option<String>,
    /// L'instantané scellé (texte canonique) : la seule source du contenu.
    pub instantane: String,
    /// L'image que l'instantané cite, lue dans `image_emise` (S4) ; `None` : émis sans logo.
    pub logo: Option<ImageFigee>,
}

impl DocumentARemettre {
    pub fn est_emis(&self) -> bool {
        self.etat == "emis"
    }

    /// Nom du fichier remis : `<type>-<reference>.pdf` (ADR-012, ADR-018).
    pub fn nom_du_fichier(&self) -> String {
        nom_du_fichier(&self.type_document, self.reference.as_deref())
    }
}

/// `<type>-<reference>.pdf`, avec la clé générique du type (le souligné devient un tiret :
/// `facture-acompte`), jamais un libellé de pays ; la référence réduite aux lettres et chiffres
/// ASCII, au tiret, au point et au souligné (aucun caractère ne sort du nom, aucun séparateur de
/// chemin) ; sans référence : le type seul.
pub fn nom_du_fichier(type_document: &str, reference: Option<&str>) -> String {
    let sur = |s: &str| -> String {
        s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect::<String>().trim_matches(['.', '-']).to_string()
    };
    let t = sur(&type_document.replace('_', "-"));
    let t = if t.is_empty() { "document".to_string() } else { t };
    match reference.map(sur).filter(|r| !r.is_empty()) {
        Some(r) => format!("{t}-{r}.pdf"),
        None => format!("{t}.pdf"),
    }
}

/// Ce que le dépôt sait d'un devis, pour en remettre la version présentable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevisARemettre {
    /// Aucun devis de ce compte sous cet identifiant (ou d'un autre compte : même réponse).
    Absent,
    /// Le devis est encore un brouillon : il n'a pas de version à remettre.
    Brouillon,
    /// Le devis est émis : son document.
    Emis(DocumentARemettre),
}

/// Port de lecture des documents à remettre, dans la transaction du propriétaire.
pub trait DocumentsARemettre {
    /// Le document émis d'un devis du compte, avec l'image figée qu'il cite.
    async fn du_devis(&self, compte: &str, devis: &str) -> Result<DevisARemettre, RepoError>;
    /// Story 6.11 : le document émis d'une facture du compte (par l'identifiant de la facture), avec
    /// l'image figée qu'il cite ; même issue que pour un devis.
    async fn de_la_facture(&self, compte: &str, facture: &str) -> Result<DevisARemettre, RepoError>;
    /// Un document émis du compte, par son identifiant (la tâche d'envoi, 5.4) ; `None` : absent.
    async fn document(&self, compte: &str, document: &str) -> Result<Option<DocumentARemettre>, RepoError>;
}

/// Échec du rendu : une erreur du service (gabarit, moteur), jamais un refus métier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurRendu(pub String);

/// Port du rendu (`RenduDocument`, ADR-012) : le fichier PDF d'un document émis, fabriqué depuis
/// son instantané et son image figée, **identique au bit près** d'une demande à l'autre, et vérifié
/// sans contenu actif.
pub trait RenduDocument {
    async fn rendre(&self, document: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(etat: &str, reference: Option<&str>) -> DocumentARemettre {
        DocumentARemettre { id: "d".into(), type_document: "devis".into(), etat: etat.into(), reference: reference.map(Into::into), instantane: "{}".into(), logo: None }
    }

    #[test] // @happy — nom du fichier : type générique et référence
    fn happy_nom() {
        assert_eq!(doc("emis", Some("D-12")).nom_du_fichier(), "devis-D-12.pdf");
        assert_eq!(nom_du_fichier("devis", Some("7")), "devis-7.pdf");
        assert_eq!(nom_du_fichier("facture_acompte", Some("A-1")), "facture-acompte-A-1.pdf");
        assert!(doc("emis", None).est_emis());
    }

    #[test] // @negative — un document qui attend sa certification ne se remet pas
    fn negative_non_emis() {
        assert!(!doc("en_attente_de_certification", Some("1")).est_emis());
        assert!(!doc("refuse_par_le_dispositif", Some("1")).est_emis());
    }

    #[test] // @edge — sans référence : le type seul ; référence vide ou faite de signes : le type seul
    fn edge_sans_reference() {
        assert_eq!(nom_du_fichier("devis", None), "devis.pdf");
        assert_eq!(nom_du_fichier("devis", Some("")), "devis.pdf");
        assert_eq!(nom_du_fichier("devis", Some("///")), "devis.pdf");
        assert!(refus_trop_lourd(FICHIER_OCTETS_MAX_DEFAUT).contains("5120 Kio"));
    }

    #[test] // @security — aucun séparateur de chemin, guillemet ni retour à la ligne dans le nom
    fn security_nom_sans_echappee() {
        for r in ["../../etc/passwd", "D\"; x=y", "D\r\nX-Entete: 1", "D/1\\2", "é€-1"] {
            let n = nom_du_fichier("devis", Some(r));
            assert!(n.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)), "{r:?} → {n}");
            assert!(!n.contains(".."), "{n}");
        }
    }
}
