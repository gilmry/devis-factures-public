//! Story 7.5 — exporter les factures d'une période pour son comptable (FR-063 ; ADR-020) : une
//! lecture sous session, portée « Compte » : l'archive `export-comptable-<du>-<au>.zip` du compte
//! connecté, produite à la demande, rendue d'un bloc, jamais gardée. Le conteneur et le manifeste
//! sont ceux de la copie (1.5). La liste des colonnes du tableau est produite par le programme qui
//! produit le contrat (`openapi/export-comptable.colonnes.json`) et comparée par le gate `contrat`.
use actix_web::http::header::{self, HeaderValue};
use actix_web::{web, HttpResponse};
use adaptateurs::export_comptable::{archive_de, DocumentsDeLaPeriodeSqlx};
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::reglage::catalogue_livre;
use adaptateurs::rendu::RenduTypst;
use adaptateurs::RealClock;
use application::export_comptable::ExporterPeriode;
use application::ErreurApplication;
use serde::Deserialize;

use crate::auth::ContexteHttp;
use crate::copie::OctetsArchive;
use crate::erreurs::{reponse, Erreur};
use crate::fichier::{octets_max, BorneFichier};
use crate::AppState;

/// La période de l'export : deux dates calendaires, comprises.
#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PeriodeExportParam {
    /// Premier jour de la période (AAAA-MM-JJ), compris.
    #[param(example = "2026-11-01")]
    du: String,
    /// Dernier jour de la période (AAAA-MM-JJ), compris ; au plus 366 jours après le premier, lui compris.
    #[param(example = "2026-11-30")]
    au: String,
}

/// La liste des colonnes du tableau, telle que le contrat la garde.
pub fn colonnes_du_format() -> String {
    adaptateurs::export_comptable::colonnes_du_format()
}

#[utoipa::path(
    get, path = "/api/v1/export-comptable", operation_id = "export_comptable_obtenir", tag = "factures",
    summary = "Exporter les factures d'une période pour son comptable",
    description = "Story 7.5 : une archive ZIP des factures et des avoirs émis par le compte connecté dans la période (dates d'émission, les deux jours compris ; au plus 366 jours, jamais tronquée), produite à la demande et rendue d'un bloc (`export-comptable-<du>-<au>.zip`) : `LISEZMOI.txt` ; `documents.csv`, le tableau, une ligne par document (séparateur `;`, UTF-8, première ligne les clés des colonnes ; montants en entiers d'unités mineures tels que le document les a figés, avec le code de la monnaie et le nombre de décimales sur chaque ligne ; cellule vide pour une valeur absente, `0` pour un montant nul ; un texte saisi qui commence par un signe de formule est précédé d'une apostrophe) ; le fichier PDF de chaque document (`documents/`) ; et `manifeste.json`, écrit en dernier, qui porte la période, la liste des colonnes, chaque fichier avec sa taille et son condensé SHA-256 : une archive sans lui est incomplète. Tout vient du contenu figé à l'émission, sauf la colonne `etat_paiement`, déduite au jour de l'export des paiements notés et des avoirs émis. Une période sans document rend un export valide et vide. Les devis ne sont pas exportés. Rien d'un autre compte.",
    security(("session" = [])),
    params(PeriodeExportParam),
    responses(
        (status = 200, description = "L'archive ZIP, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsArchive = "application/zip"))),
        (status = 400, description = "Période mal formée, à l'envers ou de plus de 366 jours ; paramètre absent ou inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": [domaine::export_comptable::MESSAGE_TROP_LONGUE]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn obtenir(etat: web::Data<AppState>, ctx: ContexteHttp, q: web::Query<PeriodeExportParam>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let documents = DocumentsDeLaPeriodeSqlx { pool: etat.pool.clone() };
    let horloge = HorlogeDuFuseau::systeme();
    let cas = ExporterPeriode { documents: &documents, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &horloge, clock: &RealClock, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    let export = match cas.executer(&ctx.0, &q.du, &q.au).await {
        Ok(e) => e,
        Err(e) => return reponse(&e),
    };
    match archive_de(&export) {
        Ok(octets) => {
            // Le nom ne porte que des chiffres, des lettres ASCII et des tirets (domaine::export_comptable).
            let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", export.nom)).unwrap_or(HeaderValue::from_static("attachment"));
            HttpResponse::Ok()
                .insert_header((header::CONTENT_TYPE, HeaderValue::from_static("application/zip")))
                .insert_header((header::CONTENT_DISPOSITION, disposition))
                .insert_header((header::CACHE_CONTROL, HeaderValue::from_static("no-store")))
                .body(octets)
        }
        Err(e) => reponse(&ErreurApplication::Depot(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test] // @happy — la liste des colonnes est un JSON qui nomme le format, sa version et les colonnes du tableau, dans l'ordre
    fn colonnes_du_contrat() {
        let c: Value = serde_json::from_str(&colonnes_du_format()).unwrap();
        assert_eq!(c["format"], domaine::export_comptable::FORMAT);
        assert_eq!(c["colonnes"].as_array().unwrap().len(), domaine::export_comptable::colonnes().len());
        assert_eq!(c["colonnes"][0], "type");
        assert_eq!(c["colonnes"][11], "etat_paiement");
    }

    #[test] // @security — la route est une lecture décrite au contrat, sous session ; la liste des colonnes reste hors du contrat de l'API
    fn lecture_sous_session() {
        let doc: Value = serde_json::from_str(&crate::openapi::document()).unwrap();
        let op = &doc["paths"]["/api/v1/export-comptable"];
        assert!(op["get"].is_object() && op.as_object().unwrap().len() == 1, "une seule méthode : GET");
        assert_eq!(op["get"]["security"][0]["session"], serde_json::json!([]));
        assert!(op["get"]["responses"]["200"]["content"]["application/zip"].is_object());
    }
}
