//! S0.11 — quatre classes de tests des briques communes (backlog, Sprint 0).
//! Les tests par propriétés sont écrits à la main, sur un générateur déterministe : le cœur
//! n'a aucune dépendance, pas même de test (contrôle D1 et verrou, S0.4).
use super::*;

/// Générateur pseudo-aléatoire déterministe (xorshift64*), pour les tests par propriétés.
struct Gen(u64);
impl Gen {
    fn new(graine: u64) -> Self { Self(graine | 1) }
    fn u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn entre(&mut self, min: i64, max: i64) -> i64 {
        let etendue = (max as i128 - min as i128 + 1) as u128;
        (min as i128 + (self.u64() as u128 % etendue) as i128) as i64
    }
}

/// Monnaies d'essai : seules les tests et le chargement d'un profil en construisent
/// (ADR-016, point 4). Codes fictifs : aucune monnaie réelle n'est écrite ici.
fn monnaie_d_essai(decimales: u8) -> Monnaie {
    Monnaie::depuis_profil("ZZA", decimales).unwrap()
}
fn montant(unites: i64, m: &Monnaie) -> Montant { Montant::nouveau(unites, m.clone()).unwrap() }
fn taux(t: &str) -> Taux { Taux::depuis_profil(t).unwrap() }
fn qte(t: &str) -> QuantiteExacte { QuantiteExacte::analyser(t).unwrap() }

// ---------------------------------------------------------------- @happy

#[test] // @happy
fn happy_identifiant_construit_et_relu() {
    let id = Identifiant::analyser("3F2504E0-4F89-11D3-9A0C-0305E82C3301").unwrap();
    assert_eq!(id.as_str(), "3f2504e0-4f89-11d3-9a0c-0305e82c3301");
    assert_eq!(Identifiant::analyser(id.as_str()).unwrap(), id);
}

#[test] // @happy
fn happy_date_et_horodatage_construits_et_relus() {
    let d = DateCalendaire::analyser("2028-02-29").unwrap();
    assert_eq!((d.annee(), d.mois(), d.jour()), (2028, 2, 29));
    assert_eq!(d.to_string(), "2028-02-29");
    assert!(DateCalendaire::analyser("2026-01-01").unwrap() < DateCalendaire::analyser("2026-11-19").unwrap());
    let h = Horodatage::analyser("2026-11-19T02:11:11+01:00").unwrap();
    assert_eq!(h.as_str(), "2026-11-19T02:11:11+01:00");
    assert_eq!(h.date(), DateCalendaire::analyser("2026-11-19").unwrap());
    assert!(Horodatage::analyser("2026-11-19T01:11:11.123456Z").is_ok());
}

#[test] // @happy
fn happy_texte_borne_construit_et_relu() {
    let regle = RegleTexte { max: 100, obligatoire: true, une_ligne: true };
    let t = TexteBorne::construire("nom", "  Atelier Moussa  ", regle).unwrap();
    assert_eq!(t.as_str(), "Atelier Moussa");
    let notes = RegleTexte { max: 2000, obligatoire: false, une_ligne: false };
    assert_eq!(TexteBorne::construire("notes", "", notes).unwrap().as_str(), "");
    assert_eq!(TexteBorne::construire("notes", "a\nb", notes).unwrap().as_str(), "a\nb");
}

#[test] // @happy
fn happy_quantite_rendue_chiffre_pour_chiffre() {
    assert_eq!(qte("12,5").to_string(), "12.5");
    assert_eq!(qte("3.250").to_string(), "3.250");
    assert_eq!(qte("7").to_string(), "7");
    assert_eq!(qte("0,000001").to_string(), "0.000001");
    let q = qte("1.75");
    assert_eq!((q.mantisse(), q.echelle()), (175, 2));
}

