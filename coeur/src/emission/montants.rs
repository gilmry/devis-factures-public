//! Les montants scellés d'un document (S0.19, forme de l'instantané ; story 6.5).
//!
//! Ce que l'instantané garde des montants (FR-036, G4), sous une forme que le cœur sait **écrire**
//! (texte canonique, toujours les mêmes octets) et **recevoir** relue d'un instantané (story 6.5 :
//! le plafond de l'avoir se contrôle sur les instantanés de la facture et de ses avoirs, et
//! « l'avoir du reste » se scelle par différence). Les champs sont ceux de l'instantané, dans son
//! ordre ; aucune valeur de pays.
use super::canonique::J;
use crate::calcul::{Calcul, Prelevement, Provenance};

/// La taxe d'un traitement, telle que l'instantané la garde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxeScellee {
    pub traitement: String,
    pub base: i64,
    /// Le taux, en texte décimal ; `None` : traitement sans taux.
    pub taux: Option<String>,
    pub taxe: Option<i64>,
}

/// Un prélèvement (ajouté au dû, ou retenu), tel que l'instantané le garde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrelevementScelle {
    pub id: String,
    pub libelle: String,
    pub assiette: i64,
    pub taux: Option<String>,
    pub montant: i64,
}

/// Un élément de la règle d'arrondi qui a servi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrondiScelle {
    pub element: String,
    pub valeur: String,
    /// `profil` ou `defaut_du_socle`.
    pub provenance: String,
}

/// Les montants d'un document, en unités mineures de sa monnaie.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MontantsScelles {
    pub monnaie: String,
    pub decimales: u8,
    /// Le net de chaque ligne, dans l'ordre des lignes.
    pub nets: Vec<i64>,
    pub total_hors_taxe: i64,
    pub taxes: Vec<TaxeScellee>,
    pub total_toutes_taxes: Option<i64>,
    pub ajoutes_au_du: Vec<PrelevementScelle>,
    pub total_du: Option<i64>,
    pub retenues: Vec<PrelevementScelle>,
    pub net_a_payer: Option<i64>,
    pub arrondi_especes: i64,
    pub arrondi: Vec<ArrondiScelle>,
    pub non_calcule: Vec<String>,
}

fn prelevement(p: &Prelevement) -> PrelevementScelle {
    PrelevementScelle { id: p.id.clone(), libelle: p.libelle.clone(), assiette: p.assiette.unites_mineures(), taux: p.taux.map(|x| x.to_string()), montant: p.montant.unites_mineures() }
}

impl MontantsScelles {
    /// Les montants d'un calcul du socle.
    pub fn de(calcul: &Calcul) -> Self {
        MontantsScelles {
            monnaie: calcul.monnaie().code().to_string(),
            decimales: calcul.monnaie().decimales(),
            nets: calcul.nets().iter().map(|m| m.unites_mineures()).collect(),
            total_hors_taxe: calcul.total_hors_taxe().unites_mineures(),
            taxes: calcul
                .taxes()
                .iter()
                .map(|t| TaxeScellee { traitement: t.traitement.clone(), base: t.base.unites_mineures(), taux: t.taux.map(|x| x.to_string()), taxe: t.taxe.as_ref().map(|m| m.unites_mineures()) })
                .collect(),
            total_toutes_taxes: calcul.total_toutes_taxes().map(|m| m.unites_mineures()),
            ajoutes_au_du: calcul.ajoutes_au_du().iter().map(prelevement).collect(),
            total_du: calcul.total_du().map(|m| m.unites_mineures()),
            retenues: calcul.retenues().iter().map(prelevement).collect(),
            net_a_payer: calcul.net_a_payer().map(|m| m.unites_mineures()),
            arrondi_especes: calcul.arrondi_especes().unites_mineures(),
            arrondi: calcul
                .arrondi()
                .iter()
                .map(|e| ArrondiScelle {
                    element: e.element.to_string(),
                    valeur: e.valeur.clone(),
                    provenance: match e.provenance {
                        Provenance::Profil => "profil",
                        Provenance::DefautDuSocle => "defaut_du_socle",
                    }
                    .to_string(),
                })
                .collect(),
            non_calcule: calcul.non_calcule().to_vec(),
        }
    }

    /// Le texte canonique de ces montants, tel que l'instantané l'écrit (même ordre, mêmes octets
    /// que depuis 0.1.0).
    pub(crate) fn ecrire(&self) -> J {
        let p = |p: &PrelevementScelle| {
            J::Objet(vec![
                ("id", J::texte(&p.id)),
                ("libelle", J::texte(&p.libelle)),
                ("assiette", J::Entier(p.assiette)),
                ("taux", J::option_texte(p.taux.as_deref())),
                ("montant", J::Entier(p.montant)),
            ])
        };
        J::Objet(vec![
            ("monnaie", J::texte(&self.monnaie)),
            ("decimales", J::Entier(i64::from(self.decimales))),
            ("nets", J::Liste(self.nets.iter().map(|n| J::Entier(*n)).collect())),
            ("total_hors_taxe", J::Entier(self.total_hors_taxe)),
            ("taxes", J::Liste(self.taxes.iter().map(|t| J::Objet(vec![
                ("traitement", J::texte(&t.traitement)),
                ("base", J::Entier(t.base)),
                ("taux", J::option_texte(t.taux.as_deref())),
                ("taxe", J::option_entier(t.taxe)),
            ])).collect())),
            ("total_toutes_taxes", J::option_entier(self.total_toutes_taxes)),
            ("ajoutes_au_du", J::Liste(self.ajoutes_au_du.iter().map(p).collect())),
            ("total_du", J::option_entier(self.total_du)),
            ("retenues", J::Liste(self.retenues.iter().map(p).collect())),
            ("net_a_payer", J::option_entier(self.net_a_payer)),
            ("arrondi_especes", J::Entier(self.arrondi_especes)),
            ("arrondi", J::Liste(self.arrondi.iter().map(|e| J::Objet(vec![
                ("element", J::texte(&e.element)),
                ("valeur", J::texte(&e.valeur)),
                ("provenance", J::texte(&e.provenance)),
            ])).collect())),
            ("non_calcule", J::Liste(self.non_calcule.iter().map(|s| J::texte(s)).collect())),
        ])
    }

    /// Ce que l'on paie : le net à payer attendu s'il existe (une retenue), sinon le total dû.
    pub fn attendu(&self) -> Option<i64> {
        self.net_a_payer.or(self.total_du)
    }
}
