//! S0.15 — quatre classes de tests du module `profil`, sur un **profil d'essai synthétique** (code
//! « ZZ », monnaie « ZZA ») : aucune valeur d'un pays réel n'est écrite ici. Les deux vrais
//! profils sont éprouvés par `coeur-adaptateurs/tests/profils.rs`.
use super::*;

fn d(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

const ENTETE: &str = "[profil]\ncode = \"ZZ\"\nnom = \"Pays d'essai\"\nrevision = 1\n";

/// Un profil d'essai complet et valide : une valeur de chaque origine, des dates de chaque sorte.
fn essai() -> String {
    format!(
        r#"{ENTETE}
# monnaie d'essai
[[valeurs]]
parametre = "P1"
cle = "monnaie"
valeur = {{ code = "ZZA", numerique = 999, decimales = 2 }}
origine = "source"
source = "06 § 99"
confiance = "etabli"
nature_source = "norme"
constatee_au = "2026-09-17"
etat_adr = ["établi (ISO 4217 du 17/09/2026)"]

[[valeurs]]
parametre = "P1"
cle = "affichage"
valeur = {{ sigle = "Z" }}
origine = "choix"
decide_par = "fiche d'essai"
reserve = "usage"
etat_adr = ["usage constaté, pas une norme ; [Choix]"]

[[valeurs]]
parametre = "P2"
cle = "mode"
valeur = {{ texte = "mode légal" }}
origine = "source"
source = "06 § 98"
confiance = "non_renseigne"
nature_source = "referentiel"
constatee_au = "2026-11-18"
etat_adr = ["non renseigné"]

[[valeurs]]
parametre = "P2"
cle = "mode"
valeur = {{ mode = "au_plus_proche_demie_loin_de_zero" }}
origine = "defaut_du_socle"
decide_par = "ADR-016, point 4"
etat_adr = ["P2 « mode »"]

[[valeurs]]
parametre = "P4"
cle = "traitement"
id = "t1"
valeur = {{ libelle = "Taux un", taux = "12.5" }}
origine = "source"
source = "compl. 9.9"
confiance = "recoupe"
nature_source = "support"
reserve = "non normatif"
texte_du = "2020-01-01"
constatee_au = "2026-11-18"
propose = "oui"
etat_adr = ["support"]

[[valeurs]]
parametre = "P4"
cle = "traitement"
id = "t1"
valeur = {{ libelle = "Taux un", taux = "13" }}
origine = "source"
source = "compl. 9.9"
confiance = "etabli"
nature_source = "texte_2026"
en_vigueur_du = "2027-01-01"
propose = "oui"
etat_adr = ["2026"]

[[valeurs]]
parametre = "P3"
cle = "mention_sans_taxe"
id = "r1"
valeur = {{ mention = "mention d'essai" }}
origine = "source"
source = "06 § 97"
confiance = "recoupe"
nature_source = "referentiel"
constatee_au = "2026-11-18"
en_vigueur_au = "2026-12-31"
etat_adr = ["recoupé"]

[[valeurs]]
parametre = "P3"
cle = "mention_sans_taxe"
id = "r1"
valeur = {{ texte = "après la recodification" }}
origine = "source"
source = "06 § 97"
confiance = "non_renseigne"
nature_source = "referentiel"
en_vigueur_du = "2027-01-01"
etat_adr = ["les numéros d'articles changent au 01/01/2027"]

[[valeurs]]
parametre = "P3"
cle = "interdiction"
valeur = {{ liste = [] }}
origine = "choix"
decide_par = "ADR-016, point 11"
etat_adr = ["liste vide"]

[[valeurs]]
parametre = "P9"
cle = "prelevement"
id = "p1"
valeur = {{ libelle = "Prélèvement d'essai", taux = "1" }}
origine = "source"
source = "06 § 96"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-11-18"
etat = "declare_inactif"
etat_adr = ["inactive"]

[[valeurs]]
parametre = "P12"
cle = "etat_raccordement"
valeur = {{ etat = "requis_non_raccorde" }}
origine = "produit"
decide_par = "ADR-016, point 6"
etat_adr = ["—"]

[[valeurs]]
parametre = "P14"
cle = "fuseau"
valeur = {{ nom = "Zone/Essai" }}
origine = "source"
source = "tzdata 2026e"
confiance = "etabli"
nature_source = "norme"
constatee_au = "2026-11-18"
etat_adr = ["établi (norme)"]
"#
    )
}

fn refus(texte: &str) -> String {
    match Profil::depuis_texte(texte) {
        Ok(_) => panic!("profil accepté à tort"),
        Err(e) => e.to_string(),
    }
}

/// Le profil d'essai, une valeur modifiée : `avant` remplacé par `apres` une seule fois.
fn essai_avec(avant: &str, apres: &str) -> String {
    let s = essai();
    assert!(s.contains(avant), "motif absent du profil d'essai : {avant}");
    s.replacen(avant, apres, 1)
}

// ---------------------------------------------------------------- @happy

#[test] // @happy — chargement ; chaque valeur relue avec sa forme du point 5
fn happy_profil_charge_et_relu() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    assert_eq!((p.code(), p.nom(), p.revision()), ("ZZ", "Pays d'essai", 1));
    assert_eq!(p.valeurs().len(), essai().matches("[[valeurs]]").count());
    let m = p.valeurs().iter().find(|v| v.cle() == "monnaie").unwrap();
    assert_eq!(m.origine(), Origine::Source);
    assert_eq!(m.source(), Some("06 § 99"));
    assert_eq!(m.confiance(), Some(Confiance::Etabli));
    assert_eq!(m.nature_source(), Some(NatureSource::Norme));
    assert_eq!(m.datation().constatee_au, Some(d("2026-09-17")));
    assert_eq!(m.etat_adr(), ["établi (ISO 4217 du 17/09/2026)"]);
    let monnaie = p.monnaie(d("2026-11-19")).unwrap();
    assert_eq!((monnaie.code(), monnaie.decimales()), ("ZZA", 2));
    let t = p.taux("t1", d("2026-11-19")).unwrap();
    assert_eq!(t.to_string(), "12.5");
    assert_eq!(p.fuseau(d("2026-11-19")), Some("Zone/Essai"));
    let choix = p.valeurs().iter().find(|v| v.cle() == "affichage").unwrap();
    assert_eq!((choix.origine(), choix.decide_par(), choix.confiance()), (Origine::Choix, Some("fiche d'essai"), None));
    assert_eq!(p.empreinte().len(), 64);
}

