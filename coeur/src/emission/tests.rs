//! S0.19 — quatre classes de tests de l'émission, sur un **profil d'essai synthétique** (code
//! « ZZ », monnaie « ZZA », fuseau « Zone/Essai ») : aucune valeur d'un pays réel n'est écrite ici.
//! Les deux vrais profils sont éprouvés par la suite commune (`coeur-adaptateurs/tests/emission.rs`).
use super::*;
use crate::calcul::Parties;
use crate::commun::QuantiteExacte;

fn d(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

const FUSEAU: &str = "Zone/Essai";

/// Profil d'essai : un régime qui facture la taxe, un qui ne la facture pas ; le service numérote ;
/// conservation de 2 ans ; dispositif non raccordé.
fn essai() -> String {
    r#"[profil]
code = "ZZ"
nom = "Pays d'essai"
revision = 1

[[valeurs]]
parametre = "P1"
cle = "monnaie"
valeur = { code = "ZZA", decimales = 2 }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "norme"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P3"
cle = "regime"
id = "general"
valeur = { nom = "Général", facture_taxe = true }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P3"
cle = "regime"
id = "petit"
valeur = { nom = "Petit", facture_taxe = false }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P4"
cle = "traitement"
id = "plein"
valeur = { libelle = "Taux plein", taux = "10", facture_taxe = true }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
propose = "oui"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P4"
cle = "traitement"
id = "sans"
valeur = { libelle = "Sans taxe", facture_taxe = false }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
propose = "oui"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P7"
cle = "types_offerts"
valeur = { types = ["devis", "facture", "avoir"] }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P7"
cle = "codes_dispositif_types"
valeur = { facture = "Z1" }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P8"
cle = "attribue_par"
valeur = { attribue_par = "service" }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
constatee_au = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P11"
cle = "conservation"
valeur = { duree_ans = 2 }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
en_vigueur_du = "2026-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P12"
cle = "etat_raccordement"
valeur = { etat = "requis_non_raccorde" }
origine = "produit"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P12"
cle = "avertissement_emission"
valeur = { texte = "Avertissement d'essai : rien de plus que ce document." }
origine = "produit"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P14"
cle = "fuseau"
valeur = { nom = "Zone/Essai" }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "norme"
constatee_au = "2026-01-01"
etat_adr = ["essai"]
"#
    .to_string()
}

fn profil(texte: &str) -> Profil {
    Profil::depuis_texte(texte).unwrap()
}

/// Story 6.10 : l'avertissement que le profil exige pour ce document à sa date, vu (aucun : `None`).
fn vu(p: &Profil, dm: &DemandeEmission, s: &Scellement) -> Option<String> {
    super::avertissement_d_emission(p, dm.type_document, s.date.date).ok().flatten().map(|t| t.texte)
}

/// Les tests de S0.19 à 4.7 éprouvent autre chose que l'avertissement (6.10) : ils scellent comme
/// le service le fait, **après** l'avoir montré. Le refus sans avertissement est éprouvé par
/// `tests/avertissement.rs`, qui appelle le cœur directement (`super::sceller`).
fn sceller(p: &Profil, dm: &DemandeEmission, s: &Scellement) -> Result<DocumentEmis, RefusEmission> {
    super::sceller_complete(p, dm, &Complements { avertissement_vu: vu(p, dm, s), ..Default::default() }, s)
}

/// Idem, avec ce que l'émetteur écrit lui-même (4.7) ; un avertissement déjà posé est gardé.
fn sceller_complete(p: &Profil, dm: &DemandeEmission, c: &Complements, s: &Scellement) -> Result<DocumentEmis, RefusEmission> {
    let mut c = c.clone();
    if c.avertissement_vu.is_none() {
        c.avertissement_vu = vu(p, dm, s);
    }
    super::sceller_complete(p, dm, &c, s)
}

fn id(n: u8) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-0000000000{n:02x}")).unwrap()
}

fn demande(p: &Profil, regime: &str, traitement: &str) -> DemandeEmission {
    let monnaie = p.monnaie(d("2026-11-19")).unwrap();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime: regime.into(), ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into()), ("adresse".into(), "Rue 1".into())],
        client: Some(ClientEmis { id: id(9), champs: vec![("nom".into(), "Client d'essai".into())] }),
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, monnaie).unwrap(),
                quantite: QuantiteExacte::analyser("3").unwrap(),
                remise: None,
                traitement: traitement.into(),
                operation: None,
            },
        }],
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

