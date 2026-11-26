//! Le logo de l'entreprise (story S4 ; FR-010, part « logo »). Ce que le domaine en sait : les types
//! d'image acceptés, reconnus **par leurs octets** (un fichier déguisé en image est refusé), les
//! bornes techniques, et les ports. Le traitement (décodage, réduction, ré-encodage sans les
//! métadonnées) est un adaptateur (repris de Carnet). Le logo d'un compte est remplacé à chaque
//! dépôt ; un document émis garde l'image figée à son émission (`image_emise`, ADR-017, point 2).
use crate::RepoError;

/// Poids accepté au plus pour un fichier déposé, en octets (1 Mio) : borne technique, très au-delà
/// d'un logo, sous le plafond d'un hébergement modeste. Au-delà : refus (413).
pub const LOGO_OCTETS_MAX: usize = 1024 * 1024;
/// Côté le plus long du logo gardé, en pixels : une image plus grande est réduite (proportions
/// gardées), jamais agrandie. Borne technique : un logo s'imprime en tête d'un document.
pub const LOGO_COTE_MAX: u32 = 600;
/// Au-delà de ce côté (en pixels, dans l'en-tête du fichier), l'image n'est même pas décodée : refus
/// (« trop grande en dimensions »), contre une image piégée qui gonflerait en mémoire.
pub const DECODAGE_COTE_MAX: u32 = 4000;

/// Les types d'image acceptés. SVG exclu (il peut porter du script), comme dans Carnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeImage {
    Png,
    Jpeg,
    Webp,
}

impl TypeImage {
    pub const TOUS: [TypeImage; 3] = [Self::Png, Self::Jpeg, Self::Webp];

    pub fn mime(&self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }

    /// Le type annoncé par l'en-tête `Content-Type` (paramètres ignorés, casse indifférente).
    pub fn depuis_mime(mime: &str) -> Option<Self> {
        let m = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        Self::TOUS.into_iter().find(|t| t.mime() == m)
    }

    /// Le type réel, lu dans les premiers octets (signature du format) ; `None` : pas une image
    /// d'un type accepté.
    pub fn depuis_octets(o: &[u8]) -> Option<Self> {
        if o.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            Some(Self::Png)
        } else if o.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if o.len() >= 12 && &o[0..4] == b"RIFF" && &o[8..12] == b"WEBP" {
            Some(Self::Webp)
        } else {
            None
        }
    }
}

/// Refus d'un dépôt de logo, chacun nommé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusLogo {
    /// Type annoncé hors de la liste (415).
    TypeHorsListe(String),
    /// Fichier vide.
    Vide,
    /// Plus lourd que [`LOGO_OCTETS_MAX`] (413).
    TropLourd,
    /// Les octets ne sont pas ceux d'une image d'un type accepté.
    PasUneImage,
    /// Annoncé d'un type, mais d'un autre (ou d'aucun) par ses octets.
    Deguise { annonce: TypeImage, reel: TypeImage },
    /// Plus grande en dimensions que [`DECODAGE_COTE_MAX`].
    TropGrandeEnDimensions,
    /// Image illisible (tronquée, corrompue).
    Illisible,
}

impl RefusLogo {
    /// Phrase de refus, montrée telle quelle.
    pub fn message(&self) -> String {
        match self {
            Self::TypeHorsListe(t) => format!("Le logo doit être une image PNG, JPEG ou WebP (reçu : « {t} »)."),
            Self::Vide => "Le fichier du logo est vide.".into(),
            Self::TropLourd => format!("Le logo ne peut dépasser {} Kio.", LOGO_OCTETS_MAX / 1024),
            Self::PasUneImage => "Ce fichier n'est pas une image PNG, JPEG ou WebP.".into(),
            Self::Deguise { annonce, .. } => format!("Ce fichier n'est pas l'image {} qu'il annonce.", annonce.mime()),
            Self::TropGrandeEnDimensions => format!("L'image est trop grande : {DECODAGE_COTE_MAX} pixels de côté au plus."),
            Self::Illisible => "L'image est illisible (fichier tronqué ou abîmé).".into(),
        }
    }
}

