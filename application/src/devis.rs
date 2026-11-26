//! Cas d'usage des brouillons de devis (stories 4.1 et 4.2, FR-030 et FR-031) : créer (identifiant
//! tiré par l'écran, rejouable, avec ou sans client), lire ; lister, modifier (dont rattacher un
//! client) et supprimer, chacune de ces deux écritures depuis une version connue (ADR-009). Tout
//! cas d'usage reçoit le [`Contexte`] en premier argument : le compte est celui de la session,
//! jamais celui d'une requête.
//!
//! **Un brouillon ne se rattache qu'à un client du même compte** (architecture, Couche 1) : le cas
//! d'usage lit la fiche choisie avec le compte ; absente ou d'un autre compte, c'est `Introuvable`,
//! à l'identique, et rien n'est écrit. La base le revérifie par une clé étrangère composée
//! `(compte_id, client_id)`. Écrit à neuf, sur les écritures sûres de S0.12.
//!
//! Story 3.7 : un client **archivé** ne se rattache à aucun nouveau brouillon (`client_archive`) ;
//! un brouillon qui l'avait déjà le garde, ses lignes se modifient. Un client supprimé entre la
//! lecture et l'écriture (retrait au même instant) : la base refuse l'écriture (clé étrangère),
//! le cas d'usage répond « introuvable », le brouillon reste tel qu'il était.
use domaine::clients::{rattachement_permis, LecturesClients};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis, RegleDeSaisie, SaisieBrouillon, Suppression, SuppressionDevis};
use domaine::ecriture::{DepotVersionne, IdentifiantDeCreation};
use domaine::version::Version;

use crate::ecriture::{creer_rejouable, modifier_depuis_version, RefusEcriture, MESSAGE_IDENTIFIANT, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Stories 4.4 et 4.5 : les prix se lisent dans la monnaie du compte, traitements et natures parmi
/// ceux que sa règle offre (posée par l'appelant depuis `chiffrage::regle_des_lignes`) ; sans règle
/// (pays non choisi), un prix ou un traitement sont refusés.
fn brouillon(s: &SaisieBrouillon, regle: Option<&RegleDeSaisie>) -> Result<BrouillonDeDevis, ErreurApplication> {
    BrouillonDeDevis::selon(s, regle).map_err(ErreurApplication::Validation)
}

/// Le client choisi doit être une fiche **du compte** ; sinon introuvable, comme une fiche absente.
/// Story 3.7 : et courante, sauf s'il est déjà celui du brouillon (`actuel`).
async fn client_du_compte<C: LecturesClients>(clients: &C, ctx: &Contexte, b: &BrouillonDeDevis, actuel: Option<&str>) -> Result<(), ErreurApplication> {
    match b.client() {
        None => Ok(()),
        Some(c) => {
            let fiche = clients.lire(&ctx.compte_id, c).await?.ok_or(ErreurApplication::Introuvable)?;
            rattachement_permis(&fiche, actuel == Some(c)).map_err(crate::clients::refus_archive)
        }
    }
}

/// Story 3.7 : une écriture refusée par la base alors que le client choisi a disparu entre-temps
/// (retiré au même instant) est « introuvable », comme un client absent ; rien n'a été écrit.
async fn client_disparu<T, C: LecturesClients>(clients: &C, ctx: &Contexte, b: &BrouillonDeDevis, refus: RefusEcriture<T>) -> RefusEcriture<T> {
    match (&refus, b.client()) {
        (RefusEcriture::Autre(ErreurApplication::Depot(_)), Some(c)) => match clients.lire(&ctx.compte_id, c).await {
            Ok(None) => ErreurApplication::Introuvable.into(),
            _ => refus,
        },
        _ => refus,
    }
}

/// Relit le brouillon qui vient d'être écrit, avec la fiche de son client à jour.
async fn relu<D: LecturesDevis>(devis: &D, ctx: &Contexte, id: &str) -> Result<BrouillonEnLigne, ErreurApplication> {
    devis.lire(&ctx.compte_id, id).await?.ok_or_else(|| ErreurApplication::Depot("brouillon écrit puis introuvable".into()))
}

/// Créer un brouillon sous l'identifiant tiré par l'écran, avec ou sans client (« à rattacher »).
/// Rejoué à l'identique (double appui, réponse perdue), il ne crée rien de plus.
pub struct CreerBrouillon<'a, D, C>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    C: LecturesClients,
{
    pub devis: &'a D,
    pub clients: &'a C,
    /// Stories 4.4 et 4.5 : la règle de saisie du compte ; `None` : pays non choisi.
    pub regle: Option<RegleDeSaisie>,
}

impl<D, C> CreerBrouillon<'_, D, C>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    C: LecturesClients,
{
    pub async fn executer(&self, ctx: &Contexte, id: &str, saisie: &SaisieBrouillon) -> Result<BrouillonEnLigne, RefusEcriture<BrouillonDeDevis>> {
        let b = brouillon(saisie, self.regle.as_ref())?;
        client_du_compte(self.clients, ctx, &b, None).await?;
        if let Err(r) = creer_rejouable(self.devis, &ctx.compte_id, id, b.clone()).await {
            return Err(client_disparu(self.clients, ctx, &b, r).await);
        }
        let id = IdentifiantDeCreation::analyser(id).expect("identifiant vérifié par creer_rejouable");
        Ok(relu(self.devis, ctx, id.as_str()).await?)
    }
}

/// Un brouillon du compte ; absent ou d'un autre compte : `Introuvable`, à l'identique.
pub struct LireBrouillon<'a, L: LecturesDevis> {
    pub devis: &'a L,
}

