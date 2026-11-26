//! Story 6.8 — tenir le registre des avoirs (P13 `registre_avoirs` ; G4, G7) : sur la période
//! choisie, une ligne par avoir émis du compte, les colonnes du profil du pays de l'entreprise dans
//! son ordre, tirées des instantanés seuls ; l'export structuré (CSV) et imprimable (PDF, par le
//! moteur de 5.1) portent les mêmes cases. Un profil qui n'exige pas de registre ne le propose pas.
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use domaine::registre_avoirs::{periode, registre, registre_avoirs, DepotRegistreAvoirs, Registre, RenduRegistre, MESSAGE_NON_EXIGE};
use domaine::reglage::DepotReglages;

use crate::identite::Contexte;
use crate::ErreurApplication;

/// Code stable du refus : le profil n'exige pas de registre des avoirs (422).
pub const CODE_NON_EXIGE: &str = "registre_non_exige";

/// Lire le registre des avoirs du compte sur une période.
pub struct LireRegistreAvoirs<'a, C, R, D> {
    pub catalogue: &'a C,
    pub reglages: &'a R,
    pub avoirs: &'a D,
    /// La date à laquelle les colonnes du profil se lisent (aujourd'hui).
    pub date: DateCalendaire,
}

impl<C: CatalogueProfils, R: DepotReglages, D: DepotRegistreAvoirs> LireRegistreAvoirs<'_, C, R, D> {
    /// Le registre ; le profil n'en exige pas (ou aucun pays choisi) : `exige` faux, rien d'autre.
    pub async fn executer(&self, ctx: &Contexte, du: Option<&str>, au: Option<&str>) -> Result<Registre, ErreurApplication> {
        let (d, a) = periode(du, au).map_err(|m| ErreurApplication::Validation(vec![m]))?;
        let non_exige = Registre { exige: false, du: d.to_string(), au: a.to_string(), colonnes: Vec::new(), lignes: Vec::new() };
        let Some(fiscal) = self.reglages.lire(&ctx.compte_id).await?.and_then(|r| r.donnee) else { return Ok(non_exige) };
        let profil = self.catalogue.profil(fiscal.pays()).ok_or_else(|| ErreurApplication::Depot(format!("profil « {} » absent du catalogue", fiscal.pays())))?;
        let Some(colonnes) = registre_avoirs(profil, self.date).map_err(|e| ErreurApplication::Depot(e.to_string()))? else { return Ok(non_exige) };
        let avoirs = self.avoirs.avoirs(&ctx.compte_id, d, a).await?;
        Ok(registre(&d.to_string(), &a.to_string(), &colonnes, &avoirs))
    }
}

/// L'export d'un registre que le profil n'exige pas : refusé (422).
pub fn exportable(r: &Registre) -> Result<(), ErreurApplication> {
    if r.exige { Ok(()) } else { Err(ErreurApplication::Refusee { code: CODE_NON_EXIGE, message: MESSAGE_NON_EXIGE.into() }) }
}

/// Le registre en PDF, par le moteur de rendu ; une erreur du moteur : 500 nommée.
pub async fn imprimable<Z: RenduRegistre>(rendu: &Z, r: &Registre) -> Result<Vec<u8>, ErreurApplication> {
    rendu.rendre_registre(r).await.map_err(|e| ErreurApplication::Depot(format!("rendu du registre : {}", e.0)))
}
