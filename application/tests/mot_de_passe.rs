//! Cas d'usage du mot de passe (story 1.3) sur de faux adaptateurs en mémoire : quatre classes.
//! Le faux de `OublisDeMotDePasse` applique la règle du domaine (`message_permis`) comme le fera
//! l'adaptateur, dans sa transaction ; la preuve sur la base réelle est dans `adaptateurs/tests`.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use application::identite::{Contexte, NOUVEAU_MOT_DE_PASSE_DUREE_S};
use application::mot_de_passe::{ChangerMotDePasse, MotDePasseOublie, MESSAGE_ACTUEL_FAUX};
use application::ErreurApplication;
use domaine::identite::{Adresse, Compte, DepotComptes, EtatCompte, Hacheur};
use domaine::mot_de_passe::{message_permis, ChangementsDeMotDePasse, OublisDeMotDePasse};
use domaine::RepoError;

#[derive(Default)]
struct Memoire {
    comptes: RefCell<HashMap<String, (Compte, Option<String>)>>,
    /// Sessions : (compte, fermée ?).
    sessions: RefCell<HashMap<String, (String, bool)>>,
    /// Messages « nouveau mot de passe » déposés : (adresse, moment, échéance du lien).
    deposes: RefCell<Vec<(String, i64, i64)>>,
    n: Cell<u32>,
}

impl Memoire {
    fn compte(&self, adresse: &str, mdp: &str, etat: EtatCompte) -> String {
        let id = format!("compte-{}", self.comptes.borrow().len());
        let c = Compte { id: id.clone(), adresse: Adresse::new(adresse).unwrap(), etat, echecs: 0, verrouille_jusqua: None };
        self.comptes.borrow_mut().insert(id.clone(), (c, Some(format!("h:{mdp}"))));
        id
    }
    fn session(&self, compte: &str) -> Contexte {
        self.n.set(self.n.get() + 1);
        let id = format!("s-{}", self.n.get());
        self.sessions.borrow_mut().insert(id.clone(), (compte.into(), false));
        Contexte { compte_id: compte.into(), session_id: id }
    }
    fn ouverte(&self, ctx: &Contexte) -> bool {
        !self.sessions.borrow()[&ctx.session_id].1
    }
    fn empreinte(&self, compte: &str) -> Option<String> {
        self.comptes.borrow()[compte].1.clone()
    }
}

impl DepotComptes for Memoire {
    async fn par_adresse(&self, a: &Adresse) -> Result<Option<(Compte, Option<String>)>, RepoError> {
        Ok(self.comptes.borrow().values().find(|(c, _)| &c.adresse == a).cloned())
    }
    async fn par_id(&self, id: &str) -> Result<Option<Compte>, RepoError> {
        Ok(self.comptes.borrow().get(id).map(|(c, _)| c.clone()))
    }
    async fn noter_echec(&self, id: &str, t: i64) -> Result<(), RepoError> {
        if let Some((c, _)) = self.comptes.borrow_mut().get_mut(id) {
            c.echec(t);
        }
        Ok(())
    }
    async fn noter_succes(&self, _id: &str) -> Result<(), RepoError> {
        Ok(())
    }
    async fn changer_mot_de_passe(&self, _id: &str, _e: &str, _t: i64) -> Result<(), RepoError> {
        unreachable!("1.3 : changer depuis « Mon compte » garde la session qui fait le changement")
    }
}

impl ChangementsDeMotDePasse for Memoire {
    async fn empreinte_actuelle(&self, compte_id: &str) -> Result<Option<String>, RepoError> {
        Ok(self.comptes.borrow().get(compte_id).and_then(|(_, e)| e.clone()))
    }
    async fn remplacer(&self, compte_id: &str, empreinte: &str, gardee: &str, _t: i64) -> Result<(), RepoError> {
        if let Some((c, e)) = self.comptes.borrow_mut().get_mut(compte_id) {
            c.succes();
            *e = Some(empreinte.into());
        }
        for (id, (compte, fermee)) in self.sessions.borrow_mut().iter_mut() {
            if compte.as_str() == compte_id && id != gardee {
                *fermee = true;
            }
        }
        Ok(())
    }
}

