//! Montants d'un brouillon (stories 4.6 et 4.11) : **la même suite**, sur le profil livré et sur la
//! fixture, sans une ligne changée, **contre les valeurs attendues tenues à côté de chaque profil**
//! (`profils/*.attendus.toml`, dont l'exemple officiel retenu pour le profil livré), rejouées ici à
//! travers l'application (`chiffrage::chiffrer` : brouillon, règle du compte, parties), et non plus
//! seulement à travers le cœur (S0.16). Aucune valeur d'un pays n'est écrite ici (FIS1) : régimes,
//! traitements, déclarations, qualités et montants viennent des fichiers.
use application::chiffrage::{chiffrer, regle_pour, PartieClient};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::profil::{lire_toml, Brut, Profil};
use coeur_adaptateurs::catalogue::PROFILS_LIVRES;
use domaine::devis::{BrouillonDeDevis, Exclusion, LigneDevis, MontantDeLigne};
use domaine::reglage::ReglageFiscal;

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

/// Un cas des valeurs attendues : le brouillon, le réglage, le client, la date.
struct Cas {
    nom: String,
    date: DateCalendaire,
    reglage: ReglageFiscal,
    client: PartieClient,
    brouillon: BrouillonDeDevis,
}

fn cas(p: &Profil, c: &Brut) -> Cas {
    let date = DateCalendaire::analyser(c.champ("date").and_then(Brut::texte).unwrap()).unwrap();
    let code = p.monnaie(date).unwrap().code().to_string();
    let lignes = c.champ("lignes").and_then(Brut::liste).unwrap().iter().enumerate().map(|(i, l)| {
        let m = |n: i64| MontantDeLigne::relu(n, code.clone());
        LigneDevis::relue(format!("Ligne {}", i + 1), QuantiteExacte::analyser(l.champ("quantite").and_then(Brut::texte).unwrap()).unwrap(), None)
            .avec_prix(entier(l.champ("prix")).map(m), entier(l.champ("remise")).map(m))
            .avec_traitement(l.champ("traitement").and_then(Brut::texte).map(str::to_string), l.champ("operation").and_then(Brut::texte).map(str::to_string))
    });
    Cas {
        nom: c.champ("nom").and_then(Brut::texte).unwrap_or("?").into(),
        date,
        reglage: ReglageFiscal::relu(p.code().into(), c.champ("regime").and_then(Brut::texte).unwrap().into(), textes(c.champ("declarations"))),
        client: PartieClient { qualites: textes(c.champ("qualites")), identifiants: textes(c.champ("identifiants_client")) },
        // S4V1-E22 : les exclusions déclarées du cas, gardées avec le brouillon, retirent le prélèvement visé.
        brouillon: BrouillonDeDevis::relu(None, lignes.collect(), None, None, None).avec_exclusions(
            c.champ("exclusions").and_then(Brut::liste).unwrap_or(&[]).iter().map(|e| Exclusion {
                prelevement: e.champ("prelevement").and_then(Brut::texte).unwrap().into(),
                sorte: e.champ("sorte").and_then(Brut::texte).unwrap().into(),
                motif: "Motif d'essai".into(),
            }).collect(),
        ),
    }
}

/// Joue chaque cas d'un jeu à travers l'application ; rend un écart par étape fausse.
fn jouer(profil_texte: &str, attendus_texte: &str) -> (usize, Vec<String>) {
    let p = Profil::depuis_texte(profil_texte).unwrap();
    let attendus = lire_toml(attendus_texte).unwrap();
    let mut ecarts = Vec::new();
    let liste = attendus.champ("cas").and_then(Brut::liste).unwrap();
    for c in liste {
        let k = cas(&p, c);
        let mut ecart = |etape: &str, attendu: String, obtenu: String| {
            if attendu != obtenu {
                ecarts.push(format!("profil {}, cas « {} », {etape} : attendu {attendu}, obtenu {obtenu}", p.code(), k.nom));
            }
        };
        let regle = regle_pour(&p, k.reglage.regime(), k.date).expect("règle du régime");
        let ch = chiffrer(&p, &k.reglage, &regle, &k.brouillon, &k.client, k.date);
        let Some(m) = ch.montants else {
            ecart("calcul", "des montants".into(), format!("{:?}", ch.manquants));
            continue;
        };
        let liste_entiers = |b: Option<&Brut>| b.and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(Brut::entier).collect::<Vec<_>>();
        ecart("nets", format!("{:?}", liste_entiers(c.champ("attendu_nets"))), format!("{:?}", m.nets));
        ecart("total hors taxe", format!("{:?}", entier(c.champ("attendu_total_hors_taxe"))), format!("{:?}", Some(m.total_hors_taxe)));
        let taxes: Vec<(String, i64, Option<i64>)> = c.champ("attendu_taxes").and_then(Brut::liste).unwrap_or(&[]).iter()
            .map(|t| (t.champ("traitement").and_then(Brut::texte).unwrap().to_string(), entier(t.champ("base")).unwrap(), entier(t.champ("taxe"))))
            .collect();
        ecart("taxes", format!("{taxes:?}"), format!("{:?}", m.taxes.iter().map(|t| (t.traitement.clone(), t.base, t.taxe)).collect::<Vec<_>>()));
        ecart("total toutes taxes", format!("{:?}", entier(c.champ("attendu_total_toutes_taxes"))), format!("{:?}", m.total_toutes_taxes));
        let prelevements = |nom: &str| -> Vec<(String, i64)> {
            c.champ(nom).and_then(Brut::liste).unwrap_or(&[]).iter().map(|x| (x.champ("id").and_then(Brut::texte).unwrap_or("?").to_string(), entier(x.champ("montant")).unwrap_or(-1))).collect()
        };
        ecart("ajoutés au dû", format!("{:?}", prelevements("attendu_ajoutes")), format!("{:?}", m.ajoutes_au_du.iter().map(|x| (x.id.clone(), x.montant)).collect::<Vec<_>>()));
        ecart("total dû", format!("{:?}", entier(c.champ("attendu_total_du"))), format!("{:?}", m.total_du));
        ecart("retenues", format!("{:?}", prelevements("attendu_retenues")), format!("{:?}", m.retenues.iter().map(|x| (x.id.clone(), x.montant)).collect::<Vec<_>>()));
        let net = match c.champ("attendu_net_a_payer") {
            Some(b) if b.texte() == Some("absent") => None,
            b => entier(b),
        };
        ecart("net à payer", format!("{net:?}"), format!("{:?}", m.net_a_payer));
        // Les libellés viennent du profil (règle du compte), jamais du code.
        for t in &m.taxes {
            ecart("libellé de la taxe", regle.libelle(&t.traitement).unwrap_or("?").to_string(), t.libelle.clone());
        }
    }
    (liste.len(), ecarts)
}

