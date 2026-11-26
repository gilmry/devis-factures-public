//! Chercher ses clients (story 3.5) sur un faux adaptateur en mémoire, qui plie comme le vrai pour
//! les cas sans accent (minuscules, espaces) : texte vide = liste entière, borne des 50 avec
//! « affinez », borne de longueur comptée avant pliage, aucun client d'un autre compte. Le pliage des
//! accents, l'échappement de `%`, `_`, `\` et la tâche de démarrage sont prouvés sur la base réelle
//! (`adaptateurs/tests/recherche.rs`).
use std::sync::Mutex;

use application::clients::{message_recherche_longue, ChercherClients};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{ClientEnLigne, FicheClient, LecturesClients, RechercheClients, SaisieClient, TypeDeClient, RECHERCHE_MAX, RESULTATS_MAX};
use domaine::ecriture::Versionnee;
use domaine::version::Version;
use domaine::RepoError;

#[derive(Default)]
struct Fiches(Mutex<Vec<(String, ClientEnLigne)>>);

fn plier(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Fiches {
    fn ajouter(&self, compte: &str, n: usize, nom: &str) {
        let f = FicheClient::new(&SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }).unwrap();
        self.0.lock().unwrap().push((compte.into(), ClientEnLigne { id: format!("{n:04}"), fiche: Versionnee { donnee: f, version: Version::initiale() }, archive_le: None }));
    }
}

impl LecturesClients for Fiches {
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().iter().filter(|(c, _)| c == compte).map(|(_, f)| f.clone()).collect())
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().iter().find(|(c, f)| c == compte && f.id == id).map(|(_, f)| f.clone()))
    }
}

impl RechercheClients for Fiches {
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize, _archives: bool) -> Result<Vec<ClientEnLigne>, RepoError> {
        let t = plier(texte);
        let mut v: Vec<ClientEnLigne> = self.0.lock().unwrap().iter().filter(|(c, f)| c == compte && plier(f.fiche.donnee.nom()).contains(&t)).map(|(_, f)| f.clone()).collect();
        v.sort_by_key(|f| plier(f.fiche.donnee.nom()));
        v.truncate(au_plus);
        Ok(v)
    }
}

fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}
fn noms(r: &application::clients::Recherche) -> Vec<String> {
    r.clients.iter().map(|c| c.fiche.donnee.nom().to_string()).collect()
}

#[test] // @happy — par début de nom, par partie de nom ; casse et espaces autour sans effet
fn happy_debut_et_partie() {
    let f = Fiches::default();
    for (n, nom) in ["Awa Diallo", "Atelier du Fleuve", "Moussa"].iter().enumerate() {
        f.ajouter("a", n, nom);
    }
    let c = ChercherClients { clients: &f };
    assert_eq!(noms(&bloquer(c.executer(&ctx("a"), "aw", false)).unwrap()), ["Awa Diallo"]);
    assert_eq!(noms(&bloquer(c.executer(&ctx("a"), "  FLEUVE ", false)).unwrap()), ["Atelier du Fleuve"]);
    assert_eq!(noms(&bloquer(c.executer(&ctx("a"), "a", false)).unwrap()), ["Atelier du Fleuve", "Awa Diallo", "Moussa"], "rangés par nom");
}

#[test] // @negative — aucun résultat ; texte plus long que la borne du nom : refusé, sans troncature ;
        // à la borne exacte : accepté
fn negative_aucun_et_trop_long() {
    let f = Fiches::default();
    f.ajouter("a", 1, "Awa");
    let c = ChercherClients { clients: &f };
    let r = bloquer(c.executer(&ctx("a"), "zz", false)).unwrap();
    assert!(r.clients.is_empty() && !r.affinez);
    assert_eq!(bloquer(c.executer(&ctx("a"), &"é".repeat(RECHERCHE_MAX + 1), false)), Err(ErreurApplication::Validation(vec![message_recherche_longue()])));
    assert!(bloquer(c.executer(&ctx("a"), &"é".repeat(RECHERCHE_MAX), false)).is_ok(), "à la borne exacte");
    assert!(bloquer(c.executer(&ctx("a"), &format!("  {}  ", "é".repeat(RECHERCHE_MAX)), false)).is_ok(), "espaces autour non comptés");
}

#[test] // @edge — 51 correspondances : 50 montrées et « affinez » ; texte vide avec plus de 50
        // clients : la liste entière, sans « affinez » ; deux clients du même nom
fn edge_borne_et_texte_vide() {
    let f = Fiches::default();
    for n in 0..RESULTATS_MAX + 1 {
        f.ajouter("a", n, &format!("Client {n:03}"));
    }
    f.ajouter("a", 900, "Awa");
    f.ajouter("a", 901, "Awa");
    let c = ChercherClients { clients: &f };
    let r = bloquer(c.executer(&ctx("a"), "client", false)).unwrap();
    assert_eq!((r.clients.len(), r.affinez), (RESULTATS_MAX, true));
    let tous = bloquer(c.executer(&ctx("a"), "   ", false)).unwrap();
    assert_eq!((tous.clients.len(), tous.affinez), (RESULTATS_MAX + 3, false), "texte vide : ListerClients");
    assert_eq!(bloquer(c.executer(&ctx("a"), "awa", false)).unwrap().clients.len(), 2);
}

#[test] // @security — la recherche ne trouve que mes clients ; un texte piégé est un texte comme un autre
fn security_mes_clients() {
    let f = Fiches::default();
    f.ajouter("b", 1, "Client de B");
    f.ajouter("a", 2, "<script>alert(1)</script>");
    let c = ChercherClients { clients: &f };
    assert!(bloquer(c.executer(&ctx("a"), "client de b", false)).unwrap().clients.is_empty());
    assert_eq!(noms(&bloquer(c.executer(&ctx("a"), "<script>", false)).unwrap()), ["<script>alert(1)</script>"]);
    for _ in 0..100 {
        bloquer(c.executer(&ctx("a"), "x", false)).unwrap();
    }
}
