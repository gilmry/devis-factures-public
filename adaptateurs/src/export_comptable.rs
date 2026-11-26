//! Story 7.5 — l'export d'une période pour son comptable (ADR-020), côté adaptateurs.
//!
//! - La lecture (port `DocumentsDeLaPeriode`) : les factures, factures d'acompte et avoirs émis du
//!   compte dans la période, dans **une seule transaction du propriétaire, en lecture seule et
//!   répétable** ([`transaction_proprietaire_lecture`]) ; chaque requête filtre aussi le compte. Les
//!   montants sont lus **dans l'instantané** (`montants`), au chiffre près ; ce qui sert à déduire
//!   l'état de paiement (paiements, avoirs émis) vient de tables en ajout seul.
//! - L'archive : le conteneur et le manifeste de la copie ([`crate::archive`], story 1.5), avec
//!   `LISEZMOI.txt`, `documents.csv`, les fichiers présentables, et l'en-tête du format de l'export.
use domaine::copie::FICHIER_LISEZMOI;
use domaine::export_comptable::{colonnes, lisezmoi, tableau, DocumentAExporter, DocumentsDeLaPeriode, DocumentsLus, MontantsFiges, Periode, FICHIER_TABLEAU, FORMAT, TYPES_EXPORTES, VERSION_FORMAT};
use domaine::RepoError;
use serde_json::{json, Map, Value};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use application::export_comptable::ExportProduit;

use crate::archive::{self, Entree};
use crate::proprietaire::transaction_proprietaire_lecture;
use crate::sonde::erreur_depot;

pub struct DocumentsDeLaPeriodeSqlx {
    pub pool: PgPool,
}

fn g<'r, T: sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>>(r: &'r PgRow, c: &str) -> Result<T, RepoError> {
    r.try_get(c).map_err(erreur_depot)
}

/// Les montants figés dans l'instantané (`montants`), tels quels. `total_taxe` : la somme des taxes
/// de l'instantané (`taxes[].taxe`), absente dès qu'une seule n'est pas calculée (G7) ; le net à
/// payer n'existe que s'il y a une retenue. Un instantané sans montants lisibles : `None`.
pub fn montants_figes(instantane: &str) -> Option<MontantsFiges> {
    let i: Value = serde_json::from_str(instantane).ok()?;
    let m = &i["montants"];
    Some(MontantsFiges {
        monnaie: m["monnaie"].as_str()?.into(),
        decimales: u8::try_from(m["decimales"].as_i64()?).ok()?,
        total_hors_taxe: m["total_hors_taxe"].as_i64(),
        total_taxe: m["taxes"].as_array().and_then(|t| t.iter().map(|x| x["taxe"].as_i64()).sum::<Option<i64>>()),
        total_du: m["total_du"].as_i64(),
        net_a_payer: m["net_a_payer"].as_i64(),
    })
}

/// Le nom du client tel que l'instantané l'a figé (`parties.client.champs`, paire « nom »).
fn client_fige(instantane: &str) -> Option<String> {
    let i: Value = serde_json::from_str(instantane).ok()?;
    i["parties"]["client"]["champs"].as_array()?.iter().find(|c| c[0] == "nom").and_then(|c| c[1].as_str().map(str::to_string))
}

fn reference(serie: Option<String>, rang: Option<i64>) -> Option<String> {
    match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
        (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
        _ => None,
    }
}

