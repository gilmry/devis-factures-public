//! Story 6.10 — quatre classes de tests de la règle « avertissement vu », sur le profil d'essai
//! synthétique de S0.19 (« ZZ », dispositif « requis, non raccordé », avertissement d'essai). Le
//! cœur est appelé **directement** (`crate::emission::sceller`, sans l'aide des autres tests, qui
//! montrent l'avertissement). Les deux vrais profils : `coeur-adaptateurs/tests/emission.rs`.
use super::{d, demande, essai, profil, scellement};
use crate::emission::*;

const TEXTE: &str = "Avertissement d'essai : rien de plus que ce document.";

fn vu(texte: &str) -> Complements {
    Complements { avertissement_vu: Some(texte.into()), ..Default::default() }
}

/// Le profil d'essai dont l'obligation n'est en vigueur qu'à partir de `du` (une catégorie).
fn essai_date(du: &str) -> String {
    format!(
        "{}\n{}",
        essai(),
        format_args!(
            r#"[[valeurs]]
parametre = "P12"
cle = "obligation"
id = "categorie_a"
valeur = {{ categorie = "catégorie d'essai" }}
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "norme"
en_vigueur_du = "{du}"
etat_adr = ["essai"]
"#
        )
    )
}

#[test] // @happy — l'avertissement du profil, vu mot pour mot : la facture et l'avoir s'émettent, sous
        // chaque régime, et l'instantané garde le texte vu et sa provenance
fn happy_avertissement_vu_puis_emis() {
    let p = profil(&essai());
    let exige = avertissement_d_emission(&p, TypeDocument::Facture, d("2026-11-19")).unwrap().unwrap();
    assert_eq!((exige.texte.as_str(), exige.provenance.as_deref()), (TEXTE, Some(PROVENANCE_AVERTISSEMENT)));
    for type_document in [TypeDocument::Facture, TypeDocument::Avoir] {
        let mut dm = demande(&p, "general", "plein");
        dm.type_document = type_document;
        let doc = sceller_complete(&p, &dm, &vu(TEXTE), &scellement("2026-11-19", 1)).unwrap();
        assert!(doc.instantane().contains(&format!(r#""avertissement_vu":{{"texte":"{TEXTE}","provenance":"P12 avertissement_emission"}}"#)), "{}", doc.instantane());
    }
    // Tous les régimes : la règle ne lit pas le régime (le service ne dit jamais qu'il n'est pas concerné).
    let petit = demande(&p, "petit", "sans");
    assert!(matches!(sceller(&p, &petit, &scellement("2026-11-19", 1)), Err(RefusEmission::AvertissementNonVu(_))));
    assert_eq!(etat_raccordement(&p, d("2026-11-19")), Some(EtatRaccordement::RequisNonRaccorde));
}

#[test] // @negative — émission par appel direct, sans avertissement : refusée, nommée, rien n'est émis ;
        // un devis : aucun avertissement, ni exigé ni accepté
fn negative_appel_direct_et_devis() {
    let p = profil(&essai());
    let e = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap_err();
    assert_eq!(e, RefusEmission::AvertissementNonVu("facture".into()));
    assert!(e.to_string().contains("avertissement"), "{e}");
    let mut devis = demande(&p, "general", "plein");
    devis.type_document = TypeDocument::Devis;
    assert_eq!(avertissement_d_emission(&p, TypeDocument::Devis, d("2026-11-19")).unwrap(), None);
    let doc = sceller(&p, &devis, &scellement("2026-11-19", 1)).unwrap();
    assert!(!doc.instantane().contains("avertissement"), "un devis ne porte ni avertissement ni mention");
    assert!(matches!(sceller_complete(&p, &devis, &vu(TEXTE), &scellement("2026-11-19", 1)), Err(RefusEmission::Incomplet(_))));
}

#[test] // @edge — obligation datée : avant sa date, rien n'est exigé (état lu « sans objet ») ; après,
        // exigé. Révision du texte : le document émis garde le texte vu ; l'ancien ne vaut plus
fn edge_date_d_obligation_et_revision() {
    let p = profil(&essai_date("2027-09-01"));
    assert_eq!(etat_raccordement(&p, d("2027-08-31")), Some(EtatRaccordement::SansObjet));
    assert_eq!(avertissement_d_emission(&p, TypeDocument::Facture, d("2027-08-31")).unwrap(), None);
    let avant = sceller(&p, &demande(&p, "general", "plein"), &scellement("2027-08-31", 1)).unwrap();
    assert!(!avant.instantane().contains("avertissement_vu"));
    assert!(avertissement_d_emission(&p, TypeDocument::Facture, d("2027-09-01")).unwrap().is_some());
    assert!(sceller(&p, &demande(&p, "general", "plein"), &scellement("2027-09-01", 1)).is_err());

    let ancien = profil(&essai());
    let emis = sceller_complete(&ancien, &demande(&ancien, "general", "plein"), &vu(TEXTE), &scellement("2026-11-19", 1)).unwrap();
    let revise = profil(&essai().replace(TEXTE, "Avertissement d'essai, révisé."));
    assert_eq!(
        sceller_complete(&revise, &demande(&revise, "general", "plein"), &vu(TEXTE), &scellement("2026-11-19", 1)).unwrap_err(),
        RefusEmission::AvertissementNonVu("facture".into()),
        "l'ancien texte ne vaut plus : à remontrer"
    );
    assert!(emis.instantane().contains(TEXTE), "le document émis garde le texte vu");
    assert!(sceller_complete(&revise, &demande(&revise, "general", "plein"), &vu("Avertissement d'essai, révisé."), &scellement("2026-11-19", 1)).is_ok());
}

#[test] // @security — un texte fabriqué n'est pas l'avertissement ; requis sans texte (ou texte vide) :
        // refus nommé, aucun texte de repli ; état inconnu du socle : refus (échoue fermé) ; raccordé :
        // aucun avertissement de non-raccordement
fn security_jamais_sans_le_texte_du_profil() {
    let p = profil(&essai());
    for fabrique in ["", "ok", "Avertissement d'essai", &format!("{TEXTE} ")] {
        assert_eq!(
            sceller_complete(&p, &demande(&p, "general", "plein"), &vu(fabrique), &scellement("2026-11-19", 1)).unwrap_err(),
            RefusEmission::AvertissementNonVu("facture".into()),
            "{fabrique:?}"
        );
    }
    let sans_texte = profil(&essai().replace(&format!("valeur = {{ texte = \"{TEXTE}\" }}"), "valeur = { texte = \"  \" }"));
    let e = avertissement_d_emission(&sans_texte, TypeDocument::Facture, d("2026-11-19")).unwrap_err();
    assert!(matches!(&e, RefusEmission::Profil(m) if m.contains("P12")), "{e}");
    assert!(matches!(sceller(&sans_texte, &demande(&sans_texte, "general", "plein"), &scellement("2026-11-19", 1)), Err(RefusEmission::Profil(_))));
    let inconnu = profil(&essai().replace("etat = \"requis_non_raccorde\"", "etat = \"peut_etre\""));
    assert!(matches!(avertissement_d_emission(&inconnu, TypeDocument::Avoir, d("2026-11-19")), Err(RefusEmission::Profil(_))));
    let raccorde = profil(&essai().replace("etat = \"requis_non_raccorde\"", "etat = \"raccorde\""));
    assert_eq!(avertissement_d_emission(&raccorde, TypeDocument::Facture, d("2026-11-19")).unwrap(), None);
}