// ---------------------------------------------------------------- @negative

#[test] // @negative — chaque forme manquante est un refus nommé
fn negative_formes_refusees() {
    let cas = [
        (essai_avec("origine = \"choix\"\n", ""), "valeur n° 2 (P1 affichage) : valeur sans `origine`"),
        (essai_avec("confiance = \"etabli\"\nnature_source = \"norme\"\nconstatee_au = \"2026-09-17\"", "nature_source = \"norme\"\nconstatee_au = \"2026-09-17\""), "valeur `source` sans `confiance`"),
        (essai_avec("source = \"06 § 99\"\n", ""), "valeur `source` sans `source`"),
        (essai_avec("nature_source = \"norme\"\nconstatee_au = \"2026-09-17\"", "constatee_au = \"2026-09-17\""), "valeur `source` sans `nature_source`"),
        (essai_avec("constatee_au = \"2026-09-17\"\n", ""), "valeur `source` sans date"),
        (essai_avec("decide_par = \"fiche d'essai\"\n", ""), "valeur `choix` sans `decide_par`"),
        (essai_avec("decide_par = \"ADR-016, point 6\"\n", ""), "valeur `produit` sans `decide_par`"),
        (essai_avec("confiance = \"etabli\"", "confiance = \"support\""), "confiance inconnue : « support »"),
        (essai_avec("confiance = \"etabli\"", "confiance = \"usage constaté\""), "confiance inconnue : « usage constaté »"),
        (essai_avec("parametre = \"P12\"", "parametre = \"P15\""), "paramètre inconnu : « P15 »"),
        (essai_avec("cle = \"etat_raccordement\"", "cle = \"inconnue\""), "clé inconnue pour P12 : « inconnue »"),
        (essai_avec("origine = \"choix\"", "origine = \"choix\"\nconfiance = \"etabli\""), "une valeur `choix` n'a pas de confiance"),
        (essai_avec("reserve = \"usage\"", "reserve = \"usage\"\nautre = \"x\""), "champ inconnu : autre"),
        (essai_avec("etat = \"declare_inactif\"\n", ""), "prélèvement sans `etat`"),
        (essai_avec("propose = \"oui\"\netat_adr = [\"support\"]", "etat_adr = [\"support\"]"), "traitement sans `propose`"),
        (essai_avec("etat_adr = [\"—\"]\n", ""), "`etat_adr` absent"),
        (essai_avec("constatee_au = \"2026-09-17\"", "constatee_au = \"2026-02-30\""), "constatee_au : date impossible"),
        (essai_avec("taux = \"12.5\"", "taux = \"12.5555555\""), "taux : taux_hors_echelle"),
        (essai_avec("decimales = 2", "decimales = 9"), "monnaie : monnaie_mal_formee"),
    ];
    for (texte, attendu) in cas {
        let e = refus(&texte);
        assert!(e.contains(attendu), "attendu « {attendu} », reçu « {e} »");
        assert!(e.starts_with("profil "), "le refus nomme le profil : {e}");
    }
}

