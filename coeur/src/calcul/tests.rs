//! S0.16 — la chaîne sur un **profil d'essai synthétique** (code « ZZ ») : elle éprouve les
//! mécanismes qu'aucun des deux vrais profils n'exerce (seuil, taux non renseigné, traitement non
//! proposé, droit sur l'encaissement à côté de la chaîne). Aucune valeur d'un pays réel ici. Les
//! vrais profils passent par la suite commune (`coeur-adaptateurs/tests/suite_commune.rs`).
use super::*;
use crate::commun::QuantiteExacte;

fn d() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

/// Valeur source d'essai, constatée, établie.
fn v(parametre: &str, cle: &str, id: Option<&str>, valeur: &str, extra: &str) -> String {
    format!(
        "[[valeurs]]\nparametre = \"{parametre}\"\ncle = \"{cle}\"\n{}valeur = {valeur}\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"etabli\"\nnature_source = \"referentiel\"\nconstatee_au = \"2026-01-01\"\n{extra}etat_adr = [\"établi\"]\n\n",
        id.map(|i| format!("id = \"{i}\"\n")).unwrap_or_default()
    )
}

fn essai() -> String {
    let mut s = String::from("[profil]\ncode = \"ZZ\"\nnom = \"Essai\"\nrevision = 1\n\n");
    s += &v("P1", "monnaie", None, "{ code = \"ZZA\", numerique = 999, decimales = 0 }", "");
    s += &v("P3", "regime", Some("r_taxe"), "{ nom = \"A\", facture_taxe = true }", "");
    s += &v("P3", "regime", Some("r_sans"), "{ nom = \"B\", facture_taxe = false }", "");
    s += &v("P3", "traitement_impose", Some("r_sans"), "{ regime = \"r_sans\", traitement = \"t_sans\" }", "");
    s += &v("P4", "traitement", Some("t1"), "{ libelle = \"un\", taux = \"10\", facture_taxe = true }", "propose = \"oui\"\n");
    s += &v("P4", "traitement", Some("t2"), "{ libelle = \"deux\", taux = \"5.5\", facture_taxe = true }", "propose = \"oui\"\n");
    s += &v("P4", "traitement", Some("t_ex"), "{ libelle = \"exo\", facture_taxe = true, exonere = true }", "propose = \"oui\"\n");
    s += &v("P4", "traitement", Some("t_sans"), "{ libelle = \"sans\", facture_taxe = false }", "propose = \"oui\"\n");
    s += &v("P4", "traitement", Some("t_np"), "{ libelle = \"np\", taux = \"1\", facture_taxe = true }", "propose = \"non\"\n");
    // traitement établi, sans taux et non exonéré : son taux est « non renseigné » (G7)
    s += &v("P4", "traitement", Some("t_nr"), "{ libelle = \"nr\", facture_taxe = true }", "propose = \"oui\"\n");
    s += &v("P9", "prelevement", Some("aj"), "{ libelle = \"ajouté\", nature = \"ajoute_au_du\", assiette = \"toutes_taxes\", taux = \"2\", declencheur = { declaration = \"d1\" } }", "etat = \"actif\"\n");
    s += &v("P9", "prelevement", Some("aj_seuil"), "{ libelle = \"seuil\", nature = \"ajoute_au_du\", assiette = \"hors_taxe\", taux = \"1\", seuil_atteint = 1000, declencheur = { declaration = \"d2\" } }", "etat = \"actif\"\n");
    s += &v("P9", "prelevement", Some("aj_op"), "{ libelle = \"opération\", nature = \"ajoute_au_du\", assiette = \"toutes_taxes\", taux = \"2\", operations = [\"op_a\"], declencheur = { declaration = \"d3\" } }", "etat = \"actif\"\n");
    s += &v("P9", "prelevement", Some("ret"), "{ libelle = \"retenue\", nature = \"retenu_par_le_client\", assiette = \"montant_de_taxe\", part = \"integrale\", condition = { qualite = \"q1\" } }", "etat = \"actif\"\n");
    s += &v("P9", "prelevement", Some("inact"), "{ libelle = \"inactif\", nature = \"ajoute_au_du\", assiette = \"hors_taxe\", taux = \"50\" }", "etat = \"declare_inactif\"\n");
    s += &v("P9", "prelevement", Some("enc"), "{ libelle = \"encaissement\", nature = \"droit_sur_encaissement\", assiette = \"toutes_taxes\", taux = \"50\" }", "etat = \"actif\"\n");
    // Exclusion et dispense déclarables pour un document (S4V1-E22) ; « aj_seuil » n'en a pas.
    s += &v("P9", "exclusions", Some("aj"), "{ texte = \"exclusion d'essai\" }", "");
    s += &v("P9", "exclusions", Some("aj_op"), "{ texte = \"exclusion d'essai\" }", "");
    s += &v("P9", "dispense", Some("ret"), "{ texte = \"dispense d'essai\" }", "");
    s += "[[valeurs]]\nparametre = \"P9\"\ncle = \"dispense\"\nid = \"aj\"\nvaleur = { texte = \"conditions inconnues\" }\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"non_renseigne\"\nnature_source = \"referentiel\"\nconstatee_au = \"2026-01-01\"\netat_adr = [\"non renseigné\"]\n\n";
    s += &v("P14", "fuseau", None, "{ nom = \"Zone/Essai\" }", "");
    s
}

