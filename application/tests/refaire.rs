//! Story 4.12 : `RefaireDevis` sur un faux monde en mémoire (brouillons et origines, clé (compte,
//! identifiant)). Quatre classes de tests. La preuve sur la base réelle (instantané d'un devis émis,
//! isolation des comptes) est dans `adaptateurs/tests/refaire.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::refaire::RefaireDevis;
use application::ErreurApplication;
use coeur::commun::QuantiteExacte;
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis, LigneDevis, MonnaieDuCompte, MontantDeLigne, RegleDeSaisie};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::refaire::{OrigineDuDevis, OriginesDevis, AVERTISSEMENT_TRAITEMENT, MESSAGE_MEME_IDENTIFIANT};
use domaine::version::Version;
use domaine::RepoError;

#[derive(Default, Clone)]
struct Monde {
    devis: Arc<Mutex<BTreeMap<(String, String), Versionnee<BrouillonDeDevis>>>>,
    origines: Arc<Mutex<BTreeMap<(String, String), OrigineDuDevis>>>,
    lectures: Arc<Mutex<u32>>,
}

impl DepotVersionne<BrouillonDeDevis> for Monde {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &BrouillonDeDevis) -> Result<Insertion<BrouillonDeDevis>, RepoError> {
        let mut t = self.devis.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        if let Some(v) = t.get(&cle) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.insert(cle, v.clone());
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, _: &str, _: &str, _: Version, _: &BrouillonDeDevis) -> Result<Remplacement<BrouillonDeDevis>, RepoError> {
        unreachable!("refaire ne remplace rien")
    }
}

impl LecturesDevis for Monde {
    async fn lister(&self, _: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        unreachable!()
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        let b = self.devis.lock().unwrap().get(&(compte.to_string(), id.to_string())).cloned();
        Ok(b.map(|b| BrouillonEnLigne { id: id.into(), brouillon: b, client: None, cree_le: "2026-11-20T08:00:00Z".into(), modifie_le: "2026-11-20T08:00:00Z".into() }))
    }
}

