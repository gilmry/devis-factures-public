//! S0.15 — les deux vrais profils (Niger, livré ; France, fixture) chargés par le catalogue
//! embarqué. Aucun littéral de pays ici : ce qui est attendu se lit dans les fichiers eux-mêmes
//! (`verify` les relit d'un second lecteur, `tomllib`).
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Confiance, Origine, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn aujourd_hui() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

fn tous() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

#[test] // @happy — chargement des deux profils ; chaque valeur relue avec sa forme
fn happy_deux_profils_charges_chaque_valeur_avec_sa_forme() {
    let c = tous();
    assert_eq!(c.codes().len(), 2);
    for (chemin, texte) in PROFILS_LIVRES.iter().chain([&FIXTURE]) {
        let p = Profil::depuis_texte(texte).unwrap();
        assert_eq!(p.valeurs().len(), texte.matches("\n[[valeurs]]").count(), "{chemin} : toutes les valeurs lues");
        for v in p.valeurs() {
            match v.origine() {
                Origine::Source => {
                    assert!(v.source().is_some() && v.confiance().is_some() && v.nature_source().is_some(), "{chemin} {} {}", v.parametre(), v.cle());
                    let dt = v.datation();
                    assert!(dt.en_vigueur_du.is_some() || dt.constatee_au.is_some());
                }
                _ => assert!(v.decide_par().is_some() && v.confiance().is_none()),
            }
            assert!(!v.etat_adr().is_empty());
        }
        // P14 reconnu (sa vérification contre la base IANA est hors du cœur : adaptateurs).
        assert!(p.fuseau(aujourd_hui()).is_some_and(|f| f.contains('/')), "{chemin} : P14");
        // P1 lisible : la monnaie se construit depuis le profil.
        assert!(p.monnaie(aujourd_hui()).is_ok());
        // les quatorze paramètres sont présents
        for n in 1..=14 {
            assert!(p.valeurs().iter().any(|v| v.parametre() == format!("P{n}")), "{chemin} : P{n} absent");
        }
    }
}

#[test] // @happy — les deux profils diffèrent sur les décimales (le socle coulisse)
fn happy_decimales_lues_pas_supposees() {
    let c = tous();
    let d: Vec<u8> = c.codes().iter().map(|code| c.profil(code).unwrap().monnaie(aujourd_hui()).unwrap().decimales()).collect();
    assert_ne!(d[0], d[1]);
}

#[test] // @negative — fixture présente dans le catalogue livré : impossible ; fichier mal nommé : refus
fn negative_catalogue() {
    let livre = CatalogueEmbarque::livre().unwrap();
    let fixture = Profil::depuis_texte(FIXTURE.1).unwrap();
    assert!(livre.profil(fixture.code()).is_none(), "la fixture n'est pas livrée");
    assert!(!PROFILS_LIVRES.iter().any(|(chemin, _)| chemin.contains("fixtures/")));
    let e = CatalogueEmbarque::depuis_textes(&[("profils/xx.toml", FIXTURE.1)]).unwrap_err();
    assert!(e.motif.contains("se nomme"), "{e}");
    let e = CatalogueEmbarque::depuis_textes(&[FIXTURE, FIXTURE]).unwrap_err();
    assert!(e.motif.contains("en double"), "{e}");
}

#[test] // @negative — une valeur du vrai profil abîmée : refus nommé (les mêmes cas que verify)
fn negative_vrai_profil_abime() {
    let (_, ne) = PROFILS_LIVRES[0];
    let sans_origine = ne.replacen("origine = \"choix\"\n", "", 1);
    assert!(Profil::depuis_texte(&sans_origine).unwrap_err().motif.contains("sans `origine`"));
    let confiance_support = ne.replacen("confiance = \"recoupe\"", "confiance = \"support\"", 1);
    assert!(Profil::depuis_texte(&confiance_support).unwrap_err().motif.contains("confiance inconnue"));
    let parametre_inconnu = ne.replacen("parametre = \"P14\"", "parametre = \"P15\"", 1);
    assert!(Profil::depuis_texte(&parametre_inconnu).unwrap_err().motif.contains("paramètre inconnu"));
}

#[test] // @edge — arrondi : tout au défaut du socle (fixture), en partie au profil (livré)
fn edge_arrondi_profil_ou_defaut() {
    let c = tous();
    let elements = ["niveau", "unite", "base_taxe", "mode"];
    let au_profil = |p: &Profil| elements.iter().filter(|e| matches!(p.resoudre("P2", e, None, aujourd_hui()), Resolution::Renseignee(_))).count();
    let comptes: Vec<usize> = c.codes().iter().map(|code| au_profil(c.profil(code).unwrap())).collect();
    assert!(comptes.contains(&0), "un profil laisse tout au défaut du socle");
    assert!(comptes.iter().any(|n| *n > 0 && *n < elements.len()), "un profil en remplace une partie");
    for code in c.codes() {
        let p = c.profil(code).unwrap();
        for e in elements {
            if let Resolution::NonRenseignee(_) = p.resoudre("P2", e, None, aujourd_hui()) {
                assert!(p.defaut_du_socle("P2", e, None).is_some(), "{code} P2 {e} : le défaut du socle est nommé");
            }
        }
    }
}

#[test] // @edge — prélèvements inactifs : chacun garde la confiance de sa source
fn edge_prelevements_inactifs_gardent_leur_confiance() {
    let livre = CatalogueEmbarque::livre().unwrap();
    let p = livre.profil(livre.codes()[0]).unwrap();
    let inactifs: Vec<_> = p.valeurs().iter().filter(|v| v.etat() == Some(coeur::profil::EtatPrelevement::DeclareInactif)).collect();
    assert!(!inactifs.is_empty());
    assert!(inactifs.iter().any(|v| v.confiance() == Some(Confiance::Etabli)));
    assert!(inactifs.iter().any(|v| v.confiance() == Some(Confiance::NonRenseigne)));
}

#[test] // @security — aucun profil saisi ni gardé en base : le catalogue n'a d'entrée que des textes embarqués
fn security_catalogue_ferme() {
    let a = CatalogueEmbarque::livre().unwrap();
    let b = CatalogueEmbarque::livre().unwrap();
    let code = a.codes()[0];
    assert_eq!(a.profil(code).unwrap().empreinte(), b.profil(code).unwrap().empreinte());
    assert_eq!(a.profil(code).unwrap().empreinte(), coeur::commun::sha256_hex(PROFILS_LIVRES[0].1.as_bytes()));
}
