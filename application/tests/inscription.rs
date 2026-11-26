//! Cas d'usage de l'inscription (story 1.1) sur un faux adaptateur en mémoire qui applique les
//! règles du domaine comme le fait l'adaptateur réel (une écriture par opération) : quatre classes.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use application::identite::{ContexteDeSession, SeConnecter};
use application::inscription::{ConfirmerAdresse, DemanderInscription, EffacerComptesEnAttente};
use application::ErreurApplication;
use domaine::courriel::{message, message_compte_existant, Message, SorteCourriel};
use domaine::identite::{Adresse, Compte, DepotComptes, EtatCompte, EtatSession, Hacheur, Session, Sessions};
use domaine::inscription::{decider, Decision, Inscriptions, IssueDemande, JOUR_S};
use domaine::RepoError;

#[derive(Default)]
struct Memoire {
    /// id → (compte, empreinte, créé le)
    comptes: RefCell<HashMap<String, (Compte, Option<String>, i64)>>,
    /// secret → (compte, expire le, utilisé)
    liens: RefCell<HashMap<String, (String, i64, bool)>>,
    /// (compte, message, déposé le)
    file: RefCell<Vec<(String, Message, i64)>>,
    sessions: RefCell<HashMap<String, Session>>,
    n: Cell<u32>,
}

impl Memoire {
    fn suivant(&self) -> u32 {
        self.n.set(self.n.get() + 1);
        self.n.get()
    }
    fn par_adresse(&self, a: &Adresse) -> Option<String> {
        self.comptes.borrow().iter().find(|(_, (c, _, _))| &c.adresse == a).map(|(id, _)| id.clone())
    }
    fn messages(&self, a: &str) -> Vec<Message> {
        self.file.borrow().iter().filter(|(_, m, _)| m.destinataire.as_str() == a).map(|(_, m, _)| m.clone()).collect()
    }
    fn lien_du_dernier(&self, a: &str) -> String {
        let corps = self.messages(a).last().unwrap().corps.clone();
        corps.split('#').nth(1).unwrap()[..64].to_string()
    }
    fn lien_vivant(&self, compte: &str, t: i64) -> bool {
        self.liens.borrow().values().any(|(c, exp, u)| c == compte && !*u && *exp > t)
    }
}

impl Inscriptions for Memoire {
    async fn demander(&self, a: &Adresse, base: &str, t: i64, exp: i64) -> Result<IssueDemande, RepoError> {
        if let Some(id) = self.par_adresse(a) {
            let attente = self.comptes.borrow()[&id].0.etat == EtatCompte::EnAttente;
            if attente && !self.lien_vivant(&id, t) {
                self.comptes.borrow_mut().remove(&id);
                self.file.borrow_mut().retain(|(c, _, _)| c != &id);
            }
        }
        let id = match self.par_adresse(a) {
            Some(id) => id,
            None => {
                let id = format!("compte-{}", self.suivant());
                let c = Compte { id: id.clone(), adresse: a.clone(), etat: EtatCompte::EnAttente, echecs: 0, verrouille_jusqua: None };
                self.comptes.borrow_mut().insert(id.clone(), (c, None, t));
                id
            }
        };
        let etat = self.comptes.borrow()[&id].0.etat;
        let deposes: Vec<i64> = self.file.borrow().iter().filter(|(c, m, _)| c == &id && &m.destinataire == a).map(|(_, _, d)| *d).collect();
        let m = match decider(etat, &deposes, t) {
            Decision::EnvoyerConfirmation => {
                for (c, _, u) in self.liens.borrow_mut().values_mut() {
                    if c == &id {
                        *u = true;
                    }
                }
                let secret = format!("{:064x}", self.suivant());
                self.liens.borrow_mut().insert(secret.clone(), (id.clone(), exp, false));
                message(SorteCourriel::Confirmation, a.clone(), base, &secret)?
            }
            Decision::EnvoyerCompteExistant => message_compte_existant(a.clone(), base)?,
            Decision::Rien => return Ok(IssueDemande::Freinee),
        };
        self.file.borrow_mut().push((id, m, t));
        Ok(IssueDemande::Deposee(format!("courriel-{}", self.suivant())))
    }
    async fn activer(&self, secret: &str, empreinte: &str, t: i64) -> Result<Option<String>, RepoError> {
        let mut liens = self.liens.borrow_mut();
        let Some((compte, exp, utilise)) = liens.get_mut(secret) else { return Ok(None) };
        if *utilise || *exp <= t {
            return Ok(None);
        }
        let mut comptes = self.comptes.borrow_mut();
        let Some((c, h, _)) = comptes.get_mut(compte.as_str()) else { return Ok(None) };
        if c.etat != EtatCompte::EnAttente {
            return Ok(None);
        }
        *utilise = true;
        c.etat = EtatCompte::Actif;
        *h = Some(empreinte.to_string());
        Ok(Some(compte.clone()))
    }
    async fn effacer_en_attente_echus(&self, t: i64) -> Result<u64, RepoError> {
        let echus: Vec<String> = self
            .comptes
            .borrow()
            .iter()
            .filter(|(id, (c, _, cree))| c.etat == EtatCompte::EnAttente && *cree <= t - JOUR_S && !self.lien_vivant(id, t))
            .map(|(id, _)| id.clone())
            .collect();
        for id in &echus {
            self.comptes.borrow_mut().remove(id);
        }
        Ok(echus.len() as u64)
    }
}

