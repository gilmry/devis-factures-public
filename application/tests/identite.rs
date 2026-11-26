//! Cas d'usage de l'identité (S0.8) sur de faux adaptateurs en mémoire : quatre classes.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use application::identite::{
    AdresseDuCompte, Contexte, ContexteDeSession, EmettreLien, NouveauMotDePasseParLien, SeConnecter, SeDeconnecter, SESSION_DUREE_S,
};
use application::ErreurApplication;
use domaine::identite::{Adresse, Compte, DepotComptes, EtatCompte, EtatSession, Hacheur, LiensUniques, Session, Sessions, UsageLien};
use domaine::RepoError;

#[derive(Default)]
struct Memoire {
    comptes: RefCell<HashMap<String, (Compte, Option<String>)>>,
    sessions: RefCell<HashMap<String, (Session, Option<i64>)>>,
    liens: RefCell<HashMap<String, (String, UsageLien, i64, bool)>>,
    n: Cell<u32>,
}

impl Memoire {
    fn compte(&self, adresse: &str, mdp: &str, etat: EtatCompte) -> String {
        let id = format!("compte-{}", self.comptes.borrow().len());
        let c = Compte { id: id.clone(), adresse: Adresse::new(adresse).unwrap(), etat, echecs: 0, verrouille_jusqua: None };
        self.comptes.borrow_mut().insert(id.clone(), (c, Some(format!("h:{mdp}"))));
        id
    }
    fn secret(&self) -> String {
        self.n.set(self.n.get() + 1);
        format!("{:064x}", self.n.get())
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
    async fn noter_succes(&self, id: &str) -> Result<(), RepoError> {
        if let Some((c, _)) = self.comptes.borrow_mut().get_mut(id) {
            c.succes();
        }
        Ok(())
    }
    async fn changer_mot_de_passe(&self, id: &str, e: &str, t: i64) -> Result<(), RepoError> {
        if let Some((c, h)) = self.comptes.borrow_mut().get_mut(id) {
            c.succes();
            *h = Some(e.to_string());
        }
        for (s, fermee) in self.sessions.borrow_mut().values_mut() {
            if s.compte_id == id {
                *fermee = Some(t);
            }
        }
        Ok(())
    }
}

impl Sessions for Memoire {
    async fn ouvrir(&self, compte_id: &str, _t: i64, exp: i64) -> Result<String, RepoError> {
        let secret = self.secret();
        let s = Session { id: format!("s-{secret}"), compte_id: compte_id.into(), etat: EtatSession::Complete, expire_le: exp };
        self.sessions.borrow_mut().insert(secret.clone(), (s, None));
        Ok(secret)
    }
    async fn resoudre(&self, secret: &str, t: i64) -> Result<Option<Session>, RepoError> {
        Ok(self.sessions.borrow().get(secret).filter(|(s, f)| f.is_none() && s.expire_le > t).map(|(s, _)| s.clone()))
    }
    async fn prolonger(&self, id: &str, exp: i64) -> Result<(), RepoError> {
        for (s, _) in self.sessions.borrow_mut().values_mut() {
            if s.id == id {
                s.expire_le = exp;
            }
        }
        Ok(())
    }
    async fn fermer(&self, id: &str, t: i64) -> Result<(), RepoError> {
        for (s, f) in self.sessions.borrow_mut().values_mut() {
            if s.id == id {
                *f = Some(t);
            }
        }
        Ok(())
    }
}

impl LiensUniques for Memoire {
    async fn creer(&self, compte_id: &str, usage: UsageLien, _t: i64, exp: i64) -> Result<String, RepoError> {
        let secret = self.secret();
        self.liens.borrow_mut().insert(secret.clone(), (compte_id.into(), usage, exp, false));
        Ok(secret)
    }
    async fn consommer(&self, secret: &str, usage: UsageLien, t: i64) -> Result<Option<String>, RepoError> {
        let mut liens = self.liens.borrow_mut();
        match liens.get_mut(secret) {
            Some((c, u, exp, utilise)) if *u == usage && !*utilise && *exp > t => {
                *utilise = true;
                Ok(Some(c.clone()))
            }
            _ => Ok(None),
        }
    }
}

/// Faux hacheur qui compte ses vérifications (réelles et factices).
#[derive(Default)]
struct Hach {
    verifications: Cell<u32>,
    factices: Cell<u32>,
}
impl Hacheur for Hach {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError> {
        Ok(format!("h:{mdp}"))
    }
    async fn verifier(&self, mdp: &str, e: Option<&str>) -> bool {
        self.verifications.set(self.verifications.get() + 1);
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
const T: i64 = 1_800_000_000;

fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — ouvrir, lire, fermer une session ; lien créé puis consommé
fn ouvrir_lire_fermer_et_lien() {
    let m = Memoire::default();
    let h = Hach::default();
    m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let (etat, secret) = SeConnecter { comptes: &m, sessions: &m, hacheur: &h }.executer("Awa@Exemple.invalid ", MDP, T).await.unwrap();
        assert_eq!(etat.as_str(), "complete");
        let ctx = ContexteDeSession { comptes: &m, sessions: &m }.executer(&secret, T + 10).await.unwrap();
        SeDeconnecter { sessions: &m }.executer(&ctx, T + 20).await.unwrap();
        assert_eq!(ContexteDeSession { comptes: &m, sessions: &m }.executer(&secret, T + 30).await, Err(ErreurApplication::NonIdentifie));
        let lien = EmettreLien { liens: &m }.executer(&ctx.compte_id, UsageLien::NouveauMotDePasse, T).await.unwrap();
        NouveauMotDePasseParLien { comptes: &m, liens: &m, hacheur: &h }.executer(&lien, "un nouveau mot de passe", T + 60).await.unwrap();
        assert!(SeConnecter { comptes: &m, sessions: &m, hacheur: &h }.executer("awa@exemple.invalid", "un nouveau mot de passe", T + 70).await.is_ok());
    });
}

#[test] // @negative — mauvais mot de passe, adresse inconnue, bornes du mot de passe, liens refusés
fn refus() {
    let m = Memoire::default();
    let h = Hach::default();
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let c = SeConnecter { comptes: &m, sessions: &m, hacheur: &h };
        for (adresse, mdp) in [("awa@exemple.invalid", "mauvais mot de passe"), ("inconnue@exemple.invalid", MDP), ("pas une adresse", MDP)] {
            assert_eq!(c.executer(adresse, mdp, T).await, Err(ErreurApplication::NonIdentifie));
        }
        let choisir = NouveauMotDePasseParLien { comptes: &m, liens: &m, hacheur: &h };
        let lien = EmettreLien { liens: &m }.executer(&id, UsageLien::NouveauMotDePasse, T).await.unwrap();
        assert!(matches!(choisir.executer(&lien, &"a".repeat(11), T).await, Err(ErreurApplication::Validation(_))));
        assert!(matches!(choisir.executer(&lien, &"a".repeat(129), T).await, Err(ErreurApplication::Validation(_))));
        assert_eq!(choisir.executer(&"0".repeat(64), MDP, T).await, Err(ErreurApplication::Introuvable), "lien inconnu");
        assert_eq!(choisir.executer(&lien, MDP, T + 3601).await, Err(ErreurApplication::Introuvable), "lien échu");
        choisir.executer(&lien, MDP, T + 10).await.unwrap();
        assert_eq!(choisir.executer(&lien, MDP, T + 20).await, Err(ErreurApplication::Introuvable), "lien déjà utilisé");
        let confirmation = EmettreLien { liens: &m }.executer(&id, UsageLien::Confirmation, T).await.unwrap();
        assert_eq!(choisir.executer(&confirmation, MDP, T).await, Err(ErreurApplication::Introuvable), "lien d'un autre usage");
    });
}

