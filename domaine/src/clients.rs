//! Clients (stories 3.1 à 3.3, FR-020 à FR-022) — **Rust pur**. Une `FicheClient` : nom obligatoire,
//! type (particulier ou entreprise), coordonnées et notes facultatives. Le téléphone est facultatif
//! (minimisation, NF-13 ; ADR-016, point 12). Les identifiants et les qualités du client viennent avec
//! 3.4 (contre le profil), la recherche avec 3.5, l'archivage avec 3.7.
//!
//! Les bornes sont celles de l'architecture (Couche 1, « Longueurs maximales des textes ») : comptées
//! en caractères après retrait des espaces de tête et de fin, jamais tronquées ; le mécanisme est celui
//! du cœur (`coeur::commun::TexteBorne`, décision E12 de l'architecture v0.9), les **maxima** sont les
//! constantes de ce module, hors du cœur. Chaque règle non tenue est une phrase en français, toutes listées.
//!
//! Une fiche est versionnée et créée sous un identifiant tiré par l'écran (S0.12) : le port de sa
//! persistance est `crate::ecriture::DepotVersionne<FicheClient>`, vu du seul compte qui écrit.
#![allow(async_fn_in_trait)]

use coeur::commun::{ErreurCommun, RegleTexte, TexteBorne};

use crate::ecriture::Versionnee;
use crate::identite::Adresse;
use crate::RepoError;

pub const NOM_MAX: usize = 100;
pub const ADRESSE_POSTALE_MAX: usize = 200;
pub const VILLE_MAX: usize = 100;
pub const TELEPHONE_MAX: usize = 30;
pub const NOTES_MAX: usize = 2000;

/// Particulier ou entreprise : une liste fermée du produit (FR-020), pas d'un pays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeDeClient {
    Particulier,
    Entreprise,
}

impl TypeDeClient {
    pub fn as_str(&self) -> &'static str {
        match self {
            TypeDeClient::Particulier => "particulier",
            TypeDeClient::Entreprise => "entreprise",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "particulier" => Some(TypeDeClient::Particulier),
            "entreprise" => Some(TypeDeClient::Entreprise),
            _ => None,
        }
    }
}

/// Ce que l'écran envoie, tel quel (textes bruts) : la fiche ne se construit que valide.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieClient {
    pub nom: String,
    pub type_client: Option<TypeDeClient>,
    pub adresse: Option<String>,
    pub ville: Option<String>,
    pub telephone: Option<String>,
    pub adresse_electronique: Option<String>,
    pub notes: Option<String>,
}

/// Une fiche client **valide** : textes retirés de leurs espaces de tête et de fin, champs
/// facultatifs vides ramenés à « absent », adresse électronique normalisée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FicheClient {
    nom: String,
    type_client: TypeDeClient,
    adresse: Option<String>,
    ville: Option<String>,
    telephone: Option<String>,
    adresse_electronique: Option<String>,
    notes: Option<String>,
}

pub const MESSAGE_TYPE_OBLIGATOIRE: &str = "Le type de client est obligatoire : particulier ou entreprise.";

/// La phrase d'une règle de texte non tenue, pour le champ nommé.
fn phrase(e: &ErreurCommun, libelle: &str) -> String {
    match e {
        ErreurCommun::TexteObligatoire { .. } => format!("{libelle} est obligatoire."),
        ErreurCommun::TexteTropLong { max, .. } => format!("{libelle} ne peut dépasser {max} caractères."),
        _ => format!("{libelle} tient sur une seule ligne."),
    }
}

fn texte(regles: &mut Vec<String>, libelle: &'static str, valeur: &str, regle: RegleTexte) -> Option<String> {
    match TexteBorne::construire(libelle, valeur, regle) {
        Ok(t) => Some(t.as_str().to_string()),
        Err(e) => {
            regles.push(phrase(&e, libelle));
            None
        }
    }
}

fn facultatif(regles: &mut Vec<String>, libelle: &'static str, valeur: &Option<String>, max: usize, une_ligne: bool) -> Option<String> {
    let v = valeur.as_deref().unwrap_or("");
    if v.trim().is_empty() {
        return None;
    }
    texte(regles, libelle, v, RegleTexte { max, obligatoire: false, une_ligne })
}

