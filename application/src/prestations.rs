//! Cas d'usage des prestations habituelles (story 4.13, FR-081) : créer (identifiant tiré par l'écran,
//! rejouable), lister et chercher, lire, modifier et supprimer (depuis une version), et **ajouter une
//! prestation à un brouillon** (`AjouterPrestation`). Tout cas d'usage reçoit le [`Contexte`] en premier
//! argument : le compte est celui de la session. « Introuvable » couvre à l'identique une prestation
//! (ou un brouillon) qui n'existe pas et celle d'un autre compte (PRO1). La règle du compte (monnaie,
//! traitements, natures) est posée par l'appelant, lue du profil à la date du jour. Écrit à neuf.
use coeur::commun::{RegleTexte, TexteBorne};
use domaine::devis::{BrouillonDeDevis, BrouillonEnLigne, LecturesDevis, RegleDeSaisie};
use domaine::ecriture::{DepotVersionne, IdentifiantDeCreation};
use domaine::prestations::{ligne_copiee, LecturesPrestations, Prestation, PrestationEnLigne, SaisiePrestation, SuppressionPrestation, SuppressionPrestations, RECHERCHE_MAX, RESULTATS_MAX};
use domaine::version::Version;

use crate::ecriture::{creer_rejouable, modifier_depuis_version, RefusEcriture, MESSAGE_IDENTIFIANT, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

fn prestation(s: &SaisiePrestation, regle: Option<&RegleDeSaisie>) -> Result<Prestation, ErreurApplication> {
    Prestation::selon(s, regle).map_err(ErreurApplication::Validation)
}

fn en_ligne(id: &str, v: domaine::ecriture::Versionnee<Prestation>) -> PrestationEnLigne {
    let id = IdentifiantDeCreation::analyser(id).expect("identifiant vérifié par l'écriture");
    PrestationEnLigne { id: id.as_str().to_string(), prestation: v }
}

/// La version de départ annoncée : obligatoire, entière, positive.
fn version_de(depuis: Option<u64>) -> Result<Version, ErreurApplication> {
    match depuis {
        None => Err(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()])),
        Some(v) => Version::depuis(v).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_VERSION.into()])),
    }
}

/// Créer une prestation sous l'identifiant tiré par l'écran ; rejouée à l'identique, elle ne crée rien
/// de plus ; le même identifiant avec un autre contenu est un conflit, jamais un écrasement.
pub struct CreerPrestation<'a, D: DepotVersionne<Prestation>> {
    pub prestations: &'a D,
    pub regle: Option<RegleDeSaisie>,
}

impl<D: DepotVersionne<Prestation>> CreerPrestation<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, saisie: &SaisiePrestation) -> Result<PrestationEnLigne, RefusEcriture<Prestation>> {
        let p = prestation(saisie, self.regle.as_ref())?;
        let v = creer_rejouable(self.prestations, &ctx.compte_id, id, p).await?;
        Ok(en_ligne(id, v))
    }
}

/// Une prestation du compte ; absente ou d'un autre compte : `Introuvable`, à l'identique.
pub struct LirePrestation<'a, L: LecturesPrestations> {
    pub prestations: &'a L,
}

impl<L: LecturesPrestations> LirePrestation<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<PrestationEnLigne, ErreurApplication> {
        let Some(id) = IdentifiantDeCreation::analyser(id) else { return Err(ErreurApplication::Introuvable) };
        self.prestations.lire(&ctx.compte_id, id.as_str()).await?.ok_or(ErreurApplication::Introuvable)
    }
}

/// Le résultat d'une liste ou d'une recherche, et s'il y a d'autres prestations (« affinez »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Liste {
    pub prestations: Vec<PrestationEnLigne>,
    pub affinez: bool,
}

/// Lister ses prestations, ou les chercher par une partie de leur désignation (même pliage que 3.5).
/// Un texte vide n'est pas une recherche (la liste entière) ; trop long, il est refusé, jamais tronqué.
pub struct ChercherPrestations<'a, L: LecturesPrestations> {
    pub prestations: &'a L,
}

impl<L: LecturesPrestations> ChercherPrestations<'_, L> {
    pub async fn executer(&self, ctx: &Contexte, texte: &str) -> Result<Liste, ErreurApplication> {
        if texte.trim().is_empty() {
            return Ok(Liste { prestations: self.prestations.lister(&ctx.compte_id).await?, affinez: false });
        }
        TexteBorne::construire("le texte cherché", texte, RegleTexte { max: RECHERCHE_MAX, obligatoire: false, une_ligne: true }).map_err(|e| {
            ErreurApplication::Validation(vec![match e {
                coeur::commun::ErreurCommun::TexteTropLong { .. } => format!("Le texte cherché ne peut dépasser {RECHERCHE_MAX} caractères."),
                _ => "Le texte cherché tient sur une seule ligne.".to_string(),
            }])
        })?;
        let mut prestations = self.prestations.chercher(&ctx.compte_id, texte, RESULTATS_MAX + 1).await?;
        let affinez = prestations.len() > RESULTATS_MAX;
        prestations.truncate(RESULTATS_MAX);
        Ok(Liste { prestations, affinez })
    }
}

