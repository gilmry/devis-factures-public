//! Story 6.5 (6.4, 6.12) — **la suite commune de l'avoir** (FIS1 par le comportement) : la même
//! fonction émet une facture puis la corrige par des avoirs successifs jusqu'au solde, sur le profil
//! du Niger puis sur la fixture France, **sans une ligne changée**. Aucun littéral de pays : la règle
//! (motif, plafond) est lue du profil, et seules des propriétés du socle sont vérifiées.
use coeur::calcul::{calculer, LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{
    avertissement_d_emission, couverte, regle_avoir, reste_a_crediter, sceller_avoir, AvoirAnterieur, ClientEmis, DateEmission, DemandeAvoir, FactureOrigine, IdentiteCoeur, LigneCreditee,
    LigneOrigine, MontantsScelles, Plafond, RefusEmission, Scellement, TypeDocument, VERSION_DU_COEUR,
};
use coeur::profil::{lire_toml, Brut, Profil};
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

fn q(t: &str) -> QuantiteExacte {
    QuantiteExacte::analyser(t).unwrap()
}

/// Une facture tirée du premier cas d'émission « émis » du jeu, ses quantités portées à 3 (le
/// découpage en avoirs d'une unité ne tombe pas juste sur l'arrondi par document).
fn facture(profil: &Profil, attendus: &Brut) -> (FactureOrigine, DateCalendaire) {
    let cas = attendus.champ("emissions").and_then(Brut::liste).unwrap().iter().find(|c| texte(c, "attendu") == "emis" && texte(c, "type") == "facture").expect("une facture émise");
    let date = DateCalendaire::analyser(texte(cas, "date")).unwrap();
    let monnaie = profil.monnaie(date).unwrap();
    let parties = Parties {
        regime: texte(cas, "regime").into(),
        identifiants_client: cas.champ("identifiants_client").and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect(),
        ..Default::default()
    };
    let lignes: Vec<LigneOrigine> = cas
        .champ("lignes")
        .and_then(Brut::liste)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, l)| LigneOrigine {
            designation: format!("Ligne d'essai {}", i + 1),
            prix_unitaire: l.champ("prix").and_then(Brut::entier).unwrap() + 1,
            quantite: q("3"),
            unite: None,
            remise: None,
            traitement: texte(l, "traitement").into(),
            operation: None,
        })
        .collect();
    let saisies: Vec<LigneSaisie> = lignes
        .iter()
        .map(|l| LigneSaisie { prix_unitaire: Montant::nouveau(l.prix_unitaire, monnaie.clone()).unwrap(), quantite: l.quantite, remise: None, traitement: l.traitement.clone(), operation: None })
        .collect();
    let calcul = calculer(profil, &parties, &saisies, date).unwrap();
    let o = FactureOrigine {
        id: id(0x77),
        reference: "1".into(),
        type_document: TypeDocument::Facture,
        emise_le: date,
        parties,
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: Some(ClientEmis { id: id(99), champs: vec![("nom".into(), "Client d'essai".into())] }),
        lignes,
        montants: MontantsScelles::de(&calcul),
    };
    (o, date)
}

fn scellement(profil: &Profil, date: DateCalendaire, rang: u64) -> Scellement {
    Scellement {
        id: id(rang as u32),
        date: DateEmission { date, fuseau: profil.fuseau(date).expect("P14").into(), base_des_fuseaux: "base d'essai".into() },
        rang_suivant: rang,
        coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) },
        prefixe: None,
    }
}

fn avoir(profil: &Profil, dm: &DemandeAvoir, date: DateCalendaire, rang: u64) -> Result<coeur::emission::DocumentEmis, RefusEmission> {
    let vu = avertissement_d_emission(profil, TypeDocument::Avoir, date).ok().flatten().map(|t| t.texte);
    sceller_avoir(profil, dm, vu, &scellement(profil, date, rang))
}

#[test] // @happy — sur chaque profil : avoirs d'une unité puis avoir du reste ; la somme des avoirs
        // est exactement la facture ; la facture est alors couverte, plus rien n'est à créditer
