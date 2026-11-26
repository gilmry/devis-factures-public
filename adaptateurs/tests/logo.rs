//! Story S4 — le logo sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`, **dans les
//! deux modes d'isolation**, un test à la fois. Le vrai traitement d'image (ré-encodage), le vrai
//! dépôt, l'émission qui fige le logo dans `image_emise` et `image_document`, tables en ajout seul
//! sous les déclencheurs de S0.19. Aucun littéral de pays.
mod vu;
#[allow(unused_imports)]
use vu::{emettre_vu, pour_vu};
use std::io::Cursor;

use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::image::TraitementImageNatif;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::proprietaire::{pro1, transaction_proprietaire};
use application::emission::EmettreDocument;
use application::identite::Contexte;
use application::logo::{DeposerLogo, LireLogo, RetirerLogo};
use application::ErreurApplication;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{DemandeEmission, DocumentEmis, LigneEmise, TypeDocument};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::identite::Adresse;
use image::{DynamicImage, ImageBuffer, ImageFormat, Rgb, Rgba};
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("logo-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn png(couleur: u8) -> Vec<u8> {
    let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(40, 20, Rgba([couleur, 10, 10, 128])));
    let mut p = Vec::new();
    img.write_to(&mut Cursor::new(&mut p), ImageFormat::Png).unwrap();
    p
}

fn jpeg() -> Vec<u8> {
    let img = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(30, 30, Rgb([200, 30, 60])));
    let mut p = Vec::new();
    img.write_to(&mut Cursor::new(&mut p), ImageFormat::Jpeg).unwrap();
    p
}

fn demande(p: &Profil) -> DemandeEmission {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let regime = p
        .ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .unwrap()
        .to_string();
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some()).unwrap().to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime, ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie { prix_unitaire: Montant::nouveau(1000, p.monnaie(jour).unwrap()).unwrap(), quantite: QuantiteExacte::analyser("1").unwrap(), remise: None, traitement, operation: None },
        }],
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

async fn emettre(pool: &PgPool, ctx: &Contexte) -> DocumentEmis {
    let cat = CatalogueEmbarque::depuis_textes(PROFILS_LIVRES).unwrap();
    let code = cat.codes()[0].to_string();
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    emettre_vu(&EmettreDocument {
        documents: &DepotDocumentsEmisSqlx::new(pool.clone()),
        horloge: &horloge,
        catalogue: &cat,
        coeur: &identite(),
        logos: &DepotLogosSqlx::new(pool.clone()),
    }, ctx, &code, &Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap(), &demande(cat.profil(&code).unwrap()))
    .await
    .unwrap()
}

