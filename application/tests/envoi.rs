//! Story 4.7 — envoyer un devis, sur un faux monde en mémoire (brouillons, compteur sous un verrou
//! comme la transaction de la base, réglage, entreprise, clients) et une fausse horloge. Quatre
//! classes, **sur le profil livré et la fixture, sans une ligne changée**. La preuve sur la base
//! (déclencheurs, transaction, deux modes d'isolation) est dans `adaptateurs/tests/envoi.rs`. Aucun
//! littéral de pays : profils, régimes, traitements, prélèvements et mentions se lisent du profil.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::chiffrage::{exclusions_offertes, regle_pour};
use application::envoi::{EnvoyerDevis, ErreurEnvoi, MANQUE_ENTREPRISE};
use application::identite::Contexte;
use application::reglage::profil_offert;
use application::ErreurApplication;
use coeur::commun::{DateCalendaire, Identifiant, QuantiteExacte};
use coeur::emission::{mentions_du_document, DateEmission, DocumentEmis, IdentiteCoeur, RefusEmission, TypeDocument, VERSION_DU_COEUR};
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::clients::{ClientEnLigne, FicheClient, LecturesClients, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, Exclusion, LecturesDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::{Insertion, Remplacement, Versionnee};
use domaine::emission::HorlogeCalendaire;
use domaine::entreprise::{DepotEntreprises, Entreprise, SaisieEntreprise};
use domaine::envoi::{EnvoiDevis, EtatDuDevis, EtatEnLigne, IssueEnvoi, MANQUE_CLIENT, MANQUE_LIGNE};
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur, IdentifiantLegal, IdentifiantsClient, IdentifiantsClientEnLigne, IdentifiantsEmetteur, IdentifiantsEnLigne};
use domaine::logo::{DepotLogos, Logo};
use domaine::numerotation::{DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

const FIXTURE: &str = include_str!("../../profils/fixtures/fr.toml");
const CLIENT: &str = "0190f3a2-7b1c-7d4e-8f00-0000000000c1";
const DEVIS: &str = "0190f3a2-7b1c-7d4e-8f00-0000000000d1";

fn catalogue_avec(fixture: &str) -> CatalogueEmbarque {
    let mut t: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    t.push(("profils/fixtures/fr.toml", fixture));
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

fn catalogue() -> CatalogueEmbarque {
    catalogue_avec(FIXTURE)
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn document(n: u8) -> Identifiant {
    Identifiant::analyser(&format!("0190f3a2-7b1c-7d4e-8f00-0000000000{n:02x}")).unwrap()
}

#[derive(Default)]
struct Etat {
    brouillons: BTreeMap<(String, String), (BrouillonDeDevis, Version, EtatDuDevis, Option<String>)>,
    compteurs: BTreeMap<(String, String), u64>,
    documents: Vec<(String, DocumentEmis)>,
    reglages: BTreeMap<String, ReglageFiscal>,
    entreprises: BTreeMap<String, Entreprise>,
    ids_emetteur: BTreeMap<String, IdentifiantsEmetteur>,
    clients: BTreeMap<(String, String), (FicheClient, IdentifiantsClient)>,
}

#[derive(Default, Clone)]
struct Monde(Arc<Mutex<Etat>>);

fn non_utilise<T>() -> Result<T, RepoError> {
    Err(RepoError("non utilisé par ces tests".into()))
}

impl LecturesDevis for Monde {
    async fn lister(&self, _: &str) -> Result<Vec<BrouillonEnLigne>, RepoError> {
        non_utilise()
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<BrouillonEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().brouillons.get(&(compte.into(), id.into())).map(|(b, v, _, _)| BrouillonEnLigne {
            id: id.into(),
            brouillon: Versionnee { donnee: b.clone(), version: *v },
            client: None,
            cree_le: "2026-11-19T08:00:00Z".into(),
            modifie_le: "2026-11-19T08:00:00Z".into(),
        }))
    }
}

impl EnvoiDevis for Monde {
    async fn envoyer<F>(&self, compte: &str, id: &str, depuis: Version, serie: &str, _logo: Option<&Logo>, sceller: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        tokio::task::yield_now().await;
        let mut e = self.0.lock().unwrap(); // le verrou du devis et du compteur : tenu jusqu'à la fin
        let cle = (compte.to_string(), id.to_string());
        match e.brouillons.get(&cle) {
            None => return Ok(IssueEnvoi::Absent),
            Some((_, v, etat, _)) if *v != depuis || *etat != EtatDuDevis::Brouillon => return Ok(IssueEnvoi::Perime),
            Some(_) => {}
        }
        let c = (compte.to_string(), serie.to_string());
        let dernier = e.compteurs.get(&c).copied().unwrap_or(0);
        let doc = match sceller(dernier + 1) {
            Ok(d) => d,
            Err(r) => return Ok(IssueEnvoi::Refuse(r)),
        };
        if let Some(n) = doc.numero() {
            e.compteurs.insert(c, n.rang);
        }
        e.documents.push((compte.into(), doc.clone()));
        let b = e.brouillons.get_mut(&cle).unwrap();
        b.1 = b.1.suivante().unwrap();
        b.2 = EtatDuDevis::Envoye;
        b.3 = Some(doc.id().as_str().into());
        Ok(IssueEnvoi::Envoye(doc))
    }
    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().brouillons.get(&(compte.into(), id.into())).map(|(_, v, etat, d)| EtatEnLigne { etat: *etat, version: *v, document: d.clone() }))
    }
    async fn etats(&self, _: &str) -> Result<Vec<(String, EtatDuDevis, Option<String>)>, RepoError> {
        non_utilise()
    }
}

