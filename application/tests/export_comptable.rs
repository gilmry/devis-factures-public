//! Story 7.5 — exporter les factures d'une période pour son comptable, côté application : la période
//! lue avant toute lecture, les documents de la période lus d'une seule lecture, une ligne par
//! document tirée de ce que l'instantané porte, l'état de paiement déduit à la date de l'export (au
//! fuseau du profil du compte), un fichier présentable par document (même rendu que 5.1) ou son
//! absence et son motif ; jamais rien d'un autre compte. Quatre classes de tests, sur le profil
//! livré et la fixture (nombres de décimales différents) ; aucune monnaie ni aucun pays écrits ici.
//! La preuve sur la base réelle : `adaptateurs/tests/export_comptable.rs`.
use std::sync::Mutex;

use application::export_comptable::ExporterPeriode;
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::DateEmission;
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::copie::{nom_sur, DOSSIER_DOCUMENTS, MOTIF_NON_EMIS, MOTIF_RENDU_EN_ECHEC, MOTIF_TROP_LOURD};
use domaine::emission::HorlogeCalendaire;
use domaine::export_comptable::*;
use domaine::rendu::{DocumentARemettre, ErreurRendu, RenduDocument};
use domaine::{Clock, RepoError};

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

/// Le jour de l'export, au fuseau du profil.
const JOUR: &str = "2026-12-02";

fn jour() -> DateCalendaire {
    DateCalendaire::analyser(JOUR).unwrap()
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: jour(), fuseau: p.fuseau(jour()).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

/// L'instant de l'export, tard le soir en temps universel : un compte sans pays prend ce jour-là.
struct Instant;
impl Clock for Instant {
    fn now(&self) -> String {
        "2026-12-01T23:30:00Z".into()
    }
}

/// Un rendu d'essai : un PDF minimal par document ; « LOURD » dans l'instantané : un fichier énorme ;
/// « PANNE » : un échec du moteur.
struct Rendu {
    appels: Mutex<u32>,
}
impl RenduDocument for Rendu {
    async fn rendre(&self, d: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
        *self.appels.lock().unwrap() += 1;
        if d.instantane.contains("PANNE") {
            return Err(ErreurRendu("moteur".into()));
        }
        let taille = if d.instantane.contains("LOURD") { 10_000 } else { 0 };
        Ok(format!("%PDF-1.7 {} {}", d.reference.clone().unwrap_or_default(), "x".repeat(taille)).into_bytes())
    }
}
fn rendu() -> Rendu {
    Rendu { appels: Mutex::new(0) }
}

/// Les documents d'un compte, en mémoire : la lecture rend ceux de la période, comme la base ; un
/// autre compte n'en lit rien. `tout` : la lecture rend tout, même hors période et hors des types
/// exportés (un adaptateur fautif) : le cas d'usage ne doit rien en garder.
struct Memoire {
    compte: String,
    pays: Option<String>,
    documents: Vec<DocumentAExporter>,
    tout: bool,
    lectures: Mutex<u32>,
}
impl DocumentsDeLaPeriode for Memoire {
    async fn lire(&self, compte: &str, p: &Periode) -> Result<DocumentsLus, RepoError> {
        *self.lectures.lock().unwrap() += 1;
        if compte != self.compte {
            return Ok(DocumentsLus::default());
        }
        let documents = self.documents.iter().filter(|d| self.tout || p.contient(&d.emis_le)).cloned().collect();
        Ok(DocumentsLus { pays: self.pays.clone(), documents })
    }
}

fn memoire(pays: Option<&str>, documents: Vec<DocumentAExporter>) -> Memoire {
    Memoire { compte: "a".into(), pays: pays.map(Into::into), documents, tout: false, lectures: Mutex::new(0) }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn code_livre() -> String {
    PROFILS_LIVRES.iter().map(|(_, t)| Profil::depuis_texte(t).unwrap().code().to_string()).next().unwrap()
}
fn code_fixture() -> String {
    Profil::depuis_texte(FIXTURE.1).unwrap().code().to_string()
}
fn monnaie_de(code: &str) -> (String, u8) {
    let c = catalogue();
    let m = c.profil(code).unwrap().monnaie(jour()).unwrap();
    (m.code().to_string(), m.decimales())
}

fn document(id: &str, type_document: &str, reference: Option<&str>, emis_le: &str, monnaie: (&str, u8), total_du: Option<i64>) -> DocumentAExporter {
    DocumentAExporter {
        id: id.into(),
        type_document: type_document.into(),
        etat_emission: "emis".into(),
        reference: reference.map(Into::into),
        emis_le: emis_le.into(),
        document_origine: None,
        client: Some("Awa Essai".into()),
        montants: Some(MontantsFiges { monnaie: monnaie.0.into(), decimales: monnaie.1, total_hors_taxe: total_du, total_taxe: Some(0), total_du, net_a_payer: None }),
        recu: 0,
        avoirs: 0,
        avoirs_total_du: 0,
        avoirs_attendu: 0,
        instantane: "{}".into(),
        logo: None,
    }
}

fn cas<'a>(m: &'a Memoire, r: &'a Rendu, c: &'a CatalogueEmbarque, max: usize) -> ExporterPeriode<'a, Memoire, Rendu, CatalogueEmbarque, Horloge, Instant> {
    ExporterPeriode { documents: m, rendu: r, catalogue: c, horloge: &Horloge, clock: &Instant, octets_max: max }
}

