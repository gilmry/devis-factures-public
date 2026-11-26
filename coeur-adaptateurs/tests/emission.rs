//! S0.19 — **la suite commune d'émission** (FIS1 par le comportement ; ADR-016, point 8) : la même
//! fonction scelle les documents d'essai sur le profil du Niger puis sur la fixture France, **sans
//! une ligne changée**, contre les valeurs attendues tenues à côté de chaque profil (sections
//! `[[emissions]]`). Aucun littéral de pays ici.
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{
    avertissement_d_emission, etat_initial, mentions_du_document, sceller_complete, ClientEmis, Complements, DateEmission, DemandeEmission, EtatEmission, IdentiteCoeur, LigneEmise, Numero, RefusEmission, Scellement,
    TypeDocument, VERSION_DU_COEUR,
};
use coeur::profil::{lire_toml, Brut, Profil, Resolution};
use coeur_adaptateurs::catalogue::PROFILS_LIVRES;

fn jeux() -> Vec<(&'static str, &'static str)> {
    vec![
        (PROFILS_LIVRES[0].1, include_str!("../../profils/ne.attendus.toml")),
        (include_str!("../../profils/fixtures/fr.toml"), include_str!("../../profils/fixtures/fr.attendus.toml")),
    ]
}

fn texte<'a>(b: &'a Brut, k: &str) -> &'a str {
    b.champ(k).and_then(Brut::texte).unwrap_or_else(|| panic!("champ {k} absent"))
}

fn id(n: u32) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

fn demande(profil: &Profil, cas: &Brut, date: DateCalendaire) -> DemandeEmission {
    let monnaie = profil.monnaie(date).unwrap();
    let lignes = cas.champ("lignes").and_then(Brut::liste).unwrap().iter().enumerate().map(|(i, l)| LigneEmise {
        designation: format!("Ligne d'essai {}", i + 1),
        saisie: LigneSaisie {
            prix_unitaire: Montant::nouveau(l.champ("prix").and_then(Brut::entier).unwrap(), monnaie.clone()).unwrap(),
            quantite: QuantiteExacte::analyser(texte(l, "quantite")).unwrap(),
            remise: None,
            traitement: texte(l, "traitement").into(),
            operation: None,
        },
    }).collect();
    DemandeEmission {
        type_document: TypeDocument::lire(texte(cas, "type")).expect("type du socle"),
        parties: Parties {
            regime: texte(cas, "regime").into(),
            identifiants_client: cas.champ("identifiants_client").and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect(),
            ..Default::default()
        },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: Some(ClientEmis { id: id(99), champs: vec![("nom".into(), "Client d'essai".into())] }),
        lignes,
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

/// Story 6.10 : le service scelle **après** avoir montré l'avertissement que le profil exige (s'il en
/// exige un) ; la règle elle-même est éprouvée plus bas, sur les deux profils.
fn sceller(profil: &Profil, dm: &DemandeEmission, s: &Scellement) -> Result<coeur::emission::DocumentEmis, RefusEmission> {
    let vu = avertissement_d_emission(profil, dm.type_document, s.date.date).ok().flatten().map(|t| t.texte);
    sceller_complete(profil, dm, &Complements { avertissement_vu: vu, ..Default::default() }, s)
}

fn scellement(profil: &Profil, date: DateCalendaire) -> Scellement {
    Scellement {
        id: id(1),
        date: DateEmission { date, fuseau: profil.fuseau(date).expect("P14").into(), base_des_fuseaux: "base d'essai".into() },
        rang_suivant: 1,
        coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) },
        prefixe: None,
    }
}

/// Joue les émissions d'un jeu ; rend un écart par valeur fausse (vide : le profil passe).
fn jouer(profil_texte: &str, attendus_texte: &str) -> (Vec<String>, usize) {
    let profil = Profil::depuis_texte(profil_texte).unwrap();
    let attendus = lire_toml(attendus_texte).unwrap();
    let code = profil.code().to_string();
    let cas = attendus.champ("emissions").and_then(Brut::liste).expect("au moins une émission attendue");
    let mut ecarts = Vec::new();
    for c in cas {
        let nom = texte(c, "nom");
        let date = DateCalendaire::analyser(texte(c, "date")).unwrap();
        let r = sceller(&profil, &demande(&profil, c, date), &scellement(&profil, date));
        let attendu = texte(c, "attendu");
        match (attendu, &r) {
            ("refus_type_non_offert", Err(RefusEmission::TypeNonOffert(_))) => continue,
            ("emis", Ok(doc)) => {
                let mut ecart = |quoi: &str, a: String, o: String| {
                    if a != o {
                        ecarts.push(format!("profil {code}, « {nom} », {quoi} : attendu {a}, obtenu {o}"));
                    }
                };
                let n = c.champ("attendu_numero").unwrap();
                ecart("numéro", format!("{:?}", Some(Numero { serie: texte(n, "serie").into(), rang: n.champ("rang").and_then(Brut::entier).unwrap() as u64 })), format!("{:?}", doc.numero()));
                ecart("conservation", format!("{:?}", c.champ("attendu_conservation_mois").and_then(Brut::entier)), format!("{:?}", doc.conservation_mois().map(i64::from)));
                ecart("total dû", format!("{:?}", c.champ("attendu_total_du").and_then(Brut::entier)), format!("{:?}", doc.total_du()));
                ecart("état", "Emis".into(), format!("{:?}", doc.etat()));
                ecart("émis le", date.to_string(), doc.emis_le().to_string());
                ecart("fuseau dans l'instantané", "true".into(), doc.instantane().contains(&format!("\"fuseau\":\"{}\"", profil.fuseau(date).unwrap())).to_string());
            }
            _ => ecarts.push(format!("profil {code}, « {nom} » : attendu {attendu}, obtenu {r:?}")),
        }
    }
    (ecarts, cas.len())
}