impl DepotLogos for Monde {
    async fn lire(&self, _: &str) -> Result<Option<Logo>, RepoError> {
        Ok(None)
    }
    async fn deposer(&self, _: &str, _: &Logo) -> Result<(), RepoError> {
        non_utilise()
    }
    async fn retirer(&self, _: &str) -> Result<bool, RepoError> {
        non_utilise()
    }
}

impl DepotReglages for Monde {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(Some(Versionnee { donnee: self.0.lock().unwrap().reglages.get(compte).cloned(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        non_utilise()
    }
}

impl DepotNumerotation for Monde {
    async fn lire(&self, _: &str) -> Result<NumerotationEnLigne, RepoError> {
        Ok(Versionnee { donnee: ReglageNumerotation::vide(), version: Version::initiale() })
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        non_utilise()
    }
}

impl DepotEntreprises for Monde {
    async fn lire(&self, compte: &str) -> Result<Option<Versionnee<Entreprise>>, RepoError> {
        Ok(self.0.lock().unwrap().entreprises.get(compte).cloned().map(|e| Versionnee { donnee: e, version: Version::initiale() }))
    }
    async fn inserer_si_absente(&self, _: &str, _: &Entreprise) -> Result<Insertion<Entreprise>, RepoError> {
        non_utilise()
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &Entreprise) -> Result<Remplacement<Entreprise>, RepoError> {
        non_utilise()
    }
}

impl DepotIdentifiantsEmetteur for Monde {
    async fn lire(&self, compte: &str) -> Result<Option<IdentifiantsEnLigne>, RepoError> {
        Ok(Some(Versionnee { donnee: self.0.lock().unwrap().ids_emetteur.get(compte).cloned().unwrap_or_default(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &IdentifiantsEmetteur) -> Result<Remplacement<IdentifiantsEmetteur>, RepoError> {
        non_utilise()
    }
}

impl DepotIdentifiantsClients for Monde {
    async fn lire(&self, compte: &str, client: &str) -> Result<Option<(TypeDeClient, IdentifiantsClientEnLigne)>, RepoError> {
        Ok(self.0.lock().unwrap().clients.get(&(compte.into(), client.into())).map(|(f, i)| (f.type_client(), Versionnee { donnee: i.clone(), version: Version::initiale() })))
    }
    async fn remplacer_si_version(&self, _: &str, _: &str, _: Version, _: &IdentifiantsClient) -> Result<Remplacement<IdentifiantsClient>, RepoError> {
        non_utilise()
    }
}

impl LecturesClients for Monde {
    async fn lister(&self, _: &str) -> Result<Vec<ClientEnLigne>, RepoError> {
        non_utilise()
    }
    async fn lire(&self, compte: &str, id: &str) -> Result<Option<ClientEnLigne>, RepoError> {
        Ok(self.0.lock().unwrap().clients.get(&(compte.into(), id.into())).map(|(f, _)| ClientEnLigne { id: id.into(), fiche: Versionnee { donnee: f.clone(), version: Version::initiale() }, archive_le: None }))
    }
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: date(), fuseau: profil.fuseau(date()).ok_or("P14")?.to_string(), base_des_fuseaux: "base d'essai".into() })
    }
}

fn coeur() -> IdentiteCoeur {
    IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "e".repeat(64) }
}

/// Le compte `compte` : son entreprise nommée, le pays `code` au régime `regime`, un client.
fn monde(compte: &str, code: &str, regime: &str) -> Monde {
    let m = Monde::default();
    {
        let mut e = m.0.lock().unwrap();
        e.reglages.insert(compte.into(), ReglageFiscal::relu(code.into(), regime.into(), vec![]));
        e.entreprises.insert(compte.into(), Entreprise::relire(SaisieEntreprise { nom: "Atelier de l'envoi".into(), ville: "Ville d'essai".into(), ..Default::default() }));
        e.clients.insert((compte.into(), CLIENT.into()), (FicheClient::relue("Awa Essai".into(), TypeDeClient::Entreprise, None, None, None, None, None), IdentifiantsClient::default()));
    }
    m
}

/// Un brouillon complet sous la règle du profil : un client, une ligne au prix dans la monnaie du
/// pays, son traitement (le premier offert ; aucun si le régime en impose un), une unité, une
/// validité, des notes et des conditions.
fn brouillon_complet(p: &Profil, regime: &str) -> BrouillonDeDevis {
    let regle = regle_pour(p, regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    BrouillonDeDevis::relu(Some(CLIENT.into()), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), Some("Acompte à la commande".into()))
}

/// Les régimes du profil sous lesquels une ligne peut porter un traitement (offert ou imposé). Un
/// régime sans taxe ni traitement imposé n'en a aucun (S4V1-E13, fixture) : rien ne s'y chiffre, rien
/// ne s'y envoie (écart S6VA-E3).
fn regimes_envoyables(p: &Profil) -> Vec<String> {
    profil_offert(p, date()).regimes.into_iter().map(|r| r.id).filter(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty())).collect()
}

fn poser(m: &Monde, compte: &str, b: BrouillonDeDevis) {
    m.0.lock().unwrap().brouillons.insert((compte.into(), DEVIS.into()), (b, Version::initiale(), EtatDuDevis::Brouillon, None));
}

async fn envoyer(m: &Monde, cat: &CatalogueEmbarque, compte: &str, depuis: Option<u64>, n: u8) -> Result<DocumentEmis, ErreurEnvoi> {
    let c = coeur();
    EnvoyerDevis { devis: m, envoi: m, horloge: &Horloge, catalogue: cat, coeur: &c, logos: m, reglages: m, numerotations: m, entreprises: m, identifiants: m, clients: m }
        .executer(&ctx(compte), DEVIS, depuis, document(n).as_str())
        .await
}

fn etat(m: &Monde, compte: &str) -> (EtatDuDevis, u64) {
    let e = m.0.lock().unwrap();
    let (_, v, etat, _) = &e.brouillons[&(compte.to_string(), DEVIS.to_string())];
    (*etat, v.valeur())
}

#[tokio::test] // @happy — envoi d'un brouillon complet, chaque régime des deux profils : « envoyé »,
               // référence du compteur, instantané avec client, ligne, unité, validité, notes, conditions et
               // les mentions que le profil fait porter à un devis à ce régime
async fn happy_envoi_sur_les_deux_profils() {
    let cat = catalogue();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        for r in regimes_envoyables(p) {
            let m = monde("a", code, &r);
            poser(&m, "a", brouillon_complet(p, &r));
            let doc = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap_or_else(|e| panic!("{code} {r} : {e:?}"));
            assert_eq!(doc.type_document(), TypeDocument::Devis);
            assert_eq!(doc.numero().map(|n| n.rang), Some(1), "{code}");
            assert_eq!(etat(&m, "a"), (EtatDuDevis::Envoye, 2));
            let i = doc.instantane();
            for attendu in ["\"Awa Essai\"", "\"Atelier de l'envoi\"", "\"unite\":\"m²\"", "\"validite\":\"2026-12-31\"", "\"notes\":\"Accès par la cour\"", "\"conditions\":\"Acompte à la commande\"", &format!("\"regime\":\"{r}\"")] {
                assert!(i.contains(attendu), "{code} {r} : {attendu} absent");
            }
            for t in mentions_du_document(p, TypeDocument::Devis, &r, date()) {
                assert!(i.contains(&format!("\"texte\":\"{}\"", t.texte)), "{code} {r} : mention « {} » absente", t.texte);
            }
            // Un champ vide de l'entreprise n'est pas écrit (S4V1-E30) : aucune valeur vide.
            assert!(!i.contains(",\"\"]"), "{code} : valeur vide écrite");
        }
    }
}

#[tokio::test] // @happy — les exclusions déclarées par le professionnel passent à la demande d'émission,
               // avec leur motif (E89, S4V1-E22)
async fn happy_exclusions_passees_avec_leur_motif() {
    let cat = catalogue();
    let mut vues = 0;
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = regimes_envoyables(p)[0].clone();
        let Some(e) = exclusions_offertes(p, date()).into_iter().next() else { continue };
        let m = monde("a", code, &regime);
        poser(&m, "a", brouillon_complet(p, &regime).avec_exclusions(vec![Exclusion { prelevement: e.prelevement.clone(), sorte: e.sorte.clone(), motif: "Attestation présentée".into() }]));
        let doc = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap();
        assert!(doc.instantane().contains(&format!("{{\"prelevement\":\"{}\",\"sorte\":\"{}\",\"motif\":\"Attestation présentée\"}}", e.prelevement, e.sorte)), "{code}");
        vues += 1;
    }
    assert!(vues > 0, "aucun profil n'offre d'exclusion : cas non éprouvé");
}