#[test] // @happy
fn happy_montant_a_zero_et_a_deux_decimales() {
    let sans = monnaie_d_essai(0);
    let deux = monnaie_d_essai(2);
    assert_eq!(sans.decimales(), 0);
    assert_eq!(deux.decimales(), 2);
    assert_eq!(sans.code(), "ZZA");
    let a = montant(41_500, &sans);
    let b = montant(64, &sans);
    assert_eq!(a.ajouter(&b).unwrap().unites_mineures(), 41_564);
    assert_eq!(montant(1234, &deux).soustraire(&montant(1, &deux)).unwrap().unites_mineures(), 1233);
    assert_eq!(Montant::zero(deux.clone()).unites_mineures(), 0);
    assert_eq!(montant(1234, &deux).monnaie(), &deux);
}

#[test] // @happy
fn happy_multiplication_un_seul_arrondi() {
    let sans = monnaie_d_essai(0);
    let proche = ModeArrondi::AuPlusProcheDemieLoinDeZero;
    // 41 564 × 19 % = 7 897,16 : un seul arrondi, à la fin.
    assert_eq!(montant(41_564, &sans).multiplier_taux(&taux("19"), proche).unwrap().unites_mineures(), 7_897);
    // 1 234 × 5,5 % = 67,87 → 68 ; troncature → 67.
    assert_eq!(montant(1_234, &sans).multiplier_taux(&taux("5,5"), proche).unwrap().unites_mineures(), 68);
    assert_eq!(montant(1_234, &sans).multiplier_taux(&taux("5,5"), ModeArrondi::Troncature).unwrap().unites_mineures(), 67);
    // 333 × 1,005 = 334,665 → 335 : l'intermédiaire est exact.
    assert_eq!(montant(333, &sans).multiplier_quantite(&qte("1.005"), proche).unwrap().unites_mineures(), 335);
    // Taux à quatre décimales (5,3637 %).
    assert_eq!(montant(1_000_000, &sans).multiplier_taux(&taux("5.3637"), proche).unwrap().unites_mineures(), 53_637);
    let t = taux("2,1");
    assert_eq!((t.mantisse(), t.echelle()), (21, 1));
    assert_eq!(t.to_string(), "2.1");
}

// ---------------------------------------------------------------- @negative

#[test] // @negative
fn negative_identifiant_mal_forme() {
    for mauvais in ["", "3f2504e0", "3f2504e0-4f89-11d3-9a0c-0305e82c330", "3f2504e0-4f89-11d3-9a0c-0305e82c33011",
                    "3f2504e04f8911d39a0c0305e82c3301", "3f2504e0-4f89-11d3-9a0c-0305e82c330g", "3f2504e0_4f89_11d3_9a0c_0305e82c3301"] {
        assert_eq!(Identifiant::analyser(mauvais), Err(ErreurCommun::IdentifiantMalForme), "{mauvais}");
    }
}

#[test] // @negative
fn negative_date_impossible() {
    for mauvaise in ["2026-02-29", "2026-13-01", "2026-00-10", "2026-04-31", "2100-02-29", "26-01-01", "2026-1-01", "2026/01/01", "", "0000-01-01"] {
        assert_eq!(DateCalendaire::analyser(mauvaise), Err(ErreurCommun::DateImpossible), "{mauvaise}");
    }
    for mauvais in ["2026-11-19", "2026-11-19T25:00:00Z", "2026-11-19T10:60:00Z", "2026-11-19T10:00:00", "2026-02-30T10:00:00Z", "2026-11-19T10:00:00+1:00"] {
        assert_eq!(Horodatage::analyser(mauvais), Err(ErreurCommun::HorodatageMalForme), "{mauvais}");
    }
}

#[test] // @negative
fn negative_quantite_refusee() {
    assert_eq!(QuantiteExacte::analyser("abc"), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser(""), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser("1e3"), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser("1.2.3"), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser("1,"), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser(",5"), Err(ErreurCommun::QuantiteMalFormee));
    assert_eq!(QuantiteExacte::analyser("0"), Err(ErreurCommun::QuantiteNulle));
    assert_eq!(QuantiteExacte::analyser("0,000"), Err(ErreurCommun::QuantiteNulle));
    assert_eq!(QuantiteExacte::analyser("-2"), Err(ErreurCommun::QuantiteNegative));
    assert_eq!(QuantiteExacte::analyser("-0,5"), Err(ErreurCommun::QuantiteNegative));
}

