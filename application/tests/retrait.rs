//! Story 3.7 — retirer un client (l'archiver ou le supprimer), le rétablir ; une fiche archivée en
//! lecture seule, hors de la liste courante. Faux adaptateur en mémoire : la fiche, sa date
//! d'archivage, et l'ensemble des clients cités par un document. Quatre classes de tests. La preuve
//! sur la base réelle (citation par un document émis seul, retrait et rattachement au même instant,
//! deux modes d'isolation) est dans `adaptateurs/tests/retrait.rs`.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use application::clients::{ChercherClients, CreerClient, IssueRetrait, LireClient, ListerClients, ModifierClient, RefusRetrait, RetablirClient, RetirerClient};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{
    ClientEnLigne, FicheClient, LecturesClients, RechercheClients, Retablissement, Retrait, RetraitClients, SaisieClient, TypeDeClient, CODE_CLIENT_ARCHIVE, MESSAGE_PAS_ARCHIVE,
    MESSAGE_RETRAIT_NON_CONFIRME,
};
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;

type Cle = (String, String);

#[derive(Default)]
struct Etat {
    fiches: BTreeMap<Cle, (Versionnee<FicheClient>, Option<String>)>,
    cites: BTreeSet<Cle>,
    identifiants: BTreeSet<Cle>,
}

#[derive(Default, Clone)]
struct EnMemoire(Arc<Mutex<Etat>>);

fn cle(compte: &str, id: &str) -> Cle {
    (compte.to_string(), id.to_string())
}

fn en_ligne(id: &str, f: &(Versionnee<FicheClient>, Option<String>)) -> ClientEnLigne {
    ClientEnLigne { id: id.into(), fiche: f.0.clone(), archive_le: f.1.clone() }
}

impl EnMemoire {
    fn citer(&self, compte: &str, id: &str) {
        self.0.lock().unwrap().cites.insert(cle(compte, id));
    }
    fn declarer_identifiant(&self, compte: &str, id: &str) {
        self.0.lock().unwrap().identifiants.insert(cle(compte, id));
    }
    fn a_des_identifiants(&self, compte: &str, id: &str) -> bool {
        self.0.lock().unwrap().identifiants.contains(&cle(compte, id))
    }
    fn existe(&self, compte: &str, id: &str) -> bool {
        self.0.lock().unwrap().fiches.contains_key(&cle(compte, id))
    }
}

