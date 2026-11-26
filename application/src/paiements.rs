//! Story 6.6 — noter un paiement reçu, le contre-passer, lire les paiements d'une facture (FR-055,
//! part « paiement » ; NF-11).
//!
//! Les moyens viennent du profil qui a scellé la facture (son code, dans l'instantané), lu par le
//! cœur à la date du jour (P10) ; la somme se lit aux décimales de la monnaie de la facture (G1) ; la
//! date du jour est celle du fuseau du profil (P14). Le service écrit seul : identifiant, date de la
//! contre-passation, somme opposée. Rien n'est repris d'un calcul de l'écran.
use coeur::paiement::{droits_sur_encaissement, PaiementPourDroit};
use domaine::paiements::droits_deja_nes;
use coeur::paiement::{moyens_de_paiement, MoyenDePaiement};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::emission::HorlogeCalendaire;
use domaine::paiements::{
    contre_passation, trop_percu, valider, DepotPaiements, FactureAEncaisser, FacturePourPaiement, IssueAjout, NouveauPaiement, Paiement, RefusContrePassation,
    RegleDuPaiement, SaisiePaiement, MESSAGE_DEJA_CONTRE_PASSE, MESSAGE_IDENTIFIANT, MESSAGE_PAS_EMISE,
};

pub use coeur::paiement::moyens_de_paiement as moyens_du_profil;

/// Les moyens de paiement du profil `pays` du catalogue à `date` (aucun : pays inconnu).
pub fn moyens_offerts<C: CatalogueProfils>(catalogue: &C, pays: &str, date: coeur::commun::DateCalendaire) -> Vec<MoyenDePaiement> {
    catalogue.profil(pays).map(|p| moyens_de_paiement(p, date)).unwrap_or_default()
}

fn identifiant(id: &str) -> Result<(), ErreurApplication> {
    coeur::commun::Identifiant::analyser(id).map(|_| ()).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]))
}

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Code stable du refus d'un paiement sur un brouillon (422).
pub const CODE_PAS_EMISE: &str = "facture_non_emise";
/// Code stable du refus d'une contre-passation (422).
/// Code stable du refus d'un paiement sur une facture couverte par ses avoirs (6.4 ; 422).
pub const CODE_ANNULEE: &str = "facture_annulee";
pub const CODE_CONTRE_PASSATION: &str = "contre_passation_refusee";

/// Les paiements d'une facture, et ce qu'il faut pour les dire et en noter un autre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encaissements {
    /// `None` : un brouillon (aucun paiement possible).
    pub facture: Option<FactureAEncaisser>,
    pub paiements: Vec<Paiement>,
    /// Les moyens du profil à la date du jour (vide : un brouillon, ou un profil qui n'en nomme pas).
    pub moyens: Vec<MoyenDePaiement>,
    /// La date du jour au fuseau du profil (la date proposée à la saisie) ; `None` : un brouillon.
    pub aujourd_hui: Option<String>,
}

/// Un paiement noté, et l'avertissement de trop-perçu s'il y a lieu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaiementNote {
    pub paiement: Paiement,
    pub trop_percu: bool,
}

/// La facture émise `id`, ou le refus (absente : 404 ; brouillon : 422).
async fn facture_emise<P: DepotPaiements>(paiements: &P, ctx: &Contexte, id: &str) -> Result<FactureAEncaisser, ErreurApplication> {
    match paiements.facture(&ctx.compte_id, id).await? {
        None => Err(ErreurApplication::Introuvable),
        Some(FacturePourPaiement::Brouillon) => Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, message: MESSAGE_PAS_EMISE.into() }),
        Some(FacturePourPaiement::Emise { facture, .. }) => Ok(facture),
    }
}

/// Le profil qui a scellé la facture, tel que le catalogue le porte aujourd'hui.
fn profil_de<'c, C: CatalogueProfils>(catalogue: &'c C, f: &FactureAEncaisser) -> Result<&'c Profil, ErreurApplication> {
    catalogue.profil(&f.profil).ok_or_else(|| ErreurApplication::Depot(format!("profil « {} » absent du catalogue", f.profil)))
}

fn aujourd_hui<H: HorlogeCalendaire>(horloge: &H, p: &Profil) -> Result<coeur::commun::DateCalendaire, ErreurApplication> {
    Ok(horloge.date_d_emission(p).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?.date)
}

/// Lire les paiements de la facture `id` (un brouillon : aucun, sans erreur).
pub struct LirePaiements<'a, C, H, P> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub paiements: &'a P,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, P: DepotPaiements> LirePaiements<'_, C, H, P> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<Encaissements, ErreurApplication> {
        let f = match self.paiements.facture(&ctx.compte_id, id).await? {
            None => return Err(ErreurApplication::Introuvable),
            Some(FacturePourPaiement::Brouillon) => return Ok(Encaissements { facture: None, paiements: Vec::new(), moyens: Vec::new(), aujourd_hui: None }),
            Some(FacturePourPaiement::Emise { facture, .. }) => facture,
        };
        let p = profil_de(self.catalogue, &f)?;
        let jour = aujourd_hui(self.horloge, p)?;
        let paiements = self.paiements.paiements(&ctx.compte_id, &f.document_id).await?;
        Ok(Encaissements { moyens: moyens_de_paiement(p, jour), aujourd_hui: Some(jour.to_string()), facture: Some(f), paiements })
    }
}