impl OriginesDevis for Monde {
    async fn origine(&self, compte: &str, id: &str) -> Result<Option<OrigineDuDevis>, RepoError> {
        *self.lectures.lock().unwrap() += 1;
        Ok(self.origines.lock().unwrap().get(&(compte.to_string(), id.to_string())).cloned())
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: format!("session-de-{compte}") }
}
fn id(n: u32) -> String {
    format!("0190f3a2-7b1c-7d4e-8f00-{n:012}")
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}
fn regle(traitements: &[&str]) -> RegleDeSaisie {
    RegleDeSaisie {
        monnaie: MonnaieDuCompte { code: "ZZZ".into(), decimales: 2 },
        traitements: traitements.iter().map(|t| t.to_string()).collect(),
        impose: None,
        natures: Vec::new(),
        exclusions: Vec::new(),
    }
}
fn ligne(d: &str, prix: i64, traitement: &str) -> LigneDevis {
    LigneDevis::relue(d.into(), QuantiteExacte::analyser("2,5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(prix, "ZZZ".into())), None)
        .avec_traitement(Some(traitement.into()), None)
}
impl Monde {
    fn origine(&self, compte: &str, n: u32, lignes: Vec<LigneDevis>) {
        self.origines.lock().unwrap().insert((compte.into(), id(n)), OrigineDuDevis { lignes, notes: Some("Note".into()), conditions: Some("À 30 jours".into()) });
    }
    fn nombre(&self) -> usize {
        self.devis.lock().unwrap().len()
    }
}

#[test] // @happy — le nouveau brouillon reçoit lignes, notes et conditions ; sans client ni validité
fn happy_refaire() {
    let m = Monde::default();
    m.origine("a", 1, vec![ligne("Pose", 1500, "t1"), ligne("Fourniture", 200, "t1")]);
    bloquer(async {
        let cas = RefaireDevis { devis: &m, origines: &m, regle: Some(regle(&["t1"])) };
        let r = cas.executer(&ctx("a"), &id(1), &id(2)).await.unwrap();
        let b = &r.brouillon.brouillon;
        assert_eq!((r.brouillon.id.as_str(), b.version), (id(2).as_str(), Version::initiale()));
        assert!(r.avertissements.is_empty());
        assert!(b.donnee.a_rattacher() && b.donnee.validite().is_none());
        assert_eq!(b.donnee.lignes(), &[ligne("Pose", 1500, "t1"), ligne("Fourniture", 200, "t1")]);
        assert_eq!((b.donnee.notes(), b.donnee.conditions()), (Some("Note"), Some("À 30 jours")));
    });
}

#[test] // @negative — origine absente : introuvable, rien n'est écrit ; identifiant du nouveau mal
        // formé ou identique à l'origine : refusé avant toute lecture
fn negative_refaire() {
    let m = Monde::default();
    m.origine("a", 1, vec![ligne("Pose", 1500, "t1")]);
    bloquer(async {
        let cas = RefaireDevis { devis: &m, origines: &m, regle: Some(regle(&["t1"])) };
        assert!(matches!(cas.executer(&ctx("a"), &id(9), &id(2)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable))));
        assert!(matches!(cas.executer(&ctx("a"), "pas-un-uuid", &id(2)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable))));
        let lues = *m.lectures.lock().unwrap();
        assert!(matches!(cas.executer(&ctx("a"), &id(1), "pas-un-uuid").await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        match cas.executer(&ctx("a"), &id(1), &id(1)).await {
            Err(RefusEcriture::Autre(ErreurApplication::Validation(r))) => assert_eq!(r, [MESSAGE_MEME_IDENTIFIANT]),
            autre => panic!("{autre:?}"),
        }
        assert_eq!((*m.lectures.lock().unwrap(), m.nombre()), (lues, 0));
    });
}

#[test] // @edge — double appui : un seul brouillon ; identifiant déjà pris par un autre brouillon :
        // conflit ; traitement retiré du régime du jour : non renseigné, avertissement ; cinquante lignes
fn edge_refaire() {
    let m = Monde::default();
    m.origine("a", 1, vec![ligne("Pose", 1500, "t1"), ligne("Fourniture", 200, "t2")]);
    m.origine("a", 3, (0..50).map(|i| ligne(&format!("Ligne {i}"), 100, "t1")).collect());
    bloquer(async {
        let cas = RefaireDevis { devis: &m, origines: &m, regle: Some(regle(&["t1"])) };
        let r1 = cas.executer(&ctx("a"), &id(1), &id(2)).await.unwrap();
        let r2 = cas.executer(&ctx("a"), &id(1), &id(2)).await.unwrap();
        assert_eq!((r1.clone(), m.nombre()), (r2, 1));
        assert_eq!(r1.avertissements, [format!("Ligne 2 : {AVERTISSEMENT_TRAITEMENT}")]);
        assert_eq!(r1.brouillon.brouillon.donnee.lignes()[1].traitement(), None);
        assert!(matches!(cas.executer(&ctx("a"), &id(3), &id(2)).await, Err(RefusEcriture::Conflit(_))));
        let cinquante = cas.executer(&ctx("a"), &id(3), &id(4)).await.unwrap();
        assert_eq!(cinquante.brouillon.brouillon.donnee.lignes().len(), 50);
    });
}

#[test] // @security — le devis d'un autre compte : introuvable, comme un absent, rien n'est écrit ;
        // l'origine n'est jamais écrite
fn security_refaire() {
    let m = Monde::default();
    m.origine("b", 1, vec![ligne("Pose", 1500, "t1")]);
    bloquer(async {
        let cas = RefaireDevis { devis: &m, origines: &m, regle: Some(regle(&["t1"])) };
        assert!(matches!(cas.executer(&ctx("a"), &id(1), &id(2)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable))));
        assert_eq!(m.nombre(), 0);
        cas.executer(&ctx("b"), &id(1), &id(2)).await.unwrap();
        assert!(m.devis.lock().unwrap().keys().all(|(c, i)| c == "b" && *i == id(2)), "seul le nouveau brouillon de b est écrit");
    });
}
