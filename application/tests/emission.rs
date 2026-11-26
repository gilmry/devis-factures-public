//! S0.19 — émission générique sur un faux dépôt en mémoire (compteur sous un verrou, comme la
//! transaction de la base) et une fausse horloge. Quatre classes de tests, sur le profil livré et
//! la fixture. La preuve sur la base réelle (déclencheurs, cent émissions simultanées, deux modes
//! d'isolation) est dans `adaptateurs/tests/emission.rs`. Aucun littéral de pays ici.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use application::emission::{EmettreDocument, ErreurEmission, LireDocumentEmis};
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{Complements, DateEmission, DemandeEmission, DocumentEmis, IdentiteCoeur, LigneEmise, RefusEmission, TypeDocument, VERSION_DU_COEUR};
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::avertissement::DepotAvertissements;
use domaine::emission::{DepotDocumentsEmis, DocumentRelu, HorlogeCalendaire};
use domaine::logo::{DepotLogos, Logo};
use domaine::RepoError;

/// Aucun logo (S4 : l'émission lit le logo du jour ; ces tests n'en déposent pas).
struct SansLogo;
impl DepotLogos for SansLogo {
    async fn lire(&self, _: &str) -> Result<Option<Logo>, RepoError> {
        Ok(None)
    }
    async fn deposer(&self, _: &str, _: &Logo) -> Result<(), RepoError> {
        Ok(())
    }
    async fn retirer(&self, _: &str) -> Result<bool, RepoError> {
        Ok(false)
    }
}

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

#[derive(Default)]
struct Etat {
    compteurs: BTreeMap<(String, String), (u64, Option<DateCalendaire>)>,
    documents: BTreeMap<(String, String), DocumentEmis>,
}

#[derive(Default, Clone)]
struct EnMemoire(Arc<Mutex<Etat>>);

impl DepotDocumentsEmis for EnMemoire {
    async fn emettre<F>(&self, compte: &str, serie: &str, _logo: Option<&Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        tokio::task::yield_now().await;
        let mut e = self.0.lock().unwrap(); // le verrou du compteur : tenu jusqu'à la fin
        let cle = (compte.to_string(), serie.to_string());
        let (dernier, derniere_date) = e.compteurs.get(&cle).copied().unwrap_or((0, None));
        let doc = match sceller(dernier + 1) {
            Ok(d) => d,
            Err(r) => return Ok(Err(r)),
        };
        if derniere_date.is_some_and(|d| doc.emis_le() < d) {
            return Err(RepoError("date antérieure à la dernière émission de la série".into()));
        }
        let rang = match doc.numero() {
            Some(n) if n.rang != dernier + 1 || n.serie != serie => return Err(RepoError("numéro hors du compteur".into())),
            Some(n) => n.rang,
            None => dernier,
        };
        e.compteurs.insert(cle, (rang, Some(doc.emis_le())));
        e.documents.insert((compte.to_string(), doc.id().as_str().to_string()), doc.clone());
        Ok(Ok(doc))
    }

    async fn lire(&self, compte: &str, id: &str) -> Result<Option<DocumentRelu>, RepoError> {
        Ok(self.0.lock().unwrap().documents.get(&(compte.to_string(), id.to_string())).map(|d| DocumentRelu {
            id: d.id().as_str().into(),
            type_document: d.type_document().cle().into(),
            serie: d.numero().map(|n| n.serie.clone()),
            rang: d.numero().map(|n| n.rang),
            emis_le: d.emis_le().to_string(),
            conservation_mois: d.conservation_mois(),
            client: d.client().map(|c| c.as_str().into()),
            instantane: d.instantane().into(),
            empreinte_contenu: d.empreinte_contenu().into(),
            coeur_version: d.coeur().version.clone(),
            coeur_empreinte: d.coeur().empreinte.clone(),
            logo: d.logo().map(str::to_string),
        }))
    }
}

