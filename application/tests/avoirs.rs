//! Reprise S11V1-E17 — stories 6.5, 6.4 et 6.12 (corriger ou annuler une facture émise par un avoir)
//! et 6.8 (registre des avoirs), côté application : les cas d'usage `EmettreAvoir`, `LireAvoirs`,
//! `ObtenirFichierAvoir` et `LireRegistreAvoirs` sur un dépôt en mémoire, à l'image de
//! `tests/paiements.rs`. Quatre classes de tests sur le profil livré et la fixture ; aucun régime,
//! aucun traitement, aucune monnaie ni aucune colonne écrits ici (tout est lu du catalogue). Aucun
//! comportement n'est changé : ces essais disent ce que la couche fait déjà. La preuve sur la base
//! réelle reste `adaptateurs/tests/avoirs.rs`.
use std::sync::Mutex;

use application::avoirs::{facture_a_corriger, identifiant_avoir, regle_de, registre_exige, AvoirEmis, Credit, EmettreAvoir, ErreurAvoir, LireAvoirs, ObtenirFichierAvoir, CODE_ANNULEE, CODE_PAS_EMISE};
use application::identite::Contexte;
use application::registre_avoirs::{exportable, imprimable, LireRegistreAvoirs, CODE_NON_EXIGE};
use application::rendu::ErreurFichier;
use application::ErreurApplication;
use coeur::calcul::{calculer, LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{
    avertissement_d_emission, regle_avoir, registre_avoirs, ClientEmis, DateEmission, DocumentEmis, FactureOrigine, IdentiteCoeur, LigneCreditee, LigneOrigine, MontantsScelles, RefusEmission,
    TypeDocument, VERSION_DU_COEUR,
};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::avertissement::DepotAvertissements;
use domaine::avoirs::{AvoirLu, DepotAvoirs, FactureACorriger, FacturePourAvoir, IssueAvoir, SaisieAvoir, MESSAGE_ANNULEE, MESSAGE_AUCUNE_LIGNE, MESSAGE_IDENTIFIANT, MESSAGE_PAS_EMISE};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::emission::HorlogeCalendaire;
use domaine::factures::EtatDeLaFacture;
use domaine::logo::{DepotLogos, Logo};
use domaine::numerotation::{reglage_permis, DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
use domaine::registre_avoirs::{AvoirDuRegistre, DepotRegistreAvoirs, Registre, RenduRegistre, MESSAGE_NON_EXIGE, MESSAGE_PERIODE};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::rendu::{DevisARemettre, DocumentARemettre, DocumentsARemettre, ErreurRendu, RenduDocument};
use domaine::version::Version;
use domaine::RepoError;

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

/// Les codes des profils du catalogue d'essai (le profil livré, puis la fixture), lus des textes.
fn codes() -> Vec<String> {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    t.iter().map(|(_, texte)| Profil::depuis_texte(texte).unwrap().code().to_string()).collect()
}

/// La facture est émise la veille de l'avoir.
const EMISE_LE: &str = "2026-11-19";
const JOUR: &str = "2026-11-20";

fn d(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

fn q(t: &str) -> QuantiteExacte {
    QuantiteExacte::analyser(t).unwrap()
}

/// Un identifiant (UUID, comme l'écran le tire), stable pour un numéro d'essai.
fn u(n: u32) -> String {
    format!("00000000-0000-4000-8000-{n:012x}")
}

/// La facture du compte « a », et un avoir d'essai.
const FACTURE: u32 = 0x77;

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn coeur_d_essai() -> IdentiteCoeur {
    IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) }
}

/// Une horloge d'essai : le jour de l'avoir ; `faute_au` : l'appel (compté de 1) qui échoue.
struct Horloge {
    appels: Mutex<usize>,
    faute_au: Option<usize>,
}

impl Horloge {
    fn juste() -> Self {
        Horloge { appels: Mutex::new(0), faute_au: None }
    }
    fn en_faute_au(n: usize) -> Self {
        Horloge { appels: Mutex::new(0), faute_au: Some(n) }
    }
}

impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        let mut n = self.appels.lock().unwrap();
        *n += 1;
        if self.faute_au == Some(*n) {
            return Err("horloge d'essai en faute".into());
        }
        Ok(DateEmission { date: d(JOUR), fuseau: p.fuseau(d(JOUR)).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

/// La trace « montré » d'essai (6.10) : le texte que le profil exige pour un avoir, ou rien.
struct Montre(Option<String>);
impl DepotAvertissements for Montre {
    async fn presenter(&self, _: &str, _: &str, _: &str) -> Result<(), RepoError> {
        Ok(())
    }
    async fn lire(&self, _: &str, _: &str) -> Result<Option<String>, RepoError> {
        Ok(self.0.clone())
    }
}

fn montre(p: &Profil) -> Montre {
    Montre(avertissement_d_emission(p, TypeDocument::Avoir, d(JOUR)).ok().flatten().map(|t| t.texte))
}

struct Prefixes(ReglageNumerotation);
impl DepotNumerotation for Prefixes {
    async fn lire(&self, _: &str) -> Result<NumerotationEnLigne, RepoError> {
        Ok(Versionnee { donnee: self.0.clone(), version: Version::initiale() })
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        unreachable!()
    }
}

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

/// Le régime qui facture la taxe et le premier traitement à taux du profil (comme `tests/emission.rs`).
fn regime_et_traitement(p: &Profil) -> (String, String) {
    let jour = d(EMISE_LE);
    let regime = p
        .ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .expect("un régime qui facture la taxe")
        .to_string();
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some()).expect("un traitement à taux").to_string();
    (regime, traitement)
}

/// Une facture d'essai de deux lignes (trois unités chacune), telle que son instantané l'a figée.
fn origine(p: &Profil) -> FactureOrigine {
    let jour = d(EMISE_LE);
    let (regime, traitement) = regime_et_traitement(p);
    let monnaie = p.monnaie(jour).unwrap();
    let parties = Parties { regime, ..Default::default() };
    let lignes: Vec<LigneOrigine> = [1000, 500]
        .iter()
        .enumerate()
        .map(|(i, prix)| LigneOrigine { designation: format!("Ligne d'essai {}", i + 1), prix_unitaire: *prix, quantite: q("3"), unite: None, remise: None, traitement: traitement.clone(), operation: None })
        .collect();
    let saisies: Vec<LigneSaisie> = lignes
        .iter()
        .map(|l| LigneSaisie { prix_unitaire: Montant::nouveau(l.prix_unitaire, monnaie.clone()).unwrap(), quantite: l.quantite, remise: None, traitement: l.traitement.clone(), operation: None })
        .collect();
    let calcul = calculer(p, &parties, &saisies, jour).unwrap();
    FactureOrigine {
        id: Identifiant::analyser(&u(0x700)).unwrap(),
        reference: "7".into(),
        type_document: TypeDocument::Facture,
        emise_le: jour,
        parties,
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: Some(ClientEmis { id: Identifiant::analyser(&u(99)).unwrap(), champs: vec![("nom".into(), "Client d'essai".into())] }),
        lignes,
        montants: MontantsScelles::de(&calcul),
    }
}

/// Un avoir relu de son instantané, comme le dépôt réel le relit (`adaptateurs::avoirs::avoir_de`).
fn avoir_lu(doc: &DocumentEmis) -> AvoirLu {
    let i: serde_json::Value = serde_json::from_str(doc.instantane()).unwrap();
    let a = &i["avoir"];
    let lignes = a["lignes_origine"]
        .as_array()
        .unwrap()
        .iter()
        .zip(i["lignes"].as_array().unwrap())
        .map(|(o, l)| LigneCreditee { ligne: usize::try_from(o.as_i64().unwrap()).unwrap(), quantite: q(l["quantite"].as_str().unwrap()) })
        .collect();
    AvoirLu {
        id: doc.id().as_str().to_string(),
        reference: doc.numero().map(|n| n.reference()),
        emis_le: i["emission"]["date"].as_str().unwrap().to_string(),
        motif: a["motif"].as_str().map(str::to_string),
        solde: a["solde"].as_bool().unwrap(),
        lignes,
        montants: doc.montants().clone(),
    }
}

/// La facture du compte « a » en mémoire, ses avoirs (en ajout seul), le rang de la série des avoirs.
/// `pris` : un identifiant que porte un autre document du compte. `cache` : la lecture hors verrou ne
/// voit pas les avoirs (une demande concurrente vient de l'émettre). `force` : l'issue que le dépôt
/// rend sous le verrou, sans rien sceller (la facture a changé entre la lecture et le verrou).
struct Memoire {
    facture: Mutex<Option<FacturePourAvoir>>,
    rang: Mutex<u64>,
    series: Mutex<Vec<String>>,
    emis: Mutex<Vec<DocumentARemettre>>,
    pris: Option<String>,
    cache: bool,
    force: Option<IssueAvoir>,
}

impl Memoire {
    fn avec(facture: Option<FacturePourAvoir>) -> Self {
        Memoire { facture: Mutex::new(facture), rang: Mutex::new(0), series: Mutex::default(), emis: Mutex::default(), pris: None, cache: false, force: None }
    }
    fn emise(p: &Profil) -> Self {
        Self::emise_par(p.code(), origine(p))
    }
    fn emise_par(profil: &str, origine: FactureOrigine) -> Self {
        let f = FactureACorriger { document_id: origine.id.as_str().to_string(), profil: profil.into(), etat: EtatDeLaFacture::Emise, origine, avoirs: Vec::new() };
        Self::avec(Some(FacturePourAvoir::Emise(Box::new(f))))
    }
    fn avoirs(&self) -> Vec<AvoirLu> {
        match &*self.facture.lock().unwrap() {
            Some(FacturePourAvoir::Emise(f)) => f.avoirs.clone(),
            _ => Vec::new(),
        }
    }
    fn rang(&self) -> u64 {
        *self.rang.lock().unwrap()
    }
}

impl DepotAvoirs for Memoire {
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourAvoir>, RepoError> {
        if compte != "a" || id != u(FACTURE) {
            return Ok(None);
        }
        Ok(match self.facture.lock().unwrap().clone() {
            Some(FacturePourAvoir::Emise(mut f)) if self.cache => {
                f.avoirs.clear();
                Some(FacturePourAvoir::Emise(f))
            }
            f => f,
        })
    }

    async fn emettre<F>(&self, compte: &str, id: &str, avoir: &str, serie: &str, _: Option<&Logo>, sceller: F) -> Result<IssueAvoir, RepoError>
    where
        F: FnOnce(u64, &FactureACorriger) -> Result<DocumentEmis, RefusEmission>,
    {
        if compte != "a" || id != u(FACTURE) {
            return Ok(IssueAvoir::Absent);
        }
        if let Some(issue) = &self.force {
            return Ok(issue.clone());
        }
        let mut facture = self.facture.lock().unwrap();
        let f = match facture.as_mut() {
            None => return Ok(IssueAvoir::Absent),
            Some(FacturePourAvoir::Brouillon) => return Ok(IssueAvoir::Brouillon),
            Some(FacturePourAvoir::Emise(f)) => f,
        };
        if let Some(deja) = f.avoirs.iter().find(|a| a.id == avoir) {
            return Ok(IssueAvoir::Rejoue(deja.clone()));
        }
        if self.pris.as_deref() == Some(avoir) {
            return Ok(IssueAvoir::IdentifiantPris);
        }
        let mut rang = self.rang.lock().unwrap();
        match sceller(*rang + 1, f) {
            Err(r) => Ok(IssueAvoir::Refuse(r)),
            Ok(doc) => {
                *rang += 1;
                self.series.lock().unwrap().push(serie.to_string());
                let lu = avoir_lu(&doc);
                self.emis.lock().unwrap().push(DocumentARemettre { id: lu.id.clone(), type_document: "avoir".into(), etat: "emis".into(), reference: lu.reference.clone(), instantane: doc.instantane().to_string(), logo: None });
                f.avoirs.push(lu);
                Ok(IssueAvoir::Emis(doc))
            }
        }
    }
}

impl DocumentsARemettre for Memoire {
    async fn du_devis(&self, _: &str, _: &str) -> Result<DevisARemettre, RepoError> {
        unreachable!()
    }
    async fn de_la_facture(&self, _: &str, _: &str) -> Result<DevisARemettre, RepoError> {
        unreachable!()
    }
    async fn document(&self, compte: &str, document: &str) -> Result<Option<DocumentARemettre>, RepoError> {
        Ok(if compte == "a" { self.emis.lock().unwrap().iter().find(|x| x.id == document).cloned() } else { None })
    }
}

/// Un rendu d'essai : un PDF minimal, qui nomme le document.
struct Rendu;
impl RenduDocument for Rendu {
    async fn rendre(&self, x: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
        Ok(format!("%PDF-1.7 {} {}", x.type_document, x.reference.clone().unwrap_or_default()).into_bytes())
    }
}

type Cas<'a> = EmettreAvoir<'a, CatalogueEmbarque, Horloge, Memoire, Montre, Prefixes, SansLogo>;

/// Les doublures d'une émission : ce que le cas d'usage emprunte.
struct Banc {
    catalogue: CatalogueEmbarque,
    horloge: Horloge,
    vu: Montre,
    prefixes: Prefixes,
    coeur: IdentiteCoeur,
}

impl Banc {
    fn pour(p: &Profil) -> Self {
        Banc { catalogue: catalogue(), horloge: Horloge::juste(), vu: montre(p), prefixes: Prefixes(ReglageNumerotation::vide()), coeur: coeur_d_essai() }
    }
    fn cas<'a>(&'a self, m: &'a Memoire) -> Cas<'a> {
        EmettreAvoir { catalogue: &self.catalogue, horloge: &self.horloge, avoirs: m, avertissements: &self.vu, numerotations: &self.prefixes, logos: &SansLogo, coeur: &self.coeur }
    }
}

fn lignes(l: &[(usize, &str)]) -> Credit {
    Credit::Lignes(SaisieAvoir { lignes: l.iter().map(|(i, q)| (*i, (*q).to_string())).collect(), motif: Some("Erreur de quantité".into()) })
}

fn reste() -> Credit {
    Credit::Reste { motif: Some("Annulation".into()) }
}

fn refus_d_application(r: Result<AvoirEmis, ErreurAvoir>) -> ErreurApplication {
    match r {
        Err(ErreurAvoir::Application(e)) => e,
        autre => panic!("refus d'application attendu, obtenu {autre:?}"),
    }
}

#[tokio::test] // @happy — sur les deux profils : un avoir partiel (référence 1, lignes et montants relus), puis
               // l'avoir du reste : la facture est annulée, la somme des avoirs est son total dû ; la
               // lecture rend la facture et ses avoirs, le plus ancien d'abord
async fn happy_avoir_partiel_puis_annulation_sur_les_deux_profils() {
    let c = catalogue();
    for code in codes() {
        let p = c.profil(&code).unwrap();
        let (m, banc) = (Memoire::emise(p), Banc::pour(p));
        let cas = banc.cas(&m);
        let AvoirEmis::Emis(premier) = cas.executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await.unwrap_or_else(|e| panic!("profil {code} : {e:?}")) else { panic!("émis") };
        assert_eq!((premier.id().as_str(), premier.numero().map(|n| n.rang)), (u(1).as_str(), Some(1)), "profil {code}");
        let lue = LireAvoirs { avoirs: &m }.executer(&ctx("a"), &u(FACTURE)).await.unwrap().expect("émise");
        assert_eq!(lue.avoirs.len(), 1);
        assert_eq!((lue.avoirs[0].lignes.clone(), lue.avoirs[0].solde, lue.avoirs[0].motif.as_deref()), (vec![LigneCreditee { ligne: 0, quantite: q("1") }], false, Some("Erreur de quantité")));
        assert_eq!(lue.avoirs[0].montants, *premier.montants());
        assert!(!lue.annulee() && lue.attendu_apres_avoirs() < lue.origine.montants.attendu(), "profil {code}");
        let solde = cas.executer(&ctx("a"), &u(FACTURE), &u(2), &reste()).await.unwrap();
        assert_eq!(solde.id(), u(2));
        let lue = facture_a_corriger(&m, &ctx("a"), &u(FACTURE)).await.unwrap();
        assert_eq!(lue.avoirs.iter().map(|a| a.solde).collect::<Vec<_>>(), [false, true]);
        assert!(lue.annulee(), "profil {code}");
        assert_eq!(lue.avoirs.iter().map(|a| a.montants.total_du.unwrap()).sum::<i64>(), lue.origine.montants.total_du.unwrap(), "profil {code} : au chiffre près");
        assert_eq!(lue.attendu_apres_avoirs(), lue.origine.montants.attendu().map(|_| 0));
        assert_eq!(m.rang(), 2);
        // La règle et l'exigence du registre sont celles du profil qui a scellé la facture.
        assert_eq!(regle_de(&c, &lue, d(JOUR)), regle_avoir(p, d(JOUR)).ok());
        assert_eq!(registre_exige(&c, &lue, d(JOUR)), matches!(registre_avoirs(p, d(JOUR)), Ok(Some(_))));
    }
}

#[tokio::test] // @happy — le fichier d'un avoir de la facture : le rendu du document émis, sous son nom
async fn happy_fichier_d_un_avoir() {
    let c = catalogue();
    let p = c.profil(&codes()[0]).unwrap();
    let (m, banc) = (Memoire::emise(p), Banc::pour(p));
    banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(1, "2")])).await.unwrap();
    let cas = ObtenirFichierAvoir { avoirs: &m, documents: &m, rendu: &Rendu, octets_max: 1_000 };
    let f = cas.executer(&ctx("a"), &u(FACTURE), &u(1)).await.unwrap();
    assert_eq!(f.nom, "avoir-1.pdf");
    assert!(f.octets.starts_with(b"%PDF-"));
}

