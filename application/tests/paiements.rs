//! Story 6.6 — noter un paiement reçu, côté application : moyens lus du profil qui a scellé la
//! facture, somme aux décimales de sa monnaie, date du jour au fuseau du profil, contre-passation.
//! Quatre classes de tests sur le profil livré et la fixture ; aucun moyen ni aucune monnaie écrits
//! ici (tout est lu du catalogue). La preuve sur la base réelle : `adaptateurs/tests/paiements.rs`.
use std::sync::Mutex;

use application::identite::Contexte;
use application::paiements::{ContrePasserPaiement, LirePaiements, NoterPaiement, CODE_CONTRE_PASSATION, CODE_PAS_EMISE};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::DateEmission;
use coeur::paiement::moyens_de_paiement;
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::emission::HorlogeCalendaire;
use domaine::factures::EtatDeLaFacture;
use domaine::paiements::*;
use domaine::RepoError;

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

const JOUR: &str = "2026-11-20";

fn jour() -> DateCalendaire {
    DateCalendaire::analyser(JOUR).unwrap()
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: jour(), fuseau: p.fuseau(jour()).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

/// Une facture en mémoire, et ses paiements (en ajout seul : aucune méthode ne retire).
struct Memoire {
    facture: Option<FacturePourPaiement>,
    paiements: Mutex<Vec<Paiement>>,
}

impl Memoire {
    fn emise(profil: &str, decimales: u8, attendu: Option<i64>) -> Self {
        let f = FactureAEncaisser { document_id: "doc".into(), profil: profil.into(), monnaie: "M".into(), decimales, attendu, total_toutes_taxes: attendu };
        Memoire { facture: Some(FacturePourPaiement::Emise { etat: EtatDeLaFacture::Emise, facture: f }), paiements: Mutex::new(Vec::new()) }
    }
}

impl DepotPaiements for Memoire {
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourPaiement>, RepoError> {
        Ok(if compte == "a" && id == "f" { self.facture.clone() } else { None })
    }
    async fn paiements(&self, _: &str, _: &str) -> Result<Vec<Paiement>, RepoError> {
        Ok(self.paiements.lock().unwrap().clone())
    }
    async fn ajouter(&self, _: &str, _: &str, _: &str, n: &NouveauPaiement) -> Result<IssueAjout, RepoError> {
        let mut t = self.paiements.lock().unwrap();
        if n.contre_passe.is_some() && t.iter().any(|p| p.contre_passe == n.contre_passe) {
            return Ok(IssueAjout::DejaContrePasse);
        }
        let p = Paiement { id: n.id.clone(), date: n.date.clone(), montant: n.montant, moyen: n.moyen.clone(), note: n.note.clone(), contre_passe: n.contre_passe.clone(), enregistre_le: "t".into(), droits: n.droits.clone() };
        t.push(p.clone());
        Ok(IssueAjout::Ajoute(p))
    }
}

/// Un identifiant de paiement (UUID, comme l'écran le tire), stable pour un nom d'essai.
fn u(nom: &str) -> String {
    let h = nom.bytes().fold(0u64, |h, b| h.wrapping_mul(131).wrapping_add(u64::from(b)));
    format!("00000000-0000-4000-8000-{:012x}", h & 0xffff_ffff_ffff)
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn saisie(somme: &str, moyen: &str) -> SaisiePaiement {
    SaisiePaiement { date: JOUR.into(), somme: somme.into(), moyen: moyen.into(), note: None }
}

/// Les profils du catalogue et leurs moyens du jour (au moins un chacun).
fn profils() -> Vec<(String, Vec<String>)> {
    let c = catalogue();
    c.codes().into_iter().map(|code| (code.to_string(), moyens_de_paiement(c.profil(code).unwrap(), jour()).into_iter().map(|m| m.cle).collect())).collect()
}

#[tokio::test] // @happy — chaque moyen de chaque profil : noté, lu, la facture inchangée
async fn happy_chaque_moyen_du_profil() {
    let c = catalogue();
    for (code, moyens) in profils() {
        assert!(!moyens.is_empty(), "{code} : le profil nomme ses moyens");
        let m = Memoire::emise(&code, 0, Some(1_000_000));
        let noter = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
        for (i, moyen) in moyens.iter().enumerate() {
            let n = noter.executer(&ctx("a"), "f", &saisie("100", moyen), &u(&format!("p{i}"))).await.unwrap();
            assert_eq!((n.paiement.montant, n.paiement.moyen.as_str(), n.trop_percu), (100, moyen.as_str(), false));
        }
        let lu = LirePaiements { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("a"), "f").await.unwrap();
        assert_eq!(lu.paiements.len(), moyens.len());
        assert_eq!(lu.moyens.iter().map(|x| x.cle.clone()).collect::<Vec<_>>(), moyens);
        assert_eq!(lu.aujourd_hui.as_deref(), Some(JOUR));
    }
}

#[tokio::test] // @negative — brouillon : refus nommé ; moyen hors du profil, somme trop fine : 400
async fn negative_brouillon_et_saisie() {
    let c = catalogue();
    let (code, moyens) = profils().remove(0);
    let b = Memoire { facture: Some(FacturePourPaiement::Brouillon), paiements: Mutex::new(Vec::new()) };
    let e = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &b }.executer(&ctx("a"), "f", &saisie("100", &moyens[0]), &u("p")).await.unwrap_err();
    assert!(matches!(e, ErreurApplication::Refusee { code: CODE_PAS_EMISE, .. }));
    let lu = LirePaiements { catalogue: &c, horloge: &Horloge, paiements: &b }.executer(&ctx("a"), "f").await.unwrap();
    assert!(lu.facture.is_none() && lu.paiements.is_empty() && lu.moyens.is_empty());
    let m = Memoire::emise(&code, 0, Some(1000));
    let noter = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
    let e = noter.executer(&ctx("a"), "f", &saisie("100", "hors_du_profil"), &u("p")).await.unwrap_err();
    assert_eq!(e, ErreurApplication::Validation(vec![MESSAGE_MOYEN.into()]));
    let e = noter.executer(&ctx("a"), "f", &saisie("100,5", &moyens[0]), &u("p")).await.unwrap_err();
    assert_eq!(e, ErreurApplication::Validation(vec![MESSAGE_SOMME_FINE.into()]));
    assert!(m.paiements.lock().unwrap().is_empty(), "rien n'est écrit");
}

#[tokio::test] // @edge — trop-perçu accepté avec l'avertissement ; contre-passation qui fait redescendre
async fn edge_trop_percu_et_contre_passation() {
    let c = catalogue();
    let (code, moyens) = profils().remove(0);
    let m = Memoire::emise(&code, 0, Some(1000));
    let noter = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
    assert!(!noter.executer(&ctx("a"), "f", &saisie("1000", &moyens[0]), &u("p1")).await.unwrap().trop_percu, "paiement pile");
    assert!(noter.executer(&ctx("a"), "f", &saisie("1", &moyens[0]), &u("p2")).await.unwrap().trop_percu);
    let cp = ContrePasserPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
    let x = cp.executer(&ctx("a"), "f", &u("p2"), &u("p3")).await.unwrap();
    assert_eq!((x.montant, x.contre_passe.as_deref(), x.date.as_str()), (-1, Some(u("p2").as_str()), JOUR));
    assert_eq!(total_recu(&m.paiements.lock().unwrap()), 1000);
    let e = cp.executer(&ctx("a"), "f", &u("p2"), &u("p4")).await.unwrap_err();
    assert_eq!(e, ErreurApplication::Refusee { code: CODE_CONTRE_PASSATION, message: MESSAGE_DEJA_CONTRE_PASSE.into() });
    assert_eq!(cp.executer(&ctx("a"), "f", "inconnu", &u("p5")).await.unwrap_err(), ErreurApplication::Introuvable);
    // Attendu non calculé (G7) : jamais de trop-perçu.
    let n = Memoire::emise(&code, 0, None);
    assert!(!NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &n }.executer(&ctx("a"), "f", &saisie("5", &moyens[0]), &u("q")).await.unwrap().trop_percu);
}

