//! Exclusions et dispenses déclarées pour un document (story 4.11, dernier critère), **sur le profil
//! livré et sur la fixture, sans une ligne changée** : ce qui est déclarable vient du profil (P9
//! `exclusions`, `dispense`, renseignées) ; le service garde la déclaration et son motif, et ne la
//! vérifie pas. Aucun prélèvement d'un pays n'est écrit ici (FIS1).
use application::chiffrage::{exclusions_offertes, regle_pour};
use application::reglage::profil_offert;
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::devis::{BrouillonDeDevis, Exclusion, SaisieBrouillon, MESSAGE_EXCLUSION, MESSAGE_MOTIF};

fn catalogue_d_essai() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml")));
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

fn saisie(v: Vec<Exclusion>) -> SaisieBrouillon {
    SaisieBrouillon { exclusions: v, ..Default::default() }
}

#[test] // @happy — chaque exclusion ou dispense offerte est renseignée au profil, se déclare avec son
        // motif et se relit telle quelle ; les deux profils
fn happy_declarees_et_gardees() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = profil_offert(p, date()).regimes[0].id.clone();
        let regle = regle_pour(p, &regime, date()).unwrap();
        for e in exclusions_offertes(p, date()) {
            let cle = if e.sorte == "exclusion" { "exclusions" } else { "dispense" };
            assert!(matches!(p.resoudre("P9", cle, Some(&e.prelevement), date()), Resolution::Renseignee(_)), "{code} : {} non renseignée", e.prelevement);
            let b = BrouillonDeDevis::selon(&saisie(vec![Exclusion { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: "Attestation présentée".into() }]), Some(&regle.saisie())).unwrap();
            assert_eq!(b.exclusions()[0].motif, "Attestation présentée");
        }
    }
}

#[test] // @negative @edge — un profil qui ne permet rien (liste vide) : toute déclaration refusée ; une
        // dispense « non renseignée » n'est pas offerte ; sans motif : refusée
fn negative_rien_hors_du_profil() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = profil_offert(p, date()).regimes[0].id.clone();
        let regle = regle_pour(p, &regime, date()).unwrap();
        let offertes = exclusions_offertes(p, date());
        for id in p.ids("P9", "dispense") {
            if matches!(p.resoudre("P9", "dispense", Some(id), date()), Resolution::NonRenseignee(_)) {
                assert!(!offertes.iter().any(|e| e.prelevement == id && e.sorte == "dispense"), "{code} : dispense non renseignée offerte");
            }
        }
        let inconnue = Exclusion { prelevement: "prelevement_inconnu".into(), sorte: "exclusion".into(), motif: "x".into() };
        assert_eq!(BrouillonDeDevis::selon(&saisie(vec![inconnue]), Some(&regle.saisie())).unwrap_err(), vec![MESSAGE_EXCLUSION.to_string()]);
        if let Some(e) = offertes.first() {
            let sans = Exclusion { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: " ".into() };
            assert_eq!(BrouillonDeDevis::selon(&saisie(vec![sans]), Some(&regle.saisie())).unwrap_err(), vec![MESSAGE_MOTIF.to_string()]);
        }
    }
}

#[test] // @security — le service ne vérifie pas le motif : un texte piégé reste un texte, gardé tel quel
fn security_motif_texte() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = profil_offert(p, date()).regimes[0].id.clone();
        let regle = regle_pour(p, &regime, date()).unwrap();
        if let Some(e) = exclusions_offertes(p, date()).first() {
            let piege = Exclusion { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: "<img src=x onerror=1>".into() };
            assert_eq!(BrouillonDeDevis::selon(&saisie(vec![piege]), Some(&regle.saisie())).unwrap().exclusions()[0].motif, "<img src=x onerror=1>");
        }
    }
}
