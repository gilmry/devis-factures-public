//! Story 6.10 — l'avertissement de non-certification, côté application : montré (et tracé) par le
//! service avant la confirmation, relu de sa trace à l'émission, exigé par le cœur. Quatre classes de
//! tests sur le profil livré et la fixture ; aucun littéral de pays ni de texte d'avertissement ici
//! (tout est lu du profil). La preuve sur la base réelle : `adaptateurs/tests/avertissement.rs`.
use std::collections::BTreeMap;
use std::sync::Mutex;

use application::avertissement::{LireDispositif, PresenterAvertissement};
use application::emission::{EmettreDocument, EmettrePourLEntreprise, ErreurEmission};
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{
    avertissement_d_emission, Complements, DateEmission, DemandeEmission, DocumentEmis, EtatRaccordement, IdentiteCoeur, LigneEmise, RefusEmission, TypeDocument,
    VERSION_DU_COEUR,
};
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::avertissement::DepotAvertissements;
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::emission::{DepotDocumentsEmis, DocumentRelu, HorlogeCalendaire};
use domaine::logo::{DepotLogos, Logo};
use domaine::numerotation::{DepotNumerotation, NumerotationEnLigne, ReglageNumerotation};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

fn jour(d: &str) -> DateCalendaire {
    DateCalendaire::analyser(d).unwrap()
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

/// Documents émis en mémoire (sans compteur : un document par série suffit ici).
#[derive(Default)]
struct Emis(Mutex<Vec<DocumentEmis>>);
impl DepotDocumentsEmis for Emis {
    async fn emettre<F>(&self, _: &str, _: &str, _: Option<&Logo>, sceller: F) -> Result<Result<DocumentEmis, RefusEmission>, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>,
    {
        let rang = self.0.lock().unwrap().len() as u64 + 1;
        Ok(sceller(rang).inspect(|d| self.0.lock().unwrap().push(d.clone())))
    }
    async fn lire(&self, _: &str, _: &str) -> Result<Option<DocumentRelu>, RepoError> {
        Ok(None)
    }
}

struct Horloge(DateCalendaire);
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: self.0, fuseau: p.fuseau(self.0).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

struct Fiscal(Option<ReglageFiscal>);
impl DepotReglages for Fiscal {
    async fn lire(&self, _: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(Some(Versionnee { donnee: self.0.clone(), version: Version::initiale() }))
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        unreachable!()
    }
}

struct SansPrefixe;
impl DepotNumerotation for SansPrefixe {
    async fn lire(&self, _: &str) -> Result<NumerotationEnLigne, RepoError> {
        Ok(Versionnee { donnee: ReglageNumerotation::vide(), version: Version::initiale() })
    }
    async fn remplacer_si_version(&self, _: &str, _: Version, _: &ReglageNumerotation) -> Result<Remplacement<ReglageNumerotation>, RepoError> {
        unreachable!()
    }
}

/// La trace « montré », en mémoire, par (compte, sujet).
#[derive(Default)]
struct Traces(Mutex<BTreeMap<(String, String), String>>);
impl DepotAvertissements for Traces {
    async fn presenter(&self, compte: &str, sujet: &str, texte: &str) -> Result<(), RepoError> {
        self.0.lock().unwrap().insert((compte.into(), sujet.into()), texte.into());
        Ok(())
    }
    async fn lire(&self, compte: &str, sujet: &str) -> Result<Option<String>, RepoError> {
        Ok(self.0.lock().unwrap().get(&(compte.to_string(), sujet.to_string())).cloned())
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn id(n: u32) -> Identifiant {
    Identifiant::analyser(&format!("00000000-0000-4000-8000-{n:012x}")).unwrap()
}

/// Une facture d'essai du régime `regime`, dans le premier traitement à taux du profil.
fn facture(p: &Profil, regime: &str, date: DateCalendaire) -> DemandeEmission {
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, date).is_some()).expect("un traitement à taux").to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime: regime.into(), ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, p.monnaie(date).unwrap()).unwrap(),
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

/// Un régime du profil qui facture la taxe (la facture d'essai y est permise sous chaque profil).
fn regime_taxe(p: &Profil, date: DateCalendaire) -> String {
    p.ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), date), coeur::profil::Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(coeur::profil::Brut::booleen) == Some(true)))
        .expect("un régime qui facture la taxe")
        .into()
}

