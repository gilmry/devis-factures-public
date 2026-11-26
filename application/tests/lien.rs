//! Story 5.5 — le lien d'un devis remis au client, sur un faux monde en mémoire (devis, état, liens
//! gardés par « empreinte »). Quatre classes. La preuve sur la base (table globale, empreinte seule,
//! transaction du propriétaire, deux modes) est dans `adaptateurs/tests/lien.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::identite::Contexte;
use application::lien::{ConsulterParLien, ObtenirLien};
use application::reponse::ErreurSuivi;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::{DocumentEmis, RefusEmission};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis};
use domaine::ecriture::Versionnee;
use domaine::envoi::{EnvoiDevis, EtatDuDevis, EtatEnLigne, IssueEnvoi};
use domaine::lien::{DevisParLien, EtatParLien, IssueLien, LiensDocument, UsageDuLien, REFUS_LIEN_BROUILLON, REFUS_LIEN_EXPIRE, REFUS_LIEN_FIGE};
use domaine::logo::Logo;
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
    devis: BTreeMap<(String, String), (Option<DateCalendaire>, EtatDuDevis)>,
    /// (compte, devis) → jeton en cours (le faux garde le jeton comme « empreinte »).
    liens: BTreeMap<(String, String), String>,
    tires: u32,
}

#[derive(Default, Clone)]
struct Monde(Arc<Mutex<Etat>>);

impl Monde {
    fn avec(compte: &str, validite: Option<&str>, etat: EtatDuDevis) -> Self {
        let m = Self::default();
        m.0.lock().unwrap().devis.insert((compte.into(), DEVIS.into()), (validite.map(j), etat));
        m
    }
    fn changer(&self, compte: &str, etat: EtatDuDevis) {
        self.0.lock().unwrap().devis.get_mut(&(compte.into(), DEVIS.into())).unwrap().1 = etat;
    }
}