impl FicheClient {
    /// Construit la fiche depuis une saisie ; toutes les règles non tenues sont listées.
    pub fn new(s: &SaisieClient) -> Result<Self, Vec<String>> {
        let mut regles = Vec::new();
        let nom = texte(&mut regles, "Le nom", &s.nom, RegleTexte { max: NOM_MAX, obligatoire: true, une_ligne: true });
        if s.type_client.is_none() {
            regles.push(MESSAGE_TYPE_OBLIGATOIRE.into());
        }
        let adresse = facultatif(&mut regles, "L'adresse", &s.adresse, ADRESSE_POSTALE_MAX, false);
        let ville = facultatif(&mut regles, "La ville", &s.ville, VILLE_MAX, true);
        let telephone = facultatif(&mut regles, "Le téléphone", &s.telephone, TELEPHONE_MAX, true);
        let adresse_electronique = match s.adresse_electronique.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(a) => match Adresse::new(a) {
                Ok(a) => Some(a.as_str().to_string()),
                Err(r) => {
                    regles.extend(r);
                    None
                }
            },
        };
        let notes = facultatif(&mut regles, "Les notes", &s.notes, NOTES_MAX, false);
        match (nom, s.type_client) {
            (Some(nom), Some(type_client)) if regles.is_empty() => {
                Ok(Self { nom, type_client, adresse, ville, telephone, adresse_electronique, notes })
            }
            _ => Err(regles),
        }
    }

    pub fn nom(&self) -> &str {
        &self.nom
    }
    pub fn type_client(&self) -> TypeDeClient {
        self.type_client
    }
    pub fn adresse(&self) -> Option<&str> {
        self.adresse.as_deref()
    }
    pub fn ville(&self) -> Option<&str> {
        self.ville.as_deref()
    }
    pub fn telephone(&self) -> Option<&str> {
        self.telephone.as_deref()
    }
    pub fn adresse_electronique(&self) -> Option<&str> {
        self.adresse_electronique.as_deref()
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    /// Relit une fiche gardée en base, sans revalider les longueurs (architecture, « Pourquoi
    /// réversible » : une fiche plus longue qu'une borne abaissée reste lisible).
    pub fn relue(nom: String, type_client: TypeDeClient, adresse: Option<String>, ville: Option<String>, telephone: Option<String>, adresse_electronique: Option<String>, notes: Option<String>) -> Self {
        Self { nom, type_client, adresse, ville, telephone, adresse_electronique, notes }
    }
}

/// Une fiche en ligne : son identifiant, son contenu, sa version ; story 3.7 : la date de son
/// archivage (horodatage du service), vide pour un client courant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientEnLigne {
    pub id: String,
    pub fiche: Versionnee<FicheClient>,
    pub archive_le: Option<String>,
}

impl ClientEnLigne {
    pub fn est_archive(&self) -> bool {
        self.archive_le.is_some()
    }
}

// --- Story 3.7 (FR-027, défaut N7) : retirer un client, l'archiver ou le supprimer -----------------
//
// **Le service choisit**, l'appelant ne choisit pas : un client cité par un document (brouillon
// compris, ou document émis par la colonne `document_emis.client`) s'archive ; un client que rien ne
// cite se supprime, avec ses identifiants. Une fiche archivée est **en lecture seule** (on la
// rétablit pour la modifier) et ne se rattache à aucun nouveau brouillon ; un brouillon qui l'avait
// déjà la garde (proposition du PM).

/// Code stable du refus « client archivé » (architecture, « Retirer un client » : `client_archive`).
pub const CODE_CLIENT_ARCHIVE: &str = "client_archive";
pub const MESSAGE_RATTACHER_ARCHIVE: &str = "Ce client est archivé : il ne se rattache plus à un nouveau document. Rétablissez-le d'abord, depuis la liste des clients archivés.";
pub const MESSAGE_MODIFIER_ARCHIVE: &str = "Ce client est archivé : sa fiche ne se modifie pas. Rétablissez-le d'abord.";
pub const MESSAGE_RETRAIT_NON_CONFIRME: &str = "Le retrait d'un client doit être confirmé.";
pub const MESSAGE_PAS_ARCHIVE: &str = "Ce client n'est pas archivé : il n'y a rien à rétablir.";

/// Une fiche archivée est en lecture seule : sa modification (fiche, identifiants, qualités) est
/// refusée, avec le chemin à suivre.
pub fn modification_permise(c: &ClientEnLigne) -> Result<(), &'static str> {
    if c.est_archive() { Err(MESSAGE_MODIFIER_ARCHIVE) } else { Ok(()) }
}

/// Rattacher un client à un brouillon : refusé s'il est archivé, **sauf** s'il est déjà le client de
/// ce brouillon (`deja_rattache`) : modifier un brouillon dont le client a été archivé entre-temps
/// reste permis (architecture, « Client archivé »).
pub fn rattachement_permis(c: &ClientEnLigne, deja_rattache: bool) -> Result<(), &'static str> {
    if c.est_archive() && !deja_rattache { Err(MESSAGE_RATTACHER_ARCHIVE) } else { Ok(()) }
}