#[tokio::test] // @negative — identifiant d'avoir qui n'est pas un UUID, saisie sans ligne : 400, avant toute
               // lecture ; facture absente : 404 ; brouillon : 422 nommé (la lecture, elle, ne rend
               // aucun avoir, sans erreur) ; quantité au-delà de la facture : refus du cœur ; facture
               // déjà annulée : 422 nommé ; aucun refus ne consomme de référence
async fn negative_refus_nommes_sans_reference_consommee() {
    let c = catalogue();
    let p = c.profil(&codes()[0]).unwrap();
    let (m, banc) = (Memoire::emise(p), Banc::pour(p));
    let cas = banc.cas(&m);
    assert!(identifiant_avoir("pas-un-uuid").is_err() && identifiant_avoir(&u(1)).is_ok());
    assert!(matches!(refus_d_application(cas.executer(&ctx("a"), &u(FACTURE), "pas-un-uuid", &lignes(&[(0, "1")])).await), ErreurApplication::Validation(_)));
    assert_eq!(refus_d_application(cas.executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[])).await), ErreurApplication::Validation(vec![MESSAGE_AUCUNE_LIGNE.into()]));
    assert_eq!(refus_d_application(cas.executer(&ctx("a"), &u(0x999), &u(1), &lignes(&[(0, "1")])).await), ErreurApplication::Introuvable);
    assert_eq!(refus_d_application(cas.executer(&ctx("a"), "pas-un-uuid", &u(1), &lignes(&[(0, "1")])).await), ErreurApplication::Introuvable);
    assert!(matches!(cas.executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "4")])).await, Err(ErreurAvoir::Refusee(RefusEmission::Avoir { .. }))), "quatre unités d'une ligne de trois");
    assert!(matches!(cas.executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(9, "1")])).await, Err(ErreurAvoir::Refusee(RefusEmission::Avoir { .. }))), "une ligne que la facture n'a pas");
    assert_eq!((m.rang(), m.avoirs().len()), (0, 0), "aucun refus n'émet ni ne consomme de référence");
    cas.executer(&ctx("a"), &u(FACTURE), &u(1), &reste()).await.unwrap();
    assert_eq!(refus_d_application(cas.executer(&ctx("a"), &u(FACTURE), &u(2), &lignes(&[(0, "1")])).await), ErreurApplication::Refusee { code: CODE_ANNULEE, message: MESSAGE_ANNULEE.into() });
    assert_eq!(m.rang(), 1);

    let brouillon = Memoire::avec(Some(FacturePourAvoir::Brouillon));
    assert_eq!(refus_d_application(banc.cas(&brouillon).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await), ErreurApplication::Refusee { code: CODE_PAS_EMISE, message: MESSAGE_PAS_EMISE.into() });
    assert_eq!(LireAvoirs { avoirs: &brouillon }.executer(&ctx("a"), &u(FACTURE)).await.unwrap(), None, "un brouillon n'a aucun avoir, sans erreur");
    assert_eq!(LireAvoirs { avoirs: &brouillon }.executer(&ctx("a"), &u(0x999)).await.unwrap_err(), ErreurApplication::Introuvable);
}

