//! Cas d'usage des prestations habituelles (story 4.13) sur des faux adaptateurs en mémoire : clé
//! (compte, identifiant), comparaison et écriture atomiques sous un verrou. Quatre classes de tests.
//! La preuve sur la base réelle est dans `adaptateurs/tests/prestations.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::prestations::{AjouterPrestation, ChercherPrestations, CreerPrestation, LirePrestation, ModifierPrestation, SupprimerPrestation};
use application::ErreurApplication;
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis, MonnaieDuCompte, RegleDeSaisie, SaisieBrouillon, SaisieLigne};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::prestations::{LecturesPrestations, Prestation, PrestationEnLigne, SaisiePrestation, SuppressionPrestation, SuppressionPrestations, AVERTISSEMENT_TRAITEMENT, RESULTATS_MAX};
use domaine::version::Version;
use domaine::RepoError;

type Table<T> = Arc<Mutex<BTreeMap<(String, String), Versionnee<T>>>>;

#[derive(Clone)]
struct EnMemoire<T>(Table<T>);
impl<T> Default for EnMemoire<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<T: Clone> DepotVersionne<T> for EnMemoire<T> {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &T) -> Result<Insertion<T>, RepoError> {
        let mut t = self.0.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        if let Some(v) = t.get(&cle) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.insert(cle, v.clone());
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, donnee: &T) -> Result<Remplacement<T>, RepoError> {
        tokio::task::yield_now().await;
        let mut t = self.0.lock().unwrap();
        let Some(v) = t.get_mut(&(compte.to_string(), id.to_string())) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: donnee.clone(), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

impl LecturesPrestations for EnMemoire<Prestation> {
    async fn lister(&self, compte: &str) -> Result<Vec<PrestationEnLigne>, RepoError> {
        let mut v: Vec<PrestationEnLigne> = self.0.lock().unwrap().iter().filter(|((c, _), _)| c == compte).map(|((_, id), p)| PrestationEnLigne { id: id.clone(), prestation: p.clone() }).collect();
        v.sort_by(|a, b| (a.prestation.donnee.designation().to_lowercase(), &a.id).cmp(&(b.prestation.donnee.designation().to_lowercase(), &b.id)));
        Ok(v)
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<PrestationEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(&(compte.into(), id.into())).map(|p| PrestationEnLigne { id: id.into(), prestation: p.clone() }))
    }
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize) -> Result<Vec<PrestationEnLigne>, RepoError> {
        let t = texte.trim().to_lowercase();
        let mut v: Vec<PrestationEnLigne> = self.lister(compte).await?.into_iter().filter(|p| p.prestation.donnee.designation().to_lowercase().contains(&t)).collect();
        v.truncate(au_plus);
        Ok(v)
    }
}

impl SuppressionPrestations for EnMemoire<Prestation> {
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<SuppressionPrestation, RepoError> {
        let mut t = self.0.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        match t.get(&cle) {
            None => Ok(SuppressionPrestation::Absente),
            Some(v) if v.version != depuis => Ok(SuppressionPrestation::Perimee(v.clone())),
            Some(_) => {
                t.remove(&cle);
                Ok(SuppressionPrestation::Supprimee)
            }
        }
    }
}

impl LecturesDevis for EnMemoire<BrouillonDeDevis> {
    async fn lister(&self, compte: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().iter().filter(|((c, _), _)| c == compte).map(|((_, id), b)| en_ligne(id, b)).collect())
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(&(compte.into(), id.into())).map(|b| en_ligne(id, b)))
    }
}

