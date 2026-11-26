//! Story 6.10 — aide commune des tests qui éprouvent l'émission générique sur la base réelle, pas
//! l'avertissement : ils émettent comme le service, **après** l'avoir montré (le texte que le profil
//! exige à la date de l'horloge, s'il en exige un). Le refus sans avertissement, et la trace en base :
//! `tests/avertissement.rs`.
#![allow(dead_code)]
use application::emission::{EmettreDocument, EmettrePourLEntreprise, ErreurEmission};
use application::identite::Contexte;
use coeur::commun::Identifiant;
use coeur::emission::{avertissement_d_emission, Complements, DemandeEmission, DocumentEmis};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::avertissement::DepotAvertissements;
use domaine::emission::{DepotDocumentsEmis, HorlogeCalendaire};
use domaine::logo::DepotLogos;
use domaine::numerotation::DepotNumerotation;
use domaine::reglage::DepotReglages;
use domaine::RepoError;

fn texte<H: HorlogeCalendaire>(h: &H, p: &Profil, dm: &DemandeEmission) -> Option<String> {
    let date = h.date_d_emission(p).ok()?.date;
    avertissement_d_emission(p, dm.type_document, date).ok().flatten().map(|t| t.texte)
}

pub async fn emettre_vu<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos>(
    cas: &EmettreDocument<'_, D, H, C, L>,
    ctx: &Contexte,
    code: &str,
    id: &Identifiant,
    dm: &DemandeEmission,
) -> Result<DocumentEmis, ErreurEmission> {
    let vu = cas.catalogue.profil(code).and_then(|p| texte(cas.horloge, p, dm));
    cas.executer_complete(ctx, code, None, id, dm, &Complements { avertissement_vu: vu, ..Default::default() }).await
}

/// Une trace « montré » d'essai qui rend toujours le même texte.
pub struct Montre(pub Option<String>);
impl DepotAvertissements for Montre {
    async fn presenter(&self, _: &str, _: &str, _: &str) -> Result<(), RepoError> {
        Ok(())
    }
    async fn lire(&self, _: &str, _: &str) -> Result<Option<String>, RepoError> {
        Ok(self.0.clone())
    }
}

pub async fn pour_vu<D: DepotDocumentsEmis, H: HorlogeCalendaire, C: CatalogueProfils, L: DepotLogos, R: DepotReglages, N: DepotNumerotation>(
    cas: &EmettrePourLEntreprise<'_, D, H, C, L, R, N>,
    ctx: &Contexte,
    id: &Identifiant,
    dm: &DemandeEmission,
) -> Result<DocumentEmis, ErreurEmission> {
    let fiscal = cas.reglages.lire(&ctx.compte_id).await.ok().flatten().and_then(|r| r.donnee);
    let vu = fiscal.and_then(|f| cas.emission.catalogue.profil(f.pays()).and_then(|p| texte(cas.emission.horloge, p, dm)));
    cas.executer_avertie(ctx, id, dm, &Montre(vu), id.as_str(), &Complements::default()).await
}
