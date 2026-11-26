//! S0.12 — écritures sûres (application/src/ecriture.rs), sur un faux adaptateur en mémoire : clé
//! (compte, identifiant), comparaison et écriture atomiques sous un verrou. Quatre classes de tests.
//! (Hors de `src/` : le contrôle H1 de `verify` n'y admet pas `tokio`.)
use application::ecriture::*;
use application::ErreurApplication;
use domaine::ecriture::{DepotVersionne, Insertion, Remplacement, Versionnee};
use domaine::version::Version;
use domaine::RepoError;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Fiche(String);

#[derive(Default, Clone)]
struct EnMemoire(Arc<Mutex<HashMap<(String, String), Versionnee<Fiche>>>>);

impl EnMemoire {
    fn supprimer(&self, compte: &str, id: &str) {
        self.0.lock().unwrap().remove(&(compte.into(), id.into()));
    }
    fn lire(&self, compte: &str, id: &str) -> Option<Versionnee<Fiche>> {
        self.0.lock().unwrap().get(&(compte.into(), id.into())).cloned()
    }
    fn nombre(&self) -> usize {
        self.0.lock().unwrap().len()
    }
}

impl DepotVersionne<Fiche> for EnMemoire {
    async fn inserer_si_absente(&self, compte: &str, id: &str, donnee: &Fiche) -> Result<Insertion<Fiche>, RepoError> {
        let mut t = self.0.lock().unwrap();
        let cle = (compte.to_string(), id.to_string());
        if let Some(v) = t.get(&cle) {
            return Ok(Insertion::DejaLa(v.clone()));
        }
        let v = Versionnee { donnee: donnee.clone(), version: Version::initiale() };
        t.insert(cle, v.clone());
        Ok(Insertion::Inseree(v))
    }
    async fn remplacer_si_version(
        &self,
        compte: &str,
        id: &str,
        depuis: Version,
        donnee: &Fiche,
    ) -> Result<Remplacement<Fiche>, RepoError> {
        // Une pause hors du verrou rend la course possible ; la comparaison et l'écriture, elles,
        // se font sous le même verrou (comme un UPDATE … WHERE version = $depuis).
        tokio::task::yield_now().await;
        let mut t = self.0.lock().unwrap();
        let Some(v) = t.get_mut(&(compte.to_string(), id.to_string())) else {
            return Ok(Remplacement::Absente);
        };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: donnee.clone(), version: depuis.suivante().map_err(|_| RepoError("version épuisée".into()))? };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

const A: &str = "compte-a";
const B: &str = "compte-b";
const ID: &str = "0190f3a2-7b1c-7d4e-8f00-0123456789ab";
fn f(s: &str) -> Fiche {
    Fiche(s.into())
}
fn conflit(r: Result<Versionnee<Fiche>, RefusEcriture<Fiche>>) -> Versionnee<Fiche> {
    match r {
        Err(RefusEcriture::Conflit(v)) => v,
        autre => panic!("conflit attendu : {autre:?}"),
    }
}

#[tokio::test] // @happy — création, puis modification depuis la bonne version
async fn happy_creation_puis_modification() {
    let d = EnMemoire::default();
    let c = creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    assert_eq!(c.version.valeur(), 1);
    let m = modifier_depuis_version(&d, A, ID, Some(1), f("deux")).await.unwrap();
    assert_eq!((m.donnee, m.version.valeur()), (f("deux"), 2));
    assert_eq!(d.lire(A, ID).unwrap().donnee, f("deux"));
}

#[tokio::test] // @happy — rejouée à l'identique : rien de plus, la même réponse
async fn happy_creation_rejouee_a_l_identique() {
    let d = EnMemoire::default();
    let premiere = creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    let seconde = creer_rejouable(&d, A, &ID.to_uppercase(), f("un")).await.unwrap();
    assert_eq!(premiere, seconde);
    assert_eq!(d.nombre(), 1);
}

#[tokio::test] // @negative — modification sans version ; version nulle ; tout est listé
async fn negative_modification_sans_version() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    let e = modifier_depuis_version(&d, A, ID, None, f("deux")).await.unwrap_err();
    assert_eq!(e, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()])));
    let e = modifier_depuis_version(&d, A, "pas-un-uuid", Some(0), f("deux")).await.unwrap_err();
    assert_eq!(e, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into(), MESSAGE_VERSION.into()])));
    assert_eq!(d.lire(A, ID).unwrap().donnee, f("un"), "rien n'est écrit");
}

#[tokio::test] // @negative — version périmée : conflit, avec la version en ligne ; rien n'est écrasé
async fn negative_version_perimee() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    modifier_depuis_version(&d, A, ID, Some(1), f("deux")).await.unwrap();
    let en_ligne = conflit(modifier_depuis_version(&d, A, ID, Some(1), f("trois")).await);
    assert_eq!((en_ligne.donnee, en_ligne.version.valeur()), (f("deux"), 2));
    assert_eq!(d.lire(A, ID).unwrap().donnee, f("deux"));
}