#[tokio::test] // @negative — l'avertissement du profil n'a pas été montré pour cet avoir : refus du cœur,
               // quand le profil en exige un (sinon l'avoir s'émet) ; le fichier d'un brouillon, d'un
               // avoir inconnu ou d'un identifiant illisible : introuvable ; fichier au-delà de la borne
async fn negative_avertissement_non_vu_et_fichier_refuse() {
    let c = catalogue();
    for code in codes() {
        let p = c.profil(&code).unwrap();
        let exige = montre(p).0.is_some();
        let (m, mut banc) = (Memoire::emise(p), Banc::pour(p));
        banc.vu = Montre(None);
        match (exige, banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await) {
            (true, Err(ErreurAvoir::Refusee(RefusEmission::AvertissementNonVu(_)))) => assert_eq!(m.rang(), 0),
            (false, Ok(AvoirEmis::Emis(_))) => {}
            (e, r) => panic!("profil {code} : avertissement exigé {e}, obtenu {r:?}"),
        }
    }
    let p = c.profil(&codes()[0]).unwrap();
    let (m, banc) = (Memoire::emise(p), Banc::pour(p));
    banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await.unwrap();
    let fichier = |max| ObtenirFichierAvoir { avoirs: &m, documents: &m, rendu: &Rendu, octets_max: max };
    for (facture, avoir) in [(u(FACTURE), u(2)), (u(FACTURE), "pas-un-uuid".to_string()), (u(0x999), u(1))] {
        assert_eq!(fichier(1_000).executer(&ctx("a"), &facture, &avoir).await.unwrap_err(), ErreurFichier::Application(ErreurApplication::Introuvable), "{facture} {avoir}");
    }
    assert!(matches!(fichier(4).executer(&ctx("a"), &u(FACTURE), &u(1)).await, Err(ErreurFichier::TropLourd(_))));
    let brouillon = Memoire::avec(Some(FacturePourAvoir::Brouillon));
    let cas = ObtenirFichierAvoir { avoirs: &brouillon, documents: &brouillon, rendu: &Rendu, octets_max: 1_000 };
    assert_eq!(cas.executer(&ctx("a"), &u(FACTURE), &u(1)).await.unwrap_err(), ErreurFichier::Application(ErreurApplication::Introuvable));
}

