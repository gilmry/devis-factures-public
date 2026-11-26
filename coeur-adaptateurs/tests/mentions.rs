//! S3V2-E19, S4V1-E7 — **les mentions d'un document par régime**, sur le catalogue livré et sur la
//! fixture, sans une ligne changée : un régime qui ne facture pas la taxe ne reçoit aucune mention
//! que le profil réserve à d'autres régimes, et une telle mention, écrite quand même, est refusée
//! avant de sceller. Tout est lu du profil ; aucun littéral de pays ici.
use coeur::commun::DateCalendaire;
use coeur::emission::{controler_interdictions, mentions_du_document, Contenu, RefusEmission, TypeDocument};
use coeur::profil::{Brut, Profil, Resolution};
use coeur_adaptateurs::catalogue::PROFILS_LIVRES;

fn profils() -> Vec<Profil> {
    let mut v: Vec<Profil> = PROFILS_LIVRES.iter().map(|(_, t)| Profil::depuis_texte(t).unwrap()).collect();
    v.push(Profil::depuis_texte(include_str!("../../profils/fixtures/fr.toml")).unwrap());
    v
}

fn jour() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

/// Les régimes du profil, avec ce qu'il dit de la taxe (`facture_taxe`).
fn regimes(p: &Profil) -> Vec<(String, bool)> {
    p.ids("P3", "regime")
        .into_iter()
        .filter_map(|r| match p.resoudre("P3", "regime", Some(r), jour()) {
            Resolution::Renseignee(v) => v.contenu().champ("facture_taxe").and_then(Brut::booleen).map(|f| (r.to_string(), f)),
            Resolution::NonRenseignee(_) => None,
        })
        .collect()
}

fn types() -> Vec<TypeDocument> {
    ["devis", "facture", "facture_acompte", "avoir"].into_iter().filter_map(TypeDocument::lire).collect()
}

#[test] // @happy — sur chaque profil : ce qu'un régime sans taxe reçoit, un régime qui la facture le reçoit aussi
fn happy_sans_taxe_inclus_dans_avec_taxe() {
    for p in profils() {
        let rs = regimes(&p);
        for t in types() {
            for (sans, _) in rs.iter().filter(|(_, f)| !f) {
                for (avec, _) in rs.iter().filter(|(_, f)| *f) {
                    let m_avec = mentions_du_document(&p, t, avec, jour());
                    for m in mentions_du_document(&p, t, sans, jour()) {
                        assert!(m_avec.contains(&m), "profil {}, {t:?} : « {} » au régime {sans}, pas au régime {avec}", p.code(), m.texte);
                    }
                }
            }
        }
    }
}

#[test] // @edge — le profil livré réserve des mentions de la facture aux régimes qui facturent la taxe
fn edge_le_profil_livre_reserve_des_mentions() {
    let p = Profil::depuis_texte(PROFILS_LIVRES[0].1).unwrap();
    let rs = regimes(&p);
    let facture = TypeDocument::lire("facture").unwrap();
    let (sans, _) = rs.iter().find(|(_, f)| !f).expect("un régime sans taxe");
    for (avec, _) in rs.iter().filter(|(_, f)| *f) {
        assert!(
            mentions_du_document(&p, facture, sans, jour()).len() < mentions_du_document(&p, facture, avec, jour()).len(),
            "régime {sans} contre {avec}"
        );
    }
}

#[test] // @security — chaque mention réservée à d'autres régimes, écrite quand même, est refusée et nommée
fn security_mention_hors_regime_refusee_sur_chaque_profil() {
    let mut cas = 0;
    for p in profils() {
        let rs = regimes(&p);
        for t in types() {
            for (r, _) in &rs {
                let siennes = mentions_du_document(&p, t, r, jour());
                for (autre, _) in rs.iter().filter(|(a, _)| a != r) {
                    for m in mentions_du_document(&p, t, autre, jour()).into_iter().filter(|m| !siennes.contains(m)) {
                        cas += 1;
                        let c = Contenu { taxes: vec![], textes: vec![m.clone()] };
                        match controler_interdictions(&p, r, jour(), &c) {
                            Err(RefusEmission::Interdiction { code, regime, .. }) if code == "mention_hors_regime" && regime == *r => {}
                            autre => panic!("profil {}, {t:?}, régime {r}, « {} » : {autre:?}", p.code(), m.texte),
                        }
                    }
                }
                // Ses propres mentions passent le contrôle des mentions.
                let c = Contenu { taxes: vec![], textes: siennes };
                assert!(!matches!(controler_interdictions(&p, r, jour(), &c), Err(RefusEmission::Interdiction { ref code, .. }) if code == "mention_hors_regime"));
            }
        }
    }
    assert!(cas >= 1, "au moins une mention réservée sur le catalogue livré");
}
