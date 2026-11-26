//! Story 1.5 — récupérer une copie structurée de ses données (FR-005 ; ADR-018). Ce que le domaine
//! en sait : la forme des données d'un compte telles que la copie les porte (lues dans **une seule
//! transaction de lecture**, port [`DonneesCopie`]), le nom de l'archive, les règles des noms de
//! fichiers dans l'archive (ASCII, aucun chemin qui en sorte, uniques), et les motifs d'un fichier
//! présentable absent. Le conteneur (ZIP) et le manifeste sont dans l'adaptateur
//! (`adaptateurs::archive`), repris par l'export comptable (7.5) et les documents conservés (8.2).
//!
//! **Jamais dans la copie** (ADR-018, point 3) : empreinte de mot de passe, secrets et empreintes de
//! session ou de lien, jetons d'acceptation, file des courriels, journaux, données d'un autre
//! compte. Les types d'ici ne les portent pas : rien ne peut les y faire entrer.
use coeur::commun::DateCalendaire;

use crate::logo::ImageFigee;
use crate::RepoError;

/// Nom du format, en tête de `donnees.json` (ADR-018, point 3).
pub const FORMAT: &str = "devis-factures.copie";
/// Version du format (ADR-018, point 4) : un ajout de champ facultatif la garde ; un retrait, un
/// renommage ou un changement de sens l'incrémente, et c'est une rupture soumise à un humain.
pub const VERSION_FORMAT: u32 = 1;
/// Périmètre de la copie du titulaire (1.5) ; 8.2 écrira `documents-conserves`.
pub const PERIMETRE_COMPTE: &str = "compte";

/// Les fichiers fixes de l'archive.
pub const FICHIER_LISEZMOI: &str = "LISEZMOI.txt";
pub const FICHIER_DONNEES: &str = "donnees.json";
pub const FICHIER_SCHEMA: &str = "schema/donnees.schema.json";
/// Le dossier des fichiers présentables.
pub const DOSSIER_DOCUMENTS: &str = "documents/";

/// Motif d'un fichier présentable absent : le document attend sa certification, ou a été refusé par
/// le dispositif (son état d'émission, tel quel).
pub const MOTIF_NON_EMIS: &str = "document_non_emis";
/// Motif : le fichier dépasserait la borne de taille (ADR-012).
pub const MOTIF_TROP_LOURD: &str = "fichier_trop_lourd";
/// Motif : le rendu a échoué ; la copie est rendue quand même, sans ce fichier.
pub const MOTIF_RENDU_EN_ECHEC: &str = "rendu_en_echec";

/// `copie-donnees-AAAA-MM-JJ.zip` (date du jour dans le fuseau du profil, P14).
pub fn nom_de_l_archive(jour: DateCalendaire) -> String {
    format!("copie-donnees-{jour}.zip")
}

/// Un nom de fichier sûr dans une archive : ASCII imprimable, chemin relatif fait de segments non
/// vides, sans `.` ni `..`, sans barre oblique inverse, ni deux-points, ni guillemet. Aucun fichier
/// de l'archive ne peut ainsi s'écrire hors du dossier où on l'ouvre.
pub fn nom_sur(nom: &str) -> bool {
    !nom.is_empty()
        && nom.len() <= 200
        && nom.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
        && nom.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

/// Rend `nom` unique parmi `pris` : `facture-F-1.pdf`, puis `facture-F-1-2.pdf`, `facture-F-1-3.pdf`…
/// (deux documents sans référence, ou deux références qui se réduisent au même nom).
pub fn nom_unique(nom: &str, pris: &[String]) -> String {
    if !pris.iter().any(|p| p == nom) {
        return nom.to_string();
    }
    let (base, ext) = match nom.rfind('.') {
        Some(i) if i > 0 => (&nom[..i], &nom[i..]),
        _ => (nom, ""),
    };
    (2..)
        .map(|n| format!("{base}-{n}{ext}"))
        .find(|candidat| !pris.iter().any(|p| p == candidat))
        .expect("une suite infinie de candidats")
}

/// Un montant tel que la copie l'écrit : un entier d'unités mineures, sa monnaie et son nombre de
/// décimales (lu dans le profil ; `None` : la monnaie n'est connue d'aucun profil du catalogue).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MontantCopie {
    pub unites_mineures: i64,
    pub monnaie: String,
    pub decimales: Option<u8>,
}