#[tokio::test] // @edge — la demande rejouée rend l'avoir déjà émis, sans rien émettre (vue à la lecture, ou
               // sous le verrou quand une demande concurrente vient de l'émettre) ; un identifiant que
               // porte un autre document : 400 nommé ; le préfixe réglé nomme la série de l'avoir quand
               // le profil le permet, sinon l'avoir est refusé
async fn edge_rejeu_identifiant_pris_et_prefixe() {
    let c = catalogue();
    let p = c.profil(&codes()[0]).unwrap();
    // Le préfixe réglé : porté quand le profil permet des séries distinctes ; sinon refusé par le
    // cœur, sans référence consommée (la règle vient du profil, jamais du code).
    for code in codes() {
        let q = c.profil(&code).unwrap();
        let (m, mut banc) = (Memoire::emise(q), Banc::pour(q));
        banc.prefixes = Prefixes(ReglageNumerotation::relu(&[("avoir".into(), "AV-".into())]));
        match (reglage_permis(q, d(JOUR)), banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await) {
            (true, Ok(AvoirEmis::Emis(emis))) => {
                assert_eq!(emis.numero().map(|n| n.reference()), Some("AV-1".to_string()), "profil {code} : le préfixe réglé est porté");
                assert!(m.series.lock().unwrap()[0].ends_with("AV-"), "la série est celle du préfixe : {:?}", m.series.lock().unwrap());
            }
            (false, Err(ErreurAvoir::Refusee(RefusEmission::Profil(_)))) => assert_eq!((m.rang(), m.avoirs().len()), (0, 0), "profil {code}"),
            (permis, r) => panic!("profil {code} : séries distinctes permises {permis}, obtenu {r:?}"),
        }
    }
    let (mut m, banc) = (Memoire::emise(p), Banc::pour(p));
    banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await.unwrap();
    // Rejouée, même avec un autre contenu : l'avoir déjà émis, vu dès la lecture.
    let rejoue = banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(1, "3")])).await.unwrap();
    assert_eq!(rejoue, AvoirEmis::Rejoue(m.avoirs()[0].clone()));
    // Une demande concurrente : la lecture ne le voit pas encore, le dépôt le rend sous le verrou.
    m.cache = true;
    let rejoue = banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await.unwrap();
    assert_eq!(rejoue, AvoirEmis::Rejoue(m.avoirs()[0].clone()));
    assert_eq!((m.rang(), m.avoirs().len()), (1, 1), "rien n'est émis deux fois");
    m.cache = false;
    m.pris = Some(u(5));
    assert_eq!(refus_d_application(banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(5), &lignes(&[(0, "1")])).await), ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]));
    assert_eq!(m.rang(), 1);
}

