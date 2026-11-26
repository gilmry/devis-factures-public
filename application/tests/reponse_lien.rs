//! Story 5.6 — le client accepte ou refuse par le lien, avec un code, sur un faux monde en mémoire qui
//! applique les règles du domaine (code de six chiffres, validité, essais, demandes comptées). Quatre
//! classes. La preuve sur la base (une transaction, ligne verrouillée, essai compté validé, trace en
//! ajout seul, concurrence) est dans `adaptateurs/tests/reponse_lien.rs`.
use std::sync::{Arc, Mutex};

use application::lien::{DemanderCode, ErreurParLien, RepondreParLien};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use domaine::envoi::{est_expire, EtatDuDevis};
use domaine::lien::{
    apres_echec, demande_permise, essai_permis, etat_par_lien, CodeEnCours, Demandes, DevisParLien, EtatParLien, IssueDemandeCode, IssueReponseParLien,
    RefusCode, ReponsesParLien, CODE_DEMANDES_MAX, CODE_ESSAIS_MAX, CODE_FENETRE_SECONDES, CODE_VALIDITE_SECONDES, REFUS_SANS_ADRESSE,
};
use domaine::reponse::SensReponse;
use domaine::RepoError;

const JETON: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";
const AUTRE: &str = "1f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";

fn j(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

struct Etat {
    etat: EtatDuDevis,
    validite: Option<DateCalendaire>,
    adresse: Option<String>,
    /// Le code en cours (en clair dans le faux) et son état.
    code: Option<(String, CodeEnCours)>,
    demandes: Demandes,
    /// Les codes « déposés dans la file », dans l'ordre.
    file: Vec<(String, String)>,
    /// La trace des réponses (sens, adresse, version).
    traces: Vec<(SensReponse, String, i64)>,
    version: i64,
    suivant: u32,
}

#[derive(Clone)]
struct Monde(Arc<Mutex<Etat>>);

impl Monde {
    fn new(etat: EtatDuDevis, validite: Option<&str>, adresse: Option<&str>) -> Self {
        Self(Arc::new(Mutex::new(Etat {
            etat,
            validite: validite.map(j),
            adresse: adresse.map(str::to_string),
            code: None,
            demandes: Demandes::default(),
            file: Vec::new(),
            traces: Vec::new(),
            version: 2,
            suivant: 0,
        })))
    }
    fn dernier_code(&self) -> String {
        self.0.lock().unwrap().file.last().unwrap().1.clone()
    }
    fn lu(e: &Etat) -> DevisParLien {
        DevisParLien { compte: "c".into(), etat: e.etat, validite: e.validite, instantane: "{}".into(), reference: Some("D-1".into()), emis_le: "2026-11-19".into() }
    }
}

impl ReponsesParLien for Monde {
    async fn demander_code(&self, jeton: &str, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueDemandeCode, RepoError> {
        let mut e = self.0.lock().unwrap();
        if jeton != JETON {
            return Ok(IssueDemandeCode::Absent);
        }
        let Some(vu) = etat_par_lien(e.etat, e.validite, aujourd_hui) else { return Ok(IssueDemandeCode::Absent) };
        if !vu.vaut() {
            return Ok(IssueDemandeCode::NeVautPlus(vu));
        }
        let Some(adresse) = e.adresse.clone() else { return Ok(IssueDemandeCode::SansAdresse) };
        let Some(d) = demande_permise(e.demandes, maintenant) else { return Ok(IssueDemandeCode::TropDeDemandes) };
        e.demandes = d;
        e.suivant += 1;
        let code = format!("{:06}", 100_000 + e.suivant);
        e.code = Some((code.clone(), CodeEnCours { expire_le: maintenant + CODE_VALIDITE_SECONDES, essais: 0 }));
        e.file.push((adresse, code));
        Ok(IssueDemandeCode::Deposee)
    }

    async fn repondre(&self, jeton: &str, code: &str, sens: SensReponse, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueReponseParLien, RepoError> {
        let mut e = self.0.lock().unwrap();
        if jeton != JETON {
            return Ok(IssueReponseParLien::Absent);
        }
        let Some(vu) = etat_par_lien(e.etat, e.validite, aujourd_hui) else { return Ok(IssueReponseParLien::Absent) };
        if !vu.vaut() {
            return Ok(IssueReponseParLien::NeVautPlus(vu));
        }
        let en_cours = e.code.as_ref().map(|(_, c)| *c);
        if let Err(r) = essai_permis(en_cours.as_ref(), maintenant) {
            return Ok(IssueReponseParLien::Code(r));
        }
        let (juste, c) = e.code.clone().unwrap();
        if juste != code {
            let essais = c.essais + 1;
            e.code = Some((juste, CodeEnCours { essais, ..c }));
            return Ok(IssueReponseParLien::Code(apres_echec(essais)));
        }
        let adresse = e.file.last().unwrap().0.clone();
        let version = e.version;
        e.traces.push((sens, adresse, version));
        e.etat = sens.etat();
        e.version += 1;
        e.code = None;
        Ok(IssueReponseParLien::Faite(Self::lu(&e)))
    }
}

const T0: i64 = 1_800_000_000;

fn auj() -> DateCalendaire {
    j("2026-11-20")
}

async fn demander(m: &Monde, jeton: &str, t: i64) -> Result<(), ErreurParLien> {
    DemanderCode { reponses: m, aujourd_hui: auj() }.executer(jeton, t).await
}

async fn repondre(m: &Monde, jeton: &str, code: &str, sens: SensReponse, t: i64) -> Result<(EtatParLien, DevisParLien), ErreurParLien> {
    RepondreParLien { reponses: m, aujourd_hui: auj() }.executer(jeton, code, sens, t).await
}

#[tokio::test] // @happy — le client demande un code, le reçoit à l'adresse figée, accepte ; même chose pour refuser
async fn l56_happy_accepte_et_refuse() {
    for sens in [SensReponse::Accepte, SensReponse::Refuse] {
        let m = Monde::new(EtatDuDevis::Envoye, Some("2026-12-31"), Some("awa@client.invalid"));
        demander(&m, JETON, T0).await.unwrap();
        let (adresse, code) = m.0.lock().unwrap().file[0].clone();
        assert_eq!(adresse, "awa@client.invalid", "le code part à l'adresse figée au devis");
        let (vu, lu) = repondre(&m, JETON, &code, sens, T0 + 60).await.unwrap();
        assert_eq!(lu.etat, sens.etat());
        assert!(!vu.vaut(), "répondu : le lien ne permet plus de répondre");
        let e = m.0.lock().unwrap();
        assert_eq!(e.traces, vec![(sens, "awa@client.invalid".to_string(), 2)], "trace : sens, adresse du code, version répondue");
    }
}

#[tokio::test] // @negative — lien inconnu ; code faux (compté) ; code périmé ; code mal formé (non compté) ;
               // devis qui n'est plus « envoyé » ; client sans adresse
async fn l56_negative() {
    let m = Monde::new(EtatDuDevis::Envoye, None, Some("awa@client.invalid"));
    assert!(matches!(demander(&m, AUTRE, T0).await, Err(ErreurParLien::Application(ErreurApplication::Introuvable))));
    assert!(matches!(repondre(&m, AUTRE, "123456", SensReponse::Accepte, T0).await, Err(ErreurParLien::Application(ErreurApplication::Introuvable))));
    assert!(matches!(repondre(&m, JETON, "123456", SensReponse::Accepte, T0).await, Err(ErreurParLien::Code(RefusCode::Aucun))), "aucune réponse sans code demandé");
    demander(&m, JETON, T0).await.unwrap();
    let code = m.dernier_code();
    assert!(matches!(repondre(&m, JETON, "12345", SensReponse::Accepte, T0).await, Err(ErreurParLien::CodeMalForme)));
    assert_eq!(m.0.lock().unwrap().code.as_ref().unwrap().1.essais, 0, "un code mal formé ne compte pas d'essai");
    assert!(matches!(repondre(&m, JETON, "000000", SensReponse::Accepte, T0).await, Err(ErreurParLien::Code(RefusCode::Faux { restants })) if restants == CODE_ESSAIS_MAX - 1));
    assert!(matches!(repondre(&m, JETON, &code, SensReponse::Accepte, T0 + CODE_VALIDITE_SECONDES).await, Err(ErreurParLien::Code(RefusCode::Perime))));
    assert_eq!(m.0.lock().unwrap().etat, EtatDuDevis::Envoye, "rien n'est écrit");
    for (etat, vu) in [(EtatDuDevis::Accepte, EtatParLien::Accepte), (EtatDuDevis::Annule, EtatParLien::Annule), (EtatDuDevis::Converti, EtatParLien::Accepte)] {
        let m = Monde::new(etat, None, Some("awa@client.invalid"));
        let Err(ErreurParLien::Refusee(msg)) = demander(&m, JETON, T0).await else { panic!("{etat:?}") };
        assert_eq!(msg, domaine::lien::message_ne_vaut_plus(vu));
        assert!(matches!(repondre(&m, JETON, "123456", SensReponse::Refuse, T0).await, Err(ErreurParLien::Refusee(_))));
    }
    let m = Monde::new(EtatDuDevis::Envoye, None, None);
    assert!(matches!(demander(&m, JETON, T0).await, Err(ErreurParLien::Refusee(msg)) if msg == REFUS_SANS_ADRESSE));
    assert!(m.0.lock().unwrap().file.is_empty());
}

#[tokio::test] // @edge — le jour de la validité, la réponse passe ; le lendemain, « expiré » ; code demandé
               // plusieurs fois : le dernier seul vaut, et les demandes sont comptées dans l'heure
async fn l56_edge() {
    let m = Monde::new(EtatDuDevis::Envoye, Some("2026-11-20"), Some("awa@client.invalid"));
    demander(&m, JETON, T0).await.unwrap();
    let premier = m.dernier_code();
    demander(&m, JETON, T0 + 1).await.unwrap();
    let second = m.dernier_code();
    assert_ne!(premier, second);
    assert!(matches!(repondre(&m, JETON, &premier, SensReponse::Accepte, T0 + 2).await, Err(ErreurParLien::Code(RefusCode::Faux { .. }))), "l'ancien code ne vaut plus");
    for _ in 2..CODE_DEMANDES_MAX {
        demander(&m, JETON, T0 + 3).await.unwrap();
    }
    assert!(matches!(demander(&m, JETON, T0 + 4).await, Err(ErreurParLien::TropDeDemandes)));
    demander(&m, JETON, T0 + CODE_FENETRE_SECONDES).await.unwrap();
    let code = m.dernier_code();
    repondre(&m, JETON, &code, SensReponse::Accepte, T0 + CODE_FENETRE_SECONDES + 1).await.unwrap();

    let lendemain = Monde::new(EtatDuDevis::Envoye, Some("2026-11-19"), Some("awa@client.invalid"));
    assert!(est_expire(EtatDuDevis::Envoye, Some(j("2026-11-19")), auj()));
    assert!(matches!(demander(&lendemain, JETON, T0).await, Err(ErreurParLien::Refusee(msg)) if msg == domaine::lien::message_ne_vaut_plus(EtatParLien::Expire)));
}

#[tokio::test] // @security — essais répétés : après le nombre permis, même le bon code est refusé, il faut
               // en redemander un ; une seconde réponse ne change rien
async fn l56_security() {
    let m = Monde::new(EtatDuDevis::Envoye, None, Some("awa@client.invalid"));
    demander(&m, JETON, T0).await.unwrap();
    let code = m.dernier_code();
    for _ in 0..CODE_ESSAIS_MAX {
        let _ = repondre(&m, JETON, "999999", SensReponse::Accepte, T0).await;
    }
    assert!(matches!(repondre(&m, JETON, &code, SensReponse::Accepte, T0).await, Err(ErreurParLien::Code(RefusCode::Epuise))));
    assert_eq!(m.0.lock().unwrap().etat, EtatDuDevis::Envoye);
    demander(&m, JETON, T0 + 1).await.unwrap();
    let code = m.dernier_code();
    repondre(&m, JETON, &code, SensReponse::Refuse, T0 + 2).await.unwrap();
    assert!(matches!(repondre(&m, JETON, &code, SensReponse::Accepte, T0 + 3).await, Err(ErreurParLien::Refusee(_))));
    let e = m.0.lock().unwrap();
    assert_eq!((e.etat, e.traces.len()), (EtatDuDevis::Refuse, 1), "une seule réponse compte");
}
