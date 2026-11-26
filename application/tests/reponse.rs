//! Stories 4.8 et 4.9 — noter la réponse à un devis envoyé, l'annuler, sur un faux monde en mémoire
//! (devis, état, réponses notées) qui tient la transition sous un verrou comme la transaction de la
//! base. Quatre classes chacune. La preuve sur la base (ajout seul, déclencheurs, deux modes) est
//! dans `adaptateurs/tests/reponse.rs`. Aucun littéral de pays : rien ici n'en dépend.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::identite::Contexte;
use application::reponse::{AnnulerDevis, ErreurSuivi, NoterReponse, MESSAGE_NON_CONFIRMEE, MESSAGE_SENS_INCONNU, MESSAGE_SUIVI_PERIME};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::{DocumentEmis, RefusEmission};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis};
use domaine::ecriture::Versionnee;
use domaine::envoi::{EnvoiDevis, EtatDuDevis, EtatEnLigne, IssueEnvoi};
use domaine::logo::Logo;
use domaine::reponse::{IssueSuivi, ReponseNotee, SensReponse, SuiviDevis, REFUS_BROUILLON_ANNULATION, REFUS_BROUILLON_REPONSE, REFUS_CONVERTI, REFUS_DEJA_REPONDU, REFUS_EXPIRE};
use domaine::version::Version;
use domaine::RepoError;

const DEVIS: &str = "0190f3a2-7b1c-7d4e-8f00-0000000000d1";

fn j(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

#[derive(Default)]
struct Etat {
    devis: BTreeMap<(String, String), (Option<DateCalendaire>, EtatDuDevis, Version)>,
    reponses: Vec<(String, SensReponse)>,
}

#[derive(Default, Clone)]
struct Monde(Arc<Mutex<Etat>>);

impl Monde {
    fn avec(compte: &str, validite: Option<&str>, etat: EtatDuDevis) -> Self {
        let m = Self::default();
        m.0.lock().unwrap().devis.insert((compte.into(), DEVIS.into()), (validite.map(j), etat, Version::depuis(2).unwrap()));
        m
    }
    fn lu(&self, compte: &str) -> (EtatDuDevis, u64) {
        let e = self.0.lock().unwrap();
        let (_, etat, v) = e.devis[&(compte.to_string(), DEVIS.to_string())];
        (etat, v.valeur())
    }
    fn transition(&self, compte: &str, id: &str, depuis: Version, vers: EtatDuDevis, sens: Option<SensReponse>) -> IssueSuivi {
        let mut e = self.0.lock().unwrap();
        let Some((_, etat, v)) = e.devis.get_mut(&(compte.into(), id.into())) else { return IssueSuivi::Absent };
        if *etat != EtatDuDevis::Envoye || *v != depuis {
            return IssueSuivi::Perimee;
        }
        (*etat, *v) = (vers, v.suivante().unwrap());
        let faite = *v;
        if let Some(s) = sens {
            e.reponses.push((compte.into(), s));
        }
        IssueSuivi::Faite(faite)
    }
}

impl LecturesDevis for Monde {
    async fn lister(&self, _: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        Err(RepoError("non utilisé".into()))
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().devis.get(&(compte.into(), id.into())).map(|(validite, _, v)| BrouillonEnLigne {
            id: id.into(),
            brouillon: Versionnee { donnee: BrouillonDeDevis::relu(None, vec![], *validite, None, None), version: *v },
            client: None,
            cree_le: String::new(),
            modifie_le: String::new(),
        }))
    }
}

impl EnvoiDevis for Monde {
    async fn envoyer<F>(&self, _: &str, _: &str, _: Version, _: &str, _: Option<&Logo>, _: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        Err(RepoError("non utilisé".into()))
    }
    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().devis.get(&(compte.into(), id.into())).map(|(_, etat, v)| EtatEnLigne { etat: *etat, version: *v, document: None }))
    }
    async fn etats(&self, _: &str) -> Result<Vec<(String, EtatDuDevis, Option<String>)>, RepoError> {
        Err(RepoError("non utilisé".into()))
    }
}