#[tokio::test] // @edge — horloge en faute avant le verrou, puis sous le verrou : une erreur du service
               // (500), jamais un refus métier, et aucune référence consommée ; profil absent du
               // catalogue : erreur du service ; la facture devenue brouillon ou absente entre la
               // lecture et le verrou : 422 et 404
async fn edge_horloge_en_faute_profil_absent_et_facture_changee() {
    let c = catalogue();
    let p = c.profil(&codes()[0]).unwrap();
    for appel in [1, 2] {
        let (m, mut banc) = (Memoire::emise(p), Banc::pour(p));
        banc.horloge = Horloge::en_faute_au(appel);
        match refus_d_application(banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await) {
            ErreurApplication::Depot(e) => assert!(e.starts_with("horloge"), "appel {appel} : {e}"),
            e => panic!("appel {appel} : {e:?}"),
        }
        assert_eq!((m.rang(), m.avoirs().len()), (0, 0), "appel {appel}");
    }
    let (inconnu, banc) = (Memoire::emise_par("QQ", origine(p)), Banc::pour(p));
    assert!(matches!(refus_d_application(banc.cas(&inconnu).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await), ErreurApplication::Depot(_)));
    let lue = facture_a_corriger(&inconnu, &ctx("a"), &u(FACTURE)).await.unwrap();
    assert_eq!((regle_de(&c, &lue, d(JOUR)), registre_exige(&c, &lue, d(JOUR))), (None, false), "profil inconnu : aucune règle, aucun registre proposé");
    for (issue, attendu) in [(IssueAvoir::Brouillon, ErreurApplication::Refusee { code: CODE_PAS_EMISE, message: MESSAGE_PAS_EMISE.into() }), (IssueAvoir::Absent, ErreurApplication::Introuvable)] {
        let mut m = Memoire::emise(p);
        m.force = Some(issue);
        assert_eq!(refus_d_application(banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "1")])).await), attendu);
    }
}