#[test] // @happy — la même suite d'émission passe sur les deux profils, contre leurs valeurs attendues
fn happy_suite_commune_d_emission_sur_les_deux_profils() {
    let mut tous = Vec::new();
    for (p, a) in jeux() {
        let (e, n) = jouer(p, a);
        assert!(n >= 2, "au moins deux émissions par profil");
        tous.extend(e);
    }
    assert!(tous.is_empty(), "{}", tous.join("\n"));
}

#[test] // @negative — une valeur attendue faussée est vue (la suite ne passe pas à vide)
fn negative_valeur_attendue_faussee() {
    let (p, a) = jeux()[0];
    let (e, _) = jouer(p, &a.replacen("attendu_conservation_mois = 120", "attendu_conservation_mois = 121", 1));
    assert_eq!(e.len(), 1, "{e:?}");
}

#[test] // @edge — aucun profil livré n'atteint « en attente de certification » (dispositif non raccordé)
fn edge_aucun_profil_livre_en_attente_de_certification() {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    for (_, texte) in PROFILS_LIVRES {
        let p = Profil::depuis_texte(texte).unwrap();
        for t in TypeDocument::TOUS {
            assert_eq!(etat_initial(&p, t, jour), EtatEmission::Emis, "profil {} type {}", p.code(), t.cle());
        }
    }
}

#[test] // @security — l'instantané porte la version et l'empreinte du cœur, l'empreinte du profil, et
        // reste identique après une révision du profil (rien n'y est relu ailleurs, G4)
fn security_instantane_independant_d_une_revision() {
    let (p, a) = jeux()[0];
    let profil = Profil::depuis_texte(p).unwrap();
    let cas = &lire_toml(a).unwrap().champ("emissions").and_then(Brut::liste).unwrap()[0].clone();
    let date = DateCalendaire::analyser(texte(cas, "date")).unwrap();
    let doc = sceller(&profil, &demande(&profil, cas, date), &scellement(&profil, date)).unwrap();
    assert!(doc.instantane().contains(&format!("\"empreinte\":\"{}\"", profil.empreinte())));
    assert!(doc.instantane().contains(&format!("\"version\":\"{VERSION_DU_COEUR}\"")));
    let fige = doc.clone();
    // La révision lue du profil livré, et la suivante (elle monte à chaque révision publiée).
    let r = profil.revision();
    let revise = Profil::depuis_texte(&p.replacen(&format!("revision = {r}"), &format!("revision = {}", r + 1), 1)).unwrap();
    assert_ne!(revise.empreinte(), profil.empreinte());
    // La même demande scellée sous le profil révisé porte la révision et l'empreinte nouvelles ; le
    // document déjà scellé n'en a rien reçu (la relecture en base : adaptateurs/tests/emission.rs).
    let apres = sceller(&revise, &demande(&revise, cas, date), &scellement(&revise, date)).unwrap();
    assert_ne!(apres.instantane(), doc.instantane());
    assert!(apres.instantane().contains(&format!("\"empreinte\":\"{}\"", revise.empreinte())));
    assert_eq!((doc.profil_revision(), apres.profil_revision()), (r, r + 1));
    assert_eq!(doc, fige);
}

#[test] // @happy — E89 levé (« exonéré ») : chaque émission attendue, ses mentions prises du lecteur des
        // mentions (type, régime, date), se scelle ; dont une facture d'un régime qui ne facture pas la
        // taxe (au forfait, le lecteur ne rend plus « le cas échéant « exonéré » »)
