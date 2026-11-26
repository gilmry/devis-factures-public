//! Effacer à l'échéance (story 1.7) sur un faux adaptateur en mémoire : quatre classes. Le faux
//! monde applique le plan du domaine comme la base le ferait (tout un compte, ou rien) ; les refus
//! de la base elle-même sont prouvés sur la base réelle (`adaptateurs/tests/effacement.rs`).
use std::cell::{Cell, RefCell};

use application::effacement::{BilanPassage, EffacerAEcheance};
use coeur::commun::DateCalendaire;
use domaine::calendrier::plus_mois;
use domaine::effacement::{plan, BilanCompte, DocumentConserve, EffacementsAEcheance, Interrupteur};
use domaine::fermeture::Echeance;
use domaine::RepoError;

const T: i64 = 2_000_000_000;

fn j(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

/// Le « jour » du faux monde : une échéance est passée si elle lui est strictement antérieure.
const AUJOURD_HUI: &str = "2030-06-15";

struct CompteEnMemoire {
    id: String,
    ferme: bool,
    documents: Vec<DocumentConserve>,
}

#[derive(Default)]
struct Memoire {
    comptes: RefCell<Vec<CompteEnMemoire>>,
    /// (compte, document), dans l'ordre des effacements.
    journal: RefCell<Vec<(String, String)>>,
    lectures: Cell<u32>,
    transactions: Cell<u32>,
    liste_en_panne: Cell<bool>,
    compte_en_panne: RefCell<Option<String>>,
}

fn doc(id: &str, cite: Option<&str>, depart: &str, mois: Option<u32>, du_jour: Option<u32>) -> DocumentConserve {
    let echeance = mois.map(|m| Echeance { echeance: plus_mois(j(depart), m).unwrap(), duree_mois: m, depart: j(depart) });
    DocumentConserve { id: id.into(), cite: cite.map(Into::into), echeance, echu: echeance.is_some_and(|e| e.echeance < j(AUJOURD_HUI)), duree_du_jour: du_jour }
}

impl Memoire {
    fn compte(&self, id: &str, ferme: bool, documents: Vec<DocumentConserve>) {
        self.comptes.borrow_mut().push(CompteEnMemoire { id: id.into(), ferme, documents });
    }
    fn documents(&self, id: &str) -> Option<Vec<String>> {
        self.comptes.borrow().iter().find(|c| c.id == id).map(|c| c.documents.iter().map(|d| d.id.clone()).collect())
    }
    fn tache(&self, interrupteur: Interrupteur) -> EffacerAEcheance<'_, Self> {
        EffacerAEcheance { effacements: self, interrupteur }
    }
}

impl EffacementsAEcheance for Memoire {
    async fn comptes_fermes(&self) -> Result<Vec<String>, RepoError> {
        self.lectures.set(self.lectures.get() + 1);
        if self.liste_en_panne.get() {
            return Err(RepoError("base indisponible".into()));
        }
        Ok(self.comptes.borrow().iter().filter(|c| c.ferme).map(|c| c.id.clone()).collect())
    }

    async fn effacer_echus(&self, compte_id: &str, _maintenant: i64) -> Result<BilanCompte, RepoError> {
        self.transactions.set(self.transactions.get() + 1);
        if self.compte_en_panne.borrow().as_deref() == Some(compte_id) {
            return Err(RepoError("transaction abandonnée".into()));
        }
        let mut comptes = self.comptes.borrow_mut();
        let Some(rang) = comptes.iter().position(|c| c.id == compte_id && c.ferme) else { return Ok(BilanCompte::default()) };
        let p = plan(&comptes[rang].documents);
        for (id, nouvelle) in &p.a_allonger {
            let d = comptes[rang].documents.iter_mut().find(|d| &d.id == id).unwrap();
            d.echeance = Some(*nouvelle);
            d.echu = nouvelle.echeance < j(AUJOURD_HUI);
        }
        for id in &p.a_effacer {
            comptes[rang].documents.retain(|d| &d.id != id);
            self.journal.borrow_mut().push((compte_id.to_string(), id.clone()));
        }
        let compte_efface = !p.a_effacer.is_empty() && comptes[rang].documents.is_empty();
        if compte_efface {
            comptes.remove(rang);
        }
        Ok(BilanCompte { documents_effaces: p.a_effacer.len() as u32, echeances_allongees: p.a_allonger.len() as u32, compte_efface })
    }
}

#[tokio::test] // @happy — tâche allumée, échéances passées : documents effacés dans l'ordre, journal écrit, compte effacé avec le dernier
async fn happy_allumee_efface_dans_l_ordre() {
    let m = Memoire::default();
    m.compte("a", true, vec![doc("devis", None, "2015-01-10", Some(12), Some(12)), doc("facture", Some("devis"), "2015-02-10", Some(12), Some(12)), doc("avoir", Some("facture"), "2015-03-10", Some(12), Some(12))]);
    m.compte("b", true, vec![doc("seule", None, "2015-01-10", Some(12), Some(12)), doc("recente", None, "2030-01-10", Some(12), Some(12))]);
    let bilan = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!(bilan, BilanPassage { allumee: true, comptes_fermes: 2, comptes_en_echec: 0, documents_effaces: 4, echeances_allongees: 0, comptes_effaces: 1 });
    let journal: Vec<(String, String)> = m.journal.borrow().clone();
    assert_eq!(journal, [("a", "avoir"), ("a", "facture"), ("a", "devis"), ("b", "seule")].map(|(c, d)| (c.to_string(), d.to_string())));
    assert_eq!(m.documents("a"), None, "le compte part avec son dernier document");
    assert_eq!(m.documents("b"), Some(vec!["recente".to_string()]), "le document non échu reste, et son compte avec lui");
    assert_eq!(m.transactions.get(), 2, "une transaction par compte");
}

