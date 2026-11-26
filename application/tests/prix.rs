//! Prix et remises des lignes (story 4.4), **sur le profil livré et sur la fixture en essai, sans une
//! ligne changée** : la monnaie, son nombre de décimales et sa forme d'affichage sont lus du profil ;
//! aucun code de monnaie ni aucun sigle n'est écrit ici (FIS1). Les refus de la saisie (trop fin,
//! négatif, pourcentage, borne) sont aussi prouvés dans le domaine (`domaine/src/devis.rs`).
use std::collections::HashMap;
use std::sync::Mutex;

use application::chiffrage::{affichage, ecrire, monnaie, regle_des_lignes};
use coeur::commun::DateCalendaire;
use coeur::profil::{Brut, CatalogueProfils, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::devis::{BrouillonDeDevis, SaisieBrouillon, SaisieLigne, SaisieMontant};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

fn catalogue_d_essai() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml")));
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

fn ligne(prix: &str, remise: Option<&str>, code: &str) -> SaisieBrouillon {
    let m = |x: &str| Some(SaisieMontant { montant: x.into(), monnaie: code.into() });
    SaisieBrouillon { lignes: vec![SaisieLigne { designation: "Pose".into(), quantite: "2".into(), prix_unitaire: m(prix), remise: remise.and_then(m), ..Default::default() }], ..Default::default() }
}

#[derive(Default)]
struct Reglages(Mutex<HashMap<String, ReglageEnLigne>>);

impl DepotReglages for Reglages {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(compte).cloned())
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        Ok(Remplacement::Absente)
    }
}

fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — sur chaque profil : un prix entier et une remise en montant, gardés en unités mineures
        // au nombre de décimales du profil ; un prix à autant de décimales que la monnaie en a
fn happy_chaque_profil() {
    let cat = catalogue_d_essai();
    assert!(cat.codes().len() >= 2);
    for code in cat.codes() {
        let m = monnaie(cat.profil(code).unwrap(), date()).expect("monnaie renseignée");
        let b = BrouillonDeDevis::dans(&ligne("1500", Some("100"), &m.code), Some(&m)).unwrap();
        let l = &b.lignes()[0];
        let unite = 10i64.pow(m.decimales as u32);
        assert_eq!((l.prix().unwrap().unites(), l.remise().unwrap().unites()), (1500 * unite, 100 * unite), "{code}");
        if m.decimales > 0 {
            let fin = format!("12,{}", "5".repeat(m.decimales as usize));
            assert!(BrouillonDeDevis::dans(&ligne(&fin, None, &m.code), Some(&m)).is_ok(), "{code} : {fin}");
        }
    }
}

#[test] // @negative — un prix plus fin que la monnaie du profil : refusé, jamais arrondi ; une autre monnaie
        // que celle du profil (celle de l'autre profil) : refusée
fn negative_trop_fin_et_autre_monnaie() {
    let cat = catalogue_d_essai();
    let monnaies: Vec<_> = cat.codes().into_iter().map(|c| monnaie(cat.profil(c).unwrap(), date()).unwrap()).collect();
    for m in &monnaies {
        let fin = format!("1,{}1", "0".repeat(m.decimales as usize));
        let r = BrouillonDeDevis::dans(&ligne(&fin, None, &m.code), Some(m)).unwrap_err();
        assert!(r[0].contains("jamais arrondi"), "{}: {r:?}", m.code);
        for autre in monnaies.iter().filter(|x| x.code != m.code) {
            let r = BrouillonDeDevis::dans(&ligne("1", None, &autre.code), Some(m)).unwrap_err();
            assert!(r[0].contains("monnaie de votre pays"), "{r:?}");
        }
    }
}

#[test] // @edge — la forme d'affichage vient du profil (son sigle quand il en donne un, sinon son code) ;
        // sans pays choisi : aucune règle, un prix ne se saisit pas
fn edge_affichage_et_sans_pays() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let m = monnaie(p, date()).unwrap();
        let a = affichage(p, &m, date());
        let attendu = match p.resoudre("P1", "affichage", None, date()) {
            Resolution::Renseignee(v) => v.contenu().champ("sigle").and_then(Brut::texte).map(str::to_string).unwrap_or(m.code.clone()),
            Resolution::NonRenseignee(_) => m.code.clone(),
        };
        assert_eq!(a.sigle, attendu, "{code}");
        assert!(ecrire(1_234_500, m.decimales, &a).contains(&attendu));
    }
    let r = Reglages::default();
    assert_eq!(bloquer(regle_des_lignes(&r, &cat, "a", date())).unwrap(), None);
    r.0.lock().unwrap().insert("a".into(), Versionnee { donnee: None, version: Version::initiale() });
    assert_eq!(bloquer(regle_des_lignes(&r, &cat, "a", date())).unwrap(), None, "entreprise décrite, pays non choisi");
}

#[test] // @security — aucun flottant : un prix en notation scientifique ou démesuré est refusé, sans dépassement ;
        // la règle des lignes d'un compte est celle de son pays, jamais d'un autre compte
fn security() {
    let cat = catalogue_d_essai();
    let code = cat.codes()[0];
    let m = monnaie(cat.profil(code).unwrap(), date()).unwrap();
    for x in ["1e3", "1.5e2", &"9".repeat(40)] {
        assert!(BrouillonDeDevis::dans(&ligne(x, None, &m.code), Some(&m)).is_err(), "{x}");
    }
    let r = Reglages::default();
    let regime = application::reglage::profil_offert(cat.profil(code).unwrap(), date()).regimes[0].id.clone();
    r.0.lock().unwrap().insert("b".into(), Versionnee { donnee: Some(ReglageFiscal::relu(code.into(), regime, vec![])), version: Version::initiale() });
    assert!(bloquer(regle_des_lignes(&r, &cat, "b", date())).unwrap().is_some());
    assert_eq!(bloquer(regle_des_lignes(&r, &cat, "a", date())).unwrap(), None, "le pays d'un autre compte ne vaut pas pour celui-ci");
}
