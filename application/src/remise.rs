//! Envoyer un document émis par courriel depuis le service, le fichier en pièce jointe (story 5.4).
//!
//! La demande : un devis **émis** du compte (un brouillon, un document qui n'est pas « émis » : rien ne
//! part, la raison est dite) ; un client qui a une adresse valable (sinon : l'inviter à la renseigner,
//! rien ne part) ; au plus [`REMISES_PAR_HEURE`] remises du même document par heure (envois répétés
//! freinés) ; le fichier rendu **dans la borne de taille** (contrôlé dès la demande pour le dire au
//! professionnel, puis de nouveau par la tâche d'envoi qui le refabrique). Le message, d'un gabarit
//! fixe, est déposé dans la file avec l'identifiant du document ; la tâche d'envoi fait le reste.
use domaine::identite::Adresse;
use domaine::remise::{message_remise, DepotRemises, Remise, REFUS_ADRESSE_INVALIDE, REFUS_SANS_ADRESSE, REFUS_SANS_CLIENT, REMISES_PAR_HEURE};
use domaine::rendu::{DevisARemettre, DocumentARemettre, DocumentsARemettre, RenduDocument};

use crate::identite::Contexte;
use crate::rendu::{fabriquer, ErreurFichier, Source};
use crate::ErreurApplication;

/// Le refus d'une remise : son code stable (que l'écran reconnaît) et sa phrase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurRemise {
    /// Brouillon, ou document qui n'est pas « émis » : rien ne part (409).
    Etat(String),
    /// Client sans adresse, adresse mal formée, sans client : rien ne part (422).
    Destinataire { code: &'static str, message: String },
    /// Fichier au-delà de la borne : rien ne part (422).
    TropLourd(String),
    /// Trop de remises du même document dans l'heure (429).
    TropDEnvois,
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurRemise {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurRemise {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

impl From<ErreurFichier> for ErreurRemise {
    fn from(e: ErreurFichier) -> Self {
        match e {
            ErreurFichier::Refusee(m) => Self::Etat(m),
            ErreurFichier::TropLourd(m) => Self::TropLourd(m),
            ErreurFichier::Application(e) => Self::Application(e),
        }
    }
}

/// Le document émis d'un devis (ou, 6.11, d'une facture) du compte, ou le refus.
async fn document_de<D: DocumentsARemettre>(documents: &D, ctx: &Contexte, source: Source, id: &str) -> Result<DocumentARemettre, ErreurRemise> {
    match source.lire(documents, ctx, id).await? {
        DevisARemettre::Absent => Err(ErreurApplication::Introuvable.into()),
        DevisARemettre::Brouillon => Err(ErreurRemise::Etat(source.refus_brouillon().into())),
        DevisARemettre::Emis(d) => Ok(d),
    }
}

/// Story 5.4 : demander l'envoi d'un devis émis au client, le fichier en pièce jointe. Rend
/// l'identifiant du message déposé.
pub struct RemettreDevisParCourriel<'a, D, R, P> {
    pub documents: &'a D,
    pub rendu: &'a R,
    pub remises: &'a P,
    pub octets_max: usize,
}

impl<D: DocumentsARemettre, R: RenduDocument, P: DepotRemises> RemettreDevisParCourriel<'_, D, R, P> {
    pub async fn executer(&self, ctx: &Contexte, devis: &str) -> Result<String, ErreurRemise> {
        self.executer_pour(ctx, Source::Devis, devis).await
    }

    /// Story 6.11 : la même remise pour une facture émise (défaut N10).
    pub async fn executer_pour(&self, ctx: &Contexte, source: Source, id: &str) -> Result<String, ErreurRemise> {
        let document = document_de(self.documents, ctx, source, id).await?;
        let p = self.remises.preparer(&ctx.compte_id, &document.id).await?;
        if !p.a_un_client {
            return Err(ErreurRemise::Destinataire { code: "sans_client", message: REFUS_SANS_CLIENT.into() });
        }
        let Some(brute) = p.destinataire.filter(|a| !a.trim().is_empty()) else {
            return Err(ErreurRemise::Destinataire { code: "client_sans_adresse", message: REFUS_SANS_ADRESSE.into() });
        };
        let Ok(adresse) = Adresse::new(&brute) else {
            return Err(ErreurRemise::Destinataire { code: "adresse_invalide", message: REFUS_ADRESSE_INVALIDE.into() });
        };
        if p.dans_l_heure >= REMISES_PAR_HEURE {
            return Err(ErreurRemise::TropDEnvois);
        }
        // Le fichier est fabriqué une fois ici (état « émis », vrai PDF, borne de taille), puis jeté :
        // la tâche d'envoi le refabrique depuis l'instantané au moment d'envoyer.
        fabriquer(self.rendu, &document, self.octets_max).await?;
        let message = message_remise(adresse, &p.entreprise, &document.type_document, document.reference.as_deref())?;
        Ok(self.remises.deposer(&ctx.compte_id, &document.id, &message, p.repondre_a.as_deref()).await?)
    }
}

/// Les remises par courriel d'un devis émis (un brouillon n'en a aucune : liste vide).
pub struct ListerRemisesDevis<'a, D, P> {
    pub documents: &'a D,
    pub remises: &'a P,
}

impl<D: DocumentsARemettre, P: DepotRemises> ListerRemisesDevis<'_, D, P> {
    pub async fn executer(&self, ctx: &Contexte, devis: &str) -> Result<Vec<Remise>, ErreurApplication> {
        self.executer_pour(ctx, Source::Devis, devis).await
    }

    /// Story 6.11 : les remises d'une facture (un brouillon : aucune).
    pub async fn executer_pour(&self, ctx: &Contexte, source: Source, id: &str) -> Result<Vec<Remise>, ErreurApplication> {
        match source.lire(self.documents, ctx, id).await? {
            DevisARemettre::Absent => Err(ErreurApplication::Introuvable),
            DevisARemettre::Brouillon => Ok(Vec::new()),
            DevisARemettre::Emis(d) => Ok(self.remises.lister(&ctx.compte_id, &d.id).await?),
        }
    }
}
