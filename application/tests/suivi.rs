//! Cas d'usage de l'accueil (story 7.1) sur un faux adaptateur : lecture rendue telle quelle,
//! bornée à RECENTS ; panne de la base : indisponible. La preuve sur la base réelle (deux modes
//! d'isolation, uniquement mes données) est dans `adaptateurs/tests/suivi.rs`.
use application::identite::Contexte;
use application::suivi::LireAccueil;
use application::ErreurApplication;
use domaine::suivi::{Accueil, LecturesAccueil, RECENTS};

use domaine::suivi::{BrouillonRecent, ClientRecent};
use domaine::RepoError;

struct Fixe(Accueil);
// Story 7.4 : l'accueil lit aussi les documents émis ; ce faux n'en a aucun.
impl domaine::suivi::LecturesDocuments for Fixe {
    async fn documents(&self, _compte: &str) -> Result<Vec<domaine::suivi::DocumentLu>, RepoError> {
        Ok(Vec::new())
    }
}
impl LecturesAccueil for Fixe {
    async fn accueil(&self, compte: &str, combien: usize) -> Result<Accueil, RepoError> {
        if compte == "panne" {
            return Err(RepoError::indisponible());
        }
        assert_eq!(combien, RECENTS);
        Ok(self.0.clone())
    }
}
fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — l'accueil rendu tel que lu ; @edge — jamais plus de RECENTS de chaque
fn lit_et_borne() {
    let trop = Accueil {
        brouillons: (0..8).map(|n| BrouillonRecent { id: n.to_string(), client: None, lignes: 0, cree_le: String::new() }).collect(),
        clients: (0..8).map(|n| ClientRecent { id: n.to_string(), nom: format!("C{n}") }).collect(),
        entreprise_decrite: true,
        pays_choisi: false,
        ..Default::default()
    };
    let a = bloquer(LireAccueil { lectures: &Fixe(trop), aujourd_hui: jour("2026-11-19") }.executer(&ctx("a"))).unwrap();
    assert_eq!((a.brouillons.len(), a.clients.len()), (RECENTS, RECENTS));
    assert_eq!(a.brouillons[0].id, "0", "le plus récent d'abord, ordre gardé");
}

#[test] // @negative — base injoignable : indisponible (503), jamais un accueil vide trompeur
fn panne() {
    assert_eq!(bloquer(LireAccueil { lectures: &Fixe(Accueil::default()), aujourd_hui: jour("2026-11-19") }.executer(&ctx("panne"))), Err(ErreurApplication::Indisponible));
}

// --- Story 7.2 : le suivi des documents émis ------------------------------------------------------

use application::suivi::{FiltreSuivi, ListerDocuments, MESSAGE_ETAT_INCONNU, MESSAGE_TYPE_INCONNU};
use coeur::commun::DateCalendaire;
use domaine::envoi::EtatDuDevis;
use domaine::suivi::{DevisDuDocument, DocumentLu, EtatSuivi, LecturesDocuments};

struct Documents(Vec<(String, DocumentLu)>);
impl LecturesDocuments for Documents {
    async fn documents(&self, compte: &str) -> Result<Vec<DocumentLu>, RepoError> {
        if compte == "panne" {
            return Err(RepoError::indisponible());
        }
        Ok(self.0.iter().filter(|(c, _)| c == compte).map(|(_, d)| d.clone()).collect())
    }
}

fn jour(s: &str) -> DateCalendaire {
    DateCalendaire::analyser(s).unwrap()
}

fn document(compte: &str, n: usize, type_document: &str, etat: Option<EtatDuDevis>, validite: &str) -> (String, DocumentLu) {
    let d = DocumentLu {
        id: format!("doc-{n}"),
        type_document: type_document.into(),
        reference: Some(format!("R-{n}")),
        client: Some(format!("Client {n}")),
        emis_le: "2026-11-19".into(),
        devis: etat.map(|etat| DevisDuDocument { id: format!("devis-{n}"), etat, validite: Some(jour(validite)) }),
        encaissement: None,
        montants: None,
        facture_id: None,
    };
    (compte.into(), d)
}

