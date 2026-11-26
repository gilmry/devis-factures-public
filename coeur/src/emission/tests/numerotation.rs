//! Story 2.3 — quatre classes de tests de la forme des numéros et du réglage, sur le profil d'essai
//! synthétique de S0.19 (« ZZ ») : tel quel, il ne permet aucun réglage ; augmenté de la mention
//! P8 « séries distinctes permises », il le permet. Aucune valeur d'un pays réel n'est écrite ici ;
//! les deux vrais profils sont éprouvés par l'application (`application/tests/numerotation.rs`).
use super::{d, demande, essai, profil, scellement, sceller};
use crate::emission::numerotation::*;
use crate::emission::*;

/// Le profil d'essai, augmenté de la mention P8 qui permet des séries distinctes.
fn essai_reglable() -> String {
    format!(
        "{}\n{}",
        essai(),
        r#"[[valeurs]]
parametre = "P8"
cle = "numero_unique"
valeur = { suite = "chronologique_et_continue", series_distinctes_permises = true }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]
"#
    )
}

fn paires(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(t, p)| ((*t).to_string(), (*p).to_string())).collect()
}

const JOUR: &str = "2026-11-19";

#[test] // @happy — profil sans réglage : la forme du socle se lit, une suite par type offert, sans préfixe
fn happy_lecture_sans_reglage() {
    let p = profil(&essai());
    assert!(!reglage_permis(&p, d(JOUR)));
    let f = forme(&p, d(JOUR), &ReglageNumerotation::vide());
    assert_eq!(f.iter().map(|s| s.type_document.cle()).collect::<Vec<_>>(), ["devis", "facture", "avoir"]);
    assert!(f.iter().all(|s| s.prefixe.is_none() && s.exemples == ["1", "2", "3"]));
}

