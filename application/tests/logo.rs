//! Story S4 — le logo de l'entreprise, sur des faux adaptateurs en mémoire (traitement d'essai qui
//! rend l'image telle quelle, en la marquant ré-encodée). Quatre classes de tests. La preuve sur la
//! base réelle (tables en ajout seul, deux modes) est dans `adaptateurs/tests/logo.rs` ; le vrai
//! traitement d'image, dans `adaptateurs/src/image.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::emission::EmettreDocument;
use application::identite::Contexte;
use application::logo::{DeposerLogo, ErreurLogo, LireLogo, RetirerLogo};
use application::ErreurApplication;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{DateEmission, DemandeEmission, DocumentEmis, IdentiteCoeur, LigneEmise, RefusEmission, TypeDocument, VERSION_DU_COEUR};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::emission::{DepotDocumentsEmis, DocumentRelu, HorlogeCalendaire};
use domaine::logo::{DepotLogos, ImagePreparee, Logo, RefusLogo, TraitementImage, TypeImage, LOGO_OCTETS_MAX};
use domaine::RepoError;

#[derive(Default, Clone)]
struct Logos(Arc<Mutex<BTreeMap<String, Logo>>>);
impl DepotLogos for Logos {
    async fn lire(&self, compte: &str) -> Result<Option<Logo>, RepoError> {
        Ok(self.0.lock().unwrap().get(compte).cloned())
    }
    async fn deposer(&self, compte: &str, logo: &Logo) -> Result<(), RepoError> {
        self.0.lock().unwrap().insert(compte.into(), logo.clone());
        Ok(())
    }
    async fn retirer(&self, compte: &str) -> Result<bool, RepoError> {
        Ok(self.0.lock().unwrap().remove(compte).is_some())
    }
}

/// Traitement d'essai : l'image « ré-encodée » est l'original suivi d'un marqueur.
struct Traitement;
impl TraitementImage for Traitement {
    fn preparer(&self, octets: &[u8], type_reel: TypeImage) -> Result<ImagePreparee, RefusLogo> {
        if octets.len() < 12 {
            return Err(RefusLogo::Illisible);
        }
        Ok(ImagePreparee { type_image: type_reel, octets: [octets, b"|re-encode"].concat(), largeur: 10, hauteur: 10 })
    }
}

/// Faux dépôt des documents : garde, pour chaque document, l'image figée reçue avec lui.
#[derive(Default, Clone)]
struct Documents {
    figees: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    citees: Arc<Mutex<Vec<(String, Option<String>)>>>,
    rang: Arc<Mutex<u64>>,
}
impl DepotDocumentsEmis for Documents {
    async fn emettre<F>(&self, _compte: &str, _serie: &str, logo: Option<&Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        let mut r = self.rang.lock().unwrap();
        let doc = match sceller(*r + 1) {
            Ok(d) => d,
            Err(e) => return Ok(Err(e)),
        };
        *r += 1;
        if let (Some(l), Some(e)) = (logo, doc.logo()) {
            assert_eq!(l.empreinte, e, "le document cite l'image reçue");
            self.figees.lock().unwrap().entry(l.empreinte.clone()).or_insert_with(|| l.octets.clone());
        }
        self.citees.lock().unwrap().push((doc.id().as_str().into(), doc.logo().map(str::to_string)));
        Ok(Ok(doc))
    }
    async fn lire(&self, _: &str, _: &str) -> Result<Option<DocumentRelu>, RepoError> {
        Ok(None)
    }
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String> {
        let date = DateCalendaire::analyser("2026-11-19").unwrap();
        Ok(DateEmission { date, fuseau: profil.fuseau(date).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4, 5, 6];
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 9, 9, 9, 9, 9, 9, 9, 9, 9];

fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}

fn id(n: u32) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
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

async fn emettre(logos: &Logos, docs: &Documents, n: u32) -> DocumentEmis {
    let cat = CatalogueEmbarque::depuis_textes(PROFILS_LIVRES).unwrap();
    let code = cat.codes()[0].to_string();
    let coeur = IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) };
    let p = cat.profil(&code).unwrap();
    let dm = demande(p);
    // 6.10 : le document est émis après l'avertissement du profil (ce test éprouve le logo).
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let vu = coeur::emission::avertissement_d_emission(p, dm.type_document, jour).unwrap().map(|t| t.texte);
    EmettreDocument { documents: docs, horloge: &Horloge, catalogue: &cat, coeur: &coeur, logos }
        .executer_complete(&ctx("A"), &code, None, &id(n), &dm, &coeur::emission::Complements { avertissement_vu: vu, ..Default::default() })
        .await
        .unwrap()
}