/// Issue d'un retrait, choisie par le service dans une seule écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retrait {
    /// Rien ne le citait : la fiche et ses identifiants sont effacés.
    Supprime,
    /// Cité par un document : archivé (version suivante), ses documents inchangés.
    Archive(ClientEnLigne),
    /// La fiche a changé depuis la version lue : rien n'est fait ; voici la fiche en ligne.
    Perime(ClientEnLigne),
    /// Aucune fiche sous cet identifiant pour ce compte (déjà supprimée, ou d'un autre).
    Absent,
}

/// Issue d'un rétablissement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retablissement {
    /// Redevenu courant (version suivante).
    Retabli(ClientEnLigne),
    /// Il n'était pas archivé : rien n'est fait ; voici la fiche en ligne.
    PasArchive(ClientEnLigne),
    Perime(ClientEnLigne),
    Absent,
}

/// Retirer et rétablir, **vus du seul compte donné**, chacun dans une transaction du propriétaire :
/// la fiche lue en la verrouillant, sa version vérifiée, puis l'écriture.
pub trait RetraitClients {
    async fn retirer_si_version(&self, compte: &str, id: &str, depuis: crate::version::Version) -> Result<Retrait, RepoError>;
    async fn retablir_si_version(&self, compte: &str, id: &str, depuis: crate::version::Version) -> Result<Retablissement, RepoError>;
}

/// Story 3.5 (FR-025) : un texte cherché a la borne du nom, comptée sur le texte **saisi, avant
/// pliage** (architecture, Couche 1, « Longueurs maximales des textes ») ; une recherche rend au plus
/// `RESULTATS_MAX` fiches, et dit s'il y en a d'autres (« affinez »).
pub const RECHERCHE_MAX: usize = NOM_MAX;
pub const RESULTATS_MAX: usize = 50;

/// Recherche des clients par une partie de leur nom, **vue du seul compte donné** (story 3.5). Le
/// pliage des accents, de la casse et des espaces est fait par l'adaptateur (bibliothèque Unicode,
/// hors du domaine) sur le texte comme sur la clé gardée de chaque fiche (`nom_cle`) ; `%`, `_` et
/// `\` sont cherchés comme des caractères. Rangés par clé pliée ; au plus `au_plus` fiches. Une fiche
/// dont la clé n'est pas encore écrite n'est pas trouvée.
/// Story 3.7 : `archives` choisit la liste où l'on cherche (courants, ou archivés).
pub trait RechercheClients {
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize, archives: bool) -> Result<Vec<ClientEnLigne>, RepoError>;
}

