//! Cas d'usage des clients (stories 3.1 à 3.3) sur un faux adaptateur en mémoire : clé (compte,
//! identifiant), comparaison et écriture atomiques sous un verrou. Quatre classes de tests. La preuve
//! sur la base réelle (deux requêtes simultanées, deux modes d'isolation) est dans
//! `adaptateurs/tests/clients.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::clients::{CreerClient, LireClient, ListerClients, ModifierClient};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{ClientEnLigne, FicheClient, LecturesClients, SaisieClient, TypeDeClient};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;

#[derive(Default, Clone)]
struct EnMemoire(Arc<Mutex<BTreeMap<(String, String), Versionnee<FicheClient>>>>);

impl DepotVersionne<FicheClient> for EnMemoire {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &FicheClient) -> Result<Insertion<FicheClient>, RepoError> {
        let mut t = self.0.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        if let Some(v) = t.get(&cle) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.insert(cle, v.clone());
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, donnee: &FicheClient) -> Result<Remplacement<FicheClient>, RepoError> {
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

impl LecturesClients for EnMemoire {
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        let mut v: Vec<ClientEnLigne> = self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|((c, _), _)| c == compte)
            .map(|((_, id), f)| ClientEnLigne { id: id.clone(), fiche: f.clone(), archive_le: None })
            .collect();
        v.sort_by(|a, b| (a.fiche.donnee.nom().to_lowercase(), &a.id).cmp(&(b.fiche.donnee.nom().to_lowercase(), &b.id)));
        Ok(v)
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().get(&(compte.into(), id.into())).map(|f| ClientEnLigne { id: id.into(), fiche: f.clone(), archive_le: None }))
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: format!("session-de-{compte}") }
}
fn saisie(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }
}
fn id(n: u32) -> String {
    format!("0190f3a2-7b1c-7d4e-8f00-{n:012}")
}

fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — 3.1 particulier et entreprise créés ; 3.2 liste puis fiche ; 3.3 téléphone changé
fn happy_creer_lister_lire_modifier() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        let c = CreerClient { clients: &d }.executer(&a, &id(1), &saisie("Zakari")).await.unwrap();
        assert_eq!((c.id.as_str(), c.fiche.version), (id(1).as_str(), Version::initiale()));
        let entreprise = SaisieClient { type_client: Some(TypeDeClient::Entreprise), telephone: Some("00 11".into()), ..saisie("atelier") };
        CreerClient { clients: &d }.executer(&a, &id(2).to_uppercase(), &entreprise).await.unwrap();
        let liste = ListerClients { clients: &d }.executer(&a, false).await.unwrap();
        assert_eq!(liste.iter().map(|c| c.fiche.donnee.nom()).collect::<Vec<_>>(), ["atelier", "Zakari"], "ordre par nom");
        assert_eq!(liste[0].id, id(2), "identifiant normalisé en minuscules");
        let lu = LireClient { clients: &d }.executer(&a, &id(2)).await.unwrap();
        assert_eq!(lu.fiche.donnee.telephone(), Some("00 11"));
        let modif = SaisieClient { telephone: Some("22 33".into()), ..entreprise };
        let m = ModifierClient { clients: &d }.executer(&a, &id(2), Some(1), &modif).await.unwrap();
        assert_eq!((m.fiche.version.valeur(), m.fiche.donnee.telephone()), (2, Some("22 33")));
    });
}

#[test] // @negative — nom vide : rien n'est créé ; nom effacé : refus, la fiche garde son contenu ;
        // fiche qui n'existe pas (lecture, modification) ; identifiant mal formé ; sans version