/// Une monnaie gardée sans ses décimales : ce que l'adaptateur lit de la base. L'application y ajoute
/// le nombre de décimales tiré du profil.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SommeLue {
    pub unites_mineures: i64,
    pub monnaie: String,
}

/// L'identité de l'entreprise (2.1), son pays, son régime et ses déclarations (2.2, clés du profil),
/// ses références bancaires (2.4). Un compte qui n'a pas encore décrit son entreprise : `None`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EntrepriseCopiee {
    pub nom: String,
    pub forme: String,
    pub activite: String,
    pub adresse: String,
    pub ville: String,
    pub telephone: String,
    pub courriel: String,
    pub references_bancaires: String,
    pub pays: Option<String>,
    pub regime: Option<String>,
    pub declarations: Vec<String>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Un identifiant légal (2.4, 3.4) : son type, clé du profil, et sa valeur, dans l'ordre saisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifiantCopie {
    pub type_identifiant: String,
    pub valeur: String,
}

/// Une fiche client (3.1 à 3.4, 3.7), courante ou archivée (`archive_le`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClientCopie {
    pub id: String,
    pub nom: String,
    pub type_client: String,
    pub adresse: Option<String>,
    pub ville: Option<String>,
    pub telephone: Option<String>,
    pub adresse_electronique: Option<String>,
    pub notes: Option<String>,
    pub qualites: Vec<String>,
    pub identifiants: Vec<IdentifiantCopie>,
    pub archive_le: Option<String>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Une prestation habituelle (4.13).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrestationCopiee<M = MontantCopie> {
    pub id: String,
    pub designation: String,
    pub unite: Option<String>,
    pub prix_unitaire: Option<M>,
    pub traitement: Option<String>,
    pub operation: Option<String>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Une ligne d'un brouillon (devis ou facture). La quantité est le texte exact de la base (jamais un
/// nombre à virgule flottante).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LigneCopiee<M = MontantCopie> {
    pub rang: u32,
    pub designation: String,
    pub quantite: String,
    pub unite: Option<String>,
    pub prix_unitaire: Option<M>,
    pub remise: Option<M>,
    pub traitement: Option<String>,
    pub operation: Option<String>,
}

/// Une exclusion ou dispense déclarée sur un brouillon (4.11) : prélèvement, sorte et motif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusionCopiee {
    pub prelevement: String,
    pub sorte: String,
    pub motif: String,
}

/// Un brouillon, de devis (4.1) ou de facture (6.2) : ce qui n'est pas encore émis. Sans client :
/// « à rattacher ».
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrouillonCopie<M = MontantCopie> {
    pub id: String,
    /// `devis`, `facture` ou `facture_acompte` (6.9).
    pub type_document: String,
    pub client_id: Option<String>,
    /// La validité d'un devis.
    pub validite: Option<String>,
    /// L'échéance d'une facture.
    pub echeance: Option<String>,
    pub notes: Option<String>,
    pub conditions: Option<String>,
    pub exclusions: Vec<ExclusionCopiee>,
    /// Le devis accepté dont la facture vient (6.1).
    pub devis_origine: Option<String>,
    pub lignes: Vec<LigneCopiee<M>>,
    pub version: u64,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Un droit né d'un paiement (6.13), gardé avec lui : les valeurs du profil qui ont servi, en texte
/// canonique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroitCopie<M = MontantCopie> {
    pub prelevement: String,
    pub libelle: String,
    pub montant: M,
    pub regle_attente: Option<String>,
    pub valeurs: String,
}

