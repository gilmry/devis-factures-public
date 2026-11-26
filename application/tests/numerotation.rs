//! Numérotation (story 2.3), jouée **sur le profil livré et sur la fixture en essai, sans une ligne
//! changée** : aucun code de pays n'est écrit ici (FIS1) ; chaque profil est pris au catalogue, et
//! la règle lue de lui (le livré ne permet aucun réglage, la fixture permet des séries distinctes :
//! le test le constate, il ne le suppose pas). Faux dépôts en mémoire. La preuve sur la base réelle,
//! l'émission comprise, est dans `adaptateurs/tests/numerotation.rs`.
use std::collections::HashMap;
use std::sync::Mutex;

use application::ecriture::{RefusEcriture, MESSAGE_SANS_VERSION};
use application::identite::Contexte;
use application::numerotation::{LireNumerotation, ReglerNumerotation, MESSAGE_DOUBLON, MESSAGE_NON_PERMIS, MESSAGE_PREFIXE, MESSAGE_TYPE};
use application::reglage::profil_offert;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::types_offerts;
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::numerotation::{reglage_permis, DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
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

/// Le réglage fiscal de chaque compte (pays et premier régime du profil).
#[derive(Default)]
struct Fiscal(Mutex<HashMap<String, ReglageEnLigne>>);

impl Fiscal {
    fn pose(&self, compte: &str, p: &Profil) {
        let regime = profil_offert(p, date()).regimes.remove(0).id;
        let r = ReglageFiscal::new(p.code(), &regime, &[]).unwrap();
        self.0.lock().unwrap().insert(compte.into(), Versionnee { donnee: Some(r), version: Version::initiale() });
    }
}

impl DepotReglages for Fiscal {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(compte).cloned())
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        unreachable!("la numérotation ne choisit pas le pays")
    }
}

/// Le réglage de la numérotation de chaque compte ; sans ligne : vide, version initiale.
#[derive(Default)]
struct Numerotations(Mutex<HashMap<String, NumerotationEnLigne>>);

impl DepotNumerotation for Numerotations {
    async fn lire(&self, compte: &str) -> Result<NumerotationEnLigne, RepoError> {
        Ok(self.0.lock().unwrap().get(compte).cloned().unwrap_or(Versionnee { donnee: ReglageNumerotation::vide(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        let en_ligne = self.lire(compte).await?;
        if en_ligne.version != depuis {
            return Ok(Remplacement::Perimee(en_ligne));
        }
        let v = Versionnee { donnee: r.clone(), version: depuis.suivante().unwrap() };
        self.0.lock().unwrap().insert(compte.into(), v.clone());
        Ok(Remplacement::Remplacee(v))
    }
}

fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

/// Les profils du catalogue d'essai, partagés selon ce qu'ils permettent : (sans réglage, réglables).
fn profils(cat: &CatalogueEmbarque) -> (Vec<&Profil>, Vec<&Profil>) {
    let tous: Vec<&Profil> = cat.codes().into_iter().filter_map(|c| cat.profil(c)).collect();
    let (reglables, fixes): (Vec<&Profil>, Vec<&Profil>) = tous.into_iter().partition(|p| reglage_permis(p, date()));
    assert!(!reglables.is_empty() && !fixes.is_empty(), "le catalogue d'essai doit porter un profil réglable et un profil qui ne l'est pas");
    (fixes, reglables)
}

fn demande(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(t, p)| ((*t).to_string(), (*p).to_string())).collect()
}

/// Un type offert par le profil (le premier) et un autre (le second), s'il y en a.
fn types(p: &Profil) -> (String, String) {
    let t = types_offerts(p, date());
    (t[0].clone(), t.get(1).cloned().unwrap_or_else(|| t[0].clone()))
}

#[test] // @happy — profil sans réglage : la forme se lit, une suite par type offert, sans préfixe, rien à régler
fn happy_lecture_sans_reglage() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).0 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        let v = bloquer(LireNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() }.executer(&ctx("a"))).unwrap();
        assert!(!v.donnee.reglable, "{} : réglable", p.code());
        assert_eq!(v.version, Version::initiale());
        let mut vus: Vec<String> = v.donnee.series.iter().map(|s| s.type_document.cle().to_string()).collect();
        let mut offerts = types_offerts(p, date());
        vus.sort();
        offerts.sort();
        assert_eq!(vus, offerts, "{} : une forme par type offert", p.code());
        assert!(v.donnee.series.iter().all(|s| s.prefixe.is_none() && s.exemples == ["1", "2", "3"]));
    }
}

#[test] // @happy — profil réglable (fixture en essai) : un préfixe par type, relu, version suivante
fn happy_reglage_permis() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).1 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        let (t, _) = types(p);
        let regler = ReglerNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() };
        let v = bloquer(regler.executer(&ctx("a"), Some(1), &demande(&[(&t, "DEV-")]))).unwrap();
        assert!(v.donnee.reglable);
        assert_eq!(v.version.valeur(), 2);
        let serie = v.donnee.series.iter().find(|s| s.type_document.cle() == t).unwrap();
        assert_eq!((serie.prefixe.as_deref(), serie.exemples[0].as_str()), (Some("DEV-"), "DEV-1"));
        let relu = bloquer(LireNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() }.executer(&ctx("a"))).unwrap();
        assert_eq!(relu, v);
    }
}

