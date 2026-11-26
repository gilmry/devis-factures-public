//! Cas d'usage des clients (stories 3.1 à 3.3, FR-020 à FR-022) : créer (identifiant tiré par
//! l'écran, rejouable), lister, lire, modifier (depuis une version). Tout cas d'usage reçoit le
//! [`Contexte`] en premier argument : le compte est celui de la session, jamais celui d'une requête.
//! « Introuvable » couvre à l'identique une fiche qui n'existe pas et une fiche d'un autre compte.
//! Écrit à neuf, sur les écritures sûres de S0.12.
//!
//! Story 3.7 (FR-027) : retirer (le service choisit : archivé s'il est cité, supprimé sinon) et
//! rétablir ; une fiche archivée est en lecture seule et ne se rattache à aucun nouveau brouillon.
//! La liste et la recherche montrent les clients courants, ou les archivés sur demande.
use coeur::commun::{RegleTexte, TexteBorne};
use domaine::clients::{
    modification_permise, ClientEnLigne, FicheClient, LecturesClients, RechercheClients, Retablissement, Retrait, RetraitClients, SaisieClient, CODE_CLIENT_ARCHIVE, MESSAGE_PAS_ARCHIVE,
    MESSAGE_RETRAIT_NON_CONFIRME, RECHERCHE_MAX, RESULTATS_MAX,
};
use domaine::ecriture::{DepotVersionne, IdentifiantDeCreation};
use domaine::version::Version;
use domaine::RepoError;

use crate::ecriture::{creer_rejouable, modifier_depuis_version, RefusEcriture, MESSAGE_IDENTIFIANT, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

fn fiche(s: &SaisieClient) -> Result<FicheClient, ErreurApplication> {
    FicheClient::new(s).map_err(ErreurApplication::Validation)
}

/// Créer une fiche sous l'identifiant tiré par l'écran. Rejouée à l'identique (réponse perdue,
/// double appui), elle ne crée rien de plus et rend la même fiche ; le même identifiant avec un autre
/// contenu est un conflit, jamais un écrasement.
pub struct CreerClient<'a, D: DepotVersionne<FicheClient>> {
    pub clients: &'a D,
}

impl<D: DepotVersionne<FicheClient>> CreerClient<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, saisie: &SaisieClient) -> Result<ClientEnLigne, RefusEcriture<FicheClient>> {
        let fiche = fiche(saisie)?;
        let v = creer_rejouable(self.clients, &ctx.compte_id, id, fiche).await?;
        let id = IdentifiantDeCreation::analyser(id).expect("identifiant vérifié par creer_rejouable");
        Ok(ClientEnLigne { id: id.as_str().to_string(), fiche: v, archive_le: None })
    }
}

/// Les clients **courants** du compte (story 3.7 : un client archivé sort de la liste courante), ou,
/// avec `archives`, les seuls archivés ; dans un ordre stable.
pub struct ListerClients<'a, L: LecturesClients> {
    pub clients: &'a L,
}

impl<L: LecturesClients> ListerClients<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, archives: bool) -> Result<Vec<ClientEnLigne>, ErreurApplication> {
        Ok(self.clients.lister(&ctx.compte_id).await?.into_iter().filter(|c| c.est_archive() == archives).collect())
    }
}

/// Story 3.7 : le refus « client archivé », sous son code stable (`client_archive`, 422).
pub fn refus_archive(message: &str) -> ErreurApplication {
    ErreurApplication::Refusee { code: CODE_CLIENT_ARCHIVE, message: message.to_string() }
}

/// Story 3.7 : une écriture sur la fiche (identifiants, qualités) n'est permise que sur un client
/// courant. Une fiche absente passe : le cas d'usage qui suit répond « introuvable ».
pub async fn exiger_client_courant<L: LecturesClients>(clients: &L, ctx: &Contexte, id: &str) -> Result<(), ErreurApplication> {
    let Some(id) = IdentifiantDeCreation::analyser(id) else { return Ok(()) };
    match clients.lire(&ctx.compte_id, id.as_str()).await? {
        Some(c) => modification_permise(&c).map_err(refus_archive),
        None => Ok(()),
    }
}

