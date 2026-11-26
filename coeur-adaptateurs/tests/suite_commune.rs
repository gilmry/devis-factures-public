//! S0.16 — **la suite commune** (FIS1, contrôle par le comportement ; ADR-016, point 8) : la même
//! fonction joue la chaîne du socle sur le profil du Niger puis sur la fixture France, **sans une
//! ligne changée**, contre les valeurs attendues tenues à côté de chaque profil. Si elle ne passait
//! que sur un profil, une valeur de pays serait restée dans le code. Aucun littéral de pays ici.
use coeur::calcul::{calculer, ExclusionDeclaree, LigneSaisie, Parties, Provenance, SorteExclusion};
use coeur::commun::{DateCalendaire, Montant, QuantiteExacte};
use coeur::profil::{lire_toml, Brut, Profil};
use coeur_adaptateurs::catalogue::PROFILS_LIVRES;

/// (profil, ses valeurs attendues) : le livré et la fixture.
fn jeux() -> Vec<(&'static str, &'static str)> {
    vec![
        (PROFILS_LIVRES[0].1, include_str!("../../profils/ne.attendus.toml")),
        (include_str!("../../profils/fixtures/fr.toml"), include_str!("../../profils/fixtures/fr.attendus.toml")),
    ]
}

fn entier(b: Option<&Brut>) -> Option<i64> {
    b.and_then(Brut::entier)
}
fn textes(b: Option<&Brut>) -> Vec<String> {
    b.and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect()
}