#[test] // @negative — profil mal formé (lecture)
fn negative_fichier_mal_forme() {
    assert!(refus("[profil]\ncode = \"ZZ\"\nnom = \"x\nrevision = 1\n").contains("texte non fermé"));
    assert!(refus(&essai_avec("taux = \"12.5\"", "taux = 12.5")).contains("aucun flottant"));
    assert!(refus(&essai_avec("decimales = 2", "decimales = 2, decimales = 3")).contains("clé en double"));
    assert!(refus(&format!("{ENTETE}[profil]\n")).contains("table en double"));
    assert!(refus("[profil]\ncode = \"zz\"\nnom = \"x\"\nrevision = 1\n").contains("code du pays"));
    assert!(refus(&format!("{ENTETE}")).contains("aucune valeur"));
    assert!(refus(&format!("{ENTETE}[autre]\n")).contains("section inconnue"));
    assert!(refus("[profil]\ncode = \"ZZ\"\nnom = \"x\"\nrevision = 0\n").contains("révision"));
}

// ---------------------------------------------------------------- @edge

#[test] // @edge — `constatee_au` vaut avant la date lue (le test le dit), jusqu'à la valeur suivante
fn edge_constatee_au_sans_borne_basse() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    // date antérieure au 2026-11-18 : la valeur constatée vaut quand même (ADR-016, point 5).
    let Resolution::Renseignee(v) = p.resoudre("P4", "traitement", Some("t1"), d("2001-01-01")) else { panic!() };
    assert_eq!(v.contenu().champ("taux").and_then(Brut::texte), Some("12.5"));
    // valeur qui change à une date future : la suivante vaut dès son début.
    assert_eq!(p.taux("t1", d("2026-12-31")).unwrap().to_string(), "12.5");
    assert_eq!(p.taux("t1", d("2027-01-01")).unwrap().to_string(), "13");
}

#[test] // @edge — mention à `en_vigueur_au` suivie d'une valeur non renseignée
fn edge_fin_de_validite_puis_non_renseigne() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    assert!(matches!(p.resoudre("P3", "mention_sans_taxe", Some("r1"), d("2026-12-31")), Resolution::Renseignee(_)));
    assert!(matches!(p.resoudre("P3", "mention_sans_taxe", Some("r1"), d("2027-01-01")), Resolution::NonRenseignee(Some(_))));
    // une valeur qui ne commence qu'en 2027, demandée avant : « non renseigné », sans valeur.
    let seule = essai_avec("constatee_au = \"2026-11-18\"\nen_vigueur_au = \"2026-12-31\"", "en_vigueur_du = \"2026-12-01\"\nen_vigueur_au = \"2026-12-31\"");
    let p = Profil::depuis_texte(&seule).unwrap();
    assert_eq!(p.resoudre("P3", "mention_sans_taxe", Some("r1"), d("2026-11-30")), Resolution::NonRenseignee(None));
}

#[test] // @edge — prélèvement inactif : il garde sa confiance ; liste vide `choix` : pas « non renseignée »
fn edge_inactif_et_liste_vide() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    let pr = p.emplacement("P9", "prelevement", Some("p1"))[0];
    assert_eq!(pr.etat(), Some(EtatPrelevement::DeclareInactif));
    assert_eq!(pr.confiance(), Some(Confiance::Etabli));
    let Resolution::Renseignee(vide) = p.resoudre("P3", "interdiction", None, d("2026-11-19")) else { panic!("liste vide lue comme non renseignée") };
    assert!(!vide.est_non_renseignee());
    assert_eq!(vide.contenu().champ("liste").and_then(Brut::liste).map(<[Brut]>::len), Some(0));
}

#[test] // @edge — arrondi : source non renseignée et défaut du socle nommé dans le même emplacement
fn edge_element_d_arrondi_au_defaut_du_socle() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    assert!(matches!(p.resoudre("P2", "mode", None, d("2026-11-19")), Resolution::NonRenseignee(Some(_))));
    let defaut = p.defaut_du_socle("P2", "mode", None).unwrap();
    assert_eq!(defaut.decide_par(), Some("ADR-016, point 4"));
}