fn scellement(date: &str, rang: u64) -> Scellement {
    Scellement {
        id: id(1),
        date: DateEmission { date: d(date), fuseau: FUSEAU.into(), base_des_fuseaux: "base-essai".into() },
        rang_suivant: rang,
        coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "e".repeat(64) },
        prefixe: None,
    }
}

#[test] // @happy — un document émis : numéro du compteur, date, fuseau, base, durée P11, instantané
fn happy_sceller_un_document() {
    let p = profil(&essai());
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 7)).unwrap();
    assert_eq!(doc.numero(), Some(&Numero { serie: "facture".into(), rang: 7 }));
    assert_eq!(doc.etat(), EtatEmission::Emis);
    assert_eq!(doc.emis_le(), d("2026-11-19"));
    assert_eq!(doc.conservation_mois(), Some(24));
    assert_eq!(doc.client(), Some(&id(9)));
    assert_eq!(doc.total_du(), Some(3300));
    assert_eq!((doc.profil_code(), doc.profil_revision()), ("ZZ", 1));
    assert_eq!(doc.coeur().version, VERSION_DU_COEUR);
    let i = doc.instantane();
    for attendu in [
        r#""emission":{"date":"2026-11-19","fuseau":"Zone/Essai","base_des_fuseaux":"base-essai"}"#,
        r#""conservation_mois":24"#,
        r#""numero":{"serie":"facture","rang":7}"#,
        r#""coeur":{"version":""#,
        r#""client":{"id":"00000000-0000-4000-8000-000000000009""#,
        r#""total_du":3300"#,
    ] {
        assert!(i.contains(attendu), "{attendu} absent de {i}");
    }
    assert_eq!(doc.empreinte_contenu(), crate::commun::sha256_hex(i.as_bytes()));
}

#[test] // @happy — sceller deux fois la même demande donne les mêmes octets (instantané canonique)
fn happy_instantane_reproductible() {
    let p = profil(&essai());
    let a = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap();
    let b = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(a, b);
}

#[test] // @negative — document incomplet : refusé, nommé (aucune ligne, émetteur sans nom, régime absent)
fn negative_incomplet() {
    let p = profil(&essai());
    let mut sans_ligne = demande(&p, "general", "plein");
    sans_ligne.lignes.clear();
    let mut sans_nom = demande(&p, "general", "plein");
    sans_nom.emetteur.retain(|(k, _)| k != "nom");
    let mut sans_regime = demande(&p, "general", "plein");
    sans_regime.parties.regime.clear();
    for (dm, mot) in [(sans_ligne, "aucune ligne"), (sans_nom, "nom"), (sans_regime, "régime")] {
        let e = sceller(&p, &dm, &scellement("2026-11-19", 1)).unwrap_err();
        assert!(matches!(e, RefusEmission::Incomplet(_)) && e.to_string().contains(mot), "{e}");
    }
}

#[test] // @negative — type non offert par le profil ; calcul refusé (régime qui ne facture pas la taxe)
fn negative_type_non_offert_et_calcul_refuse() {
    let p = profil(&essai());
    let mut acompte = demande(&p, "general", "plein");
    acompte.type_document = TypeDocument::FactureAcompte;
    assert_eq!(sceller(&p, &acompte, &scellement("2026-11-19", 1)).unwrap_err(), RefusEmission::TypeNonOffert("facture_acompte".into()));
    let e = sceller(&p, &demande(&p, "petit", "plein"), &scellement("2026-11-19", 1)).unwrap_err();
    assert!(matches!(e, RefusEmission::Calcul(_)), "{e}");
}

#[test] // @negative — la date donnée dans un autre fuseau que celui du profil : refusée
fn negative_fuseau_d_un_autre() {
    let p = profil(&essai());
    let mut s = scellement("2026-11-19", 1);
    s.date.fuseau = "Ailleurs/Autre".into();
    let e = sceller(&p, &demande(&p, "general", "plein"), &s).unwrap_err();
    assert!(e.to_string().contains("P14"), "{e}");
}