#[tokio::test] // @happy — déposer, relire, remplacer, retirer
async fn happy_deposer_remplacer_retirer() {
    let logos = Logos::default();
    let deposer = DeposerLogo { logos: &logos, traitement: &Traitement };
    let a = deposer.executer(&ctx("A"), "image/png", PNG).await.unwrap();
    assert!(a.octets.ends_with(b"|re-encode"), "l'image gardée est la ré-encodée");
    assert_eq!(a.empreinte, coeur::commun::sha256_hex(&a.octets));
    assert_eq!(LireLogo { logos: &logos }.executer(&ctx("A")).await.unwrap(), a);
    let b = deposer.executer(&ctx("A"), "image/jpeg", JPEG).await.unwrap();
    assert_eq!(LireLogo { logos: &logos }.executer(&ctx("A")).await.unwrap().empreinte, b.empreinte);
    RetirerLogo { logos: &logos }.executer(&ctx("A")).await.unwrap();
    assert_eq!(LireLogo { logos: &logos }.executer(&ctx("A")).await.unwrap_err(), ErreurApplication::Introuvable);
}

#[tokio::test] // @happy — l'émission fige le logo du jour : cité par son empreinte dans l'instantané
async fn happy_emission_fige_le_logo() {
    let (logos, docs) = (Logos::default(), Documents::default());
    let l = DeposerLogo { logos: &logos, traitement: &Traitement }.executer(&ctx("A"), "image/png", PNG).await.unwrap();
    let doc = emettre(&logos, &docs, 1).await;
    assert_eq!(doc.logo(), Some(l.empreinte.as_str()));
    assert!(doc.instantane().contains(&format!("\"logo\":\"{}\"", l.empreinte)));
    assert_eq!(docs.figees.lock().unwrap().get(&l.empreinte), Some(&l.octets));
}

#[tokio::test] // @negative — pas une image, trop lourde, type hors liste, illisible ; retirer sans logo
async fn negative_refus() {
    let logos = Logos::default();
    let deposer = DeposerLogo { logos: &logos, traitement: &Traitement };
    let refus = |e: ErreurLogo| match e {
        ErreurLogo::Refus(r) => r,
        autre => panic!("{autre:?}"),
    };
    assert_eq!(refus(deposer.executer(&ctx("A"), "image/png", b"un texte").await.unwrap_err()), RefusLogo::PasUneImage);
    let lourd = [PNG, &vec![0; LOGO_OCTETS_MAX][..]].concat();
    assert_eq!(refus(deposer.executer(&ctx("A"), "image/png", &lourd).await.unwrap_err()), RefusLogo::TropLourd);
    assert!(matches!(refus(deposer.executer(&ctx("A"), "image/gif", PNG).await.unwrap_err()), RefusLogo::TypeHorsListe(_)));
    assert_eq!(refus(deposer.executer(&ctx("A"), "image/png", &PNG[..9]).await.unwrap_err()), RefusLogo::Illisible);
    assert!(logos.0.lock().unwrap().is_empty(), "aucun refus n'a rien écrit");
    assert_eq!(RetirerLogo { logos: &logos }.executer(&ctx("A")).await.unwrap_err(), ErreurApplication::Introuvable);
}

#[tokio::test] // @edge — deux documents, même logo : une image figée ; logo remplacé entre deux émissions :
               // deux images ; logo retiré : le document suivant n'en porte pas, les précédents gardent le leur
async fn edge_figees_distinctes_et_retrait() {
    let (logos, docs) = (Logos::default(), Documents::default());
    let deposer = DeposerLogo { logos: &logos, traitement: &Traitement };
    let sans = emettre(&logos, &docs, 1).await;
    assert_eq!(sans.logo(), None, "émis avant le dépôt : aucun logo, et jamais");
    let a = deposer.executer(&ctx("A"), "image/png", PNG).await.unwrap();
    let d1 = emettre(&logos, &docs, 2).await;
    let d2 = emettre(&logos, &docs, 3).await;
    assert_eq!(docs.figees.lock().unwrap().len(), 1, "une seule image figée pour deux documents");
    let b = deposer.executer(&ctx("A"), "image/jpeg", JPEG).await.unwrap();
    let d3 = emettre(&logos, &docs, 4).await;
    assert_eq!(docs.figees.lock().unwrap().len(), 2, "le logo remplacé est une seconde image");
    RetirerLogo { logos: &logos }.executer(&ctx("A")).await.unwrap();
    let d4 = emettre(&logos, &docs, 5).await;
    assert_eq!(
        (d1.logo(), d2.logo(), d3.logo(), d4.logo()),
        (Some(a.empreinte.as_str()), Some(a.empreinte.as_str()), Some(b.empreinte.as_str()), None)
    );
}

#[tokio::test] // @security — fichier déguisé refusé ; le logo d'un autre compte est introuvable
async fn security_deguise_et_cloisonnement() {
    let logos = Logos::default();
    let deposer = DeposerLogo { logos: &logos, traitement: &Traitement };
    let e = deposer.executer(&ctx("A"), "image/png", JPEG).await.unwrap_err();
    assert!(matches!(e, ErreurLogo::Refus(RefusLogo::Deguise { .. })), "{e:?}");
    deposer.executer(&ctx("A"), "image/png", PNG).await.unwrap();
    assert_eq!(LireLogo { logos: &logos }.executer(&ctx("B")).await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(RetirerLogo { logos: &logos }.executer(&ctx("B")).await.unwrap_err(), ErreurApplication::Introuvable);
    assert!(LireLogo { logos: &logos }.executer(&ctx("A")).await.is_ok(), "B n'a rien retiré à A");
}