#[test] // @edge — deux sessions du même compte ; échéance ; session glissante ; verrou au 5e échec
fn bords() {
    let m = Memoire::default();
    let h = Hach::default();
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let c = SeConnecter { comptes: &m, sessions: &m, hacheur: &h };
        let (_, a) = c.executer("awa@exemple.invalid", MDP, T).await.unwrap();
        let (_, b) = c.executer("awa@exemple.invalid", MDP, T).await.unwrap();
        let lire = ContexteDeSession { comptes: &m, sessions: &m };
        let ctx_a = lire.executer(&a, T + 1).await.unwrap();
        SeDeconnecter { sessions: &m }.executer(&ctx_a, T + 2).await.unwrap();
        assert!(lire.executer(&b, T + 3).await.is_ok(), "fermer une session laisse l'autre ouverte");
        // Glissante : utilisée au 29e jour, elle vit encore 30 jours.
        assert!(lire.executer(&b, T + 29 * 86400).await.is_ok());
        assert!(lire.executer(&b, T + 29 * 86400 + SESSION_DUREE_S - 10).await.is_ok());
        assert_eq!(lire.executer(&b, T + 29 * 86400 + 2 * SESSION_DUREE_S).await, Err(ErreurApplication::NonIdentifie), "échue");
        for _ in 0..5 {
            assert!(c.executer("awa@exemple.invalid", "mauvais mot de passe", T).await.is_err());
        }
        assert_eq!(c.executer("awa@exemple.invalid", MDP, T + 1).await, Err(ErreurApplication::NonIdentifie), "verrouillé : même le bon mot de passe");
        assert!(c.executer("awa@exemple.invalid", MDP, T + 61).await.is_ok(), "verrou levé à l'échéance");
        assert_eq!(m.comptes.borrow()[&id].0.echecs, 0);
    });
}

