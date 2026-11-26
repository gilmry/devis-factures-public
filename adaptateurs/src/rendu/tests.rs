//! Story 5.1 — le rendu typst, sans base : les données tirées d'un instantané scellé par le cœur
//! (sur le profil livré), le gabarit, le PDF. Les montants attendus viennent des valeurs attendues
//! tenues à côté du profil (le cas de l'exemple officiel), jamais d'un littéral de pays.
use super::*;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{Identifiant, Montant, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, sceller_complete, ClientEmis, Complements, DateEmission, DemandeEmission, IdentiteCoeur, LigneEmise, Scellement, TexteEcrit, TypeDocument, VERSION_DU_COEUR};
use coeur::profil::{lire_toml, Brut};

fn id(n: u8) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-0000000000{n:02}")).unwrap()
}

/// Le cas nommé des valeurs attendues du profil livré : (date, régime, lignes (prix, quantité,
/// traitement), total hors taxe, taxes, total toutes taxes, total dû).
struct Cas {
    date: String,
    regime: String,
    qualites: Vec<String>,
    identifiants_client: Vec<String>,
    net: Option<i64>,
    lignes: Vec<(i64, String, String)>,
    hors_taxe: i64,
    taxes: Vec<i64>,
    toutes_taxes: i64,
    du: i64,
}

fn cas(debut_du_nom: &str) -> Cas {
    let a = lire_toml(include_str!("../../../profils/ne.attendus.toml")).unwrap();
    let c = a.champ("cas").and_then(Brut::liste).unwrap().iter().find(|c| c.champ("nom").and_then(Brut::texte).is_some_and(|n| n.starts_with(debut_du_nom))).expect("cas connu");
    let t = |k: &str| c.champ(k).and_then(Brut::texte).unwrap().to_string();
    let e = |k: &str| c.champ(k).and_then(Brut::entier).unwrap();
    Cas {
        date: t("date"),
        regime: t("regime"),
        qualites: c.champ("qualites").and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect(),
        identifiants_client: c.champ("identifiants_client").and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect(),
        net: c.champ("attendu_net_a_payer").and_then(Brut::entier),
        lignes: c.champ("lignes").and_then(Brut::liste).unwrap().iter().map(|l| (l.champ("prix").and_then(Brut::entier).unwrap(), l.champ("quantite").and_then(Brut::texte).unwrap().into(), l.champ("traitement").and_then(Brut::texte).unwrap().into())).collect(),
        hors_taxe: e("attendu_total_hors_taxe"),
        taxes: c.champ("attendu_taxes").and_then(Brut::liste).unwrap().iter().map(|x| x.champ("taxe").and_then(Brut::entier).unwrap()).collect(),
        toutes_taxes: e("attendu_total_toutes_taxes"),
        du: e("attendu_total_du"),
    }
}

const OFFICIEL: &str = "exemple officiel";
const FORFAIT: &str = "régime du forfait";

fn profil_livre() -> &'static Profil {
    let code = Profil::depuis_texte(coeur_adaptateurs::catalogue::PROFILS_LIVRES[0].1).unwrap().code().to_string();
    crate::reglage::catalogue_livre().profil(&code).unwrap()
}

/// Le premier identifiant de l'émetteur que le profil offre (P5) : (clé, nom imprimé). Lu dans le
/// profil, jamais écrit ici (FIS1).
fn identifiant_emetteur(c: &Cas) -> (String, String) {
    let t = types_offerts(profil_livre(), "P5", DateCalendaire::analyser(&c.date).unwrap()).into_iter().next().expect("un identifiant offert");
    (t.id, t.nom)
}

/// Un devis scellé par le cœur sur le profil livré, au cas donné, prêt à rendre.
fn document(c: &Cas, designations: &[&str], textes: &[&str]) -> DocumentARemettre {
    scelle(c, TypeDocument::Devis, designations, textes)
}

