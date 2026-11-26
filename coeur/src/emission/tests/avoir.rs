//! Story 6.5 (et 6.4, 6.12) — quatre classes de tests de l'avoir, sur le profil d'essai synthétique
//! de S0.19 (« ZZ ») complété d'une valeur P13 d'essai. Aucune valeur d'un pays réel n'est écrite
//! ici ; les deux vrais profils : `coeur-adaptateurs/tests/avoir.rs`.
use super::{d, demande, essai, id, profil, scellement, vu};
use crate::calcul::calculer;
use crate::commun::QuantiteExacte;
use crate::emission::*;

const P13_EXIGEANT: &str = r#"
[[valeurs]]
parametre = "P13"
cle = "avoir"
valeur = { motif_obligatoire = true, plafond = "total_et_par_traitement_et_par_prelevement" }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "norme"
constatee_au = "2026-01-01"
etat_adr = ["essai"]
"#;

const P13_SANS: &str = r#"
[[valeurs]]
parametre = "P13"
cle = "pieces"
valeur = { motif = "aucun", plafond = "aucun" }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]
"#;

fn q(t: &str) -> QuantiteExacte {
    QuantiteExacte::analyser(t).unwrap()
}

fn exigeant() -> Profil {
    profil(&format!("{}{P13_EXIGEANT}", essai()))
}

/// Une facture d'essai de trois lignes taxées au même traitement, prix 5 × 1 chacune (l'arrondi de
/// la taxe, une fois par document, ne s'additionne pas d'un avoir à l'autre), émise le 2026-11-19.
fn facture(p: &Profil, prix: &[(i64, &str)]) -> FactureOrigine {
    let mut dm = demande(p, "general", "plein");
    let modele = dm.lignes[0].clone();
    dm.lignes = prix
        .iter()
        .enumerate()
        .map(|(i, (pu, qt))| {
            let mut l = modele.clone();
            l.designation = format!("Ligne {}", i + 1);
            l.saisie.prix_unitaire = Montant::nouveau(*pu, l.saisie.prix_unitaire.monnaie().clone()).unwrap();
            l.saisie.quantite = q(qt);
            l
        })
        .collect();
    let saisies: Vec<_> = dm.lignes.iter().map(|l| l.saisie.clone()).collect();
    let calcul = calculer(p, &dm.parties, &saisies, d("2026-11-19")).unwrap();
    FactureOrigine {
        id: id(0x20),
        reference: "7".into(),
        type_document: TypeDocument::Facture,
        emise_le: d("2026-11-19"),
        parties: dm.parties.clone(),
        emetteur: dm.emetteur.clone(),
        client: dm.client.clone(),
        lignes: dm
            .lignes
            .iter()
            .map(|l| LigneOrigine {
                designation: l.designation.clone(),
                prix_unitaire: l.saisie.prix_unitaire.unites_mineures(),
                quantite: l.saisie.quantite,
                unite: None,
                remise: l.saisie.remise.as_ref().map(|m| m.unites_mineures()),
                traitement: l.saisie.traitement.clone(),
                operation: None,
            })
            .collect(),
        montants: MontantsScelles::de(&calcul),
    }
}

fn demande_avoir(o: &FactureOrigine, anterieurs: &[AvoirAnterieur], lignes: &[(usize, &str)], motif: Option<&str>) -> DemandeAvoir {
    DemandeAvoir {
        origine: o.clone(),
        anterieurs: anterieurs.to_vec(),
        motif: motif.map(str::to_string),
        lignes: lignes.iter().map(|(l, qt)| LigneCreditee { ligne: *l, quantite: q(qt) }).collect(),
        logo: None,
    }
}

/// Scelle l'avoir après avoir montré l'avertissement du profil (6.10), comme le service.
fn avoir(p: &Profil, dm: &DemandeAvoir, rang: u64) -> Result<DocumentEmis, RefusEmission> {
    let s = scellement("2026-11-20", rang);
    let texte = avertissement_d_emission(p, TypeDocument::Avoir, s.date.date).unwrap().map(|t| t.texte);
    sceller_avoir(p, dm, texte, &s)
}