/// Une fiche du compte ; absente ou d'un autre compte : `Introuvable`, à l'identique.
pub struct LireClient<'a, L: LecturesClients> {
    pub clients: &'a L,
}

impl<L: LecturesClients> LireClient<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<ClientEnLigne, ErreurApplication> {
        let Some(id) = IdentifiantDeCreation::analyser(id) else { return Err(ErreurApplication::Introuvable) };
        self.clients.lire(&ctx.compte_id, id.as_str()).await?.ok_or(ErreurApplication::Introuvable)
    }
}

/// Modifier une fiche depuis la version annoncée : appliquée seulement si c'est la version en ligne
/// (sinon conflit, avec la version en ligne : rien n'est écrasé) ; fiche absente ou d'un autre
/// compte : introuvable. Une saisie invalide est refusée avant tout, la fiche garde son contenu.
///
/// Story 3.7 : une fiche archivée ne se modifie pas (`client_archive`, avec la proposition de la
/// rétablir) ; l'archivage passe à la version suivante, donc une modification partie d'avant lui est
/// de toute façon périmée.
pub struct ModifierClient<'a, D: DepotVersionne<FicheClient> + LecturesClients> {
    pub clients: &'a D,
}

impl<D: DepotVersionne<FicheClient> + LecturesClients> ModifierClient<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, saisie: &SaisieClient) -> Result<ClientEnLigne, RefusEcriture<FicheClient>> {
        let fiche = fiche(saisie)?;
        exiger_client_courant(self.clients, ctx, id).await?;
        let v = modifier_depuis_version(self.clients, &ctx.compte_id, id, depuis, fiche).await?;
        let id = IdentifiantDeCreation::analyser(id).expect("identifiant vérifié par modifier_depuis_version");
        Ok(ClientEnLigne { id: id.as_str().to_string(), fiche: v, archive_le: None })
    }
}

/// Refus d'un retrait ou d'un rétablissement : un conflit nomme sa raison et porte la fiche en ligne
/// (version périmée, ou rien à rétablir) ; tout autre refus est une erreur d'application ordinaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusRetrait {
    Conflit { message: String, en_ligne: ClientEnLigne },
    Autre(ErreurApplication),
}

impl From<ErreurApplication> for RefusRetrait {
    fn from(e: ErreurApplication) -> Self {
        RefusRetrait::Autre(e)
    }
}

impl From<RepoError> for RefusRetrait {
    fn from(e: RepoError) -> Self {
        RefusRetrait::Autre(e.into())
    }
}

/// Le conflit d'une fiche modifiée ailleurs (même phrase que le conflit des écritures sûres, S0.12).
pub const MESSAGE_FICHE_CHANGEE: &str = "La donnée a changé entre-temps : voici la version en ligne.";

/// L'issue d'un retrait, dite par le service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueRetrait {
    Supprime,
    Archive(ClientEnLigne),
}

/// Identifiant, version (et confirmation pour un retrait) : toutes les règles non tenues listées.
fn entree(id: &str, depuis: Option<u64>, confirme: Option<bool>) -> Result<(IdentifiantDeCreation, Version), ErreurApplication> {
    let mut regles = Vec::new();
    let id = IdentifiantDeCreation::analyser(id);
    if id.is_none() {
        regles.push(MESSAGE_IDENTIFIANT.to_string());
    }
    let depuis = match depuis {
        None => {
            regles.push(MESSAGE_SANS_VERSION.into());
            None
        }
        Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
    };
    if confirme == Some(false) {
        regles.push(MESSAGE_RETRAIT_NON_CONFIRME.into());
    }
    match (id, depuis) {
        (Some(id), Some(depuis)) if regles.is_empty() => Ok((id, depuis)),
        _ => Err(ErreurApplication::Validation(regles)),
    }
}

/// Retirer un client, après confirmation, depuis la version lue (story 3.7) : **le service choisit**.
/// Cité par un document (brouillon compris, ou document émis) : archivé ; sinon supprimé avec ses
/// identifiants. Une fiche modifiée ailleurs : conflit, rien n'est fait ; absente ou d'un autre
/// compte : introuvable. Aucun appel ne supprime un client cité.
pub struct RetirerClient<'a, R: RetraitClients> {
    pub clients: &'a R,
}

