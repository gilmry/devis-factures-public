//! Émission générique (S0.19) : un seul cas d'usage pour tout type de document, que 4.7 (devis),
//! 6.3 (facture) et la suite emploieront. Le cœur scelle ; ce cas d'usage ne fait qu'enchaîner :
//! profil de l'émetteur (catalogue), compteur verrouillé (dépôt), date calendaire reçue de
//! l'`Horloge` **sous le verrou** (deux émissions d'une même série ne s'inversent pas autour de
//! minuit), identité du cœur. **Aucune référence n'est choisie par l'appelant** : la demande n'en
//! porte pas, elle vient du compteur. Un refus ne consomme aucune référence.
use coeur::commun::Identifiant;
use coeur::emission::numerotation::{prefixe_de_serie, serie_reglee};
use coeur::emission::{sceller_complete, Complements, DemandeEmission, DocumentEmis, IdentiteCoeur, RefusEmission, Scellement};
use domaine::avertissement::DepotAvertissements;
use coeur::profil::CatalogueProfils;
use domaine::emission::{DepotDocumentsEmis, DocumentRelu, HorlogeCalendaire};
use domaine::logo::DepotLogos;
use domaine::numerotation::DepotNumerotation;
use domaine::reglage::DepotReglages;

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Issue refusée d'une émission : un refus nommé du socle (rien n'est émis), ou une erreur
/// d'application (profil inconnu, horloge, dépôt).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurEmission {
    Refusee(RefusEmission),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurEmission {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

pub struct EmettreDocument<'a, D, H, C, L> {
    pub documents: &'a D,
    pub horloge: &'a H,
    pub catalogue: &'a C,
    pub coeur: &'a IdentiteCoeur,
    /// Le logo de l'entreprise (S4) : celui du jour est figé avec le document.
    pub logos: &'a L,
}

impl<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos> EmettreDocument<'_, D, H, C, L> {
    /// Émet `demande` pour le compte du contexte, sous le profil `profil` de l'émetteur, avec
    /// l'identifiant `id` tiré par le service.
    pub async fn executer(&self, ctx: &Contexte, profil: &str, id: &Identifiant, demande: &DemandeEmission) -> Result<DocumentEmis, ErreurEmission> {
        self.executer_regle(ctx, profil, None, id, demande).await
    }

    /// Story 2.3 : la même émission, sous le préfixe que le professionnel a réglé pour ce type
    /// (`None` : la forme du socle). Le préfixe nomme la série ; le dépôt vérifie, **sous le verrou
    /// du compteur**, que c'est encore le réglage en ligne (sinon refus, rien n'est consommé).
    pub async fn executer_regle(&self, ctx: &Contexte, profil: &str, prefixe: Option<&str>, id: &Identifiant, demande: &DemandeEmission) -> Result<DocumentEmis, ErreurEmission> {
        self.executer_complete(ctx, profil, prefixe, id, demande, &Complements::default()).await
    }

    /// Story 6.10 : la même émission, avec ce que le service ajoute à la demande (l'avertissement
    /// montré, relu de sa trace ; ce que l'émetteur a écrit). Sans avertissement, une facture d'un
    /// profil « requis, non raccordé » est refusée par le cœur : c'est le cas de `executer`.
    pub async fn executer_complete(
        &self,
        ctx: &Contexte,
        profil: &str,
        prefixe: Option<&str>,
        id: &Identifiant,
        demande: &DemandeEmission,
        complements: &Complements,
    ) -> Result<DocumentEmis, ErreurEmission> {
        let profil = self
            .catalogue
            .profil(profil)
            .ok_or_else(|| ErreurApplication::Validation(vec![format!("Profil inconnu du catalogue : « {profil} ».")]))?;
        // La série se lit à la date du jour : le cœur la relit à la date d'émission, sous le verrou,
        // et le dépôt refuse un numéro qui ne suit pas la série verrouillée.
        let maintenant = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?;
        let serie = serie_reglee(profil, demande.type_document, maintenant.date, prefixe).map_err(ErreurEmission::Refusee)?;
        let prefixe = prefixe_de_serie(&serie).map(str::to_string);
        // Story S4 : le logo du jour, figé avec le document et cité par son empreinte dans
        // l'instantané. Sans logo, le document n'en porte pas, et n'en portera jamais.
        let logo = self.logos.lire(&ctx.compte_id).await.map_err(ErreurApplication::from)?;
        let mut demande = demande.clone();
        demande.logo = logo.as_ref().map(|l| l.empreinte.clone());
        let demande = &demande;
        let mut horloge_en_faute = None;
        let issue = self
            .documents
            .emettre(&ctx.compte_id, &serie, logo.as_ref(), |rang_suivant| {
                let date = match self.horloge.date_d_emission(profil) {
                    Ok(d) => d,
                    Err(e) => {
                        horloge_en_faute = Some(e.clone());
                        return Err(RefusEmission::Profil(format!("horloge : {e}")));
                    }
                };
                sceller_complete(profil, demande, complements, &Scellement { id: id.clone(), date, rang_suivant, coeur: self.coeur.clone(), prefixe: prefixe.clone() })
            })
            .await
            .map_err(ErreurApplication::from)?;
        match (issue, horloge_en_faute) {
            (_, Some(e)) => Err(ErreurApplication::Depot(format!("horloge : {e}")).into()),
            (Ok(doc), None) => Ok(doc),
            (Err(refus), None) => Err(ErreurEmission::Refusee(refus)),
        }
    }
}