#[test] // @security — réponse identique et vérification factice ; compte non actif refusé ; un
        // nouveau mot de passe ferme les sessions et lève le verrou
fn securite() {
    let m = Memoire::default();
    let h = Hach::default();
    m.compte("attente@exemple.invalid", MDP, EtatCompte::EnAttente);
    m.compte("ferme@exemple.invalid", MDP, EtatCompte::Ferme);
    let id = m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let c = SeConnecter { comptes: &m, sessions: &m, hacheur: &h };
        // Chaque échec coûte exactement une vérification ; factice quand rien n'est à vérifier.
        let cas = [
            ("inconnue@exemple.invalid", MDP, 1),
            ("attente@exemple.invalid", MDP, 1),
            ("ferme@exemple.invalid", MDP, 1),
            ("awa@exemple.invalid", "mauvais mot de passe", 0),
        ];
        for (adresse, mdp, factices) in cas {
            let (v, f) = (h.verifications.get(), h.factices.get());
            assert_eq!(c.executer(adresse, mdp, T).await, Err(ErreurApplication::NonIdentifie), "{adresse}");
            assert_eq!((h.verifications.get() - v, h.factices.get() - f), (1, factices), "{adresse}");
        }
        for _ in 0..4 {
            let _ = c.executer("awa@exemple.invalid", "mauvais mot de passe", T).await;
        }
        let (v, f) = (h.verifications.get(), h.factices.get());
        assert_eq!(c.executer("awa@exemple.invalid", MDP, T).await, Err(ErreurApplication::NonIdentifie), "verrouillé");
        assert_eq!((h.verifications.get() - v, h.factices.get() - f), (1, 1), "verrouillé : vérification factice");
        let (_, s) = { m.comptes.borrow_mut().get_mut(&id).unwrap().0.succes(); c.executer("awa@exemple.invalid", MDP, T).await.unwrap() };
        for _ in 0..5 {
            let _ = c.executer("awa@exemple.invalid", "mauvais mot de passe", T).await;
        }
        let lien = EmettreLien { liens: &m }.executer(&id, UsageLien::NouveauMotDePasse, T).await.unwrap();
        NouveauMotDePasseParLien { comptes: &m, liens: &m, hacheur: &h }.executer(&lien, "un nouveau mot de passe", T).await.unwrap();
        assert_eq!(ContexteDeSession { comptes: &m, sessions: &m }.executer(&s, T + 1).await, Err(ErreurApplication::NonIdentifie), "sessions fermées");
        assert!(c.executer("awa@exemple.invalid", "un nouveau mot de passe", T + 2).await.is_ok(), "verrou levé");
    });
}

#[test] // story 1.2 — « Mon compte » : l'adresse du compte de la session (@happy), et d'aucun autre ;
        // un compte disparu ne se lit pas (@negative)
fn adresse_du_compte() {
    let m = Memoire::default();
    let h = Hach::default();
    m.compte("awa@exemple.invalid", MDP, EtatCompte::Actif);
    m.compte("boubacar@exemple.invalid", MDP, EtatCompte::Actif);
    bloquer(async {
        let (_, s) = SeConnecter { comptes: &m, sessions: &m, hacheur: &h }.executer("boubacar@exemple.invalid", MDP, T).await.unwrap();
        let ctx = ContexteDeSession { comptes: &m, sessions: &m }.executer(&s, T + 1).await.unwrap();
        assert_eq!(AdresseDuCompte { comptes: &m }.executer(&ctx).await.unwrap().as_str(), "boubacar@exemple.invalid");
        let disparu = Contexte { compte_id: "aucun".into(), session_id: ctx.session_id.clone() };
        assert_eq!(AdresseDuCompte { comptes: &m }.executer(&disparu).await, Err(ErreurApplication::NonIdentifie));
    });
}
