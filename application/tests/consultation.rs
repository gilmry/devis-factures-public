//! Story 5.7 — le lien de consultation d'un document émis, sur un faux monde en mémoire (factures,
//! avoirs, liens gardés par « empreinte », compteur des fichiers, traces). Quatre classes. La preuve
//! sur la base (table globale, empreinte seule, transaction du propriétaire, compteur sous verrou,
//! deux modes) est dans `adaptateurs/tests/consultation.rs`.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::consultation::{
    ConsulterDocumentParLien, ErreurFichierParLien, ErreurLienDeConsultation, LireLiensDeConsultation, ObtenirFichierParLien, ObtenirLienDeConsultation, RetirerLienDeConsultation,
};
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use domaine::consultation::{
    consultation_permise, fichier_permis, DocumentParLien, DocumentVise, FichiersComptes, IssueFichier, IssueTirage, LienEnCours, LiensDeConsultation, FENETRE_FICHIERS_SECONDES,
    REFUS_LIEN_BROUILLON, REFUS_LIEN_DEVIS, REFUS_LIEN_EN_ATTENTE, REFUS_LIEN_REFUSE,
};
use domaine::rendu::{DocumentARemettre, ErreurRendu, RenduDocument};
use domaine::RepoError;

const FACTURE: &str = "0190f3a2-7b1c-7d4e-8f00-0000000057f1";
const AVOIR: &str = "0190f3a2-7b1c-7d4e-8f00-0000000057a1";
const AUTRE_AVOIR: &str = "0190f3a2-7b1c-7d4e-8f00-0000000057a2";
const DOC_FACTURE: &str = "0190f3a2-7b1c-7d4e-8f00-0000000057d1";