#[tokio::test] // @negative — brouillon incomplet ou « à rattacher » : refusé, chaque manque nommé ; rien n'est émis
async fn negative_incomplet_chaque_manque_nomme() {
    let cat = catalogue();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = regimes_envoyables(p)[0].clone();
    let m = monde("a", code, &regime);
    poser(&m, "a", BrouillonDeDevis::relu(None, vec![], None, None, None));
    assert_eq!(envoyer(&m, &cat, "a", Some(1), 1).await.unwrap_err(), ErreurEnvoi::Incomplet(vec![MANQUE_CLIENT.into(), MANQUE_LIGNE.into()]));
    m.0.lock().unwrap().entreprises.clear();
    poser(&m, "a", brouillon_complet(p, &regime));
    assert_eq!(envoyer(&m, &cat, "a", Some(1), 1).await.unwrap_err(), ErreurEnvoi::Incomplet(vec![MANQUE_ENTREPRISE.into()]));
    assert_eq!(etat(&m, "a"), (EtatDuDevis::Brouillon, 1));
    assert!(m.0.lock().unwrap().documents.is_empty());
}

#[tokio::test] // @negative — un identifiant que le profil exige sur le devis manque : refusé avec son nom
               // (profil d'essai tiré de la fixture : aucun profil livré ne l'exige encore, S4V1-E5)
