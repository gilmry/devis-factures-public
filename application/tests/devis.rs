//! Cas d'usage des brouillons de devis (stories 4.1 et 4.2) sur des faux adaptateurs en mémoire :
//! clé (compte, identifiant), écriture atomique sous un verrou. Quatre classes de tests. La preuve
//! sur la base réelle (deux modes d'isolation, clé étrangère composée, brouillon et lignes ensemble)
//! est dans `adaptateurs/tests/devis.rs`.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use application::devis::{CreerBrouillon, LireBrouillon, ListerBrouillons, ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{ClientEnLigne, FicheClient, LecturesClients, SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, ClientDuBrouillon, LecturesDevis, SaisieBrouillon, SaisieLigne, Suppression, SuppressionDevis};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;

type Table<T> = Arc<Mutex<BTreeMap<(String, String), Versionnee<T>>>>;

#[derive(Default, Clone)]
struct Monde {
    clients: Table<FicheClient>,
    devis: Table<BrouillonDeDevis>,
    /// Ordre de création des brouillons (le plus récent d'abord à la lecture).
    rang: Arc<Mutex<Vec<(String, String)>>>,
    /// Story 3.7 : les clients archivés.
    archives: Arc<Mutex<BTreeSet<(String, String)>>>,
}

impl DepotVersionne<BrouillonDeDevis> for Monde {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &BrouillonDeDevis) -> Result<Insertion<BrouillonDeDevis>, RepoError> {
        let mut t = self.devis.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        if let Some(v) = t.get(&cle) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.insert(cle.clone(), v.clone());
        self.rang.lock().unwrap().push(cle);
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, donnee: &BrouillonDeDevis) -> Result<Remplacement<BrouillonDeDevis>, RepoError> {
        let mut t = self.devis.lock().unwrap();
        let Some(v) = t.get_mut(&(compte.to_string(), id.to_string())) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: donnee.clone(), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

impl Monde {
    fn en_ligne(&self, compte: &str, id: &str, b: &Versionnee<BrouillonDeDevis>) -> BrouillonEnLigne {
        let client = b.donnee.client().and_then(|c| {
            self.clients.lock().unwrap().get(&(compte.to_string(), c.to_string())).map(|f| ClientDuBrouillon { id: c.into(), nom: f.donnee.nom().into() })
        });
        BrouillonEnLigne { id: id.into(), brouillon: b.clone(), client, cree_le: "2026-11-19T08:00:00Z".into(), modifie_le: "2026-11-19T08:00:00Z".into() }
    }
}

impl LecturesDevis for Monde {
    async fn lister(&self, compte: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        let t = self.devis.lock().unwrap().clone();
        Ok(self.rang.lock().unwrap().iter().rev().filter(|(c, _)| c == compte).filter_map(|cle| t.get(cle).map(|b| self.en_ligne(compte, &cle.1, b))).collect())
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        let b = self.devis.lock().unwrap().get(&(compte.to_string(), id.to_string())).cloned();
        Ok(b.map(|b| self.en_ligne(compte, id, &b)))
    }
}

impl SuppressionDevis for Monde {
    async fn supprimer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Suppression, RepoError> {
        let mut t = self.devis.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        match t.get(&cle) {
            None => Ok(Suppression::Absent),
            Some(v) if v.version != depuis => Ok(Suppression::Perimee(v.clone())),
            Some(_) => {
                t.remove(&cle);
                self.rang.lock().unwrap().retain(|c| c != &cle);
                Ok(Suppression::Supprime)
            }
        }
    }
}

impl LecturesClients for Monde {
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        Ok(self.clients.lock().unwrap().iter().filter(|((c, _), _)| c == compte).map(|((_, id), f)| ClientEnLigne { id: id.clone(), fiche: f.clone(), archive_le: self.archive_le(compte, id) }).collect())
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        Ok(self.clients.lock().unwrap().get(&(compte.into(), id.into())).map(|f| ClientEnLigne { id: id.into(), fiche: f.clone(), archive_le: self.archive_le(compte, id) }))
    }
}

