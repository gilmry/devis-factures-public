//! S0.20 — **un cas `@security` par interdiction de chaque profil** (G8 ; ADR-016, point 8), produit
//! depuis le profil : ajouter une interdiction à un profil ajoute son cas ; une interdiction pour
//! laquelle aucun contenu d'essai ne sait être fabriqué fait **échouer** la suite (jamais un saut
//! muet). Joué sur le catalogue livré et sur la fixture. Aucun littéral de pays ici.
use coeur::commun::DateCalendaire;
use coeur::emission::{controler_interdictions, interdictions_du_regime, interdictions_touchees, Contenu, LigneDeTaxe, RefusEmission, TexteEcrit};
use coeur::profil::{Brut, Profil, Resolution};
use coeur_adaptateurs::catalogue::PROFILS_LIVRES;

fn profils() -> Vec<Profil> {
    let mut v: Vec<Profil> = PROFILS_LIVRES.iter().map(|(_, t)| Profil::depuis_texte(t).unwrap()).collect();
    v.push(Profil::depuis_texte(include_str!("../../profils/fixtures/fr.toml")).unwrap());
    v
}

/// Un contenu d'essai qui touche l'interdiction `code`, et elle seule si possible, tiré du profil
/// (le libellé d'un traitement de taxe du profil pour la mention).
fn contenu_qui_touche(p: &Profil, code: &str, jour: DateCalendaire) -> Option<Contenu> {
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some())?.to_string();
    let libelle = match p.resoudre("P4", "traitement", Some(&traitement), jour) {
        Resolution::Renseignee(v) => v.contenu().champ("libelle").and_then(Brut::texte)?.to_string(),
        Resolution::NonRenseignee(_) => return None,
    };
    let taux = p.taux(&traitement, jour).map(|t| t.to_string());
    Some(match code {
        "ligne_de_taxe" => Contenu { taxes: vec![LigneDeTaxe { traitement, taux: None, montant: None }], textes: vec![] },
        "taux_de_taxe" => Contenu { taxes: vec![LigneDeTaxe { traitement, taux, montant: None }], textes: vec![] },
        "montant_de_taxe" => Contenu { taxes: vec![LigneDeTaxe { traitement, taux: None, montant: Some(1) }], textes: vec![] },
        "mention_de_la_taxe" => Contenu { taxes: vec![], textes: vec![TexteEcrit { texte: libelle, provenance: None }] },
        _ => return None,
    })
}

#[test] // @security — chaque interdiction de chaque profil a son cas, et il est refusé en la nommant
fn security_un_cas_par_interdiction_de_chaque_profil() {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let mut cas = 0;
    let mut manques = Vec::new();
    for p in profils() {
        for regime in p.ids("P3", "regime") {
            for code in interdictions_du_regime(&p, regime, jour).unwrap() {
                cas += 1;
                let Some(c) = contenu_qui_touche(&p, &code, jour) else {
                    manques.push(format!("profil {}, régime {regime} : aucun cas pour l'interdiction « {code} »", p.code()));
                    continue;
                };
                if !interdictions_touchees(&p, regime, jour, &c).unwrap().contains(&code) {
                    manques.push(format!("profil {}, régime {regime} : le cas de « {code} » ne la touche pas", p.code()));
                }
                match controler_interdictions(&p, regime, jour, &c) {
                    Err(RefusEmission::Interdiction { regime: r, .. }) if r == regime => {}
                    autre => manques.push(format!("profil {}, régime {regime}, « {code} » : {autre:?}", p.code())),
                }
            }
        }
    }
    assert!(manques.is_empty(), "{}", manques.join("\n"));
    assert!(cas >= 4, "au moins les interdictions du profil livré ({cas})");
}

#[test] // @happy — sur chaque profil, un document sans rien d'interdit passe le contrôle, pour chaque régime
fn happy_rien_d_interdit_sur_chaque_regime() {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    for p in profils() {
        for regime in p.ids("P3", "regime") {
            assert_eq!(controler_interdictions(&p, regime, jour, &Contenu::default()), Ok(()), "profil {} régime {regime}", p.code());
        }
    }
}

#[test] // @edge — la fixture : liste vide, rien de refusé, même un contenu qui porte des taxes
fn edge_fixture_liste_vide() {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let p = profils().pop().unwrap();
    for regime in p.ids("P3", "regime") {
        assert!(interdictions_du_regime(&p, regime, jour).unwrap().is_empty());
        let c = contenu_qui_touche(&p, "taux_de_taxe", jour).unwrap();
        assert_eq!(controler_interdictions(&p, regime, jour, &c), Ok(()));
    }
}