#[tokio::test] // @negative — tâche éteinte : rien n'est lu ni effacé ; compte actif : jamais présenté ; liste illisible : erreur, rien de fait
async fn negative_eteinte_ou_illisible() {
    let m = Memoire::default();
    m.compte("a", true, vec![doc("echue", None, "2015-01-10", Some(12), Some(12))]);
    m.compte("actif", false, vec![doc("echue", None, "2015-01-10", Some(12), Some(12))]);
    for interrupteur in [Interrupteur::Eteinte, Interrupteur::default(), Interrupteur::lire(None).unwrap(), Interrupteur::lire(Some("")).unwrap()] {
        let bilan = m.tache(interrupteur).executer(T).await.unwrap();
        assert_eq!(bilan, BilanPassage::default());
        assert!(!bilan.allumee);
    }
    assert_eq!((m.lectures.get(), m.transactions.get()), (0, 0), "éteinte, la tâche ne touche pas à la base");
    assert_eq!(m.documents("a"), Some(vec!["echue".to_string()]));
    assert!(m.journal.borrow().is_empty());

    m.liste_en_panne.set(true);
    assert!(m.tache(Interrupteur::Allumee).executer(T).await.is_err());
    assert_eq!(m.transactions.get(), 0);
    m.liste_en_panne.set(false);
    let bilan = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((bilan.comptes_fermes, bilan.documents_effaces), (1, 1));
    assert_eq!(m.documents("actif"), Some(vec!["echue".to_string()]), "un compte actif n'est jamais présenté à l'effacement");
}

#[tokio::test] // @edge — arrêt au milieu d'un compte : rien n'y est fait, les autres passent, la reprise le fait une seule fois ; durée allongée puis passage suivant ; durée non renseignée
async fn edge_reprise_et_durees() {
    let m = Memoire::default();
    m.compte("a", true, vec![doc("da", None, "2015-01-10", Some(12), Some(12))]);
    m.compte("b", true, vec![doc("db", None, "2015-01-10", Some(12), Some(12))]);
    *m.compte_en_panne.borrow_mut() = Some("a".into());
    let bilan = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((bilan.comptes_fermes, bilan.comptes_en_echec, bilan.documents_effaces, bilan.comptes_effaces), (2, 1, 1, 1));
    assert_eq!(m.documents("a"), Some(vec!["da".to_string()]), "la transaction abandonnée n'a rien fait");
    *m.compte_en_panne.borrow_mut() = None;
    let reprise = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((reprise.comptes_fermes, reprise.comptes_en_echec, reprise.documents_effaces, reprise.comptes_effaces), (1, 0, 1, 1));
    let encore = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!(encore, BilanPassage { allumee: true, ..BilanPassage::default() }, "relancée, elle ne refait rien");
    assert_eq!(m.journal.borrow().len(), 2, "chaque document une seule fois au journal");

    // Durée du profil allongée depuis la fermeture : une échéance plus tardive, rien d'effacé ;
    // au passage suivant, rien de plus n'est écrit tant qu'elle n'est pas passée.
    m.compte("c", true, vec![doc("dc", None, "2025-01-10", Some(12), Some(120))]);
    let allonge = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((allonge.echeances_allongees, allonge.documents_effaces), (1, 0));
    let apres = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((apres.echeances_allongees, apres.documents_effaces), (0, 0));
    // Raccourcie : l'échéance écrite reste la règle (non échue : gardé).
    m.compte("d", true, vec![doc("dd", None, "2025-01-10", Some(240), Some(12)), doc("sans", None, "2015-01-10", None, Some(12)), doc("muet", None, "2015-01-10", Some(12), None)]);
    let raccourci = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((raccourci.echeances_allongees, raccourci.documents_effaces, raccourci.comptes_effaces), (0, 0, 0));
    assert_eq!(m.documents("d").map(|d| d.len()), Some(3), "durée non renseignée, figée ou du jour : rien ne s'efface");
}

#[tokio::test] // @security — un document encore cité par un document gardé reste ; le bilan ne nomme personne ; un compte non fermé demandé par erreur : rien
async fn security_cite_garde_et_bilan_muet() {
    let m = Memoire::default();
    m.compte("a", true, vec![doc("facture", None, "2015-01-10", Some(12), Some(12)), doc("avoir", Some("facture"), "2030-01-10", Some(12), Some(12))]);
    m.compte("actif", false, vec![doc("echue", None, "2015-01-10", Some(12), Some(12))]);
    let bilan = m.tache(Interrupteur::Allumee).executer(T).await.unwrap();
    assert_eq!((bilan.documents_effaces, bilan.comptes_effaces), (0, 0));
    assert_eq!(m.documents("a").map(|d| d.len()), Some(2), "la facture échue reste tant que l'avoir qui la cite reste");
    let texte = format!("{bilan:?}");
    assert!(!texte.contains("facture") && !texte.contains("\"a\"") && !texte.contains('@'), "{texte}");
    // Le port lui-même ne fait rien d'un compte qui n'est pas fermé.
    assert_eq!(m.effacer_echus("actif", T).await.unwrap(), BilanCompte::default());
    assert_eq!(m.documents("actif").map(|d| d.len()), Some(1));
}