impl Monde {
    fn archive_le(&self, compte: &str, id: &str) -> Option<String> {
        self.archives.lock().unwrap().contains(&(compte.to_string(), id.to_string())).then(|| "2026-11-19T08:30:00Z".to_string())
    }
    fn archiver(&self, compte: &str, id: &str) {
        self.archives.lock().unwrap().insert((compte.to_string(), id.to_string()));
    }
    fn client(&self, compte: &str, id: &str, nom: &str) {
        let f = FicheClient::new(&SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }).unwrap();
        self.clients.lock().unwrap().insert((compte.into(), id.into()), Versionnee { donnee: f, version: Version::initiale() });
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: format!("session-de-{compte}") }
}
fn id(n: u32) -> String {
    format!("0190f3a2-7b1c-7d4e-8f00-{n:012}")
}
fn ligne(d: &str, q: &str) -> SaisieLigne {
    SaisieLigne { designation: d.into(), quantite: q.into(), ..Default::default() }
}
fn saisie(client: Option<String>, lignes: Vec<SaisieLigne>) -> SaisieBrouillon {
    SaisieBrouillon { client, lignes, ..Default::default() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — 4.1 : brouillon avec client et deux lignes dans l'ordre ; sans client : à rattacher ;
        // relu, il montre la fiche de son client à jour
fn happy_creer_et_lire() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa Diallo");
    bloquer(async {
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        let b = creer.executer(&a, &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "3"), ligne("Fourniture", "2,5")])).await.unwrap();
        assert_eq!((b.brouillon.version, b.client.as_ref().map(|c| c.nom.as_str())), (Version::initiale(), Some("Awa Diallo")));
        assert_eq!(b.brouillon.donnee.lignes().iter().map(|l| l.designation()).collect::<Vec<_>>(), ["Pose", "Fourniture"]);
        let sans = creer.executer(&a, &id(2), &saisie(None, vec![ligne("Conseil", "1")])).await.unwrap();
        assert!(sans.brouillon.donnee.a_rattacher() && sans.client.is_none());
        m.client("a", &id(100), "Awa Diallo Konaté");
        let relu = LireBrouillon { devis: &m }.executer(&a, &id(1)).await.unwrap();
        assert_eq!(relu.client.unwrap().nom, "Awa Diallo Konaté", "la fiche à jour");
    });
}

#[test] // @negative — quantité nulle : refusée, rien n'est enregistré ; client inexistant : introuvable,
        // rien n'est enregistré ; brouillon inconnu ou identifiant mal formé : introuvable
fn negative_refus() {
    let m = Monde::default();
    let a = ctx("a");
    bloquer(async {
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        let r = creer.executer(&a, &id(1), &saisie(None, vec![ligne("Pose", "0")])).await.unwrap_err();
        assert!(matches!(r, RefusEcriture::Autre(ErreurApplication::Validation(_))), "{r:?}");
        let r = creer.executer(&a, &id(1), &saisie(Some(id(99)), vec![])).await.unwrap_err();
        assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Introuvable));
        assert!(m.devis.lock().unwrap().is_empty(), "rien n'est enregistré");
        assert_eq!(LireBrouillon { devis: &m }.executer(&a, &id(1)).await, Err(ErreurApplication::Introuvable));
        assert_eq!(LireBrouillon { devis: &m }.executer(&a, "42").await, Err(ErreurApplication::Introuvable));
        assert!(matches!(creer.executer(&a, "42", &saisie(None, vec![])).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
    });
}

#[test] // @edge — aucune ligne ; double appui (création rejouée) : un seul brouillon, même réponse ;
        // même identifiant, autre contenu : conflit avec la version en ligne
fn edge_rejoue() {
    let m = Monde::default();
    let a = ctx("a");
    bloquer(async {
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        let s = saisie(None, vec![ligne("Pose", "1")]);
        let un = id(1);
        let (x, y) = tokio::join!(creer.executer(&a, &un, &s), creer.executer(&a, &un, &s));
        assert_eq!(x.unwrap(), y.unwrap(), "double appui : la même réponse");
        assert_eq!(m.devis.lock().unwrap().len(), 1, "un seul brouillon");
        let autre = creer.executer(&a, &id(1), &saisie(None, vec![])).await.unwrap_err();
        assert!(matches!(autre, RefusEcriture::Conflit(v) if v.donnee.lignes().len() == 1));
        assert!(creer.executer(&a, &id(2), &saisie(None, vec![])).await.unwrap().brouillon.donnee.lignes().is_empty());
    });
}

