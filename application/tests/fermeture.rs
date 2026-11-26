//! Fermer son compte (story 1.6) sur de faux adaptateurs en mémoire : quatre classes. La fermeture
//! elle-même (table par table, échéances) est prouvée sur la base réelle (`adaptateurs/tests`).
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use application::fermeture::{ApercevoirFermeture, FermerCompte};
use application::identite::Contexte;
use application::mot_de_passe::{MESSAGE_ACTUEL_FAUX, MESSAGE_ACTUEL_OBLIGATOIRE};
use application::ErreurApplication;
use domaine::fermeture::{ApercuFermeture, Fermeture, FermeturesDeCompte};
use domaine::identite::{Adresse, Compte, DepotComptes, EtatCompte, Hacheur};
use domaine::mot_de_passe::ChangementsDeMotDePasse;
use domaine::RepoError;

const T: i64 = 2_000_000_000;
const MDP: &str = "un mot de passe assez long";

#[derive(Default)]
struct Memoire {
    comptes: RefCell<HashMap<String, (Compte, Option<String>)>>,
    /// Documents émis de chaque compte.
    documents: RefCell<HashMap<String, u32>>,
    /// Comptes fermés, dans l'ordre, avec le moment.
    fermes: RefCell<Vec<(String, i64)>>,
    verifications: Cell<u32>,
    panne: Cell<bool>,
}

impl Memoire {
    fn compte(&self, adresse: &str, documents: u32) -> Contexte {
        let id = format!("compte-{}", self.comptes.borrow().len());
        let c = Compte { id: id.clone(), adresse: Adresse::new(adresse).unwrap(), etat: EtatCompte::Actif, echecs: 0, verrouille_jusqua: None };
        self.comptes.borrow_mut().insert(id.clone(), (c, Some(format!("h:{MDP}"))));
        self.documents.borrow_mut().insert(id.clone(), documents);
        Contexte { compte_id: id, session_id: "s".into() }
    }
    fn echecs(&self, ctx: &Contexte) -> u32 {
        self.comptes.borrow()[&ctx.compte_id].0.echecs
    }
    fn cas(&self) -> FermerCompte<'_, Self, Self, Self, Self> {
        FermerCompte { comptes: self, mots_de_passe: self, fermetures: self, hacheur: self }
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
        unreachable!("la fermeture ne change aucun mot de passe")
    }
}

impl ChangementsDeMotDePasse for Memoire {
    async fn empreinte_actuelle(&self, compte_id: &str) -> Result<Option<String>, RepoError> {
        Ok(self.comptes.borrow().get(compte_id).and_then(|(_, e)| e.clone()))
    }
    async fn remplacer(&self, _c: &str, _e: &str, _s: &str, _t: i64) -> Result<(), RepoError> {
        unreachable!("la fermeture ne change aucun mot de passe")
    }
}

impl FermeturesDeCompte for Memoire {
    async fn apercu(&self, compte_id: &str) -> Result<ApercuFermeture, RepoError> {
        Ok(ApercuFermeture { documents_emis: self.documents.borrow().get(compte_id).copied().unwrap_or(0), conservation_mois: Some(120) })
    }
    async fn fermer(&self, compte_id: &str, maintenant: i64) -> Result<Option<Fermeture>, RepoError> {
        if self.panne.get() {
            return Err(RepoError("base arrêtée au milieu de la fermeture".into()));
        }
        // Comme l'adaptateur : un compte absent ou déjà fermé ne se ferme pas ; fermé, il n'est plus lu.
        if self.comptes.borrow_mut().remove(compte_id).is_none() {
            return Ok(None);
        }
        self.fermes.borrow_mut().push((compte_id.into(), maintenant));
        let n = self.documents.borrow()[compte_id];
        Ok(Some(Fermeture { documents_conserves: n, echeances_ecrites: n, compte_efface: n == 0 }))
    }
}

impl Hacheur for Memoire {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError> {
        Ok(format!("h:{mdp}"))
    }
    async fn verifier(&self, mdp: &str, empreinte: Option<&str>) -> bool {
        self.verifications.set(self.verifications.get() + 1);
        empreinte == Some(format!("h:{mdp}").as_str())
    }
}