#[test] // @negative
fn negative_addition_de_deux_monnaies() {
    let a = montant(10, &monnaie_d_essai(0));
    let b = montant(10, &Monnaie::depuis_profil("ZZB", 0).unwrap());
    let refus = a.ajouter(&b).unwrap_err();
    assert_eq!(refus, ErreurCommun::MonnaiesDifferentes { gauche: "ZZA".into(), droite: "ZZB".into() });
    assert!(a.soustraire(&b).is_err());
    // même code, autre nombre de décimales : ce n'est pas la même monnaie.
    assert!(a.ajouter(&montant(10, &monnaie_d_essai(2))).is_err());
    assert!(Montant::somme(&monnaie_d_essai(0), &[a.clone(), b]).is_err());
}

#[test] // @negative
fn negative_taux_et_monnaie_mal_formes() {
    assert_eq!(Taux::depuis_profil("1.1234567"), Err(ErreurCommun::TauxHorsEchelle));
    for mauvais in ["", "abc", "-5", "5,", "1e2", "19 %", "1000"] {
        assert!(Taux::depuis_profil(mauvais).is_err(), "{mauvais}");
    }
    for mauvaise in ["", "zza", "ZZ", "ZZAA", "Z1A"] {
        assert_eq!(Monnaie::depuis_profil(mauvaise, 0), Err(ErreurCommun::MonnaieMalFormee), "{mauvaise}");
    }
    assert_eq!(Monnaie::depuis_profil("ZZA", 5), Err(ErreurCommun::MonnaieMalFormee));
}

#[test] // @negative
fn negative_texte_obligatoire_trop_long_ou_sur_deux_lignes() {
    let regle = RegleTexte { max: 5, obligatoire: true, une_ligne: true };
    assert_eq!(TexteBorne::construire("nom", "", regle), Err(ErreurCommun::TexteObligatoire { champ: "nom" }));
    assert_eq!(TexteBorne::construire("nom", "abcdef", regle), Err(ErreurCommun::TexteTropLong { champ: "nom", max: 5 }));
    assert_eq!(TexteBorne::construire("nom", "a\nb", regle), Err(ErreurCommun::TexteSurPlusieursLignes { champ: "nom" }));
    assert_eq!(TexteBorne::construire("nom", "a\rb", regle), Err(ErreurCommun::TexteSurPlusieursLignes { champ: "nom" }));
    assert_eq!(ErreurCommun::TexteTropLong { champ: "nom", max: 5 }.code(), "texte_trop_long");
}

// ---------------------------------------------------------------- @edge (propriétés et bornes)

#[test] // @edge
fn edge_proprietes_textes_bornes() {
    let regle = RegleTexte { max: 40, obligatoire: false, une_ligne: true };
    let alphabet: Vec<char> = "aéèçàôŒœ ÿ Ünicode-'’«»0123456789".chars().collect();
    let mut g = Gen::new(11);
    for _ in 0..2_000 {
        let n = g.entre(0, 45) as usize;
        let s: String = (0..n).map(|_| alphabet[g.entre(0, alphabet.len() as i64 - 1) as usize]).collect();
        if let Ok(t) = TexteBorne::construire("champ", &s, regle) {
            // toute valeur acceptée se relit à l'identique
            assert_eq!(TexteBorne::construire("champ", t.as_str(), regle).unwrap(), t);
            assert!(t.as_str().chars().count() <= 40);
        } else {
            assert!(s.trim().chars().count() > 40);
        }
    }
    // espaces seuls : vide (obligatoire → refus) ; accents comptés en caractères, pas en octets.
    let obligatoire = RegleTexte { max: 3, obligatoire: true, une_ligne: true };
    assert_eq!(TexteBorne::construire("nom", "   \t ", obligatoire), Err(ErreurCommun::TexteObligatoire { champ: "nom" }));
    assert!(TexteBorne::construire("nom", "éèà", obligatoire).is_ok());
    assert!(TexteBorne::construire("nom", "éèàç", obligatoire).is_err());
}