#[tokio::test] // @happy — un mois avec deux factures et un avoir, sur le profil livré et sur la fixture
               // (décimales différentes) : une ligne par document, montants de l'instantané au chiffre
               // près, une seule lecture, un fichier par document, l'état de paiement daté du jour
async fn happy_un_mois_sur_deux_profils() {
    let c = catalogue();
    for profil in [code_livre(), code_fixture()] {
        let (m, decimales) = monnaie_de(&profil);
        let mo = (m.as_str(), decimales);
        let mut payee = document("d1", "facture", Some("F-1"), "2026-11-03", mo, Some(120_000));
        payee.recu = 120_000;
        let mut corrigee = document("d2", "facture", Some("F-2"), "2026-11-10", mo, Some(50_000));
        (corrigee.avoirs, corrigee.avoirs_total_du, corrigee.avoirs_attendu) = (1, 20_000, 20_000);
        let mut avoir = document("d3", "avoir", Some("A-1"), "2026-11-12", mo, Some(20_000));
        avoir.document_origine = Some("F-2".into());
        let hors = document("d4", "facture", Some("F-3"), "2026-12-01", mo, Some(1));
        let mem = memoire(Some(&profil), vec![payee, corrigee, avoir, hors]);
        let r = rendu();
        let e = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
        assert_eq!(*mem.lectures.lock().unwrap(), 1, "une seule lecture");
        assert_eq!(e.nom, "export-comptable-2026-11-01-2026-11-30.zip");
        assert_eq!((e.etat_au.to_string().as_str(), e.produit_le.as_str()), (JOUR, "2026-12-01T23:30:00Z"));
        assert_eq!(e.lignes.len(), 3, "une ligne par document de la période, pas celui de décembre");
        let vu: Vec<_> = e.lignes.iter().map(|l| (l.type_document.as_str(), l.reference.as_deref(), l.total_du, l.etat_paiement.as_deref(), l.fichier.as_deref())).collect();
        assert_eq!(
            vu,
            [
                ("facture", Some("F-1"), Some(120_000), Some("payee"), Some("documents/facture-F-1.pdf")),
                ("facture", Some("F-2"), Some(50_000), Some("non_payee"), Some("documents/facture-F-2.pdf")),
                ("avoir", Some("A-1"), Some(20_000), None, Some("documents/avoir-A-1.pdf")),
            ]
        );
        assert!(e.lignes.iter().all(|l| l.monnaie.as_deref() == Some(m.as_str()) && l.decimales == Some(decimales)), "monnaie et décimales de l'instantané");
        assert_eq!(e.lignes[2].document_origine.as_deref(), Some("F-2"));
        assert_eq!(e.fichiers.len(), 3);
        assert!(e.fichiers.iter().all(|f| f.octets.starts_with(b"%PDF-")));
    }
    assert_ne!(monnaie_de(&code_livre()).1, monnaie_de(&code_fixture()).1, "les deux profils n'ont pas le même nombre de décimales");
}

#[tokio::test] // @negative — période mal formée, à l'envers, de 367 jours : refusée et nommée, sans
               // aucune lecture ; une lecture en échec fait échouer l'export entier
