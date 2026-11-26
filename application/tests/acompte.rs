//! Story 6.9 — la facture d'acompte, côté application, **sur le profil livré et sur la fixture en
//! essai, sans une ligne changée** : aucun pays, aucun type offert n'est écrit ici (FIS1). Ce que
//! chaque profil dit (P7 `types_offerts`, la mention propre à l'acompte) est lu du profil, et le
//! service est comparé à lui : la demande passe là où le type est offert, est refusée ailleurs.
//! La preuve sur la base réelle : `adaptateurs/tests/acompte.rs`.
use std::sync::Mutex;

use application::acompte::{acompte_offert, reprise_dite, AcompteOffert, DemanderAcompte, LireLiens, RegleAcompte, ReglesAcompte, ReglesDuProfil, CODE_ACOMPTE_NON_OFFERT};
use application::identite::Contexte;
use application::reglage::profil_offert;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::{avertissement_d_emission, mentions_du_document, types_offerts, DateEmission, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::acompte::{DemandeAcompte, FactureDuDevis, FacturesAcompte, LiensDeLaFacture, MESSAGE_ACOMPTE_NON_OFFERT, TYPE_FACTURE};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::emission::HorlogeCalendaire;
use domaine::factures::EtatDeLaFacture;
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));
const F: &str = "0190f3a2-7b1c-7d4e-8f00-0123456789fa";

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-23").unwrap()
}