/// (images figées du compte, lignes image_document du compte), relues dans sa transaction.
async fn figees(pool: &PgPool, ctx: &Contexte) -> (Vec<(String, Vec<u8>)>, Vec<(String, String)>) {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let images: Vec<(String, Vec<u8>)> = sqlx::query_as("SELECT empreinte::text, octets FROM image_emise ORDER BY 1").fetch_all(&mut *tx).await.unwrap();
    let lignes: Vec<(String, String)> = sqlx::query_as("SELECT document_id::text, empreinte::text FROM image_document ORDER BY 1").fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    (images.into_iter().map(|(e, o)| (e.trim().to_string(), o)).collect(), lignes.into_iter().map(|(d, e)| (d, e.trim().to_string())).collect())
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — dépôt (ré-encodé), relu sur un autre pool ; remplacement ; retrait ; émission avec logo :
// image figée, ligne image_document, empreinte dans l'instantané
async fn deposer_remplacer_retirer_et_figer() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let logos = DepotLogosSqlx::new(pool.clone());
    let deposer = DeposerLogo { logos: &logos, traitement: &TraitementImageNatif };
    let l1 = deposer.executer(&a, "image/png", &png(10)).await.unwrap();
    let autre_appareil = DepotLogosSqlx::new(adaptateurs::connect_pool().await.unwrap());
    assert_eq!(LireLogo { logos: &autre_appareil }.executer(&a).await.unwrap(), l1);
    let doc = emettre(&pool, &a).await;
    assert_eq!(doc.logo(), Some(l1.empreinte.as_str()));
    let (images, lignes) = figees(&pool, &a).await;
    assert_eq!(images, vec![(l1.empreinte.clone(), l1.octets.clone())]);
    assert_eq!(lignes, vec![(doc.id().as_str().to_string(), l1.empreinte.clone())]);
    let l2 = deposer.executer(&a, "image/jpeg", &jpeg()).await.unwrap();
    assert_ne!(l1.empreinte, l2.empreinte);
    assert_eq!(LireLogo { logos: &logos }.executer(&a).await.unwrap().empreinte, l2.empreinte);
    RetirerLogo { logos: &logos }.executer(&a).await.unwrap();
    assert_eq!(LireLogo { logos: &logos }.executer(&a).await.unwrap_err(), ErreurApplication::Introuvable);
    let (images, _) = figees(&pool, &a).await;
    assert_eq!(images.len(), 1, "le document garde l'image figée à son émission, logo retiré ou non");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — modification ou suppression directe d'une ligne image_emise ou image_document : refusée
// (par le déclencheur, sans changement de rôle ; par le droit ou le déclencheur dans la transaction du propriétaire)
async fn image_figee_ne_change_plus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    DeposerLogo { logos: &DepotLogosSqlx::new(pool.clone()), traitement: &TraitementImageNatif }.executer(&a, "image/png", &png(20)).await.unwrap();
    let doc = emettre(&pool, &a).await;
    let e = doc.logo().unwrap().to_string();
    for (q, sans_role) in [
        (format!("UPDATE image_emise SET octets = '\\x00' WHERE empreinte = '{e}'"), true),
        (format!("DELETE FROM image_emise WHERE empreinte = '{e}'"), true),
        (format!("UPDATE image_document SET empreinte = empreinte WHERE document_id = '{}'", doc.id().as_str()), true),
        (format!("DELETE FROM image_document WHERE document_id = '{}'", doc.id().as_str()), true),
        ("TRUNCATE image_document".to_string(), true),
        (format!("DELETE FROM image_document WHERE document_id = '{}'", doc.id().as_str()), false),
    ] {
        let mut tx = if sans_role {
            let mut tx = pool.begin().await.unwrap();
            sqlx::query("SELECT set_config('df.compte', $1, true)").bind(&a.compte_id).execute(&mut *tx).await.unwrap();
            tx
        } else {
            transaction_proprietaire(&pool, &a.compte_id).await.unwrap()
        };
        let m = sqlx::query(&q).execute(&mut *tx).await.err().unwrap_or_else(|| panic!("accepté : {q}")).to_string();
        assert!(m.contains("ajout seul :") || (!sans_role && m.contains("permission denied")), "{q} : {m}");
        tx.rollback().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux documents avec le même logo : une seule image figée ; logo remplacé entre deux
// émissions : deux images ; émission sans logo : aucune ligne
async fn figees_distinctes() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let sans = emettre(&pool, &a).await;
    assert_eq!(sans.logo(), None);
    assert_eq!(figees(&pool, &a).await, (vec![], vec![]), "émission sans logo : aucune ligne");
    let deposer = DeposerLogo { logos: &DepotLogosSqlx::new(pool.clone()), traitement: &TraitementImageNatif };
    deposer.executer(&a, "image/png", &png(30)).await.unwrap();
    emettre(&pool, &a).await;
    emettre(&pool, &a).await;
    let (images, lignes) = figees(&pool, &a).await;
    assert_eq!((images.len(), lignes.len()), (1, 2), "deux documents, une seule image");
    deposer.executer(&a, "image/png", &png(31)).await.unwrap();
    emettre(&pool, &a).await;
    let (images, lignes) = figees(&pool, &a).await;
    assert_eq!((images.len(), lignes.len()), (2, 3), "logo remplacé : une seconde image");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — PRO1 sur les tables du logo ; le logo d'un autre est introuvable ; les images
// figées d'un autre ne se voient pas
async fn cloisonnement_et_pro1() {
    let pool = pool().await;
    let mut c = pool.acquire().await.unwrap();
    assert!(pro1(&mut c).await.unwrap().is_empty());
    drop(c);
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let logos = DepotLogosSqlx::new(pool.clone());
    DeposerLogo { logos: &logos, traitement: &TraitementImageNatif }.executer(&a, "image/png", &png(40)).await.unwrap();
    emettre(&pool, &a).await;
    assert_eq!(LireLogo { logos: &logos }.executer(&b).await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(RetirerLogo { logos: &logos }.executer(&b).await.unwrap_err(), ErreurApplication::Introuvable);
    assert!(LireLogo { logos: &logos }.executer(&a).await.is_ok(), "B n'a rien retiré à A");
    assert_eq!(figees(&pool, &b).await, (vec![], vec![]));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Sprint 8 (S4, lecture par le rendu de 5.1) — @edge l'image figée se relit par l'empreinte que le
// document cite, identique au dépôt du jour de l'émission, logo remplacé puis retiré ; @security une
// empreinte d'un autre compte, ou inconnue : rien (même réponse qu'une image absente)
async fn image_figee_relue_par_son_empreinte() {
    use adaptateurs::logo::ImagesFigeesSqlx;
    use domaine::logo::{ImagesFigees, TypeImage};
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let deposer = DeposerLogo { logos: &DepotLogosSqlx::new(pool.clone()), traitement: &TraitementImageNatif };
    let l1 = deposer.executer(&a, "image/png", &png(50)).await.unwrap();
    let doc = emettre(&pool, &a).await;
    deposer.executer(&a, "image/jpeg", &jpeg()).await.unwrap();
    RetirerLogo { logos: &DepotLogosSqlx::new(pool.clone()) }.executer(&a).await.unwrap();
    let images = ImagesFigeesSqlx::new(pool.clone());
    let e = doc.logo().unwrap();
    let lue = images.image_figee(&a.compte_id, e).await.unwrap().expect("image figée relue");
    assert_eq!((lue.type_image, lue.octets), (TypeImage::Png, l1.octets.clone()), "l'image du jour de l'émission, pas le logo du jour");
    assert_eq!(images.image_figee(&b.compte_id, e).await.unwrap(), None, "l'image d'un autre compte");
    assert_eq!(images.image_figee(&a.compte_id, &"0".repeat(64)).await.unwrap(), None, "empreinte inconnue");
}