#[test] // 4.6 et 4.11 @happy — la même suite, sur les deux profils, contre leurs valeurs attendues
        // (exemple officiel compris, prélèvement ajouté au dû et retenue du client compris)
fn happy_meme_suite_sur_deux_profils() {
    let mut joues = 0;
    for (profil, attendus) in jeux() {
        let (n, ecarts) = jouer(profil, attendus);
        assert!(ecarts.is_empty(), "{}", ecarts.join("\n"));
        joues += n;
    }
    assert!(joues >= 4, "trop peu de cas joués ({joues})");
}

#[test] // 4.6 @negative — une ligne sans prix, une ligne sans traitement : rien n'est calculé, ce qui
        // manque est dit, ligne par ligne ; un prix dans une autre monnaie : non calculé
fn negative_ce_qui_manque() {
    for (profil, _) in jeux() {
        let p = Profil::depuis_texte(profil).unwrap();
        let date = DateCalendaire::analyser("2026-11-19").unwrap();
        let regime = application::reglage::profil_offert(&p, date).regimes.into_iter().find(|r| regle_pour(&p, &r.id, date).is_some_and(|x| !x.traitements.is_empty())).expect("un régime à choix").id;
        let regle = regle_pour(&p, &regime, date).unwrap();
        let code = regle.monnaie.code.clone();
        let q = QuantiteExacte::analyser("1").unwrap();
        let lignes = vec![
            LigneDevis::relue("Sans prix".into(), q, None).avec_traitement(Some(regle.traitements[0].id.clone()), None),
            LigneDevis::relue("Sans traitement".into(), q, None).avec_prix(Some(MontantDeLigne::relu(100, code)), None),
            LigneDevis::relue("Autre monnaie".into(), q, None).avec_prix(Some(MontantDeLigne::relu(100, "AAA".into())), None).avec_traitement(Some(regle.traitements[0].id.clone()), None),
        ];
        let b = BrouillonDeDevis::relu(None, lignes, None, None, None);
        let ch = chiffrer(&p, &ReglageFiscal::relu(p.code().into(), regime.clone(), vec![]), &regle, &b, &PartieClient::default(), date);
        assert!(ch.montants.is_none(), "{} : calculé malgré ce qui manque", p.code());
        assert_eq!(ch.manquants.len(), 3, "{:?}", ch.manquants);
        assert!(ch.manquants[0].starts_with("Ligne 1 : le prix") && ch.manquants[1].starts_with("Ligne 2 : le traitement") && ch.manquants[2].starts_with("Ligne 3 : le prix n'est pas dans la monnaie"));
    }
}

#[test] // 4.6 @edge @security — un régime qui ne facture pas la taxe : aucune ligne, aucun taux ni aucun
        // montant de taxe (FR-070) ; cinquante lignes ; un brouillon vide : rien ne se calcule
fn edge_regime_sans_taxe_et_bornes() {
    for (profil, _) in jeux() {
        let p = Profil::depuis_texte(profil).unwrap();
        let date = DateCalendaire::analyser("2026-11-19").unwrap();
        for r in application::reglage::profil_offert(&p, date).regimes {
            let regle = regle_pour(&p, &r.id, date).unwrap();
            let t = regle.impose.clone().or_else(|| regle.traitements.first().cloned());
            let Some(t) = t else { continue };
            let lignes: Vec<LigneDevis> = (0..50)
                .map(|i| LigneDevis::relue(format!("L{i}"), QuantiteExacte::analyser("1.5").unwrap(), None).avec_prix(Some(MontantDeLigne::relu(333, regle.monnaie.code.clone())), None).avec_traitement(Some(t.id.clone()), None))
                .collect();
            let b = BrouillonDeDevis::relu(None, lignes, None, None, None);
            let ch = chiffrer(&p, &ReglageFiscal::relu(p.code().into(), r.id.clone(), vec![]), &regle, &b, &PartieClient::default(), date);
            let m = ch.montants.unwrap_or_else(|| panic!("{} {} : {:?}", p.code(), r.id, ch.manquants));
            assert_eq!(m.nets.len(), 50);
            if !regle.facture_taxe {
                assert!(m.taxes.is_empty(), "{} {} : une taxe pour un régime qui ne la facture pas", p.code(), r.id);
            }
            let vide = BrouillonDeDevis::relu(None, vec![], None, None, None);
            assert!(chiffrer(&p, &ReglageFiscal::relu(p.code().into(), r.id.clone(), vec![]), &regle, &vide, &PartieClient::default(), date).montants.is_none());
        }
    }
}
