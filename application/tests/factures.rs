//! Story 6.1 — transformer un devis accepté en facture, contre un dépôt en mémoire (le SQL est
//! éprouvé par `adaptateurs/tests/factures.rs`). Le cas d'usage traduit l'issue du dépôt : accepté,
//! le brouillon est né sous l'identifiant de l'écran ; rejoué, le même ; tout autre état, refusé nommé.
use std::collections::HashMap;
use std::sync::Mutex;

use application::factures::{TransformerDevis, CODE_DEJA_CONVERTI, CODE_NON_ACCEPTE};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::envoi::EtatDuDevis;
use domaine::factures::{transformable, Conversion, ConversionsDevis};
use domaine::RepoError;

/// Les devis (compte, id) → (état, brouillon né).
#[derive(Default)]
struct Memoire(Mutex<HashMap<(String, String), (EtatDuDevis, Option<String>)>>);

impl ConversionsDevis for Memoire {
    async fn convertir(&self, compte: &str, devis: &str, facture: &str) -> Result<Conversion, RepoError> {
        let mut m = self.0.lock().unwrap();
        let Some((etat, ne)) = m.get_mut(&(compte.to_string(), devis.to_string())) else { return Ok(Conversion::Absent) };
        if transformable(*etat).is_err() {
            return Ok(match ne {
                Some(id) => Conversion::DejaConvertie(id.clone()),
                None => Conversion::Refusee(*etat),
            });
        }
        *etat = EtatDuDevis::Converti;
        *ne = Some(facture.to_string());
        Ok(Conversion::Convertie)
    }
}

const A: &str = "0190f3a2-7b1c-7d4e-8f00-00000000000a";
const B: &str = "0190f3a2-7b1c-7d4e-8f00-00000000000b";
const DEVIS: &str = "0190f3a2-7b1c-7d4e-8f00-0000000061d0";
const FACTURE: &str = "0190f3a2-7b1c-7d4e-8f00-0000000061f0";
const AUTRE_FACTURE: &str = "0190f3a2-7b1c-7d4e-8f00-0000000061f1";

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn avec(etat: EtatDuDevis) -> Memoire {
    let m = Memoire::default();
    m.0.lock().unwrap().insert((A.into(), DEVIS.into()), (etat, None));
    m
}

#[tokio::test] // @happy — un devis accepté devient un brouillon de facture, sous l'identifiant de l'écran ; le devis est converti
async fn happy_accepte_converti() {
    let m = avec(EtatDuDevis::Accepte);
    let t = TransformerDevis { conversions: &m };
    assert_eq!(t.executer(&ctx(A), DEVIS, FACTURE).await, Ok(FACTURE.to_string()));
    assert_eq!(m.0.lock().unwrap()[&(A.to_string(), DEVIS.to_string())].0, EtatDuDevis::Converti);
}

#[tokio::test] // @negative — brouillon, envoyé (expiré ou non), refusé, annulé : refusé nommé ; déjà converti : refusé autrement
async fn negative_etats_refuses() {
    for e in [EtatDuDevis::Brouillon, EtatDuDevis::Envoye, EtatDuDevis::Refuse, EtatDuDevis::Annule] {
        let m = avec(e);
        let r = TransformerDevis { conversions: &m }.executer(&ctx(A), DEVIS, FACTURE).await;
        assert!(matches!(r, Err(ErreurApplication::Refusee { code: CODE_NON_ACCEPTE, .. })), "{e:?} : {r:?}");
    }
    let m = avec(EtatDuDevis::Accepte);
    let t = TransformerDevis { conversions: &m };
    t.executer(&ctx(A), DEVIS, FACTURE).await.unwrap();
    let r = t.executer(&ctx(A), DEVIS, AUTRE_FACTURE).await;
    assert!(matches!(r, Err(ErreurApplication::Refusee { code: CODE_DEJA_CONVERTI, .. })), "{r:?}");
}

#[tokio::test] // @edge — rejouée avec le même identifiant (double appui, réponse perdue) : le même brouillon, rien de plus ; identifiant mal formé : 400
async fn edge_rejeu_et_identifiant() {
    let m = avec(EtatDuDevis::Accepte);
    let t = TransformerDevis { conversions: &m };
    assert_eq!(t.executer(&ctx(A), DEVIS, FACTURE).await, Ok(FACTURE.to_string()));
    assert_eq!(t.executer(&ctx(A), DEVIS, FACTURE).await, Ok(FACTURE.to_string()));
    assert!(matches!(t.executer(&ctx(A), DEVIS, "42").await, Err(ErreurApplication::Validation(_))));
}

#[tokio::test] // @security — le devis d'un autre compte n'est pas convertible : il répond comme un devis absent
async fn security_devis_d_un_autre() {
    let m = avec(EtatDuDevis::Accepte);
    let t = TransformerDevis { conversions: &m };
    assert_eq!(t.executer(&ctx(B), DEVIS, FACTURE).await, Err(ErreurApplication::Introuvable));
    assert_eq!(t.executer(&ctx(A), "pas-un-uuid", FACTURE).await, Err(ErreurApplication::Introuvable));
    assert_eq!(m.0.lock().unwrap()[&(A.to_string(), DEVIS.to_string())].0, EtatDuDevis::Accepte, "rien n'a changé");
}