/// Contrôles avant tout décodage : type annoncé, poids, signature. Rend le type réel.
pub fn verifier(mime_annonce: &str, octets: &[u8]) -> Result<TypeImage, RefusLogo> {
    let annonce = TypeImage::depuis_mime(mime_annonce).ok_or_else(|| RefusLogo::TypeHorsListe(mime_annonce.chars().take(60).collect()))?;
    if octets.is_empty() {
        return Err(RefusLogo::Vide);
    }
    if octets.len() > LOGO_OCTETS_MAX {
        return Err(RefusLogo::TropLourd);
    }
    let reel = TypeImage::depuis_octets(octets).ok_or(RefusLogo::PasUneImage)?;
    if reel != annonce {
        return Err(RefusLogo::Deguise { annonce, reel });
    }
    Ok(reel)
}

/// L'image telle que le traitement la rend : ré-encodée depuis ses pixels (aucune métadonnée).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePreparee {
    pub type_image: TypeImage,
    pub octets: Vec<u8>,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Le logo d'un compte, tel qu'il est en ligne ; `empreinte` : SHA-256 des octets ré-encodés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logo {
    pub type_image: TypeImage,
    pub octets: Vec<u8>,
    pub empreinte: String,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Port du traitement d'image : décoder (refus si illisible ou trop grande), réduire au plus à
/// [`LOGO_COTE_MAX`], ré-encoder depuis les pixels (sans métadonnées : lieu, appareil).
pub trait TraitementImage {
    fn preparer(&self, octets: &[u8], type_reel: TypeImage) -> Result<ImagePreparee, RefusLogo>;
}

/// Port du logo de l'entreprise : un par compte, remplacé à chaque dépôt.
pub trait DepotLogos {
    async fn lire(&self, compte: &str) -> Result<Option<Logo>, RepoError>;
    async fn deposer(&self, compte: &str, logo: &Logo) -> Result<(), RepoError>;
    /// Retire le logo du compte ; `false` s'il n'y en avait pas.
    async fn retirer(&self, compte: &str) -> Result<bool, RepoError>;
}

/// Une image **figée à l'émission** (`image_emise`, ADR-017 point 2), telle qu'un document émis la
/// cite par son empreinte : son type (celui du ré-encodage) et ses octets. Story S4, lue par le rendu
/// (5.1) : un document s'imprime avec cette image-là, jamais avec le logo du jour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFigee {
    pub type_image: TypeImage,
    pub octets: Vec<u8>,
}

/// Port de lecture des images figées (S4). Une empreinte d'un autre compte, ou inconnue : `None`
/// (même réponse qu'une image absente).
pub trait ImagesFigees {
    async fn image_figee(&self, compte: &str, empreinte: &str) -> Result<Option<ImageFigee>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];
    const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0];

    #[test] // @happy — type annoncé et signature concordants
    fn happy_types_reconnus() {
        assert_eq!(verifier("image/png", PNG), Ok(TypeImage::Png));
        assert_eq!(verifier("IMAGE/JPEG; charset=x", JPEG), Ok(TypeImage::Jpeg));
        assert_eq!(TypeImage::depuis_octets(b"RIFF\0\0\0\0WEBPVP8 "), Some(TypeImage::Webp));
    }

    #[test] // @negative — type hors liste (SVG compris), vide, trop lourd, pas une image
    fn negative_refus() {
        assert!(matches!(verifier("image/svg+xml", PNG), Err(RefusLogo::TypeHorsListe(_))));
        assert!(matches!(verifier("text/plain", PNG), Err(RefusLogo::TypeHorsListe(_))));
        assert_eq!(verifier("image/png", &[]), Err(RefusLogo::Vide));
        let lourd = [PNG, &vec![0u8; LOGO_OCTETS_MAX][..]].concat();
        assert_eq!(verifier("image/png", &lourd), Err(RefusLogo::TropLourd));
        assert_eq!(verifier("image/png", b"bonjour, je suis un texte"), Err(RefusLogo::PasUneImage));
    }

    #[test] // @edge — exactement le poids permis : accepté
    fn edge_poids_limite() {
        let juste = [PNG, &vec![0u8; LOGO_OCTETS_MAX - PNG.len()][..]].concat();
        assert_eq!(verifier("image/png", &juste), Ok(TypeImage::Png));
    }

    #[test] // @security — fichier déguisé (JPEG annoncé PNG, script annoncé image) : refusé, nommé
    fn security_deguise() {
        assert_eq!(verifier("image/png", JPEG), Err(RefusLogo::Deguise { annonce: TypeImage::Png, reel: TypeImage::Jpeg }));
        assert_eq!(verifier("image/png", b"<svg onload=alert(1)>"), Err(RefusLogo::PasUneImage));
        assert!(RefusLogo::TypeHorsListe("<script>".into()).message().contains("PNG"));
    }
}
