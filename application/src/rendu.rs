//! Obtenir la version présentable d'un devis (story 5.1 ; ADR-012, une seule source de rendu) : le
//! document émis du devis, lu dans la transaction du propriétaire avec l'image figée qu'il cite, rendu
//! par le port `RenduDocument`, vérifié (vrai PDF, sans contenu actif) et borné en taille. Le même
//! fichier sert à l'impression (5.2), à l'enregistrement ou au partage (5.3) et au courriel (5.4).
//!
//! Un brouillon n'a pas de version à remettre (refus nommé) ; un document qui n'est pas « émis »
//! (attente de certification, ADR-016, point 7) non plus ; un identifiant illisible, un devis absent ou
//! d'un autre compte : introuvable, à l'identique.
use coeur::commun::Identifiant;
use domaine::rendu::{refus_trop_lourd, DevisARemettre, DocumentARemettre, DocumentsARemettre, RenduDocument, REFUS_BROUILLON, REFUS_BROUILLON_FACTURE, REFUS_NON_EMIS};

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Le fichier d'un document : son nom (`<type>-<reference>.pdf`) et ses octets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fichier {
    pub nom: String,
    pub octets: Vec<u8>,
}

/// Issue refusée de l'obtention d'un fichier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurFichier {
    /// L'état du document ne le permet pas (brouillon, non émis) : la raison, nommée.
    Refusee(String),
    /// Le fichier dépasserait la borne : la raison, nommée.
    TropLourd(String),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurFichier {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurFichier {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

/// Rend un document émis, vérifie le fichier et sa taille. Partagé par 5.1 et la tâche d'envoi (5.4).
pub async fn fabriquer<R: RenduDocument>(rendu: &R, document: &DocumentARemettre, octets_max: usize) -> Result<Fichier, ErreurFichier> {
    if !document.est_emis() {
        return Err(ErreurFichier::Refusee(REFUS_NON_EMIS.into()));
    }
    let octets = rendu.rendre(document).await.map_err(|e| ErreurApplication::Depot(format!("rendu : {}", e.0)))?;
    domaine::pdf::verifier_pdf(&octets, "Le document rendu").map_err(|e| ErreurApplication::Depot(format!("rendu refusé : {e}")))?;
    if octets.len() > octets_max {
        return Err(ErreurFichier::TropLourd(refus_trop_lourd(octets_max)));
    }
    Ok(Fichier { nom: document.nom_du_fichier(), octets })
}

/// Story 5.1 : la version à remettre d'un devis du compte.
pub struct ObtenirFichierDevis<'a, D, R> {
    pub documents: &'a D,
    pub rendu: &'a R,
    /// Borne de taille du fichier, en octets (réglage d'environnement, 5 Mo par défaut).
    pub octets_max: usize,
}

impl<D: DocumentsARemettre, R: RenduDocument> ObtenirFichierDevis<'_, D, R> {
    pub async fn executer(&self, ctx: &Contexte, devis: &str) -> Result<Fichier, ErreurFichier> {
        let Ok(id) = Identifiant::analyser(devis) else { return Err(ErreurApplication::Introuvable.into()) };
        match self.documents.du_devis(&ctx.compte_id, id.as_str()).await? {
            DevisARemettre::Absent => Err(ErreurApplication::Introuvable.into()),
            DevisARemettre::Brouillon => Err(ErreurFichier::Refusee(REFUS_BROUILLON.into())),
            DevisARemettre::Emis(document) => fabriquer(self.rendu, &document, self.octets_max).await,
        }
    }
}

/// Story 6.11 : d'où vient le document à remettre — un devis, ou une facture (défaut N10 : les voies
/// de 5.2 à 5.4 valent pour elle) — et le refus d'un brouillon de chacun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Devis,
    Facture,
}

impl Source {
    pub fn refus_brouillon(&self) -> &'static str {
        match self {
            Self::Devis => REFUS_BROUILLON,
            Self::Facture => REFUS_BROUILLON_FACTURE,
        }
    }

    /// Le document émis de `id` (devis ou facture) du compte.
    pub async fn lire<D: DocumentsARemettre>(&self, documents: &D, ctx: &Contexte, id: &str) -> Result<DevisARemettre, ErreurApplication> {
        let Ok(id) = Identifiant::analyser(id) else { return Ok(DevisARemettre::Absent) };
        Ok(match self {
            Self::Devis => documents.du_devis(&ctx.compte_id, id.as_str()).await?,
            Self::Facture => documents.de_la_facture(&ctx.compte_id, id.as_str()).await?,
        })
    }
}

/// Story 6.11 : la version à remettre d'une facture du compte, par le même rendu et les mêmes
/// contrôles que le devis (émise, vrai PDF, borne de taille).
pub struct ObtenirFichierFacture<'a, D, R> {
    pub documents: &'a D,
    pub rendu: &'a R,
    pub octets_max: usize,
}

impl<D: DocumentsARemettre, R: RenduDocument> ObtenirFichierFacture<'_, D, R> {
    pub async fn executer(&self, ctx: &Contexte, facture: &str) -> Result<Fichier, ErreurFichier> {
        match Source::Facture.lire(self.documents, ctx, facture).await? {
            DevisARemettre::Absent => Err(ErreurApplication::Introuvable.into()),
            DevisARemettre::Brouillon => Err(ErreurFichier::Refusee(REFUS_BROUILLON_FACTURE.into())),
            DevisARemettre::Emis(document) => fabriquer(self.rendu, &document, self.octets_max).await,
        }
    }
}