#[tokio::test] // @security — un autre compte ne lit, ne corrige ni ne télécharge rien : même réponse qu'une
               // facture absente, et rien n'est émis ; le contenu de l'avoir vient de la facture figée
               // (prix, client, émetteur), jamais de la saisie
async fn security_autre_compte_et_contenu_fige() {
    let c = catalogue();
    let p = c.profil(&codes()[0]).unwrap();
    let (m, banc) = (Memoire::emise(p), Banc::pour(p));
    let AvoirEmis::Emis(doc) = banc.cas(&m).executer(&ctx("a"), &u(FACTURE), &u(1), &lignes(&[(0, "2")])).await.unwrap() else { panic!("émis") };
    let i: serde_json::Value = serde_json::from_str(doc.instantane()).unwrap();
    assert_eq!((i["lignes"][0]["prix_unitaire"].as_i64(), i["lignes"][0]["quantite"].as_str()), (Some(1000), Some("2")), "le prix est celui de la facture");
    assert!(doc.instantane().contains("Client d'essai") && doc.instantane().contains("Atelier d'essai"));
    assert_eq!(refus_d_application(banc.cas(&m).executer(&ctx("b"), &u(FACTURE), &u(2), &lignes(&[(0, "1")])).await), ErreurApplication::Introuvable);
    assert_eq!(LireAvoirs { avoirs: &m }.executer(&ctx("b"), &u(FACTURE)).await.unwrap_err(), ErreurApplication::Introuvable);
    let fichier = ObtenirFichierAvoir { avoirs: &m, documents: &m, rendu: &Rendu, octets_max: 1_000 };
    assert_eq!(fichier.executer(&ctx("b"), &u(FACTURE), &u(1)).await.unwrap_err(), ErreurFichier::Application(ErreurApplication::Introuvable));
    assert_eq!((m.rang(), m.avoirs().len()), (1, 1), "rien n'est émis pour un autre compte");
}