impl DocumentsDeLaPeriode for DocumentsDeLaPeriodeSqlx {
    async fn lire(&self, compte: &str, periode: &Periode) -> Result<DocumentsLus, RepoError> {
        let mut tx = transaction_proprietaire_lecture(&self.pool, compte).await?;
        let c = crate::compte::uuid(compte)?;
        let pays: Option<Option<String>> = sqlx::query_scalar("SELECT pays FROM entreprise WHERE compte_id = $1::uuid").bind(&c).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
        let types: Vec<String> = TYPES_EXPORTES.iter().map(|t| (*t).to_string()).collect();
        let rows = sqlx::query(
            "SELECT e.id::text AS id, e.type_document, e.etat, e.serie, e.rang, e.emis_le::text AS emis_le, e.instantane, e.logo, \
                    o.serie AS origine_serie, o.rang AS origine_rang, \
                    (SELECT COALESCE(sum(p.montant), 0)::bigint FROM paiement p WHERE p.compte_id = e.compte_id AND p.document_id = e.id) AS recu, \
                    (SELECT count(*)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir') AS avoirs, \
                    (SELECT COALESCE(sum(a.total_du), 0)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir') AS avoirs_total_du, \
                    (SELECT COALESCE(sum(COALESCE(a.net_a_payer, a.total_du)), 0)::bigint FROM document_emis a WHERE a.compte_id = e.compte_id AND a.document_origine = e.id AND a.type_document = 'avoir') AS avoirs_attendu \
             FROM document_emis e \
             LEFT JOIN document_emis o ON o.compte_id = e.compte_id AND o.id = e.document_origine \
             WHERE e.compte_id = $1::uuid AND e.type_document = ANY($2) AND e.emis_le BETWEEN $3::date AND $4::date \
             ORDER BY e.emis_le, e.serie NULLS LAST, e.rang NULLS LAST, e.id",
        )
        .bind(&c)
        .bind(&types)
        .bind(periode.du().to_string())
        .bind(periode.au().to_string())
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        let mut documents = Vec::with_capacity(rows.len());
        for r in &rows {
            let instantane: String = g(r, "instantane")?;
            let logo = match g::<Option<String>>(r, "logo")?.map(|l| l.trim().to_string()) {
                None => None,
                Some(e) => Some(crate::logo::image_figee_dans(&mut tx, &c, &e).await?.ok_or_else(|| RepoError("le document cite une image qui n'est pas figée".into()))?),
            };
            documents.push(DocumentAExporter {
                id: g(r, "id")?,
                type_document: g(r, "type_document")?,
                etat_emission: g(r, "etat")?,
                reference: reference(g(r, "serie")?, g(r, "rang")?),
                emis_le: g(r, "emis_le")?,
                document_origine: reference(g(r, "origine_serie")?, g(r, "origine_rang")?),
                client: client_fige(&instantane),
                montants: montants_figes(&instantane),
                recu: g(r, "recu")?,
                avoirs: u32::try_from(g::<i64>(r, "avoirs")?).unwrap_or(u32::MAX),
                avoirs_total_du: g(r, "avoirs_total_du")?,
                avoirs_attendu: g(r, "avoirs_attendu")?,
                instantane,
                logo,
            });
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(DocumentsLus { pays: pays.flatten(), documents })
    }
}

/// L'en-tête du manifeste de l'export : le format, sa version, l'instant de production, la période,
/// la date à laquelle vaut l'état de paiement, le nombre de documents et la liste des colonnes.
pub fn entete(e: &ExportProduit) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("format".into(), json!(FORMAT));
    m.insert("version_format".into(), json!(VERSION_FORMAT));
    m.insert("produit_le".into(), json!(e.produit_le));
    m.insert("periode".into(), json!({ "du": e.periode.du().to_string(), "au": e.periode.au().to_string() }));
    m.insert("etat_paiement_au".into(), json!(e.etat_au.to_string()));
    m.insert("documents".into(), json!(e.lignes.len()));
    m.insert("colonnes".into(), json!(colonnes()));
    m
}

/// L'archive d'un export produit : texte d'accompagnement, tableau, fichiers PDF, puis le manifeste
/// (écrit en dernier par [`archive::ecrire`]).
pub fn archive_de(e: &ExportProduit) -> Result<Vec<u8>, String> {
    let mut entrees = vec![Entree::new(FICHIER_LISEZMOI, lisezmoi(&e.periode, e.etat_au, e.lignes.len())), Entree::new(FICHIER_TABLEAU, tableau(&e.lignes))];
    entrees.extend(e.fichiers.iter().map(|f| Entree::new(f.chemin.clone(), f.octets.clone())));
    archive::ecrire(&entrees, &entete(e))
}