impl<L: LecturesDevis> LireBrouillon<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<BrouillonEnLigne, ErreurApplication> {
        let Some(id) = IdentifiantDeCreation::analyser(id) else { return Err(ErreurApplication::Introuvable) };
        self.devis.lire(&ctx.compte_id, id.as_str()).await?.ok_or(ErreurApplication::Introuvable)
    }
}

/// Tous les brouillons du compte, le plus récemment créé d'abord.
pub struct ListerBrouillons<'a, L: LecturesDevis> {
    pub devis: &'a L,
}

impl<L: LecturesDevis> ListerBrouillons<'_, L> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<Vec<BrouillonEnLigne>, ErreurApplication> {
        Ok(self.devis.lister(&ctx.compte_id).await?)
    }
}

/// Modifier un brouillon depuis la version annoncée (lignes ajoutées, retirées, déplacées ; client
/// choisi, changé ou rattaché à un brouillon « à rattacher ») : appliquée seulement si c'est la
/// version en ligne (sinon conflit, avec la version en ligne : rien n'est écrasé) ; brouillon absent
/// ou d'un autre compte : introuvable ; client absent ou d'un autre compte : introuvable, rien n'est
/// écrit. Une saisie invalide est refusée avant tout.
pub struct ModifierBrouillon<'a, D, C>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    C: LecturesClients,
{
    pub devis: &'a D,
    pub clients: &'a C,
    /// Stories 4.4 et 4.5 : la règle de saisie du compte ; `None` : pays non choisi.
    pub regle: Option<RegleDeSaisie>,
}

impl<D, C> ModifierBrouillon<'_, D, C>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    C: LecturesClients,
{
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, saisie: &SaisieBrouillon) -> Result<BrouillonEnLigne, RefusEcriture<BrouillonDeDevis>> {
        let b = brouillon(saisie, self.regle.as_ref())?;
        let actuel = match IdentifiantDeCreation::analyser(id) {
            Some(i) => self.devis.lire(&ctx.compte_id, i.as_str()).await?.and_then(|e| e.brouillon.donnee.client().map(str::to_string)),
            None => None,
        };
        client_du_compte(self.clients, ctx, &b, actuel.as_deref()).await?;
        if let Err(r) = modifier_depuis_version(self.devis, &ctx.compte_id, id, depuis, b.clone()).await {
            return Err(client_disparu(self.clients, ctx, &b, r).await);
        }
        let id = IdentifiantDeCreation::analyser(id).expect("identifiant vérifié par modifier_depuis_version");
        Ok(relu(self.devis, ctx, id.as_str()).await?)
    }
}

/// Supprimer un brouillon, après confirmation à l'écran, depuis la version annoncée : supprimé avec
/// ses lignes seulement si c'est la version en ligne ; modifié ailleurs entre-temps : conflit, avec la
/// version en ligne, rien n'est supprimé ; absent ou d'un autre compte : introuvable.
pub struct SupprimerBrouillon<'a, D: SuppressionDevis> {
    pub devis: &'a D,
}

impl<D: SuppressionDevis> SupprimerBrouillon<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>) -> Result<(), RefusEcriture<BrouillonDeDevis>> {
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
        let (Some(id), Some(depuis)) = (id, depuis) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        match self.devis.supprimer_si_version(&ctx.compte_id, id.as_str(), depuis).await? {
            Suppression::Supprime => Ok(()),
            Suppression::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            Suppression::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

// Tests : application/tests/devis.rs (quatre classes, faux adaptateur en mémoire).
