//! Le lien de consultation d'un document émis (story 5.7, ADR-019). Côté professionnel : obtenir le
//! lien d'une facture émise ou de l'un de ses avoirs (un nouveau à chaque demande : l'ancien cesse
//! de valoir), le retirer, voir ceux qui sont en cours. Côté client, sans compte : ouvrir le
//! document, en obtenir le fichier. Un jeton inconnu, faux, retiré, remplacé ou périmé répond
//! exactement comme une ressource absente (`Introuvable`).
use coeur::commun::{DateCalendaire, Identifiant};
use domaine::consultation::{
    consultation_permise, lien_vaut, valable_jusqu_au, DocumentParLien, DocumentVise, IssueFichier, IssueTirage, LienEnCours, LiensDeConsultation, REFUS_LIEN_BROUILLON,
};
use domaine::rendu::RenduDocument;

use crate::identite::Contexte;
use crate::rendu::{fabriquer, ErreurFichier, Fichier};
use crate::ErreurApplication;

/// Pourquoi un lien de consultation ne se demande pas.
#[derive(Debug, PartialEq)]
pub enum ErreurLienDeConsultation {
    /// La facture est un brouillon, ou le document n'est pas imprimable (en attente de certification,
    /// refusé par le dispositif) : la raison, nommée ; rien n'est écrit.
    Refusee(&'static str),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurLienDeConsultation {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurLienDeConsultation {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

/// Le document émis visé par une demande : la facture, ou l'un de ses avoirs. Identifiant illisible,
/// facture absente ou d'un autre compte, avoir d'une autre facture : introuvable, à l'identique.
async fn document_vise<L: LiensDeConsultation>(liens: &L, ctx: &Contexte, facture: &str, avoir: Option<&str>) -> Result<DocumentVise, ErreurApplication> {
    let Ok(facture) = Identifiant::analyser(facture) else { return Ok(DocumentVise::Absent) };
    let avoir = match avoir {
        None => None,
        Some(a) => match Identifiant::analyser(a) {
            Ok(a) => Some(a),
            Err(_) => return Ok(DocumentVise::Absent),
        },
    };
    Ok(liens.viser(&ctx.compte_id, facture.as_str(), avoir.as_ref().map(Identifiant::as_str)).await?)
}

/// Un lien remis au professionnel : le jeton (une seule fois) et le dernier jour où il vaut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LienTire {
    pub jeton: String,
    pub valable_jusqu_au: DateCalendaire,
}

/// Obtenir le lien de consultation d'une facture émise, ou de l'un de ses avoirs.
pub struct ObtenirLienDeConsultation<'a, L: LiensDeConsultation> {
    pub liens: &'a L,
    /// La date du jour au fuseau du profil (P14).
    pub aujourd_hui: DateCalendaire,
    /// Durée de validité, en jours (réglage d'environnement, 30 par défaut).
    pub jours: u32,
}

impl<L: LiensDeConsultation> ObtenirLienDeConsultation<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, facture: &str, avoir: Option<&str>, maintenant: i64) -> Result<LienTire, ErreurLienDeConsultation> {
        let document = match document_vise(self.liens, ctx, facture, avoir).await? {
            DocumentVise::Absent => return Err(ErreurApplication::Introuvable.into()),
            DocumentVise::Brouillon => return Err(ErreurLienDeConsultation::Refusee(REFUS_LIEN_BROUILLON)),
            DocumentVise::Emis { document, type_document, etat } => {
                consultation_permise(&type_document, &etat).map_err(ErreurLienDeConsultation::Refusee)?;
                document
            }
        };
        let fin = valable_jusqu_au(self.aujourd_hui, self.jours).ok_or_else(|| ErreurApplication::Depot("échéance du lien hors du calendrier".into()))?;
        match self.liens.tirer(&ctx.compte_id, &document, fin, maintenant).await? {
            IssueTirage::Tire(jeton) => Ok(LienTire { jeton, valable_jusqu_au: fin }),
            IssueTirage::Absent => Err(ErreurApplication::Introuvable.into()),
            IssueTirage::Refuse(m) => Err(ErreurLienDeConsultation::Refusee(m)),
        }
    }
}

/// Retirer le lien de consultation d'une facture ou de l'un de ses avoirs : il cesse de valoir. Sans
/// lien en cours, rien ne change (le retrait se rejoue).
pub struct RetirerLienDeConsultation<'a, L: LiensDeConsultation> {
    pub liens: &'a L,
}