#[test] // @edge
fn edge_proprietes_quantites() {
    let mut g = Gen::new(7);
    for _ in 0..5_000 {
        let entier = g.entre(0, 999_999_999);
        let echelle = g.entre(0, 6) as usize;
        let frac = if echelle == 0 { String::new() } else { format!(".{:0w$}", g.entre(0, 10i64.pow(echelle as u32) - 1), w = echelle) };
        let texte = format!("{entier}{frac}");
        match QuantiteExacte::analyser(&texte) {
            Ok(q) => {
                assert_eq!(q.to_string(), texte, "relue à l'identique");
                assert_eq!(QuantiteExacte::analyser(&q.to_string()).unwrap(), q);
            }
            Err(e) => assert_eq!(e, ErreurCommun::QuantiteNulle, "{texte}"),
        }
    }
    // bornes techniques : 9 chiffres avant la virgule, 6 après.
    assert!(QuantiteExacte::analyser("999999999.999999").is_ok());
    assert_eq!(QuantiteExacte::analyser("1000000000"), Err(ErreurCommun::QuantiteHorsBornes));
    assert_eq!(QuantiteExacte::analyser("1.0000001"), Err(ErreurCommun::QuantiteHorsBornes));
    assert!(QuantiteExacte::analyser("0.000001").is_ok());
}

#[test] // @edge
fn edge_proprietes_montants_somme_independante_de_l_ordre() {
    let m = monnaie_d_essai(2);
    let mut g = Gen::new(42);
    for _ in 0..500 {
        let n = g.entre(0, 12) as usize;
        let mut v: Vec<Montant> = (0..n).map(|_| montant(g.entre(-MONTANT_MAX, MONTANT_MAX), &m)).collect();
        let a = Montant::somme(&m, &v);
        v.reverse();
        let b = Montant::somme(&m, &v);
        let k = if n > 0 { g.entre(0, n as i64 - 1) as usize } else { 0 };
        v.rotate_left(k);
        let c = Montant::somme(&m, &v);
        assert_eq!(a, b);
        assert_eq!(a, c);
        // toute valeur acceptée se relit à l'identique
        for x in &v { assert_eq!(&Montant::nouveau(x.unites_mineures(), m.clone()).unwrap(), x); }
    }
}

#[test] // @edge
fn edge_bornes_techniques_des_montants() {
    let m = monnaie_d_essai(0);
    assert_eq!(MONTANT_MAX, 999_999_999_999_999);
    assert!(Montant::nouveau(MONTANT_MAX, m.clone()).is_ok());
    assert!(Montant::nouveau(-MONTANT_MAX, m.clone()).is_ok());
    assert_eq!(Montant::nouveau(MONTANT_MAX + 1, m.clone()), Err(ErreurCommun::MontantHorsBornes));
    assert_eq!(montant(MONTANT_MAX, &m).ajouter(&montant(1, &m)), Err(ErreurCommun::MontantHorsBornes));
    assert_eq!(montant(-MONTANT_MAX, &m).soustraire(&montant(1, &m)), Err(ErreurCommun::MontantHorsBornes));
    // une somme dont un ordre partiel dépasse, mais pas le total : acceptée (intermédiaire large).
    let v = [montant(MONTANT_MAX, &m), montant(1, &m), montant(-1, &m)];
    assert_eq!(Montant::somme(&m, &v).unwrap().unites_mineures(), MONTANT_MAX);
}

#[test] // @edge
fn edge_arrondi_sur_la_demie_et_sur_les_negatifs() {
    let m = monnaie_d_essai(0);
    let proche = ModeArrondi::AuPlusProcheDemieLoinDeZero;
    let tronque = ModeArrondi::Troncature;
    // 25 × 50 % = 12,5 → 13 ; -25 × 50 % = -12,5 → -13 (la demie s'éloigne de zéro).
    assert_eq!(montant(25, &m).multiplier_taux(&taux("50"), proche).unwrap().unites_mineures(), 13);
    assert_eq!(montant(-25, &m).multiplier_taux(&taux("50"), proche).unwrap().unites_mineures(), -13);
    assert_eq!(montant(-25, &m).multiplier_taux(&taux("50"), tronque).unwrap().unites_mineures(), -12);
    assert_eq!(montant(-24, &m).multiplier_taux(&taux("50"), proche).unwrap().unites_mineures(), -12);
    assert_eq!(montant(-26, &m).multiplier_quantite(&qte("0.49"), proche).unwrap().unites_mineures(), -13);
    // 0 × n = 0 ; une quantité minuscule donne 0, sans erreur.
    assert_eq!(montant(1, &m).multiplier_quantite(&qte("0.000001"), proche).unwrap().unites_mineures(), 0);
}

