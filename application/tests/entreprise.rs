//! Story 2.1 — cas d'usage de l'identité de l'entreprise, sur un faux dépôt en mémoire (la preuve
//! sur la base réelle, deux enregistrements simultanés compris, est au gate `integration`).
use std::collections::HashMap;
use std::sync::Mutex;

use application::ecriture::RefusEcriture;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::ecriture::{Insertion, Remplacement, Versionnee};
use domaine::entreprise::{DepotEntreprises, Entreprise, SaisieEntreprise};
use domaine::version::Version;
use domaine::RepoError;

#[derive(Default)]
struct Memoire {
    lignes: Mutex<HashMap<String, Versionnee<Entreprise>>>,
    ecritures: Mutex<u32>,
}

impl DepotEntreprises for Memoire {
    async fn lire(&self, compte: &str) -> Result<Option<Versionnee<Entreprise>>, RepoError> {
        Ok(self.lignes.lock().unwrap().get(compte).cloned())
    }
    async fn inserer_si_absente(&self, compte: &str, e: &Entreprise) -> Result<Insertion<Entreprise>, RepoError> {
        let mut l = self.lignes.lock().unwrap();
        if let Some(v) = l.get(compte) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        *self.ecritures.lock().unwrap() += 1;
        let v = Versionnee { donnee: e.clone(), version: Version::initiale() };
        l.insert(compte.into(), v.clone());
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, e: &Entreprise) -> Result<Remplacement<Entreprise>, RepoError> {
        let mut l = self.lignes.lock().unwrap();
        let Some(v) = l.get_mut(compte) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *self.ecritures.lock().unwrap() += 1;
        *v = Versionnee { donnee: e.clone(), version: depuis.suivante().map_err(|_| RepoError("version épuisée".into()))? };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn saisie(nom: &str) -> SaisieEntreprise {
    SaisieEntreprise { nom: nom.into(), ville: "Ville d'essai".into(), ..Default::default() }
}

#[tokio::test] // @happy — saisie complète, relue ; puis modifiée : la nouvelle version remplace l'ancienne
async fn happy_creer_lire_modifier() {
    let d = Memoire::default();
    let enr = EnregistrerEntreprise { depot: &d };
    let v1 = enr.executer(&ctx("a"), None, &saisie("Atelier")).await.unwrap();
    assert_eq!(v1.version, Version::initiale());
    let lu = LireEntreprise { depot: &d }.executer(&ctx("a")).await.unwrap();
    assert_eq!(lu, v1);
    let v2 = enr.executer(&ctx("a"), Some(1), &saisie("Atelier Moussa")).await.unwrap();
    assert_eq!((v2.version.valeur(), v2.donnee.nom()), (2, "Atelier Moussa"));
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx("a")).await.unwrap().donnee.nom(), "Atelier Moussa");
}

#[tokio::test] // @negative — nom vide ; version zéro ; rien n'est écrit ; compte neuf : introuvable
async fn negative_refus_de_saisie() {
    let d = Memoire::default();
    let enr = EnregistrerEntreprise { depot: &d };
    match enr.executer(&ctx("a"), Some(0), &saisie("  ")).await {
        Err(RefusEcriture::Autre(ErreurApplication::Validation(r))) => assert_eq!(r.len(), 2, "{r:?}"),
        autre => panic!("{autre:?}"),
    }
    assert_eq!(*d.ecritures.lock().unwrap(), 0);
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx("a")).await, Err(ErreurApplication::Introuvable));
    assert_eq!(enr.executer(&ctx("a"), Some(1), &saisie("x")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
}

#[tokio::test] // @edge — enregistrer sans changement : rien n'est écrit ; première saisie rejouée : même réponse ;
// deux appareils : le second, parti de la version périmée, est refusé avec la version en ligne
async fn edge_sans_changement_rejeu_et_conflit() {
    let d = Memoire::default();
    let enr = EnregistrerEntreprise { depot: &d };
    let v1 = enr.executer(&ctx("a"), None, &saisie("Atelier")).await.unwrap();
    assert_eq!(enr.executer(&ctx("a"), None, &saisie("Atelier")).await.unwrap(), v1, "rejouée");
    assert_eq!(enr.executer(&ctx("a"), Some(1), &saisie(" Atelier ")).await.unwrap(), v1, "sans changement");
    assert_eq!(*d.ecritures.lock().unwrap(), 1);
    let v2 = enr.executer(&ctx("a"), Some(1), &saisie("Premier appareil")).await.unwrap();
    match enr.executer(&ctx("a"), Some(1), &saisie("Second appareil")).await {
        Err(RefusEcriture::Conflit(en_ligne)) => assert_eq!(en_ligne, v2),
        autre => panic!("{autre:?}"),
    }
    match enr.executer(&ctx("a"), None, &saisie("Autre première saisie")).await {
        Err(RefusEcriture::Conflit(en_ligne)) => assert_eq!(en_ligne, v2, "une identité existe : rien n'est écrasé"),
        autre => panic!("{autre:?}"),
    }
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx("a")).await.unwrap().donnee.nom(), "Premier appareil");
}

#[tokio::test] // @security — l'identité d'un compte n'est ni lue ni touchée par un autre ; chacun la sienne
async fn security_un_compte_ne_voit_que_la_sienne() {
    let d = Memoire::default();
    let enr = EnregistrerEntreprise { depot: &d };
    enr.executer(&ctx("a"), None, &saisie("Entreprise de A")).await.unwrap();
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx("b")).await, Err(ErreurApplication::Introuvable));
    assert_eq!(enr.executer(&ctx("b"), Some(1), &saisie("B écrit")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let b = enr.executer(&ctx("b"), None, &saisie("Entreprise de B")).await.unwrap();
    assert_eq!(b.version, Version::initiale());
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx("a")).await.unwrap().donnee.nom(), "Entreprise de A");
}
