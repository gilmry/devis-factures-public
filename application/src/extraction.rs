//! Story 8.2 — extraire, avec trace, les documents conservés d'un compte fermé (FR-009 ; ADR-017,
//! point 7). Le cas d'usage : le motif est écrit (jamais vide), le compte est **fermé** (un compte
//! ouvert a sa copie, 1.5 ; un compte inconnu, ou déjà effacé entier à l'échéance, n'a rien à
//! extraire), puis **le programme de la copie de 1.5** lit ses documents, et chaque document reçoit
//! son échéance de conservation écrite. La trace s'écrit ensuite, par [`ExtraireDocumentsConserves::tracer`],
//! quand l'archive est faite et **avant** qu'elle ne soit remise à l'exploitant sous son nom.
//! Aucun courriel, rien dans la file : ce cas d'usage n'a aucun port d'envoi.
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use domaine::copie::DonneesCopie;
use domaine::emission::HorlogeCalendaire;
use domaine::extraction::{valider_motif, CompteAExtraire, Extraction, Extractions, MOTIF_PAR_DEFAUT};
use domaine::rendu::RenduDocument;
use domaine::Clock;

use crate::copie::{CopieProduite, CopierDonnees};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const CODE_MOTIF: &str = "motif_refuse";
pub const CODE_DATE_DEMANDE: &str = "date_de_demande_refusee";
pub const CODE_COMPTE_INCONNU: &str = "compte_inconnu";
pub const CODE_COMPTE_OUVERT: &str = "compte_ouvert";
pub const CODE_COMPTE_EFFACE: &str = "compte_efface";

/// L'échéance écrite d'un document de l'archive ; `None` : aucune échéance écrite (durée de
/// conservation « non renseignée » au profil : le document ne s'efface pas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcheanceDuDocument {
    pub document_id: String,
    pub echeance: Option<String>,
}

/// Ce qu'une extraction a lu, avant l'écriture de l'archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractionProduite {
    pub compte: String,
    /// Les documents conservés et leurs fichiers présentables, lus par le programme de 1.5.
    pub copie: CopieProduite,
    pub compte_ferme_le: String,
    pub adresse_de_contact: Option<String>,
    /// Une par document de l'archive, dans l'ordre des documents.
    pub echeances: Vec<EcheanceDuDocument>,
    /// Les documents du compte déjà effacés à leur échéance : absents de l'archive.
    pub documents_effaces: u32,
    pub motif: String,
    pub demande_du: String,
}

pub struct ExtraireDocumentsConserves<'a, E, D, R, C, H, K> {
    pub extractions: &'a E,
    pub copie: CopierDonnees<'a, D, R, C, H, K>,
}

fn refus(code: &'static str, message: impl Into<String>) -> ErreurApplication {
    ErreurApplication::Refusee { code, message: message.into() }
}