#[tokio::test] // @security — la facture d'un autre compte : introuvable, comme une facture absente
async fn security_facture_d_un_autre() {
    let c = catalogue();
    let (code, moyens) = profils().remove(0);
    let m = Memoire::emise(&code, 0, Some(1000));
    let e = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("b"), "f", &saisie("100", &moyens[0]), &u("p")).await.unwrap_err();
    assert_eq!(e, ErreurApplication::Introuvable);
    assert_eq!(LirePaiements { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("b"), "f").await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(ContrePasserPaiement { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("b"), "f", &u("p"), &u("q")).await.unwrap_err(), ErreurApplication::Introuvable);
    assert!(m.paiements.lock().unwrap().is_empty());
}

// --- Story 6.13 : le droit sur l'encaissement, sur le profil livré (valeurs lues au profil) ------

/// Le premier droit sur l'encaissement actif du profil livré à la date du jour, qui nomme un moyen
/// et un montant : (moyen, montant en unités, seuil en unités). Lu au profil, jamais écrit ici.
fn droit_du_profil(c: &CatalogueEmbarque) -> Option<(String, String, i64, Option<i64>)> {
    for code in c.codes() {
        let p = c.profil(code).unwrap();
        for id in p.ids("P9", "prelevement") {
            if let coeur::profil::Resolution::Renseignee(v) = p.resoudre("P9", "prelevement", Some(id), jour()) {
                let x = v.contenu();
                let txt = |k: &str| x.champ(k).and_then(coeur::profil::Brut::texte);
                if txt("nature") == Some("droit_sur_encaissement") && v.etat() == Some(coeur::profil::EtatPrelevement::Actif) {
                    let moyen = x.champ("condition").and_then(|c| c.champ("moyen_de_paiement")).and_then(coeur::profil::Brut::texte);
                    let montant = x.champ("montant_fixe").and_then(coeur::profil::Brut::entier);
                    if let (Some(m), Some(n)) = (moyen, montant) {
                        return Some((code.to_string(), m.to_string(), n, x.champ("dispense_facture_ttc_inferieure_a").and_then(coeur::profil::Brut::entier)));
                    }
                }
            }
        }
    }
    None
}