fn j(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

#[derive(Clone)]
struct Lien {
    jeton: String,
    valable: DateCalendaire,
    fichiers: FichiersComptes,
}

#[derive(Default)]
struct Etat {
    /// (compte, facture) → document émis de la facture (`None` : brouillon), son type, son état.
    factures: BTreeMap<(String, String), Option<(String, String, String)>>,
    /// (compte, facture, avoir) : un avoir est son propre document émis.
    avoirs: Vec<(String, String, String)>,
    /// (compte, document) → lien en cours.
    liens: BTreeMap<(String, String), Lien>,
    tires: u32,
    traces: u32,
    rendus: u32,
    taille: usize,
}

#[derive(Default, Clone)]
struct Monde(Arc<Mutex<Etat>>);

impl Monde {
    fn avec(compte: &str, type_document: &str, etat: &str) -> Self {
        let m = Self::default();
        m.0.lock().unwrap().factures.insert((compte.into(), FACTURE.into()), Some((DOC_FACTURE.into(), type_document.into(), etat.into())));
        m
    }
    fn brouillon(compte: &str) -> Self {
        let m = Self::default();
        m.0.lock().unwrap().factures.insert((compte.into(), FACTURE.into()), None);
        m
    }
    fn avoir(self, compte: &str, avoir: &str) -> Self {
        self.0.lock().unwrap().avoirs.push((compte.into(), FACTURE.into(), avoir.into()));
        self
    }
    fn traces(&self) -> u32 {
        self.0.lock().unwrap().traces
    }
    fn rendus(&self) -> u32 {
        self.0.lock().unwrap().rendus
    }
    fn type_et_etat(e: &Etat, compte: &str, document: &str) -> Option<(String, String)> {
        if e.avoirs.iter().any(|(c, _, a)| c == compte && a == document) {
            return Some(("avoir".into(), "emis".into()));
        }
        e.factures.iter().find_map(|((c, _), d)| d.as_ref().filter(|(id, _, _)| c == compte && id == document).map(|(_, t, s)| (t.clone(), s.clone())))
    }
}

impl LiensDeConsultation for Monde {
    async fn viser(&self, compte: &str, facture: &str, avoir: Option<&str>) -> Result<DocumentVise, RepoError> {
        let e = self.0.lock().unwrap();
        let Some(f) = e.factures.get(&(compte.into(), facture.into())) else { return Ok(DocumentVise::Absent) };
        let Some((document, type_document, etat)) = f.clone() else { return Ok(DocumentVise::Brouillon) };
        Ok(match avoir {
            None => DocumentVise::Emis { document, type_document, etat },
            Some(a) if e.avoirs.iter().any(|(c, f, x)| c == compte && f == facture && x == a) => DocumentVise::Emis { document: a.into(), type_document: "avoir".into(), etat: "emis".into() },
            Some(_) => DocumentVise::Absent,
        })
    }
    async fn tirer(&self, compte: &str, document: &str, valable: DateCalendaire, _: i64) -> Result<IssueTirage, RepoError> {
        let mut e = self.0.lock().unwrap();
        let Some((t, s)) = Monde::type_et_etat(&e, compte, document) else { return Ok(IssueTirage::Absent) };
        if let Err(m) = consultation_permise(&t, &s) {
            return Ok(IssueTirage::Refuse(m));
        }
        e.tires += 1;
        e.traces += 1;
        let jeton = format!("{:064x}", e.tires);
        e.liens.insert((compte.into(), document.into()), Lien { jeton: jeton.clone(), valable, fichiers: FichiersComptes::default() });
        Ok(IssueTirage::Tire(jeton))
    }
    async fn retirer(&self, compte: &str, document: &str) -> Result<bool, RepoError> {
        Ok(self.0.lock().unwrap().liens.remove(&(compte.into(), document.into())).is_some())
    }
    async fn en_cours(&self, compte: &str, facture: &str) -> Result<Vec<LienEnCours>, RepoError> {
        let e = self.0.lock().unwrap();
        let de_la_facture = e.factures.get(&(compte.into(), facture.into())).cloned().flatten().map(|(d, _, _)| d);
        Ok(e.liens
            .iter()
            .filter(|((c, _), _)| c == compte)
            .filter_map(|((_, d), l)| {
                let avoir = if Some(d) == de_la_facture.as_ref() { None } else { Some(d.clone()) };
                Some(LienEnCours { avoir, cree_le: "2026-11-23T08:00:00Z".into(), valable_jusqu_au: l.valable })
            })
            .collect())
    }
    async fn lire(&self, jeton: &str) -> Result<Option<DocumentParLien>, RepoError> {
        let e = self.0.lock().unwrap();
        let Some(((compte, document), l)) = e.liens.iter().find(|(_, l)| l.jeton == jeton) else { return Ok(None) };
        let (type_document, etat) = Monde::type_et_etat(&e, compte, document).unwrap();
        let avoirs = if type_document == "avoir" { 0 } else { e.avoirs.iter().filter(|(c, _, _)| c == compte).count() as u32 };
        Ok(Some(DocumentParLien {
            compte: compte.clone(),
            document: DocumentARemettre { id: document.clone(), type_document, etat, reference: Some("F-1".into()), instantane: "{}".into(), logo: None },
            emis_le: "2026-11-20".into(),
            avoirs,
            valable_jusqu_au: l.valable,
        }))
    }
    async fn compter_fichier(&self, jeton: &str, maintenant: i64, max: u32) -> Result<IssueFichier, RepoError> {
        let mut e = self.0.lock().unwrap();
        let Some(l) = e.liens.values_mut().find(|l| l.jeton == jeton) else { return Ok(IssueFichier::Absent) };
        match fichier_permis(l.fichiers, maintenant, max) {
            Some(apres) => {
                l.fichiers = apres;
                Ok(IssueFichier::Permis)
            }
            None => Ok(IssueFichier::Epuise),
        }
    }
}

impl RenduDocument for Monde {
    async fn rendre(&self, d: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
        let mut e = self.0.lock().unwrap();
        e.rendus += 1;
        Ok(format!("%PDF-1.7 {} {}", d.id, "x".repeat(e.taille)).into_bytes())
    }
}

const JOUR: &str = "2026-11-23";

async fn obtenir(m: &Monde, compte: &str, avoir: Option<&str>, jour: &str) -> Result<String, ErreurLienDeConsultation> {
    ObtenirLienDeConsultation { liens: m, aujourd_hui: j(jour), jours: 30 }.executer(&ctx(compte), FACTURE, avoir, 0).await.map(|l| l.jeton)
}

async fn consulter(m: &Monde, jeton: &str, jour: &str) -> Result<DocumentParLien, ErreurApplication> {
    ConsulterDocumentParLien { liens: m, aujourd_hui: j(jour) }.executer(jeton).await
}

async fn fichier(m: &Monde, jeton: &str, jour: &str, maintenant: i64) -> Result<Vec<u8>, ErreurFichierParLien> {
    ObtenirFichierParLien { liens: m, rendu: m, aujourd_hui: j(jour), octets_max: 1024, fichiers_max: 20 }.executer(jeton, maintenant).await.map(|f| f.octets)
}

fn introuvable<T: std::fmt::Debug>(r: Result<T, ErreurFichierParLien>) {
    assert_eq!(r.unwrap_err(), ErreurFichierParLien::Application(ErreurApplication::Introuvable));
}

#[tokio::test] // @happy — lien d'une facture : obtenu (valable trente jours, trace écrite), ouvert, fichier
               // obtenu, égal au rendu du document ; même parcours pour un avoir ; puis retiré
async fn l57_happy_facture_et_avoir() {
    let m = Monde::avec("a", "facture", "emis").avoir("a", AVOIR);
    let l = ObtenirLienDeConsultation { liens: &m, aujourd_hui: j(JOUR), jours: 30 }.executer(&ctx("a"), FACTURE, None, 0).await.unwrap();
    assert_eq!(l.valable_jusqu_au, j("2026-12-23"));
    assert_eq!(m.traces(), 1, "une trace par lien créé");
    let lu = consulter(&m, &l.jeton, JOUR).await.unwrap();
    assert_eq!((lu.document.type_document.as_str(), lu.avoirs), ("facture", 1), "la facture, et le nombre de ses avoirs");
    let octets = fichier(&m, &l.jeton, JOUR, 10).await.unwrap();
    assert_eq!(octets, m.rendre(&lu.document).await.unwrap(), "le fichier du lien est le rendu du document");

    let de_l_avoir = obtenir(&m, "a", Some(AVOIR), JOUR).await.unwrap();
    let lu = consulter(&m, &de_l_avoir, JOUR).await.unwrap();
    assert_eq!((lu.document.type_document.as_str(), lu.document.id.as_str(), lu.avoirs), ("avoir", AVOIR, 0));
    assert!(fichier(&m, &de_l_avoir, JOUR, 10).await.is_ok());
    assert_eq!(m.traces(), 2);

    let en_cours = LireLiensDeConsultation { liens: &m }.executer(&ctx("a"), FACTURE).await.unwrap();
    assert_eq!(en_cours.len(), 2);
    assert!(en_cours.iter().any(|l| l.avoir.is_none()) && en_cours.iter().any(|l| l.avoir.as_deref() == Some(AVOIR)));
    assert_eq!(RetirerLienDeConsultation { liens: &m }.executer(&ctx("a"), FACTURE, None).await, Ok(true));
    assert_eq!(consulter(&m, &l.jeton, JOUR).await.unwrap_err(), ErreurApplication::Introuvable, "retiré : comme un lien inconnu");
    assert!(consulter(&m, &de_l_avoir, JOUR).await.is_ok(), "le lien de l'avoir n'est pas touché");
}

#[tokio::test] // @negative — lien inconnu ou faux ; retiré ; remplacé ; périmé ; demandé pour un brouillon,
               // pour un devis, pour un document en attente puis refusé par le dispositif (rien d'écrit) ;
               // vingt et unième fichier dans la fenêtre
async fn l57_negative_refus() {
    let m = Monde::avec("a", "facture", "emis");
    for faux in ["", "pas-un-jeton", &"0".repeat(64)] {
        assert_eq!(consulter(&m, faux, JOUR).await.unwrap_err(), ErreurApplication::Introuvable, "{faux}");
        introuvable(fichier(&m, faux, JOUR, 0).await);
    }
    let ancien = obtenir(&m, "a", None, JOUR).await.unwrap();
    let nouveau = obtenir(&m, "a", None, JOUR).await.unwrap();
    assert_eq!(consulter(&m, &ancien, JOUR).await.unwrap_err(), ErreurApplication::Introuvable, "remplacé : l'ancien cesse de valoir");
    assert_eq!(consulter(&m, &nouveau, "2026-12-24").await.unwrap_err(), ErreurApplication::Introuvable, "périmé : comme un lien inconnu");
    introuvable(fichier(&m, &nouveau, "2026-12-24", 0).await);
    assert_eq!(m.rendus(), 0, "aucun fichier fabriqué pour un lien qui ne vaut pas");

    for n in 0..20 {
        assert!(fichier(&m, &nouveau, JOUR, 100 + n).await.is_ok(), "fichier {n}");
    }
    assert_eq!(fichier(&m, &nouveau, JOUR, 200).await.unwrap_err(), ErreurFichierParLien::TropDeFichiers);
    assert_eq!(m.rendus(), 20, "le vingt et unième n'est pas fabriqué");
    assert!(consulter(&m, &nouveau, JOUR).await.is_ok(), "la page reste lisible");

    assert_eq!(obtenir(&Monde::brouillon("a"), "a", None, JOUR).await.unwrap_err(), ErreurLienDeConsultation::Refusee(REFUS_LIEN_BROUILLON));
    for (type_document, etat, refus) in [("devis", "emis", REFUS_LIEN_DEVIS), ("facture", "en_attente_de_certification", REFUS_LIEN_EN_ATTENTE), ("facture", "refuse_par_le_dispositif", REFUS_LIEN_REFUSE)] {
        let m = Monde::avec("a", type_document, etat);
        assert_eq!(obtenir(&m, "a", None, JOUR).await.unwrap_err(), ErreurLienDeConsultation::Refusee(refus), "{type_document} {etat}");
        assert_eq!((m.traces(), m.0.lock().unwrap().liens.len()), (0, 0), "refusé : ni lien ni trace");
    }
}

#[tokio::test] // @edge — ouvert plusieurs fois ; échéance le jour même ; fenêtre du compteur écoulée (il
               // repart) ; lien redemandé après vingt fichiers (compteur à zéro) ; fichier au-delà de la
               // borne de taille (refusé, nommé) ; retrait rejoué ; liens d'un brouillon
async fn l57_edge_echeance_compteur_taille() {
    let m = Monde::avec("a", "facture", "emis");
    let jeton = obtenir(&m, "a", None, JOUR).await.unwrap();
    for _ in 0..3 {
        assert!(consulter(&m, &jeton, JOUR).await.is_ok());
    }
    assert!(consulter(&m, &jeton, "2026-12-23").await.is_ok(), "le jour de l'échéance, le lien vaut");
    assert!(consulter(&m, &jeton, "2026-12-24").await.is_err());

    for n in 0..20 {
        fichier(&m, &jeton, JOUR, 1000 + n).await.unwrap();
    }
    assert_eq!(fichier(&m, &jeton, JOUR, 1000 + FENETRE_FICHIERS_SECONDES - 1).await.unwrap_err(), ErreurFichierParLien::TropDeFichiers);
    assert!(fichier(&m, &jeton, JOUR, 1000 + FENETRE_FICHIERS_SECONDES).await.is_ok(), "fenêtre écoulée : le compteur repart");
    for n in 1..20 {
        fichier(&m, &jeton, JOUR, 1000 + FENETRE_FICHIERS_SECONDES + n).await.unwrap();
    }
    assert_eq!(fichier(&m, &jeton, JOUR, 1000 + FENETRE_FICHIERS_SECONDES + 50).await.unwrap_err(), ErreurFichierParLien::TropDeFichiers);
    let redemande = obtenir(&m, "a", None, JOUR).await.unwrap();
    assert!(fichier(&m, &redemande, JOUR, 1000 + FENETRE_FICHIERS_SECONDES + 60).await.is_ok(), "lien redemandé : compteur à zéro");

    m.0.lock().unwrap().taille = 4096;
    match fichier(&m, &redemande, JOUR, 1000 + FENETRE_FICHIERS_SECONDES + 70).await.unwrap_err() {
        ErreurFichierParLien::TropLourd(message) => assert!(message.contains("taille permise"), "{message}"),
        autre => panic!("attendu : trop lourd, reçu {autre:?}"),
    }

    let retirer = RetirerLienDeConsultation { liens: &m };
    assert_eq!(retirer.executer(&ctx("a"), FACTURE, None).await, Ok(true));
    assert_eq!(retirer.executer(&ctx("a"), FACTURE, None).await, Ok(false), "retrait rejoué : rien à retirer, pas d'erreur");
    let b = Monde::brouillon("a");
    assert_eq!(LireLiensDeConsultation { liens: &b }.executer(&ctx("a"), FACTURE).await, Ok(vec![]));
    assert_eq!(RetirerLienDeConsultation { liens: &b }.executer(&ctx("a"), FACTURE, None).await, Ok(false));
}

#[tokio::test] // @security — la facture d'un autre compte, un identifiant illisible, l'avoir d'une autre
               // facture : introuvables, aucun lien tiré, aucune trace ; un lien ne mène qu'à son
               // document ; rien n'est fabriqué ni compté pour un jeton qui ne vaut pas
async fn l57_security_cloisonnement() {
    let m = Monde::avec("b", "facture", "emis").avoir("b", AVOIR);
    let absent = ErreurLienDeConsultation::Application(ErreurApplication::Introuvable);
    assert_eq!(obtenir(&m, "a", None, JOUR).await.unwrap_err(), absent);
    assert_eq!(obtenir(&m, "a", Some(AVOIR), JOUR).await.unwrap_err(), absent);
    assert_eq!(obtenir(&m, "b", Some(AUTRE_AVOIR), JOUR).await.unwrap_err(), absent, "un avoir qui n'est pas de cette facture");
    assert_eq!(obtenir(&m, "b", Some("pas-un-uuid"), JOUR).await.unwrap_err(), absent);
    let cas = ObtenirLienDeConsultation { liens: &m, aujourd_hui: j(JOUR), jours: 30 };
    assert_eq!(cas.executer(&ctx("b"), "pas-un-uuid", None, 0).await.unwrap_err(), absent);
    assert_eq!((m.traces(), m.0.lock().unwrap().tires), (0, 0), "aucun lien tiré, aucune trace");
    assert_eq!(RetirerLienDeConsultation { liens: &m }.executer(&ctx("a"), FACTURE, None).await, Err(ErreurApplication::Introuvable));
    assert_eq!(LireLiensDeConsultation { liens: &m }.executer(&ctx("a"), FACTURE).await, Err(ErreurApplication::Introuvable));

    let de_b = obtenir(&m, "b", None, JOUR).await.unwrap();
    assert_eq!(RetirerLienDeConsultation { liens: &m }.executer(&ctx("a"), FACTURE, None).await, Err(ErreurApplication::Introuvable));
    let lu = consulter(&m, &de_b, JOUR).await.unwrap();
    assert_eq!(lu.document.id, DOC_FACTURE, "le lien de la facture ne mène qu'à la facture");
    assert_eq!(LireLiensDeConsultation { liens: &m }.executer(&ctx("b"), FACTURE).await.unwrap().len(), 1);

    introuvable(fichier(&m, &de_b, "2027-01-01", 0).await);
    assert_eq!(m.rendus(), 0);
    assert_eq!(m.0.lock().unwrap().liens.values().next().unwrap().fichiers, FichiersComptes::default(), "un lien périmé ne compte rien");
}
