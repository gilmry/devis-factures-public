//! Pays, régime et déclarations (story 2.2), joués **sur le profil livré et sur la fixture en essai,
//! sans une ligne changée** : aucun code de pays, aucun régime ni aucune déclaration n'est écrit
//! ici (FIS1) ; tout est lu du catalogue. Faux dépôt en mémoire (une entreprise par compte, sa
//! version). Quatre classes de tests ; la preuve sur la base réelle est dans
//! `adaptateurs/tests/reglage.rs`.
use std::collections::HashMap;
use std::sync::Mutex;

use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::reglage::{profil_offert, profils_offerts, ChoisirPaysEtRegime, LireReglage, SaisieReglage, MESSAGE_DECLARATION_INCONNUE, MESSAGE_PAYS_FIGE, MESSAGE_PAYS_INCONNU, MESSAGE_REGIME_INCONNU};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::envoi::DocumentsDuCompte;
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

/// Le catalogue d'essai : les profils livrés, plus la fixture (jamais livrée).
fn catalogue_d_essai() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml")));
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

#[derive(Default)]
struct Entreprises(Mutex<HashMap<String, ReglageEnLigne>>);

impl Entreprises {
    fn avec(comptes: &[&str]) -> Self {
        let e = Self::default();
        for c in comptes {
            e.0.lock().unwrap().insert(c.to_string(), Versionnee { donnee: None, version: Version::initiale() });
        }
        e
    }
}

impl DepotReglages for Entreprises {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(compte).cloned())
    }
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        let mut t = self.0.lock().unwrap();
        let Some(v) = t.get_mut(compte) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: Some(r.clone()), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

/// Story 4.7 (R6) : les comptes qui ont déjà émis un document.
struct Emis(Vec<&'static str>);
impl DocumentsDuCompte for Emis {
    async fn a_emis(&self, compte: &str) -> Result<bool, RepoError> {
        Ok(self.0.contains(&compte))
    }
}
const AUCUN: Emis = Emis(Vec::new());

fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — sur chaque profil (livré et fixture) : ses régimes sous leurs noms d'affichage, ses
        // déclarations ; pays, régime et toutes ses déclarations choisis, relus tels quels
fn happy_chaque_profil() {
    let cat = catalogue_d_essai();
    assert!(cat.codes().len() >= 2, "le profil livré et la fixture");
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let offert = profil_offert(p, date());
        assert_eq!((offert.code.as_str(), offert.nom.as_str()), (p.code(), p.nom()));
        assert!(!offert.regimes.is_empty(), "{code} : aucun régime offert");
        for r in &offert.regimes {
            assert!(!r.nom.is_empty() && r.nom != r.id, "{code} : régime {} sans nom d'affichage", r.id);
            assert!(p.ids("P3", "regime").contains(&r.id.as_str()));
        }
        let d = Entreprises::avec(&["a"]);
        let s = SaisieReglage { pays: code.into(), regime: offert.regimes[0].id.clone(), declarations: offert.declarations.iter().map(|x| x.id.clone()).collect() };
        let v = bloquer(ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &AUCUN }.executer(&ctx("a"), Some(1), &s)).unwrap();
        assert_eq!(v.version.valeur(), 2);
        let lu = bloquer(LireReglage { depot: &d }.executer(&ctx("a"))).unwrap().donnee.unwrap();
        assert_eq!((lu.pays(), lu.regime(), lu.declarations().len()), (code, s.regime.as_str(), offert.declarations.len()));
    }
}

#[test] // @negative — un pays qui n'est pas un profil livré (la fixture, contre le catalogue livré) ;
        // un régime d'un autre profil ; une déclaration hors du profil ; sans version : rien n'est écrit