#[test] // @edge
fn edge_proprietes_multiplication_un_seul_arrondi() {
    // Le résultat arrondi est à moins d'une demi-unité du produit exact (au plus proche),
    // et à moins d'une unité, vers zéro (troncature) : un seul arrondi, jamais deux.
    let m = monnaie_d_essai(0);
    let mut g = Gen::new(2026);
    for _ in 0..5_000 {
        let u = g.entre(-1_000_000_000, 1_000_000_000);
        let ech = g.entre(0, 6) as usize;
        let entier = g.entre(0, 999);
        let texte = if ech == 0 { format!("{entier}") } else {
            format!("{entier}.{:0w$}", g.entre(0, 10i64.pow(ech as u32) - 1), w = ech)
        };
        let t = Taux::depuis_profil(&texte).unwrap();
        let denom = 100i128 * 10i128.pow(t.echelle() as u32);
        let exact_num = u as i128 * t.mantisse() as i128;
        let r = montant(u, &m).multiplier_taux(&t, ModeArrondi::AuPlusProcheDemieLoinDeZero).unwrap().unites_mineures() as i128;
        assert!((2 * (r * denom - exact_num)).abs() <= denom, "au plus proche : {u} × {t}");
        let r = montant(u, &m).multiplier_taux(&t, ModeArrondi::Troncature).unwrap().unites_mineures() as i128;
        assert!((r * denom - exact_num).abs() < denom && (r * denom).abs() <= exact_num.abs(), "troncature : {u} × {t}");
    }
}

// ---------------------------------------------------------------- @security

#[test] // @security
fn security_valeur_demesuree_refusee_sans_depassement() {
    let m = monnaie_d_essai(0);
    assert_eq!(Montant::nouveau(i64::MAX, m.clone()), Err(ErreurCommun::MontantHorsBornes));
    assert_eq!(Montant::nouveau(i64::MIN, m.clone()), Err(ErreurCommun::MontantHorsBornes));
    let gros = montant(MONTANT_MAX, &m);
    assert_eq!(gros.multiplier_quantite(&qte("999999999.999999"), ModeArrondi::Troncature), Err(ErreurCommun::MontantHorsBornes));
    assert_eq!(gros.multiplier_taux(&taux("999.999999"), ModeArrondi::Troncature), Err(ErreurCommun::MontantHorsBornes));
    assert_eq!(QuantiteExacte::analyser(&"9".repeat(400)), Err(ErreurCommun::QuantiteHorsBornes));
    assert_eq!(QuantiteExacte::analyser(&format!("1.{}", "0".repeat(400))), Err(ErreurCommun::QuantiteHorsBornes));
    assert!(Taux::depuis_profil(&"9".repeat(400)).is_err());
    let v: Vec<Montant> = (0..10_000).map(|_| gros.clone()).collect();
    assert_eq!(Montant::somme(&m, &v), Err(ErreurCommun::MontantHorsBornes));
}

#[test] // @security
fn security_texte_garde_tel_quel_sans_interpretation() {
    let regle = RegleTexte { max: 100, obligatoire: true, une_ligne: true };
    let charge = "<script>alert(1)</script>'; DROP TABLE x;--";
    assert_eq!(TexteBorne::construire("nom", charge, regle).unwrap().as_str(), charge);
}

#[test] // @security
fn security_nombre_de_decimales_lu_jamais_suppose() {
    // Le même entier d'unités mineures n'a de sens qu'avec sa monnaie : aucune décimale par défaut.
    let a = montant(100, &monnaie_d_essai(0));
    let b = montant(100, &monnaie_d_essai(2));
    assert_ne!(a, b);
    assert_eq!(a.monnaie().decimales(), 0);
    assert_eq!(b.monnaie().decimales(), 2);
}