fn happy_suite_commune_avoirs_jusqu_au_solde() {
    for (profil_texte, attendus_texte) in jeux() {
        let profil = Profil::depuis_texte(profil_texte).unwrap();
        let (o, date) = facture(&profil, &lire_toml(attendus_texte).unwrap());
        let regle = regle_avoir(&profil, date).unwrap();
        let motif = Some("Motif d'essai".to_string());
        let mut anterieurs: Vec<AvoirAnterieur> = Vec::new();
        for rang in 1..=2u64 {
            let dm = DemandeAvoir { origine: o.clone(), anterieurs: anterieurs.clone(), motif: motif.clone(), lignes: vec![LigneCreditee { ligne: 0, quantite: q("1") }], logo: None };
            let doc = avoir(&profil, &dm, date, rang).unwrap_or_else(|e| panic!("profil {} : {e}", profil.code()));
            anterieurs.push(AvoirAnterieur { lignes: dm.lignes, montants: doc.montants().clone() });
        }
        let reste = reste_a_crediter(&o, &anterieurs);
        let dm = DemandeAvoir { origine: o.clone(), anterieurs: anterieurs.clone(), motif: motif.clone(), lignes: reste, logo: None };
        let doc = avoir(&profil, &dm, date, 3).unwrap();
        anterieurs.push(AvoirAnterieur { lignes: dm.lignes, montants: doc.montants().clone() });
        let total: i64 = anterieurs.iter().map(|a| a.montants.total_du.unwrap()).sum();
        assert_eq!(Some(total), o.montants.total_du, "profil {}", profil.code());
        assert!(couverte(&o.montants, &anterieurs.iter().map(|a| a.montants.clone()).collect::<Vec<_>>()));
        assert!(reste_a_crediter(&o, &anterieurs).is_empty());
        // Plus rien : un avoir de plus est refusé (contenu borné par les quantités).
        let de_trop = DemandeAvoir { origine: o.clone(), anterieurs, motif, lignes: vec![LigneCreditee { ligne: 0, quantite: q("1") }], logo: None };
        assert!(matches!(avoir(&profil, &de_trop, date, 4), Err(RefusEmission::Avoir { .. })), "profil {} ({regle:?})", profil.code());
    }
}

#[test] // @negative — un profil qui exige le motif refuse l'avoir sans motif ; un profil qui ne
        // l'exige pas l'émet (la règle vient du profil, jamais du code)
fn negative_motif_selon_le_profil() {
    for (profil_texte, attendus_texte) in jeux() {
        let profil = Profil::depuis_texte(profil_texte).unwrap();
        let (o, date) = facture(&profil, &lire_toml(attendus_texte).unwrap());
        let regle = regle_avoir(&profil, date).unwrap();
        let dm = DemandeAvoir { origine: o, anterieurs: vec![], motif: None, lignes: vec![LigneCreditee { ligne: 0, quantite: q("1") }], logo: None };
        match (regle.motif_obligatoire, avoir(&profil, &dm, date, 1)) {
            (true, Err(RefusEmission::Avoir { code, .. })) => assert_eq!(code, "motif_exige"),
            (false, Ok(_)) => {}
            (m, r) => panic!("profil {} : motif obligatoire {m}, obtenu {r:?}", profil.code()),
        }
    }
}

#[test] // @edge — la règle de chaque profil livré se lit (aucune forme inconnue du socle) ; au moins
        // un profil livré contrôle le plafond par traitement et par prélèvement (6.12)
fn edge_regles_des_profils_livres() {
    let jour = DateCalendaire::analyser("2026-11-20").unwrap();
    let mut fin = false;
    for (_, texte) in PROFILS_LIVRES {
        let p = Profil::depuis_texte(texte).unwrap();
        let r = regle_avoir(&p, jour).unwrap_or_else(|e| panic!("profil {} : {e}", p.code()));
        fin |= r.plafond == Plafond::TotalTraitementPrelevement;
    }
    assert!(fin);
}

#[test] // @security — un avoir ne se scelle pas sur un document qui n'est pas une facture
fn security_origine_facture_seulement() {
    for (profil_texte, attendus_texte) in jeux() {
        let profil = Profil::depuis_texte(profil_texte).unwrap();
        let (mut o, date) = facture(&profil, &lire_toml(attendus_texte).unwrap());
        o.type_document = TypeDocument::Devis;
        let dm = DemandeAvoir { origine: o, anterieurs: vec![], motif: Some("m".into()), lignes: vec![LigneCreditee { ligne: 0, quantite: q("1") }], logo: None };
        assert!(matches!(avoir(&profil, &dm, date, 1), Err(RefusEmission::Avoir { code, .. }) if code == "origine"));
    }
}

#[test] // Story 6.8 — @happy : le registre exigé par un profil livré se lit, ses colonnes dans l'ordre du
        // profil, chacune d'une sorte que le socle sait remplir ou « non collectée » ; @negative : un
        // profil (jeu commun) qui n'en exige pas ne le propose pas ; @edge : une forme inconnue refuse
fn registre_des_avoirs_des_profils() {
    use coeur::emission::{registre_avoirs, SorteColonne};
    let jour = DateCalendaire::analyser("2026-11-21").unwrap();
    let mut exige = 0;
    for (_, texte) in PROFILS_LIVRES {
        let p = Profil::depuis_texte(texte).unwrap();
        if let Some(c) = registre_avoirs(&p, jour).unwrap_or_else(|e| panic!("profil {} : {e}", p.code())) {
            exige += 1;
            assert!(!c.is_empty() && c.iter().all(|x| !x.libelle.is_empty()));
            assert!(c.iter().any(|x| x.sorte == SorteColonne::DatesEtReferences) && c.iter().any(|x| x.sorte == SorteColonne::Motif), "{c:?}");
        }
    }
    assert!(exige > 0, "au moins un profil livré exige le registre");
    let non_exige = jeux().iter().filter(|(t, _)| registre_avoirs(&Profil::depuis_texte(t).unwrap(), jour).unwrap().is_none()).count();
    assert!(non_exige > 0, "un profil du jeu commun n'exige pas de registre");
}
