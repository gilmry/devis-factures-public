//! Story 6.9 — la facture d'acompte, du côté de l'application (FR-057).
//!
//! - [`DemanderAcompte`] : créer un brouillon de facture d'acompte, depuis un devis accepté ou sans
//!   devis. **Refusé si le profil du compte n'offre pas ce type** (P7, `types_offerts`, à la date du
//!   jour) : dès la création, pas seulement à l'émission (que le cœur refuserait de toute façon).
//! - [`LireLiens`] : le type d'une facture, les autres factures du même devis, et l'avertissement
//!   d'une facture finale dont le devis a des acomptes émis — **rien n'est déduit par calcul**.
//! - [`AcompteOffert`] : ce que l'écran demande pour proposer, ou non, le type.
//!
//! Ce que le profil dit se lit par [`ReglesAcompte`] ; sa mise en œuvre réelle est
//! [`ReglesDuProfil`] (le cœur lit P7). Aucune valeur de pays ici.
use coeur::commun::DateCalendaire;
use coeur::emission::{types_offerts, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil, Resolution};
use domaine::acompte::{acompte_demandable, avertissement_acomptes, DemandeAcompte, FacturesAcompte, LiensDeLaFacture, MESSAGE_ACOMPTE_NON_OFFERT};
use domaine::ecriture::IdentifiantDeCreation;
use domaine::emission::HorlogeCalendaire;
use domaine::reglage::DepotReglages;

use crate::ecriture::MESSAGE_IDENTIFIANT;
use crate::factures::MESSAGE_IDENTIFIANT_PRIS;
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Code stable du refus « type non offert par le pays de l'entreprise » (422).
pub const CODE_ACOMPTE_NON_OFFERT: &str = "acompte_non_offert";
/// Code stable du refus « ce devis ne permet pas d'acompte » (422).
pub const CODE_ACOMPTE_REFUSE: &str = "acompte_refuse";

/// Ce que le profil du compte dit de la facture d'acompte, à la date du jour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RegleAcompte {
    /// Le profil offre le type « facture d'acompte » (P7, `types_offerts`).
    pub offert: bool,
    /// Le profil dit comment la facture finale reprend les acomptes (P7, mention propre renseignée).
    pub reprise_dite: bool,
}

/// Le profil offre-t-il la facture d'acompte à cette date ?
pub fn acompte_offert(profil: &Profil, date: DateCalendaire) -> bool {
    types_offerts(profil, date).iter().any(|t| t == TypeDocument::FactureAcompte.cle())
}

/// Le profil renseigne-t-il, à cette date, ce qui est propre à la facture d'acompte (ses mentions,
/// la reprise des acomptes sur la facture finale) ? « Non renseigné » (G7) : non.
pub fn reprise_dite(profil: &Profil, date: DateCalendaire) -> bool {
    matches!(profil.resoudre("P7", "mentions", Some(TypeDocument::FactureAcompte.cle()), date), Resolution::Renseignee(_))
}

/// La règle d'acompte du compte ; `None` : le pays de l'entreprise n'est pas choisi.
pub trait ReglesAcompte {
    async fn du_compte(&self, ctx: &Contexte) -> Result<Option<RegleAcompte>, ErreurApplication>;
}

/// La règle lue au profil du pays de l'entreprise, à la date du jour dans son fuseau.
pub struct ReglesDuProfil<'a, C, H, R> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub reglages: &'a R,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, R: DepotReglages> ReglesAcompte for ReglesDuProfil<'_, C, H, R> {
    async fn du_compte(&self, ctx: &Contexte) -> Result<Option<RegleAcompte>, ErreurApplication> {
        let Some(fiscal) = self.reglages.lire(&ctx.compte_id).await?.and_then(|r| r.donnee) else { return Ok(None) };
        let profil = self.catalogue.profil(fiscal.pays()).ok_or_else(|| ErreurApplication::Depot("profil du compte absent du catalogue".into()))?;
        let date = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?.date;
        Ok(Some(RegleAcompte { offert: acompte_offert(profil, date), reprise_dite: reprise_dite(profil, date) }))
    }
}

/// Le type est-il proposé à ce compte ? Pays non choisi : non.
pub struct AcompteOffert<'a, G> {
    pub regles: &'a G,
}

impl<G: ReglesAcompte> AcompteOffert<'_, G> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<bool, ErreurApplication> {
        Ok(self.regles.du_compte(ctx).await?.is_some_and(|r| r.offert))
    }
}