impl<E: Extractions, D: DonneesCopie, R: RenduDocument, C: CatalogueProfils, H: HorlogeCalendaire, K: Clock> ExtraireDocumentsConserves<'_, E, D, R, C, H, K> {
    /// `motif` : rien, le défaut « demande du titulaire » ; saisi, il ne peut pas être vide.
    /// `demande_du` : rien, la date du jour (temps universel) ; saisie, une date, pas dans l'avenir.
    pub async fn executer(&self, compte: &str, motif: Option<&str>, demande_du: Option<&str>) -> Result<ExtractionProduite, ErreurApplication> {
        let motif = valider_motif(motif.unwrap_or(MOTIF_PAR_DEFAUT)).map_err(|e| refus(CODE_MOTIF, e))?;
        let maintenant = self.copie.clock.now();
        let aujourd_hui = maintenant.get(..10).and_then(|j| DateCalendaire::analyser(j).ok()).ok_or_else(|| ErreurApplication::Depot(format!("horloge : instant illisible « {maintenant} »")))?;
        let demande_du = match demande_du {
            None => aujourd_hui,
            Some(d) => {
                let d = DateCalendaire::analyser(d.trim()).map_err(|_| refus(CODE_DATE_DEMANDE, "date de la demande illisible : AAAA-MM-JJ attendu"))?;
                if d > aujourd_hui {
                    return Err(refus(CODE_DATE_DEMANDE, "date de la demande dans l'avenir"));
                }
                d
            }
        };
        let ferme = match self.extractions.compte(compte).await? {
            CompteAExtraire::Inconnu => return Err(refus(CODE_COMPTE_INCONNU, "compte inconnu : rien n'est extrait")),
            CompteAExtraire::Ouvert => return Err(refus(CODE_COMPTE_OUVERT, "ce compte n'est pas fermé : son titulaire a la copie de ses données (« Mon compte ») ; rien n'est extrait")),
            CompteAExtraire::Efface { documents } => {
                return Err(refus(CODE_COMPTE_EFFACE, format!("ce compte a été effacé à l'échéance de ses documents ({documents} document(s) au journal des effacements) : il ne reste rien à extraire")))
            }
            CompteAExtraire::Ferme(f) => f,
        };
        let copie = self.copie.executer(&Contexte { compte_id: compte.to_string(), session_id: String::new() }).await?;
        let ecrites = self.extractions.echeances(compte).await?;
        let echeances = copie
            .donnees
            .documents_emis
            .iter()
            .map(|d| EcheanceDuDocument { document_id: d.id.clone(), echeance: ecrites.iter().find(|e| e.document_id == d.id).map(|e| e.echeance.clone()) })
            .collect();
        Ok(ExtractionProduite {
            compte: compte.to_string(),
            copie,
            compte_ferme_le: ferme.ferme_le,
            adresse_de_contact: ferme.adresse_de_contact,
            echeances,
            documents_effaces: ferme.documents_effaces,
            motif,
            demande_du: demande_du.to_string(),
        })
    }

    /// Écrit la trace de l'extraction : le compte, le moment, le motif, la date de la demande, et
    /// **l'empreinte** de l'adresse de remise et de l'archive (le port ne garde rien d'autre).
    pub async fn tracer(&self, produite: &ExtractionProduite, archive: &[u8], maintenant: i64) -> Result<String, ErreurApplication> {
        let documents = u32::try_from(produite.copie.donnees.documents_emis.len()).unwrap_or(u32::MAX);
        let trace = Extraction {
            compte: &produite.compte,
            extrait_le: maintenant,
            motif: &produite.motif,
            demande_du: &produite.demande_du,
            adresse_de_remise: produite.adresse_de_contact.as_deref(),
            documents,
            archive,
        };
        Ok(self.extractions.tracer(&trace).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coeur::profil::Profil;
    use domaine::copie::{DocumentCopie, DonneesDuCompte, SommeLue};
    use domaine::emission::DateEmission;
    use domaine::extraction::{CompteFerme, EcheanceEcrite};
    use domaine::rendu::{DocumentARemettre, ErreurRendu};
    use domaine::RepoError;
    use std::cell::RefCell;

    /// Exécuteur minimal (bibliothèque standard seule, contrôle H1) : le faux monde ne suspend jamais.
    fn bloquer<F: std::future::Future>(f: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        let mut cx = Context::from_waker(Waker::noop());
        let mut f = std::pin::pin!(f);
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    const FERME: &str = "11111111-1111-4111-8111-111111111111";
    const OUVERT: &str = "22222222-2222-4222-8222-222222222222";
    const EFFACE: &str = "33333333-3333-4333-8333-333333333333";
    const SANS_ADRESSE: &str = "44444444-4444-4444-8444-444444444444";

    /// Un document en attente de certification : aucun rendu n'est tenté (pas de fichier, motif).
    fn document(id: &str) -> DocumentCopie<SommeLue> {
        DocumentCopie {
            id: id.into(),
            type_document: "facture".into(),
            etat_emission: "en_attente_de_certification".into(),
            etat_suivi: None,
            origine_id: None,
            reference: None,
            emis_le: "2020-01-31".into(),
            document_origine: None,
            client: None,
            fuseau: "Etc/UTC".into(),
            base_des_fuseaux: "essai".into(),
            profil_code: "AA".into(),
            profil_revision: 1,
            profil_empreinte: "0".repeat(64),
            coeur_version: "0".into(),
            coeur_empreinte: "1".repeat(64),
            conservation_mois: Some(12),
            instantane: "{}".into(),
            empreinte_contenu: "2".repeat(64),
            paiements: vec![],
            remises: vec![],
            reponse: None,
            logo: None,
        }
    }

    #[derive(Default)]
    struct Monde {
        lus: RefCell<Vec<String>>,
        traces: RefCell<Vec<(String, i64, String, String, Option<String>, u32, usize)>>,
    }
    impl DonneesCopie for Monde {
        async fn lire(&self, compte: &str) -> Result<DonneesDuCompte<SommeLue>, RepoError> {
            self.lus.borrow_mut().push(compte.to_string());
            Ok(DonneesDuCompte { documents_emis: vec![document("d-1"), document("d-2")], ..Default::default() })
        }
    }
    impl Extractions for Monde {
        async fn compte(&self, compte: &str) -> Result<CompteAExtraire, RepoError> {
            let ferme = |adresse: Option<&str>| CompteAExtraire::Ferme(CompteFerme { ferme_le: "2026-11-01T08:00:00Z".into(), adresse_de_contact: adresse.map(str::to_string), documents_effaces: 3 });
            Ok(match compte {
                FERME => ferme(Some("awa@exemple.invalid")),
                SANS_ADRESSE => ferme(None),
                OUVERT => CompteAExtraire::Ouvert,
                EFFACE => CompteAExtraire::Efface { documents: 2 },
                _ => CompteAExtraire::Inconnu,
            })
        }
        async fn echeances(&self, _: &str) -> Result<Vec<EcheanceEcrite>, RepoError> {
            // Une échéance pour d-1, aucune pour d-2, et une pour un document qui n'est plus là.
            Ok(vec![EcheanceEcrite { document_id: "d-1".into(), echeance: "2031-01-31".into() }, EcheanceEcrite { document_id: "d-parti".into(), echeance: "2021-01-31".into() }])
        }
        async fn tracer(&self, e: &Extraction<'_>) -> Result<String, RepoError> {
            self.traces.borrow_mut().push((e.compte.into(), e.extrait_le, e.motif.into(), e.demande_du.into(), e.adresse_de_remise.map(str::to_string), e.documents, e.archive.len()));
            Ok(format!("trace-{}", self.traces.borrow().len()))
        }
    }
    struct SansRendu;
    impl RenduDocument for SansRendu {
        async fn rendre(&self, _: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
            Err(ErreurRendu("aucun rendu dans cet essai".into()))
        }
    }
    struct SansProfil;
    impl CatalogueProfils for SansProfil {
        fn codes(&self) -> Vec<&str> {
            vec![]
        }
        fn profil(&self, _: &str) -> Option<&Profil> {
            None
        }
    }
    struct SansHorloge;
    impl HorlogeCalendaire for SansHorloge {
        fn date_d_emission(&self, _: &Profil) -> Result<DateEmission, String> {
            Err("aucun profil dans cet essai".into())
        }
    }
    struct Midi;
    impl Clock for Midi {
        fn now(&self) -> String {
            "2026-11-23T12:00:00Z".into()
        }
    }

    fn extraire(m: &Monde, compte: &str, motif: Option<&str>, demande_du: Option<&str>) -> Result<ExtractionProduite, ErreurApplication> {
        let cas = ExtraireDocumentsConserves { extractions: m, copie: CopierDonnees { donnees: m, rendu: &SansRendu, catalogue: &SansProfil, horloge: &SansHorloge, clock: &Midi, octets_max: 1024 } };
        bloquer(cas.executer(compte, motif, demande_du))
    }
    fn code(r: Result<ExtractionProduite, ErreurApplication>) -> &'static str {
        match r {
            Err(ErreurApplication::Refusee { code, .. }) => code,
            autre => panic!("refus attendu, reçu {autre:?}"),
        }
    }

    #[test] // @happy — compte fermé : ses documents lus par le programme de la copie, une échéance par document, l'adresse de contact, le motif et la date par défaut ; puis la trace
    fn happy_extraction_et_trace() {
        let m = Monde::default();
        let p = extraire(&m, FERME, None, None).unwrap();
        assert_eq!(m.lus.borrow().as_slice(), [FERME]);
        assert_eq!(p.copie.donnees.documents_emis.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["d-1", "d-2"]);
        assert_eq!((p.compte_ferme_le.as_str(), p.adresse_de_contact.as_deref(), p.documents_effaces), ("2026-11-01T08:00:00Z", Some("awa@exemple.invalid"), 3));
        assert_eq!((p.motif.as_str(), p.demande_du.as_str()), (MOTIF_PAR_DEFAUT, "2026-11-23"));
        let cas = ExtraireDocumentsConserves { extractions: &m, copie: CopierDonnees { donnees: &m, rendu: &SansRendu, catalogue: &SansProfil, horloge: &SansHorloge, clock: &Midi, octets_max: 1024 } };
        assert_eq!(bloquer(cas.tracer(&p, b"archive", 1_800_000_000)), Ok("trace-1".to_string()));
        assert_eq!(m.traces.borrow().as_slice(), [(FERME.to_string(), 1_800_000_000, MOTIF_PAR_DEFAUT.to_string(), "2026-11-23".to_string(), Some("awa@exemple.invalid".to_string()), 2, 7)]);
    }

    #[test] // @negative — compte ouvert, compte inconnu, motif vide, date illisible : refus nommés, et rien n'est lu ni tracé
    fn negative_refus_sans_lecture() {
        let m = Monde::default();
        assert_eq!(code(extraire(&m, OUVERT, None, None)), CODE_COMPTE_OUVERT);
        assert_eq!(code(extraire(&m, "55555555-5555-4555-8555-555555555555", None, None)), CODE_COMPTE_INCONNU);
        assert_eq!(code(extraire(&m, "pas-un-identifiant", None, None)), CODE_COMPTE_INCONNU);
        assert_eq!(code(extraire(&m, FERME, Some(""), None)), CODE_MOTIF);
        assert_eq!(code(extraire(&m, FERME, Some("   "), None)), CODE_MOTIF);
        assert_eq!(code(extraire(&m, FERME, None, Some("hier"))), CODE_DATE_DEMANDE);
        assert_eq!(code(extraire(&m, FERME, None, Some("23/11/2026"))), CODE_DATE_DEMANDE);
        assert!(m.lus.borrow().is_empty() && m.traces.borrow().is_empty());
    }

    #[test] // @edge — document sans échéance écrite (dit, jamais inventé) ; échéance d'un document parti (ignorée) ; compte effacé entier à l'échéance : refus distinct de « inconnu » ; compte sans adresse de contact ; date de demande donnée, du jour, de l'avenir
    fn edge_echeances_compte_efface_et_dates() {
        let m = Monde::default();
        let p = extraire(&m, FERME, Some("  décision écrite, dossier 12 "), Some("2026-11-20")).unwrap();
        assert_eq!(p.echeances, vec![EcheanceDuDocument { document_id: "d-1".into(), echeance: Some("2031-01-31".into()) }, EcheanceDuDocument { document_id: "d-2".into(), echeance: None }]);
        assert_eq!((p.motif.as_str(), p.demande_du.as_str()), ("décision écrite, dossier 12", "2026-11-20"));
        match extraire(&m, EFFACE, None, None) {
            Err(ErreurApplication::Refusee { code, message }) => assert!(code == CODE_COMPTE_EFFACE && message.contains("2 document(s) au journal des effacements"), "{message}"),
            autre => panic!("{autre:?}"),
        }
        assert_eq!(extraire(&m, SANS_ADRESSE, None, None).unwrap().adresse_de_contact, None);
        assert!(extraire(&m, FERME, None, Some("2026-11-23")).is_ok());
        assert_eq!(code(extraire(&m, FERME, None, Some("2026-11-24"))), CODE_DATE_DEMANDE);
    }

    #[test] // @security — on ne lit que le compte désigné ; les refus ne disent rien du compte (ni adresse, ni date de fermeture) ; aucun fichier fabriqué pour un document non émis
    fn security_un_seul_compte_et_refus_muets() {
        let m = Monde::default();
        let p = extraire(&m, FERME, None, None).unwrap();
        assert_eq!(m.lus.borrow().as_slice(), [FERME], "une lecture, du compte désigné");
        assert!(p.copie.fichiers.iter().all(|f| f.octets.is_none() && f.motif_absence.is_some()));
        for (compte, motif) in [(OUVERT, None), (EFFACE, None), ("inconnu", None), (FERME, Some(""))] {
            match extraire(&m, compte, motif, None) {
                Err(ErreurApplication::Refusee { message, .. }) => assert!(!message.contains('@') && !message.contains("2026-11-01") && !message.contains(compte) || compte == "inconnu" && !message.contains('@'), "{message}"),
                autre => panic!("{autre:?}"),
            }
        }
        assert!(m.traces.borrow().is_empty(), "lire n'écrit aucune trace : elle s'écrit quand l'archive est faite");
    }
}