/// Horloge d'essai : des dates données à l'avance, une par appel (la dernière se répète), ou en
/// faute. Elle compte ses appels.
#[derive(Clone)]
struct Horloge {
    dates: Arc<Mutex<Vec<DateCalendaire>>>,
    appels: Arc<Mutex<usize>>,
    en_faute: bool,
}

impl Horloge {
    fn le(dates: &[&str]) -> Self {
        Horloge { dates: Arc::new(Mutex::new(dates.iter().map(|d| DateCalendaire::analyser(d).unwrap()).collect())), appels: Arc::default(), en_faute: false }
    }
}

impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String> {
        if self.en_faute {
            return Err("horloge d'essai en faute".into());
        }
        *self.appels.lock().unwrap() += 1;
        let mut d = self.dates.lock().unwrap();
        let date = if d.len() > 1 { d.remove(0) } else { d[0] };
        Ok(DateEmission { date, fuseau: profil.fuseau(date).ok_or("P14")?.to_string(), base_des_fuseaux: "base d'essai".into() })
    }
}

/// Story 6.10 : ces tests éprouvent l'émission générique, pas l'avertissement ; ils émettent comme
/// le service, **après** l'avoir montré (le texte que le profil exige, s'il en exige un). Le refus
/// sans avertissement est éprouvé par `tests/avertissement.rs`.
fn vu(p: &Profil, dm: &DemandeEmission) -> Complements {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    Complements { avertissement_vu: coeur::emission::avertissement_d_emission(p, dm.type_document, jour).unwrap().map(|t| t.texte), ..Default::default() }
}

async fn emettre_vu<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos>(
    cas: &EmettreDocument<'_, D, H, C, L>,
    ctx: &Contexte,
    code: &str,
    id: &Identifiant,
    dm: &DemandeEmission,
) -> Result<DocumentEmis, ErreurEmission> {
    let c = cas.catalogue.profil(code).map(|p| vu(p, dm)).unwrap_or_default();
    cas.executer_complete(ctx, code, None, id, dm, &c).await
}

/// La trace « montré » d'essai : le texte que le profil de l'entreprise exige, pour tout document.
struct Montre(Option<String>);
impl DepotAvertissements for Montre {
    async fn presenter(&self, _: &str, _: &str, _: &str) -> Result<(), RepoError> {
        Ok(())
    }
    async fn lire(&self, _: &str, _: &str) -> Result<Option<String>, RepoError> {
        Ok(self.0.clone())
    }
}

async fn pour_vu<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos, R: DepotReglages, N: DepotNumerotation>(
    cas: &EmettrePourLEntreprise<'_, D, H, C, L, R, N>,
    ctx: &Contexte,
    id: &Identifiant,
    dm: &DemandeEmission,
) -> Result<DocumentEmis, ErreurEmission> {
    let fiscal = cas.reglages.lire(&ctx.compte_id).await.unwrap().and_then(|r| r.donnee);
    let texte = fiscal.and_then(|f| cas.emission.catalogue.profil(f.pays()).and_then(|p| vu(p, dm).avertissement_vu));
    cas.executer_avertie(ctx, id, dm, &Montre(texte), &id.as_str().to_string(), &Complements::default()).await
}

fn coeur() -> IdentiteCoeur {
    IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn id(n: u32) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// Une facture d'essai, sur un régime qui facture la taxe, dans le premier traitement proposé.
fn demande(profil: &Profil) -> DemandeEmission {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let regime = profil
        .ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(profil.resoudre("P3", "regime", Some(r), jour), coeur::profil::Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(coeur::profil::Brut::booleen) == Some(true)))
        .expect("un régime qui facture la taxe")
        .to_string();
    let traitement = profil
        .ids("P4", "traitement")
        .into_iter()
        .find(|t| profil.taux(t, jour).is_some())
        .expect("un traitement à taux")
        .to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime, ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, profil.monnaie(jour).unwrap()).unwrap(),
                quantite: QuantiteExacte::analyser("1").unwrap(),
                remise: None,
                traitement,
                operation: None,
            },
        }],
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

