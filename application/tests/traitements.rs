//! Traitement de taxe et nature de l'opération d'une ligne (story 4.5), **sur le profil livré et sur la
//! fixture en essai, sans une ligne changée** : aucun traitement, aucun régime ni aucune nature d'un
//! pays n'est écrit ici (FIS1) ; chaque régime de chaque profil est parcouru, et ce qui est offert est
//! comparé à ce que dit le profil.
use application::chiffrage::{regle_pour, traitements_du_regime};
use application::reglage::profil_offert;
use coeur::commun::DateCalendaire;
use coeur::profil::{Brut, CatalogueProfils, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::devis::{BrouillonDeDevis, SaisieBrouillon, SaisieLigne, MESSAGE_TRAITEMENT, MESSAGE_TRAITEMENT_IMPOSE};

fn catalogue_d_essai() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml")));
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

fn avec(traitement: Option<&str>, operation: Option<&str>) -> SaisieBrouillon {
    SaisieBrouillon {
        lignes: vec![SaisieLigne { designation: "Pose".into(), quantite: "1".into(), traitement: traitement.map(str::to_string), operation: operation.map(str::to_string), ..Default::default() }],
        ..Default::default()
    }
}

/// Chaque (profil, régime) des profils d'essai.
fn regimes(cat: &CatalogueEmbarque) -> Vec<(String, String)> {
    cat.codes().into_iter().flat_map(|c| profil_offert(cat.profil(c).unwrap(), date()).regimes.into_iter().map(move |r| (c.to_string(), r.id))).collect()
}

#[test] // @happy — pour chaque régime qui facture la taxe : les traitements offerts sont ceux du profil,
        // proposés, sous leur libellé du profil ; chacun s'enregistre sur une ligne ; les deux profils
fn happy_traitements_offerts() {
    let cat = catalogue_d_essai();
    let mut offerts = 0;
    for (code, regime) in regimes(&cat) {
        let p = cat.profil(&code).unwrap();
        let r = regle_pour(p, &regime, date()).unwrap();
        for t in &r.traitements {
            let Resolution::Renseignee(v) = p.resoudre("P4", "traitement", Some(&t.id), date()) else { panic!("{code} {}", t.id) };
            assert_eq!(v.propose(), Some(true), "{code} : {} offert sans être proposé", t.id);
            assert_eq!(Some(t.libelle.as_str()), v.contenu().champ("libelle").and_then(Brut::texte));
            let b = BrouillonDeDevis::selon(&avec(Some(&t.id), None), Some(&r.saisie())).unwrap();
            assert_eq!(b.lignes()[0].traitement(), Some(t.id.as_str()));
            offerts += 1;
        }
    }
    assert!(offerts > 0, "aucun traitement offert sur aucun profil");
}

#[test] // @negative @security — un traitement « déclaré, non proposé » envoyé directement ; un traitement
        // d'un autre profil ; à un régime à traitement imposé (G8, FR-070) : refusés, rien n'est construit
fn negative_hors_de_la_liste() {
    let cat = catalogue_d_essai();
    for (code, regime) in regimes(&cat) {
        let p = cat.profil(&code).unwrap();
        let r = regle_pour(p, &regime, date()).unwrap();
        for id in p.ids("P4", "traitement") {
            if r.traitements.iter().any(|t| t.id == id) {
                continue;
            }
            let e = BrouillonDeDevis::selon(&avec(Some(id), None), Some(&r.saisie())).unwrap_err();
            let attendu = if r.impose.is_some() { MESSAGE_TRAITEMENT_IMPOSE } else { MESSAGE_TRAITEMENT };
            assert!(e[0].ends_with(attendu), "{code} {regime} {id} : {e:?}");
        }
        let e = BrouillonDeDevis::selon(&avec(None, Some("nature_inconnue_du_profil")), Some(&r.saisie())).unwrap_err();
        assert!(!e.is_empty());
    }
}

#[test] // @edge — un régime à traitement imposé : aucun choix, la ligne reçoit le traitement imposé ; une
        // ligne sans traitement reste « non renseignée » ; traitements différents sur un même document ;
        // régime changé : un traitement devenu impossible n'a plus de libellé (il compte comme non renseigné)
fn edge_impose_et_changement() {
    let cat = catalogue_d_essai();
    for (code, regime) in regimes(&cat) {
        let p = cat.profil(&code).unwrap();
        let (_, offerts, impose) = traitements_du_regime(p, &regime, date());
        let r = regle_pour(p, &regime, date()).unwrap();
        let b = BrouillonDeDevis::selon(&avec(None, None), Some(&r.saisie())).unwrap();
        match &impose {
            Some(t) => {
                assert!(offerts.is_empty(), "{code} {regime} : un choix malgré le traitement imposé");
                assert_eq!(b.lignes()[0].traitement(), Some(t.id.as_str()));
            }
            None => assert_eq!(b.lignes()[0].traitement(), None, "{code} {regime}"),
        }
        if offerts.len() >= 2 {
            let mut s = avec(Some(&offerts[0].id), None);
            s.lignes.push(SaisieLigne { traitement: Some(offerts[1].id.clone()), ..s.lignes[0].clone() });
            assert!(BrouillonDeDevis::selon(&s, Some(&r.saisie())).is_ok(), "{code} : deux traitements sur un document");
        }
    }
}

#[test] // 4.5 @edge — régime changé : une ligne au traitement offert sous un régime, chiffrée sous un autre
        // régime du même profil qui ne l'offre ni ne l'impose, n'est pas calculée ; le manquant le dit
fn edge_regime_change() {
    use application::chiffrage::{chiffrer, PartieClient};
    use coeur::commun::QuantiteExacte;
    use domaine::devis::{LigneDevis, MontantDeLigne};
    use domaine::reglage::ReglageFiscal;
    let cat = catalogue_d_essai();
    let mut couples = 0;
    for (code, regime) in regimes(&cat) {
        let p = cat.profil(&code).unwrap();
        let r1 = regle_pour(p, &regime, date()).unwrap();
        for (_, autre) in regimes(&cat).into_iter().filter(|(c, x)| *c == code && *x != regime) {
            let r2 = regle_pour(p, &autre, date()).unwrap();
            let Some(t) = r1.traitements.iter().find(|t| r2.libelle(&t.id).is_none()) else { continue };
            if r2.impose.is_some() {
                continue; // un traitement imposé remplace celui de la ligne (prouvé ailleurs)
            }
            let l = LigneDevis::relue("Pose".into(), QuantiteExacte::analyser("1").unwrap(), None)
                .avec_prix(Some(MontantDeLigne::relu(100, r2.monnaie.code.clone())), None)
                .avec_traitement(Some(t.id.clone()), None);
            let b = BrouillonDeDevis::relu(None, vec![l], None, None, None);
            let ch = chiffrer(p, &ReglageFiscal::relu(code.clone(), autre.clone(), vec![]), &r2, &b, &PartieClient::default(), date());
            assert!(ch.montants.is_none(), "{code} : {} chiffré sous {autre}", t.id);
            assert!(ch.manquants[0].contains("n'est plus offert"), "{:?}", ch.manquants);
            couples += 1;
        }
    }
    assert!(couples > 0, "aucun profil d'essai ne donne un traitement devenu impossible");
}

#[test] // @security — aucune liste fermée : les traitements, les natures et les interdictions viennent du
        // profil ; un régime à interdictions est dit (l'écran avertit pour le texte libre)
fn security_tout_vient_du_profil() {
    let cat = catalogue_d_essai();
    for (code, regime) in regimes(&cat) {
        let p = cat.profil(&code).unwrap();
        let r = regle_pour(p, &regime, date()).unwrap();
        let attendu = matches!(p.resoudre("P3", "interdiction", Some(&regime), date()), Resolution::Renseignee(v) if v.contenu().champ("interdit").and_then(Brut::liste).is_some_and(|l| !l.is_empty()));
        assert_eq!(r.interdictions, attendu, "{code} {regime}");
        for n in &r.natures {
            assert!(p.ids("P9", "prelevement").into_iter().any(|id| p.emplacement("P9", "prelevement", Some(id)).iter().any(|v| v.contenu().champ("operations").and_then(Brut::liste).unwrap_or(&[]).iter().any(|o| o.texte() == Some(n)))), "{code} : nature {n}");
        }
    }
}
