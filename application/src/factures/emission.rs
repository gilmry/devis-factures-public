//! Story 6.3 — émettre une facture (FR-052 ; ADR-016 ; G1, G3, G4, G8) et la marquer envoyée.
//!
//! La demande d'émission est lue comme celle d'un devis (mêmes manques nommés, mêmes lectures :
//! [`EnvoyerDevis::demande_de`], type « facture ») ; les montants sont recalculés à la date d'émission
//! avec le profil du jour ; l'avertissement de 6.10 est relu de sa trace (sujet : la facture) et donné
//! au cœur, qui contrôle aussi les interdictions du profil avant de sceller (G8). Un refus : rien
//! d'émis, aucune référence consommée.
use coeur::commun::Identifiant;
use coeur::emission::numerotation::{prefixe_de_serie, serie_reglee};
use coeur::emission::{sceller_complete, DocumentEmis, RefusEmission, Scellement};
use coeur::profil::CatalogueProfils;
use domaine::avertissement::DepotAvertissements;
use domaine::clients::LecturesClients;
use domaine::devis::LecturesDevis;
use domaine::emission::HorlogeCalendaire;
use domaine::entreprise::DepotEntreprises;
use domaine::envoi::{EnvoiDevis, IssueEnvoi};
use domaine::factures::{EmissionFactures, EtatDeLaFacture, IssueMarquage, MESSAGE_DEJA_EMISE, MESSAGE_PAS_EMISE, MESSAGE_PERIME_FACTURE};
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur};
use domaine::logo::DepotLogos;
use domaine::numerotation::DepotNumerotation;
use domaine::reglage::DepotReglages;
use domaine::version::Version;

use crate::ecriture::{MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::envoi::{EnvoyerDevis, ErreurEnvoi};
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Émettre le brouillon de facture `id`, depuis la version que l'écran a montrée, sous l'identifiant
/// de document `document` tiré par le service.
pub struct EmettreFacture<'a, D, V, H, C, L, R, N, E, I, K, F, A> {
    /// Les lectures de la demande (le brouillon de facture par `devis`, sur les tables de la facture).
    pub lecture: &'a EnvoyerDevis<'a, D, V, H, C, L, R, N, E, I, K>,
    pub factures: &'a F,
    pub avertissements: &'a A,
}

impl<D, V, H, C, L, R, N, E, I, K, F, A> EmettreFacture<'_, D, V, H, C, L, R, N, E, I, K, F, A>
where
    D: LecturesDevis,
    V: EnvoiDevis,
    H: HorlogeCalendaire,
    C: CatalogueProfils,
    L: DepotLogos,
    R: DepotReglages,
    N: DepotNumerotation,
    E: DepotEntreprises,
    I: DepotIdentifiantsEmetteur + DepotIdentifiantsClients,
    K: LecturesClients,
    F: EmissionFactures,
    A: DepotAvertissements,
{
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, document: &str) -> Result<DocumentEmis, ErreurEnvoi> {
        let l = self.lecture;
        let compte = ctx.compte_id.as_str();
        let document = Identifiant::analyser(document).map_err(|_| ErreurApplication::Depot("identifiant de document illisible".into()))?;
        let depuis = match depuis {
            None => return Err(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()]).into()),
            Some(v) => Version::depuis(v).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_VERSION.into()]))?,
        };
        // Un identifiant illisible désigne une facture qui n'existe pas (même réponse qu'une absente).
        let Ok(id) = Identifiant::analyser(id) else { return Err(ErreurApplication::Introuvable.into()) };
        let id = id.as_str().to_string();
        let b = l.devis.lire(compte, &id).await?.ok_or(ErreurApplication::Introuvable)?;
        // 6.9 : le type de la facture (facture, facture d'acompte) est celui que la base garde.
        let type_document = match self.factures.etat(compte, &id).await? {
            None => return Err(ErreurApplication::Introuvable.into()),
            Some(e) if e.etat == EtatDeLaFacture::Brouillon => e.type_document,
            Some(_) => return Err(ErreurEnvoi::Perime(MESSAGE_DEJA_EMISE.into())),
        };
        if b.brouillon.version != depuis {
            return Err(ErreurEnvoi::Perime(MESSAGE_PERIME_FACTURE.into()));
        }
        let (demande, mut complements, pays) = l.demande_de(compte, &b, type_document).await?;
        // 6.10 : le texte montré, relu de sa trace (jamais de l'écran) ; aucun : le cœur refuse.
        complements.avertissement_vu = self.avertissements.lire(compte, &id).await?;
        let profil = l.catalogue.profil(&pays).ok_or_else(|| ErreurApplication::Depot("profil du compte absent du catalogue".into()))?;
        let maintenant = l.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?;
        let prefixe = l.numerotations.lire(compte).await?.donnee.prefixe(type_document).map(str::to_string);
        let serie = serie_reglee(profil, type_document, maintenant.date, prefixe.as_deref()).map_err(ErreurEnvoi::Refusee)?;
        let prefixe = prefixe_de_serie(&serie).map(str::to_string);
        let logo = l.logos.lire(compte).await?;
        let mut demande = demande;
        demande.logo = logo.as_ref().map(|l| l.empreinte.clone());
        let mut horloge_en_faute = None;
        let issue = self
            .factures
            .emettre(compte, &id, depuis, &serie, logo.as_ref(), |rang_suivant| {
                let date = match l.horloge.date_d_emission(profil) {
                    Ok(d) => d,
                    Err(e) => {
                        horloge_en_faute = Some(e.clone());
                        return Err(RefusEmission::Profil(format!("horloge : {e}")));
                    }
                };
                sceller_complete(profil, &demande, &complements, &Scellement { id: document.clone(), date, rang_suivant, coeur: l.coeur.clone(), prefixe: prefixe.clone() })
            })
            .await?;
        if let Some(e) = horloge_en_faute {
            return Err(ErreurApplication::Depot(format!("horloge : {e}")).into());
        }
        match issue {
            IssueEnvoi::Envoye(doc) => Ok(doc),
            IssueEnvoi::Refuse(r) => Err(ErreurEnvoi::Refusee(r)),
            IssueEnvoi::Perime => Err(ErreurEnvoi::Perime(MESSAGE_PERIME_FACTURE.into())),
            IssueEnvoi::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

/// Marquer « envoyée » une facture émise (remise au client), depuis la version montrée.
pub struct MarquerEnvoyee<'a, F> {
    pub factures: &'a F,
}

impl<F: EmissionFactures> MarquerEnvoyee<'_, F> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>) -> Result<Version, ErreurEnvoi> {
        let depuis = match depuis {
            None => return Err(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()]).into()),
            Some(v) => Version::depuis(v).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_VERSION.into()]))?,
        };
        let Ok(id) = Identifiant::analyser(id) else { return Err(ErreurApplication::Introuvable.into()) };
        match self.factures.marquer_envoyee(&ctx.compte_id, id.as_str(), depuis).await? {
            IssueMarquage::Marquee(v) => Ok(v),
            IssueMarquage::Perime => Err(ErreurEnvoi::Perime(MESSAGE_PAS_EMISE.into())),
            IssueMarquage::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}