#[tokio::test] // @happy — sur les deux profils : références 1 puis 2, relecture identique
async fn happy_emettre_et_relire_sur_les_deux_profils() {
    let cat = catalogue();
    for code in cat.codes() {
        let depot = EnMemoire::default();
        let horloge = Horloge::le(&["2026-11-19"]);
        let p = cat.profil(code).unwrap();
        let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo };
        let a = emettre_vu(&cas, &ctx("A"), code, &id(1), &demande(p)).await.unwrap();
        let b = emettre_vu(&cas, &ctx("A"), code, &id(2), &demande(p)).await.unwrap();
        assert_eq!((a.numero().unwrap().rang, b.numero().unwrap().rang), (1, 2), "profil {code}");
        let relu = LireDocumentEmis { documents: &depot }.executer(&ctx("A"), id(1).as_str()).await.unwrap();
        assert_eq!((relu.instantane.as_str(), relu.empreinte_contenu.as_str()), (a.instantane(), a.empreinte_contenu()));
        assert_eq!(relu.coeur_version, VERSION_DU_COEUR);
    }
}

#[tokio::test] // @negative — émission refusée : aucune référence consommée ; profil inconnu ; horloge en faute
async fn negative_refus_sans_reference_consommee() {
    let cat = catalogue();
    let code = cat.codes()[0].to_string();
    let p = cat.profil(&code).unwrap();
    let depot = EnMemoire::default();
    let horloge = Horloge::le(&["2026-11-19"]);
    let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo };
    let mut incomplet = demande(p);
    incomplet.lignes.clear();
    let e = emettre_vu(&cas, &ctx("A"), &code, &id(1), &incomplet).await.unwrap_err();
    assert!(matches!(e, ErreurEmission::Refusee(RefusEmission::Incomplet(_))), "{e:?}");
    let e = emettre_vu(&cas, &ctx("A"), "ZZ", &id(1), &demande(p)).await.unwrap_err();
    assert!(matches!(e, ErreurEmission::Application(ErreurApplication::Validation(_))), "{e:?}");
    let en_faute = Horloge { en_faute: true, ..Horloge::le(&["2026-11-19"]) };
    let e = emettre_vu(&EmettreDocument { documents: &depot, horloge: &en_faute, catalogue: &cat, coeur: &coeur(), logos: &SansLogo }, &ctx("A"), &code, &id(1), &demande(p)).await.unwrap_err();
    assert!(matches!(e, ErreurEmission::Application(ErreurApplication::Depot(_))), "{e:?}");
    let ok = emettre_vu(&cas, &ctx("A"), &code, &id(2), &demande(p)).await.unwrap();
    assert_eq!(ok.numero().unwrap().rang, 1, "les refus n'ont rien consommé");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)] // @edge — cent émissions simultanées : aucun trou, aucun doublon, dans l'ordre des dates
async fn edge_cent_emissions_simultanees() {
    let cat = Arc::new(catalogue());
    let code = cat.codes()[0].to_string();
    let depot = EnMemoire::default();
    // Les dates avancent d'un appel à l'autre (minuit passe pendant la rafale) : la date est prise
    // sous le verrou, donc les références suivent l'ordre des dates.
    let mut dates: Vec<String> = Vec::new();
    for _ in 0..101 {
        dates.push("2026-11-19".into());
    }
    for _ in 0..200 {
        dates.push("2026-11-20".into());
    }
    let refs: Vec<&str> = dates.iter().map(String::as_str).collect();
    let horloge = Horloge::le(&refs);
    let mut taches = Vec::new();
    for n in 0..100u32 {
        let (cat, depot, horloge, code) = (cat.clone(), depot.clone(), horloge.clone(), code.clone());
        taches.push(tokio::spawn(async move {
            let p = cat.profil(&code).unwrap();
            emettre_vu(&EmettreDocument { documents: &depot, horloge: &horloge, catalogue: cat.as_ref(), coeur: &coeur(), logos: &SansLogo }, &ctx("A"), &code, &id(n + 1), &demande(p))
                .await
                .unwrap()
        }));
    }
    let mut docs = Vec::new();
    for t in taches {
        docs.push(t.await.unwrap());
    }
    docs.sort_by_key(|d| d.numero().unwrap().rang);
    let rangs: Vec<u64> = docs.iter().map(|d| d.numero().unwrap().rang).collect();
    assert_eq!(rangs, (1..=100).collect::<Vec<_>>());
    assert!(docs.windows(2).all(|w| w[0].emis_le() <= w[1].emis_le()), "références dans l'ordre des dates");
}