fn profil() -> Profil {
    Profil::depuis_texte(&essai()).unwrap()
}

fn ligne(p: &Profil, prix: i64, qte: &str, traitement: &str) -> LigneSaisie {
    LigneSaisie {
        prix_unitaire: Montant::nouveau(prix, p.monnaie(d()).unwrap()).unwrap(),
        quantite: QuantiteExacte::analyser(qte).unwrap(),
        remise: None,
        traitement: traitement.into(),
        operation: None,
    }
}

fn parties(regime: &str) -> Parties {
    Parties { regime: regime.into(), ..Default::default() }
}

fn u(m: Option<&Montant>) -> Option<i64> {
    m.map(Montant::unites_mineures)
}

#[test] // @happy — les neuf étapes sur un cas simple ; arrondi entièrement au défaut du socle, tracé
fn happy_neuf_etapes() {
    let p = profil();
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 1000, "3", "t1"), ligne(&p, 101, "1", "t2")], d()).unwrap();
    assert_eq!(c.nets().iter().map(Montant::unites_mineures).collect::<Vec<_>>(), [3000, 101]);
    assert_eq!(c.total_hors_taxe().unites_mineures(), 3101);
    assert_eq!(c.taxes().iter().map(|t| u(t.taxe.as_ref())).collect::<Vec<_>>(), [Some(300), Some(6)]); // 101 × 5,5 % = 5,555 → 6
    assert_eq!(u(c.total_toutes_taxes()), Some(3407));
    assert_eq!(u(c.total_du()), Some(3407));
    assert_eq!(c.net_a_payer(), None);
    assert_eq!(c.arrondi_especes().unites_mineures(), 0);
    assert!(c.arrondi().iter().all(|e| e.provenance == Provenance::DefautDuSocle));
    assert!(c.non_calcule().is_empty());
}

#[test] // @happy — prélèvement ajouté au dû et retenue du client : net à payer, champ distinct
fn happy_prelevement_et_retenue() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d1".into()];
    pa.qualites_client = vec!["q1".into()];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert_eq!(u(c.total_toutes_taxes()), Some(1100));
    assert_eq!(c.ajoutes_au_du().len(), 1);
    assert_eq!(c.ajoutes_au_du()[0].montant.unites_mineures(), 22); // 1 100 × 2 %
    assert_eq!(u(c.total_du()), Some(1122));
    assert_eq!(c.retenues()[0].montant.unites_mineures(), 100); // toute la taxe
    assert_eq!(u(c.net_a_payer()), Some(1022));
}

#[test] // @negative — deux monnaies dans un même calcul : refus
fn negative_deux_monnaies() {
    let p = profil();
    let autre = Monnaie::depuis_profil("ZZB", 0).unwrap();
    let mut l = ligne(&p, 10, "1", "t1");
    l.prix_unitaire = Montant::nouveau(10, autre).unwrap();
    assert!(matches!(calculer(&p, &parties("r_taxe"), &[l], d()), Err(ErreurCalcul::Commun(ErreurCommun::MonnaiesDifferentes { .. }))));
}