fn coeur() -> IdentiteCoeur {
    IdentiteCoeur { version: VERSION_DU_COEUR.into(), empreinte: "0".repeat(64) }
}

/// Monte le cas d'usage pour l'entreprise de pays `code` et de régime `regime`, puis l'emploie.
macro_rules! pour {
    ($cat:expr, $code:expr, $regime:expr, $date:expr, |$cas:ident, $emis:ident| $corps:block) => {{
        let $emis = Emis::default();
        let horloge = Horloge($date);
        let fiscal = Fiscal(Some(ReglageFiscal::new($code, $regime, &[]).unwrap()));
        let $cas = EmettrePourLEntreprise {
            emission: EmettreDocument { documents: &$emis, horloge: &horloge, catalogue: $cat, coeur: &coeur(), logos: &SansLogo },
            reglages: &fiscal,
            numerotations: &SansPrefixe,
        };
        $corps
    }};
}

#[tokio::test] // @happy — sur les deux profils : l'avertissement du profil est montré (et tracé), puis la
               // facture s'émet ; l'instantané garde le texte montré ; réglages : l'état et le texte
async fn happy_montre_puis_emis_sur_les_deux_profils() {
    let cat = catalogue();
    let date = jour("2026-11-19");
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let attendu = avertissement_d_emission(p, TypeDocument::Facture, date).unwrap().expect("dispositif requis, non raccordé").texte;
        let regime = regime_taxe(p, date);
        let traces = Traces::default();
        let fiscal = Fiscal(Some(ReglageFiscal::new(code, &regime, &[]).unwrap()));
        let presenter = PresenterAvertissement { catalogue: &cat, horloge: &Horloge(date), reglages: &fiscal, avertissements: &traces };
        let sujet = id(7).as_str().to_string();
        assert_eq!(presenter.executer(&ctx("A"), &sujet, TypeDocument::Facture).await.unwrap(), Some(attendu.clone()), "{code}");
        pour!(&cat, code, &regime, date, |cas, emis| {
            let doc = cas.executer_avertie(&ctx("A"), &id(1), &facture(p, &regime, date), &traces, &sujet, &Complements::default()).await.unwrap();
            assert!(doc.instantane().contains(&attendu), "{code}");
            assert_eq!(emis.0.lock().unwrap().len(), 1);
        });
        let d = LireDispositif { catalogue: &cat, horloge: &Horloge(date), reglages: &fiscal }.executer(&ctx("A")).await.unwrap();
        assert_eq!((d.etat, d.avertissement), (Some(EtatRaccordement::RequisNonRaccorde), Some(attendu)), "{code}");
    }
}

#[tokio::test] // @negative — appel direct (jamais montré), ou montré pour un autre document : refusé, nommé,
               // rien n'est émis ; un devis : rien à montrer, aucune trace
async fn negative_appel_direct_refuse() {
    let cat = catalogue();
    let date = jour("2026-11-19");
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = regime_taxe(p, date);
        let traces = Traces::default();
        let fiscal = Fiscal(Some(ReglageFiscal::new(code, &regime, &[]).unwrap()));
        let presenter = PresenterAvertissement { catalogue: &cat, horloge: &Horloge(date), reglages: &fiscal, avertissements: &traces };
        presenter.executer(&ctx("A"), id(8).as_str(), TypeDocument::Facture).await.unwrap();
        assert_eq!(presenter.executer(&ctx("A"), id(9).as_str(), TypeDocument::Devis).await.unwrap(), None);
        assert_eq!(traces.0.lock().unwrap().len(), 1, "un devis ne laisse aucune trace");
        pour!(&cat, code, &regime, date, |cas, emis| {
            let attendu = ErreurEmission::Refusee(RefusEmission::AvertissementNonVu("facture".into()));
            assert_eq!(cas.executer(&ctx("A"), &id(1), &facture(p, &regime, date)).await.unwrap_err(), attendu, "{code} : appel direct");
            let autre = cas.executer_avertie(&ctx("A"), &id(2), &facture(p, &regime, date), &traces, id(3).as_str(), &Complements::default()).await;
            assert_eq!(autre.unwrap_err(), attendu, "{code} : montré pour un autre document");
            assert!(emis.0.lock().unwrap().is_empty(), "rien n'est émis");
        });
    }
}

#[tokio::test] // @edge — fixture avant la date d'obligation : rien à montrer, la facture s'émet sans
               // avertissement, état « sans objet » ; pays non choisi : refus nommé, aucun état