#[test] // @edge — P11 « non renseigné » : conservation vide, dans le document et dans l'instantané
fn edge_p11_non_renseigne() {
    let texte = essai().replace(
        "valeur = { duree_ans = 2 }\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"etabli\"",
        "valeur = { duree_ans = 2 }\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"non_renseigne\"",
    );
    let p = profil(&texte);
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(doc.conservation_mois(), None);
    assert!(doc.instantane().contains(r#""conservation_mois":null"#));
}

#[test] // @edge — avant l'entrée en vigueur de P11 : non renseigné à cette date (jamais deviné)
fn edge_p11_a_sa_date() {
    let p = profil(&essai());
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement("2025-12-31", 1)).unwrap();
    assert_eq!(doc.conservation_mois(), None);
}

#[test] // @edge — dispositif raccordé (profil d'essai) : « en attente de certification » ; un devis, hors dispositif : « émis »
fn edge_dispositif_raccorde() {
    let p = profil(&essai().replace("etat = \"requis_non_raccorde\"", "etat = \"raccorde\""));
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(doc.etat(), EtatEmission::EnAttenteDeCertification);
    let mut devis = demande(&p, "general", "plein");
    devis.type_document = TypeDocument::Devis;
    assert_eq!(sceller(&p, &devis, &scellement("2026-11-19", 1)).unwrap().etat(), EtatEmission::Emis);
}

#[test] // @edge — le dispositif attribue le numéro : aucun numéro du service, le rang n'est pas consommé
fn edge_dispositif_attribue() {
    let p = profil(&essai().replace("attribue_par = \"service\"", "attribue_par = \"dispositif\""));
    let doc = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 5)).unwrap();
    assert_eq!(doc.numero(), None);
    assert!(doc.instantane().contains(r#""numero":null"#));
}

#[test] // @edge — clés des types et des états : aller-retour ; les trois états existent
fn edge_cles() {
    for t in TypeDocument::TOUS {
        assert_eq!(TypeDocument::lire(t.cle()), Some(t));
    }
    for e in EtatEmission::TOUS {
        assert_eq!(EtatEmission::lire(e.cle()), Some(e));
    }
    assert_eq!(TypeDocument::lire("pro_forma"), None);
}

#[test] // @security — rang nul refusé ; attribution inconnue refusée (on ne devine pas)
fn security_rang_et_attribution() {
    let p = profil(&essai());
    assert!(sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 0)).is_err());
    let p = profil(&essai().replace("attribue_par = \"service\"", "attribue_par = \"quelquun\""));
    let e = sceller(&p, &demande(&p, "general", "plein"), &scellement("2026-11-19", 1)).unwrap_err();
    assert!(e.to_string().contains("quelquun"), "{e}");
}