#[test] // @negative — traitement inconnu, non proposé, ou refusé par le régime ; remise excessive
fn negative_refus_du_profil() {
    let p = profil();
    for (regime, t) in [("r_taxe", "inconnu"), ("r_taxe", "t_np"), ("r_sans", "t1"), ("inconnu", "t1")] {
        assert!(matches!(calculer(&p, &parties(regime), &[ligne(&p, 10, "1", t)], d()), Err(ErreurCalcul::Refus(_))), "{regime} {t}");
    }
    let mut l = ligne(&p, 10, "1", "t1");
    l.remise = Some(Montant::nouveau(11, p.monnaie(d()).unwrap()).unwrap());
    assert!(calculer(&p, &parties("r_taxe"), &[l], d()).is_err());
}

#[test] // @negative — G7 : un taux non renseigné n'est pas calculé, ni ce qui en dépend
fn negative_valeur_non_renseignee_non_calculee() {
    let p = profil();
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 100, "1", "t_nr")], d()).unwrap();
    assert_eq!(c.taxes()[0].taxe, None);
    assert_eq!(c.total_toutes_taxes(), None);
    assert_eq!(c.total_du(), None);
    assert!(c.non_calcule().iter().any(|m| m.contains("t_nr")));
}

#[test] // @negative — G7 jusqu'au bout : un prélèvement dû mais non calculable laisse le total dû non calculé
fn negative_prelevement_non_calculable_total_du_non_calcule() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d3".into()];
    pa.qualites_client = vec!["q1".into()];
    // opération non déclarée sur la ligne : l'assiette du prélèvement n'est pas établie
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert_eq!(u(c.total_toutes_taxes()), Some(1100));
    assert_eq!(c.total_du(), None, "le total dû ne se calcule pas sans le prélèvement dû");
    assert_eq!(c.net_a_payer(), None);
    assert!(c.non_calcule().iter().any(|m| m.contains("aj_op")));
    // opération déclarée et visée : calculé
    let mut l = ligne(&p, 1000, "1", "t1");
    l.operation = Some("op_a".into());
    let c = calculer(&p, &pa, &[l], d()).unwrap();
    assert_eq!(u(c.total_du()), Some(1122));
}

#[test] // @edge — une retenue nulle (aucune taxe facturée) n'est pas une retenue : net à payer absent
fn edge_retenue_nulle_absente() {
    let p = profil();
    let mut pa = parties("r_sans");
    pa.qualites_client = vec!["q1".into()];
    let c = calculer(&p, &pa, &[ligne(&p, 500, "2", "t_sans")], d()).unwrap();
    assert!(c.retenues().is_empty());
    assert_eq!(c.net_a_payer(), None, "absent, pas égal au total dû");
    let mut pa = parties("r_taxe");
    pa.qualites_client = vec!["q1".into()];
    let c = calculer(&p, &pa, &[ligne(&p, 500, "2", "t_ex")], d()).unwrap();
    assert_eq!(c.net_a_payer(), None);
}

#[test] // @edge — inactif : aucun effet ; droit sur l'encaissement : hors de la chaîne
fn edge_inactif_et_droit_sur_l_encaissement() {
    let p = profil();
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert!(c.ajoutes_au_du().is_empty() && c.retenues().is_empty());
    assert_eq!(u(c.total_du()), u(c.total_toutes_taxes()));
    assert_eq!(c.net_a_payer(), None, "absent, pas égal au total dû");
}

#[test] // @edge — régime sans taxe : aucun champ de taxe ; exonéré : taxe à zéro
fn edge_regime_sans_taxe_et_exonere() {
    let p = profil();
    let c = calculer(&p, &parties("r_sans"), &[ligne(&p, 500, "2", "t_sans")], d()).unwrap();
    assert!(c.taxes().is_empty());
    assert_eq!(u(c.total_toutes_taxes()), Some(1000));
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 500, "2", "t_ex")], d()).unwrap();
    assert_eq!(u(c.taxes()[0].taxe.as_ref()), Some(0));
    assert_eq!(c.taxes()[0].taux, None);
}

