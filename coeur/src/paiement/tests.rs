//! Story 6.6 — les moyens de paiement du profil, sur un **profil d'essai synthétique** (code « ZZ ») :
//! aucune valeur d'un pays réel n'est écrite ici.
use super::*;

fn d(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

const ENTETE: &str = "[profil]\ncode = \"ZZ\"\nnom = \"Pays d'essai\"\nrevision = 1\n\n[[valeurs]]\nparametre = \"P1\"\ncle = \"monnaie\"\nvaleur = { code = \"ZZA\", numerique = 999, decimales = 2 }\norigine = \"produit\"\ndecide_par = \"essai\"\netat_adr = [\"essai\"]\n";

fn profil(moyens: &str) -> Profil {
    Profil::depuis_texte(&format!("{ENTETE}{moyens}")).unwrap()
}

const DEUX: &str = "\n[[valeurs]]\nparametre = \"P10\"\ncle = \"moyens_de_paiement\"\nvaleur = { liste = [{ cle = \"jeton\", libelle = \"Jeton\" }, { cle = \"coquillage\", libelle = \"Coquillage\" }] }\norigine = \"produit\"\ndecide_par = \"essai\"\netat_adr = [\"essai\"]\n";

#[test] // @happy — la liste du profil, dans son ordre, chaque moyen trouvé par sa clé
fn liste_du_profil() {
    let p = profil(DEUX);
    let m = moyens_de_paiement(&p, d("2026-11-20"));
    assert_eq!(m.iter().map(|m| (m.cle.as_str(), m.libelle.as_str())).collect::<Vec<_>>(), [("jeton", "Jeton"), ("coquillage", "Coquillage")]);
    for x in &m {
        assert_eq!(moyen(&p, d("2026-11-20"), &x.cle).as_ref(), Some(x));
    }
}

#[test] // @negative — un moyen hors de la liste n'existe pas
fn moyen_hors_du_profil() {
    assert_eq!(moyen(&profil(DEUX), d("2026-11-20"), "troc"), None);
}

#[test] // @edge — profil sans moyen : aucun (G7) ; liste datée : vide avant son début
fn sans_liste_ou_avant_le_debut() {
    assert!(moyens_de_paiement(&profil(""), d("2026-11-20")).is_empty());
    let date = "\n[[valeurs]]\nparametre = \"P10\"\ncle = \"moyens_de_paiement\"\nvaleur = { liste = [{ cle = \"jeton\", libelle = \"Jeton\" }] }\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"etabli\"\nnature_source = \"norme\"\nen_vigueur_du = \"2027-01-01\"\netat_adr = [\"essai\"]\n";
    let p = profil(date);
    assert!(moyens_de_paiement(&p, d("2026-12-31")).is_empty());
    assert_eq!(moyens_de_paiement(&p, d("2027-01-01")).len(), 1);
}

#[test] // @security — une entrée incomplète, une clé mal formée ou répétée : profil refusé au chargement
fn liste_mal_formee_refusee() {
    for liste in [
        "[{ cle = \"jeton\" }]",
        "[{ libelle = \"Sans clé\" }]",
        "[{ cle = \"Jeton\", libelle = \"Jeton\" }]",
        "[{ cle = \"jeton\", libelle = \"A\" }, { cle = \"jeton\", libelle = \"B\" }]",
    ] {
        let texte = format!("{ENTETE}\n[[valeurs]]\nparametre = \"P10\"\ncle = \"moyens_de_paiement\"\nvaleur = {{ liste = {liste} }}\norigine = \"produit\"\ndecide_par = \"essai\"\netat_adr = [\"essai\"]\n");
        let e = Profil::depuis_texte(&texte).unwrap_err();
        assert!(e.to_string().contains("moyens de paiement"), "{liste} : {e}");
    }
}

// --- Story 6.13 : le droit sur l'encaissement ----------------------------------------------------

/// Valeur source d'essai, établie.
fn v(parametre: &str, cle: &str, id: &str, valeur: &str, extra: &str) -> String {
    format!("\n[[valeurs]]\nparametre = \"{parametre}\"\ncle = \"{cle}\"\nid = \"{id}\"\nvaleur = {valeur}\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"etabli\"\nnature_source = \"referentiel\"\n{extra}etat_adr = [\"établi\"]\n")
}

/// Un profil d'essai à deux décimales : un droit actif sur le moyen « jeton » (5 unités, une fois par
/// facture, dispense sous 100 unités, règle d'attente écrite), un droit inactif sur « coquillage »,
/// un droit dont la condition ne nomme aucun moyen.
fn avec_droits() -> Profil {
    let mut s = String::from(DEUX);
    s += &v("P9", "prelevement", "dr", "{ libelle = \"Droit d'essai\", nature = \"droit_sur_encaissement\", montant_fixe = 5, par = \"facture\", condition = { moyen_de_paiement = \"jeton\" }, dispense_facture_ttc_inferieure_a = 100 }", "constatee_au = \"2026-01-01\"\netat = \"actif\"\n");
    s += &v("P9", "plusieurs_paiements", "dr", "{ texte = \"un seul droit par facture\" }", "constatee_au = \"2026-01-01\"\n");
    s += &v("P9", "prelevement", "dr_inactif", "{ libelle = \"Inactif\", nature = \"droit_sur_encaissement\", montant_fixe = 5, condition = { moyen_de_paiement = \"coquillage\" } }", "constatee_au = \"2026-01-01\"\netat = \"declare_inactif\"\n");
    s += &v("P9", "prelevement", "dr_muet", "{ libelle = \"Muet\", nature = \"droit_sur_encaissement\", montant_fixe = 5 }", "constatee_au = \"2026-01-01\"\netat = \"actif\"\n");
    profil(&s)
}

fn paiement<'a>(moyen: &'a str, ttc: Option<i64>, deja: &'a [String]) -> PaiementPourDroit<'a> {
    PaiementPourDroit { date: d("2026-11-20"), moyen, montant: 1000, decimales: 2, total_toutes_taxes: ttc, deja_nes: deja }
}

#[test] // @happy 6.13 — le moyen qui déclenche : le droit du profil, en unités mineures, ses valeurs gardées ; un autre moyen : aucun
fn droit_ne_d_un_moyen() {
    let p = avec_droits();
    let n = droits_sur_encaissement(&p, &paiement("jeton", Some(20_000), &[]));
    assert_eq!(n.len(), 1);
    assert_eq!((n[0].id.as_str(), n[0].libelle.as_str(), n[0].montant), ("dr", "Droit d'essai", 500));
    assert_eq!(n[0].regle_attente.as_deref(), Some("un seul droit par facture"));
    assert!(n[0].valeurs.contains("\"prelevement\"") && n[0].valeurs.contains("\"plusieurs_paiements\""), "{}", n[0].valeurs);
    assert!(droits_sur_encaissement(&p, &paiement("coquillage", Some(20_000), &[])).is_empty(), "inactif : aucun effet");
}

#[test] // @edge 6.13 — juste au seuil : le droit naît ; juste sous le seuil : dispensé ; total inconnu : aucun (G7)
fn droit_au_seuil() {
    let p = avec_droits();
    assert_eq!(droits_sur_encaissement(&p, &paiement("jeton", Some(10_000), &[])).len(), 1);
    assert!(droits_sur_encaissement(&p, &paiement("jeton", Some(9_999), &[])).is_empty());
    assert!(droits_sur_encaissement(&p, &paiement("jeton", None, &[])).is_empty());
}

#[test] // @edge 6.13 — un droit « par facture » déjà né ne renaît pas ; une contre-passation ne fait rien naître
fn droit_une_fois_par_facture() {
    let p = avec_droits();
    let deja = vec!["dr".to_string()];
    assert!(droits_sur_encaissement(&p, &paiement("jeton", Some(20_000), &deja)).is_empty());
    let mut cp = paiement("jeton", Some(20_000), &[]);
    cp.montant = -1000;
    assert!(droits_sur_encaissement(&p, &cp).is_empty());
}

#[test] // @negative 6.13 — un prélèvement qui ne nomme pas le moyen qui le déclenche, ou sans montant écrit : aucun droit (G7)
fn droit_muet_ou_sans_montant() {
    let mut s = String::from(DEUX);
    s += &v("P9", "prelevement", "sans_montant", "{ libelle = \"Sans montant\", nature = \"droit_sur_encaissement\", condition = { moyen_de_paiement = \"jeton\" } }", "constatee_au = \"2026-01-01\"\netat = \"actif\"\n");
    assert!(droits_sur_encaissement(&profil(&s), &paiement("jeton", Some(20_000), &[])).is_empty());
    // « dr_muet » (sans condition) n'est jamais né dans les cas ci-dessus : seul « dr » l'est.
    assert!(droits_sur_encaissement(&avec_droits(), &paiement("jeton", Some(20_000), &[])).iter().all(|d| d.id == "dr"));
}

#[test] // @security 6.13 — la date du paiement choisit les valeurs : avant l'entrée en vigueur, aucun droit
fn droit_a_la_date_du_paiement() {
    let mut s = String::from(DEUX);
    s += &v("P9", "prelevement", "dr", "{ libelle = \"Droit d'essai\", nature = \"droit_sur_encaissement\", montant_fixe = 5, condition = { moyen_de_paiement = \"jeton\" } }", "en_vigueur_du = \"2026-06-01\"\netat = \"actif\"\n");
    let p = profil(&s);
    let mut avant = paiement("jeton", Some(20_000), &[]);
    avant.date = d("2026-05-31");
    assert!(droits_sur_encaissement(&p, &avant).is_empty());
    assert_eq!(droits_sur_encaissement(&p, &paiement("jeton", Some(20_000), &[])).len(), 1);
}