#[tokio::test] // @happy 6.13 — le moyen qui déclenche : le droit du profil, gardé avec le paiement ; un autre moyen : aucun ; la facture ne change pas
async fn r613_droit_ne_et_moyen_sans_droit() {
    let c = catalogue();
    let (code, moyen, montant, seuil) = droit_du_profil(&c).expect("un droit sur l'encaissement au profil livré");
    let ttc = seuil.unwrap_or(0) * 10;
    let m = Memoire::emise(&code, 0, Some(ttc));
    let noter = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
    let n = noter.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p1")).await.unwrap();
    assert_eq!(n.paiement.droits.len(), 1);
    assert_eq!(n.paiement.droits[0].montant, montant);
    assert!(!n.paiement.droits[0].valeurs.is_empty());
    let autre = profils().into_iter().find(|(c, _)| c == &code).unwrap().1.into_iter().find(|x| x != &moyen).expect("un autre moyen");
    let n = noter.executer(&ctx("a"), "f", &saisie("100", &autre), &u("p2")).await.unwrap();
    assert!(n.paiement.droits.is_empty(), "un moyen qui ne déclenche pas : aucun droit");
    // La facture et son attendu ne changent pas : le reçu est la somme des paiements, rien de plus.
    let lu = LirePaiements { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("a"), "f").await.unwrap();
    assert_eq!(lu.facture.unwrap().attendu, Some(ttc));
    assert_eq!(total_recu(&lu.paiements), 200);
}

#[tokio::test] // @edge 6.13 — deux paiements qui déclenchent : la règle d'attente du profil (un seul) ; contre-passé, le droit peut renaître ; sous le seuil : aucun
async fn r613_plusieurs_paiements_contre_passation_et_seuil() {
    let c = catalogue();
    let (code, moyen, _, seuil) = droit_du_profil(&c).expect("droit");
    let ttc = seuil.unwrap_or(0) * 10;
    let m = Memoire::emise(&code, 0, Some(ttc));
    let noter = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m };
    let a = noter.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p1")).await.unwrap();
    assert_eq!(a.paiement.droits.len(), 1);
    assert!(a.paiement.droits[0].regle_attente.is_some(), "la règle d'attente est nommée");
    assert!(noter.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p2")).await.unwrap().paiement.droits.is_empty(), "un seul par facture");
    ContrePasserPaiement { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("a"), "f", &u("p1"), &u("cp1")).await.unwrap();
    assert_eq!(noter.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p3")).await.unwrap().paiement.droits.len(), 1, "le droit du paiement contre-passé est annulé avec lui");
    if let Some(s) = seuil {
        let sous = Memoire::emise(&code, 0, Some(s - 1));
        let n = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &sous }.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p")).await.unwrap();
        assert!(n.paiement.droits.is_empty(), "facture dispensée sous le seuil");
    }
}

#[tokio::test] // @security 6.13 — le droit n'est jamais repris de l'écran : la saisie n'a aucun champ de droit ; seul le cœur le calcule
async fn r613_droit_jamais_de_l_ecran() {
    let c = catalogue();
    let (code, moyen, _, _) = droit_du_profil(&c).expect("droit");
    // Total inconnu (G7) : aucun droit, quoi que l'écran envoie (la saisie ne porte que date, somme, moyen, note).
    let m = Memoire::emise(&code, 0, None);
    let n = NoterPaiement { catalogue: &c, horloge: &Horloge, paiements: &m }.executer(&ctx("a"), "f", &saisie("100", &moyen), &u("p")).await.unwrap();
    assert!(n.paiement.droits.is_empty());
}