fn anterieur(dm: &DemandeAvoir, doc: &DocumentEmis) -> AvoirAnterieur {
    AvoirAnterieur { lignes: dm.lignes.clone(), montants: doc.montants().clone() }
}

#[test] // @happy — avoir partiel : lignes et prix de la facture, calcul à sa date, motif et origine
        // gardés dans l'instantané, type « avoir », rattaché à la facture
fn happy_avoir_partiel() {
    let p = exigeant();
    let o = facture(&p, &[(1000, "3"), (500, "2")]);
    let dm = demande_avoir(&o, &[], &[(0, "1")], Some("Erreur de quantité"));
    let doc = avoir(&p, &dm, 1).unwrap();
    assert_eq!(doc.type_document(), TypeDocument::Avoir);
    assert_eq!(doc.document_origine(), Some(&o.id));
    assert_eq!(doc.total_du(), Some(1100));
    let i = doc.instantane();
    for attendu in [
        r#""type":"avoir""#,
        r#""document_origine":"00000000-0000-4000-8000-000000000020""#,
        r#""avoir":{"origine":{"id":"00000000-0000-4000-8000-000000000020","type":"facture","reference":"7","emise_le":"2026-11-19"},"motif":"Erreur de quantité","lignes_origine":[0],"solde":false,"plafond":"total_et_par_traitement_et_par_prelevement","calcule_au":"2026-11-19"}"#,
        r#""designation":"Ligne 1""#,
    ] {
        assert!(i.contains(attendu), "{attendu} absent de {i}");
    }
    assert!(i.contains(r#""avertissement_vu""#), "l'avertissement de 6.10 vaut pour l'avoir");
}

#[test] // @happy — avoirs successifs jusqu'à couvrir la facture : le dernier se scelle par
        // différence, la somme des avoirs est exactement la facture (total, taxe par traitement)
fn happy_avoirs_successifs_jusqu_au_solde() {
    let p = exigeant();
    let o = facture(&p, &[(5, "1"), (5, "1"), (5, "1")]);
    let mut anterieurs = Vec::new();
    for (rang, ligne) in [(1, 0), (2, 1)] {
        let dm = demande_avoir(&o, &anterieurs, &[(ligne, "1")], Some("Retour"));
        let doc = avoir(&p, &dm, rang).unwrap();
        assert!(doc.instantane().contains(r#""solde":false"#));
        anterieurs.push(anterieur(&dm, &doc));
    }
    assert_eq!(reste_a_crediter(&o, &anterieurs), vec![LigneCreditee { ligne: 2, quantite: q("1") }]);
    let dm = demande_avoir(&o, &anterieurs, &[(2, "1")], Some("Retour"));
    let dernier = avoir(&p, &dm, 3).unwrap();
    assert!(dernier.instantane().contains(r#""solde":true"#));
    anterieurs.push(anterieur(&dm, &dernier));
    let somme = |f: fn(&MontantsScelles) -> i64| anterieurs.iter().map(|a| f(&a.montants)).sum::<i64>();
    assert_eq!(somme(|m| m.total_du.unwrap()), o.montants.total_du.unwrap());
    assert_eq!(somme(|m| m.total_hors_taxe), o.montants.total_hors_taxe);
    assert_eq!(somme(|m| m.taxes[0].taxe.unwrap()), o.montants.taxes[0].taxe.unwrap());
    assert!(couverte(&o.montants, &anterieurs.iter().map(|a| a.montants.clone()).collect::<Vec<_>>()));
    assert!(reste_a_crediter(&o, &anterieurs).is_empty());
}

#[test] // @happy — annuler après un avoir partiel (6.4) : l'avoir du reste, découpage impair
fn happy_annuler_apres_un_avoir_partiel() {
    let p = exigeant();
    let o = facture(&p, &[(333, "3"), (7, "1")]);
    let dm = demande_avoir(&o, &[], &[(0, "1.5")], Some("Geste"));
    let premier = avoir(&p, &dm, 1).unwrap();
    let anterieurs = vec![anterieur(&dm, &premier)];
    let reste = reste_a_crediter(&o, &anterieurs);
    assert_eq!(reste, vec![LigneCreditee { ligne: 0, quantite: q("1.5") }, LigneCreditee { ligne: 1, quantite: q("1") }]);
    let annulation = DemandeAvoir { lignes: reste, ..demande_avoir(&o, &anterieurs, &[], Some("Annulation")) };
    let doc = avoir(&p, &annulation, 2).unwrap();
    assert_eq!(premier.total_du().unwrap() + doc.total_du().unwrap(), o.montants.total_du.unwrap());
    assert_eq!(premier.montants().nets[0] + doc.montants().nets[0], o.montants.nets[0]);
}

#[test] // @negative — motif exigé par le profil, ligne inconnue, aucune ligne, quantité au-delà de
        // la facture (cumulée) : refusés, nommés ; un avoir sur un avoir : refusé
fn negative_refus_nommes() {
    let p = exigeant();
    let o = facture(&p, &[(1000, "3")]);
    let code = |r: Result<DocumentEmis, RefusEmission>| match r {
        Err(RefusEmission::Avoir { code, .. }) => code,
        autre => panic!("{autre:?}"),
    };
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[(0, "1")], None), 1)), "motif_exige");
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[(0, "1")], Some("   ")), 1)), "motif_exige");
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[(3, "1")], Some("m")), 1)), "contenu");
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[], Some("m")), 1)), "contenu");
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[(0, "3.000001")], Some("m")), 1)), "contenu");
    assert_eq!(code(avoir(&p, &demande_avoir(&o, &[], &[(0, "1"), (0, "1")], Some("m")), 1)), "contenu");
    let dm = demande_avoir(&o, &[], &[(0, "2")], Some("m"));
    let premier = avoir(&p, &dm, 1).unwrap();
    let e = avoir(&p, &demande_avoir(&o, &[anterieur(&dm, &premier)], &[(0, "1.5")], Some("m")), 2).unwrap_err();
    assert!(e.to_string().contains("quantité facturée"), "{e}");
    let mut sur_avoir = o.clone();
    sur_avoir.type_document = TypeDocument::Avoir;
    assert_eq!(code(avoir(&p, &demande_avoir(&sur_avoir, &[], &[(0, "1")], Some("m")), 1)), "origine");
}