async fn negative_periode_refusee_avant_toute_lecture() {
    let c = catalogue();
    let mem = memoire(Some(&code_livre()), vec![]);
    let r = rendu();
    for (du, au, message) in [
        ("hier", "2026-11-30", MESSAGE_PERIODE),
        ("2026-11-31", "2026-12-01", MESSAGE_PERIODE),
        ("2026-11-30", "2026-11-01", MESSAGE_A_L_ENVERS),
        ("2026-01-01", "2027-01-02", MESSAGE_TROP_LONGUE),
    ] {
        let e = cas(&mem, &r, &c, 1).executer(&ctx("a"), du, au).await.unwrap_err();
        assert_eq!(e, ErreurApplication::Validation(vec![message.to_string()]), "{du} {au}");
    }
    assert_eq!(*mem.lectures.lock().unwrap(), 0, "aucune lecture pour une période refusée");
    struct Panne;
    impl DocumentsDeLaPeriode for Panne {
        async fn lire(&self, _: &str, _: &Periode) -> Result<DocumentsLus, RepoError> {
            Err(RepoError("lecture".into()))
        }
    }
    let e = ExporterPeriode { documents: &Panne, rendu: &r, catalogue: &c, horloge: &Horloge, clock: &Instant, octets_max: 1 }.executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap_err();
    assert!(matches!(e, ErreurApplication::Depot(_)), "{e:?}");
}

#[tokio::test] // @edge — période sans document (export valide et vide) ; compte sans pays (jour
               // universel) ; 366 jours d'une année bissextile ; à cheval sur deux années ; document en
               // attente de certification (ligne sans fichier, motif), trop lourd, rendu en échec ;
               // deux documents sans référence : deux noms distincts ; très nombreux documents
async fn edge_vide_bornes_et_fichiers_absents() {
    let c = catalogue();
    let r = rendu();
    let profil = code_livre();
    let mo = monnaie_de(&profil);
    let mo = (mo.0.as_str(), mo.1);
    let vide = memoire(None, vec![]);
    let e = cas(&vide, &r, &c, 1 << 20).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
    assert!(e.lignes.is_empty() && e.fichiers.is_empty());
    assert_eq!(e.etat_au.to_string(), "2026-12-01", "sans pays : le jour en temps universel");

    let annee = memoire(Some(&profil), vec![document("d1", "facture", Some("F-1"), "2028-02-29", mo, Some(1)), document("d2", "facture", Some("F-2"), "2028-12-31", mo, Some(2))]);
    assert_eq!(cas(&annee, &r, &c, 1 << 20).executer(&ctx("a"), "2028-01-01", "2028-12-31").await.unwrap().lignes.len(), 2, "366 jours, bornes comprises");
    let cheval = memoire(Some(&profil), vec![document("d1", "facture", Some("F-9"), "2026-12-31", mo, Some(1)), document("d2", "facture", Some("F-1"), "2027-01-01", mo, Some(2))]);
    assert_eq!(cas(&cheval, &r, &c, 1 << 20).executer(&ctx("a"), "2026-12-15", "2027-01-15").await.unwrap().lignes.len(), 2);

    let mut attente = document("d1", "facture", Some("F-1"), "2026-11-02", mo, Some(1));
    attente.etat_emission = "en_attente_de_certification".into();
    let mut lourd = document("d2", "facture", Some("F-2"), "2026-11-03", mo, Some(1));
    lourd.instantane = "LOURD".into();
    let mut panne = document("d3", "facture", Some("F-3"), "2026-11-04", mo, Some(1));
    panne.instantane = "PANNE".into();
    let mem = memoire(Some(&profil), vec![attente, lourd, panne, document("d4", "facture", None, "2026-11-05", mo, Some(1)), document("d5", "facture", None, "2026-11-06", mo, Some(1))]);
    let e = cas(&mem, &r, &c, 5_000).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
    let vu: Vec<(Option<&str>, Option<&str>)> = e.lignes.iter().map(|l| (l.fichier.as_deref(), l.motif_absence_fichier.as_deref())).collect();
    assert_eq!(
        vu,
        [
            (None, Some(MOTIF_NON_EMIS)),
            (None, Some(MOTIF_TROP_LOURD)),
            (None, Some(MOTIF_RENDU_EN_ECHEC)),
            (Some("documents/facture.pdf"), None),
            (Some("documents/facture-2.pdf"), None),
        ]
    );
    assert_eq!(e.fichiers.iter().map(|f| f.chemin.as_str()).collect::<Vec<_>>(), ["documents/facture.pdf", "documents/facture-2.pdf"]);

    let nombreux: Vec<_> = (0..2_000).map(|i| document(&format!("d{i}"), "facture", Some(&format!("F-{i}")), "2026-11-15", mo, Some(i))).collect();
    let mem = memoire(Some(&profil), nombreux);
    let e = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
    assert_eq!((e.lignes.len(), e.fichiers.len()), (2_000, 2_000));
    assert_eq!(e.lignes[1_999].total_du, Some(1_999));
}