pub const MESSAGE_SANS_PAYS: &str = "le pays et le régime de l'émetteur ne sont pas choisis";

/// Émettre pour l'entreprise du compte (écart E85 de la fusion du Sprint 3, branché avec 2.3) : le
/// profil est celui du **pays de l'entreprise**, le régime et les déclarations sont les siens (table
/// 0201, lus au moment d'émettre ; l'appelant ne les choisit pas), le préfixe est celui du réglage de
/// la numérotation pour ce type. Sans pays ni régime : refus nommé, aucune référence consommée.
pub struct EmettrePourLEntreprise<'a, D, H, C, L, R, N> {
    pub emission: EmettreDocument<'a, D, H, C, L>,
    pub reglages: &'a R,
    pub numerotations: &'a N,
}

impl<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos, R: DepotReglages, N: DepotNumerotation> EmettrePourLEntreprise<'_, D, H, C, L, R, N> {
    pub async fn executer(&self, ctx: &Contexte, id: &Identifiant, demande: &DemandeEmission) -> Result<DocumentEmis, ErreurEmission> {
        self.executer_complete(ctx, id, demande, &Complements::default()).await
    }

    /// Story 6.10 : émettre le document `sujet` **après** l'avertissement : le texte montré est relu
    /// de sa trace (écrite par le service quand il l'a montré, jamais par l'écran) et donné au cœur,
    /// qui le compare au texte du jour. Jamais montré : le cœur refuse (appel direct), rien n'est émis.
    pub async fn executer_avertie<A: DepotAvertissements>(
        &self,
        ctx: &Contexte,
        id: &Identifiant,
        demande: &DemandeEmission,
        avertissements: &A,
        sujet: &str,
        complements: &Complements,
    ) -> Result<DocumentEmis, ErreurEmission> {
        let mut c = complements.clone();
        c.avertissement_vu = avertissements.lire(&ctx.compte_id, sujet).await.map_err(ErreurApplication::from)?;
        self.executer_complete(ctx, id, demande, &c).await
    }

    async fn executer_complete(&self, ctx: &Contexte, id: &Identifiant, demande: &DemandeEmission, complements: &Complements) -> Result<DocumentEmis, ErreurEmission> {
        let Some(fiscal) = self.reglages.lire(&ctx.compte_id).await.map_err(ErreurApplication::from)?.and_then(|r| r.donnee) else {
            return Err(ErreurEmission::Refusee(RefusEmission::Incomplet(MESSAGE_SANS_PAYS.into())));
        };
        let mut demande = demande.clone();
        demande.parties.regime = fiscal.regime().to_string();
        demande.parties.declarations_emetteur = fiscal.declarations().to_vec();
        let numerotation = self.numerotations.lire(&ctx.compte_id).await.map_err(ErreurApplication::from)?;
        let prefixe = numerotation.donnee.prefixe(demande.type_document);
        self.emission.executer_complete(ctx, fiscal.pays(), prefixe, id, &demande, complements).await
    }
}

/// Relire un document émis du compte : celui d'un autre compte est introuvable, comme un absent.
pub struct LireDocumentEmis<'a, D> {
    pub documents: &'a D,
}

impl<D: DepotDocumentsEmis> LireDocumentEmis<'_, D> {
    pub async fn executer(&self, ctx: &Contexte, id: &str) -> Result<DocumentRelu, ErreurApplication> {
        if Identifiant::analyser(id).is_err() {
            return Err(ErreurApplication::Introuvable);
        }
        self.documents.lire(&ctx.compte_id, id).await?.ok_or(ErreurApplication::Introuvable)
    }
}