fn negative_hors_du_profil() {
    let livre = CatalogueEmbarque::livre().unwrap();
    let essai = catalogue_d_essai();
    let fixture = essai.codes().into_iter().find(|c| !livre.codes().contains(c)).unwrap();
    let d = Entreprises::avec(&["a"]);
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: &livre, date: date(), documents: &AUCUN };
    let regime_fixture = profil_offert(essai.profil(fixture).unwrap(), date()).regimes[0].id.clone();
    let r = bloquer(choisir.executer(&ctx("a"), Some(1), &SaisieReglage { pays: fixture.into(), regime: regime_fixture.clone(), declarations: vec![] })).unwrap_err();
    assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_PAYS_INCONNU.into()])), "jamais une fixture");
    let livre_code = livre.codes()[0];
    let regimes_livres = profil_offert(livre.profil(livre_code).unwrap(), date()).regimes;
    if !regimes_livres.iter().any(|x| x.id == regime_fixture) {
        let r = bloquer(choisir.executer(&ctx("a"), Some(1), &SaisieReglage { pays: livre_code.into(), regime: regime_fixture, declarations: vec![] })).unwrap_err();
        assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_REGIME_INCONNU.into()])));
    }
    let r = bloquer(choisir.executer(&ctx("a"), Some(1), &SaisieReglage { pays: livre_code.into(), regime: regimes_livres[0].id.clone(), declarations: vec!["declaration_inconnue".into()] })).unwrap_err();
    assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_DECLARATION_INCONNUE.into()])));
    assert!(matches!(bloquer(choisir.executer(&ctx("a"), None, &SaisieReglage { pays: livre_code.into(), regime: regimes_livres[0].id.clone(), declarations: vec![] })), Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
    assert_eq!(bloquer(LireReglage { depot: &d }.executer(&ctx("a"))).unwrap(), Versionnee { donnee: None, version: Version::initiale() }, "rien n'est écrit");
}

#[test] // @edge — un profil sans déclaration (rien à déclarer, rien d'offert) ; régime changé avant tout
        // document ; aucune entreprise décrite : introuvable (lecture et choix)
fn edge_sans_declaration_et_changement() {
    let cat = catalogue_d_essai();
    let offerts = profils_offerts(&cat, date());
    let sans = offerts.iter().find(|p| p.declarations.is_empty()).expect("un profil d'essai sans déclaration");
    let d = Entreprises::avec(&["a"]);
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &AUCUN };
    bloquer(choisir.executer(&ctx("a"), Some(1), &SaisieReglage { pays: sans.code.clone(), regime: sans.regimes[0].id.clone(), declarations: vec![] })).unwrap();
    let avec_deux = offerts.iter().find(|p| p.regimes.len() >= 2).expect("un profil à deux régimes");
    bloquer(choisir.executer(&ctx("a"), Some(2), &SaisieReglage { pays: avec_deux.code.clone(), regime: avec_deux.regimes[0].id.clone(), declarations: vec![] })).unwrap();
    let v = bloquer(choisir.executer(&ctx("a"), Some(3), &SaisieReglage { pays: avec_deux.code.clone(), regime: avec_deux.regimes[1].id.clone(), declarations: vec![] })).unwrap();
    assert_eq!((v.donnee.unwrap().regime(), v.version.valeur()), (avec_deux.regimes[1].id.as_str(), 4), "le nouveau régime vaut");
    assert_eq!(bloquer(LireReglage { depot: &d }.executer(&ctx("neuf"))), Err(ErreurApplication::Introuvable));
    assert_eq!(bloquer(choisir.executer(&ctx("neuf"), Some(1), &SaisieReglage { pays: sans.code.clone(), regime: sans.regimes[0].id.clone(), declarations: vec![] })), Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
}

#[test] // @security — version périmée : conflit avec la version en ligne, rien n'est écrasé ; le réglage
        // de B n'existe pas pour A ; une valeur saisie (taux, texte) ne passe pas pour une clé
fn security_conflit_et_cloisonnement() {
    let cat = catalogue_d_essai();
    let p = &profils_offerts(&cat, date())[0];
    let d = Entreprises::avec(&["a", "b"]);
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &AUCUN };
    let s = SaisieReglage { pays: p.code.clone(), regime: p.regimes[0].id.clone(), declarations: vec![] };
    bloquer(choisir.executer(&ctx("b"), Some(1), &s)).unwrap();
    assert_eq!(bloquer(LireReglage { depot: &d }.executer(&ctx("a"))).unwrap().donnee, None, "rien de B chez A");
    bloquer(choisir.executer(&ctx("a"), Some(1), &s)).unwrap();
    let perime = bloquer(choisir.executer(&ctx("a"), Some(1), &s)).unwrap_err();
    assert!(matches!(perime, RefusEcriture::Conflit(v) if v.version.valeur() == 2));
    let piege = SaisieReglage { regime: "19 %".into(), ..s };
    assert!(matches!(bloquer(choisir.executer(&ctx("a"), Some(2), &piege)), Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
}

/// Les valeurs attendues tenues à côté de chaque profil (S0.16) : (code du profil, texte).
fn valeurs_attendues() -> Vec<(String, &'static str)> {
    let textes = [include_str!("../../profils/ne.attendus.toml"), include_str!("../../profils/fixtures/fr.attendus.toml")];
    textes
        .iter()
        .map(|t| {
            let b = coeur::profil::lire_toml(t).unwrap();
            (b.champ("attendus").and_then(|a| a.champ("profil")).and_then(|p| p.texte()).unwrap().to_string(), *t)
        })
        .collect()
}

#[test] // @happy — avec les valeurs attendues de chaque profil (S0.16) : chaque régime et chaque
        // déclaration qu'elles emploient est offert au choix, sous un nom d'affichage
fn happy_valeurs_attendues_offertes() {
    let cat = catalogue_d_essai();
    let attendues = valeurs_attendues();
    assert_eq!(attendues.len(), cat.codes().len(), "des valeurs attendues pour chaque profil d'essai");
    for (code, texte) in attendues {
        let offert = profil_offert(cat.profil(&code).unwrap(), date());
        let b = coeur::profil::lire_toml(texte).unwrap();
        let cas = b.champ("cas").and_then(|c| c.liste()).unwrap();
        assert!(!cas.is_empty());
        for c in cas {
            let regime = c.champ("regime").and_then(|r| r.texte()).unwrap();
            assert!(offert.regimes.iter().any(|r| r.id == regime), "{code} : le régime attendu {regime} n'est pas offert");
            for d in c.champ("declarations").and_then(|d| d.liste()).unwrap_or(&[]) {
                let d = d.texte().unwrap();
                assert!(offert.declarations.iter().any(|x| x.id == d), "{code} : la déclaration attendue {d} n'est pas offerte");
            }
        }
    }
}

#[test] // @edge — une valeur « non renseignée » à la date n'est offerte nulle part : avant l'entrée en
        // vigueur de ses régimes, le profil livré n'en offre aucun
fn edge_rien_d_offert_avant_l_entree_en_vigueur() {
    let livre = CatalogueEmbarque::livre().unwrap();
    let avant = DateCalendaire::analyser("2000-01-01").unwrap();
    for code in livre.codes() {
        let p = livre.profil(code).unwrap();
        let offert = profil_offert(p, avant);
        for r in &offert.regimes {
            assert!(matches!(p.resoudre("P3", "regime", Some(&r.id), avant), coeur::profil::Resolution::Renseignee(_)));
        }
        assert!(offert.regimes.len() < profil_offert(p, date()).regimes.len(), "{code} : des régimes datés sont offerts avant leur date");
    }
}

#[test] // @happy @negative @security — R6 (story 4.7) : avant tout document émis, le pays se change ;
        // après un premier document, le changer est refusé, avec un message, quel que soit l'écran ;
        // le régime et les déclarations, eux, se changent encore
fn r6_pays_fige_apres_un_premier_document() {
    let cat = catalogue_d_essai();
    let offerts = profils_offerts(&cat, date());
    let (p1, p2) = (&offerts[0], &offerts[1]);
    let d = Entreprises::avec(&["a", "b"]);
    let s1 = SaisieReglage { pays: p1.code.clone(), regime: p1.regimes[0].id.clone(), declarations: vec![] };
    let s2 = SaisieReglage { pays: p2.code.clone(), regime: p2.regimes[0].id.clone(), declarations: vec![] };
    let libre = ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &AUCUN };
    bloquer(libre.executer(&ctx("a"), Some(1), &s1)).unwrap();
    bloquer(libre.executer(&ctx("a"), Some(2), &s2)).unwrap();
    bloquer(libre.executer(&ctx("a"), Some(3), &s1)).unwrap();
    let emis = Emis(vec!["a"]);
    let fige = ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &emis };
    let r = bloquer(fige.executer(&ctx("a"), Some(4), &s2)).unwrap_err();
    assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_PAYS_FIGE.into()])));
    assert_eq!(bloquer(LireReglage { depot: &d }.executer(&ctx("a"))).unwrap().donnee.unwrap().pays(), p1.code, "rien n'est écrit");
    if p1.regimes.len() >= 2 {
        let v = bloquer(fige.executer(&ctx("a"), Some(4), &SaisieReglage { regime: p1.regimes[1].id.clone(), ..s1.clone() })).unwrap();
        assert_eq!(v.donnee.unwrap().regime(), p1.regimes[1].id, "le régime se change encore");
    }
    // Un premier choix de pays, sans pays encore réglé, n'est pas un changement.
    let emis_b = Emis(vec!["b"]);
    bloquer(ChoisirPaysEtRegime { depot: &d, catalogue: &cat, date: date(), documents: &emis_b }.executer(&ctx("b"), Some(1), &s2)).unwrap();
}