/// Lectures des clients, **vues du seul compte donné** : un identifiant d'un autre compte n'existe
/// pas pour ce compte. Les écritures passent par `DepotVersionne<FicheClient>`.
pub trait LecturesClients {
    /// Tous les clients du compte, courants et archivés (story 3.7 : `archive_le` les distingue), dans
    /// un ordre stable (par nom, puis par identifiant). `lire` rend aussi une fiche archivée : un
    /// brouillon qui la cite la montre encore.
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError>;
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saisie(nom: &str) -> SaisieClient {
        SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }
    }

    #[test] // @happy — particulier, entreprise, fiche complète ; textes retirés de leurs espaces
    fn happy_fiches() {
        let f = FicheClient::new(&saisie("  Awa Diallo ")).unwrap();
        assert_eq!((f.nom(), f.type_client(), f.telephone()), ("Awa Diallo", TypeDeClient::Particulier, None));
        let complete = SaisieClient {
            nom: "Atelier du Fleuve".into(),
            type_client: Some(TypeDeClient::Entreprise),
            adresse: Some("Rue 12\nQuartier du marché".into()),
            ville: Some("Ville d'essai".into()),
            telephone: Some(" +000 00 00 00 00 ".into()),
            adresse_electronique: Some(" Contact@Atelier.INVALID".into()),
            notes: Some("Paie à la livraison.".into()),
        };
        let f = FicheClient::new(&complete).unwrap();
        assert_eq!(f.type_client().as_str(), "entreprise");
        assert_eq!(f.adresse(), Some("Rue 12\nQuartier du marché"));
        assert_eq!(f.telephone(), Some("+000 00 00 00 00"));
        assert_eq!(f.adresse_electronique(), Some("contact@atelier.invalid"));
    }

    #[test] // @negative — nom vide ou fait d'espaces ; adresse électronique mal formée ; type absent ;
            // toutes les règles listées
    fn negative_refus() {
        assert_eq!(FicheClient::new(&saisie("")), Err(vec!["Le nom est obligatoire.".to_string()]));
        assert_eq!(FicheClient::new(&saisie("   ")), Err(vec!["Le nom est obligatoire.".to_string()]));
        let s = SaisieClient { nom: " ".into(), type_client: None, adresse_electronique: Some("pas une adresse".into()), ..Default::default() };
        let r = FicheClient::new(&s).unwrap_err();
        assert_eq!(r.len(), 3, "{r:?}");
        assert!(r.contains(&MESSAGE_TYPE_OBLIGATOIRE.to_string()));
        assert_eq!(TypeDeClient::parse("association"), None);
    }

    #[test] // @edge — seul le nom ; champs facultatifs vides ramenés à « absent » ; bornes exactes ;
            // une ligne pour le nom, plusieurs pour l'adresse et les notes ; accents comptés en caractères
    fn edge_bornes() {
        let s = SaisieClient { telephone: Some("   ".into()), notes: Some(String::new()), ..saisie("Awa") };
        let f = FicheClient::new(&s).unwrap();
        assert_eq!((f.telephone(), f.notes()), (None, None));
        assert!(FicheClient::new(&saisie(&"é".repeat(NOM_MAX))).is_ok());
        assert_eq!(FicheClient::new(&saisie(&"é".repeat(NOM_MAX + 1))), Err(vec!["Le nom ne peut dépasser 100 caractères.".to_string()]));
        assert_eq!(FicheClient::new(&saisie("Awa\nDiallo")), Err(vec!["Le nom tient sur une seule ligne.".to_string()]));
        let longues = SaisieClient {
            adresse: Some("a".repeat(ADRESSE_POSTALE_MAX + 1)),
            ville: Some("v".repeat(VILLE_MAX + 1)),
            telephone: Some("1".repeat(TELEPHONE_MAX + 1)),
            notes: Some("n".repeat(NOTES_MAX + 1)),
            ..saisie("Awa")
        };
        assert_eq!(FicheClient::new(&longues).unwrap_err().len(), 4, "jamais de troncature");
        let au_bord = SaisieClient { notes: Some("n\n".repeat(NOTES_MAX / 2)), ..saisie("Awa") };
        assert!(FicheClient::new(&au_bord).is_ok());
    }

    #[test] // @security — un texte piégé est gardé tel quel (l'écran l'échappe), jamais interprété ;
            // les types relus de la base ne sont que les deux de la liste
    fn security_texte_piege() {
        let piege = "<script>alert(1)</script>";
        let f = FicheClient::new(&SaisieClient { notes: Some(piege.into()), ..saisie(piege) }).unwrap();
        assert_eq!((f.nom(), f.notes()), (piege, Some(piege)));
        for t in [TypeDeClient::Particulier, TypeDeClient::Entreprise] {
            assert_eq!(TypeDeClient::parse(t.as_str()), Some(t));
        }
        assert_eq!(TypeDeClient::parse("PARTICULIER"), None);
    }

    fn en_ligne(archive_le: Option<&str>) -> ClientEnLigne {
        let fiche = Versionnee { donnee: FicheClient::new(&saisie("Awa")).unwrap(), version: crate::version::Version::initiale() };
        ClientEnLigne { id: "c".into(), fiche, archive_le: archive_le.map(Into::into) }
    }

    #[test] // @happy (3.7) — un client courant se modifie et se rattache
    fn happy_client_courant() {
        let c = en_ligne(None);
        assert!(!c.est_archive());
        assert_eq!(modification_permise(&c), Ok(()));
        assert_eq!(rattachement_permis(&c, false), Ok(()));
    }

    #[test] // @negative (3.7) — une fiche archivée ne se modifie pas et ne se rattache pas à un brouillon
    fn negative_fiche_archivee() {
        let c = en_ligne(Some("2026-11-19T08:30:00Z"));
        assert_eq!(modification_permise(&c), Err(MESSAGE_MODIFIER_ARCHIVE));
        assert_eq!(rattachement_permis(&c, false), Err(MESSAGE_RATTACHER_ARCHIVE));
        assert!(MESSAGE_MODIFIER_ARCHIVE.contains("Rétablissez"), "le refus propose de le rétablir");
    }

    #[test] // @edge (3.7) — un brouillon qui avait déjà ce client le garde : son rattachement reste permis
    fn edge_deja_rattache() {
        assert_eq!(rattachement_permis(&en_ligne(Some("2026-11-19T08:30:00Z")), true), Ok(()));
    }

    #[test] // @security (3.7) — le code du refus est stable, et aucun message ne nomme une donnée de la fiche
    fn security_refus_stables() {
        assert_eq!(CODE_CLIENT_ARCHIVE, "client_archive");
        for m in [MESSAGE_RATTACHER_ARCHIVE, MESSAGE_MODIFIER_ARCHIVE, MESSAGE_RETRAIT_NON_CONFIRME, MESSAGE_PAS_ARCHIVE] {
            assert!(!m.contains("Awa"), "{m}");
        }
    }
}
