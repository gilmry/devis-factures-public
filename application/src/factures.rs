//! Brouillons de facture (story 6.2 ; FR-051). **Aucun cas d'usage neuf** : créer, lire, lister,
//! modifier et supprimer un brouillon de facture sont ceux du brouillon de devis
//! ([`crate::devis`]), sur un dépôt qui tient les tables de la facture. Ce module ne fait que dire
//! leurs refus avec les mots d'une facture (l'échéance au lieu de la validité,
//! [`domaine::factures::en_echeance`]).
//!
//! Story 6.1 : [`TransformerDevis`], le seul cas d'usage propre à la facture : un devis accepté
//! devient un brouillon de facture (même client, mêmes lignes), le devis « converti ».
use domaine::ecriture::IdentifiantDeCreation;
use domaine::factures::{en_echeance, Conversion, ConversionsDevis, MESSAGE_DEJA_CONVERTI, MESSAGE_NON_ACCEPTE};

use crate::ecriture::{RefusEcriture, MESSAGE_IDENTIFIANT};
use crate::identite::Contexte;
use crate::ErreurApplication;

/// Story 6.3 : émettre une facture, la marquer envoyée.
pub mod emission;

/// Code stable du refus « devis non accepté » (422).
pub const CODE_NON_ACCEPTE: &str = "devis_non_accepte";
/// Code stable du refus « devis déjà transformé » (422).
pub const CODE_DEJA_CONVERTI: &str = "devis_converti";
/// L'identifiant tiré par l'écran porte déjà un autre brouillon de facture (409).
pub const MESSAGE_IDENTIFIANT_PRIS: &str = "Cet identifiant porte déjà une autre facture : rechargez la page et recommencez.";

/// Story 6.1 : transformer un devis accepté en brouillon de facture, sous l'identifiant tiré par
/// l'écran. Rejouée avec le même identifiant (double appui, réponse perdue), elle rend le même
/// brouillon ; un devis non accepté, ou déjà transformé sous un autre identifiant, est refusé nommé ;
/// le devis d'un autre compte répond comme un devis absent.
pub struct TransformerDevis<'a, C: ConversionsDevis> {
    pub conversions: &'a C,
}

impl<C: ConversionsDevis> TransformerDevis<'_, C> {
    pub async fn executer(&self, ctx: &Contexte, devis: &str, facture: &str) -> Result<String, ErreurApplication> {
        let facture = IdentifiantDeCreation::analyser(facture).ok_or_else(|| ErreurApplication::Validation(vec![MESSAGE_IDENTIFIANT.into()]))?;
        let Some(devis) = IdentifiantDeCreation::analyser(devis) else { return Err(ErreurApplication::Introuvable) };
        match self.conversions.convertir(&ctx.compte_id, devis.as_str(), facture.as_str()).await? {
            Conversion::Convertie => Ok(facture.as_str().to_string()),
            Conversion::DejaConvertie(ne) if ne == facture.as_str() => Ok(ne),
            Conversion::DejaConvertie(_) => Err(ErreurApplication::Refusee { code: CODE_DEJA_CONVERTI, message: MESSAGE_DEJA_CONVERTI.into() }),
            Conversion::Refusee(_) => Err(ErreurApplication::Refusee { code: CODE_NON_ACCEPTE, message: MESSAGE_NON_ACCEPTE.into() }),
            Conversion::IdentifiantPris => Err(ErreurApplication::Conflit(MESSAGE_IDENTIFIANT_PRIS.into())),
            Conversion::Absent => Err(ErreurApplication::Introuvable),
        }
    }
}

/// Un refus d'un cas d'usage du brouillon, dit pour une facture.
pub fn pour_une_facture<T>(r: RefusEcriture<T>) -> RefusEcriture<T> {
    match r {
        RefusEcriture::Autre(e) => RefusEcriture::Autre(erreur_de_facture(e)),
        conflit => conflit,
    }
}

/// Une erreur d'un cas d'usage du brouillon, dite pour une facture.
pub fn erreur_de_facture(e: ErreurApplication) -> ErreurApplication {
    match e {
        ErreurApplication::Validation(v) => ErreurApplication::Validation(en_echeance(v)),
        autre => autre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domaine::devis::MESSAGE_VALIDITE;
    use domaine::factures::MESSAGE_ECHEANCE;

    #[test] // @negative — le refus de la date se dit « échéance » ; les autres erreurs passent telles quelles
    fn refus_dit_pour_une_facture() {
        let r: RefusEcriture<()> = RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_VALIDITE.into()]));
        match pour_une_facture(r) {
            RefusEcriture::Autre(ErreurApplication::Validation(v)) => assert_eq!(v, vec![MESSAGE_ECHEANCE.to_string()]),
            _ => panic!("refus attendu"),
        }
        assert!(matches!(erreur_de_facture(ErreurApplication::Introuvable), ErreurApplication::Introuvable));
    }
}