fn ctx() -> Contexte {
    Contexte { compte_id: "c".into(), session_id: "s".into() }
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: date(), fuseau: p.fuseau(date()).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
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

/// Le réglage d'une entreprise du pays de ce profil, sous son premier régime offert.
fn entreprise_de(p: &Profil) -> Fiscal {
    let regime = profil_offert(p, date()).regimes.remove(0).id;
    Fiscal(Some(ReglageFiscal::new(p.code(), &regime, &[]).unwrap()))
}

/// Un faux dépôt : il crée toujours, et compte ses appels ; les liens qu'on lui donne.
#[derive(Default)]
struct Depot {
    appels: Mutex<u32>,
    liens: Option<LiensDeLaFacture>,
}
impl FacturesAcompte for Depot {
    async fn creer(&self, _: &str, _: &str, _: Option<&str>) -> Result<DemandeAcompte, RepoError> {
        *self.appels.lock().unwrap() += 1;
        Ok(DemandeAcompte::Creee)
    }
    async fn liens(&self, _: &str, _: &str) -> Result<Option<LiensDeLaFacture>, RepoError> {
        Ok(self.liens.clone())
    }
    async fn types(&self, _: &str) -> Result<Vec<(String, String)>, RepoError> {
        Ok(vec![])
    }
}

/// Les profils d'essai, partagés selon qu'ils offrent ou non la facture d'acompte.
fn profils(cat: &CatalogueEmbarque) -> (Vec<&Profil>, Vec<&Profil>) {
    cat.codes().into_iter().map(|c| cat.profil(c).unwrap()).partition(|p| types_offerts(p, date()).iter().any(|t| t == TypeDocument::FactureAcompte.cle()))
}

#[tokio::test] // @happy — sur chaque profil qui offre le type : proposé à l'écran, la demande passe (le dépôt est appelé) ; l'avertissement de non-certification du type est celui du profil, comme pour une facture
async fn happy_profil_qui_offre_le_type() {
    let cat = catalogue();
    let (offrent, _) = profils(&cat);
    assert!(!offrent.is_empty(), "aucun profil d'essai n'offre la facture d'acompte : cet essai ne prouverait rien");
    for p in offrent {
        let (reglages, depot) = (entreprise_de(p), Depot::default());
        let regles = ReglesDuProfil { catalogue: &cat, horloge: &Horloge, reglages: &reglages };
        assert!(acompte_offert(p, date()), "{}", p.code());
        assert!(AcompteOffert { regles: &regles }.executer(&ctx()).await.unwrap());
        assert_eq!(DemanderAcompte { acomptes: &depot, regles: &regles }.executer(&ctx(), F, None).await.unwrap(), F);
        assert_eq!(*depot.appels.lock().unwrap(), 1);
        let (de_l_acompte, de_la_facture) = (avertissement_d_emission(p, TypeDocument::FactureAcompte, date()).unwrap(), avertissement_d_emission(p, TypeDocument::Facture, date()).unwrap());
        assert_eq!(de_l_acompte.map(|a| a.texte), de_la_facture.map(|a| a.texte), "{} : l'acompte s'émet sous le même avertissement que la facture", p.code());
    }
}

#[tokio::test] // @negative — sur chaque profil qui n'offre pas le type (la fixture en essai) : proposé nulle part, la demande est refusée, nommée, et le dépôt n'est jamais appelé ; de même sans pays choisi
async fn negative_profil_qui_n_offre_pas_le_type() {
    let cat = catalogue();
    let (_, n_offrent_pas) = profils(&cat);
    assert!(!n_offrent_pas.is_empty(), "aucun profil d'essai sans facture d'acompte : cet essai ne prouverait rien");
    let sans_pays = Fiscal(None);
    for reglages in n_offrent_pas.iter().map(|p| entreprise_de(p)).chain([sans_pays]) {
        let depot = Depot::default();
        let regles = ReglesDuProfil { catalogue: &cat, horloge: &Horloge, reglages: &reglages };
        assert!(!AcompteOffert { regles: &regles }.executer(&ctx()).await.unwrap());
        match (DemanderAcompte { acomptes: &depot, regles: &regles }).executer(&ctx(), F, None).await {
            Err(ErreurApplication::Refusee { code, message }) => assert_eq!((code, message.as_str()), (CODE_ACOMPTE_NON_OFFERT, MESSAGE_ACOMPTE_NON_OFFERT)),
            autre => panic!("{autre:?}"),
        }
        assert_eq!(*depot.appels.lock().unwrap(), 0, "rien n'est écrit");
    }
}

#[tokio::test] // @edge — la règle lue du profil : « reprise dite » suit exactement la mention propre à l'acompte (renseignée ou non) ; tant qu'elle ne l'est pas, la facture finale d'un devis à acomptes émis est prévenue qu'elle n'est pas renseignée
async fn edge_reprise_dite_par_le_profil_ou_non() {
    let cat = catalogue();
    let emis = FactureDuDevis { facture_id: "a".into(), etat: EtatDeLaFacture::Emise, reference: Some("R-1".into()) };
    let liens = LiensDeLaFacture { type_document: TYPE_FACTURE.into(), devis: Some("d".into()), acomptes: vec![emis], finale: None };
    for p in cat.codes().into_iter().map(|c| cat.profil(c).unwrap()) {
        let renseignee = matches!(p.resoudre("P7", "mentions", Some(TypeDocument::FactureAcompte.cle()), date()), Resolution::Renseignee(_));
        assert_eq!(reprise_dite(p, date()), renseignee, "{}", p.code());
        let reglages = entreprise_de(p);
        let regles = ReglesDuProfil { catalogue: &cat, horloge: &Horloge, reglages: &reglages };
        assert_eq!(regles.du_compte(&ctx()).await.unwrap(), Some(RegleAcompte { offert: acompte_offert(p, date()), reprise_dite: renseignee }));
        let depot = Depot { liens: Some(liens.clone()), ..Default::default() };
        let t = LireLiens { acomptes: &depot, regles: &regles }.executer(&ctx(), F).await.unwrap().avertissement.expect("prévenue");
        assert!(t.contains("Rien n'est déduit par calcul") && t.contains("R-1"), "{t}");
        assert_eq!(t.contains("n'est pas renseignée"), !renseignee, "{} : {t}", p.code());
    }
}

#[tokio::test] // @security — une mention non renseignée (G7) n'atteint jamais un document : sur chaque profil, aucune mention imprimée sur une facture d'acompte ne vient d'une valeur non renseignée ; un profil absent du catalogue n'offre rien (erreur du service, rien n'est écrit)
async fn security_mention_non_renseignee_jamais_imprimee() {
    let cat = catalogue();
    for p in cat.codes().into_iter().map(|c| cat.profil(c).unwrap()) {
        for regime in profil_offert(p, date()).regimes {
            for m in mentions_du_document(p, TypeDocument::FactureAcompte, &regime.id, date()) {
                let id = m.provenance.as_deref().and_then(|x| x.rsplit(' ').next()).unwrap_or_default().to_string();
                assert!(matches!(p.resoudre("P7", "mentions", Some(&id), date()), Resolution::Renseignee(_)), "{} {id} : mention non renseignée imprimée", p.code());
            }
        }
    }
    let inconnu = Fiscal(Some(ReglageFiscal::new("ZZ", "regime", &[]).unwrap()));
    let depot = Depot::default();
    let regles = ReglesDuProfil { catalogue: &cat, horloge: &Horloge, reglages: &inconnu };
    assert!(matches!(DemanderAcompte { acomptes: &depot, regles: &regles }.executer(&ctx(), F, None).await, Err(ErreurApplication::Depot(_))));
    assert_eq!(*depot.appels.lock().unwrap(), 0);
}