impl OublisDeMotDePasse for Memoire {
    async fn demander(&self, adresse: &Adresse, _base: &str, t: i64, exp: i64) -> Result<Option<String>, RepoError> {
        let etat = self.comptes.borrow().values().find(|(c, _)| &c.adresse == adresse).map(|(c, _)| c.etat);
        let deposes: Vec<i64> = self.deposes.borrow().iter().filter(|(a, ..)| a == adresse.as_str()).map(|(_, d, _)| *d).collect();
        if !message_permis(etat, &deposes, t) {
            return Ok(None);
        }
        self.deposes.borrow_mut().push((adresse.as_str().into(), t, exp));
        Ok(Some(format!("message-{}", self.deposes.borrow().len())))
    }
}

/// Faux hacheur qui compte ses vérifications factices.
#[derive(Default)]
struct Hach {
    factices: Cell<u32>,
}
impl Hacheur for Hach {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError> {
        Ok(format!("h:{mdp}"))
    }
    async fn verifier(&self, mdp: &str, e: Option<&str>) -> bool {
        match e {
            Some(e) => e == format!("h:{mdp}"),
            None => {
                self.factices.set(self.factices.get() + 1);
                false
            }
        }
    }
}

const MDP: &str = "un mot de passe assez long";
const NOUVEAU: &str = "un nouveau mot de passe";
const BASE: &str = "https://devis.exemple.invalid";
const T: i64 = 1_800_000_000;

fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — demande pour un compte actif : un message, lien d'une heure ; changer depuis
        // « Mon compte » : le nouveau remplace l'ancien
fn happy_demande_et_changement() {
    let m = Memoire::default();
    let h = Hach::default();
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let issue = MotDePasseOublie { oublis: &m, base: Some(BASE) }.executer(" Awa@Exemple.INVALID ", T).await.unwrap();
        assert!(issue.is_some(), "un message est déposé");
        assert_eq!(m.deposes.borrow()[0], ("awa@exemple.invalid".to_string(), T, T + NOUVEAU_MOT_DE_PASSE_DUREE_S));
        let ctx = m.session(&id);
        ChangerMotDePasse { comptes: &m, changements: &m, hacheur: &h }.executer(&ctx, MDP, NOUVEAU, T).await.unwrap();
        assert_eq!(m.empreinte(&id).as_deref(), Some("h:un nouveau mot de passe"));
    });
}

#[test] // @negative — adresse sans compte : même réponse, rien ne part ; adresse vide ou mal formée ;
        // nouveau mot de passe hors bornes ; mot de passe actuel faux ou vide ; sans adresse publique
fn negative_refus() {
    let m = Memoire::default();
    let h = Hach::default();
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    m.compte("attente@exemple.invalid", MDP, EtatCompte::EnAttente);
    bloquer(async {
        let oubli = MotDePasseOublie { oublis: &m, base: Some(BASE) };
        assert_eq!(oubli.executer("personne@exemple.invalid", T).await, Ok(None));
        assert_eq!(oubli.executer("attente@exemple.invalid", T).await, Ok(None), "compte en attente : rien ne part");
        assert!(m.deposes.borrow().is_empty());
        assert!(matches!(oubli.executer("  ", T).await, Err(ErreurApplication::Validation(_))));
        assert!(matches!(oubli.executer("pas une adresse", T).await, Err(ErreurApplication::Validation(_))));
        assert_eq!(MotDePasseOublie { oublis: &m, base: None }.executer("awa@exemple.invalid", T).await, Err(ErreurApplication::Indisponible));
        let ctx = m.session(&id);
        let changer = ChangerMotDePasse { comptes: &m, changements: &m, hacheur: &h };
        for nouveau in ["a".repeat(11), "a".repeat(129)] {
            assert!(matches!(changer.executer(&ctx, MDP, &nouveau, T).await, Err(ErreurApplication::Validation(_))));
        }
        assert_eq!(changer.executer(&ctx, "pas le bon", NOUVEAU, T).await, Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_FAUX.into()])));
        assert!(matches!(changer.executer(&ctx, "", NOUVEAU, T).await, Err(ErreurApplication::Validation(_))));
        assert_eq!(m.empreinte(&id).as_deref(), Some("h:un mot de passe assez long"), "rien n'a changé");
        assert!(m.ouverte(&ctx), "la session reste ouverte : un refus n'est pas une fin de session");
    });
}