fn monde() -> Documents {
    Documents(vec![
        document("a", 1, "devis", Some(EtatDuDevis::Envoye), "2026-12-31"),
        document("a", 2, "devis", Some(EtatDuDevis::Accepte), "2026-12-31"),
        document("a", 3, "devis", Some(EtatDuDevis::Refuse), "2026-12-31"),
        document("a", 4, "devis", Some(EtatDuDevis::Envoye), "2026-11-18"),
        document("a", 5, "devis", Some(EtatDuDevis::Annule), "2026-12-31"),
        document("a", 6, "facture", None, "2026-12-31"),
        document("b", 7, "devis", Some(EtatDuDevis::Envoye), "2026-12-31"),
    ])
}

fn lister(d: &Documents, compte: &str, type_document: Option<&str>, etat: Option<&str>) -> Result<Vec<String>, ErreurApplication> {
    let f = FiltreSuivi { type_document: type_document.map(Into::into), etat: etat.map(Into::into) };
    bloquer(ListerDocuments { documents: d, aujourd_hui: jour("2026-11-19") }.executer(&ctx(compte), &f)).map(|v| v.into_iter().map(|x| x.document.id).collect())
}

#[test] // @happy (7.2) — par type, par état, par les deux ; sans filtre, tout, dans l'ordre lu
fn r72_filtres() {
    let d = monde();
    assert_eq!(lister(&d, "a", None, None).unwrap().len(), 6);
    assert_eq!(lister(&d, "a", Some("devis"), Some("envoye")).unwrap(), ["doc-1"]);
    assert_eq!(lister(&d, "a", Some("devis"), Some("accepte")).unwrap(), ["doc-2"]);
    assert_eq!(lister(&d, "a", None, Some("refuse")).unwrap(), ["doc-3"]);
    assert_eq!(lister(&d, "a", None, Some("expire")).unwrap(), ["doc-4"]);
    assert_eq!(lister(&d, "a", None, Some("annule")).unwrap(), ["doc-5"]);
    assert_eq!(lister(&d, "a", Some("facture"), None).unwrap(), ["doc-6"]);
    assert_eq!(lister(&d, "a", Some("facture"), Some("emis")).unwrap(), ["doc-6"], "un document sans devis est « émis »");
    assert_eq!(lister(&d, "a", Some(""), Some("")).unwrap().len(), 6, "un filtre vide est levé");
}

#[test] // @negative (7.2) — aucun document émis : une liste vide ; type ou état inconnu : refusé, nommé
fn r72_vide_et_refus() {
    let d = monde();
    assert!(lister(&d, "neuf", None, None).unwrap().is_empty());
    assert_eq!(lister(&d, "a", Some("bon_de_commande"), Some("perdu")), Err(ErreurApplication::Validation(vec![MESSAGE_TYPE_INCONNU.into(), MESSAGE_ETAT_INCONNU.into()])));
    assert_eq!(lister(&d, "a", None, Some("brouillon")), Err(ErreurApplication::Validation(vec![MESSAGE_ETAT_INCONNU.into()])));
    assert_eq!(lister(&d, "panne", None, None), Err(ErreurApplication::Indisponible));
}

#[test] // @edge (7.2) — validité passée d'un jour : expiré, plus « envoyé » ; nombreux documents
fn r72_expire_et_nombreux() {
    let d = monde();
    let tous = bloquer(ListerDocuments { documents: &d, aujourd_hui: jour("2026-11-19") }.executer(&ctx("a"), &FiltreSuivi::default())).unwrap();
    assert_eq!(tous.iter().find(|x| x.document.id == "doc-4").unwrap().etat, EtatSuivi::Expire);
    let veille = bloquer(ListerDocuments { documents: &d, aujourd_hui: jour("2026-11-18") }.executer(&ctx("a"), &FiltreSuivi::default())).unwrap();
    assert_eq!(veille.iter().find(|x| x.document.id == "doc-4").unwrap().etat, EtatSuivi::Envoye, "le jour même de la validité");
    let beaucoup = Documents((0..500).map(|n| document("a", n, "devis", Some(EtatDuDevis::Envoye), "2026-12-31")).collect());
    assert_eq!(lister(&beaucoup, "a", Some("devis"), Some("envoye")).unwrap().len(), 500);
}