impl<L: LiensDeConsultation> RetirerLienDeConsultation<'_, L> {
    /// Rend `true` si un lien a été retiré.
    pub async fn executer(&self, ctx: &Contexte, facture: &str, avoir: Option<&str>) -> Result<bool, ErreurApplication> {
        match document_vise(self.liens, ctx, facture, avoir).await? {
            DocumentVise::Absent => Err(ErreurApplication::Introuvable),
            DocumentVise::Brouillon => Ok(false),
            DocumentVise::Emis { document, .. } => Ok(self.liens.retirer(&ctx.compte_id, &document).await?),
        }
    }
}

/// Les liens de consultation en cours d'une facture et de ses avoirs (un brouillon : aucun).
pub struct LireLiensDeConsultation<'a, L: LiensDeConsultation> {
    pub liens: &'a L,
}

impl<L: LiensDeConsultation> LireLiensDeConsultation<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, facture: &str) -> Result<Vec<LienEnCours>, ErreurApplication> {
        match document_vise(self.liens, ctx, facture, None).await? {
            DocumentVise::Absent => Err(ErreurApplication::Introuvable),
            DocumentVise::Brouillon => Ok(Vec::new()),
            DocumentVise::Emis { .. } => Ok(self.liens.en_cours(&ctx.compte_id, facture).await?),
        }
    }
}

/// Le document d'un jeton, s'il vaut encore à la date du jour ; sinon rien, sans dire pourquoi.
async fn document_valable<L: LiensDeConsultation>(liens: &L, jeton: &str, aujourd_hui: DateCalendaire) -> Result<DocumentParLien, ErreurApplication> {
    let lu = liens.lire(jeton).await?.ok_or(ErreurApplication::Introuvable)?;
    if !lien_vaut(lu.valable_jusqu_au, aujourd_hui) || consultation_permise(&lu.document.type_document, &lu.document.etat).is_err() {
        return Err(ErreurApplication::Introuvable);
    }
    Ok(lu)
}

/// Ouvrir un document par son lien de consultation, sans compte : rien ne s'écrit.
pub struct ConsulterDocumentParLien<'a, L: LiensDeConsultation> {
    pub liens: &'a L,
    pub aujourd_hui: DateCalendaire,
}

impl<L: LiensDeConsultation> ConsulterDocumentParLien<'_, L> {
    pub async fn executer(&self, jeton: &str) -> Result<DocumentParLien, ErreurApplication> {
        document_valable(self.liens, jeton, self.aujourd_hui).await
    }
}

/// Pourquoi le fichier d'un lien n'est pas remis.
#[derive(Debug, PartialEq)]
pub enum ErreurFichierParLien {
    /// La borne des fichiers de la fenêtre en cours est atteinte : la page reste lisible.
    TropDeFichiers,
    /// Le fichier dépasserait la borne de taille : la raison, nommée.
    TropLourd(String),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurFichierParLien {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurFichierParLien {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

/// Obtenir le fichier d'un document par son lien, sans compte : le même fichier que la version à
/// remettre (rendu de 5.1, 6.11), fabriqué à la demande, jamais gardé. Chaque fichier fabriqué est
/// compté **avant** d'être fabriqué (le rendu est la tâche la plus coûteuse du service) : c'est la
/// seule écriture qu'un lien permette.
pub struct ObtenirFichierParLien<'a, L: LiensDeConsultation, R: RenduDocument> {
    pub liens: &'a L,
    pub rendu: &'a R,
    pub aujourd_hui: DateCalendaire,
    pub octets_max: usize,
    /// Fichiers au plus par lien et par fenêtre de 24 heures (réglage d'environnement, 20 par défaut).
    pub fichiers_max: u32,
}

impl<L: LiensDeConsultation, R: RenduDocument> ObtenirFichierParLien<'_, L, R> {
    pub async fn executer(&self, jeton: &str, maintenant: i64) -> Result<Fichier, ErreurFichierParLien> {
        let lu = document_valable(self.liens, jeton, self.aujourd_hui).await?;
        match self.liens.compter_fichier(jeton, maintenant, self.fichiers_max).await? {
            IssueFichier::Permis => {}
            IssueFichier::Absent => return Err(ErreurApplication::Introuvable.into()),
            IssueFichier::Epuise => return Err(ErreurFichierParLien::TropDeFichiers),
        }
        match fabriquer(self.rendu, &lu.document, self.octets_max).await {
            Ok(f) => Ok(f),
            Err(ErreurFichier::TropLourd(m)) => Err(ErreurFichierParLien::TropLourd(m)),
            // Un document qui n'est pas « émis » n'a pas de lien : ne rien dire de plus.
            Err(ErreurFichier::Refusee(_)) => Err(ErreurApplication::Introuvable.into()),
            Err(ErreurFichier::Application(e)) => Err(e.into()),
        }
    }
}