#[test] // @negative — plafond (6.12) : un cumul qui dépasserait la facture au total, ou sur la taxe
        // d'un traitement, est refusé et nommé ; plafond « aucun » : seul le contenu borne
fn negative_plafond() {
    let p = exigeant();
    let o = facture(&p, &[(1000, "3")]);
    // Des avoirs « déjà émis » dont les montants dépassent (forgés : une facture relue autrement).
    let mut gonfle = o.montants.clone();
    gonfle.nets = vec![0];
    gonfle.total_hors_taxe = 0;
    gonfle.total_du = Some(o.montants.total_du.unwrap());
    gonfle.taxes[0].base = 0;
    gonfle.taxes[0].taxe = Some(0);
    let deja = AvoirAnterieur { lignes: vec![], montants: gonfle.clone() };
    let e = avoir(&p, &demande_avoir(&o, &[deja.clone()], &[(0, "1")], Some("m")), 2).unwrap_err();
    assert!(matches!(&e, RefusEmission::Avoir { code, detail } if code == "plafond" && detail.contains("total dû")), "{e}");
    let mut taxe = gonfle.clone();
    taxe.total_du = Some(0);
    taxe.taxes[0].taxe = o.montants.taxes[0].taxe;
    let e = avoir(&p, &demande_avoir(&o, &[AvoirAnterieur { lignes: vec![], montants: taxe.clone() }], &[(0, "1")], Some("m")), 2).unwrap_err();
    assert!(matches!(&e, RefusEmission::Avoir { code, detail } if code == "plafond" && detail.contains("taxe du traitement")), "{e}");
    // Plafond au total seulement : la taxe n'est pas contrôlée par traitement.
    let total = profil(&format!("{}{}", essai(), P13_EXIGEANT.replace("total_et_par_traitement_et_par_prelevement", "total")));
    assert!(avoir(&total, &demande_avoir(&o, &[AvoirAnterieur { lignes: vec![], montants: taxe }], &[(0, "1")], Some("m")), 2).is_ok());
    let sans = profil(&format!("{}{P13_SANS}", essai()));
    assert!(avoir(&sans, &demande_avoir(&o, &[deja], &[(0, "1")], None), 2).is_ok(), "plafond aucun, motif facultatif");
}

