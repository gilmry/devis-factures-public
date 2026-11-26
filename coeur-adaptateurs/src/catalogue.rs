//! Le catalogue des profils **livrés**, embarqués dans le programme à la compilation (ADR-016,
//! point 9) et validés au chargement : un profil mal formé est un refus nommé, le service refuse de
//! démarrer. **La fixture France n'y est pas** : elle vit dans `profils/fixtures/` et seuls les
//! tests la chargent (`CatalogueEmbarque::depuis_textes`). Le lecteur et la validation sont dans le
//! cœur ; cet adaptateur ne fait qu'embarquer les fichiers.
use coeur::profil::{CatalogueProfils, ErreurProfil, Profil};

/// Les profils livrés : (chemin depuis la racine du dépôt, contenu). Un profil ajouté au
/// catalogue s'ajoute ici, et seulement ici ; `verify` refuse une fixture dans cette liste.
pub const PROFILS_LIVRES: &[(&str, &str)] = &[("profils/ne.toml", include_str!("../../profils/ne.toml"))];

#[derive(Debug, Clone)]
pub struct CatalogueEmbarque {
    profils: Vec<Profil>,
}

impl CatalogueEmbarque {
    /// Le catalogue du programme livré.
    pub fn livre() -> Result<Self, ErreurProfil> {
        Self::depuis_textes(PROFILS_LIVRES)
    }

    /// Un catalogue fait des textes donnés (chemin, contenu) : sert aux tests, qui y ajoutent la
    /// fixture. Le nom du fichier doit être le code du pays, en minuscules.
    pub fn depuis_textes(textes: &[(&str, &str)]) -> Result<Self, ErreurProfil> {
        let mut profils: Vec<Profil> = Vec::new();
        for (chemin, texte) in textes {
            let p = Profil::depuis_texte(texte)?;
            let attendu = format!("{}.toml", p.code().to_ascii_lowercase());
            if !chemin.ends_with(&format!("/{attendu}")) && *chemin != attendu {
                return Err(ErreurProfil { profil: p.code().into(), endroit: (*chemin).into(), motif: format!("le fichier d'un profil se nomme {attendu}") });
            }
            if profils.iter().any(|q| q.code() == p.code()) {
                return Err(ErreurProfil { profil: p.code().into(), endroit: (*chemin).into(), motif: "profil en double dans le catalogue".into() });
            }
            profils.push(p);
        }
        Ok(Self { profils })
    }
}

impl CatalogueProfils for CatalogueEmbarque {
    fn codes(&self) -> Vec<&str> {
        self.profils.iter().map(Profil::code).collect()
    }
    fn profil(&self, code: &str) -> Option<&Profil> {
        self.profils.iter().find(|p| p.code() == code)
    }
}