#[test] // @edge — seuil atteint exactement : appliqué ; une unité en dessous : non
fn edge_seuil_atteint_exactement() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d2".into()];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert_eq!(c.ajoutes_au_du()[0].montant.unites_mineures(), 10);
    let c = calculer(&p, &pa, &[ligne(&p, 999, "1", "t1")], d()).unwrap();
    assert!(c.ajoutes_au_du().is_empty());
}

#[test] // @edge — demie pile : au plus proche, la demie s'éloigne de zéro (défaut du socle nommé)
fn edge_demie_pile() {
    let p = profil();
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 5, "1", "t1")], d()).unwrap(); // 5 × 10 % = 0,5
    assert_eq!(u(c.taxes()[0].taxe.as_ref()), Some(1));
    let mode = c.arrondi().iter().find(|e| e.element == "mode").unwrap();
    assert_eq!((mode.valeur.as_str(), mode.provenance), (DEFAUT_MODE, Provenance::DefautDuSocle));
    // net de ligne : 3 × 0,5 = 1,5 → 2 (un seul arrondi, sur le net)
    let c = calculer(&p, &parties("r_taxe"), &[ligne(&p, 3, "0.5", "t1")], d()).unwrap();
    assert_eq!(c.nets()[0].unites_mineures(), 2);
}

/// Générateur déterministe (xorshift), pour les propriétés.
struct Gen(u64);
impl Gen {
    fn n(&mut self, max: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % max
    }
}

#[test] // @edge — propriétés : un seul arrondi par étape ; le résultat ne dépend pas de l'ordre des lignes
fn edge_proprietes() {
    let p = profil();
    let mut g = Gen(0x9E37_79B9_7F4A_7C15);
    for _ in 0..300 {
        let n = 1 + g.n(8) as usize;
        let mut lignes: Vec<LigneSaisie> = (0..n)
            .map(|_| {
                let t = if g.n(2) == 0 { "t1" } else { "t2" };
                let q = format!("{}.{:03}", 1 + g.n(50), g.n(1000));
                ligne(&p, 1 + g.n(100_000) as i64, &q, t)
            })
            .collect();
        let a = calculer(&p, &parties("r_taxe"), &lignes, d()).unwrap();
        // chaque taxe = un seul arrondi de base × taux (pas la somme d'arrondis de ligne)
        for t in a.taxes() {
            let attendu = t.base.multiplier_taux(t.taux.as_ref().unwrap(), ModeArrondi::AuPlusProcheDemieLoinDeZero).unwrap();
            assert_eq!(t.taxe.as_ref(), Some(&attendu));
        }
        lignes.reverse();
        let b = calculer(&p, &parties("r_taxe"), &lignes, d()).unwrap();
        assert_eq!(a.total_hors_taxe(), b.total_hors_taxe());
        assert_eq!(a.total_toutes_taxes(), b.total_toutes_taxes());
        assert_eq!(a.total_du(), b.total_du());
    }
}

#[test] // @edge — borne technique des montants : refus nommé, jamais de débordement
fn edge_borne_technique() {
    let p = profil();
    let l = ligne(&p, crate::commun::MONTANT_MAX, "2", "t1");
    assert!(matches!(calculer(&p, &parties("r_taxe"), &[l], d()), Err(ErreurCalcul::Commun(ErreurCommun::MontantHorsBornes))));
}

#[test] // @security — le résultat ne se fabrique pas hors de la chaîne : aucun total n'entre de l'extérieur
fn security_aucun_total_venu_de_l_exterieur() {
    // `LigneSaisie` ne porte que prix, quantité, remise, traitement et opération ; `Calcul` n'a
    // que des champs privés et n'a d'autre constructeur que `calculer`. Contrôle relu par
    // harness/tests/s0-16.sh ; ici, la chaîne recalcule tout depuis les lignes.
    let p = profil();
    let l = ligne(&p, 7, "3", "t1");
    let a = calculer(&p, &parties("r_taxe"), std::slice::from_ref(&l), d()).unwrap();
    let b = calculer(&p, &parties("r_taxe"), &[l], d()).unwrap();
    assert_eq!(a, b);
}