#[test] // @edge — règle du profil : P13 `avoir`, puis `pieces` sans identifiant, puis le socle ; une
        // ligne remisée se crédite en entier ; le calcul suit la date de la facture
fn edge_regle_et_ligne_remisee() {
    assert_eq!(regle_avoir(&exigeant(), d("2026-11-20")).unwrap(), RegleAvoir { motif_obligatoire: true, plafond: Plafond::TotalTraitementPrelevement, provenance: ProvenanceRegle::Avoir });
    let sans = profil(&format!("{}{P13_SANS}", essai()));
    assert_eq!(regle_avoir(&sans, d("2026-11-20")).unwrap(), RegleAvoir { motif_obligatoire: false, plafond: Plafond::Aucun, provenance: ProvenanceRegle::Pieces });
    assert_eq!(regle_avoir(&profil(&essai()), d("2026-11-20")).unwrap(), RegleAvoir { motif_obligatoire: false, plafond: Plafond::Total, provenance: ProvenanceRegle::DefautDuSocle });
    let p = exigeant();
    let mut o = facture(&p, &[(1000, "3")]);
    o.lignes[0].remise = Some(100);
    o.montants = {
        let mut dm = demande(&p, "general", "plein");
        dm.lignes[0].saisie.remise = Some(Montant::nouveau(100, dm.lignes[0].saisie.prix_unitaire.monnaie().clone()).unwrap());
        let s: Vec<_> = dm.lignes.iter().map(|l| l.saisie.clone()).collect();
        MontantsScelles::de(&calculer(&p, &dm.parties, &s, d("2026-11-19")).unwrap())
    };
    assert!(matches!(avoir(&p, &demande_avoir(&o, &[], &[(0, "1")], Some("m")), 1), Err(RefusEmission::Avoir { ref code, .. }) if code == "contenu"));
    let entier = avoir(&p, &demande_avoir(&o, &[], &[(0, "3")], Some("m")), 1).unwrap();
    assert_eq!(entier.total_du(), o.montants.total_du, "la ligne remisée entière, par différence");
    assert!(entier.instantane().contains(r#""calcule_au":"2026-11-19""#));
}

#[test] // @security — l'écran ne choisit ni prix, ni traitement, ni client : ils viennent de la
        // facture ; un avoir rattaché ne passe pas par le scellement ordinaire ; une forme du
        // profil inconnue du socle est un refus (on échoue fermé)
fn security_rien_ne_vient_de_l_ecran() {
    let p = exigeant();
    let o = facture(&p, &[(1000, "3")]);
    let doc = avoir(&p, &demande_avoir(&o, &[], &[(0, "1")], Some("m")), 1).unwrap();
    assert!(doc.instantane().contains(r#""prix_unitaire":1000"#));
    assert_eq!(doc.client(), o.client.as_ref().map(|c| &c.id));
    let mut dm = demande(&p, "general", "plein");
    dm.type_document = TypeDocument::Avoir;
    dm.document_origine = Some(o.id.clone());
    let s = scellement("2026-11-20", 1);
    let e = sceller_complete(&p, &dm, &Complements { avertissement_vu: vu(&p, &dm, &s), ..Default::default() }, &s).unwrap_err();
    assert!(matches!(e, RefusEmission::Avoir { ref code, .. } if code == "origine"));
    let inconnu = profil(&format!("{}{}", essai(), P13_EXIGEANT.replace("total_et_par_traitement_et_par_prelevement", "peut_etre")));
    assert!(matches!(regle_avoir(&inconnu, d("2026-11-20")), Err(RefusEmission::Profil(_))));
    assert!(matches!(avoir(&inconnu, &demande_avoir(&o, &[], &[(0, "1")], Some("m")), 1), Err(RefusEmission::Profil(_))));
}