fn happy_document_bati_sur_le_lecteur_des_mentions_se_scelle() {
    let mut sans_taxe = 0;
    for (p, a) in jeux() {
        let profil = Profil::depuis_texte(p).unwrap();
        let attendus = lire_toml(a).unwrap();
        for c in attendus.champ("emissions").and_then(Brut::liste).unwrap() {
            if texte(c, "attendu") != "emis" {
                continue;
            }
            let date = DateCalendaire::analyser(texte(c, "date")).unwrap();
            let mut dm = demande(&profil, c, date);
            let regime = dm.parties.regime.clone();
            let mentions = mentions_du_document(&profil, dm.type_document, &regime, date);
            let facture_taxe = match profil.resoudre("P3", "regime", Some(&regime), date) {
                Resolution::Renseignee(v) => v.contenu().champ("facture_taxe").and_then(Brut::booleen),
                Resolution::NonRenseignee(_) => None,
            };
            if facture_taxe == Some(false) && !mentions.is_empty() {
                sans_taxe += 1;
            }
            dm.textes.extend(mentions);
            let r = sceller(&profil, &dm, &scellement(&profil, date));
            assert!(r.is_ok(), "profil {}, « {} » : {:?}", profil.code(), texte(c, "nom"), r.err());
        }
    }
    assert!(sans_taxe >= 1, "au moins un document d'un régime sans taxe, avec ses mentions");
}

#[test] // 6.10 @happy @negative — sur les deux profils, sans une ligne changée : une facture ne s'émet
        // qu'avec l'avertissement du profil vu, mot pour mot ; l'instantané le garde ; un devis n'en a
        // aucun ; l'appel direct est refusé, nommé
fn avertissement_sur_les_deux_profils() {
    for (p, a) in jeux() {
        let profil = Profil::depuis_texte(p).unwrap();
        let attendus = lire_toml(a).unwrap();
        for c in attendus.champ("emissions").and_then(Brut::liste).unwrap() {
            if texte(c, "attendu") != "emis" {
                continue;
            }
            let date = DateCalendaire::analyser(texte(c, "date")).unwrap();
            let dm = demande(&profil, c, date);
            let exige = avertissement_d_emission(&profil, dm.type_document, date).unwrap();
            let direct = sceller_complete(&profil, &dm, &Complements::default(), &scellement(&profil, date));
            match (dm.type_document, exige) {
                (TypeDocument::Devis, None) => assert!(!direct.unwrap().instantane().contains("avertissement")),
                (TypeDocument::Devis, Some(_)) => panic!("profil {} : un devis ne porte aucun avertissement", profil.code()),
                (t, Some(a)) => {
                    assert_eq!(direct.unwrap_err(), RefusEmission::AvertissementNonVu(t.cle().into()), "profil {}", profil.code());
                    let doc = sceller(&profil, &dm, &scellement(&profil, date)).unwrap();
                    assert!(doc.instantane().contains("\"avertissement_vu\":{\"texte\":"), "profil {}", profil.code());
                    assert_eq!(a.provenance.as_deref(), Some(coeur::emission::PROVENANCE_AVERTISSEMENT));
                }
                (t, None) => panic!("profil {}, {} : dispositif requis, non raccordé, sans avertissement", profil.code(), t.cle()),
            }
        }
    }
}

#[test] // 6.10 @edge — fixture avant et après la date d'obligation de son dispositif (la première
        // catégorie obligée) : avant, rien n'est montré ni exigé ; à sa date, l'avertissement est exigé
fn avertissement_fixture_avant_et_apres_l_obligation() {
    let profil = Profil::depuis_texte(jeux()[1].0).unwrap();
    let premiere = profil
        .ids("P12", "obligation")
        .into_iter()
        .flat_map(|id| profil.emplacement("P12", "obligation", Some(id)))
        .filter_map(|v| v.datation().en_vigueur_du)
        .min()
        .expect("la fixture date son obligation");
    // Un an avant la première date (le cœur ne fait pas de calcul de dates hors de l'horloge).
    let veille = DateCalendaire::analyser(&format!("{}-{:02}-{:02}", premiere.annee() - 1, premiere.mois(), premiere.jour())).unwrap();
    for t in [TypeDocument::Facture, TypeDocument::Avoir] {
        assert_eq!(avertissement_d_emission(&profil, t, veille).unwrap(), None, "{}", t.cle());
        assert!(avertissement_d_emission(&profil, t, premiere).unwrap().is_some(), "{}", t.cle());
    }
}

#[test] // 6.10 @security — aucun profil livré n'est muet : chacun dont le dispositif est requis, non
        // raccordé, porte son texte (sinon toute facture serait refusée, jamais émise sans avertir)
fn avertissement_profils_livres_jamais_muets() {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    for (_, texte) in PROFILS_LIVRES {
        let p = Profil::depuis_texte(texte).unwrap();
        for t in [TypeDocument::Facture, TypeDocument::FactureAcompte, TypeDocument::Avoir] {
            assert!(avertissement_d_emission(&p, t, jour).is_ok(), "profil {} type {}", p.code(), t.cle());
        }
    }
}