// --- Story 6.8 : le registre des avoirs ----------------------------------------------------------

struct Fiscal(Option<ReglageFiscal>);
impl DepotReglages for Fiscal {
    async fn lire(&self, _: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(Some(Versionnee { donnee: self.0.clone(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        unreachable!()
    }
}

fn fiscal_de(p: &Profil) -> Fiscal {
    Fiscal(Some(ReglageFiscal::new(p.code(), &regime_et_traitement(p).0, &[]).unwrap()))
}

/// Les avoirs du compte « a », et les périodes demandées au dépôt.
struct Avoirs {
    avoirs: Vec<AvoirDuRegistre>,
    demandes: Mutex<Vec<(String, String, String)>>,
}

impl Avoirs {
    fn deux() -> Self {
        let avoir = |reference: &str, motif: Option<&str>| AvoirDuRegistre {
            reference: Some(reference.into()),
            emis_le: JOUR.into(),
            motif: motif.map(str::to_string),
            origine_reference: "7".into(),
            origine_emise_le: EMISE_LE.into(),
            client: vec![("nom".into(), "Client d'essai".into())],
        };
        Avoirs { avoirs: vec![avoir("1", Some("Erreur de quantité")), avoir("2", None)], demandes: Mutex::default() }
    }
}

impl DepotRegistreAvoirs for Avoirs {
    async fn avoirs(&self, compte: &str, du: DateCalendaire, au: DateCalendaire) -> Result<Vec<AvoirDuRegistre>, RepoError> {
        self.demandes.lock().unwrap().push((compte.to_string(), du.to_string(), au.to_string()));
        Ok(if compte == "a" { self.avoirs.clone() } else { Vec::new() })
    }
}

struct Imprime(bool);
impl RenduRegistre for Imprime {
    async fn rendre_registre(&self, r: &Registre) -> Result<Vec<u8>, ErreurRendu> {
        if self.0 { Ok(format!("%PDF-1.7 {} ligne(s)", r.lignes.len()).into_bytes()) } else { Err(ErreurRendu("moteur".into())) }
    }
}

#[tokio::test] // @happy @negative — sur chaque profil : s'il exige un registre, ses colonnes dans son ordre et
               // une ligne par avoir de la période, exportable ; sinon « non exigé », le dépôt n'est
               // pas lu et l'export est refusé (422 nommé)
async fn registre_selon_le_profil() {
    let c = catalogue();
    for code in codes() {
        let p = c.profil(&code).unwrap();
        let (fiscal, avoirs) = (fiscal_de(p), Avoirs::deux());
        let cas = LireRegistreAvoirs { catalogue: &c, reglages: &fiscal, avoirs: &avoirs, date: d(JOUR) };
        let r = cas.executer(&ctx("a"), Some("2026-11-01"), Some("2026-11-30")).await.unwrap();
        assert_eq!((r.du.as_str(), r.au.as_str()), ("2026-11-01", "2026-11-30"));
        match registre_avoirs(p, d(JOUR)).unwrap() {
            Some(colonnes) => {
                assert!(r.exige, "profil {code}");
                assert_eq!(r.colonnes, colonnes.iter().map(|x| x.libelle.clone()).collect::<Vec<_>>(), "profil {code} : colonnes du profil, dans son ordre");
                assert_eq!(r.lignes.len(), 2);
                assert!(r.lignes.iter().all(|l| l.len() == colonnes.len()));
                assert_eq!(*avoirs.demandes.lock().unwrap(), [("a".to_string(), "2026-11-01".to_string(), "2026-11-30".to_string())]);
                assert_eq!(exportable(&r), Ok(()));
                assert!(imprimable(&Imprime(true), &r).await.unwrap().starts_with(b"%PDF-"));
            }
            None => {
                assert_eq!((r.exige, r.colonnes.len(), r.lignes.len()), (false, 0, 0), "profil {code}");
                assert!(avoirs.demandes.lock().unwrap().is_empty(), "profil {code} : rien n'est lu");
                assert_eq!(exportable(&r), Err(ErreurApplication::Refusee { code: CODE_NON_EXIGE, message: MESSAGE_NON_EXIGE.into() }));
            }
        }
    }
}

#[tokio::test] // @negative @edge @security — période mal formée ou à l'envers : 400 nommé, rien n'est lu ;
               // aucun pays choisi : « non exigé », rien n'est lu ; sans bornes : toute la période ;
               // profil absent du catalogue et moteur de rendu en panne : erreurs du service ; un
               // autre compte ne lit que ses avoirs (ici : aucun), le dépôt reçoit son identifiant
async fn registre_periode_sans_pays_pannes_et_cloisonnement() {
    let c = catalogue();
    let Some(p) = codes().iter().filter_map(|code| c.profil(code)).find(|p| matches!(registre_avoirs(p, d(JOUR)), Ok(Some(_)))) else { panic!("aucun profil du catalogue d'essai n'exige de registre") };
    let (fiscal, avoirs) = (fiscal_de(p), Avoirs::deux());
    let cas = LireRegistreAvoirs { catalogue: &c, reglages: &fiscal, avoirs: &avoirs, date: d(JOUR) };
    for (du, au) in [(Some("2026-13-01"), Some("2026-12-31")), (Some("2026-12-31"), Some("2026-01-01")), (Some("hier"), None)] {
        assert_eq!(cas.executer(&ctx("a"), du, au).await.unwrap_err(), ErreurApplication::Validation(vec![MESSAGE_PERIODE.into()]), "{du:?} {au:?}");
    }
    assert!(avoirs.demandes.lock().unwrap().is_empty(), "une période refusée ne lit rien");
    let tout = cas.executer(&ctx("a"), None, None).await.unwrap();
    assert!(tout.exige && tout.lignes.len() == 2 && tout.du < tout.au);
    let b = cas.executer(&ctx("b"), None, None).await.unwrap();
    assert!(b.exige && b.lignes.is_empty(), "un autre compte ne lit rien de « a »");
    assert_eq!(avoirs.demandes.lock().unwrap().iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert!(matches!(imprimable(&Imprime(false), &tout).await, Err(ErreurApplication::Depot(_))));

    let sans_pays = LireRegistreAvoirs { catalogue: &c, reglages: &Fiscal(None), avoirs: &avoirs, date: d(JOUR) };
    let r = sans_pays.executer(&ctx("a"), None, None).await.unwrap();
    assert!(!r.exige && r.lignes.is_empty());
    assert_eq!(avoirs.demandes.lock().unwrap().len(), 2, "sans pays, rien n'est lu");
    let vide = CatalogueEmbarque::depuis_textes(&[]).unwrap();
    let absent = LireRegistreAvoirs { catalogue: &vide, reglages: &fiscal, avoirs: &avoirs, date: d(JOUR) };
    assert!(matches!(absent.executer(&ctx("a"), None, None).await, Err(ErreurApplication::Depot(_))));
}