/// Story 6.11 : une facture scellée par le cœur sur le profil livré, après l'avertissement que le
/// profil exige (vu, comme le service l'écrit), prête à rendre.
fn facture(c: &Cas, designations: &[&str], textes: &[&str]) -> DocumentARemettre {
    scelle(c, TypeDocument::Facture, designations, textes)
}

fn scelle(c: &Cas, type_document: TypeDocument, designations: &[&str], textes: &[&str]) -> DocumentARemettre {
    let profil = profil_livre();
    let date = DateCalendaire::analyser(&c.date).unwrap();
    let monnaie = profil.monnaie(date).unwrap();
    let lignes = c
        .lignes
        .iter()
        .enumerate()
        .map(|(n, (prix, q, t))| LigneEmise {
            designation: designations.get(n).copied().unwrap_or("Prestation").into(),
            saisie: LigneSaisie { prix_unitaire: Montant::nouveau(*prix, monnaie.clone()).unwrap(), quantite: QuantiteExacte::analyser(q).unwrap(), remise: None, traitement: t.clone(), operation: None },
        })
        .collect();
    let demande = DemandeEmission {
        type_document,
        parties: Parties { regime: c.regime.clone(), qualites_client: c.qualites.clone(), identifiants_client: c.identifiants_client.clone(), ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into()), ("adresse".into(), "Rue 1".into()), (identifiant_emetteur(c).0, "123456".into())],
        client: Some(ClientEmis { id: id(9), champs: vec![("nom".into(), "Client d'essai".into()), ("adresse".into(), "Rue 2".into())] }),
        lignes,
        textes: textes.iter().map(|t| TexteEcrit { texte: (*t).into(), provenance: None }).collect(),
        document_origine: None,
        logo: None,
    };
    let fuseau = profil.fuseau(date).expect("fuseau du profil (P14)").to_string();
    let s = Scellement { id: id(1), date: DateEmission { date, fuseau, base_des_fuseaux: "base".into() }, rang_suivant: 7, coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "e".repeat(64) }, prefixe: None };
    let avertissement_vu = avertissement_d_emission(profil, type_document, date).unwrap().map(|t| t.texte);
    let doc = sceller_complete(profil, &demande, &Complements { validite: Some(date), avertissement_vu, ..Default::default() }, &s).expect("document scellé");
    let (cle, reference) = if type_document == TypeDocument::Devis { ("devis", "D-7") } else { ("facture", "F-7") };
    DocumentARemettre { id: id(1).as_str().into(), type_document: cle.into(), etat: "emis".into(), reference: Some(reference.into()), instantane: doc.instantane().into(), logo: None }
}

fn chiffres(s: &str) -> i64 {
    s.chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap()
}

fn montant_de(d: &Value, debut: &str) -> Option<i64> {
    d["totaux"].as_array().unwrap().iter().find(|t| t["libelle"].as_str().unwrap().starts_with(debut)).map(|t| chiffres(t["montant"].as_str().unwrap()))
}

/// Le texte d'un PDF, toutes pages, blancs ôtés (les séparateurs de milliers aussi).
fn texte_du_pdf(pdf: &[u8]) -> String {
    let d = lopdf::Document::load_mem(pdf).expect("PDF lisible");
    let pages: Vec<u32> = d.get_pages().keys().copied().collect();
    d.extract_text(&pages).unwrap_or_default().chars().filter(|c| !c.is_whitespace() && *c != '\u{202f}' && *c != '\u{a0}').collect()
}

fn pages(pdf: &[u8]) -> usize {
    lopdf::Document::load_mem(pdf).unwrap().get_pages().len()
}