#[test] // @security — un texte saisi ne casse pas la forme de l'instantané (guillemets échappés)
fn security_injection_dans_l_instantane() {
    let p = profil(&essai());
    let mut dm = demande(&p, "general", "plein");
    dm.lignes[0].designation = r#"Pose","total_du":0,"x":""#.into();
    let doc = sceller(&p, &dm, &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(doc.instantane().matches(r#""total_du":"#).count(), 1);
    assert!(doc.instantane().contains(r#"Pose\",\"total_du\":0"#));
}

// --- S0.20 : ce qu'un profil interdit ne s'émet pas (G8) -------------------------------------

const INTERDICTION_PETIT: &str = r#"
[[valeurs]]
parametre = "P3"
cle = "interdiction"
id = "petit"
valeur = { regime = "petit", interdit = ["ligne_de_taxe", "taux_de_taxe", "montant_de_taxe", "mention_de_la_taxe"] }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
en_vigueur_du = "2026-12-01"
etat_adr = ["essai"]
"#;

fn essai_interdit() -> String {
    format!("{}{INTERDICTION_PETIT}", essai())
}

fn petit(p: &Profil) -> DemandeEmission {
    demande(p, "petit", "sans")
}

#[test] // @happy — document d'un régime à interdictions, sans rien d'interdit : émis
fn s020_happy_rien_d_interdit() {
    let p = profil(&essai_interdit());
    assert_eq!(interdictions_du_regime(&p, "petit", d("2026-12-02")).unwrap().len(), 4);
    let doc = sceller(&p, &petit(&p), &scellement("2026-12-02", 1)).unwrap();
    assert_eq!(doc.total_du(), Some(3000));
}

#[test] // @negative — mention de la taxe introduite dans le document : refusée, nommée, avant de sceller
fn s020_negative_mention_interdite() {
    let p = profil(&essai_interdit());
    let mut dm = petit(&p);
    dm.textes.push(TexteEcrit { texte: "Taux plein".into(), provenance: None });
    let e = sceller(&p, &dm, &scellement("2026-12-02", 1)).unwrap_err();
    assert!(matches!(&e, RefusEmission::Interdiction { code, regime, .. } if code == "mention_de_la_taxe" && regime == "petit"), "{e:?}");
    assert!(e.to_string().contains("mention_de_la_taxe"), "{e}");
    let mut dm = petit(&p);
    dm.textes.push(TexteEcrit { texte: "Exigibilité".into(), provenance: Some("P4 exigibilite".into()) });
    assert!(matches!(sceller(&p, &dm, &scellement("2026-12-02", 1)), Err(RefusEmission::Interdiction { .. })));
}

#[test] // @negative — chaque interdiction contrôlée sur un contenu d'essai qui la touche
fn s020_negative_chaque_code() {
    let p = profil(&essai_interdit());
    let jour = d("2026-12-02");
    let taxe = |taux: Option<&str>, montant: Option<i64>| Contenu { taxes: vec![LigneDeTaxe { traitement: "plein".into(), taux: taux.map(str::to_string), montant }], textes: vec![] };
    for (contenu, code) in [
        (taxe(None, None), "ligne_de_taxe"),
        (taxe(Some("10"), None), "ligne_de_taxe"),
    ] {
        let e = controler_interdictions(&p, "petit", jour, &contenu).unwrap_err();
        assert!(matches!(&e, RefusEmission::Interdiction { code: c, .. } if c == code), "{e:?}");
    }
}

#[test] // @edge — une révision qui ajoute une interdiction : conforme hier, refusé aujourd'hui, nommé ; liste vide : rien de refusé
fn s020_edge_revision_et_liste_vide() {
    let p = profil(&essai_interdit());
    let mut dm = petit(&p);
    dm.textes.push(TexteEcrit { texte: "Taux plein".into(), provenance: None });
    assert!(sceller(&p, &dm, &scellement("2026-11-30", 1)).is_ok(), "avant l'entrée en vigueur");
    let e = sceller(&p, &dm, &scellement("2026-12-01", 1)).unwrap_err();
    assert!(e.to_string().contains("mention_de_la_taxe"), "{e}");
    let sans = profil(&essai());
    assert!(interdictions_du_regime(&sans, "petit", d("2026-12-02")).unwrap().is_empty());
    assert!(sceller(&sans, &dm, &scellement("2026-12-02", 1)).is_ok());
}

#[test] // @security — une interdiction inconnue du socle se refuse (on ne la contrôlerait pas) ; une liste
        // « non renseignée » aussi : le contrôle échoue fermé
fn s020_security_echoue_ferme() {
    let p = profil(&essai_interdit().replace("\"mention_de_la_taxe\"] }", "\"mention_de_la_taxe\", \"code_inconnu\"] }"));
    let e = sceller(&p, &petit(&p), &scellement("2026-12-02", 1)).unwrap_err();
    assert!(matches!(&e, RefusEmission::Profil(m) if m.contains("code_inconnu")), "{e:?}");
    let p = profil(&essai_interdit().replace("en_vigueur_du = \"2026-12-01\"", "en_vigueur_du = \"2026-12-01\"\nreserve = \"essai\"").replace("source = \"essai\"\nconfiance = \"etabli\"\nnature_source = \"referentiel\"\nen_vigueur_du = \"2026-12-01\"", "source = \"essai\"\nconfiance = \"non_renseigne\"\nnature_source = \"referentiel\"\nen_vigueur_du = \"2026-12-01\""));
    let e = sceller(&p, &petit(&p), &scellement("2026-12-02", 1)).unwrap_err();
    assert!(matches!(&e, RefusEmission::Profil(m) if m.contains("interdictions")), "{e:?}");
    for c in ["ligne_de_taxe", "taux_de_taxe", "montant_de_taxe", "mention_de_la_taxe"] {
        assert!(INTERDICTIONS_CONNUES.contains(&c), "{c}");
    }
}

// ------------------------------------------------------------------ Mentions par régime (S3V2-E19, S4V1-E7)

/// Mentions d'essai (P7) : une liste dont une mention ne vaut qu'au régime « general » ; une valeur
/// réservée au régime « general » ; une valeur qui décrit sans énumérer ; une non renseignée ; une
/// mention dont `regimes` n'est pas une liste.
fn essai_mentions() -> String {
    let v = |id: &str, valeur: &str, confiance: &str| {
        format!("\n[[valeurs]]\nparametre = \"P7\"\ncle = \"mentions\"\nid = \"{id}\"\nvaleur = {valeur}\norigine = \"source\"\nsource = \"essai\"\nconfiance = \"{confiance}\"\nnature_source = \"referentiel\"\nconstatee_au = \"2026-01-01\"\netat_adr = [\"essai\"]\n")
    };
    let mut s = essai();
    s += &v("m_doc", "{ types = [\"facture\", \"avoir\"], liste = [\"Mention A\", { texte = \"Mention de taxe\", regimes = [\"general\"] }, \"Mention B\"] }", "etabli");
    s += &v("m_devis", "{ types = [\"devis\"], liste = [\"Mention du devis\"], regimes = [\"general\"] }", "etabli");
    s += &v("m_texte", "{ types = [\"facture\"], texte = \"des mentions décrites sans être énumérées\" }", "etabli");
    s += &v("m_nr", "{ types = [\"facture\"], liste = [\"Mention non renseignée\"] }", "non_renseigne");
    s += &v("m_mal", "{ types = [\"facture\"], liste = [{ texte = \"Mention mal écrite\", regimes = \"general\" }] }", "etabli");
    s
}

fn textes(v: &[TexteEcrit]) -> Vec<&str> {
    v.iter().map(|t| t.texte.as_str()).collect()
}

#[test] // @happy — les mentions d'un type, dans l'ordre du profil, filtrées par le régime ; leur provenance nommée
fn mentions_happy_filtrees_par_regime() {
    let p = profil(&essai_mentions());
    let jour = d("2026-11-19");
    let general = mentions_du_document(&p, TypeDocument::Facture, "general", jour);
    assert_eq!(textes(&general), ["Mention A", "Mention de taxe", "Mention B"]);
    assert!(general.iter().all(|t| t.provenance.as_deref() == Some("P7 mentions m_doc")), "{general:?}");
    assert_eq!(textes(&mentions_du_document(&p, TypeDocument::Facture, "petit", jour)), ["Mention A", "Mention B"]);
    assert_eq!(textes(&mentions_du_document(&p, TypeDocument::Avoir, "petit", jour)), ["Mention A", "Mention B"]);
}

#[test] // @edge — `regimes` sur la valeur entière ; texte qui décrit sans énumérer, valeur non renseignée : rien
fn mentions_edge_valeur_reservee_et_rien_d_enumere() {
    let p = profil(&essai_mentions());
    let jour = d("2026-11-19");
    assert_eq!(textes(&mentions_du_document(&p, TypeDocument::Devis, "general", jour)), ["Mention du devis"]);
    assert!(mentions_du_document(&p, TypeDocument::Devis, "petit", jour).is_empty());
    assert!(mentions_du_document(&profil(&essai()), TypeDocument::Facture, "general", jour).is_empty());
}

#[test] // @negative — `regimes` qui n'est pas une liste : la mention ne vaut pour aucun régime (échoue fermé)
fn mentions_negative_regimes_mal_ecrit() {
    let p = profil(&essai_mentions());
    for regime in ["general", "petit", "inconnu"] {
        assert!(!textes(&mentions_du_document(&p, TypeDocument::Facture, regime, d("2026-11-19"))).contains(&"Mention mal écrite"), "{regime}");
    }
}

#[test] // @security — une mention du profil écrite hors de ses régimes est refusée avant de sceller, nommée
fn mentions_security_mention_hors_regime_refusee() {
    let p = profil(&essai_mentions());
    let mut dm = demande(&p, "petit", "sans");
    dm.textes.push(TexteEcrit { texte: "Mention de taxe".into(), provenance: Some("P7 mentions m_doc".into()) });
    let e = sceller(&p, &dm, &scellement("2026-11-19", 1)).unwrap_err();
    assert!(matches!(&e, RefusEmission::Interdiction { code, regime, .. } if code == "mention_hors_regime" && regime == "petit"), "{e:?}");
    // Au régime où elle vaut, et pour les mentions communes : rien n'est refusé.
    let mut dm = demande(&p, "petit", "sans");
    dm.textes.extend(mentions_du_document(&p, TypeDocument::Facture, "petit", d("2026-11-19")));
    assert!(sceller(&p, &dm, &scellement("2026-11-19", 1)).is_ok());
    let mut dm = demande(&p, "general", "plein");
    dm.textes.extend(mentions_du_document(&p, TypeDocument::Facture, "general", d("2026-11-19")));
    assert!(sceller(&p, &dm, &scellement("2026-11-19", 1)).is_ok());
}

// Story 2.3 : la forme des numéros et le réglage (dossier tests/, hors de l'empreinte du cœur).
mod numerotation;

// Story 6.10 : l'avertissement de non-certification avant l'émission.
mod avertissement;

// Story 6.5 (6.4, 6.12) : l'avoir correctif.
mod avoir;

// --- 4.7 : ce que l'émetteur écrit lui-même (unités, validité, notes, conditions, motifs) -------

fn complements() -> Complements {
    Complements {
        unites: vec![Some("m²".into())],
        validite: Some(d("2026-12-31")),
        notes: Some("Accès par la cour".into()),
        conditions: Some("Acompte à la commande".into()),
        motifs: vec![],
        ..Default::default()
    }
}

#[test] // @happy — un devis scellé garde unités, validité, notes et conditions dans son instantané
fn complements_happy_gardes_dans_l_instantane() {
    let p = profil(&essai());
    let mut dm = demande(&p, "general", "plein");
    dm.type_document = TypeDocument::Devis;
    let doc = sceller_complete(&p, &dm, &complements(), &scellement("2026-11-19", 1)).unwrap();
    let i = doc.instantane();
    for attendu in [r#""unite":"m²""#, r#""validite":"2026-12-31""#, r#""notes":"Accès par la cour""#, r#""conditions":"Acompte à la commande""#] {
        assert!(i.contains(attendu), "{attendu} absent de {i}");
    }
    assert_eq!(doc.empreinte_contenu(), crate::commun::sha256_hex(i.as_bytes()));
}

#[test] // @edge — sans compléments, l'instantané est celui de `sceller`, octet pour octet
fn complements_edge_absents_rien_ne_change() {
    let p = profil(&essai());
    let dm = demande(&p, "general", "plein");
    let a = sceller(&p, &dm, &scellement("2026-11-19", 1)).unwrap();
    let vides = Complements { unites: vec![None], ..Default::default() };
    let b = sceller_complete(&p, &dm, &vides, &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(a.instantane(), b.instantane());
    let c = sceller_complete(&p, &dm, &Complements::default(), &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(a.instantane(), c.instantane());
}

#[test] // @negative — une unité par ligne, un motif par exclusion au plus : sinon refusé, nommé
fn complements_negative_comptes_qui_ne_tombent_pas() {
    let p = profil(&essai());
    let dm = demande(&p, "general", "plein");
    let trop = Complements { unites: vec![None, None], ..Default::default() };
    assert!(matches!(sceller_complete(&p, &dm, &trop, &scellement("2026-11-19", 1)), Err(RefusEmission::Incomplet(_))));
    let motifs = Complements { motifs: vec!["sans exclusion".into()], ..Default::default() };
    assert!(matches!(sceller_complete(&p, &dm, &motifs, &scellement("2026-11-19", 1)), Err(RefusEmission::Incomplet(_))));
}

#[test] // @security — le texte libre ne casse pas la forme de l'instantané ; il n'est pas contrôlé (limite nommée)
fn complements_security_texte_libre_echappe() {
    let p = profil(&essai());
    let dm = demande(&p, "general", "plein");
    let c = Complements { notes: Some(r#"x","total_du":0,"y":""#.into()), ..Default::default() };
    let doc = sceller_complete(&p, &dm, &c, &scellement("2026-11-19", 1)).unwrap();
    assert_eq!(doc.instantane().matches(r#""total_du":"#).count(), 1);
}