#[test] // @security — un brouillon ne se rattache pas au client d'un autre compte (introuvable, comme
        // une fiche absente) ; le brouillon de B n'existe pas pour A ; tiré par A, le même identifiant
        // crée le brouillon de A sans toucher celui de B
fn security_cloisonnement() {
    let m = Monde::default();
    let (a, b) = (ctx("a"), ctx("b"));
    m.client("b", &id(100), "Client de B");
    bloquer(async {
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        let absent = creer.executer(&a, &id(1), &saisie(Some(id(99)), vec![])).await.unwrap_err();
        let d_un_autre = creer.executer(&a, &id(1), &saisie(Some(id(100)), vec![])).await.unwrap_err();
        assert_eq!(d_un_autre, absent, "le client de B : la même réponse qu'un client absent");
        creer.executer(&b, &id(7), &saisie(Some(id(100)), vec![ligne("De B", "1")])).await.unwrap();
        assert_eq!(LireBrouillon { devis: &m }.executer(&a, &id(7)).await, Err(ErreurApplication::Introuvable));
        let de_a = creer.executer(&a, &id(7), &saisie(None, vec![ligne("De A", "1")])).await.unwrap();
        assert_eq!(de_a.brouillon.donnee.lignes()[0].designation(), "De A");
        assert_eq!(LireBrouillon { devis: &m }.executer(&b, &id(7)).await.unwrap().brouillon.donnee.lignes()[0].designation(), "De B");
    });
}

// --- Story 4.2 : reprendre, modifier, supprimer un brouillon, lui rattacher un client ---------------

#[test] // @happy — 4.2 : liste (le plus récent d'abord, chacun avec son client ou « à rattacher ») ;
        // lignes déplacées, ajoutée, retirée ; rattachement d'un brouillon « à rattacher » ; suppression
fn happy_lister_modifier_rattacher_supprimer() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa Diallo");
    bloquer(async {
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        creer.executer(&a, &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "1"), ligne("Fourniture", "2")])).await.unwrap();
        creer.executer(&a, &id(2), &saisie(None, vec![])).await.unwrap();
        let liste = ListerBrouillons { devis: &m }.executer(&a).await.unwrap();
        assert_eq!(liste.iter().map(|b| (b.id.clone(), b.client.as_ref().map(|c| c.nom.clone()))).collect::<Vec<_>>(), [(id(2), None), (id(1), Some("Awa Diallo".into()))]);
        let modifier = ModifierBrouillon { devis: &m, clients: &m, regle: None };
        let deplace = modifier.executer(&a, &id(1), Some(1), &saisie(Some(id(100)), vec![ligne("Fourniture", "2"), ligne("Transport", "1"), ligne("Pose", "1")])).await.unwrap();
        assert_eq!(deplace.brouillon.donnee.lignes().iter().map(|l| l.designation()).collect::<Vec<_>>(), ["Fourniture", "Transport", "Pose"]);
        assert_eq!(deplace.brouillon.version.valeur(), 2);
        let rattache = modifier.executer(&a, &id(2), Some(1), &saisie(Some(id(100)), vec![])).await.unwrap();
        assert!(!rattache.brouillon.donnee.a_rattacher());
        assert_eq!(rattache.client.unwrap().nom, "Awa Diallo");
        SupprimerBrouillon { devis: &m }.executer(&a, &id(2), Some(2)).await.unwrap();
        assert_eq!(LireBrouillon { devis: &m }.executer(&a, &id(2)).await, Err(ErreurApplication::Introuvable), "supprimé : ne s'ouvre plus");
        assert_eq!(ListerBrouillons { devis: &m }.executer(&a).await.unwrap().len(), 1);
    });
}