impl DepotComptes for Memoire {
    async fn par_adresse(&self, a: &Adresse) -> Result<Option<(Compte, Option<String>)>, RepoError> {
        Ok(self.comptes.borrow().values().find(|(c, _, _)| &c.adresse == a).map(|(c, h, _)| (c.clone(), h.clone())))
    }
    async fn par_id(&self, id: &str) -> Result<Option<Compte>, RepoError> {
        Ok(self.comptes.borrow().get(id).map(|(c, _, _)| c.clone()))
    }
    async fn noter_echec(&self, _: &str, _: i64) -> Result<(), RepoError> {
        Ok(())
    }
    async fn noter_succes(&self, _: &str) -> Result<(), RepoError> {
        Ok(())
    }
    async fn changer_mot_de_passe(&self, _: &str, _: &str, _: i64) -> Result<(), RepoError> {
        Ok(())
    }
}

impl Sessions for Memoire {
    async fn ouvrir(&self, compte_id: &str, _: i64, exp: i64) -> Result<String, RepoError> {
        let secret = format!("{:064x}", self.suivant());
        let s = Session { id: format!("s-{secret}"), compte_id: compte_id.into(), etat: EtatSession::Complete, expire_le: exp };
        self.sessions.borrow_mut().insert(secret.clone(), s);
        Ok(secret)
    }
    async fn resoudre(&self, secret: &str, t: i64) -> Result<Option<Session>, RepoError> {
        Ok(self.sessions.borrow().get(secret).filter(|s| s.expire_le > t).cloned())
    }
    async fn prolonger(&self, _: &str, _: i64) -> Result<(), RepoError> {
        Ok(())
    }
    async fn fermer(&self, _: &str, _: i64) -> Result<(), RepoError> {
        Ok(())
    }
}

struct Hach;
impl Hacheur for Hach {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError> {
        Ok(format!("h:{mdp}"))
    }
    async fn verifier(&self, mdp: &str, e: Option<&str>) -> bool {
        e == Some(format!("h:{mdp}").as_str())
    }
}

const MDP: &str = "un mot de passe assez long";
const BASE: &str = "https://devis.exemple.invalid";
const T: i64 = 1_800_000_000;

fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}

#[test] // @happy — adresse, lien lu dans la file, mot de passe choisi : compte actif, vide, session ouverte
fn creer_son_compte() {
    let m = Memoire::default();
    bloquer(async {
        let demander = DemanderInscription { inscriptions: &m, base: Some(BASE) };
        assert!(demander.executer("awa@exemple.invalid", T).await.unwrap().is_some(), "un message est déposé");
        let msgs = m.messages("awa@exemple.invalid");
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].sorte, SorteCourriel::Confirmation);
        assert!(msgs[0].corps.contains("https://devis.exemple.invalid/app/confirmer/#"));
        let (etat, session) = ConfirmerAdresse { inscriptions: &m, sessions: &m, hacheur: &Hach }
            .executer(&m.lien_du_dernier("awa@exemple.invalid"), MDP, T + 60)
            .await
            .unwrap();
        assert_eq!(etat.as_str(), "complete");
        let ctx = ContexteDeSession { comptes: &m, sessions: &m }.executer(&session, T + 61).await.unwrap();
        let (c, h, _) = m.comptes.borrow()[&ctx.compte_id].clone();
        assert_eq!((c.etat, h.as_deref()), (EtatCompte::Actif, Some("h:un mot de passe assez long")));
        assert!(SeConnecter { comptes: &m, sessions: &m, hacheur: &Hach }.executer("awa@exemple.invalid", MDP, T + 62).await.is_ok());
    });
}

#[test] // @negative — adresse vide ou mal formée ; lien inconnu, déjà utilisé, périmé ; mot de passe hors bornes ; service sans adresse publique
fn refus() {
    let m = Memoire::default();
    bloquer(async {
        let demander = DemanderInscription { inscriptions: &m, base: Some(BASE) };
        for a in ["", "   ", "sans-arobase", "a@b"] {
            assert!(matches!(demander.executer(a, T).await, Err(ErreurApplication::Validation(_))), "{a:?}");
        }
        assert!(m.file.borrow().is_empty() && m.comptes.borrow().is_empty(), "rien n'est écrit pour une adresse refusée");
        assert_eq!(
            DemanderInscription { inscriptions: &m, base: None }.executer("awa@exemple.invalid", T).await,
            Err(ErreurApplication::Indisponible),
            "sans adresse publique, aucun lien ne peut être écrit : refus nommé, pas un succès muet"
        );
        demander.executer("awa@exemple.invalid", T).await.unwrap();
        let lien = m.lien_du_dernier("awa@exemple.invalid");
        let confirmer = ConfirmerAdresse { inscriptions: &m, sessions: &m, hacheur: &Hach };
        assert!(matches!(confirmer.executer(&lien, &"a".repeat(11), T).await, Err(ErreurApplication::Validation(_))));
        assert!(matches!(confirmer.executer(&lien, &"a".repeat(129), T).await, Err(ErreurApplication::Validation(_))));
        assert_eq!(confirmer.executer(&"0".repeat(64), MDP, T).await, Err(ErreurApplication::Introuvable), "lien inconnu");
        assert_eq!(confirmer.executer(&lien, MDP, T + JOUR_S + 1).await, Err(ErreurApplication::Introuvable), "lien périmé");
        confirmer.executer(&lien, MDP, T + 10).await.unwrap();
        assert_eq!(confirmer.executer(&lien, MDP, T + 20).await, Err(ErreurApplication::Introuvable), "lien déjà utilisé");
    });
}