/// Un paiement reçu d'une facture émise (6.6), contre-passation comprise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaiementCopie<M = MontantCopie> {
    pub id: String,
    pub date: String,
    pub montant: M,
    pub moyen: String,
    pub note: Option<String>,
    pub contre_passe: Option<String>,
    pub enregistre_le: String,
    pub droits: Vec<DroitCopie<M>>,
}

/// Une remise (5.4, 6.11 : par courriel ; 5.7 : par un lien de consultation) : `trace_remise`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemiseCopiee {
    pub id: String,
    pub voie: String,
    pub destinataire: String,
    pub remise_le: String,
}

/// La réponse notée d'un devis (4.8, 5.6) : `reponse_devis`, avec l'adresse à laquelle le client a
/// reçu son code quand il a répondu par le lien (S7VB-E12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReponseCopiee {
    pub reponse: String,
    pub notee_le: String,
    pub notee_par: String,
    pub adresse_code: Option<String>,
    pub version_devis: Option<u64>,
}

/// Un document émis (S0.19) : ses colonnes figées, et son **instantané recopié tel qu'il est gardé**
/// (jamais recalculé, G4), avec son empreinte de contenu ; ses paiements et ses traces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentCopie<M = MontantCopie> {
    pub id: String,
    /// Clé générique du type (`devis`, `facture`, `facture_acompte`, `avoir`).
    pub type_document: String,
    /// État d'émission (`emis`, `en_attente_de_certification`, `refuse_par_le_dispositif`).
    pub etat_emission: String,
    /// État de suivi du devis ou de la facture d'où vient le document (`envoye`, `accepte`…,
    /// `emise`, `envoyee`) ; `None` : aucun.
    pub etat_suivi: Option<String>,
    /// L'identifiant du devis ou du brouillon de facture d'où vient le document.
    pub origine_id: Option<String>,
    pub reference: Option<String>,
    pub emis_le: String,
    pub document_origine: Option<String>,
    pub client: Option<String>,
    pub fuseau: String,
    pub base_des_fuseaux: String,
    pub profil_code: String,
    pub profil_revision: u32,
    pub profil_empreinte: String,
    pub coeur_version: String,
    pub coeur_empreinte: String,
    /// La durée de conservation figée à l'émission ; `None` : « non renseignée » au profil (absente
    /// de la copie, G7).
    pub conservation_mois: Option<u32>,
    pub instantane: String,
    pub empreinte_contenu: String,
    pub paiements: Vec<PaiementCopie<M>>,
    pub remises: Vec<RemiseCopiee>,
    pub reponse: Option<ReponseCopiee>,
    /// L'image figée que l'instantané cite (pour refaire le fichier présentable ; elle n'entre pas
    /// dans `donnees.json`).
    pub logo: Option<ImageFigee>,
}

/// Toutes les données d'un compte, lues dans une seule transaction de lecture, avec les sommes
/// telles que la base les garde (`M = SommeLue`) ou complétées de leurs décimales (`M = MontantCopie`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DonneesDuCompte<M = MontantCopie> {
    pub entreprise: Option<EntrepriseCopiee>,
    pub identifiants_legaux: Vec<IdentifiantCopie>,
    pub clients: Vec<ClientCopie>,
    pub prestations: Vec<PrestationCopiee<M>>,
    pub brouillons: Vec<BrouillonCopie<M>>,
    pub documents_emis: Vec<DocumentCopie<M>>,
}

/// Port de lecture de la copie : **une seule transaction de lecture** du propriétaire, en lecture
/// répétable, ouverte avant la première lecture : rien de ce qui s'écrit pendant la copie n'y entre
/// à moitié. Rien d'un autre compte.
pub trait DonneesCopie {
    async fn lire(&self, compte: &str) -> Result<DonneesDuCompte<SommeLue>, RepoError>;
}