/// Modifier une prestation depuis la version annoncée ; aucune ligne qui l'a reprise ne change.
pub struct ModifierPrestation<'a, D: DepotVersionne<Prestation>> {
    pub prestations: &'a D,
    pub regle: Option<RegleDeSaisie>,
}

impl<D: DepotVersionne<Prestation>> ModifierPrestation<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, saisie: &SaisiePrestation) -> Result<PrestationEnLigne, RefusEcriture<Prestation>> {
        let p = prestation(saisie, self.regle.as_ref())?;
        let v = modifier_depuis_version(self.prestations, &ctx.compte_id, id, depuis, p).await?;
        Ok(en_ligne(id, v))
    }
}

/// Supprimer une prestation depuis la version annoncée ; aucune ligne qui l'a reprise ne change.
pub struct SupprimerPrestation<'a, D: SuppressionPrestations> {
    pub prestations: &'a D,
}

impl<D: SuppressionPrestations> SupprimerPrestation<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>) -> Result<(), RefusEcriture<Prestation>> {
        let mut regles = Vec::new();
        let id = IdentifiantDeCreation::analyser(id);
        if id.is_none() {
            regles.push(MESSAGE_IDENTIFIANT.to_string());
        }
        let depuis = version_de(depuis).map_err(|e| if let ErreurApplication::Validation(r) = e { regles.extend(r) }).ok();
        let (Some(id), Some(depuis)) = (id, depuis) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        match self.prestations.supprimer_si_version(&ctx.compte_id, id.as_str(), depuis).await? {
            SuppressionPrestation::Supprimee => Ok(()),
            SuppressionPrestation::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            SuppressionPrestation::Absente => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

/// Ce que rend l'ajout : le brouillon relu, et ce dont le professionnel est prévenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ajout {
    pub brouillon: BrouillonEnLigne,
    pub avertissements: Vec<String>,
}

/// `AjouterPrestation` : une ligne **copiée** de la prestation, avec la quantité saisie, ajoutée en fin
/// de brouillon **dans l'écriture du brouillon**, depuis la version annoncée : un double appui ou un
/// brouillon modifié ailleurs entre-temps est un conflit (409, la version en ligne), jamais une ligne
/// de trop. Brouillon ou prestation absents, ou d'un autre compte : introuvable, rien n'est écrit.
pub struct AjouterPrestation<'a, D, P>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    P: LecturesPrestations,
{
    pub devis: &'a D,
    pub prestations: &'a P,
    /// La règle du compte à la date du jour ; `None` : pays non choisi.
    pub regle: Option<RegleDeSaisie>,
}

impl<D, P> AjouterPrestation<'_, D, P>
where
    D: DepotVersionne<BrouillonDeDevis> + LecturesDevis,
    P: LecturesPrestations,
{
    pub async fn executer(&self, ctx: &Contexte, devis_id: &str, depuis: Option<u64>, prestation_id: &str, quantite: &str) -> Result<Ajout, RefusEcriture<BrouillonDeDevis>> {
        let depuis = version_de(depuis)?;
        let Some(devis_id) = IdentifiantDeCreation::analyser(devis_id) else { return Err(ErreurApplication::Introuvable.into()) };
        let Some(b) = self.devis.lire(&ctx.compte_id, devis_id.as_str()).await? else { return Err(ErreurApplication::Introuvable.into()) };
        let Some(prestation_id) = IdentifiantDeCreation::analyser(prestation_id) else { return Err(ErreurApplication::Introuvable.into()) };
        let Some(p) = self.prestations.lire(&ctx.compte_id, prestation_id.as_str()).await? else { return Err(ErreurApplication::Introuvable.into()) };
        let copie = ligne_copiee(&p.prestation.donnee, quantite, self.regle.as_ref()).map_err(ErreurApplication::Validation)?;
        if b.brouillon.version != depuis {
            return Err(RefusEcriture::Conflit(b.brouillon));
        }
        let d = &b.brouillon.donnee;
        let mut lignes = d.lignes().to_vec();
        lignes.push(copie.ligne);
        let nouveau = BrouillonDeDevis::relu(d.client().map(str::to_string), lignes, d.validite(), d.notes().map(str::to_string), d.conditions().map(str::to_string)).avec_exclusions(d.exclusions().to_vec());
        modifier_depuis_version(self.devis, &ctx.compte_id, devis_id.as_str(), Some(depuis.valeur()), nouveau).await?;
        let brouillon = self.devis.lire(&ctx.compte_id, devis_id.as_str()).await?.ok_or_else(|| ErreurApplication::Depot("brouillon écrit puis introuvable".into()))?;
        Ok(Ajout { brouillon, avertissements: copie.avertissements })
    }
}

// Tests : application/tests/prestations.rs (quatre classes, faux adaptateurs en mémoire).