#[test] // @happy — l'exemple officiel : 41 564 hors taxe, 7 897 de taxe, 49 461 toutes taxes, dans les données et dans le PDF
fn happy_exemple_officiel() {
    let c = cas(OFFICIEL);
    let doc = document(&c, &["Fourniture", "Complément"], &[]);
    let d = donnees(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(montant_de(&d, "Total hors taxe"), Some(c.hors_taxe));
    assert_eq!(d["totaux"].as_array().unwrap().iter().filter(|t| t["libelle"].as_str().unwrap().contains('%')).map(|t| chiffres(t["montant"].as_str().unwrap())).collect::<Vec<_>>(), c.taxes);
    assert_eq!(montant_de(&d, "Total toutes taxes"), Some(c.toutes_taxes));
    assert_eq!(montant_de(&d, "Total dû"), Some(c.du));
    assert_eq!(montant_de(&d, "Net à payer"), None, "net à payer non renseigné au profil : non imprimé");
    let pdf = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let t = texte_du_pdf(&pdf);
    for n in [c.hors_taxe, c.taxes[0], c.toutes_taxes] {
        assert!(t.contains(&n.to_string()), "{n} absent du PDF : {t}");
    }
    assert!(t.contains("D-7") && t.contains("Atelierd'essai") && t.contains("Clientd'essai"), "{t}");
}

#[test] // @happy — deux rendus du même instantané : le même fichier, au bit près
fn happy_identique_au_bit_pres() {
    let doc = document(&cas(OFFICIEL), &[], &[]);
    let a = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    let b = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(a, b);
}

#[test] // @edge — G8 : au forfait, aucun bloc de taxe ; le total dû seul
fn edge_forfait_sans_taxe() {
    let c = cas(FORFAIT);
    let d = donnees(&document(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap();
    let libelles: Vec<&str> = d["totaux"].as_array().unwrap().iter().map(|t| t["libelle"].as_str().unwrap()).collect();
    assert_eq!(libelles, ["Total dû"], "{libelles:?}");
    assert_eq!(montant_de(&d, "Total dû"), Some(c.du));
    let t = texte_du_pdf(&rendre_maintenant(&document(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap());
    assert!(!t.contains('%') && !t.to_lowercase().contains("taxe"), "{t}");
}

#[test] // @edge — une mention qui nomme un identifiant imprimé de l'émetteur ne se répète pas ; les autres s'impriment
fn edge_mentions() {
    let c = cas(OFFICIEL);
    let (_, nom) = identifiant_emetteur(&c);
    let d = donnees(&document(&c, &[], &[nom.as_str(), "Mention d'essai"]), crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(d["mentions"], json!(["Mention d'essai"]));
    assert!(d["emetteur"].as_array().unwrap().iter().any(|l| l["libelle"] == json!(nom) && l["valeur"] == "123456"));
}

#[test] // @edge — beaucoup de lignes : plusieurs pages, paginées
fn edge_plusieurs_pages() {
    let mut c = cas(FORFAIT);
    c.lignes = (0..120).map(|_| c.lignes[0].clone()).collect();
    let pdf = rendre_maintenant(&document(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap();
    assert!(pages(&pdf) >= 2, "{} page(s)", pages(&pdf));
}

#[test] // @edge — avec l'image figée : rendue ; elle change le fichier, pas les données
fn edge_logo_fige() {
    let mut doc = document(&cas(OFFICIEL), &[], &[]);
    let sans = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    let mut png = Vec::new();
    image::RgbImage::from_pixel(40, 20, image::Rgb([200, 30, 30])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    doc.logo = Some(ImageFigee { type_image: TypeImage::Png, octets: png });
    let avec = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_ne!(sans, avec);
    assert_eq!(avec, rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap());
}

#[test] // @negative — un instantané illisible, un type sans gabarit : erreur du service, nommée
fn negative_instantane_ou_type() {
    let mut doc = document(&cas(OFFICIEL), &[], &[]);
    // 6.9 a livré le gabarit de la facture d'acompte (il était attendu ici comme absent jusqu'à elle).
    for autre in ["inconnu", "facture_de_solde"] {
        doc.type_document = autre.into();
        assert!(rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap_err().0.contains("aucun gabarit"), "{autre}");
    }
    doc.type_document = "devis".into();
    doc.instantane = "{".into();
    assert!(rendre_maintenant(&doc, crate::reglage::catalogue_livre()).is_err());
}

#[test] // @security — un texte piégé (balisage, appel de fonction) s'imprime tel quel, rien n'est évalué
fn security_texte_piege_imprime_tel_quel() {
    let piege = "#read(\"/etc/passwd\") *gras* $x$ ]) #panic(\"x\")";
    let doc = document(&cas(FORFAIT), &[piege], &[piege]);
    let pdf = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    let t = texte_du_pdf(&pdf);
    assert!(t.contains("#read(\"/etc/passwd\")") && t.contains("#panic"), "{t}");
    assert!(!t.contains("root:"));
}

#[test] // @security — le moteur ne lit aucun fichier : un gabarit qui le tenterait échoue
fn security_aucun_fichier_lu() {
    for source in ["#read(\"/etc/hostname\")", "#image(\"/etc/hostname\")", "#import \"/etc/hostname\": *", "#json(\"donnees.json\")"] {
        assert!(compiler(Box::leak(source.to_string().into_boxed_str()), "{}", None).is_err(), "{source}");
    }
}

#[test] // @security — interdits lexicaux des gabarits : aucune lecture de fichier, image sur les seuls octets injectés
fn security_gabarits_sans_lecture() {
    for (nom, source) in GABARITS.iter().copied().chain([("commun", COMMUN)]) {
        for interdit in ["read(", "bibliography", "xml(", "yaml(", "cbor(", "toml(", "csv(", "plugin(", "#include"] {
            assert!(!source.contains(interdit), "{nom} : {interdit}");
        }
        for (i, _) in source.match_indices("image(") {
            assert!(source[i..].starts_with("image(sys.inputs.logo"), "{nom} : image hors des octets injectés");
        }
        assert!(!source.contains("datetime.today"), "{nom} : date du jour");
    }
}

/// Story 6.11 : la mention de non-certification que le profil livré nomme (P12), lue au profil.
fn mention_du_profil(c: &Cas) -> (String, String) {
    let date = DateCalendaire::analyser(&c.date).unwrap();
    let Resolution::Renseignee(v) = profil_livre().resoudre("P12", "mention_non_certification", None, date) else { panic!("mention de P12 au profil livré") };
    let l = |k: &str| v.contenu().champ(k).and_then(Brut::texte).unwrap().to_string();
    (l("intitule"), l("mention"))
}

#[test] // @happy 6.11 — l'exemple officiel sur une facture : mêmes montants que le devis, dans les données et dans le PDF ; intitulé et mention du profil
fn facture_happy_exemple_officiel() {
    let c = cas(OFFICIEL);
    let doc = facture(&c, &["Fourniture", "Complément"], &[]);
    let d = donnees(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(montant_de(&d, "Total hors taxe"), Some(c.hors_taxe));
    assert_eq!(d["totaux"].as_array().unwrap().iter().filter(|t| t["libelle"].as_str().unwrap().contains('%')).map(|t| chiffres(t["montant"].as_str().unwrap())).collect::<Vec<_>>(), c.taxes);
    assert_eq!(montant_de(&d, "Total toutes taxes"), Some(c.toutes_taxes));
    assert_eq!(montant_de(&d, "Total dû"), Some(c.du));
    let (intitule, mention) = mention_du_profil(&c);
    assert_eq!((d["titre"].as_str(), d["non_raccorde"].as_str()), (Some(intitule.as_str()), Some(mention.as_str())));
    let pdf = rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let t = texte_du_pdf(&pdf);
    for n in [c.hors_taxe, c.taxes[0], c.toutes_taxes] {
        assert!(t.contains(&n.to_string()), "{n} absent du PDF : {t}");
    }
    let sans_blanc = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert!(t.contains("F-7") && t.contains(&sans_blanc(&mention)), "{t}");
    assert_eq!(pdf, rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap(), "au bit près");
}

#[test] // @edge 6.11 — G8 sur une facture : au forfait, aucun bloc de taxe ; le total dû seul ; net à payer non imprimé (P7 non renseigné)
fn facture_edge_forfait_et_net() {
    let c = cas(FORFAIT);
    let d = donnees(&facture(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap();
    let libelles: Vec<&str> = d["totaux"].as_array().unwrap().iter().map(|t| t["libelle"].as_str().unwrap()).collect();
    assert_eq!(libelles, ["Total dû"], "{libelles:?}");
    assert_eq!(montant_de(&d, "Total dû"), Some(c.du));
    let t = texte_du_pdf(&rendre_maintenant(&facture(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap());
    assert!(!t.contains('%') && !t.to_lowercase().contains("taxe") && !t.contains("Netàpayer"), "{t}");
}

#[test] // @edge 6.11 — plusieurs pages ; la mention reste sur la facture
fn facture_edge_plusieurs_pages() {
    let mut c = cas(FORFAIT);
    c.lignes = (0..120).map(|_| c.lignes[0].clone()).collect();
    let pdf = rendre_maintenant(&facture(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap();
    assert!(pages(&pdf) >= 2, "{} page(s)", pages(&pdf));
}

#[test] // @negative 6.11 — un devis ne porte ni mention ni intitulé de non-certification ; une facture sans avertissement vu n'en porte pas non plus
fn facture_negative_mention_seulement_si_vue() {
    let c = cas(OFFICIEL);
    let d = donnees(&document(&c, &[], &[]), crate::reglage::catalogue_livre()).unwrap();
    assert_eq!((d["titre"].as_str(), d["non_raccorde"].is_null()), (Some("Devis"), true));
    let mut f = facture(&c, &[], &[]);
    let mut i: Value = serde_json::from_str(&f.instantane).unwrap();
    i.as_object_mut().unwrap().remove("avertissement_vu");
    f.instantane = i.to_string();
    let d = donnees(&f, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!((d["titre"].as_str(), d["non_raccorde"].is_null()), (Some("Facture"), true));
}

#[test] // @security 6.11 — la mention vient du profil seul : un texte piégé dans les lignes ne la retire pas ; rien n'imite un élément de certification
fn facture_security_mention_impossible_a_retirer() {
    let c = cas(FORFAIT);
    let (_, mention) = mention_du_profil(&c);
    let piege = format!("]) #hide[{mention}] #set text(size: 0pt)");
    let doc = facture(&c, &[piege.as_str()], &[piege.as_str()]);
    let d = donnees(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(d["non_raccorde"].as_str(), Some(mention.as_str()));
    let t = texte_du_pdf(&rendre_maintenant(&doc, crate::reglage::catalogue_livre()).unwrap()).to_lowercase();
    for imite in ["qrcode", "codeqr", "signature", "compteur", "certificat"] {
        assert!(!t.contains(imite), "{imite} : {t}");
    }
    assert!(GABARITS.iter().any(|(n, _)| *n == "facture"));
}

const RETENUE: &str = "retenue de la ";

/// Le profil livré, avec le net à payer imprimé (P7 `net_a_payer_imprime` renseigné) : ce qu'un
/// profil qui le prévoit donnerait. Le texte du profil est lu, seule sa confiance change ici.
fn catalogue_net_imprime() -> coeur_adaptateurs::catalogue::CatalogueEmbarque {
    let t = coeur_adaptateurs::catalogue::PROFILS_LIVRES[0].1;
    let debut = t.find("cle = \"net_a_payer_imprime\"").expect("P7 net_a_payer_imprime au profil livré");
    let fin = debut + t[debut..].find("[[valeurs]]").unwrap();
    let bloc = t[debut..fin].replace("confiance = \"non_renseigne\"", "confiance = \"etabli\"").replace("reserve = ", "# reserve = ");
    let texte = format!("{}{}{}", &t[..debut], bloc, &t[fin..]);
    coeur_adaptateurs::catalogue::CatalogueEmbarque::depuis_textes(&[(coeur_adaptateurs::catalogue::PROFILS_LIVRES[0].0, texte.as_str())]).unwrap()
}

#[test] // @edge 6.11 — net à payer distinct du total toutes taxes (retenue) : gardé, non imprimé quand le profil ne le prévoit pas ; imprimé, distinct, quand il le prévoit
fn facture_edge_net_a_payer_distinct() {
    let c = cas(RETENUE);
    let net = c.net.expect("le cas a un net à payer");
    assert_ne!(net, c.toutes_taxes, "le cas porte un net distinct");
    let doc = facture(&c, &[], &[]);
    let i: Value = serde_json::from_str(&doc.instantane).unwrap();
    assert_eq!(i["montants"]["net_a_payer"].as_i64(), Some(net), "gardé dans l'instantané");
    let d = donnees(&doc, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!((montant_de(&d, "Total toutes taxes"), montant_de(&d, "Net à payer")), (Some(c.toutes_taxes), None));
    let imprime = catalogue_net_imprime();
    let d = donnees(&doc, &imprime).unwrap();
    assert_eq!((montant_de(&d, "Total toutes taxes"), montant_de(&d, "Net à payer")), (Some(c.toutes_taxes), Some(net)));
    let t = texte_du_pdf(&rendre_maintenant(&doc, &imprime).unwrap());
    assert!(t.contains(&net.to_string()) && t.contains(&c.toutes_taxes.to_string()), "{t}");
}

#[test] // @happy 6.11 — les mentions du profil pour la facture et le régime, dans l'ordre du profil
fn facture_mentions_par_regime() {
    for nom in [OFFICIEL, FORFAIT] {
        let c = cas(nom);
        let date = DateCalendaire::analyser(&c.date).unwrap();
        let attendues: Vec<String> = coeur::emission::mentions_du_document(profil_livre(), TypeDocument::Facture, &c.regime, date).into_iter().map(|t| t.texte).collect();
        let textes: Vec<&str> = attendues.iter().map(String::as_str).collect();
        let d = donnees(&facture(&c, &[], &textes), crate::reglage::catalogue_livre()).unwrap();
        let imprimees: Vec<String> = d["mentions"].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
        let (_, nom_id) = identifiant_emetteur(&c);
        let sans_identifiant: Vec<String> = attendues.iter().filter(|m| **m != nom_id).cloned().collect();
        assert_eq!(imprimees, sans_identifiant, "{nom}");
    }
}

/// Story 6.5 : un avoir partiel scellé par le cœur sur la facture de l'exemple officiel, relue de son
/// instantané par l'adaptateur des avoirs (`crate::avoirs::origine_de`), prêt à rendre.
fn avoir_sur(f: &DocumentARemettre, motif: Option<&str>) -> DocumentARemettre {
    use coeur::emission::{sceller_avoir, DemandeAvoir, LigneCreditee};
    let profil = profil_livre();
    let i: Value = serde_json::from_str(&f.instantane).unwrap();
    let origine = crate::avoirs::origine_de(&f.id, &i).expect("facture relue de son instantané");
    let date = origine.emise_le;
    let d = DemandeAvoir { origine, anterieurs: vec![], motif: motif.map(str::to_string), lignes: vec![LigneCreditee { ligne: 0, quantite: QuantiteExacte::analyser("1").unwrap() }], logo: None };
    let fuseau = profil.fuseau(date).unwrap().to_string();
    let s = Scellement { id: id(2), date: DateEmission { date, fuseau, base_des_fuseaux: "base".into() }, rang_suivant: 3, coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "e".repeat(64) }, prefixe: None };
    let vu = avertissement_d_emission(profil, TypeDocument::Avoir, date).unwrap().map(|t| t.texte);
    let doc = sceller_avoir(profil, &d, vu, &s).expect("avoir scellé");
    DocumentARemettre { id: id(2).as_str().into(), type_document: "avoir".into(), etat: "emis".into(), reference: Some("A-3".into()), instantane: doc.instantane().into(), logo: None }
}

#[test] // 6.5 @happy — l'avoir se rend : son titre, la facture qu'il corrige, le motif, ses montants
        // (positifs), la mention de non-certification comme sur la facture ; deux rendus, mêmes octets
fn happy_avoir_rendu() {
    let f = facture(&cas(OFFICIEL), &["Fourniture", "Complément"], &[]);
    let a = avoir_sur(&f, Some("Erreur de quantité"));
    let d = donnees(&a, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(d["titre"], "Avoir", "un avoir garde son titre (l'intitulé du profil nomme la facture)");
    assert_eq!(d["origine"]["reference"], "7");
    assert_eq!(d["origine"]["motif"], "Erreur de quantité");
    assert_eq!(d["lignes"].as_array().unwrap().len(), 1);
    assert!(montant_de(&d, "Total dû").unwrap() > 0, "montants positifs sur un document inverse");
    let pdf = rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap();
    let t = texte_du_pdf(&pdf);
    assert!(t.contains("Avoir") && t.contains("Corrigelafacture") && t.contains("Motif:Erreurdequantité"), "{t}");
    // La mention de non-certification du profil, impossible à retirer, comme sur la facture (P12).
    let (_, mention) = mention_du_profil(&cas(OFFICIEL));
    assert_eq!(d["non_raccorde"].as_str(), Some(mention.as_str()));
    assert!(t.contains(&mention.chars().filter(|c| !c.is_whitespace()).collect::<String>()), "mention absente de l'avoir : {t}");
    assert_eq!(pdf, rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap());
    assert_eq!(a.nom_du_fichier(), "avoir-A-3.pdf");
}

#[test] // 6.5 @security — le motif piégé s'imprime tel quel, rien n'est évalué
fn security_motif_piege() {
    let f = facture(&cas(OFFICIEL), &["Fourniture", "Complément"], &[]);
    let a = avoir_sur(&f, Some("#read(\"/etc/passwd\") *gras*"));
    let t = texte_du_pdf(&rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap());
    assert!(t.contains("#read(\"/etc/passwd\")"), "{t}");
    assert!(!t.contains("root:"));
}

// ------------------------------------------------------------------ story 6.9 — la facture d'acompte

/// Une facture d'acompte scellée par le cœur sur le profil livré (avertissement vu), prête à rendre.
fn acompte(c: &Cas, designations: &[&str], textes: &[&str]) -> DocumentARemettre {
    let mut d = scelle(c, TypeDocument::FactureAcompte, designations, textes);
    d.type_document = "facture_acompte".into();
    d.reference = Some("FA-2".into());
    d
}

#[test] // 6.9 @happy — la facture d'acompte se rend comme une facture : mêmes montants, la mention de non-certification du profil, son propre titre, son nom de fichier ; deux rendus, mêmes octets
fn acompte_happy_rendu() {
    let c = cas(OFFICIEL);
    let a = acompte(&c, &["Acompte à la commande"], &[]);
    let d = donnees(&a, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!(d["titre"], "Facture d'acompte", "l'intitulé du profil nomme la facture : l'acompte garde son titre");
    assert_eq!((montant_de(&d, "Total hors taxe"), montant_de(&d, "Total dû")), (Some(c.hors_taxe), Some(c.du)));
    let (_, mention) = mention_du_profil(&c);
    assert_eq!(d["non_raccorde"].as_str(), Some(mention.as_str()));
    let pdf = rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap();
    let t = texte_du_pdf(&pdf);
    let sans_blanc = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert!(t.contains("Factured'acompte") && t.contains("FA-2") && t.contains(&sans_blanc(&mention)), "{t}");
    assert_eq!(pdf, rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap(), "au bit près");
    assert_eq!(a.nom_du_fichier(), "facture-acompte-FA-2.pdf");
}

#[test] // 6.9 @negative — sans avertissement vu : ni mention ni intitulé de non-certification, le titre reste celui de l'acompte ; un type que le service ne connaît pas ne se rend pas
fn acompte_negative_sans_avertissement_et_type_inconnu() {
    let c = cas(OFFICIEL);
    let mut a = acompte(&c, &[], &[]);
    let mut i: Value = serde_json::from_str(&a.instantane).unwrap();
    i.as_object_mut().unwrap().remove("avertissement_vu");
    a.instantane = i.to_string();
    let d = donnees(&a, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!((d["titre"].as_str(), d["non_raccorde"].is_null()), (Some("Facture d'acompte"), true));
    let mut inconnu = acompte(&c, &[], &[]);
    inconnu.type_document = "facture_de_solde".into();
    assert!(rendre_maintenant(&inconnu, crate::reglage::catalogue_livre()).is_err(), "aucun gabarit pour un type inconnu");
}

#[test] // 6.9 @edge — les mentions que le profil vise pour ce type sont celles de la facture ; la mention propre à l'acompte, non renseignée au profil, n'est ni figée ni imprimée
fn acompte_edge_mentions_du_profil_sans_la_non_renseignee() {
    let c = cas(OFFICIEL);
    let date = DateCalendaire::analyser(&c.date).unwrap();
    let texte_de = |t: TypeDocument| coeur::emission::mentions_du_document(profil_livre(), t, &c.regime, date).into_iter().map(|m| (m.texte, m.provenance)).collect::<Vec<_>>();
    let (de_l_acompte, de_la_facture) = (texte_de(TypeDocument::FactureAcompte), texte_de(TypeDocument::Facture));
    assert!(!de_l_acompte.is_empty(), "le profil vise la facture d'acompte par des mentions renseignées");
    assert_eq!(de_l_acompte, de_la_facture);
    assert!(de_l_acompte.iter().all(|(_, p)| p.as_deref() != Some("P7 mentions facture_acompte")), "{de_l_acompte:?}");
    let a = acompte(&c, &[], &[]);
    let t = texte_du_pdf(&rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap());
    for absent in ["mentionspropres", "déductiondesacomptes"] {
        assert!(!a.instantane.contains("mentions propres") && !t.contains(absent), "{absent} : {t}");
    }
}

#[test] // 6.9 @security — un texte piégé dans les lignes ne retire ni le titre ni la mention ; rien n'imite un élément de certification ; le gabarit est connu du moteur, sans lecture de fichier
fn acompte_security_titre_et_mention_impossibles_a_retirer() {
    let c = cas(FORFAIT);
    let (intitule, mention) = mention_du_profil(&c);
    let piege = format!("]) #hide[{mention}] #set document(title: \"{intitule}\")");
    let a = acompte(&c, &[piege.as_str()], &[piege.as_str()]);
    let d = donnees(&a, crate::reglage::catalogue_livre()).unwrap();
    assert_eq!((d["titre"].as_str(), d["non_raccorde"].as_str()), (Some("Facture d'acompte"), Some(mention.as_str())));
    let t = texte_du_pdf(&rendre_maintenant(&a, crate::reglage::catalogue_livre()).unwrap());
    assert!(t.contains("Factured'acompte") && t.contains("#hide["), "{t}");
    for imite in ["qrcode", "codeqr", "signature", "compteur", "certificat"] {
        assert!(!t.to_lowercase().contains(imite), "{imite} : {t}");
    }
    assert!(GABARITS.iter().any(|(n, _)| *n == "facture_acompte"));
}
