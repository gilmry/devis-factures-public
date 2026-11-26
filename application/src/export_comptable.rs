//! Story 7.5 — exporter les factures d'une période pour son comptable (FR-063 ; ADR-020). Le cas
//! d'usage : la période est lue **avant** toute lecture (refus nommé, jamais tronquée) ; les
//! documents de la période sont lus dans **une seule transaction de lecture** (port
//! `DocumentsDeLaPeriode`) ; chaque document donne une ligne, tirée de ce que son instantané porte,
//! sauf l'état de paiement, déduit à la date de l'export (l'exception nommée de FR-063) ; le fichier
//! présentable de chaque document est refait par le **même rendu** que 5.1 (`rendu::fabriquer`),
//! après la lecture, hors de la transaction. Un document dont le fichier ne peut pas être fabriqué
//! (attente de certification, borne dépassée, rendu en échec) garde sa ligne, sans fichier, avec son
//! motif (les motifs de la copie, 1.5).
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use domaine::copie::{nom_unique, DOSSIER_DOCUMENTS, MOTIF_NON_EMIS, MOTIF_RENDU_EN_ECHEC, MOTIF_TROP_LOURD};
use domaine::emission::HorlogeCalendaire;
use domaine::export_comptable::{nom_de_l_archive, DocumentAExporter, DocumentsDeLaPeriode, LigneExport, Periode, TYPES_EXPORTES};
use domaine::rendu::{DocumentARemettre, RenduDocument};
use domaine::Clock;

use crate::identite::Contexte;
use crate::rendu::{fabriquer, ErreurFichier};
use crate::ErreurApplication;

/// Un fichier présentable de l'export : son chemin dans l'archive et ses octets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FichierExporte {
    pub chemin: String,
    pub octets: Vec<u8>,
}

/// L'export produit : le nom de l'archive, la période, la date à laquelle vaut l'état de paiement
/// (le jour de l'export au fuseau du profil du compte, P14), l'instant de production, les lignes du
/// tableau (une par document, le plus ancien d'abord) et les fichiers présentables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportProduit {
    pub nom: String,
    pub periode: Periode,
    pub etat_au: DateCalendaire,
    pub produit_le: String,
    pub lignes: Vec<LigneExport>,
    pub fichiers: Vec<FichierExporte>,
}

/// Story 7.5 : l'export des factures et des avoirs émis par le compte connecté dans une période.
pub struct ExporterPeriode<'a, D, R, C, H, K> {
    pub documents: &'a D,
    pub rendu: &'a R,
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub clock: &'a K,
    /// Borne de taille d'un fichier présentable, en octets (celle de 5.1).
    pub octets_max: usize,
}

/// Le document à rendre, tel que 5.1 le rend : son instantané et son image figée, rien d'autre.
fn a_rendre(d: &DocumentAExporter) -> DocumentARemettre {
    DocumentARemettre { id: d.id.clone(), type_document: d.type_document.clone(), etat: d.etat_emission.clone(), reference: d.reference.clone(), instantane: d.instantane.clone(), logo: d.logo.clone() }
}

impl<D: DocumentsDeLaPeriode, R: RenduDocument, C: CatalogueProfils, H: HorlogeCalendaire, K: Clock> ExporterPeriode<'_, D, R, C, H, K> {
    pub async fn executer(&self, ctx: &Contexte, du: &str, au: &str) -> Result<ExportProduit, ErreurApplication> {
        let periode = Periode::lire(du, au).map_err(ErreurApplication::Validation)?;
        let lus = self.documents.lire(&ctx.compte_id, &periode).await?;
        let produit_le = self.clock.now();
        // Le jour de l'export au fuseau du profil du compte (P14) ; un compte sans pays : le jour en
        // temps universel (même règle que la copie, écart S11V2-E5).
        let profil = lus.pays.as_deref().and_then(|c| self.catalogue.profil(c));
        let etat_au = match profil.map(|p| self.horloge.date_d_emission(p)) {
            Some(Ok(d)) => d.date,
            Some(Err(e)) => return Err(ErreurApplication::Depot(format!("horloge : {e}"))),
            None => produit_le.get(..10).and_then(|j| DateCalendaire::analyser(j).ok()).ok_or_else(|| ErreurApplication::Depot(format!("horloge : instant illisible « {produite} »", produite = produit_le)))?,
        };
        let mut lignes = Vec::with_capacity(lus.documents.len());
        let mut fichiers = Vec::new();
        let mut pris: Vec<String> = Vec::new();
        // Seconde garde, après celle de la lecture : ni un autre type de document, ni un document
        // hors de la période n'entre dans l'export.
        for d in lus.documents.iter().filter(|d| TYPES_EXPORTES.contains(&d.type_document.as_str()) && periode.contient(&d.emis_le)) {
            let doc = a_rendre(d);
            let (octets, motif) = if !doc.est_emis() {
                (None, Some(MOTIF_NON_EMIS))
            } else {
                match fabriquer(self.rendu, &doc, self.octets_max).await {
                    Ok(f) => (Some(f.octets), None),
                    Err(ErreurFichier::TropLourd(_)) => (None, Some(MOTIF_TROP_LOURD)),
                    Err(ErreurFichier::Refusee(_)) => (None, Some(MOTIF_NON_EMIS)),
                    Err(ErreurFichier::Application(_)) => (None, Some(MOTIF_RENDU_EN_ECHEC)),
                }
            };
            let chemin = octets.map(|octets| {
                let chemin = nom_unique(&format!("{DOSSIER_DOCUMENTS}{}", doc.nom_du_fichier()), &pris);
                pris.push(chemin.clone());
                fichiers.push(FichierExporte { chemin: chemin.clone(), octets });
                chemin
            });
            lignes.push(LigneExport::de(d, chemin, motif.map(str::to_string)));
        }
        Ok(ExportProduit { nom: nom_de_l_archive(&periode), periode, etat_au, produit_le, lignes, fichiers })
    }
}