/// Joue tous les cas d'un jeu ; rend un écart par étape fausse, qui nomme le profil, le cas et
/// l'étape. Une liste vide : le profil passe.
fn jouer(profil_texte: &str, attendus_texte: &str) -> Vec<String> {
    let profil = Profil::depuis_texte(profil_texte).expect("profil valide");
    let attendus = lire_toml(attendus_texte).expect("valeurs attendues lisibles");
    let code = profil.code().to_string();
    let mut ecarts = Vec::new();
    assert_eq!(attendus.champ("attendus").and_then(|a| a.champ("profil")).and_then(Brut::texte), Some(code.as_str()), "attendus d'un autre profil");
    let cas = attendus.champ("cas").and_then(Brut::liste).expect("au moins un cas");
    assert!(!cas.is_empty());
    for c in cas {
        let nom = c.champ("nom").and_then(Brut::texte).unwrap_or("?");
        let mut ecart = |etape: &str, attendu: String, obtenu: String| {
            if attendu != obtenu {
                ecarts.push(format!("profil {code}, cas « {nom} », {etape} : attendu {attendu}, obtenu {obtenu}"));
            }
        };
        let date = DateCalendaire::analyser(c.champ("date").and_then(Brut::texte).unwrap()).unwrap();
        let monnaie = profil.monnaie(date).unwrap();
        let mt = |n: i64| Montant::nouveau(n, monnaie.clone()).unwrap();
        let lignes: Vec<LigneSaisie> = c.champ("lignes").and_then(Brut::liste).unwrap().iter().map(|l| LigneSaisie {
            prix_unitaire: mt(entier(l.champ("prix")).unwrap()),
            quantite: QuantiteExacte::analyser(l.champ("quantite").and_then(Brut::texte).unwrap()).unwrap(),
            remise: entier(l.champ("remise")).map(mt),
            traitement: l.champ("traitement").and_then(Brut::texte).unwrap().into(),
            operation: l.champ("operation").and_then(Brut::texte).map(str::to_string),
        }).collect();
        let parties = Parties {
            regime: c.champ("regime").and_then(Brut::texte).unwrap().into(),
            declarations_emetteur: textes(c.champ("declarations")),
            qualites_client: textes(c.champ("qualites")),
            identifiants_client: textes(c.champ("identifiants_client")),
            // S4V1-E22 : exclusions et dispenses déclarées pour le document (absentes : aucune).
            exclusions: c.champ("exclusions").and_then(Brut::liste).unwrap_or(&[]).iter().map(|e| ExclusionDeclaree {
                prelevement: e.champ("prelevement").and_then(Brut::texte).unwrap().into(),
                sorte: SorteExclusion::depuis_cle(e.champ("sorte").and_then(Brut::texte).unwrap()).expect("sorte connue"),
            }).collect(),
        };
        let r = match calculer(&profil, &parties, &lignes, date) {
            Ok(r) => r,
            Err(e) => {
                ecarts.push(format!("profil {code}, cas « {nom} », chaîne : refus {e}"));
                continue;
            }
        };
        let u = |m: Option<&Montant>| m.map_or("absent".to_string(), |m| m.unites_mineures().to_string());
        let att = |k: &str| match c.champ(k) {
            Some(Brut::Entier(n)) => n.to_string(),
            Some(Brut::Texte(t)) => t.clone(),
            _ => "absent".into(),
        };
        let nets: Vec<String> = c.champ("attendu_nets").and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(Brut::entier).map(|n| n.to_string()).collect();
        ecart("étapes 1 et 2 (nets de ligne)", nets.join(" "), r.nets().iter().map(|m| m.unites_mineures().to_string()).collect::<Vec<_>>().join(" "));
        ecart("étape 3 (total hors taxe)", att("attendu_total_hors_taxe"), u(Some(r.total_hors_taxe())));
        let taxes_att: Vec<String> = c.champ("attendu_taxes").and_then(Brut::liste).unwrap_or(&[]).iter().map(|t| {
            format!("{}:{}:{}", t.champ("traitement").and_then(Brut::texte).unwrap_or(""), entier(t.champ("base")).unwrap_or(-1), entier(t.champ("taxe")).map_or("absent".into(), |n| n.to_string()))
        }).collect();
        let taxes_obt: Vec<String> = r.taxes().iter().map(|t| format!("{}:{}:{}", t.traitement, t.base.unites_mineures(), u(t.taxe.as_ref()))).collect();
        ecart("étape 4 (taxe par traitement)", taxes_att.join(" "), taxes_obt.join(" "));
        ecart("étape 5 (total toutes taxes)", att("attendu_total_toutes_taxes"), u(r.total_toutes_taxes()));
        let prel = |k: &str| -> String {
            c.champ(k).and_then(Brut::liste).unwrap_or(&[]).iter().map(|p| format!("{}:{}:{}", p.champ("id").and_then(Brut::texte).unwrap_or(""), entier(p.champ("assiette")).unwrap_or(-1), entier(p.champ("montant")).unwrap_or(-1))).collect::<Vec<_>>().join(" ")
        };
        let prel_obt = |v: &[coeur::calcul::Prelevement]| v.iter().map(|p| format!("{}:{}:{}", p.id, p.assiette.unites_mineures(), p.montant.unites_mineures())).collect::<Vec<_>>().join(" ");
        ecart("étape 6 (prélèvements ajoutés au dû)", prel("attendu_ajoutes"), prel_obt(r.ajoutes_au_du()));
        ecart("étape 7 (total dû)", att("attendu_total_du"), u(r.total_du()));
        ecart("étape 8 (retenues)", prel("attendu_retenues"), prel_obt(r.retenues()));
        ecart("étape 8 (net à payer attendu)", att("attendu_net_a_payer"), u(r.net_a_payer()));
        ecart("étape 9 (arrondi en espèces)", att("attendu_arrondi_especes"), u(Some(r.arrondi_especes())));
        let arr = c.champ("attendu_arrondi");
        for e in r.arrondi() {
            let obtenu = match e.provenance { Provenance::Profil => "profil", Provenance::DefautDuSocle => "defaut_du_socle" };
            let attendu = arr.and_then(|a| a.champ(e.element)).and_then(Brut::texte).unwrap_or("absent");
            ecart(&format!("arrondi, élément « {} » (profil ou défaut du socle)", e.element), attendu.into(), obtenu.into());
        }
        if !r.non_calcule().is_empty() {
            ecarts.push(format!("profil {code}, cas « {nom} » : étapes non calculées : {:?}", r.non_calcule()));
        }
    }
    ecarts
}