impl DepotVersionne<FicheClient> for EnMemoire {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &FicheClient) -> Result<Insertion<FicheClient>, RepoError> {
        let mut t = self.0.lock().unwrap();
        if let Some(v) = t.fiches.get(&cle(compte, id)) {
            return Ok(Insertion::DejaLa(v.0.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.fiches.insert(cle(compte, id), (v.clone(), None));
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(&self, compte: &str, id: &str, depuis: Version, donnee: &FicheClient) -> Result<Remplacement<FicheClient>, RepoError> {
        let mut t = self.0.lock().unwrap();
        let Some(v) = t.fiches.get_mut(&cle(compte, id)) else { return Ok(Remplacement::Absente) };
        if v.0.version != depuis {
            return Ok(Remplacement::Perimee(v.0.clone()));
        }
        v.0 = Versionnee { donnee: donnee.clone(), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.0.clone()))
    }
}

impl LecturesClients for EnMemoire {
    async fn lister(&self, compte: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        let t = self.0.lock().unwrap();
        let mut v: Vec<ClientEnLigne> = t.fiches.iter().filter(|((c, _), _)| c == compte).map(|((_, id), f)| en_ligne(id, f)).collect();
        v.sort_by(|a, b| (a.fiche.donnee.nom().to_lowercase(), &a.id).cmp(&(b.fiche.donnee.nom().to_lowercase(), &b.id)));
        Ok(v)
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().fiches.get(&cle(compte, id)).map(|f| en_ligne(id, f)))
    }
}

impl RechercheClients for EnMemoire {
    async fn chercher(&self, compte: &str, texte: &str, au_plus: usize, archives: bool) -> Result<Vec<ClientEnLigne>, RepoError> {
        let t = texte.trim().to_lowercase();
        let mut v: Vec<ClientEnLigne> = self.lister(compte).await?.into_iter().filter(|c| c.est_archive() == archives && c.fiche.donnee.nom().to_lowercase().contains(&t)).collect();
        v.truncate(au_plus);
        Ok(v)
    }
}

impl RetraitClients for EnMemoire {
    async fn retirer_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Retrait, RepoError> {
        let mut t = self.0.lock().unwrap();
        let k = cle(compte, id);
        let Some(f) = t.fiches.get(&k).cloned() else { return Ok(Retrait::Absent) };
        if f.0.version != depuis {
            return Ok(Retrait::Perime(en_ligne(id, &f)));
        }
        if t.cites.contains(&k) {
            let f = t.fiches.get_mut(&k).unwrap();
            if f.1.is_none() {
                f.0.version = depuis.suivante().unwrap();
                f.1 = Some("2026-11-19T08:30:00Z".into());
            }
            return Ok(Retrait::Archive(en_ligne(id, f)));
        }
        t.fiches.remove(&k);
        t.identifiants.remove(&k);
        Ok(Retrait::Supprime)
    }
    async fn retablir_si_version(&self, compte: &str, id: &str, depuis: Version) -> Result<Retablissement, RepoError> {
        let mut t = self.0.lock().unwrap();
        let Some(f) = t.fiches.get_mut(&cle(compte, id)) else { return Ok(Retablissement::Absent) };
        if f.0.version != depuis {
            return Ok(Retablissement::Perime(en_ligne(id, f)));
        }
        if f.1.is_none() {
            return Ok(Retablissement::PasArchive(en_ligne(id, f)));
        }
        f.0.version = depuis.suivante().unwrap();
        f.1 = None;
        Ok(Retablissement::Retabli(en_ligne(id, f)))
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
fn noms(v: &[ClientEnLigne]) -> Vec<String> {
    v.iter().map(|c| c.fiche.donnee.nom().to_string()).collect()
}

#[test] // @happy — cité : archivé (hors de la liste courante, dans celle des archivés, lisible) ;
        // non cité : supprimé avec ses identifiants ; rétabli : de nouveau courant et modifiable
fn happy_archive_supprime_retabli() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        CreerClient { clients: &d }.executer(&a, &id(1), &saisie("Awa Diallo")).await.unwrap();
        CreerClient { clients: &d }.executer(&a, &id(2), &saisie("Moussa")).await.unwrap();
        d.citer("a", &id(1));
        d.declarer_identifiant("a", &id(2));

        let IssueRetrait::Archive(c) = (RetirerClient { clients: &d }).executer(&a, &id(1), Some(1), true).await.unwrap() else { panic!("cité : archivé") };
        assert!(c.est_archive());
        assert_eq!(c.fiche.version.valeur(), 2, "l'archivage passe à la version suivante");
        assert_eq!(noms(&ListerClients { clients: &d }.executer(&a, false).await.unwrap()), ["Moussa"], "hors de la liste courante");
        assert_eq!(noms(&ListerClients { clients: &d }.executer(&a, true).await.unwrap()), ["Awa Diallo"], "dans la liste des archivés");
        assert!(LireClient { clients: &d }.executer(&a, &id(1)).await.unwrap().est_archive(), "sa fiche reste lisible");
        assert_eq!(noms(&ChercherClients { clients: &d }.executer(&a, "awa", true).await.unwrap().clients), ["Awa Diallo"], "la recherche s'y applique");
        assert!(ChercherClients { clients: &d }.executer(&a, "awa", false).await.unwrap().clients.is_empty());

        assert_eq!((RetirerClient { clients: &d }).executer(&a, &id(2), Some(1), true).await.unwrap(), IssueRetrait::Supprime, "non cité : supprimé");
        assert!(!d.existe("a", &id(2)) && !d.a_des_identifiants("a", &id(2)), "fiche et identifiants effacés");

        let r = (RetablirClient { clients: &d }).executer(&a, &id(1), Some(2)).await.unwrap();
        assert!(!r.est_archive());
        assert_eq!(noms(&ListerClients { clients: &d }.executer(&a, false).await.unwrap()), ["Awa Diallo"], "de nouveau courant");
        ModifierClient { clients: &d }.executer(&a, &id(1), Some(3), &saisie("Awa Diallo Sow")).await.unwrap();
    });
}

#[test] // @negative — non confirmé : rien ne change ; modifié ailleurs : conflit, rien n'est fait ;
        // fiche archivée : modification refusée (`client_archive`) ; rétablir un courant : conflit nommé