#[test] // @edge — deux demandes de suite : la seconde, trop proche, ne part pas ; après 15 minutes,
        // elle part ; nouveau identique à l'actuel : accepté ; compte verrouillé : la demande part,
        // le changement est refusé
fn edge_bords() {
    let m = Memoire::default();
    let h = Hach::default();
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let oubli = MotDePasseOublie { oublis: &m, base: Some(BASE) };
        assert!(oubli.executer("awa@exemple.invalid", T).await.unwrap().is_some());
        assert!(oubli.executer("awa@exemple.invalid", T + 60).await.unwrap().is_none(), "freinée");
        assert!(oubli.executer("awa@exemple.invalid", T + 15 * 60).await.unwrap().is_some());
        let ctx = m.session(&id);
        let changer = ChangerMotDePasse { comptes: &m, changements: &m, hacheur: &h };
        changer.executer(&ctx, MDP, MDP, T).await.unwrap();
        for _ in 0..5 {
            let _ = changer.executer(&ctx, "pas le bon", NOUVEAU, T).await;
        }
        assert_eq!(changer.executer(&ctx, MDP, NOUVEAU, T + 1).await, Err(ErreurApplication::TropDEssais), "verrouillé");
        assert!(oubli.executer("awa@exemple.invalid", T + 30 * 60).await.unwrap().is_some(), "compte verrouillé : le lien part");
    });
}

#[test] // @security — réponse identique, compte ou non ; demandes répétées freinées ; l'actuel est
        // exigé ; seules les AUTRES sessions sont fermées ; on ne change que son propre compte ;
        // compte verrouillé : vérification factice
fn security_identique_et_sessions() {
    let m = Memoire::default();
    let h = Hach::default();
    let a = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    let b = m.compte("boubacar@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let oubli = MotDePasseOublie { oublis: &m, base: Some(BASE) };
        let avec = oubli.executer("awa@exemple.invalid", T).await.map(|_| ());
        let sans = oubli.executer("personne@exemple.invalid", T).await.map(|_| ());
        assert_eq!(avec, sans, "même réponse");
        for i in 1..=10 {
            let _ = oubli.executer("boubacar@exemple.invalid", T + i * 16 * 60).await;
        }
        assert_eq!(m.deposes.borrow().iter().filter(|(x, ..)| x.starts_with("boubacar")).count(), 5, "cinq par 24 heures");
        let ici = m.session(&a);
        let ailleurs = m.session(&a);
        let autre_compte = m.session(&b);
        let changer = ChangerMotDePasse { comptes: &m, changements: &m, hacheur: &h };
        changer.executer(&ici, MDP, NOUVEAU, T).await.unwrap();
        assert!(m.ouverte(&ici) && !m.ouverte(&ailleurs), "la session du changement reste, l'autre est fermée");
        assert!(m.ouverte(&autre_compte), "un autre compte n'est pas touché");
        assert_eq!(m.empreinte(&b).as_deref(), Some("h:un mot de passe assez long"));
        for _ in 0..5 {
            let _ = changer.executer(&ici, "pas le bon", MDP, T).await;
        }
        let f = h.factices.get();
        assert_eq!(changer.executer(&ici, NOUVEAU, MDP, T).await, Err(ErreurApplication::TropDEssais));
        assert_eq!(h.factices.get() - f, 1, "verrouillé : une vérification factice, au même coût");
    });
}