impl SuiviDevis for Monde {
    async fn noter_reponse(&self, compte: &str, id: &str, depuis: Version, sens: SensReponse) -> Result<IssueSuivi, RepoError> {
        tokio::task::yield_now().await;
        Ok(self.transition(compte, id, depuis, sens.etat(), Some(sens)))
    }
    async fn annuler(&self, compte: &str, id: &str, depuis: Version) -> Result<IssueSuivi, RepoError> {
        tokio::task::yield_now().await;
        Ok(self.transition(compte, id, depuis, EtatDuDevis::Annule, None))
    }
    async fn reponse(&self, _: &str, _: &str) -> Result<Option<ReponseNotee>, RepoError> {
        Err(RepoError("non utilisé".into()))
    }
}

async fn noter(m: &Monde, compte: &str, depuis: Option<u64>, sens: &str, jour: &str) -> Result<Version, ErreurSuivi> {
    NoterReponse { devis: m, etats: m, suivi: m, aujourd_hui: j(jour) }.executer(&ctx(compte), DEVIS, depuis, sens).await
}

async fn annuler(m: &Monde, compte: &str, depuis: Option<u64>, confirmation: bool) -> Result<Version, ErreurSuivi> {
    AnnulerDevis { etats: m, suivi: m }.executer(&ctx(compte), DEVIS, depuis, confirmation).await
}

fn refus(m: &str) -> ErreurSuivi {
    ErreurSuivi::Refusee(m.into())
}

#[tokio::test] // @happy (4.8) — envoyé vers accepté, envoyé vers refusé : l'état, la version suivante, la trace
async fn r48_happy_accepte_et_refuse() {
    for (sens, etat) in [("accepte", EtatDuDevis::Accepte), ("refuse", EtatDuDevis::Refuse)] {
        let m = Monde::avec("a", Some("2026-12-31"), EtatDuDevis::Envoye);
        assert_eq!(noter(&m, "a", Some(2), sens, "2026-11-19").await.unwrap().valeur(), 3);
        assert_eq!(m.lu("a"), (etat, 3));
        assert_eq!(m.0.lock().unwrap().reponses, vec![("a".to_string(), SensReponse::lire(sens).unwrap())]);
    }
}

#[tokio::test] // @negative (4.8) — brouillon accepté, converti refusé, expiré accepté, réponse déjà
               // notée, sens inconnu, version absente : refusé, nommé, rien n'est noté
async fn r48_negative_transitions_interdites() {
    for (etat, attendu) in [(EtatDuDevis::Brouillon, REFUS_BROUILLON_REPONSE), (EtatDuDevis::Converti, REFUS_CONVERTI), (EtatDuDevis::Accepte, REFUS_DEJA_REPONDU)] {
        let m = Monde::avec("a", None, etat);
        assert_eq!(noter(&m, "a", Some(2), "accepte", "2026-11-19").await, Err(refus(attendu)), "{etat:?}");
    }
    let m = Monde::avec("a", Some("2026-11-18"), EtatDuDevis::Envoye);
    assert_eq!(noter(&m, "a", Some(2), "accepte", "2026-11-19").await, Err(refus(REFUS_EXPIRE)));
    assert_eq!(noter(&m, "a", Some(2), "annule", "2026-11-19").await, Err(ErreurSuivi::Application(ErreurApplication::Validation(vec![MESSAGE_SENS_INCONNU.into()]))));
    assert!(matches!(noter(&m, "a", None, "accepte", "2026-11-19").await, Err(ErreurSuivi::Application(ErreurApplication::Validation(_)))));
    assert_eq!(m.lu("a"), (EtatDuDevis::Envoye, 2));
    assert!(m.0.lock().unwrap().reponses.is_empty());
}

#[tokio::test] // @edge (4.8) — validité atteinte le jour même : la réponse se note ; sans validité :
               // jamais expiré ; version périmée et double appui concurrent : une seule réponse notée
