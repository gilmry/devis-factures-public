//! Stories 6.5 et 6.4 — corriger une facture émise par un avoir, l'annuler par l'avoir du reste
//! (G2 ; ADR-016, P13 ; 6.12 : plafond).
//!
//! L'écran dit les lignes de la facture et la quantité à créditer (ou « tout le reste », 6.4) et le
//! motif ; tout le reste vient de la facture telle que son instantané l'a figée : client, émetteur,
//! régime, prix, traitements. Le profil est celui qui a scellé la facture (son code, dans
//! l'instantané). L'avertissement de 6.10 est relu de sa trace (sujet : l'identifiant de l'avoir,
//! tiré par l'écran — la demande est rejouable). Le cœur contrôle contenu, motif et plafond **sous le
//! verrou de la facture**, avec ses avoirs relus sous ce verrou, puis scelle. Un refus : rien n'est
//! émis, aucune référence consommée.
use coeur::commun::Identifiant;
use coeur::emission::numerotation::{prefixe_de_serie, serie_reglee};
use coeur::emission::{reste_a_crediter, sceller_avoir, DemandeAvoir, IdentiteCoeur, RefusEmission, Scellement, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::avertissement::DepotAvertissements;
use domaine::avoirs::{valider, AvoirLu, DepotAvoirs, FactureACorriger, FacturePourAvoir, IssueAvoir, LigneCreditee, SaisieAvoir, MESSAGE_ANNULEE, MESSAGE_IDENTIFIANT, MESSAGE_PAS_EMISE};
use domaine::emission::{DocumentEmis, HorlogeCalendaire};
use domaine::logo::DepotLogos;
use domaine::numerotation::DepotNumerotation;

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Code stable du refus d'un avoir sur un brouillon (422).
pub const CODE_PAS_EMISE: &str = "facture_non_emise";
/// Code stable du refus d'un avoir sur une facture déjà annulée (422).
pub const CODE_ANNULEE: &str = "facture_annulee";

/// Ce que l'émission d'un avoir rend.
#[derive(Debug)]
pub enum ErreurAvoir {
    /// Le cœur refuse (contenu, motif, plafond, avertissement…) : la cause nommée.
    Refusee(RefusEmission),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurAvoir {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurAvoir {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

/// L'avoir émis (ou rejoué) : son identifiant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvoirEmis {
    Emis(DocumentEmis),
    Rejoue(AvoirLu),
}

impl AvoirEmis {
    pub fn id(&self) -> String {
        match self {
            Self::Emis(d) => d.id().as_str().to_string(),
            Self::Rejoue(a) => a.id.clone(),
        }
    }
}

/// Ce que l'on crédite : des lignes choisies (6.5), ou tout ce qui reste (6.4, l'annulation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credit {
    Lignes(SaisieAvoir),
    /// L'annulation : tout le reste, lu sous le verrou de la facture.
    Reste { motif: Option<String> },
}

/// L'identifiant d'avoir tiré par l'écran, vérifié (un UUID ; sinon 400).
pub fn identifiant_avoir(avoir: &str) -> Result<String, ErreurApplication> {
    Identifiant::analyser(avoir).map(|i| i.as_str().to_string()).map_err(|_| ErreurApplication::Validation(vec!["L'identifiant de l'avoir doit être un UUID.".into()]))
}

/// La règle des avoirs (P13) du profil qui a scellé la facture, à la date `date` (lecture : `None` si
/// le profil manque au catalogue ou si sa forme est inconnue).
pub fn regle_de<C: CatalogueProfils>(catalogue: &C, f: &FactureACorriger, date: coeur::commun::DateCalendaire) -> Option<coeur::emission::RegleAvoir> {
    catalogue.profil(&f.profil).and_then(|p| coeur::emission::regle_avoir(p, date).ok())
}

/// 6.8 : le profil de la facture exige-t-il le registre des avoirs (le lien n'est proposé que là) ?
pub fn registre_exige<C: CatalogueProfils>(catalogue: &C, f: &FactureACorriger, date: coeur::commun::DateCalendaire) -> bool {
    catalogue.profil(&f.profil).is_some_and(|p| matches!(coeur::emission::registre_avoirs(p, date), Ok(Some(_))))
}

/// La facture `id` à corriger (absente : 404 ; brouillon : 422).
pub async fn facture_a_corriger<V: DepotAvoirs>(avoirs: &V, ctx: &Contexte, id: &str) -> Result<Box<FactureACorriger>, ErreurApplication> {
    if Identifiant::analyser(id).is_err() {
        return Err(ErreurApplication::Introuvable);
    }
    match avoirs.facture(&ctx.compte_id, id).await? {
        None => Err(ErreurApplication::Introuvable),
        Some(FacturePourAvoir::Brouillon) => Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, message: MESSAGE_PAS_EMISE.into() }),
        Some(FacturePourAvoir::Emise(f)) => Ok(f),
    }
}

