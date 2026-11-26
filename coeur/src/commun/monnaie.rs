//! Types monétaires (ADR-016, point 4) : `Monnaie` (code et nombre de décimales, **construite
//! depuis un profil seulement**) et `Montant` (entier signé d'unités mineures et sa monnaie).
//! Additionner deux monnaies différentes est un refus, jamais une conversion ; multiplier passe
//! par un intermédiaire exact et ne subit qu'un seul arrondi.
use super::arithmetique::{diviser_arrondi, puissance_de_dix};
use super::{ErreurCommun, ModeArrondi, QuantiteExacte, Taux};

/// Borne technique : 15 chiffres d'unités mineures, exacts dans un navigateur.
pub const MONTANT_MAX: i64 = 999_999_999_999_999;
/// Borne technique du nombre de décimales d'une monnaie (la norme ISO 4217 n'en connaît pas plus
/// de quatre).
pub(crate) const MONNAIE_DECIMALES_MAX: u8 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Monnaie {
    code: [u8; 3],
    decimales: u8,
}

impl Monnaie {
    /// Réservé au chargement d'un profil (module `profil`) et aux tests du cœur : aucun
    /// constructeur public à partir d'un littéral (ADR-016, point 4).
    pub(crate) fn depuis_profil(code: &str, decimales: u8) -> Result<Self, ErreurCommun> {
        let b = code.as_bytes();
        if b.len() != 3 || !b.iter().all(u8::is_ascii_uppercase) || decimales > MONNAIE_DECIMALES_MAX {
            return Err(ErreurCommun::MonnaieMalFormee);
        }
        Ok(Self { code: [b[0], b[1], b[2]], decimales })
    }

    /// Code ISO 4217 (trois lettres capitales).
    pub fn code(&self) -> &str {
        std::str::from_utf8(&self.code).unwrap_or("???")
    }

    /// Nombre de décimales, lu du profil, jamais supposé.
    pub fn decimales(&self) -> u8 {
        self.decimales
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Montant {
    unites: i64,
    monnaie: Monnaie,
}

fn borne(valeur: i128, monnaie: &Monnaie) -> Result<Montant, ErreurCommun> {
    if valeur.abs() > MONTANT_MAX as i128 {
        return Err(ErreurCommun::MontantHorsBornes);
    }
    Ok(Montant { unites: valeur as i64, monnaie: monnaie.clone() })
}

impl Montant {
    pub fn nouveau(unites_mineures: i64, monnaie: Monnaie) -> Result<Self, ErreurCommun> {
        borne(unites_mineures as i128, &monnaie)
    }

    pub fn zero(monnaie: Monnaie) -> Self {
        Self { unites: 0, monnaie }
    }

    pub fn unites_mineures(&self) -> i64 {
        self.unites
    }

    pub fn monnaie(&self) -> &Monnaie {
        &self.monnaie
    }

    fn meme_monnaie(&self, autre: &Montant) -> Result<(), ErreurCommun> {
        if self.monnaie != autre.monnaie {
            return Err(ErreurCommun::MonnaiesDifferentes {
                gauche: self.monnaie.code().to_string(),
                droite: autre.monnaie.code().to_string(),
            });
        }
        Ok(())
    }

    pub fn ajouter(&self, autre: &Montant) -> Result<Montant, ErreurCommun> {
        self.meme_monnaie(autre)?;
        borne(self.unites as i128 + autre.unites as i128, &self.monnaie)
    }

    pub fn soustraire(&self, autre: &Montant) -> Result<Montant, ErreurCommun> {
        self.meme_monnaie(autre)?;
        borne(self.unites as i128 - autre.unites as i128, &self.monnaie)
    }

    /// Somme d'une liste, toute dans `monnaie`, sur un intermédiaire large : le résultat ne dépend
    /// pas de l'ordre ; seule la borne du total est contrôlée.
    pub fn somme(monnaie: &Monnaie, montants: &[Montant]) -> Result<Montant, ErreurCommun> {
        let zero = Montant::zero(monnaie.clone());
        let mut total: i128 = 0;
        for m in montants {
            zero.meme_monnaie(m)?;
            total += m.unites as i128; // au plus ~10^15 × longueur : sans débordement en i128
        }
        borne(total, monnaie)
    }

    /// `self × quantité`, arrondi une fois à l'unité mineure.
    pub fn multiplier_quantite(&self, q: &QuantiteExacte, mode: ModeArrondi) -> Result<Montant, ErreurCommun> {
        let n = (self.unites as i128) * (q.mantisse() as i128);
        let r = diviser_arrondi(n, puissance_de_dix(q.echelle()), mode).ok_or(ErreurCommun::MontantHorsBornes)?;
        borne(r, &self.monnaie)
    }

    /// `self × taux %`, arrondi une fois à l'unité mineure.
    pub fn multiplier_taux(&self, t: &Taux, mode: ModeArrondi) -> Result<Montant, ErreurCommun> {
        let n = (self.unites as i128) * (t.mantisse() as i128);
        let r = diviser_arrondi(n, 100 * puissance_de_dix(t.echelle()), mode).ok_or(ErreurCommun::MontantHorsBornes)?;
        borne(r, &self.monnaie)
    }
}