fn en_ligne(id: &str, b: &Versionnee<BrouillonDeDevis>) -> BrouillonEnLigne {
    BrouillonEnLigne { id: id.into(), brouillon: b.clone(), client: None, cree_le: "t".into(), modifie_le: "t".into() }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: format!("session-de-{compte}") }
}
fn id(n: u32) -> String {
    format!("0190f3a2-7b1c-7d4e-8f00-{n:012}")
}
/// Une règle d'essai, sans clé ni code d'un pays (FIS1).
fn regle(impose: Option<&str>) -> RegleDeSaisie {
    RegleDeSaisie {
        monnaie: MonnaieDuCompte { code: "ZZZ".into(), decimales: 2 },
        traitements: if impose.is_some() { vec![] } else { vec!["traitement_a".into()] },
        impose: impose.map(str::to_string),
        natures: vec![],
        exclusions: vec![],
    }
}
fn saisie(d: &str) -> SaisiePrestation {
    SaisiePrestation { designation: d.into(), ..Default::default() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}
fn brouillon(d: &EnMemoire<BrouillonDeDevis>, compte: &str, n: u32) {
    let b = BrouillonDeDevis::new(&SaisieBrouillon { lignes: vec![SaisieLigne { designation: "Ligne d'avant".into(), quantite: "1".into(), ..Default::default() }], ..Default::default() }).unwrap();
    d.0.lock().unwrap().insert((compte.into(), id(n)), Versionnee { donnee: b, version: Version::initiale() });
}

#[test] // @happy — enregistrer, relire, chercher, modifier, supprimer ; ajouter : une ligne copiée en
        // fin de brouillon, avec la quantité saisie, son prix et son traitement ; version suivante
fn happy_enregistrer_et_ajouter() {
    let (p, d) = (EnMemoire::<Prestation>::default(), EnMemoire::<BrouillonDeDevis>::default());
    let a = ctx("a");
    let r = regle(None);
    bloquer(async {
        let s = SaisiePrestation { prix_unitaire: Some("12,50".into()), traitement: Some("traitement_a".into()), unite: Some("m²".into()), ..saisie("Pose") };
        CreerPrestation { prestations: &p, regle: Some(r.clone()) }.executer(&a, &id(1), &s).await.unwrap();
        assert_eq!(LirePrestation { prestations: &p }.executer(&a, &id(1)).await.unwrap().prestation.version.valeur(), 1);
        assert_eq!(ChercherPrestations { prestations: &p }.executer(&a, "POSE").await.unwrap().prestations.len(), 1);
        brouillon(&d, "a", 9);
        let ajout = AjouterPrestation { devis: &d, prestations: &p, regle: Some(r.clone()) }.executer(&a, &id(9), Some(1), &id(1), "3").await.unwrap();
        let l = &ajout.brouillon.brouillon.donnee.lignes()[1];
        assert_eq!((l.designation(), l.quantite().to_string(), l.prix().map(|m| m.unites()), l.traitement()), ("Pose", "3".into(), Some(1250), Some("traitement_a")));
        assert_eq!((ajout.brouillon.brouillon.version.valeur(), ajout.avertissements.len()), (2, 0));
        ModifierPrestation { prestations: &p, regle: Some(r.clone()) }.executer(&a, &id(1), Some(1), &saisie("Pose modifiée")).await.unwrap();
        SupprimerPrestation { prestations: &p }.executer(&a, &id(1), Some(2)).await.unwrap();
        let relu = LecturesDevis::lire(&d, "a", &id(9)).await.unwrap().unwrap();
        assert_eq!(relu.brouillon.donnee.lignes()[1].designation(), "Pose", "copie, pas renvoi");
    });
}

#[test] // @negative — désignation vide ; version absente ; quantité nulle ; brouillon ou prestation
        // absents ; recherche trop longue : rien n'est écrit
fn negative_refus() {
    let (p, d) = (EnMemoire::<Prestation>::default(), EnMemoire::<BrouillonDeDevis>::default());
    let a = ctx("a");
    bloquer(async {
        assert!(matches!(CreerPrestation { prestations: &p, regle: None }.executer(&a, &id(1), &saisie(" ")).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        CreerPrestation { prestations: &p, regle: None }.executer(&a, &id(1), &saisie("Pose")).await.unwrap();
        brouillon(&d, "a", 9);
        let ajouter = AjouterPrestation { devis: &d, prestations: &p, regle: None };
        assert!(matches!(ajouter.executer(&a, &id(9), None, &id(1), "1").await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        assert!(matches!(ajouter.executer(&a, &id(9), Some(1), &id(1), "0").await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        assert_eq!(ajouter.executer(&a, &id(8), Some(1), &id(1), "1").await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert_eq!(ajouter.executer(&a, &id(9), Some(1), &id(2), "1").await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert_eq!(LecturesDevis::lire(&d, "a", &id(9)).await.unwrap().unwrap().brouillon.donnee.lignes().len(), 1);
        assert!(ChercherPrestations { prestations: &p }.executer(&a, &"x".repeat(301)).await.is_err());
    });
}

#[test] // @edge — aucune prestation ; double appui (le second part d'une version dépassée : conflit,
        // une seule ligne) ; régime changé (traitement plus offert : « non renseigné », averti) ;
        // plusieurs centaines (recherche bornée, « affinez »)
fn edge_double_appui_regime_et_nombre() {
    let (p, d) = (EnMemoire::<Prestation>::default(), EnMemoire::<BrouillonDeDevis>::default());
    let a = ctx("a");
    bloquer(async {
        assert!(ChercherPrestations { prestations: &p }.executer(&a, "").await.unwrap().prestations.is_empty());
        let s = SaisiePrestation { traitement: Some("traitement_a".into()), ..saisie("Pose") };
        CreerPrestation { prestations: &p, regle: Some(regle(None)) }.executer(&a, &id(1), &s).await.unwrap();
        brouillon(&d, "a", 9);
        let ajouter = AjouterPrestation { devis: &d, prestations: &p, regle: Some(regle(None)) };
        ajouter.executer(&a, &id(9), Some(1), &id(1), "1").await.unwrap();
        assert!(matches!(ajouter.executer(&a, &id(9), Some(1), &id(1), "1").await, Err(RefusEcriture::Conflit(_))));
        assert_eq!(LecturesDevis::lire(&d, "a", &id(9)).await.unwrap().unwrap().brouillon.donnee.lignes().len(), 2);
        let autre_regime = AjouterPrestation { devis: &d, prestations: &p, regle: Some(RegleDeSaisie { traitements: vec!["traitement_b".into()], ..regle(None) }) };
        let ajout = autre_regime.executer(&a, &id(9), Some(2), &id(1), "1").await.unwrap();
        assert_eq!((ajout.brouillon.brouillon.donnee.lignes()[2].traitement(), ajout.avertissements.clone()), (None, vec![AVERTISSEMENT_TRAITEMENT.to_string()]));
        for n in 10..(10 + RESULTATS_MAX as u32 + 250) {
            CreerPrestation { prestations: &p, regle: None }.executer(&a, &id(n), &saisie(&format!("Peinture {n}"))).await.unwrap();
        }
        let r = ChercherPrestations { prestations: &p }.executer(&a, "peinture").await.unwrap();
        assert_eq!((r.prestations.len(), r.affinez), (RESULTATS_MAX, true));
    });
}

#[test] // @security — une prestation de B n'existe pas pour A (lire, modifier, supprimer, ajouter) ; son
        // identifiant tiré par l'écran de A crée la prestation de A ; celle de B reste intacte
fn security_cloisonnement() {
    let (p, d) = (EnMemoire::<Prestation>::default(), EnMemoire::<BrouillonDeDevis>::default());
    let (a, b) = (ctx("a"), ctx("b"));
    bloquer(async {
        CreerPrestation { prestations: &p, regle: None }.executer(&b, &id(1), &saisie("De B")).await.unwrap();
        assert_eq!(LirePrestation { prestations: &p }.executer(&a, &id(1)).await, Err(ErreurApplication::Introuvable));
        assert_eq!(ModifierPrestation { prestations: &p, regle: None }.executer(&a, &id(1), Some(1), &saisie("pris")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert_eq!(SupprimerPrestation { prestations: &p }.executer(&a, &id(1), Some(1)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        brouillon(&d, "a", 9);
        assert_eq!(AjouterPrestation { devis: &d, prestations: &p, regle: None }.executer(&a, &id(9), Some(1), &id(1), "1").await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        CreerPrestation { prestations: &p, regle: None }.executer(&a, &id(1), &saisie("De A")).await.unwrap();
        assert_eq!(LirePrestation { prestations: &p }.executer(&b, &id(1)).await.unwrap().prestation.donnee.designation(), "De B");
        assert!(ChercherPrestations { prestations: &p }.executer(&a, "B").await.unwrap().prestations.is_empty());
    });
}