#[test] // @happy — la même suite, sans une ligne changée, passe sur les deux profils
fn happy_la_suite_commune_passe_sur_les_deux_profils() {
    let jeux = jeux();
    assert_eq!(jeux.len(), 2);
    for (profil, attendus) in jeux {
        let ecarts = jouer(profil, attendus);
        assert!(ecarts.is_empty(), "{ecarts:#?}");
    }
}

#[test] // @happy — l'exemple officiel est dans les attendus du profil livré, avec sa source
fn happy_exemple_officiel_present_et_source() {
    let attendus = lire_toml(jeux()[0].1).unwrap();
    let officiels: Vec<&Brut> = attendus.champ("cas").and_then(Brut::liste).unwrap().iter()
        .filter(|c| c.champ("provenance").and_then(Brut::texte) == Some("exemple_officiel")).collect();
    assert_eq!(officiels.len(), 1);
    assert!(officiels[0].champ("source").and_then(Brut::texte).is_some_and(|s| s.contains("compl. 2.1")));
}

#[test] // @negative — une valeur attendue faussée : la suite échoue et nomme le profil et l'étape
fn negative_valeur_attendue_faussee() {
    for (profil, attendus) in jeux() {
        let code = Profil::depuis_texte(profil).unwrap().code().to_string();
        let vrai = lire_toml(attendus).unwrap();
        let premier = vrai.champ("cas").and_then(Brut::liste).unwrap()[0].clone();
        let du = premier.champ("attendu_total_du").and_then(Brut::entier).unwrap();
        let faux = attendus.replacen(&format!("attendu_total_du = {du}"), &format!("attendu_total_du = {}", du + 1), 1);
        let ecarts = jouer(profil, &faux);
        assert_eq!(ecarts.len(), 1, "{ecarts:#?}");
        assert!(ecarts[0].contains(&format!("profil {code}")) && ecarts[0].contains("étape 7"), "{}", ecarts[0]);
    }
}

#[test] // @edge — liste de prélèvements vide (fixture) : jamais de net à payer, jamais de prélèvement
fn edge_un_profil_sans_prelevement() {
    let (profil, _) = jeux()[1];
    let p = Profil::depuis_texte(profil).unwrap();
    assert!(p.ids("P9", "prelevement").is_empty());
}

#[test] // @security — la suite et la chaîne ne lisent aucune valeur ailleurs que dans le profil
fn security_les_attendus_ne_sont_pas_dans_le_profil() {
    // Le jeu d'essai n'est pas une valeur de profil (ADR-016, point 5) : aucun cas dans le profil.
    for (profil, _) in jeux() {
        assert!(!profil.contains("[[cas]]") && !profil.contains("attendu_"));
    }
}

#[test] // @edge — un défaut du socle écrit au profil est bien celui que la chaîne applique
fn edge_defaut_du_socle_ecrit_egal_a_celui_de_la_chaine() {
    use coeur::calcul::{DEFAUT_BASE_TAXE, DEFAUT_MODE, DEFAUT_NIVEAU, DEFAUT_UNITE};
    let elements = [("niveau", "niveau", DEFAUT_NIVEAU), ("unite", "unite", DEFAUT_UNITE), ("base_taxe", "base", DEFAUT_BASE_TAXE), ("mode", "mode", DEFAUT_MODE)];
    let mut vus = 0;
    for (profil, _) in jeux() {
        let p = Profil::depuis_texte(profil).unwrap();
        for (cle, champ, defaut) in elements {
            if let Some(v) = p.defaut_du_socle("P2", cle, None) {
                assert_eq!(v.contenu().champ(champ).and_then(Brut::texte), Some(defaut), "{} P2 {cle}", p.code());
                vus += 1;
            }
        }
    }
    assert!(vus >= 4, "les défauts du socle des deux profils sont lus");
}