/// Lire les avoirs d'une facture (un brouillon : aucun, sans erreur ; absente : 404).
pub struct LireAvoirs<'a, V> {
    pub avoirs: &'a V,
}

impl<V: DepotAvoirs> LireAvoirs<'_, V> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<Option<Box<FactureACorriger>>, ErreurApplication> {
        match facture_a_corriger(self.avoirs, ctx, id).await {
            Ok(f) => Ok(Some(f)),
            Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// Émettre un avoir sur la facture `id`, sous l'identifiant `avoir` tiré par l'écran.
pub struct EmettreAvoir<'a, C, H, V, A, N, L> {
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub avoirs: &'a V,
    pub avertissements: &'a A,
    pub numerotations: &'a N,
    pub logos: &'a L,
    pub coeur: &'a IdentiteCoeur,
}

fn profil_de<'c, C: CatalogueProfils>(catalogue: &'c C, code: &str) -> Result<&'c Profil, ErreurApplication> {
    catalogue.profil(code).ok_or_else(|| ErreurApplication::Depot(format!("profil « {code} » absent du catalogue")))
}

impl<C, H, V, A, N, L> EmettreAvoir<'_, C, H, V, A, N, L>
where
    C: CatalogueProfils,
    H: HorlogeCalendaire,
    V: DepotAvoirs,
    A: DepotAvertissements,
    N: DepotNumerotation,
    L: DepotLogos,
{
    pub async fn executer(&self, ctx: &Contexte, id: &str, avoir: &str, credit: &Credit) -> Result<AvoirEmis, ErreurAvoir> {
        let compte = ctx.compte_id.as_str();
        let avoir_id = Identifiant::analyser(&identifiant_avoir(avoir)?).map_err(|_| ErreurApplication::Introuvable)?;
        let (lignes, motif) = match credit {
            Credit::Lignes(s) => {
                let (l, m) = valider(s).map_err(ErreurApplication::Validation)?;
                (Some(l), m)
            }
            Credit::Reste { motif } => {
                let (_, m) = valider(&SaisieAvoir { lignes: vec![(0, "1".into())], motif: motif.clone() }).map_err(ErreurApplication::Validation)?;
                (None, m)
            }
        };
        let f = facture_a_corriger(self.avoirs, ctx, id).await?;
        if let Some(deja) = f.avoirs.iter().find(|a| a.id == avoir_id.as_str()) {
            return Ok(AvoirEmis::Rejoue(deja.clone()));
        }
        if f.annulee() {
            return Err(ErreurApplication::Refusee { code: CODE_ANNULEE, message: MESSAGE_ANNULEE.into() }.into());
        }
        let profil = profil_de(self.catalogue, &f.profil)?;
        let maintenant = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?;
        let prefixe = self.numerotations.lire(compte).await?.donnee.prefixe(TypeDocument::Avoir).map(str::to_string);
        let serie = serie_reglee(profil, TypeDocument::Avoir, maintenant.date, prefixe.as_deref()).map_err(ErreurAvoir::Refusee)?;
        let prefixe = prefixe_de_serie(&serie).map(str::to_string);
        // 6.10 : le texte montré pour cet avoir, relu de sa trace (jamais de l'écran).
        let vu = self.avertissements.lire(compte, avoir_id.as_str()).await?;
        let logo = self.logos.lire(compte).await?;
        let empreinte_logo = logo.as_ref().map(|l| l.empreinte.clone());
        let mut horloge_en_faute = None;
        let issue = self
            .avoirs
            .emettre(compte, id, avoir_id.as_str(), &serie, logo.as_ref(), |rang_suivant, sous_verrou: &FactureACorriger| {
                let date = match self.horloge.date_d_emission(profil) {
                    Ok(d) => d,
                    Err(e) => {
                        horloge_en_faute = Some(e.clone());
                        return Err(RefusEmission::Profil(format!("horloge : {e}")));
                    }
                };
                let anterieurs = sous_verrou.anterieurs();
                let lignes: Vec<LigneCreditee> = lignes.clone().unwrap_or_else(|| reste_a_crediter(&sous_verrou.origine, &anterieurs));
                let demande = DemandeAvoir { origine: sous_verrou.origine.clone(), anterieurs, motif: motif.clone(), lignes, logo: empreinte_logo.clone() };
                sceller_avoir(profil, &demande, vu.clone(), &Scellement { id: avoir_id.clone(), date, rang_suivant, coeur: self.coeur.clone(), prefixe: prefixe.clone() })
            })
            .await?;
        if let Some(e) = horloge_en_faute {
            return Err(ErreurApplication::Depot(format!("horloge : {e}")).into());
        }
        match issue {
            IssueAvoir::Emis(d) => Ok(AvoirEmis::Emis(d)),
            IssueAvoir::Rejoue(a) => Ok(AvoirEmis::Rejoue(a)),
            IssueAvoir::Refuse(r) => Err(ErreurAvoir::Refusee(r)),
            IssueAvoir::IdentifiantPris => Err(ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]).into()),
            IssueAvoir::Brouillon => Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, message: MESSAGE_PAS_EMISE.into() }.into()),
            IssueAvoir::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