async fn r48_edge_jour_meme_et_concurrence() {
    let m = Monde::avec("a", Some("2026-11-19"), EtatDuDevis::Envoye);
    noter(&m, "a", Some(2), "accepte", "2026-11-19").await.unwrap();
    let m = Monde::avec("a", None, EtatDuDevis::Envoye);
    assert_eq!(noter(&m, "a", Some(1), "refuse", "2099-01-01").await, Err(refus(MESSAGE_SUIVI_PERIME)));
    let (x, y) = tokio::join!(noter(&m, "a", Some(2), "accepte", "2099-01-01"), noter(&m, "a", Some(2), "refuse", "2099-01-01"));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|o| **o).count(), 1, "{x:?} {y:?}");
    assert_eq!(m.0.lock().unwrap().reponses.len(), 1);
}

#[tokio::test] // @security (4.8) — le devis d'un autre compte : introuvable, son état ne bouge pas ;
               // un identifiant illisible : introuvable
async fn r48_security_devis_d_un_autre() {
    let m = Monde::avec("a", None, EtatDuDevis::Envoye);
    assert_eq!(noter(&m, "b", Some(2), "accepte", "2026-11-19").await, Err(ErreurSuivi::Application(ErreurApplication::Introuvable)));
    let cas = NoterReponse { devis: &m, etats: &m, suivi: &m, aujourd_hui: j("2026-11-19") };
    assert_eq!(cas.executer(&ctx("a"), "pas-un-identifiant", Some(2), "accepte").await, Err(ErreurSuivi::Application(ErreurApplication::Introuvable)));
    assert_eq!(m.lu("a"), (EtatDuDevis::Envoye, 2));
}

#[tokio::test] // @happy (4.9) — devis envoyé, annulé après confirmation : « annulé », version suivante,
               // aucune réponse notée (le contenu et la référence sont gardés par la base)
async fn r49_happy_annule() {
    let m = Monde::avec("a", Some("2026-12-31"), EtatDuDevis::Envoye);
    assert_eq!(annuler(&m, "a", Some(2), true).await.unwrap().valeur(), 3);
    assert_eq!(m.lu("a"), (EtatDuDevis::Annule, 3));
    assert!(m.0.lock().unwrap().reponses.is_empty());
}

#[tokio::test] // @negative (4.9) — annuler un brouillon (il se supprime), un converti, un accepté ;
               // annulation non confirmée ; rien ne change
async fn r49_negative() {
    for (etat, attendu) in [(EtatDuDevis::Brouillon, REFUS_BROUILLON_ANNULATION), (EtatDuDevis::Converti, REFUS_CONVERTI), (EtatDuDevis::Accepte, REFUS_DEJA_REPONDU)] {
        let m = Monde::avec("a", None, etat);
        assert_eq!(annuler(&m, "a", Some(2), true).await, Err(refus(attendu)), "{etat:?}");
        assert_eq!(m.lu("a"), (etat, 2));
    }
    let m = Monde::avec("a", None, EtatDuDevis::Envoye);
    assert_eq!(annuler(&m, "a", Some(2), false).await, Err(ErreurSuivi::Application(ErreurApplication::Validation(vec![MESSAGE_NON_CONFIRMEE.into()]))));
    assert_eq!(m.lu("a"), (EtatDuDevis::Envoye, 2));
}

#[tokio::test] // @edge (4.9) — un devis expiré s'annule ; une version périmée n'annule rien
async fn r49_edge_expire_annule() {
    let m = Monde::avec("a", Some("2020-01-01"), EtatDuDevis::Envoye);
    assert_eq!(annuler(&m, "a", Some(1), true).await, Err(refus(MESSAGE_SUIVI_PERIME)));
    annuler(&m, "a", Some(2), true).await.unwrap();
    assert_eq!(m.lu("a"), (EtatDuDevis::Annule, 3));
}

#[tokio::test] // @security (4.9) — le devis d'un autre compte est hors d'atteinte (introuvable)
async fn r49_security_devis_d_un_autre() {
    let m = Monde::avec("a", None, EtatDuDevis::Envoye);
    assert_eq!(annuler(&m, "b", Some(2), true).await, Err(ErreurSuivi::Application(ErreurApplication::Introuvable)));
    assert_eq!(m.lu("a"), (EtatDuDevis::Envoye, 2));
}