#[test] // @negative — brouillon qui n'existe plus : modifier et supprimer répondent introuvable ;
        // suppression sans version (non confirmée par l'écran) : refusée, rien ne change ; saisie
        // invalide : le brouillon garde son contenu
fn negative_brouillon_absent_et_suppression_sans_version() {
    let m = Monde::default();
    let a = ctx("a");
    bloquer(async {
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), &saisie(None, vec![ligne("Pose", "1")])).await.unwrap();
        let modifier = ModifierBrouillon { devis: &m, clients: &m, regle: None };
        assert_eq!(modifier.executer(&a, &id(9), Some(1), &saisie(None, vec![])).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert_eq!(SupprimerBrouillon { devis: &m }.executer(&a, &id(9), Some(1)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert!(matches!(SupprimerBrouillon { devis: &m }.executer(&a, &id(1), None).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        assert!(matches!(modifier.executer(&a, &id(1), Some(1), &saisie(None, vec![ligne("Pose", "0")])).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        let lu = LireBrouillon { devis: &m }.executer(&a, &id(1)).await.unwrap();
        assert_eq!((lu.brouillon.version.valeur(), lu.brouillon.donnee.lignes()[0].quantite().to_string()), (1, "1".to_string()), "rien ne change");
    });
}

#[test] // @edge — aucun brouillon ; toutes les lignes retirées ; client changé ; plusieurs « à
        // rattacher » ; suppression d'un brouillon modifié ailleurs entre-temps : conflit, rien n'est
        // supprimé ; deux modifications depuis la même version : une seule passe
fn edge_bords_de_4_2() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa");
    m.client("a", &id(101), "Bintou");
    bloquer(async {
        assert!(ListerBrouillons { devis: &m }.executer(&a).await.unwrap().is_empty());
        let creer = CreerBrouillon { devis: &m, clients: &m, regle: None };
        creer.executer(&a, &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "1")])).await.unwrap();
        creer.executer(&a, &id(2), &saisie(None, vec![])).await.unwrap();
        creer.executer(&a, &id(3), &saisie(None, vec![])).await.unwrap();
        assert_eq!(ListerBrouillons { devis: &m }.executer(&a).await.unwrap().iter().filter(|b| b.brouillon.donnee.a_rattacher()).count(), 2);
        let modifier = ModifierBrouillon { devis: &m, clients: &m, regle: None };
        let vide = modifier.executer(&a, &id(1), Some(1), &saisie(Some(id(101)), vec![])).await.unwrap();
        assert!(vide.brouillon.donnee.lignes().is_empty());
        assert_eq!(vide.client.unwrap().nom, "Bintou", "client changé");
        let perime = SupprimerBrouillon { devis: &m }.executer(&a, &id(1), Some(1)).await.unwrap_err();
        assert!(matches!(perime, RefusEcriture::Conflit(v) if v.version.valeur() == 2), "modifié ailleurs : rien n'est supprimé");
        assert!(LireBrouillon { devis: &m }.executer(&a, &id(1)).await.is_ok());
        let (x, y) = (saisie(None, vec![ligne("X", "1")]), saisie(None, vec![ligne("Y", "1")]));
        let un = id(1);
        let (p, q) = tokio::join!(modifier.executer(&a, &un, Some(2), &x), modifier.executer(&a, &un, Some(2), &y));
        assert!(p.is_ok() != q.is_ok(), "une seule passe");
    });
}

#[test] // @security — le brouillon de B n'est ni lisible, ni modifiable, ni supprimable par A (même
        // réponse qu'un brouillon absent) et reste intact ; A ne rattache pas son brouillon au client
        // de B (introuvable, rien n'est écrit) ; la liste de A ne montre rien de B
fn security_brouillon_d_un_autre() {
    let m = Monde::default();
    let (a, b) = (ctx("a"), ctx("b"));
    m.client("b", &id(100), "Client de B");
    bloquer(async {
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&b, &id(7), &saisie(Some(id(100)), vec![ligne("De B", "1")])).await.unwrap();
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), &saisie(None, vec![])).await.unwrap();
        let modifier = ModifierBrouillon { devis: &m, clients: &m, regle: None };
        assert_eq!(modifier.executer(&a, &id(7), Some(1), &saisie(None, vec![])).await, modifier.executer(&a, &id(9), Some(1), &saisie(None, vec![])).await);
        assert_eq!(SupprimerBrouillon { devis: &m }.executer(&a, &id(7), Some(1)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert_eq!(modifier.executer(&a, &id(1), Some(1), &saisie(Some(id(100)), vec![])).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert!(LireBrouillon { devis: &m }.executer(&a, &id(1)).await.unwrap().brouillon.donnee.a_rattacher(), "rien n'est écrit");
        assert_eq!(ListerBrouillons { devis: &m }.executer(&a).await.unwrap().len(), 1);
        let de_b = LireBrouillon { devis: &m }.executer(&b, &id(7)).await.unwrap();
        assert_eq!((de_b.brouillon.version.valeur(), de_b.brouillon.donnee.lignes()[0].designation()), (1, "De B"), "intact");
    });
}

fn refus_archive<T>(r: &Result<T, RefusEcriture<BrouillonDeDevis>>) -> bool {
    matches!(r, Err(RefusEcriture::Autre(ErreurApplication::Refusee { code, .. })) if *code == domaine::clients::CODE_CLIENT_ARCHIVE)
}

#[test] // @happy (3.7) — un brouillon qui avait déjà le client archivé le garde : ses lignes se modifient
fn happy_3_7_brouillon_garde_son_client_archive() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa Diallo");
    bloquer(async {
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await.unwrap();
        m.archiver("a", &id(100));
        let b = ModifierBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), Some(1), &saisie(Some(id(100)), vec![ligne("Pose", "4")])).await.unwrap();
        assert_eq!(b.brouillon.donnee.client(), Some(id(100).as_str()));
    });
}