async fn negative_identifiant_exige_nomme() {
    let essai = format!("{FIXTURE}\n[[valeurs]]\nparametre = \"P5\"\ncle = \"identifiant\"\nid = \"type_essai\"\nvaleur = {{ nom = \"Identifiant d'essai\", obligatoire_sur = [\"devis\"] }}\norigine = \"choix\"\ndecide_par = \"essai\"\netat_adr = [\"essai\"]\n");
    let cat = catalogue_avec(&essai);
    let code = cat.codes().into_iter().find(|c| cat.profil(c).unwrap().ids("P5", "identifiant").contains(&"type_essai")).unwrap();
    let p = cat.profil(code).unwrap();
    let regime = regimes_envoyables(p)[0].clone();
    let m = monde("a", code, &regime);
    poser(&m, "a", brouillon_complet(p, &regime));
    let ErreurEnvoi::Incomplet(manques) = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap_err() else { panic!("refus attendu") };
    assert_eq!(manques, vec!["Identifiant exigé sur un devis, non renseigné : Identifiant d'essai.".to_string()]);
    m.0.lock().unwrap().ids_emetteur.insert("a".into(), IdentifiantsEmetteur::relu(vec![IdentifiantLegal::relu("type_essai".into(), "123".into())], String::new()));
    let doc = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap();
    assert!(doc.instantane().contains("[\"type_essai\",\"123\"]"));
}

#[tokio::test] // @negative — un devis envoyé ne s'envoie pas deux fois (double appui) : périmé, aucune
               // seconde référence
