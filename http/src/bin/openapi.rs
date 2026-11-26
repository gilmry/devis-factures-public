//! Exporte le document OpenAPI généré : `cargo run -q -p df-http --bin openapi [chemin]`.
//! Sans argument, écrit sur la sortie standard. Repris de Carnet (`http-a/src/bin/openapi.rs`,
//! commit `0599224c`, licence MIT, AVIS-TIERS.md) ; seul le nom de la crate change.
//!
//! Story 1.5 : `--copie [chemin]` exporte de même le schéma de la copie des données
//! (`openapi/copie.schema.json`), tiré des types de `df_http::copie`, hors du contrat de l'API.
//! Story 7.5 : `--colonnes-export [chemin]` exporte la liste des colonnes de l'export comptable
//! (`openapi/export-comptable.colonnes.json`), tirée de la ligne d'export du domaine.
//! Story 8.2 : `--documents-conserves [chemin]` exporte le schéma de l'archive des documents
//! conservés d'un compte fermé (`openapi/documents-conserves.schema.json`).
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let doc = if args.first().map(String::as_str) == Some("--copie") {
        args.remove(0);
        df_http::copie::schema_copie()
    } else if args.first().map(String::as_str) == Some("--colonnes-export") {
        args.remove(0);
        df_http::export_comptable::colonnes_du_format()
    } else if args.first().map(String::as_str) == Some("--documents-conserves") {
        args.remove(0);
        df_http::documents_conserves::schema_conserves()
    } else {
        df_http::openapi::document()
    };
    match args.first() {
        Some(chemin) => {
            std::fs::write(chemin, format!("{doc}\n")).expect("écriture du document");
            eprintln!("openapi : {chemin}");
        }
        None => println!("{doc}"),
    }
}