#[tokio::test] // @negative — identifiant de création mal formé ; même identifiant, autre contenu
async fn negative_identifiant_mal_forme_et_autre_contenu() {
    let d = EnMemoire::default();
    let e = creer_rejouable(&d, A, "42", f("un")).await.unwrap_err();
    assert_eq!(e, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()])));
    assert_eq!(d.nombre(), 0);
    creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    let en_ligne = conflit(creer_rejouable(&d, A, ID, f("autre")).await);
    assert_eq!(en_ligne.donnee, f("un"), "conflit, pas écrasement");
    assert_eq!(d.lire(A, ID).unwrap().donnee, f("un"));
}

#[tokio::test] // @edge — la même création rejouée dix fois : une seule donnée, dix réponses égales
async fn edge_creation_rejouee_dix_fois() {
    let d = EnMemoire::default();
    let mut reponses = Vec::new();
    for _ in 0..10 {
        reponses.push(creer_rejouable(&d, A, ID, f("un")).await.unwrap());
    }
    assert!(reponses.windows(2).all(|p| p[0] == p[1]));
    assert_eq!(d.nombre(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)] // @edge — deux modifications au même instant depuis la même version : une seule passe
async fn edge_deux_modifications_simultanees() {
    for _ in 0..50 {
        let d = EnMemoire::default();
        creer_rejouable(&d, A, ID, f("un")).await.unwrap();
        let (d1, d2) = (d.clone(), d.clone());
        let t1 = tokio::spawn(async move { modifier_depuis_version(&d1, A, ID, Some(1), f("gauche")).await });
        let t2 = tokio::spawn(async move { modifier_depuis_version(&d2, A, ID, Some(1), f("droite")).await });
        let (r1, r2) = (t1.await.unwrap(), t2.await.unwrap());
        assert_eq!([r1.is_ok(), r2.is_ok()].iter().filter(|x| **x).count(), 1, "{r1:?} {r2:?}");
        let gagnant = r1.or(r2).unwrap();
        assert_eq!(d.lire(A, ID).unwrap(), gagnant);
        assert_eq!(gagnant.version.valeur(), 2);
    }
}

#[tokio::test] // @edge — donnée supprimée entre-temps : introuvable (404), distinct du conflit (409)
async fn edge_donnee_supprimee_entre_temps() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    d.supprimer(A, ID);
    let e = modifier_depuis_version(&d, A, ID, Some(1), f("deux")).await.unwrap_err();
    assert_eq!(e, RefusEcriture::Autre(ErreurApplication::Introuvable));
}

#[tokio::test] // @edge — une création rejouée après une modification : conflit, avec la version en ligne
async fn edge_creation_rejouee_apres_modification() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("un")).await.unwrap();
    modifier_depuis_version(&d, A, ID, Some(1), f("deux")).await.unwrap();
    let en_ligne = conflit(creer_rejouable(&d, A, ID, f("un")).await);
    assert_eq!(en_ligne.version.valeur(), 2);
}

#[tokio::test] // @security — l'identifiant d'un autre compte : ni lu, ni écrasé ; même 404 qu'absent
async fn security_identifiant_d_un_autre_compte() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("de A")).await.unwrap();
    let absent = modifier_depuis_version(&d, B, "0190f3a2-0000-7000-8000-000000000000", Some(1), f("x")).await.unwrap_err();
    let d_un_autre = modifier_depuis_version(&d, B, ID, Some(1), f("de B")).await.unwrap_err();
    assert_eq!(d_un_autre, absent, "même réponse que si la donnée n'existait pas");
    assert_eq!(d_un_autre, RefusEcriture::Autre(ErreurApplication::Introuvable));
    // Créer sous le même identifiant, pour B, crée la donnée de B : celle de A ne se voit pas.
    let de_b = creer_rejouable(&d, B, ID, f("de B")).await.unwrap();
    assert_eq!(de_b.donnee, f("de B"));
    assert_eq!(d.lire(A, ID).unwrap().donnee, f("de A"));
}

#[tokio::test] // @security — le conflit ne renvoie que la version du propriétaire
async fn security_conflit_du_seul_proprietaire() {
    let d = EnMemoire::default();
    creer_rejouable(&d, A, ID, f("de A")).await.unwrap();
    creer_rejouable(&d, B, ID, f("de B")).await.unwrap();
    modifier_depuis_version(&d, A, ID, Some(1), f("de A, v2")).await.unwrap();
    modifier_depuis_version(&d, A, ID, Some(2), f("de A, v3")).await.unwrap();
    modifier_depuis_version(&d, B, ID, Some(1), f("de B, v2")).await.unwrap();
    let en_ligne = conflit(modifier_depuis_version(&d, B, ID, Some(1), f("de B, encore")).await);
    assert_eq!((en_ligne.donnee, en_ligne.version.valeur()), (f("de B, v2"), 2));
}