fn negative_refus() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        let r = CreerClient { clients: &d }.executer(&a, &id(1), &saisie("  ")).await.unwrap_err();
        assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec!["Le nom est obligatoire.".into()])));
        assert!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().is_empty(), "rien n'est créé");
        CreerClient { clients: &d }.executer(&a, &id(1), &saisie("Awa")).await.unwrap();
        let r = ModifierClient { clients: &d }.executer(&a, &id(1), Some(1), &saisie("")).await.unwrap_err();
        assert!(matches!(r, RefusEcriture::Autre(ErreurApplication::Validation(_))));
        assert_eq!(LireClient { clients: &d }.executer(&a, &id(1)).await.unwrap().fiche.donnee.nom(), "Awa", "contenu gardé");
        assert_eq!(LireClient { clients: &d }.executer(&a, &id(9)).await, Err(ErreurApplication::Introuvable));
        assert_eq!(LireClient { clients: &d }.executer(&a, "pas-un-identifiant").await, Err(ErreurApplication::Introuvable));
        assert_eq!(ModifierClient { clients: &d }.executer(&a, &id(9), Some(1), &saisie("Awa")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        assert!(matches!(ModifierClient { clients: &d }.executer(&a, &id(1), None, &saisie("Awa")).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
        assert!(matches!(CreerClient { clients: &d }.executer(&a, "42", &saisie("Awa")).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
    });
}

#[test] // @edge — deux clients du même nom : deux fiches ; double appui (création rejouée) : une seule ;
        // aucun client : liste vide ; plusieurs centaines ; enregistrement sans changement ; deux
        // modifications depuis la même version : une seule passe, l'autre voit la version en ligne
fn edge_bords() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        assert!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().is_empty());
        let creer = CreerClient { clients: &d };
        creer.executer(&a, &id(1), &saisie("Awa")).await.unwrap();
        creer.executer(&a, &id(2), &saisie("Awa")).await.unwrap();
        let rejouee = creer.executer(&a, &id(2), &saisie("Awa")).await.unwrap();
        assert_eq!(rejouee.fiche.version, Version::initiale(), "rejouée : la même réponse");
        for n in 3..303 {
            creer.executer(&a, &id(n), &saisie(&format!("Client {n:03}"))).await.unwrap();
        }
        assert_eq!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().len(), 302);
        let modifier = ModifierClient { clients: &d };
        let same = modifier.executer(&a, &id(1), Some(1), &saisie("Awa")).await.unwrap();
        assert_eq!(same.fiche.version.valeur(), 2, "enregistrer sans changement fait monter la version");
        let (b, c, i) = (saisie("Awa B"), saisie("Awa C"), id(1));
        let (x, y) = tokio::join!(modifier.executer(&a, &i, Some(2), &b), modifier.executer(&a, &i, Some(2), &c));
        let gagnant = if x.is_ok() { x.unwrap() } else { y.unwrap() };
        let perdant = modifier.executer(&a, &id(1), Some(2), &saisie("Awa D")).await.unwrap_err();
        assert_eq!(perdant, RefusEcriture::Conflit(gagnant.fiche.clone()), "conflit : la version en ligne, rien n'est écrasé");
    });
}

#[test] // @security — la fiche n'appartient qu'à celui qui la crée ; un identifiant d'un autre compte
        // n'existe pas pour A (lecture et modification : introuvable, à l'identique) ; tiré par
        // l'écran de A, il crée la fiche de A sans toucher celle de B ; la liste de A ne montre rien de B
fn security_cloisonnement() {
    let d = EnMemoire::default();
    let (a, b) = (ctx("a"), ctx("b"));
    bloquer(async {
        CreerClient { clients: &d }.executer(&b, &id(7), &saisie("Client de B")).await.unwrap();
        assert!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().is_empty());
        let absent = LireClient { clients: &d }.executer(&a, &id(99)).await;
        assert_eq!(LireClient { clients: &d }.executer(&a, &id(7)).await, absent, "même réponse qu'une fiche absente");
        assert_eq!(ModifierClient { clients: &d }.executer(&a, &id(7), Some(1), &saisie("pris")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        let de_a = CreerClient { clients: &d }.executer(&a, &id(7), &saisie("Client de A")).await.unwrap();
        assert_eq!(de_a.fiche.donnee.nom(), "Client de A");
        assert_eq!(LireClient { clients: &d }.executer(&b, &id(7)).await.unwrap().fiche.donnee.nom(), "Client de B", "la fiche de B est intacte");
    });
}