#[test] // @edge — `texte_du` présent, jamais employé pour résoudre
fn edge_texte_du_jamais_employe() {
    let p = Profil::depuis_texte(&essai()).unwrap();
    let v = p.emplacement("P4", "traitement", Some("t1"))[0];
    assert_eq!(v.datation().texte_du, Some(d("2020-01-01")));
    // avant le texte (2019) comme après, la valeur constatée vaut : `texte_du` n'est pas une borne.
    assert!(p.taux("t1", d("2019-06-01")).is_some());
}

#[test] // @edge — deux valeurs du même emplacement au même début : ambigu, refusé
fn edge_emplacement_ambigu_refuse() {
    let double = essai_avec("en_vigueur_du = \"2027-01-01\"\npropose", "constatee_au = \"2026-11-18\"\npropose");
    assert!(refus(&double).contains("commencent le même jour"));
}

// ---------------------------------------------------------------- @security

#[test] // @security — une révision change l'empreinte ; une valeur changée aussi
fn security_revision_et_empreinte() {
    let a = Profil::depuis_texte(&essai()).unwrap();
    let b = Profil::depuis_texte(&essai_avec("revision = 1", "revision = 2")).unwrap();
    let c = Profil::depuis_texte(&essai_avec("taux = \"12.5\"", "taux = \"12.6\"")).unwrap();
    assert_ne!(a.empreinte(), b.empreinte());
    assert_ne!(a.empreinte(), c.empreinte());
    assert_eq!(a.empreinte(), Profil::depuis_texte(&essai()).unwrap().empreinte());
    assert_eq!(b.revision(), 2);
}

#[test] // @security — un texte démesuré ou hostile est refusé sans débordement
fn security_entrees_hostiles() {
    assert!(Profil::depuis_texte(&format!("{ENTETE}x = {}\n", "9".repeat(500))).is_err());
    assert!(Profil::depuis_texte(&"[".repeat(10_000)).is_err());
    assert!(refus(&format!("{ENTETE}x = {}\n", "[".repeat(10_000))).contains("imbrication trop profonde"));
    assert!(Profil::depuis_texte("\u{0}").is_err());
    let e = refus(&essai_avec("taux = \"12.5\"", "taux = \"1e3\""));
    assert!(e.contains("taux"), "{e}");
}

// --- S0.21 : le lecteur de parts, paramétré par un schéma (la part d'exploitation est hors du cœur)

const SCHEMA_ESSAI: &[(&str, &[&str])] = &[("E9", &["essai"])];

fn part_essai(valeur: &str) -> String {
    format!("[part]\ncode = \"ZZ\"\nnom = \"Pays d'essai\"\nrevision = 1\n\n[[valeurs]]\nparametre = \"E9\"\ncle = \"essai\"\n{valeur}etat_adr = [\"essai\"]\n")
}

#[test] // S0.21 @happy — une part d'un autre schéma se lit par la même règle de forme, et se résout à une date
fn s021_part_d_un_autre_schema() {
    let p = lire_part(&part_essai("valeur = { n = 1 }\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"etabli\"\nnature_source = \"referentiel\"\nconstatee_au = \"2026-01-01\"\n"), "part", SCHEMA_ESSAI).unwrap();
    assert_eq!((p.code.as_str(), p.revision, p.empreinte.len()), ("ZZ", 1, 64));
    assert!(matches!(resoudre_valeurs(&p.valeurs, "E9", "essai", None, d("2026-11-19")), Resolution::Renseignee(_)));
}

#[test] // S0.21 @negative — même validation : valeur `source` sans confiance, paramètre hors du schéma, section
fn s021_meme_validation() {
    let sans = part_essai("valeur = { n = 1 }\norigine = \"source\"\nsource = \"essai\"\nnature_source = \"referentiel\"\nconstatee_au = \"2026-01-01\"\n");
    assert!(lire_part(&sans, "part", SCHEMA_ESSAI).unwrap_err().motif.contains("sans `confiance`"));
    let ok = part_essai("valeur = { n = 1 }\norigine = \"choix\"\ndecide_par = \"essai\"\n");
    assert!(lire_part(&ok, "part", SCHEMA_ESSAI).is_ok());
    assert!(lire_part(&ok, "part", CLES).unwrap_err().motif.contains("paramètre inconnu"), "un paramètre E ne passe pas pour le profil");
    assert!(lire_part(&ok, "autre", SCHEMA_ESSAI).unwrap_err().motif.contains("section"));
}
