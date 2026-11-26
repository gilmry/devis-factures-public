//! Traitement d'image du logo (story S4) avec la bibliothèque `image` : décodage borné (une image
//! illisible, ou trop grande en dimensions, est refusée), réduction au plus à `LOGO_COTE_MAX`,
//! **ré-encodage** depuis les pixels — les métadonnées (EXIF, dont la géolocalisation, et le modèle
//! de l'appareil) ne sont jamais recopiées. Sortie en JPEG (qualité 85), ou en PNG quand l'image a
//! de la transparence.
//!
//! Repris de Carnet (`adaptateurs/src/image.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduit** : une seule variante (le logo), au lieu de trois (original, moyen, vignette) ; bornes
//! du domaine (`domaine::logo`) au lieu de celles du média de Carnet, plus serrées (4 000 px de
//! côté, 128 Mio d'allocation au décodage) ; refus nommés du domaine ; dimensions lues dans
//! l'en-tête avant tout décodage.
use std::io::Cursor;

use domaine::logo::{ImagePreparee, RefusLogo, TraitementImage, TypeImage, DECODAGE_COTE_MAX, LOGO_COTE_MAX};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageFormat, ImageReader};

pub struct TraitementImageNatif;

fn format(t: TypeImage) -> ImageFormat {
    match t {
        TypeImage::Jpeg => ImageFormat::Jpeg,
        TypeImage::Png => ImageFormat::Png,
        TypeImage::Webp => ImageFormat::WebP,
    }
}

fn encoder(img: &DynamicImage, transparence: bool) -> Result<Vec<u8>, RefusLogo> {
    let mut sortie = Vec::new();
    if transparence {
        img.write_to(&mut Cursor::new(&mut sortie), ImageFormat::Png).map_err(|_| RefusLogo::Illisible)?;
    } else {
        let rgb = img.to_rgb8();
        JpegEncoder::new_with_quality(&mut sortie, 85).encode_image(&rgb).map_err(|_| RefusLogo::Illisible)?;
    }
    Ok(sortie)
}

fn limites() -> image::Limits {
    let mut l = image::Limits::default();
    l.max_image_width = Some(DECODAGE_COTE_MAX);
    l.max_image_height = Some(DECODAGE_COTE_MAX);
    l.max_alloc = Some(128 * 1024 * 1024);
    l
}

impl TraitementImage for TraitementImageNatif {
    fn preparer(&self, octets: &[u8], type_reel: TypeImage) -> Result<ImagePreparee, RefusLogo> {
        // Les dimensions se lisent dans l'en-tête : une image piégée ne se décode pas.
        let (l, h) = ImageReader::with_format(Cursor::new(octets), format(type_reel)).into_dimensions().map_err(|_| RefusLogo::Illisible)?;
        if l > DECODAGE_COTE_MAX || h > DECODAGE_COTE_MAX {
            return Err(RefusLogo::TropGrandeEnDimensions);
        }
        let mut lecteur = ImageReader::with_format(Cursor::new(octets), format(type_reel));
        lecteur.limits(limites());
        let img = lecteur.decode().map_err(|_| RefusLogo::Illisible)?;
        let transparence = img.color().has_alpha();
        let img = if img.width().max(img.height()) > LOGO_COTE_MAX { img.thumbnail(LOGO_COTE_MAX, LOGO_COTE_MAX) } else { img };
        Ok(ImagePreparee {
            type_image: if transparence { TypeImage::Png } else { TypeImage::Jpeg },
            largeur: img.width(),
            hauteur: img.height(),
            octets: encoder(&img, transparence)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb, Rgba};

    fn jpeg_avec_exif(l: u32, h: u32) -> Vec<u8> {
        let img = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(l, h, Rgb([30, 120, 60])));
        let mut j = encoder(&img, false).unwrap();
        // segment APP1 « Exif » inséré après SOI, avec une fausse position et un faux appareil
        let mut app1 = vec![0xFF, 0xE1];
        let charge = b"Exif\0\0GPSLatitude 43.12 GPSLongitude 6.13 Model Appareil-essai";
        app1.extend_from_slice(&((charge.len() + 2) as u16).to_be_bytes());
        app1.extend_from_slice(charge);
        j.splice(2..2, app1);
        j
    }

    fn png(l: u32, h: u32, alpha: u8) -> Vec<u8> {
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(l, h, Rgba([0, 0, 0, alpha])));
        let mut p = Vec::new();
        img.write_to(&mut Cursor::new(&mut p), ImageFormat::Png).unwrap();
        p
    }

    #[test] // @happy @security — réduite au côté du logo ; EXIF (lieu, appareil) absent du fichier produit
    fn reduite_sans_exif() {
        let source = jpeg_avec_exif(3000, 2000);
        assert!(source.windows(4).any(|w| w == b"Exif"));
        let p = TraitementImageNatif.preparer(&source, TypeImage::Jpeg).unwrap();
        assert_eq!((p.largeur, p.hauteur, p.type_image), (600, 400, TypeImage::Jpeg));
        assert!(!p.octets.windows(4).any(|w| w == b"Exif") && !p.octets.windows(3).any(|w| w == b"GPS") && !p.octets.windows(5).any(|w| w == b"Model"));
        assert_eq!(TypeImage::depuis_octets(&p.octets), Some(TypeImage::Jpeg));
    }

    #[test] // @edge — transparence gardée en PNG ; image minuscule non agrandie
    fn transparence_et_minuscule() {
        let p = TraitementImageNatif.preparer(&png(1, 1, 0), TypeImage::Png).unwrap();
        assert_eq!((p.type_image, p.largeur, p.hauteur), (TypeImage::Png, 1, 1));
    }

    #[test] // @edge — très grande en dimensions : au-delà de la borne, refusée sans décodage ; juste en deçà, réduite
    fn tres_grande() {
        let e = TraitementImageNatif.preparer(&png(DECODAGE_COTE_MAX + 1, 1, 255), TypeImage::Png).unwrap_err();
        assert_eq!(e, RefusLogo::TropGrandeEnDimensions);
        let p = TraitementImageNatif.preparer(&png(DECODAGE_COTE_MAX, 2, 255), TypeImage::Png).unwrap();
        assert_eq!(p.largeur, LOGO_COTE_MAX);
    }

    #[test] // @negative — fichier tronqué (dépôt interrompu par une coupure) : refusé
    fn tronque() {
        let p = png(100, 50, 0);
        assert_eq!(TraitementImageNatif.preparer(&p[..p.len() / 2], TypeImage::Png).unwrap_err(), RefusLogo::Illisible);
    }
}