/// La version à remettre d'un avoir de la facture `id` : le même rendu et les mêmes contrôles que
/// la facture (6.11 ; émis, vrai PDF, borne de taille) ; un avoir d'une autre facture : introuvable.
pub struct ObtenirFichierAvoir<'a, V, D, R> {
    pub avoirs: &'a V,
    pub documents: &'a D,
    pub rendu: &'a R,
    pub octets_max: usize,
}

impl<V: DepotAvoirs, D: domaine::rendu::DocumentsARemettre, R: domaine::rendu::RenduDocument> ObtenirFichierAvoir<'_, V, D, R> {
    pub async fn executer(&self, ctx: &Contexte, id: &str, avoir: &str) -> Result<crate::rendu::Fichier, crate::rendu::ErreurFichier> {
        let f = match facture_a_corriger(self.avoirs, ctx, id).await {
            Ok(f) => f,
            Err(ErreurApplication::Refusee { code: CODE_PAS_EMISE, .. }) => return Err(ErreurApplication::Introuvable.into()),
            Err(e) => return Err(e.into()),
        };
        let Ok(avoir) = Identifiant::analyser(avoir) else { return Err(ErreurApplication::Introuvable.into()) };
        if !f.avoirs.iter().any(|a| a.id == avoir.as_str()) {
            return Err(ErreurApplication::Introuvable.into());
        }
        let document = self.documents.document(&ctx.compte_id, avoir.as_str()).await?.ok_or(ErreurApplication::Introuvable)?;
        crate::rendu::fabriquer(self.rendu, &document, self.octets_max).await
    }
}