/// Noter un paiement sur la facture `id`, sous l'identifiant `nouvel_id` tiré par l'écran (la demande
/// est rejouable : rejouée, le même paiement, rien de plus).
pub struct NoterPaiement<'a, C, H, P> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub paiements: &'a P,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, P: DepotPaiements> NoterPaiement<'_, C, H, P> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, saisie: &SaisiePaiement, nouvel_id: &str) -> Result<PaiementNote, ErreurApplication> {
        let f = facture_emise(self.paiements, ctx, id).await?;
        let p = profil_de(self.catalogue, &f)?;
        let jour = aujourd_hui(self.horloge, p)?;
        let regle = RegleDuPaiement { decimales: f.decimales, moyens: moyens_de_paiement(p, jour).into_iter().map(|m| m.cle).collect(), aujourd_hui: jour };
        // Toutes les règles non tenues, l'identifiant compris.
        let v = match (identifiant(nouvel_id), valider(saisie, &regle)) {
            (Ok(()), Ok(v)) => v,
            (i, v) => {
                let mut regles: Vec<String> = i.err().map(|_| MESSAGE_IDENTIFIANT.to_string()).into_iter().collect();
                regles.extend(v.err().unwrap_or_default());
                return Err(ErreurApplication::Validation(regles));
            }
        };
        // 6.13 : les droits que ce paiement fait naître, par le cœur, avec les valeurs du profil à la
        // date du paiement ; un droit « par facture » déjà né (hors paiements contre-passés) ne renaît pas.
        let deja = droits_deja_nes(&self.paiements.paiements(&ctx.compte_id, &f.document_id).await?);
        let pour_droit = PaiementPourDroit { date: v.date, moyen: &v.moyen, montant: v.montant, decimales: f.decimales, total_toutes_taxes: f.total_toutes_taxes, deja_nes: &deja };
        let droits = droits_sur_encaissement(p, &pour_droit);
        let nouveau = NouveauPaiement { id: nouvel_id.into(), date: v.date.to_string(), montant: v.montant, moyen: v.moyen, note: v.note, contre_passe: None, droits };
        let paiement = match self.paiements.ajouter(&ctx.compte_id, &f.document_id, &f.monnaie, &nouveau).await? {
            IssueAjout::Ajoute(p) => p,
            IssueAjout::DejaContrePasse => return Err(ErreurApplication::Depot("paiement simple refusé comme contre-passation".into())),
            IssueAjout::IdentifiantPris => return Err(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()])),
            IssueAjout::FactureCouverte => return Err(ErreurApplication::Refusee { code: CODE_ANNULEE, message: domaine::paiements::MESSAGE_ANNULEE.into() }),
        };
        let tous = self.paiements.paiements(&ctx.compte_id, &f.document_id).await?;
        Ok(PaiementNote { trop_percu: trop_percu(&tous, f.attendu), paiement })
    }
}

/// Contre-passer le paiement `paiement` de la facture `id` : un paiement de somme opposée, daté du
/// jour, qui le cite ; rien n'est effacé.
pub struct ContrePasserPaiement<'a, C, H, P> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub paiements: &'a P,
}

impl<C: CatalogueProfils, H: HorlogeCalendaire, P: DepotPaiements> ContrePasserPaiement<'_, C, H, P> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, paiement: &str, nouvel_id: &str) -> Result<Paiement, ErreurApplication> {
        let f = facture_emise(self.paiements, ctx, id).await?;
        identifiant(nouvel_id)?;
        let jour = aujourd_hui(self.horloge, profil_de(self.catalogue, &f)?)?;
        let tous = self.paiements.paiements(&ctx.compte_id, &f.document_id).await?;
        let refus = |m: &str| ErreurApplication::Refusee { code: CODE_CONTRE_PASSATION, message: m.into() };
        // Rejouée (double appui, réponse perdue) : la contre-passation déjà écrite sous cet identifiant.
        if let Some(deja) = tous.iter().find(|x| x.id == nouvel_id && x.contre_passe.as_deref() == Some(paiement)) {
            return Ok(deja.clone());
        }
        let nouveau = match contre_passation(&tous, paiement, nouvel_id, jour) {
            Ok(n) => n,
            Err(RefusContrePassation::Absent) => return Err(ErreurApplication::Introuvable),
            Err(RefusContrePassation::Refusee(m)) => return Err(refus(m)),
        };
        match self.paiements.ajouter(&ctx.compte_id, &f.document_id, &f.monnaie, &nouveau).await? {
            IssueAjout::Ajoute(p) => Ok(p),
            IssueAjout::DejaContrePasse => Err(refus(MESSAGE_DEJA_CONTRE_PASSE)),
            IssueAjout::IdentifiantPris => Err(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()])),
            IssueAjout::FactureCouverte => Err(ErreurApplication::Depot("contre-passation refusée comme paiement".into())),
        }
    }
}