async fn negative_deja_envoye() {
    let cat = catalogue();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = regimes_envoyables(p)[0].clone();
    let m = monde("a", code, &regime);
    poser(&m, "a", brouillon_complet(p, &regime));
    envoyer(&m, &cat, "a", Some(1), 1).await.unwrap();
    assert!(matches!(envoyer(&m, &cat, "a", Some(1), 2).await, Err(ErreurEnvoi::Perime(_))));
    assert!(matches!(envoyer(&m, &cat, "a", Some(2), 2).await, Err(ErreurEnvoi::Perime(_))));
    assert_eq!(m.0.lock().unwrap().documents.len(), 1);
}

#[tokio::test] // @edge — version périmée : rien n'est émis ; régime changé entre le brouillon et l'envoi :
               // un traitement devenu impossible est un manque nommé ; deux brouillons : deux références consécutives
async fn edge_version_regime_et_suite() {
    let cat = catalogue();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let tous = profil_offert(p, date()).regimes;
        let regimes = regimes_envoyables(p);
        let m = monde("a", code, &regimes[0]);
        poser(&m, "a", brouillon_complet(p, &regimes[0]));
        assert!(matches!(envoyer(&m, &cat, "a", Some(2), 1).await, Err(ErreurEnvoi::Perime(_))));
        assert!(m.0.lock().unwrap().compteurs.is_empty(), "{code} : référence consommée");
        // Un régime dont la règle n'offre pas le traitement de la ligne.
        let t = brouillon_complet(p, &regimes[0]).lignes()[0].traitement().map(str::to_string);
        if let Some(autre) = tous.iter().find(|r| regle_pour(p, &r.id, date()).is_some_and(|g| g.impose.is_none() && t.as_deref().is_some_and(|t| !g.traitements.iter().any(|x| x.id == t)))) {
            m.0.lock().unwrap().reglages.insert("a".into(), ReglageFiscal::relu(code.into(), autre.id.clone(), vec![]));
            let ErreurEnvoi::Incomplet(manques) = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap_err() else { panic!("{code} : refus attendu") };
            assert_eq!(manques, vec!["Ligne 1 : son traitement de taxe n'est plus offert à votre régime.".to_string()]);
            m.0.lock().unwrap().reglages.insert("a".into(), ReglageFiscal::relu(code.into(), regimes[0].clone(), vec![]));
        }
        let a = envoyer(&m, &cat, "a", Some(1), 1).await.unwrap();
        poser(&m, "a", brouillon_complet(p, &regimes[0]));
        let b = envoyer(&m, &cat, "a", Some(1), 2).await.unwrap();
        assert_eq!((a.numero().unwrap().rang, b.numero().unwrap().rang), (1, 2), "{code}");
    }
}

#[tokio::test] // @security — le brouillon d'un autre compte n'est pas envoyable (introuvable, comme un
               // absent) ; un identifiant illisible non plus ; une version absente est refusée ; aucune référence consommée
async fn security_brouillon_d_un_autre() {
    let cat = catalogue();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = regimes_envoyables(p)[0].clone();
    let m = monde("a", code, &regime);
    m.0.lock().unwrap().reglages.insert("b".into(), ReglageFiscal::relu(code.into(), regime.clone(), vec![]));
    poser(&m, "a", brouillon_complet(p, &regime));
    assert_eq!(envoyer(&m, &cat, "b", Some(1), 1).await.unwrap_err(), ErreurEnvoi::Application(ErreurApplication::Introuvable));
    let c = coeur();
    let cas = EnvoyerDevis { devis: &m, envoi: &m, horloge: &Horloge, catalogue: &cat, coeur: &c, logos: &m, reglages: &m, numerotations: &m, entreprises: &m, identifiants: &m, clients: &m };
    assert_eq!(cas.executer(&ctx("a"), "pas-un-identifiant", Some(1), document(1).as_str()).await.unwrap_err(), ErreurEnvoi::Application(ErreurApplication::Introuvable));
    assert!(matches!(cas.executer(&ctx("a"), DEVIS, None, document(1).as_str()).await.unwrap_err(), ErreurEnvoi::Application(ErreurApplication::Validation(_))));
    assert!(m.0.lock().unwrap().compteurs.is_empty() && m.0.lock().unwrap().documents.is_empty());
    assert_eq!(etat(&m, "a"), (EtatDuDevis::Brouillon, 1));
}