fn exclusion(prelevement: &str, sorte: SorteExclusion) -> ExclusionDeclaree {
    ExclusionDeclaree { prelevement: prelevement.into(), sorte }
}

#[test] // @happy — S4V1-E22 : une exclusion déclarée retire le prélèvement visé du calcul
fn happy_exclusion_declaree_retire_le_prelevement() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d1".into()];
    pa.exclusions = vec![exclusion("aj", SorteExclusion::Exclusion)];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert!(c.ajoutes_au_du().is_empty());
    assert_eq!(u(c.total_du()), Some(1100));
    assert!(c.non_calcule().is_empty(), "{:?}", c.non_calcule());
}

#[test] // @happy — une dispense déclarée retire de même la retenue visée : plus de net à payer distinct
fn happy_dispense_declaree_retire_la_retenue() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.qualites_client = vec!["q1".into()];
    pa.exclusions = vec![exclusion("ret", SorteExclusion::Dispense)];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert!(c.retenues().is_empty());
    assert_eq!(c.net_a_payer(), None);
    assert_eq!(u(c.total_du()), Some(1100));
}

#[test] // @negative — exclusion que le profil n'offre pas (aucune, autre sorte, non renseignée) : refus nommé
fn negative_exclusion_que_le_profil_n_offre_pas() {
    let p = profil();
    for e in [
        exclusion("aj_seuil", SorteExclusion::Exclusion),
        exclusion("ret", SorteExclusion::Exclusion),
        exclusion("aj", SorteExclusion::Dispense),
        exclusion("inconnu", SorteExclusion::Exclusion),
    ] {
        let mut pa = parties("r_taxe");
        pa.declarations_emetteur = vec!["d1".into(), "d2".into()];
        pa.exclusions = vec![e.clone()];
        match calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()) {
            Err(ErreurCalcul::Refus(m)) => assert!(m.contains(&e.prelevement) && m.contains("P9"), "{m}"),
            autre => panic!("{e:?} : {autre:?}"),
        }
    }
}

#[test] // @edge — exclu avant l'assiette : un document qui mêle des opérations ne rend plus le total dû non calculé
fn edge_exclusion_avant_l_assiette() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d3".into()];
    pa.exclusions = vec![exclusion("aj_op", SorteExclusion::Exclusion)];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert_eq!(u(c.total_du()), Some(1100));
    assert!(c.non_calcule().is_empty(), "{:?}", c.non_calcule());
}

#[test] // @edge — exclusion d'un prélèvement dont la condition n'est pas remplie : sans effet
fn edge_exclusion_sans_condition_remplie() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.exclusions = vec![exclusion("aj", SorteExclusion::Exclusion)];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert_eq!(u(c.total_du()), Some(1100));
}

#[test] // @security — une exclusion ne retire que le prélèvement qu'elle vise
fn security_exclusion_limitee_au_prelevement_vise() {
    let p = profil();
    let mut pa = parties("r_taxe");
    pa.declarations_emetteur = vec!["d1".into()];
    pa.qualites_client = vec!["q1".into()];
    pa.exclusions = vec![exclusion("aj", SorteExclusion::Exclusion)];
    let c = calculer(&p, &pa, &[ligne(&p, 1000, "1", "t1")], d()).unwrap();
    assert!(c.ajoutes_au_du().is_empty());
    assert_eq!(c.retenues().len(), 1);
    assert_eq!(u(c.net_a_payer()), Some(1000));
}

#[test] // @edge — les clés de la sorte : celle de l'écran et celle du profil
fn edge_cles_de_la_sorte() {
    for s in [SorteExclusion::Exclusion, SorteExclusion::Dispense] {
        assert_eq!(SorteExclusion::depuis_cle(s.cle()), Some(s));
    }
    assert_eq!(SorteExclusion::Exclusion.cle_du_profil(), "exclusions");
    assert_eq!(SorteExclusion::Dispense.cle_du_profil(), "dispense");
    assert_eq!(SorteExclusion::depuis_cle("autre"), None);
}