/// Le texte de `LISEZMOI.txt` : ce que contient la copie, la version du format, comment la relire,
/// la date de production. Aucune donnée du compte.
pub fn lisezmoi(produite_le: &str) -> String {
    format!(
        "Copie de vos données — Devis-Factures\n\
         ======================================\n\n\
         Produite le {produite_le} (temps universel).\n\
         Format « {FORMAT} », version {VERSION_FORMAT}.\n\n\
         Ce que contient cette archive :\n\
         - {FICHIER_DONNEES} : toutes vos données, en un seul fichier JSON (UTF-8) : votre entreprise,\n\
           ses identifiants, vos clients (archivés compris), vos prestations, vos brouillons et chaque\n\
           document émis, avec son contenu figé tel qu'il est gardé, ses paiements et ses envois.\n\
         - {FICHIER_SCHEMA} : la description de {FICHIER_DONNEES} (schéma JSON, version 2020-12),\n\
           pour qu'un autre logiciel la relise sans deviner.\n\
         - {DOSSIER_DOCUMENTS} : le fichier PDF de chaque document émis, refait depuis son contenu figé.\n\
           Un document qui n'a pas de fichier le dit dans {FICHIER_DONNEES} (« fichier » vide, et son motif).\n\
         - manifeste.json : écrit en dernier, la liste de chaque fichier de l'archive avec sa taille et\n\
           son empreinte SHA-256, et la marque « complet ». Une archive sans manifeste, ou dont une\n\
           taille ou une empreinte ne correspond pas, est incomplète : demandez une nouvelle copie.\n\n\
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

    #[test] // @happy — nom de l'archive au jour donné ; noms des fichiers fixes sûrs
    fn happy_noms() {
        assert_eq!(nom_de_l_archive(DateCalendaire::analyser("2026-11-21").unwrap()), "copie-donnees-2026-11-21.zip");
        for n in [FICHIER_LISEZMOI, FICHIER_DONNEES, FICHIER_SCHEMA, "documents/facture-F-1.pdf", "manifeste.json"] {
            assert!(nom_sur(n), "{n}");
        }
        let t = lisezmoi("2026-11-21T10:00:00Z");
        assert!(t.contains(FORMAT) && t.contains("version 1") && t.contains("2026-11-21T10:00:00Z"));
    }

    #[test] // @negative — chemin qui sort de l'archive, absolu, vide, non ASCII : refusé
    fn negative_noms_refuses() {
        for n in ["", "/etc/passwd", "../x", "documents/../../x", "a//b", "a/./b", "documents\\x.pdf", "é.pdf", "C:x", "a b", "x\"y", &"a".repeat(201)] {
            assert!(!nom_sur(n), "{n:?}");
        }
    }

    #[test] // @edge — deux documents au même nom : le second suffixé, puis le troisième ; sans extension
    fn edge_noms_uniques() {
        let mut pris = vec!["documents/devis.pdf".to_string()];
        let n2 = nom_unique("documents/devis.pdf", &pris);
        assert_eq!(n2, "documents/devis-2.pdf");
        pris.push(n2);
        assert_eq!(nom_unique("documents/devis.pdf", &pris), "documents/devis-3.pdf");
        assert_eq!(nom_unique("documents/libre.pdf", &pris), "documents/libre.pdf");
        assert_eq!(nom_unique("sans", &["sans".to_string()]), "sans-2");
    }

    #[test] // @security — le texte d'accompagnement ne porte aucune donnée : rien que le format et la date
    fn security_lisezmoi_sans_donnee() {
        let a = lisezmoi("X");
        let b = lisezmoi("Y");
        assert_eq!(a.replace('X', ""), b.replace('Y', ""));
        assert!(!a.contains('@') && a.chars().all(|c| !c.is_control() || c == '\n'));
    }
}