#[test] // @negative — réglage que le profil ne permet pas : refusé, nommé, rien n'est écrit
fn negative_reglage_non_permis() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).0 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        let (t, _) = types(p);
        let e = bloquer(ReglerNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() }.executer(&ctx("a"), Some(1), &demande(&[(&t, "DEV-")])));
        assert_eq!(e, Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_NON_PERMIS.into()]))));
        assert!(bloquer(n.lire("a")).unwrap().donnee.est_vide(), "{} : un réglage refusé a été écrit", p.code());
    }
}

#[test] // @negative — préfixe hors de ce que le socle admet, type non offert, version absente, pays non choisi
fn negative_prefixe_type_version_pays() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).1 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        let (t, _) = types(p);
        let regler = ReglerNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() };
        for mauvais in ["dev-", "TROP-LONG", "Q2026", "A B"] {
            assert_eq!(bloquer(regler.executer(&ctx("a"), Some(1), &demande(&[(&t, mauvais)]))), Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_PREFIXE.into()]))), "« {mauvais} »");
        }
        assert_eq!(bloquer(regler.executer(&ctx("a"), Some(1), &demande(&[("inconnu", "X-")]))), Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_TYPE.into()]))));
        assert_eq!(bloquer(regler.executer(&ctx("a"), None, &demande(&[(&t, "X-")]))), Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()]))));
        // Pays non choisi (aucune entreprise, ou entreprise sans pays) : rien ne se règle (introuvable),
        // et la lecture dit que le pays manque.
        assert_eq!(bloquer(regler.executer(&ctx("b"), Some(1), &demande(&[]))), Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        let sans_pays = bloquer(LireNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() }.executer(&ctx("b"))).unwrap();
        assert!(!sans_pays.donnee.pays_choisi && !sans_pays.donnee.reglable && sans_pays.donnee.series.is_empty());
        assert!(bloquer(n.lire("a")).unwrap().donnee.est_vide());
    }
}

#[test] // @edge — réglage changé deux fois (versions qui se suivent) ; version périmée : 409 avec la version en ligne ; demande vide : retour à la forme du socle
fn edge_versions_et_retour() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).1 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        let (t, _) = types(p);
        let regler = ReglerNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() };
        bloquer(regler.executer(&ctx("a"), Some(1), &demande(&[(&t, "A-")]))).unwrap();
        bloquer(regler.executer(&ctx("a"), Some(2), &demande(&[(&t, "B-")]))).unwrap();
        match bloquer(regler.executer(&ctx("a"), Some(2), &demande(&[(&t, "C-")]))) {
            Err(RefusEcriture::Conflit(en_ligne)) => {
                assert_eq!(en_ligne.version.valeur(), 3);
                assert_eq!(en_ligne.donnee.reglage.prefixes()[0].1, "B-", "la version en ligne est rendue");
            }
            autre => panic!("attendu : conflit, obtenu {autre:?}"),
        }
        let v = bloquer(regler.executer(&ctx("a"), Some(3), &[])).unwrap();
        assert!(v.donnee.reglage.est_vide() && v.donnee.series.iter().all(|s| s.prefixe.is_none()));
    }
}

#[test] // @security — réglage réservé au propriétaire : celui de A ne se lit ni ne s'écrit depuis B ; deux types sous un même préfixe : refusé
fn security_proprietaire_et_doublon() {
    let cat = catalogue_d_essai();
    for p in profils(&cat).1 {
        let (f, n) = (Fiscal::default(), Numerotations::default());
        f.pose("a", p);
        f.pose("b", p);
        let (t1, t2) = types(p);
        let regler = ReglerNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() };
        bloquer(regler.executer(&ctx("a"), Some(1), &demande(&[(&t1, "A-")]))).unwrap();
        let de_b = bloquer(LireNumerotation { numerotations: &n, reglages: &f, catalogue: &cat, date: date() }.executer(&ctx("b"))).unwrap();
        assert!(de_b.donnee.reglage.est_vide() && de_b.version == Version::initiale(), "B voit le réglage de A");
        bloquer(regler.executer(&ctx("b"), Some(1), &demande(&[(&t1, "Z-")]))).unwrap();
        assert_eq!(bloquer(n.lire("a")).unwrap().donnee.prefixes()[0].1, "A-", "B a écrit le réglage de A");
        if t1 != t2 {
            let e = bloquer(regler.executer(&ctx("a"), Some(2), &demande(&[(&t1, "X-"), (&t2, "X-")])));
            assert_eq!(e, Err(RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_DOUBLON.into()]))));
        }
    }
}