impl LecturesDevis for Monde {
    async fn lister(&self, _: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        Err(RepoError("non utilisé".into()))
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().devis.get(&(compte.into(), id.into())).map(|(validite, _)| BrouillonEnLigne {
            id: id.into(),
            brouillon: Versionnee { donnee: BrouillonDeDevis::relu(None, vec![], *validite, None, None), version: Version::depuis(2).unwrap() },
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
        Ok(self.0.lock().unwrap().devis.get(&(compte.into(), id.into())).map(|(_, etat)| EtatEnLigne { etat: *etat, version: Version::depuis(2).unwrap(), document: Some("doc".into()) }))
    }
    async fn etats(&self, _: &str) -> Result<Vec<(String, EtatDuDevis, Option<String>)>, RepoError> {
        Err(RepoError("non utilisé".into()))
    }
}

impl LiensDocument for Monde {
    async fn tirer(&self, compte: &str, devis: &str, _: UsageDuLien, _: i64) -> Result<IssueLien, RepoError> {
        let mut e = self.0.lock().unwrap();
        if !e.devis.contains_key(&(compte.into(), devis.into())) {
            return Ok(IssueLien::Absent);
        }
        e.tires += 1;
        let jeton = format!("{:064x}", e.tires);
        e.liens.insert((compte.into(), devis.into()), jeton.clone());
        Ok(IssueLien::Tire(jeton))
    }
    async fn lire(&self, jeton: &str, _: UsageDuLien) -> Result<Option<DevisParLien>, RepoError> {
        let e = self.0.lock().unwrap();
        let Some(((compte, devis), _)) = e.liens.iter().find(|(_, j)| j.as_str() == jeton) else { return Ok(None) };
        let (validite, etat) = e.devis[&(compte.clone(), devis.clone())];
        Ok(Some(DevisParLien { compte: compte.clone(), etat, validite, instantane: "{}".into(), reference: Some("D-1".into()), emis_le: "2026-11-01".into() }))
    }
}

async fn obtenir(m: &Monde, compte: &str, jour: &str) -> Result<(String, DevisParLien), ErreurSuivi> {
    ObtenirLien { devis: m, etats: m, liens: m, aujourd_hui: j(jour) }.executer(&ctx(compte), DEVIS, 0).await
}

async fn consulter(m: &Monde, jeton: &str, jour: &str) -> Result<EtatParLien, ErreurApplication> {
    ConsulterParLien { liens: m, aujourd_hui: j(jour) }.executer(jeton).await.map(|(e, _)| e)
}

fn refus(m: &str) -> ErreurSuivi {
    ErreurSuivi::Refusee(m.into())
}

#[tokio::test] // @happy — lien obtenu pour un devis envoyé, ouvert : le devis lu, réponse possible
async fn l55_happy_lien_obtenu_et_ouvert() {
    let m = Monde::avec("a", Some("2026-12-31"), EtatDuDevis::Envoye);
    let (jeton, lu) = obtenir(&m, "a", "2026-11-19").await.unwrap();
    assert_eq!(lu.reference.as_deref(), Some("D-1"));
    assert_eq!(consulter(&m, &jeton, "2026-11-19").await, Ok(EtatParLien::Envoye));
}

#[tokio::test] // @negative — lien inconnu ou faux : introuvable ; devis annulé, refusé : aucun lien neuf,
               // l'ancien montre l'état seul
async fn l55_negative_inconnu_annule_refuse() {
    let m = Monde::avec("a", None, EtatDuDevis::Envoye);
    for faux in ["", "pas-un-jeton", &"0".repeat(64)] {
        assert_eq!(consulter(&m, faux, "2026-11-19").await, Err(ErreurApplication::Introuvable), "{faux}");
    }
    let (jeton, _) = obtenir(&m, "a", "2026-11-19").await.unwrap();
    for (etat, vu) in [(EtatDuDevis::Annule, EtatParLien::Annule), (EtatDuDevis::Refuse, EtatParLien::Refuse), (EtatDuDevis::Accepte, EtatParLien::Accepte)] {
        m.changer("a", etat);
        assert_eq!(obtenir(&m, "a", "2026-11-19").await.unwrap_err(), refus(REFUS_LIEN_FIGE), "{etat:?}");
        assert_eq!(consulter(&m, &jeton, "2026-11-19").await, Ok(vu));
    }
    m.changer("a", EtatDuDevis::Brouillon);
    assert_eq!(obtenir(&m, "a", "2026-11-19").await.unwrap_err(), refus(REFUS_LIEN_BROUILLON));
}

#[tokio::test] // @edge — ouvert le jour de la validité ; expiré le lendemain ; demandé deux fois :
               // un nouveau lien, l'ancien cesse de valoir
async fn l55_edge_validite_et_redemande() {
    let m = Monde::avec("a", Some("2026-11-19"), EtatDuDevis::Envoye);
    let (ancien, _) = obtenir(&m, "a", "2026-11-19").await.unwrap();
    assert_eq!(consulter(&m, &ancien, "2026-11-19").await, Ok(EtatParLien::Envoye));
    assert_eq!(consulter(&m, &ancien, "2026-11-20").await, Ok(EtatParLien::Expire));
    assert_eq!(obtenir(&m, "a", "2026-11-20").await.unwrap_err(), refus(REFUS_LIEN_EXPIRE));
    let (nouveau, _) = obtenir(&m, "a", "2026-11-19").await.unwrap();
    assert_ne!(ancien, nouveau, "un nouveau jeton à chaque demande");
    assert_eq!(consulter(&m, &ancien, "2026-11-19").await, Err(ErreurApplication::Introuvable), "l'ancien cesse de valoir");
    assert_eq!(consulter(&m, &nouveau, "2026-11-19").await, Ok(EtatParLien::Envoye));
}

#[tokio::test] // @security — le devis d'un autre compte, ou un identifiant illisible : introuvable,
               // aucun lien tiré
async fn l55_security_devis_d_un_autre() {
    let m = Monde::avec("b", None, EtatDuDevis::Envoye);
    assert_eq!(obtenir(&m, "a", "2026-11-19").await.unwrap_err(), ErreurSuivi::Application(ErreurApplication::Introuvable));
    let r = ObtenirLien { devis: &m, etats: &m, liens: &m, aujourd_hui: j("2026-11-19") }.executer(&ctx("b"), "pas-un-uuid", 0).await;
    assert_eq!(r.unwrap_err(), ErreurSuivi::Application(ErreurApplication::Introuvable));
    assert_eq!(m.0.lock().unwrap().tires, 0, "aucun lien tiré");
}