#[tokio::test] // @edge — l'état de paiement à la date de l'export : facture annulée par un avoir total,
               // facture avec retenue (net à payer distinct), facture payée en partie
async fn edge_etats_de_paiement() {
    let c = catalogue();
    let r = rendu();
    let profil = code_livre();
    let mo = monnaie_de(&profil);
    let mo = (mo.0.as_str(), mo.1);
    let mut annulee = document("d1", "facture", Some("F-1"), "2026-11-02", mo, Some(9_000));
    (annulee.avoirs, annulee.avoirs_total_du, annulee.avoirs_attendu, annulee.recu) = (1, 9_000, 9_000, 0);
    let mut retenue = document("d2", "facture", Some("F-2"), "2026-11-03", mo, Some(10_000));
    retenue.montants.as_mut().unwrap().net_a_payer = Some(9_500);
    retenue.recu = 9_500;
    let mut partie = document("d3", "facture", Some("F-3"), "2026-11-04", mo, Some(10_000));
    partie.recu = 4_000;
    let mem = memoire(Some(&profil), vec![annulee, retenue, partie]);
    let e = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
    let vu: Vec<_> = e.lignes.iter().map(|l| (l.total_du, l.net_a_payer_attendu, l.etat_paiement.as_deref())).collect();
    assert_eq!(vu, [(Some(9_000), None, Some("annule")), (Some(10_000), Some(9_500), Some("payee")), (Some(10_000), None, Some("payee_en_partie"))]);
}

#[tokio::test] // @security — l'export ne lit que le compte de la session ; même si la lecture rendait
               // trop (un devis, un document hors période), rien n'en est exporté ; les noms de
               // fichiers sont sûrs, même d'une référence hostile ; aucun document d'un autre n'est rendu
async fn security_compte_de_la_session_types_et_noms_surs() {
    let c = catalogue();
    let r = rendu();
    let profil = code_livre();
    let mo = monnaie_de(&profil);
    let mo = (mo.0.as_str(), mo.1);
    let mut mem = memoire(
        Some(&profil),
        vec![
            document("d1", "facture", Some("../../etc/passwd"), "2026-11-02", mo, Some(1)),
            document("d2", "avoir", Some("A\"; x=1\r\n"), "2026-11-03", mo, Some(1)),
            document("d3", "devis", Some("D-1"), "2026-11-04", mo, Some(1)),
            document("d4", "facture", Some("F-4"), "2026-10-31", mo, Some(1)),
        ],
    );
    mem.tout = true;
    let e = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a"), "2026-11-01", "2026-11-30").await.unwrap();
    assert_eq!(e.lignes.iter().map(|l| l.type_document.as_str()).collect::<Vec<_>>(), ["facture", "avoir"], "ni devis, ni document hors période");
    for f in &e.fichiers {
        assert!(nom_sur(&f.chemin) && f.chemin.starts_with(DOSSIER_DOCUMENTS), "{}", f.chemin);
    }
    let avant = *r.appels.lock().unwrap();
    let autre = cas(&mem, &r, &c, 1 << 20).executer(&ctx("x"), "2026-11-01", "2026-11-30").await.unwrap();
    assert!(autre.lignes.is_empty() && autre.fichiers.is_empty());
    assert_eq!(*r.appels.lock().unwrap(), avant, "aucun document de A n'est rendu pour un autre compte");
    // Les montants sont des entiers (le type l'impose) : aucun nombre à virgule.
    let _: Option<i64> = e.lignes[0].total_du;
}