// --- Story 6.3 : émettre une facture ------------------------------------------------------------
// Le scellement de la facture est celui du cœur (`sceller_complete`, type « facture ») : on éprouve
// ici, sur le chemin de la facture, **un cas par interdiction de chaque profil livré** (G8), produit
// depuis le profil (aucun littéral de pays) : la facture ne porte jamais l'élément interdit — refus
// nommé quand le contenu le porterait, ou absence quand le régime ne le calcule pas (taxe non
// facturée au régime). Le chemin du service (lectures, avertissement, verrou) est éprouvé par
// `adaptateurs/tests/emission_facture.rs`.
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, interdictions_du_regime, sceller_complete, Complements, DateEmission, DemandeEmission, IdentiteCoeur, LigneEmise, RefusEmission, Scellement, TexteEcrit, TypeDocument, VERSION_DU_COEUR};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use application::chiffrage::regle_pour;

fn facture(p: &Profil, regime: &str, traitement: &str, textes: Vec<TexteEcrit>, jour: DateCalendaire) -> DemandeEmission {
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime: regime.into(), ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, p.monnaie(jour).unwrap()).unwrap(),
                quantite: QuantiteExacte::analyser("1").unwrap(),
                remise: None,
                traitement: traitement.into(),
                operation: None,
            },
        }],
        textes,
        document_origine: None,
        logo: None,
    }
}

#[test] // 6.3 @security — un cas par interdiction de chaque profil livré : la facture ne porte jamais l'élément interdit
fn security_un_cas_par_interdiction_sur_la_facture() {
    let cat = CatalogueEmbarque::depuis_textes(PROFILS_LIVRES).unwrap();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let mut cas = 0;
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let taxe = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some()).expect("un traitement à taux").to_string();
        let libelle = match p.resoudre("P4", "traitement", Some(&taxe), jour) {
            Resolution::Renseignee(v) => v.contenu().champ("libelle").and_then(Brut::texte).unwrap().to_string(),
            Resolution::NonRenseignee(_) => panic!("libellé du traitement"),
        };
        for regime in p.ids("P3", "regime") {
            for interdiction in interdictions_du_regime(p, regime, jour).unwrap() {
                cas += 1;
                let c = Complements { avertissement_vu: avertissement_d_emission(p, TypeDocument::Facture, jour).unwrap().map(|a| a.texte), ..Default::default() };
                let s = Scellement {
                    id: Identifiant::analyser("00000000-0000-4000-8000-000000000063").unwrap(),
                    date: DateEmission { date: jour, fuseau: p.fuseau(jour).unwrap().to_string(), base_des_fuseaux: "base d'essai".into() },
                    rang_suivant: 1,
                    coeur: IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) },
                    prefixe: None,
                };
                // Le traitement que le régime impose (forfait) : seul admis à ce régime.
                let impose = regle_pour(p, regime, jour).and_then(|r| r.impose).map(|t| t.id);
                // 1. Une facture qui porterait une ligne de taxe à ce régime : jamais scellée.
                if interdiction != "mention_de_la_taxe" {
                    match sceller_complete(p, &facture(p, regime, &taxe, vec![], jour), &c, &s) {
                        Err(RefusEmission::Interdiction { regime: r, code: k, .. }) => assert!(r == regime && k == interdiction, "{code}/{regime}/{interdiction} : refus de {r}/{k}"),
                        Err(RefusEmission::Calcul(m)) => assert!(m.contains(regime), "{code}/{regime}/{interdiction} : refus sans le régime : {m}"),
                        Err(autre) => panic!("{code}/{regime}/{interdiction} : refus inattendu {autre:?}"),
                        Ok(_) => panic!("{code}/{regime}/{interdiction} : une taxe scellée sous un régime qui l'interdit"),
                    }
                }
                // 2. Au traitement du régime : la mention de la taxe est refusée, nommée ; sans elle,
                //    la facture est scellée sans aucune ligne de taxe.
                let Some(impose) = impose else { continue };
                let textes = if interdiction == "mention_de_la_taxe" { vec![TexteEcrit { texte: libelle.clone(), provenance: None }] } else { vec![] };
                match sceller_complete(p, &facture(p, regime, &impose, textes, jour), &c, &s) {
                    Err(RefusEmission::Interdiction { regime: r, code: k, .. }) => assert!(r == regime && k == interdiction, "{code}/{regime}/{interdiction} : refus de {r}/{k}"),
                    Err(autre) => panic!("{code}/{regime}/{interdiction} : refus inattendu {autre:?}"),
                    Ok(doc) => {
                        assert_ne!(interdiction, "mention_de_la_taxe", "{code}/{regime} : la mention de la taxe est passée");
                        let i: serde_json::Value = serde_json::from_str(doc.instantane()).unwrap();
                        let taxes = i["montants"]["taxes"].as_array().map_or(0, Vec::len);
                        assert_eq!(taxes, 0, "{code}/{regime}/{interdiction} : une ligne de taxe sur la facture");
                    }
                }
            }
        }
    }
    assert!(cas >= 4, "au moins les interdictions du profil livré ({cas})");
}