#[test] // @happy — profil qui permet des séries distinctes : un préfixe par type, la forme le montre, le document le porte
fn happy_reglage_permis() {
    let p = profil(&essai_reglable());
    assert!(reglage_permis(&p, d(JOUR)));
    let r = controler_reglage(&p, d(JOUR), &paires(&[("facture", "Q2026-"), ("devis", "DEV-")])).unwrap();
    assert_eq!(r.prefixe(TypeDocument::Devis), Some("DEV-"));
    // Rangés dans l'ordre des types du socle, quel que soit l'ordre de la demande.
    assert_eq!(r.prefixes().iter().map(|(t, _)| t.cle()).collect::<Vec<_>>(), ["devis", "facture"]);
    let f = forme(&p, d(JOUR), &r);
    assert_eq!(f[1].exemples, ["Q2026-1", "Q2026-2", "Q2026-3"]);
    let mut s = scellement(JOUR, 4);
    s.prefixe = Some("Q2026-".into());
    let doc = sceller(&p, &demande(&p, "general", "plein"), &s).unwrap();
    let n = doc.numero().unwrap();
    assert_eq!((n.serie.as_str(), n.rang, n.reference()), ("facture:Q2026-", 4, "Q2026-4".to_string()));
    assert!(doc.instantane().contains(r#""numero":{"serie":"facture:Q2026-","rang":4,"prefixe":"Q2026-","reference":"Q2026-4"}"#));
}

#[test] // @negative — réglage sur un profil qui n'en permet aucun : refusé (il casserait la suite unique du type)
fn negative_reglage_non_permis() {
    let p = profil(&essai());
    assert_eq!(controler_reglage(&p, d(JOUR), &paires(&[("devis", "DEV-")])), Err(vec![RefusReglage::NonPermis]));
    // Un préfixe présenté au scellement sous ce profil : refus nommé, aucun rang consommé.
    let mut s = scellement(JOUR, 1);
    s.prefixe = Some("DEV-".into());
    assert!(matches!(sceller(&p, &demande(&p, "general", "plein"), &s), Err(RefusEmission::Profil(_))));
}

#[test] // @negative — préfixe hors de ce que le socle admet ; type non offert ; tous les refus rendus ensemble
fn negative_prefixe_et_type() {
    let p = profil(&essai_reglable());
    for mauvais in ["", "dev-", "DÉV", "DEV 1", "-DEV", "ABCDEFGHI", "DEV:1", "<b>", "DEV\n"] {
        assert_eq!(controler_reglage(&p, d(JOUR), &paires(&[("devis", mauvais)])), Err(vec![RefusReglage::Prefixe(mauvais.into())]), "« {mauvais} »");
    }
    let e = controler_reglage(&p, d(JOUR), &paires(&[("facture_acompte", "AC-"), ("inconnu", "X-"), ("devis", "dev")])).unwrap_err();
    assert_eq!(e, vec![RefusReglage::Type("facture_acompte".into()), RefusReglage::Type("inconnu".into()), RefusReglage::Prefixe("dev".into())]);
}

#[test] // @edge — préfixe changé entre deux émissions : nouvelle série à 1, l'ancienne close ; sans préfixe, la série du socle
fn edge_prefixe_change_entre_deux_emissions() {
    let p = profil(&essai_reglable());
    let date = d(JOUR);
    assert_eq!(serie_reglee(&p, TypeDocument::Facture, date, Some("A-")).unwrap(), "facture:A-");
    assert_eq!(serie_reglee(&p, TypeDocument::Facture, date, Some("B-")).unwrap(), "facture:B-");
    assert_eq!(serie_reglee(&p, TypeDocument::Facture, date, None).unwrap(), "facture");
    // Le socle sans réglage garde la série de S0.19 : l'instantané d'un document sans préfixe ne
    // change pas d'un octet (aucun champ « prefixe » ni « reference »).
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement(JOUR, 7)).unwrap();
    assert!(doc.instantane().contains(r#""numero":{"serie":"facture","rang":7}"#));
    assert_eq!(doc.numero().unwrap().reference(), "7");
}

#[test] // @edge — passage d'une année à l'autre : la série ne change pas (aucune remise à zéro, choix du socle en attendant R5)
fn edge_changement_d_annee() {
    let p = profil(&essai_reglable());
    for date in ["2026-12-31", "2027-01-01"] {
        assert_eq!(serie_reglee(&p, TypeDocument::Devis, d(date), Some("DEV-")).unwrap(), "devis:DEV-");
        assert_eq!(serie_reglee(&p, TypeDocument::Devis, d(date), None).unwrap(), "devis");
    }
}

#[test] // @edge — demande vide : la forme du socle, toujours admise (même sur un profil sans réglage)
fn edge_demande_vide() {
    for t in [essai(), essai_reglable()] {
        assert_eq!(controler_reglage(&profil(&t), d(JOUR), &[]), Ok(ReglageNumerotation::vide()));
    }
}

#[test] // @security — deux types sous le même préfixe : refusé (deux documents porteraient la même référence)
fn security_doublon_de_prefixe() {
    let p = profil(&essai_reglable());
    let e = controler_reglage(&p, d(JOUR), &paires(&[("devis", "X-"), ("facture", "X-")])).unwrap_err();
    assert_eq!(e, vec![RefusReglage::Doublon("X-".into())]);
    // Un même type deux fois : refusé, jamais le dernier qui gagne.
    let e = controler_reglage(&p, d(JOUR), &paires(&[("devis", "X-"), ("devis", "Y-")])).unwrap_err();
    assert_eq!(e, vec![RefusReglage::Type("devis".into())]);
}

#[test] // @security — aucun numéro choisi par le réglage : le rang vient du compteur, un préfixe piégé ne passe pas
fn security_aucun_numero_choisi() {
    let p = profil(&essai_reglable());
    // Un « préfixe » qui imiterait un rang ou une autre série est refusé (« 900 » + 12 se lirait
    // comme « 9001 » + 2).
    for piege in ["facture:", "1:2", "\"", "A\"B", "900", "Q2026"] {
        assert!(controler_reglage(&p, d(JOUR), &paires(&[("devis", piege)])).is_err(), "« {piege} »");
    }
    // Le rang du document est celui du scellement (compteur), jamais tiré du préfixe.
    let mut s = scellement(JOUR, 12);
    s.prefixe = Some("9-".into());
    let doc = sceller(&p, &demande(&p, "general", "plein"), &s).unwrap();
    assert_eq!(doc.numero().unwrap().rang, 12);
    assert_eq!(doc.numero().unwrap().reference(), "9-12");
}