/// Créer un brouillon de facture d'acompte sous l'identifiant tiré par l'écran, depuis le devis
/// `devis` (accepté) ou sans devis. Rend l'identifiant de la facture. Rejouée, elle ne crée rien de
/// plus ; le devis d'un autre compte répond comme un devis absent.
pub struct DemanderAcompte<'a, A, G> {
    pub acomptes: &'a A,
    pub regles: &'a G,
}

impl<A: FacturesAcompte, G: ReglesAcompte> DemanderAcompte<'_, A, G> {
    pub async fn executer(&self, ctx: &Contexte, facture: &str, devis: Option<&str>) -> Result<String, ErreurApplication> {
        let facture = IdentifiantDeCreation::analyser(facture).ok_or_else(|| ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]))?;
        let devis = match devis {
            None => None,
            // Un identifiant de devis illisible désigne un devis qui n'existe pas.
            Some(d) => Some(IdentifiantDeCreation::analyser(d).ok_or(ErreurApplication::Introuvable)?),
        };
        // Le type n'est offert que par le profil : pays non choisi, ou type non offert, rien n'est écrit.
        if !self.regles.du_compte(ctx).await?.is_some_and(|r| r.offert) {
            return Err(ErreurApplication::Refusee { code: CODE_ACOMPTE_NON_OFFERT, message: MESSAGE_ACOMPTE_NON_OFFERT.into() });
        }
        match self.acomptes.creer(&ctx.compte_id, facture.as_str(), devis.as_ref().map(IdentifiantDeCreation::as_str)).await? {
            DemandeAcompte::Creee | DemandeAcompte::DejaCreee => Ok(facture.as_str().to_string()),
            DemandeAcompte::Refusee(etat) => Err(ErreurApplication::Refusee { code: CODE_ACOMPTE_REFUSE, message: acompte_demandable(etat).err().unwrap_or(domaine::acompte::MESSAGE_ACOMPTE_NON_ACCEPTE).into() }),
            DemandeAcompte::IdentifiantPris => Err(ErreurApplication::Conflit(MESSAGE_IDENTIFIANT_PRIS.into())),
            DemandeAcompte::Absent => Err(ErreurApplication::Introuvable),
        }
    }
}

/// Le type d'une facture, ses liens, et l'avertissement à montrer (facture finale après des acomptes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiensLus {
    pub liens: LiensDeLaFacture,
    /// Calculé par le service depuis les liens gardés ; jamais repris de l'écran, jamais gardé.
    pub avertissement: Option<String>,
}

pub struct LireLiens<'a, A, G> {
    pub acomptes: &'a A,
    pub regles: &'a G,
}