#[test] // @security (7.2) — uniquement mes documents
fn r72_uniquement_les_miens() {
    let d = monde();
    assert!(!lister(&d, "a", None, None).unwrap().contains(&"doc-7".to_string()));
    assert_eq!(lister(&d, "b", None, None).unwrap(), ["doc-7"]);
}

// --- Story 7.4 : l'accueil, ce qui attend une action et les documents récents -------------------

/// L'accueil de 7.1 (un brouillon, un client) et des documents émis.
struct Complet(Documents);
impl LecturesAccueil for Complet {
    async fn accueil(&self, compte: &str, _combien: usize) -> Result<Accueil, RepoError> {
        if compte == "panne" {
            return Err(RepoError::indisponible());
        }
        Ok(Accueil { clients: vec![ClientRecent { id: "c".into(), nom: "Awa".into() }], entreprise_decrite: true, pays_choisi: true, ..Default::default() })
    }
}
impl LecturesDocuments for Complet {
    async fn documents(&self, compte: &str) -> Result<Vec<DocumentLu>, RepoError> {
        self.0.documents(compte).await
    }
}

fn accueil_de(l: &Complet, compte: &str, aujourd_hui: &str) -> Result<Accueil, ErreurApplication> {
    bloquer(LireAccueil { lectures: l, aujourd_hui: jour(aujourd_hui) }.executer(&ctx(compte)))
}

#[test] // @happy (7.4) — ce qui attend (envoyés seuls) et les documents récents, posés sur l'accueil de 7.1
fn r74_attente_et_recents() {
    let l = Complet(monde());
    let a = accueil_de(&l, "a", "2026-11-19").unwrap();
    assert_eq!(a.en_attente.iter().map(|d| d.document.id.as_str()).collect::<Vec<_>>(), ["doc-1"]);
    assert_eq!(a.en_attente_total, 1);
    assert_eq!(a.documents_recents.len(), RECENTS, "les plus récents, cinq au plus");
    assert_eq!(a.clients.len(), 1, "l'accueil de 7.1 reste");
}

#[test] // @negative (7.4) — accepté, refusé, expiré, annulé : n'attend plus ; panne : indisponible
fn r74_n_attend_plus() {
    let l = Complet(monde());
    let a = accueil_de(&l, "a", "2026-11-19").unwrap();
    assert!(!a.en_attente.iter().any(|d| ["doc-2", "doc-3", "doc-4", "doc-5"].contains(&d.document.id.as_str())));
    assert_eq!(accueil_de(&l, "panne", "2026-11-19"), Err(ErreurApplication::Indisponible));
}

#[test] // @edge (7.4) — sans document émis : l'accueil de 7.1 ; validité du jour même : attend encore
fn r74_bords() {
    let l = Complet(monde());
    let neuf = accueil_de(&l, "neuf", "2026-11-19").unwrap();
    assert!(neuf.en_attente.is_empty() && neuf.documents_recents.is_empty() && neuf.en_attente_total == 0);
    let veille = accueil_de(&l, "a", "2026-11-18").unwrap();
    assert_eq!(veille.en_attente_total, 2, "doc-4, valable le 18 : attend encore ce jour-là");
}

#[test] // @security (7.4) — uniquement mes documents
fn r74_uniquement_les_miens() {
    let l = Complet(monde());
    let b = accueil_de(&l, "b", "2026-11-19").unwrap();
    assert_eq!(b.documents_recents.iter().map(|d| d.document.id.as_str()).collect::<Vec<_>>(), ["doc-7"]);
    let a = accueil_de(&l, "a", "2026-11-19").unwrap();
    assert!(!format!("{a:?}").contains("doc-7"));
}

// --- Stories 6.7 et 7.3 : l'état de paiement au suivi et à l'accueil ; les sommes en jeu ---------

use application::suivi::LireSommesEnJeu;
use domaine::suivi::{EncaissementDuDocument, MontantsDuDocument, SommesEnJeu};

