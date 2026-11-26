//! Effacer à l'échéance (story 1.7, FR-009 ; ADR-017, point 6) : la tâche du serveur, **éteinte par
//! défaut**. Éteinte, elle ne lit ni n'écrit rien. Allumée, elle relit les comptes fermés et
//! demande, **un compte après l'autre, chacun dans sa transaction**, l'effacement de ses documents
//! échus. Rien n'est gardé en mémoire d'un passage à l'autre : arrêtée puis relancée, elle ne refait
//! rien de ce qui est fait. Un compte en échec n'arrête pas les autres ; il sera repris au passage
//! suivant.
use domaine::effacement::{EffacementsAEcheance, Interrupteur};

use crate::ErreurApplication;

/// Ce qu'un passage a fait. Des nombres seulement : aucun identifiant, aucune adresse, rien qui
/// puisse finir au journal du programme en nommant quelqu'un.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BilanPassage {
    /// La tâche était allumée. Éteinte : tout le reste est à zéro, rien n'a été lu.
    pub allumee: bool,
    pub comptes_fermes: u32,
    /// Comptes dont la transaction a échoué (rien n'y a été fait) : repris au passage suivant.
    pub comptes_en_echec: u32,
    pub documents_effaces: u32,
    pub echeances_allongees: u32,
    pub comptes_effaces: u32,
}

pub struct EffacerAEcheance<'a, E: EffacementsAEcheance> {
    pub effacements: &'a E,
    pub interrupteur: Interrupteur,
}

impl<E: EffacementsAEcheance> EffacerAEcheance<'_, E> {
    pub async fn executer(&self, maintenant: i64) -> Result<BilanPassage, ErreurApplication> {
        let mut bilan = BilanPassage { allumee: self.interrupteur.est_allumee(), ..BilanPassage::default() };
        if !bilan.allumee {
            return Ok(bilan);
        }
        for compte in self.effacements.comptes_fermes().await? {
            bilan.comptes_fermes += 1;
            match self.effacements.effacer_echus(&compte, maintenant).await {
                Ok(fait) => {
                    bilan.documents_effaces += fait.documents_effaces;
                    bilan.echeances_allongees += fait.echeances_allongees;
                    bilan.comptes_effaces += u32::from(fait.compte_efface);
                }
                Err(_) => bilan.comptes_en_echec += 1,
            }
        }
        Ok(bilan)
    }
}

// Tests : application/tests/effacement.rs (quatre classes, faux adaptateur en mémoire).