impl<A: FacturesAcompte, G: ReglesAcompte> LireLiens<'_, A, G> {
    pub async fn executer(&self, ctx: &Contexte, facture: &str) -> Result<LiensLus, ErreurApplication> {
        let Some(id) = IdentifiantDeCreation::analyser(facture) else { return Err(ErreurApplication::Introuvable) };
        let liens = self.acomptes.liens(&ctx.compte_id, id.as_str()).await?.ok_or(ErreurApplication::Introuvable)?;
        // La règle du profil n'est lue que s'il y a de quoi prévenir.
        let avertissement = if liens.est_acompte() || liens.acomptes_emis().is_empty() {
            None
        } else {
            let dite = self.regles.du_compte(ctx).await?.is_some_and(|r| r.reprise_dite);
            avertissement_acomptes(&liens, dite)
        };
        Ok(LiensLus { liens, avertissement })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domaine::acompte::{FactureDuDevis, MESSAGE_ACOMPTE_DEJA_CONVERTI, MESSAGE_ACOMPTE_NON_ACCEPTE, TYPE_ACOMPTE, TYPE_FACTURE};
    use domaine::envoi::EtatDuDevis;
    use domaine::factures::EtatDeLaFacture;
    use domaine::RepoError;
    use std::cell::RefCell;

    const F: &str = "0190f3a2-7b1c-7d4e-8f00-0123456789fa";
    const D: &str = "0190f3a2-7b1c-7d4e-8f00-0123456789ac";

    /// Exécuteur minimal (bibliothèque standard seule, contrôle H1) : le faux monde ne suspend jamais.
    fn bloquer<Fut: std::future::Future>(f: Fut) -> Fut::Output {
        use std::task::{Context, Poll, Waker};
        let mut cx = Context::from_waker(Waker::noop());
        let mut f = std::pin::pin!(f);
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    fn ctx() -> Contexte {
        Contexte { compte_id: "c".into(), session_id: "s".into() }
    }

    struct Regles(Option<RegleAcompte>);
    impl ReglesAcompte for Regles {
        async fn du_compte(&self, _: &Contexte) -> Result<Option<RegleAcompte>, ErreurApplication> {
            Ok(self.0)
        }
    }
    const OFFERT: Regles = Regles(Some(RegleAcompte { offert: true, reprise_dite: false }));

    /// Un faux dépôt : ce qu'il répond à `creer`, les liens qu'il rend, et les appels reçus.
    struct Faux {
        issue: DemandeAcompte,
        liens: Option<LiensDeLaFacture>,
        appels: RefCell<Vec<(String, String, Option<String>)>>,
    }
    impl Faux {
        fn new(issue: DemandeAcompte) -> Self {
            Faux { issue, liens: None, appels: RefCell::default() }
        }
    }
    impl FacturesAcompte for Faux {
        async fn creer(&self, compte: &str, facture: &str, devis: Option<&str>) -> Result<DemandeAcompte, RepoError> {
            self.appels.borrow_mut().push((compte.into(), facture.into(), devis.map(str::to_string)));
            Ok(self.issue.clone())
        }
        async fn liens(&self, _: &str, _: &str) -> Result<Option<LiensDeLaFacture>, RepoError> {
            Ok(self.liens.clone())
        }
        async fn types(&self, _: &str) -> Result<Vec<(String, String)>, RepoError> {
            Ok(vec![])
        }
    }

    fn code(r: Result<String, ErreurApplication>) -> (&'static str, String) {
        match r {
            Err(ErreurApplication::Refusee { code, message }) => (code, message),
            autre => panic!("refus attendu : {autre:?}"),
        }
    }

    #[test] // @happy — type offert : un acompte depuis un devis accepté, un autre sans devis ; le dépôt reçoit le compte de la session, l'identifiant et le devis ; rejouée : même identifiant
    fn happy_demande_depuis_un_devis_et_sans_devis() {
        let faux = Faux::new(DemandeAcompte::Creee);
        let cas = DemanderAcompte { acomptes: &faux, regles: &OFFERT };
        assert_eq!(bloquer(cas.executer(&ctx(), F, Some(D))).unwrap(), F);
        assert_eq!(bloquer(cas.executer(&ctx(), F, None)).unwrap(), F);
        assert_eq!(*faux.appels.borrow(), vec![("c".to_string(), F.to_string(), Some(D.to_string())), ("c".to_string(), F.to_string(), None)]);
        let rejouee = Faux::new(DemandeAcompte::DejaCreee);
        assert_eq!(bloquer(DemanderAcompte { acomptes: &rejouee, regles: &OFFERT }.executer(&ctx(), F, Some(D))).unwrap(), F);
        assert!(bloquer(AcompteOffert { regles: &OFFERT }.executer(&ctx())).unwrap());
    }

    #[test] // @negative — type non offert par le profil, ou pays non choisi : refus nommé, le dépôt n'est pas appelé ; devis non accepté, déjà transformé : refus nommés ; devis absent : introuvable
    fn negative_non_offert_et_devis_non_accepte() {
        for regles in [Regles(Some(RegleAcompte { offert: false, reprise_dite: true })), Regles(None)] {
            let faux = Faux::new(DemandeAcompte::Creee);
            let (c, m) = code(bloquer(DemanderAcompte { acomptes: &faux, regles: &regles }.executer(&ctx(), F, Some(D))));
            assert_eq!((c, m.as_str()), (CODE_ACOMPTE_NON_OFFERT, MESSAGE_ACOMPTE_NON_OFFERT));
            assert!(faux.appels.borrow().is_empty(), "rien n'est écrit");
            assert!(!bloquer(AcompteOffert { regles: &regles }.executer(&ctx())).unwrap());
        }
        for (etat, message) in [(EtatDuDevis::Envoye, MESSAGE_ACOMPTE_NON_ACCEPTE), (EtatDuDevis::Brouillon, MESSAGE_ACOMPTE_NON_ACCEPTE), (EtatDuDevis::Converti, MESSAGE_ACOMPTE_DEJA_CONVERTI)] {
            let faux = Faux::new(DemandeAcompte::Refusee(etat));
            let (c, m) = code(bloquer(DemanderAcompte { acomptes: &faux, regles: &OFFERT }.executer(&ctx(), F, Some(D))));
            assert_eq!((c, m.as_str()), (CODE_ACOMPTE_REFUSE, message), "{etat:?}");
        }
        let absent = Faux::new(DemandeAcompte::Absent);
        assert!(matches!(bloquer(DemanderAcompte { acomptes: &absent, regles: &OFFERT }.executer(&ctx(), F, Some(D))), Err(ErreurApplication::Introuvable)));
    }

    #[test] // @edge — identifiant de facture mal formé : validation ; devis illisible : introuvable ; identifiant pris : conflit ; facture finale après deux acomptes émis et un brouillon : prévenue, deux comptés ; sans acompte émis : rien, la règle du profil n'est pas même lue
    fn edge_identifiants_conflit_et_finale_apres_acomptes() {
        let faux = Faux::new(DemandeAcompte::IdentifiantPris);
        let cas = DemanderAcompte { acomptes: &faux, regles: &OFFERT };
        assert!(matches!(bloquer(cas.executer(&ctx(), "pas-un-uuid", None)), Err(ErreurApplication::Validation(_))));
        assert!(matches!(bloquer(cas.executer(&ctx(), F, Some("pas-un-uuid"))), Err(ErreurApplication::Introuvable)));
        assert!(faux.appels.borrow().is_empty());
        assert!(matches!(bloquer(cas.executer(&ctx(), F, None)), Err(ErreurApplication::Conflit(_))));

        let a = |id: &str, etat, r: Option<&str>| FactureDuDevis { facture_id: id.into(), etat, reference: r.map(str::to_string) };
        let mut faux = Faux::new(DemandeAcompte::Creee);
        faux.liens = Some(LiensDeLaFacture {
            type_document: TYPE_FACTURE.into(),
            devis: Some(D.into()),
            acomptes: vec![a("1", EtatDeLaFacture::Emise, Some("FA-1")), a("2", EtatDeLaFacture::Brouillon, None), a("3", EtatDeLaFacture::Envoyee, Some("FA-2"))],
            finale: None,
        });
        let lus = bloquer(LireLiens { acomptes: &faux, regles: &OFFERT }.executer(&ctx(), F)).unwrap();
        assert_eq!(lus.liens.acomptes.len(), 3);
        assert!(lus.avertissement.as_deref().is_some_and(|t| t.contains("2 factures d'acompte émises (FA-1, FA-2)") && t.contains("Rien n'est déduit")), "{:?}", lus.avertissement);
        faux.liens.as_mut().unwrap().acomptes.retain(|x| x.etat == EtatDeLaFacture::Brouillon);
        struct Interdite;
        impl ReglesAcompte for Interdite {
            async fn du_compte(&self, _: &Contexte) -> Result<Option<RegleAcompte>, ErreurApplication> {
                panic!("la règle du profil n'a pas à être lue quand il n'y a rien à prévenir")
            }
        }
        assert_eq!(bloquer(LireLiens { acomptes: &faux, regles: &Interdite }.executer(&ctx(), F)).unwrap().avertissement, None);
    }

    #[test] // @security — la facture d'un autre compte (le dépôt ne la rend pas) : introuvable, comme une absente ; identifiant illisible : introuvable ; une facture d'acompte n'est jamais invitée à déduire ; un profil qui dirait la règle ne fait toujours rien déduire
    fn security_autre_compte_et_aucune_deduction() {
        let faux = Faux::new(DemandeAcompte::Creee);
        assert!(matches!(bloquer(LireLiens { acomptes: &faux, regles: &OFFERT }.executer(&ctx(), F)), Err(ErreurApplication::Introuvable)));
        assert!(matches!(bloquer(LireLiens { acomptes: &faux, regles: &OFFERT }.executer(&ctx(), "../x")), Err(ErreurApplication::Introuvable)));
        let emis = FactureDuDevis { facture_id: "1".into(), etat: EtatDeLaFacture::Emise, reference: Some("FA-1".into()) };
        let mut faux = Faux::new(DemandeAcompte::Creee);
        faux.liens = Some(LiensDeLaFacture { type_document: TYPE_ACOMPTE.into(), devis: Some(D.into()), acomptes: vec![emis.clone()], finale: None });
        assert_eq!(bloquer(LireLiens { acomptes: &faux, regles: &OFFERT }.executer(&ctx(), F)).unwrap().avertissement, None);
        faux.liens.as_mut().unwrap().type_document = TYPE_FACTURE.into();
        let dite = Regles(Some(RegleAcompte { offert: true, reprise_dite: true }));
        let t = bloquer(LireLiens { acomptes: &faux, regles: &dite }.executer(&ctx(), F)).unwrap().avertissement.unwrap();
        assert!(t.contains("Rien n'est déduit par calcul") && t.contains("ne sait pas encore appliquer"), "{t}");
    }
}