#[test] // @edge — majuscules et espaces : même compte ; deux demandes de suite : un seul compte en attente, la seconde freinée ; compte en attente effacé à l'échéance de son lien
fn bords() {
    let m = Memoire::default();
    bloquer(async {
        let demander = DemanderInscription { inscriptions: &m, base: Some(BASE) };
        assert!(demander.executer("Awa@Exemple.INVALID", T).await.unwrap().is_some());
        assert_eq!(demander.executer("  awa@exemple.invalid ", T + 1).await, Ok(None), "même adresse, freinée");
        assert_eq!(m.comptes.borrow().len(), 1, "un seul compte en attente");
        assert!(demander.executer("awa@exemple.invalid", T + 15 * 60).await.unwrap().is_some(), "15 minutes après, un nouveau lien");
        let (premier, dernier) = {
            let msgs = m.messages("awa@exemple.invalid");
            let lien = |i: usize| msgs[i].corps.split('#').nth(1).unwrap()[..64].to_string();
            (lien(0), lien(1))
        };
        let confirmer = ConfirmerAdresse { inscriptions: &m, sessions: &m, hacheur: &Hach };
        assert_eq!(confirmer.executer(&premier, MDP, T + 16 * 60).await, Err(ErreurApplication::Introuvable), "seul le dernier lien vaut");
        assert!(confirmer.executer(&dernier, MDP, T + 16 * 60).await.is_ok());
        // Un autre compte en attente, jamais confirmé : effacé quand son lien est échu.
        demander.executer("boubacar@exemple.invalid", T).await.unwrap();
        let effacer = EffacerComptesEnAttente { inscriptions: &m };
        assert_eq!(effacer.executer(T + JOUR_S - 1).await, Ok(0), "lien encore valable");
        assert_eq!(effacer.executer(T + JOUR_S + 1).await, Ok(1));
        assert!(m.par_adresse(&Adresse::new("boubacar@exemple.invalid").unwrap()).is_none());
        assert!(m.par_adresse(&Adresse::new("awa@exemple.invalid").unwrap()).is_some(), "le compte actif reste");
    });
}

#[test] // @security — même réponse que l'adresse ait un compte ou non ; aucun second compte ; un compte en attente n'entre pas ; le mot de passe n'est jamais rendu
fn securite() {
    let m = Memoire::default();
    bloquer(async {
        let demander = DemanderInscription { inscriptions: &m, base: Some(BASE) };
        demander.executer("awa@exemple.invalid", T).await.unwrap();
        let lien = m.lien_du_dernier("awa@exemple.invalid");
        assert!(
            SeConnecter { comptes: &m, sessions: &m, hacheur: &Hach }.executer("awa@exemple.invalid", MDP, T).await.is_err(),
            "un compte en attente n'a accès à rien"
        );
        ConfirmerAdresse { inscriptions: &m, sessions: &m, hacheur: &Hach }.executer(&lien, MDP, T + 1).await.unwrap();
        let reponse_existant = demander.executer("awa@exemple.invalid", T + 20 * 60).await;
        let reponse_neuve = demander.executer("neuve@exemple.invalid", T + 20 * 60).await;
        assert_eq!(reponse_existant.is_ok(), reponse_neuve.is_ok());
        assert_eq!(m.comptes.borrow().values().filter(|(c, _, _)| c.adresse.as_str() == "awa@exemple.invalid").count(), 1, "aucun second compte");
        let derniers = m.messages("awa@exemple.invalid");
        assert_eq!(derniers.last().unwrap().sorte, SorteCourriel::CompteExistant, "le message dit qu'un compte existe");
        for (_, msg, _) in m.file.borrow().iter() {
            assert!(!msg.corps.contains(MDP), "le mot de passe n'est jamais écrit");
        }
        // Au plafond : la même réponse, rien ne part.
        for i in 0..10 {
            assert!(demander.executer("neuve@exemple.invalid", T + 20 * 60 + i).await.is_ok());
        }
        assert_eq!(m.messages("neuve@exemple.invalid").len(), 1, "un seul message par période, compté");
    });
}