/// La liste des colonnes telle que le contrat la garde (`openapi/export-comptable.colonnes.json`,
/// ADR-020 point 2) : produite par le code, comparée par le gate `contrat`.
pub fn colonnes_du_format() -> String {
    serde_json::to_string_pretty(&json!({ "format": FORMAT, "version_format": VERSION_FORMAT, "fichier": FICHIER_TABLEAU, "colonnes": colonnes() })).expect("liste des colonnes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::export_comptable::FichierExporte;
    use coeur::commun::DateCalendaire;
    use domaine::export_comptable::LigneExport;

    const INSTANTANE: &str = r#"{"parties":{"client":{"id":"c","champs":[["nom","Awa Essai"],["ville","Ville"]]}},
        "montants":{"monnaie":"UNI","decimales":2,"nets":[10000],"total_hors_taxe":10000,
        "taxes":[{"traitement":"a","base":6000,"taux":"0.2","taxe":1200},{"traitement":"b","base":4000,"taux":"0.1","taxe":400}],
        "total_toutes_taxes":11600,"total_du":11600,"retenues":[],"net_a_payer":null}}"#;

    fn export(lignes: Vec<LigneExport>, fichiers: Vec<FichierExporte>) -> ExportProduit {
        let periode = Periode::lire("2026-11-01", "2026-11-30").unwrap();
        ExportProduit { nom: "export-comptable-2026-11-01-2026-11-30.zip".into(), periode, etat_au: DateCalendaire::analyser("2026-12-02").unwrap(), produit_le: "2026-12-02T08:00:00Z".into(), lignes, fichiers }
    }

    #[test] // @happy — montants lus de l'instantané au chiffre près, taxes sommées, client figé ; archive écrite puis relue complète
    fn happy_instantane_et_archive() {
        let m = montants_figes(INSTANTANE).unwrap();
        assert_eq!((m.monnaie.as_str(), m.decimales, m.total_hors_taxe, m.total_taxe, m.total_du, m.net_a_payer), ("UNI", 2, Some(10_000), Some(1_600), Some(11_600), None));
        assert_eq!(client_fige(INSTANTANE).as_deref(), Some("Awa Essai"));
        let ligne = LigneExport { type_document: "facture".into(), reference: Some("F-1".into()), date_emission: "2026-11-03".into(), fichier: Some("documents/facture-F-1.pdf".into()), ..Default::default() };
        let e = export(vec![ligne], vec![FichierExporte { chemin: "documents/facture-F-1.pdf".into(), octets: b"%PDF-1.7".to_vec() }]);
        let o = archive_de(&e).unwrap();
        assert_eq!(archive_de(&e).unwrap(), o, "mêmes entrées, mêmes octets");
        let r = archive::relire(&o).unwrap();
        assert_eq!(r.entrees.iter().map(|x| x.nom.as_str()).collect::<Vec<_>>(), ["LISEZMOI.txt", "documents.csv", "documents/facture-F-1.pdf"]);
        assert_eq!((r.manifeste["format"].as_str(), r.manifeste["version_format"].as_u64(), r.manifeste["documents"].as_u64()), (Some(FORMAT), Some(1), Some(1)));
        assert_eq!(r.manifeste["periode"], json!({"du": "2026-11-01", "au": "2026-11-30"}));
        assert_eq!(r.manifeste["etat_paiement_au"], "2026-12-02");
        assert_eq!(r.manifeste["colonnes"], json!(colonnes()));
        assert!(r.entree("documents.csv").unwrap().octets.starts_with(&[0xEF, 0xBB, 0xBF]), "marque d'ordre des octets");
    }

    #[test] // @negative — instantané illisible ou sans montants : rien d'inventé ; un chemin de fichier qui sort de l'archive la fait refuser
    fn negative_instantane_illisible_et_chemin_refuse() {
        for i in ["", "{}", "pas du json", r#"{"montants":{"monnaie":"UNI"}}"#] {
            assert!(montants_figes(i).is_none(), "{i}");
            assert!(client_fige(i).is_none());
        }
        let e = export(vec![], vec![FichierExporte { chemin: "../x.pdf".into(), octets: vec![1] }]);
        assert!(archive_de(&e).unwrap_err().contains("refusé"));
    }

    #[test] // @edge — une taxe non calculée : total des taxes absent (jamais zéro) ; aucune ligne de taxe : zéro ; retenue : net distinct ; export vide : archive complète, tableau d'une ligne
    fn edge_taxe_non_calculee_et_export_vide() {
        let non_calculee = INSTANTANE.replace("\"taxe\":400", "\"taxe\":null");
        assert_eq!(montants_figes(&non_calculee).unwrap().total_taxe, None);
        let sans_taxe = r#"{"montants":{"monnaie":"UNI","decimales":0,"total_hors_taxe":500,"taxes":[],"total_du":500,"net_a_payer":450}}"#;
        let m = montants_figes(sans_taxe).unwrap();
        assert_eq!((m.total_taxe, m.net_a_payer, m.decimales), (Some(0), Some(450), 0));
        let sans_liste = r#"{"montants":{"monnaie":"UNI","decimales":0}}"#;
        let m = montants_figes(sans_liste).unwrap();
        assert_eq!((m.total_taxe, m.total_du, m.total_hors_taxe), (None, None, None));
        let r = archive::relire(&archive_de(&export(vec![], vec![])).unwrap()).unwrap();
        assert_eq!(r.manifeste["documents"], 0);
        let t = String::from_utf8(r.entree("documents.csv").unwrap().octets.clone()).unwrap();
        assert_eq!(t.trim_start_matches('\u{feff}'), format!("{}\r\n", colonnes().join(";")));
        assert!(String::from_utf8(r.entree("LISEZMOI.txt").unwrap().octets.clone()).unwrap().contains("Aucun document émis"));
    }

    #[test] // @security — la liste des colonnes du contrat est celle du tableau ; le manifeste ne porte aucune donnée du compte ; aucun nombre à virgule
    fn security_colonnes_et_manifeste() {
        let c: Value = serde_json::from_str(&colonnes_du_format()).unwrap();
        assert_eq!(c["colonnes"], json!(colonnes()));
        assert_eq!((c["format"].as_str(), c["version_format"].as_u64()), (Some(FORMAT), Some(1)));
        let ligne = LigneExport { type_document: "facture".into(), client: Some("Client Secret".into()), total_du: Some(12_345), ..Default::default() };
        let e = export(vec![ligne], vec![]);
        let m = serde_json::to_string(&entete(&e)).unwrap();
        assert!(!m.contains("Client Secret") && !m.contains("12345"));
        assert!(!regex_decimal(&m), "aucun nombre à virgule dans le manifeste");
    }

    /// Un nombre écrit avec une partie décimale (`12.5`) dans un texte JSON.
    fn regex_decimal(t: &str) -> bool {
        let o = t.as_bytes();
        (1..o.len().saturating_sub(1)).any(|i| o[i] == b'.' && o[i - 1].is_ascii_digit() && o[i + 1].is_ascii_digit())
    }
}