async fn edge_avant_l_obligation_et_sans_pays() {
    let cat = catalogue();
    let fixture = cat.codes().into_iter().find(|c| PROFILS_LIVRES.iter().all(|(_, t)| Profil::depuis_texte(t).unwrap().code() != *c)).unwrap();
    let p = cat.profil(fixture).unwrap();
    let premiere = p.ids("P12", "obligation").into_iter().flat_map(|i| p.emplacement("P12", "obligation", Some(i))).filter_map(|v| v.datation().en_vigueur_du).min().unwrap();
    let avant = jour(&format!("{}-{:02}-{:02}", premiere.annee() - 1, premiere.mois(), premiere.jour()));
    let regime = regime_taxe(p, avant);
    let traces = Traces::default();
    let fiscal = Fiscal(Some(ReglageFiscal::new(fixture, &regime, &[]).unwrap()));
    let presenter = PresenterAvertissement { catalogue: &cat, horloge: &Horloge(avant), reglages: &fiscal, avertissements: &traces };
    assert_eq!(presenter.executer(&ctx("A"), id(1).as_str(), TypeDocument::Facture).await.unwrap(), None);
    pour!(&cat, fixture, &regime, avant, |cas, _emis| {
        let doc = cas.executer(&ctx("A"), &id(1), &facture(p, &regime, avant)).await.unwrap();
        assert!(!doc.instantane().contains("avertissement_vu"));
    });
    let d = LireDispositif { catalogue: &cat, horloge: &Horloge(avant), reglages: &fiscal }.executer(&ctx("A")).await.unwrap();
    assert_eq!((d.etat, d.avertissement), (Some(EtatRaccordement::SansObjet), None));
    let sans = Fiscal(None);
    let e = PresenterAvertissement { catalogue: &cat, horloge: &Horloge(avant), reglages: &sans, avertissements: &traces }.executer(&ctx("A"), id(2).as_str(), TypeDocument::Facture).await;
    assert!(matches!(e, Err(ErreurApplication::Validation(_))), "{e:?}");
    let d = LireDispositif { catalogue: &cat, horloge: &Horloge(avant), reglages: &sans }.executer(&ctx("A")).await.unwrap();
    assert_eq!((d.etat, d.avertissement), (None, None));
}

#[tokio::test] // @security — la trace d'un autre compte ne vaut pas ; une trace fabriquée (texte qui n'est
               // pas celui du profil) est refusée par le cœur : le texte vient du service, jamais de l'écran
async fn security_trace_cloisonnee_et_non_fabricable() {
    let cat = catalogue();
    let date = jour("2026-11-19");
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = regime_taxe(p, date);
    let traces = Traces::default();
    let fiscal = Fiscal(Some(ReglageFiscal::new(code, &regime, &[]).unwrap()));
    let sujet = id(5).as_str().to_string();
    PresenterAvertissement { catalogue: &cat, horloge: &Horloge(date), reglages: &fiscal, avertissements: &traces }.executer(&ctx("B"), &sujet, TypeDocument::Facture).await.unwrap();
    pour!(&cat, code, &regime, date, |cas, emis| {
        let e = cas.executer_avertie(&ctx("A"), &id(1), &facture(p, &regime, date), &traces, &sujet, &Complements::default()).await.unwrap_err();
        assert_eq!(e, ErreurEmission::Refusee(RefusEmission::AvertissementNonVu("facture".into())), "la trace de B ne vaut pas pour A");
        traces.presenter("A", &sujet, "Texte écrit par l'écran").await.unwrap();
        let e = cas.executer_avertie(&ctx("A"), &id(1), &facture(p, &regime, date), &traces, &sujet, &Complements::default()).await.unwrap_err();
        assert_eq!(e, ErreurEmission::Refusee(RefusEmission::AvertissementNonVu("facture".into())));
        let fabrique = Complements { avertissement_vu: Some("Texte écrit par l'écran".into()), ..Default::default() };
        let e = cas.executer_avertie(&ctx("A"), &id(1), &facture(p, &regime, date), &Traces::default(), &sujet, &fabrique).await.unwrap_err();
        assert_eq!(e, ErreurEmission::Refusee(RefusEmission::AvertissementNonVu("facture".into())), "le texte passé par l'appelant est remplacé par la trace");
        assert!(emis.0.lock().unwrap().is_empty());
    });
}