#[tokio::test] // @happy — l'aperçu, puis la fermeture confirmée par le mot de passe actuel
async fn l16_happy_apercu_puis_fermeture() {
    let m = Memoire::default();
    let ctx = m.compte("awa@exemple.invalid", 3);
    assert_eq!(ApercevoirFermeture { fermetures: &m }.executer(&ctx).await, Ok(ApercuFermeture { documents_emis: 3, conservation_mois: Some(120) }));
    assert!(m.fermes.borrow().is_empty(), "l'aperçu ne ferme rien");
    assert_eq!(m.cas().executer(&ctx, MDP, T).await, Ok(Fermeture { documents_conserves: 3, echeances_ecrites: 3, compte_efface: false }));
    assert_eq!(*m.fermes.borrow(), vec![(ctx.compte_id.clone(), T)]);
}

#[tokio::test] // @negative — mot de passe faux ou absent : rien ne change ; compte déjà fermé : plus personne
async fn l16_negative_sans_confirmation_rien_ne_change() {
    let m = Memoire::default();
    let ctx = m.compte("awa@exemple.invalid", 1);
    assert_eq!(m.cas().executer(&ctx, "pas le bon mot de passe", T).await, Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_FAUX.into()])));
    assert_eq!(m.cas().executer(&ctx, "", T).await, Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_OBLIGATOIRE.into()])));
    assert!(m.fermes.borrow().is_empty() && m.comptes.borrow().contains_key(&ctx.compte_id));
    assert_eq!(m.echecs(&ctx), 1, "le mot de passe faux compte comme un échec, l'absent non");
    assert!(m.cas().executer(&ctx, MDP, T).await.is_ok());
    assert_eq!(m.cas().executer(&ctx, MDP, T + 1).await, Err(ErreurApplication::NonIdentifie), "un compte fermé ne se ferme pas deux fois");
    assert_eq!(m.fermes.borrow().len(), 1);
}

#[tokio::test] // @edge — compte sans document émis ; panne au milieu : l'erreur remonte, rien n'est annoncé fermé
async fn l16_edge_sans_document_et_panne() {
    let m = Memoire::default();
    let vide = m.compte("vide@exemple.invalid", 0);
    assert_eq!(m.cas().executer(&vide, MDP, T).await, Ok(Fermeture { documents_conserves: 0, echeances_ecrites: 0, compte_efface: true }));
    let ctx = m.compte("awa@exemple.invalid", 2);
    m.panne.set(true);
    assert!(matches!(m.cas().executer(&ctx, MDP, T).await, Err(ErreurApplication::Depot(_))));
    assert!(m.comptes.borrow().contains_key(&ctx.compte_id) && m.fermes.borrow().len() == 1);
    m.panne.set(false);
    assert!(m.cas().executer(&ctx, MDP, T).await.is_ok(), "la demande se rejoue");
}

#[tokio::test] // @security — verrou : rien n'est vérifié pour de vrai ; cinq mots de passe faux verrouillent ; jamais le compte d'un autre
async fn l16_security_verrou_et_cloisonnement() {
    let m = Memoire::default();
    let ctx = m.compte("awa@exemple.invalid", 1);
    let autre = m.compte("binta@exemple.invalid", 1);
    for _ in 0..5 {
        assert!(matches!(m.cas().executer(&ctx, "pas le bon mot de passe", T).await, Err(ErreurApplication::Validation(_))));
    }
    assert_eq!(m.cas().executer(&ctx, MDP, T + 1).await, Err(ErreurApplication::TropDEssais), "le bon mot de passe ne passe pas sous le verrou");
    assert!(m.fermes.borrow().is_empty());
    assert_eq!(m.echecs(&autre), 0);
    // La session d'un compte inconnu (effacé entre-temps) : non identifié, sans rien fermer.
    let fantome = Contexte { compte_id: "compte-absent".into(), session_id: "s".into() };
    assert_eq!(m.cas().executer(&fantome, MDP, T).await, Err(ErreurApplication::NonIdentifie));
    // Le verrou passé, le titulaire ferme son compte, et lui seul.
    assert!(m.cas().executer(&ctx, MDP, T + 3_600 * 2).await.is_ok());
    assert_eq!(m.fermes.borrow().iter().map(|(c, _)| c.clone()).collect::<Vec<_>>(), vec![ctx.compte_id.clone()]);
    assert!(m.comptes.borrow().contains_key(&autre.compte_id));
}