#[tokio::test] // @edge — changement d'année : la suite continue (une suite par type, sans remise à zéro, en attendant R5)
async fn edge_changement_d_annee() {
    let cat = catalogue();
    let code = cat.codes()[0].to_string();
    let p = cat.profil(&code).unwrap();
    let depot = EnMemoire::default();
    let horloge = Horloge::le(&["2026-12-31", "2026-12-31", "2027-01-01", "2027-01-01"]);
    let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo };
    let a = emettre_vu(&cas, &ctx("A"), &code, &id(1), &demande(p)).await.unwrap();
    let b = emettre_vu(&cas, &ctx("A"), &code, &id(2), &demande(p)).await.unwrap();
    assert_eq!((a.emis_le().annee(), b.emis_le().annee()), (2026, 2027));
    assert_eq!(b.numero().unwrap().rang, 2);
}

#[tokio::test] // @security — chaque compte a sa suite ; le document d'un autre compte est introuvable, comme un absent
async fn security_suites_et_lecture_cloisonnees() {
    let cat = catalogue();
    let code = cat.codes()[0].to_string();
    let p = cat.profil(&code).unwrap();
    let depot = EnMemoire::default();
    let horloge = Horloge::le(&["2026-11-19"]);
    let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo };
    emettre_vu(&cas, &ctx("A"), &code, &id(1), &demande(p)).await.unwrap();
    let b = emettre_vu(&cas, &ctx("B"), &code, &id(2), &demande(p)).await.unwrap();
    assert_eq!(b.numero().unwrap().rang, 1, "la suite de B ne doit rien à A");
    let lire = LireDocumentEmis { documents: &depot };
    assert_eq!(lire.executer(&ctx("B"), id(1).as_str()).await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(lire.executer(&ctx("B"), id(9).as_str()).await.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(lire.executer(&ctx("B"), "pas-un-identifiant").await.unwrap_err(), ErreurApplication::Introuvable);
}

#[tokio::test] // S0.20 @negative — une émission qui touche une interdiction du régime est refusée, nommée,
               // avant de sceller : rien n'est émis, aucune référence n'est consommée
async fn s020_interdiction_refusee_sans_reference_consommee() {
    let cat = catalogue();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    // Un profil du catalogue qui a un régime à interdictions (lu du profil, jamais écrit ici).
    let (code, regime) = cat
        .codes()
        .into_iter()
        .find_map(|c| {
            let p = cat.profil(c).unwrap();
            p.ids("P3", "regime").into_iter().find(|r| !coeur::emission::interdictions_du_regime(p, r, jour).unwrap().is_empty()).map(|r| (c.to_string(), r.to_string()))
        })
        .expect("un régime à interdictions dans le catalogue");
    let p = cat.profil(&code).unwrap();
    let traitement = match p.resoudre("P3", "traitement_impose", Some(&regime), jour) {
        coeur::profil::Resolution::Renseignee(v) => v.contenu().champ("traitement").and_then(coeur::profil::Brut::texte).unwrap().to_string(),
        _ => panic!("traitement imposé au régime"),
    };
    let mut dm = demande(p);
    dm.parties.regime = regime.clone();
    dm.lignes[0].saisie.traitement = traitement;
    dm.textes.push(coeur::emission::TexteEcrit { texte: "Mention venue de la taxe".into(), provenance: Some("P4 exigibilite".into()) });
    let depot = EnMemoire::default();
    let horloge = Horloge::le(&["2026-11-19"]);
    let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo };
    let e = emettre_vu(&cas, &ctx("A"), &code, &id(1), &dm).await.unwrap_err();
    assert!(matches!(&e, ErreurEmission::Refusee(RefusEmission::Interdiction { regime: r, code: c, .. }) if *r == regime && c == "mention_de_la_taxe"), "{e:?}");
    dm.textes.clear();
    let ok = emettre_vu(&cas, &ctx("A"), &code, &id(2), &dm).await.unwrap();
    assert_eq!(ok.numero().unwrap().rang, 1, "le refus n'a rien consommé");
    assert!(LireDocumentEmis { documents: &depot }.executer(&ctx("A"), id(1).as_str()).await.is_err(), "rien n'a été émis");
}