impl<R: RetraitClients> RetirerClient<'_, R> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, confirme: bool) -> Result<IssueRetrait, RefusRetrait> {
        let (id, depuis) = entree(id, depuis, Some(confirme))?;
        match self.clients.retirer_si_version(&ctx.compte_id, id.as_str(), depuis).await? {
            Retrait::Supprime => Ok(IssueRetrait::Supprime),
            Retrait::Archive(c) => Ok(IssueRetrait::Archive(c)),
            Retrait::Perime(en_ligne) => Err(RefusRetrait::Conflit { message: MESSAGE_FICHE_CHANGEE.into(), en_ligne }),
            Retrait::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

/// Rétablir un client archivé, depuis la version lue (story 3.7) : il redevient courant
/// (proposition du PM). Un client courant : conflit nommé, rien n'est fait.
pub struct RetablirClient<'a, R: RetraitClients> {
    pub clients: &'a R,
}

impl<R: RetraitClients> RetablirClient<'_, R> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>) -> Result<ClientEnLigne, RefusRetrait> {
        let (id, depuis) = entree(id, depuis, None)?;
        match self.clients.retablir_si_version(&ctx.compte_id, id.as_str(), depuis).await? {
            Retablissement::Retabli(c) => Ok(c),
            Retablissement::PasArchive(en_ligne) => Err(RefusRetrait::Conflit { message: MESSAGE_PAS_ARCHIVE.into(), en_ligne }),
            Retablissement::Perime(en_ligne) => Err(RefusRetrait::Conflit { message: MESSAGE_FICHE_CHANGEE.into(), en_ligne }),
            Retablissement::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

/// Le résultat d'une recherche : les fiches trouvées (au plus `RESULTATS_MAX`), et s'il y en a
/// d'autres (« affinez »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recherche {
    pub clients: Vec<ClientEnLigne>,
    pub affinez: bool,
}

/// La phrase d'un texte cherché trop long, tirée de la borne (`RECHERCHE_MAX`).
pub fn message_recherche_longue() -> String {
    format!("Le texte cherché ne peut dépasser {RECHERCHE_MAX} caractères.")
}

/// Chercher ses clients par une partie de leur nom (story 3.5, FR-025). **Un texte vide n'est pas une
/// recherche** : c'est `ListerClients`, la liste entière, sans borne ni « affinez ». Un texte plus long
/// que la borne du nom, compté avant pliage, est refusé (`texte_trop_long`), jamais tronqué.
/// Story 3.7 : parmi les clients courants, ou, avec `archives`, parmi les archivés.
pub struct ChercherClients<'a, C: LecturesClients + RechercheClients> {
    pub clients: &'a C,
}

impl<C: LecturesClients + RechercheClients> ChercherClients<'_, C> {
    pub async fn executer(&self, ctx: &Contexte, texte: &str, archives: bool) -> Result<Recherche, ErreurApplication> {
        if texte.trim().is_empty() {
            return Ok(Recherche { clients: ListerClients { clients: self.clients }.executer(ctx, archives).await?, affinez: false });
        }
        TexteBorne::construire("le texte cherché", texte, RegleTexte { max: RECHERCHE_MAX, obligatoire: false, une_ligne: true }).map_err(|e| {
            ErreurApplication::Validation(vec![match e {
                coeur::commun::ErreurCommun::TexteTropLong { .. } => message_recherche_longue(),
                _ => "Le texte cherché tient sur une seule ligne.".to_string(),
            }])
        })?;
        let mut clients = self.clients.chercher(&ctx.compte_id, texte, RESULTATS_MAX + 1, archives).await?;
        let affinez = clients.len() > RESULTATS_MAX;
        clients.truncate(RESULTATS_MAX);
        Ok(Recherche { clients, affinez })
    }
}

// Tests : application/tests/clients.rs (quatre classes, faux adaptateur en mémoire).