fn negative_refus() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        CreerClient { clients: &d }.executer(&a, &id(1), &saisie("Awa")).await.unwrap();
        d.citer("a", &id(1));
        let r = (RetirerClient { clients: &d }).executer(&a, &id(1), Some(1), false).await.unwrap_err();
        assert_eq!(r, RefusRetrait::Autre(ErreurApplication::Validation(vec![MESSAGE_RETRAIT_NON_CONFIRME.into()])));
        assert!(!LireClient { clients: &d }.executer(&a, &id(1)).await.unwrap().est_archive(), "rien ne change");

        ModifierClient { clients: &d }.executer(&a, &id(1), Some(1), &saisie("Awa D")).await.unwrap();
        let RefusRetrait::Conflit { en_ligne, .. } = (RetirerClient { clients: &d }).executer(&a, &id(1), Some(1), true).await.unwrap_err() else { panic!("conflit") };
        assert_eq!(en_ligne.fiche.donnee.nom(), "Awa D", "la version en ligne");
        assert!(!LireClient { clients: &d }.executer(&a, &id(1)).await.unwrap().est_archive(), "rien n'est fait");

        let RefusRetrait::Conflit { message, .. } = (RetablirClient { clients: &d }).executer(&a, &id(1), Some(2)).await.unwrap_err() else { panic!("conflit") };
        assert_eq!(message, MESSAGE_PAS_ARCHIVE);

        (RetirerClient { clients: &d }).executer(&a, &id(1), Some(2), true).await.unwrap();
        let r = ModifierClient { clients: &d }.executer(&a, &id(1), Some(3), &saisie("Awa E")).await.unwrap_err();
        assert!(matches!(r, RefusEcriture::Autre(ErreurApplication::Refusee { code, .. }) if code == CODE_CLIENT_ARCHIVE));
        assert_eq!(LireClient { clients: &d }.executer(&a, &id(1)).await.unwrap().fiche.donnee.nom(), "Awa D", "en lecture seule");
        assert!(matches!((RetirerClient { clients: &d }).executer(&a, &id(1), None, true).await, Err(RefusRetrait::Autre(ErreurApplication::Validation(_)))));
    });
}

#[test] // @edge — retirer un archivé : il le reste (même issue) ; un retrait rejoué après une
        // suppression : introuvable ; aucun client archivé : la liste des archivés est vide
fn edge_rejeu_et_vide() {
    let d = EnMemoire::default();
    let a = ctx("a");
    bloquer(async {
        assert!(ListerClients { clients: &d }.executer(&a, true).await.unwrap().is_empty());
        CreerClient { clients: &d }.executer(&a, &id(1), &saisie("Awa")).await.unwrap();
        CreerClient { clients: &d }.executer(&a, &id(2), &saisie("Moussa")).await.unwrap();
        d.citer("a", &id(1));
        (RetirerClient { clients: &d }).executer(&a, &id(1), Some(1), true).await.unwrap();
        let IssueRetrait::Archive(c) = (RetirerClient { clients: &d }).executer(&a, &id(1), Some(2), true).await.unwrap() else { panic!("reste archivé") };
        assert_eq!(c.fiche.version.valeur(), 2, "rien de plus n'est écrit");
        (RetirerClient { clients: &d }).executer(&a, &id(2), Some(1), true).await.unwrap();
        assert_eq!((RetirerClient { clients: &d }).executer(&a, &id(2), Some(1), true).await, Err(RefusRetrait::Autre(ErreurApplication::Introuvable)));
    });
}

#[test] // @security — un client d'un autre compte n'existe pas : retrait et rétablissement
        // introuvables, à l'identique d'un absent, sa fiche intacte
fn security_cloisonnement() {
    let d = EnMemoire::default();
    let (a, b) = (ctx("a"), ctx("b"));
    bloquer(async {
        CreerClient { clients: &d }.executer(&b, &id(7), &saisie("Client de B")).await.unwrap();
        let absent = (RetirerClient { clients: &d }).executer(&a, &id(99), Some(1), true).await;
        assert_eq!((RetirerClient { clients: &d }).executer(&a, &id(7), Some(1), true).await, absent);
        assert_eq!(absent, Err(RefusRetrait::Autre(ErreurApplication::Introuvable)));
        assert_eq!((RetablirClient { clients: &d }).executer(&a, &id(7), Some(1)).await, Err(RefusRetrait::Autre(ErreurApplication::Introuvable)));
        assert!(d.existe("b", &id(7)), "la fiche de B est intacte");
        assert!(matches!((RetirerClient { clients: &d }).executer(&a, "pas-un-id", Some(1), true).await, Err(RefusRetrait::Autre(ErreurApplication::Validation(_)))));
    });
}