// --- Story 2.3 et écart E85 : émettre pour l'entreprise ----------------------------------------
// Le profil est celui du pays de l'entreprise, le régime et les déclarations les siens, le préfixe
// celui du réglage de la numérotation pour le type. Aucun code de pays ici : chaque profil du
// catalogue d'essai est pris tel qu'il est, celui qui permet des séries distinctes est reconnu par
// la règle du cœur.
use application::emission::{EmettrePourLEntreprise, MESSAGE_SANS_PAYS};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::numerotation::{reglage_permis, DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;

struct Fiscal(Mutex<Option<ReglageFiscal>>);
impl DepotReglages for Fiscal {
    async fn lire(&self, _: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(Some(Versionnee { donnee: self.0.lock().unwrap().clone(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        unreachable!()
    }
}

struct Prefixes(Mutex<ReglageNumerotation>);
impl DepotNumerotation for Prefixes {
    async fn lire(&self, _: &str) -> Result<NumerotationEnLigne, RepoError> {
        Ok(Versionnee { donnee: self.0.lock().unwrap().clone(), version: Version::initiale() })
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        unreachable!()
    }
}

fn fiscal_de(p: &Profil, regime: &str) -> Fiscal {
    Fiscal(Mutex::new(Some(ReglageFiscal::new(p.code(), regime, &[]).unwrap())))
}

#[tokio::test] // @happy — profil et régime lus de l'entreprise (l'appelant ne les choisit pas) ; préfixe réglé porté par le document
async fn happy_emettre_pour_l_entreprise() {
    let cat = catalogue();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let d = demande(p);
        let fiscal = fiscal_de(p, &d.parties.regime);
        let mut sans_regime = d.clone();
        sans_regime.parties.regime = String::new();
        let reglable = reglage_permis(p, jour);
        let reglage = if reglable { ReglageNumerotation::relu(&[("facture".into(), "Q-".into())]) } else { ReglageNumerotation::vide() };
        let (depot, horloge) = (EnMemoire::default(), Horloge::le(&["2026-11-19"]));
        let cas = EmettrePourLEntreprise {
            emission: EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo },
            reglages: &fiscal,
            numerotations: &Prefixes(Mutex::new(reglage)),
        };
        let doc = pour_vu(&cas, &ctx("A"), &id(1), &sans_regime).await.unwrap();
        assert_eq!(doc.profil_code(), code);
        assert!(doc.instantane().contains(&format!(r#""regime":"{}""#, d.parties.regime)), "{code} : régime de l'entreprise");
        let n = doc.numero().unwrap();
        if reglable {
            assert_eq!((n.serie.as_str(), n.reference()), ("facture:Q-", "Q-1".to_string()), "{code}");
        } else {
            assert_eq!((n.serie.as_str(), n.reference()), ("facture", "1".to_string()), "{code}");
        }
    }
}

#[tokio::test] // @negative — pays et régime non choisis : refus nommé, aucune référence consommée
async fn negative_sans_pays() {
    let cat = catalogue();
    let code = cat.codes()[0].to_string();
    let p = cat.profil(&code).unwrap();
    let (depot, horloge) = (EnMemoire::default(), Horloge::le(&["2026-11-19"]));
    let fiscal = Fiscal(Mutex::new(None));
    let prefixes = Prefixes(Mutex::new(ReglageNumerotation::vide()));
    let cas = EmettrePourLEntreprise { emission: EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo }, reglages: &fiscal, numerotations: &prefixes };
    let e = pour_vu(&cas, &ctx("A"), &id(1), &demande(p)).await.unwrap_err();
    assert_eq!(e, ErreurEmission::Refusee(RefusEmission::Incomplet(MESSAGE_SANS_PAYS.into())));
    *fiscal.0.lock().unwrap() = Some(ReglageFiscal::new(p.code(), &demande(p).parties.regime, &[]).unwrap());
    assert_eq!(pour_vu(&cas, &ctx("A"), &id(2), &demande(p)).await.unwrap().numero().unwrap().rang, 1, "le refus n'a rien consommé");
}

#[tokio::test] // @edge — préfixe changé entre deux émissions : le premier document garde son numéro ; le suivant ouvre la nouvelle série à 1 ; revenir au premier préfixe reprend sa suite
async fn edge_prefixe_change_entre_deux_emissions() {
    let cat = catalogue();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let p = cat.codes().into_iter().filter_map(|c| cat.profil(c)).find(|p| reglage_permis(p, jour)).expect("un profil réglable au catalogue d'essai");
    let d = demande(p);
    let (depot, horloge) = (EnMemoire::default(), Horloge::le(&["2026-11-19"]));
    let fiscal = fiscal_de(p, &d.parties.regime);
    let prefixes = Prefixes(Mutex::new(ReglageNumerotation::relu(&[("facture".into(), "A-".into())])));
    let cas = EmettrePourLEntreprise { emission: EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo }, reglages: &fiscal, numerotations: &prefixes };
    let premier = pour_vu(&cas, &ctx("A"), &id(1), &d).await.unwrap();
    *prefixes.0.lock().unwrap() = ReglageNumerotation::relu(&[("facture".into(), "B-".into())]);
    let second = pour_vu(&cas, &ctx("A"), &id(2), &d).await.unwrap();
    *prefixes.0.lock().unwrap() = ReglageNumerotation::relu(&[("facture".into(), "A-".into())]);
    let troisieme = pour_vu(&cas, &ctx("A"), &id(3), &d).await.unwrap();
    assert_eq!([premier.numero().unwrap().reference(), second.numero().unwrap().reference(), troisieme.numero().unwrap().reference()], ["A-1", "B-1", "A-2"]);
    let relu = LireDocumentEmis { documents: &depot }.executer(&ctx("A"), id(1).as_str()).await.unwrap();
    assert_eq!(relu.instantane, premier.instantane(), "le document émis n'a pas changé");
}

#[tokio::test] // @security — un préfixe que le profil ne permet pas (réglage d'un ancien pays) : refus, rien n'est consommé ; aucun numéro choisi par l'appelant
async fn security_prefixe_non_permis_refuse() {
    let cat = catalogue();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let p = cat.codes().into_iter().filter_map(|c| cat.profil(c)).find(|p| !reglage_permis(p, jour)).expect("un profil sans réglage au catalogue d'essai");
    let d = demande(p);
    let (depot, horloge) = (EnMemoire::default(), Horloge::le(&["2026-11-19"]));
    let fiscal = fiscal_de(p, &d.parties.regime);
    let prefixes = Prefixes(Mutex::new(ReglageNumerotation::relu(&[("facture".into(), "Q-".into())])));
    let cas = EmettrePourLEntreprise { emission: EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &coeur(), logos: &SansLogo }, reglages: &fiscal, numerotations: &prefixes };
    assert!(matches!(pour_vu(&cas, &ctx("A"), &id(1), &d).await, Err(ErreurEmission::Refusee(RefusEmission::Profil(_)))));
    *prefixes.0.lock().unwrap() = ReglageNumerotation::vide();
    assert_eq!(pour_vu(&cas, &ctx("A"), &id(2), &d).await.unwrap().numero().unwrap().rang, 1);
}