/// Une facture émise du compte : son net à payer attendu et la somme reçue ; un devis envoyé : son total.
fn facture(compte: &str, n: usize, attendu: Option<i64>, recu: i64) -> (String, DocumentLu) {
    let (c, mut d) = document(compte, n, "facture", None, "2026-12-31");
    d.encaissement = Some(EncaissementDuDocument { monnaie: "ZZZ".into(), attendu, recu, annulee: false });
    d.montants = Some(MontantsDuDocument { monnaie: "ZZZ".into(), total_du: attendu });
    (c, d)
}

fn envoye(compte: &str, n: usize, total: Option<i64>) -> (String, DocumentLu) {
    let (c, mut d) = document(compte, n, "devis", Some(EtatDuDevis::Envoye), "2026-12-31");
    d.montants = Some(MontantsDuDocument { monnaie: "ZZZ".into(), total_du: total });
    (c, d)
}

fn encaissements() -> Documents {
    Documents(vec![
        facture("a", 10, Some(1000), 0),
        facture("a", 11, Some(1000), 400),
        facture("a", 12, Some(1000), 1000),
        facture("a", 13, None, 0),
        envoye("a", 14, Some(700)),
        envoye("a", 15, None),
        facture("b", 16, Some(9999), 0),
    ])
}

fn sommes(d: &Documents, compte: &str, monnaie: Option<&str>) -> Result<SommesEnJeu, ErreurApplication> {
    bloquer(LireSommesEnJeu { documents: d, aujourd_hui: jour("2026-11-19"), monnaie }.executer(&ctx(compte)))
}

#[test] // @happy (6.7) — les trois états au suivi, filtrables ; l'accueil montre les factures à encaisser
fn r67_etats_au_suivi_et_a_l_accueil() {
    let d = encaissements();
    assert_eq!(lister(&d, "a", None, Some("non_payee")).unwrap(), ["doc-10"]);
    assert_eq!(lister(&d, "a", None, Some("payee_en_partie")).unwrap(), ["doc-11"]);
    assert_eq!(lister(&d, "a", None, Some("payee")).unwrap(), ["doc-12"]);
    assert_eq!(lister(&d, "a", Some("facture"), Some("emis")).unwrap(), ["doc-13"], "attendu non calculé : aucun état de paiement");
    let a = accueil_de(&Complet(encaissements()), "a", "2026-11-19").unwrap();
    assert_eq!(a.a_encaisser.iter().map(|d| d.document.id.as_str()).collect::<Vec<_>>(), ["doc-11", "doc-10"], "la plus ancienne d'abord");
    assert_eq!(a.a_encaisser_total, 2);
}

#[test] // @happy (7.3) — sommes d'un compte fourni, comparées à un calcul attendu
fn r73_sommes_d_un_compte_fourni() {
    let s = sommes(&encaissements(), "a", Some("ZZZ")).unwrap();
    assert_eq!(s, SommesEnJeu { reste_a_encaisser: 1000 + 600, factures: 2, devis_sans_reponse: 700, devis: 1, laisses_de_cote: 2 });
}

#[test] // @negative (7.3) — aucun document : sommes nulles ; panne : indisponible
fn r73_aucun_document() {
    assert_eq!(sommes(&encaissements(), "neuf", Some("ZZZ")).unwrap(), SommesEnJeu::default());
    assert_eq!(sommes(&encaissements(), "panne", Some("ZZZ")), Err(ErreurApplication::Indisponible));
}

#[test] // @edge (7.3) — une autre monnaie que celle du profil : rien n'est compté, tout est laissé de côté
fn r73_autre_monnaie() {
    let s = sommes(&encaissements(), "a", Some("YYY")).unwrap();
    assert_eq!((s.reste_a_encaisser, s.devis_sans_reponse, s.laisses_de_cote), (0, 0, 5));
}

#[test] // @security (6.7, 7.3) — uniquement mes données
fn r73_uniquement_les_miens() {
    assert_eq!(sommes(&encaissements(), "b", Some("ZZZ")).unwrap().reste_a_encaisser, 9999);
    assert_eq!(sommes(&encaissements(), "a", Some("ZZZ")).unwrap().factures, 2);
}