#[test] // @negative (3.7) — un client archivé ne se rattache à aucun nouveau brouillon, ni par
        // création, ni par changement de client : refusé (`client_archive`), rien n'est écrit
fn negative_3_7_client_archive_refuse() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa Diallo");
    m.client("a", &id(101), "Moussa");
    m.archiver("a", &id(100));
    bloquer(async {
        let r = CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await;
        assert!(refus_archive(&r));
        assert!(LireBrouillon { devis: &m }.executer(&a, &id(1)).await.is_err(), "rien n'est écrit");
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(2), &saisie(Some(id(101)), vec![ligne("Pose", "3")])).await.unwrap();
        let r = ModifierBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(2), Some(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await;
        assert!(refus_archive(&r));
        assert_eq!(LireBrouillon { devis: &m }.executer(&a, &id(2)).await.unwrap().brouillon.donnee.client(), Some(id(101).as_str()), "inchangé");
    });
}

#[test] // @edge (3.7) — « à rattacher » puis un client archivé : refusé ; un client rétabli se rattache
fn edge_3_7_a_rattacher_puis_retabli() {
    let m = Monde::default();
    let a = ctx("a");
    m.client("a", &id(100), "Awa Diallo");
    m.archiver("a", &id(100));
    bloquer(async {
        CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&a, &id(1), &saisie(None, vec![ligne("Pose", "3")])).await.unwrap();
        let modifier = ModifierBrouillon { devis: &m, clients: &m, regle: None };
        assert!(refus_archive(&modifier.executer(&a, &id(1), Some(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await));
        m.archives.lock().unwrap().clear();
        modifier.executer(&a, &id(1), Some(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await.unwrap();
    });
}

#[test] // @security (3.7) — le client archivé de B reste introuvable pour A (jamais « archivé » : rien
        // ne dit à A qu'il existe)
fn security_3_7_archive_d_un_autre_introuvable() {
    let m = Monde::default();
    m.client("b", &id(100), "Client de B");
    m.archiver("b", &id(100));
    bloquer(async {
        let r = CreerBrouillon { devis: &m, clients: &m, regle: None }.executer(&ctx("a"), &id(1), &saisie(Some(id(100)), vec![ligne("Pose", "3")])).await;
        assert_eq!(r.map(|_| ()), Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    });
}
