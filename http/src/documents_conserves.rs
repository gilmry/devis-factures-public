//! Story 8.2 — l'archive des documents conservés d'un compte fermé (ADR-018, point 6 ; ADR-017,
//! point 7) : **le format de la copie de 1.5**, `perimetre` `"documents-conserves"`. Aucune route :
//! l'archive est écrite par la commande d'exploitation (`crate::exploitation`).
//!
//! `donnees.json` y a son propre type, donc son propre schéma : l'en-tête du format, la date de
//! fermeture du compte, `documents_emis` (le type de 1.5, repris tel quel) et `echeances`. Les
//! sections `entreprise`, `identifiants_legaux`, `clients`, `prestations` et `brouillons` **n'y
//! existent pas** : le type ne les porte pas, et le schéma refuse tout champ inconnu ; aucune ne
//! peut donc réapparaître vide. Le schéma est une **sortie**
//! (`openapi/documents-conserves.schema.json`, comparée par le gate `contrat`), embarquée dans
//! chaque archive sous `schema/donnees.schema.json`.
use adaptateurs::archive::{self, Entree};
use application::extraction::ExtractionProduite;
use domaine::copie::{FICHIER_DONNEES, FICHIER_LISEZMOI, FICHIER_SCHEMA, FORMAT, VERSION_FORMAT};
use domaine::extraction::{lisezmoi, PERIMETRE_CONSERVES};
use serde::Serialize;
use serde_json::{json, Map, Value};
use utoipa::{OpenApi, ToSchema};

use crate::copie::{document, rebaser, CopieDocument, CopieDroit, CopieMontant, CopiePaiement, CopieRemise, CopieReponse};

/// L'échéance de conservation écrite d'un document de l'archive (ADR-017, point 5).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConservesEcheance {
    /// Le document émis (son `id` dans `documents_emis`).
    pub document_id: String,
    /// Date ISO 8601 ; `null` : aucune échéance écrite (durée de conservation « non renseignée »
    /// au profil qui a scellé le document : il ne s'efface pas de lui-même).
    #[schema(required = true)]
    pub echeance: Option<String>,
}

/// `donnees.json` d'une archive de documents conservés : l'en-tête du format, puis les documents
/// émis encore conservés du compte fermé et l'échéance écrite de chacun.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConservesDonnees {
    /// `devis-factures.copie`.
    pub format: String,
    /// Version du format (entier).
    pub version_format: u32,
    /// Instant de production (ISO 8601, UTC).
    pub produite_le: String,
    /// `documents-conserves` : les documents émis conservés d'un compte fermé.
    pub perimetre: String,
    /// Instant de la fermeture du compte (ISO 8601, UTC).
    pub compte_ferme_le: String,
    pub documents_emis: Vec<CopieDocument>,
    /// Une entrée par document de `documents_emis`, dans le même ordre.
    pub echeances: Vec<ConservesEcheance>,
}

/// Le document qui porte les schémas de cette archive (hors de `api.json`).
#[derive(OpenApi)]
#[openapi(components(schemas(ConservesDonnees, ConservesEcheance, CopieDocument, CopiePaiement, CopieDroit, CopieRemise, CopieReponse, CopieMontant)))]
pub struct ConservesDoc;

/// Le schéma JSON (2020-12) de `donnees.json`, périmètre « documents-conserves », tiré des types.
pub fn schema_conserves() -> String {
    let doc = serde_json::to_value(ConservesDoc::openapi()).expect("document des documents conservés");
    let mut defs = doc["components"]["schemas"].clone();
    rebaser(&mut defs);
    let schema = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": format!("{FORMAT}/v{VERSION_FORMAT}/{PERIMETRE_CONSERVES}.schema.json"),
        "title": format!("{FICHIER_DONNEES} — documents conservés d'un compte fermé, format « {FORMAT} », version {VERSION_FORMAT}, périmètre « {PERIMETRE_CONSERVES} »"),
        "$ref": "#/$defs/ConservesDonnees",
        "$defs": defs,
    });
    serde_json::to_string_pretty(&schema).expect("schéma des documents conservés")
}

/// `donnees.json` d'une extraction : rien que les documents, leurs échéances et l'en-tête.
pub fn donnees(p: &ExtractionProduite) -> ConservesDonnees {
    ConservesDonnees {
        format: FORMAT.into(),
        version_format: VERSION_FORMAT,
        produite_le: p.copie.produite_le.clone(),
        perimetre: PERIMETRE_CONSERVES.into(),
        compte_ferme_le: p.compte_ferme_le.clone(),
        documents_emis: p.copie.donnees.documents_emis.iter().cloned().map(|d| { let f = p.copie.fichiers.iter().find(|f| f.document_id == d.id); document(d, f) }).collect(),
        echeances: p.echeances.iter().map(|e| ConservesEcheance { document_id: e.document_id.clone(), echeance: e.echeance.clone() }).collect(),
    }
}

/// L'en-tête du manifeste : celui de `donnees.json`, sans les données.
fn entete(p: &ExtractionProduite) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("format".into(), json!(FORMAT));
    m.insert("version_format".into(), json!(VERSION_FORMAT));
    m.insert("produite_le".into(), json!(p.copie.produite_le));
    m.insert("perimetre".into(), json!(PERIMETRE_CONSERVES));
    m.insert("compte_ferme_le".into(), json!(p.compte_ferme_le));
    m
}

/// L'archive d'une extraction : texte d'accompagnement, données, schéma, fichiers PDF, puis le
/// manifeste, écrit en dernier (conteneur de 1.5).
pub fn archive_de(p: &ExtractionProduite) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec_pretty(&donnees(p)).map_err(|e| format!("documents conservés : {e}"))?;
    let mut entrees = vec![
        Entree::new(FICHIER_LISEZMOI, lisezmoi(&p.copie.produite_le, &p.compte_ferme_le)),
        Entree::new(FICHIER_DONNEES, json),
        Entree::new(FICHIER_SCHEMA, format!("{}\n", schema_conserves())),
    ];
    for f in &p.copie.fichiers {
        if let (Some(chemin), Some(octets)) = (&f.chemin, &f.octets) {
            entrees.push(Entree::new(chemin.clone(), octets.clone()));
        }
    }
    archive::ecrire(&entrees, &entete(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::copie::{CopieProduite, FichierDocument};
    use application::extraction::EcheanceDuDocument;
    use domaine::copie::{DocumentCopie, DonneesDuCompte, EntrepriseCopiee};

    fn doc(id: &str, etat: &str) -> DocumentCopie {
        DocumentCopie {
            id: id.into(),
            type_document: "facture".into(),
            etat_emission: etat.into(),
            etat_suivi: None,
            origine_id: None,
            reference: Some("F-1".into()),
            emis_le: "2020-01-31".into(),
            document_origine: None,
            client: None,
            fuseau: "Etc/UTC".into(),
            base_des_fuseaux: "essai".into(),
            profil_code: "AA".into(),
            profil_revision: 1,
            profil_empreinte: "0".repeat(64),
            coeur_version: "0".into(),
            coeur_empreinte: "1".repeat(64),
            conservation_mois: Some(12),
            instantane: "{}".into(),
            empreinte_contenu: "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a".into(),
            paiements: vec![],
            remises: vec![],
            reponse: None,
            logo: None,
        }
    }

    /// Une extraction d'essai. `entreprise` : une donnée que la fermeture aurait dû effacer, restée à
    /// la source (cas d'anomalie) ; elle ne doit pas entrer dans l'archive pour autant.
    fn produite(entreprise: Option<EntrepriseCopiee>) -> ExtractionProduite {
        let fichier = |id: &str, octets: Option<&[u8]>, motif: Option<&str>| FichierDocument {
            document_id: id.into(),
            chemin: octets.map(|_| format!("documents/facture-{id}.pdf")),
            octets: octets.map(<[u8]>::to_vec),
            motif_absence: motif.map(str::to_string),
        };
        ExtractionProduite {
            compte: "11111111-1111-4111-8111-111111111111".into(),
            copie: CopieProduite {
                nom: "copie-donnees-2026-11-23.zip".into(),
                produite_le: "2026-11-23T12:00:00Z".into(),
                profil: None,
                donnees: DonneesDuCompte { entreprise, documents_emis: vec![doc("d-1", "emis"), doc("d-2", "en_attente_de_certification")], ..Default::default() },
                fichiers: vec![fichier("d-1", Some(b"%PDF-1.7 essai"), None), fichier("d-2", None, Some("document_non_emis"))],
            },
            compte_ferme_le: "2026-11-01T08:00:00Z".into(),
            adresse_de_contact: Some("awa@exemple.invalid".into()),
            echeances: vec![EcheanceDuDocument { document_id: "d-1".into(), echeance: Some("2021-01-31".into()) }, EcheanceDuDocument { document_id: "d-2".into(), echeance: None }],
            documents_effaces: 1,
            motif: "demande du titulaire".into(),
            demande_du: "2026-11-23".into(),
        }
    }

    const ABSENTES: [&str; 6] = ["entreprise", "identifiants_legaux", "clients", "prestations", "brouillons", "profil"];

    #[test] // @happy — l'archive se relit : en-tête au périmètre « documents-conserves », date de fermeture, documents, échéances, fichier, schéma embarqué, manifeste
    fn happy_archive_relue() {
        let relue = archive::relire(&archive_de(&produite(None)).unwrap()).unwrap();
        let noms: Vec<&str> = relue.entrees.iter().map(|e| e.nom.as_str()).collect();
        assert_eq!(noms, [FICHIER_LISEZMOI, FICHIER_DONNEES, FICHIER_SCHEMA, "documents/facture-d-1.pdf"]);
        let d: Value = serde_json::from_slice(&relue.entree(FICHIER_DONNEES).unwrap().octets).unwrap();
        assert_eq!((d["format"].as_str(), d["version_format"].as_u64(), d["perimetre"].as_str(), d["compte_ferme_le"].as_str()), (Some(FORMAT), Some(1), Some("documents-conserves"), Some("2026-11-01T08:00:00Z")));
        assert_eq!(d["documents_emis"].as_array().unwrap().len(), 2);
        assert_eq!(d["echeances"], json!([{ "document_id": "d-1", "echeance": "2021-01-31" }, { "document_id": "d-2", "echeance": null }]));
        assert_eq!(String::from_utf8_lossy(&relue.entree(FICHIER_SCHEMA).unwrap().octets), format!("{}\n", schema_conserves()));
        for k in ["format", "version_format", "produite_le", "perimetre", "compte_ferme_le"] {
            assert_eq!(relue.manifeste[k], d[k], "{k}");
        }
        assert_eq!(relue.manifeste["complet"], true);
    }

    #[test] // @negative — le schéma refuse une section de la copie de 1.5 et tout champ inconnu ; il exige la date de fermeture et les échéances
    fn negative_schema_ferme() {
        let s: Value = serde_json::from_str(&schema_conserves()).unwrap();
        let donnees = &s["$defs"]["ConservesDonnees"];
        assert_eq!(donnees["additionalProperties"], false);
        let mut proprietes: Vec<&str> = donnees["properties"].as_object().unwrap().keys().map(String::as_str).collect();
        proprietes.sort_unstable();
        assert_eq!(proprietes, ["compte_ferme_le", "documents_emis", "echeances", "format", "perimetre", "produite_le", "version_format"]);
        let mut requis: Vec<&str> = donnees["required"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        requis.sort_unstable();
        assert_eq!(requis, proprietes, "tout est requis : rien d'omis en silence");
        assert_eq!(s["$defs"]["ConservesEcheance"]["additionalProperties"], false);
        for absente in ABSENTES {
            assert!(donnees["properties"].get(absente).is_none(), "{absente}");
        }
    }

    #[test] // @edge — document sans fichier présentable : `fichier` à null et son motif ; document sans échéance écrite : `echeance` à null, jamais omise ; aucun document : sections vides, archive complète
    fn edge_sans_fichier_sans_echeance_sans_document() {
        let d = serde_json::to_value(donnees(&produite(None))).unwrap();
        assert_eq!((d["documents_emis"][1]["fichier"].clone(), d["documents_emis"][1]["motif_absence"].as_str()), (Value::Null, Some("document_non_emis")));
        assert_eq!(d["documents_emis"][0]["fichier"], "documents/facture-d-1.pdf");
        assert!(d["echeances"][1].as_object().unwrap().contains_key("echeance"));
        let mut vide = produite(None);
        (vide.copie.donnees.documents_emis, vide.copie.fichiers, vide.echeances) = (vec![], vec![], vec![]);
        let relue = archive::relire(&archive_de(&vide).unwrap()).unwrap();
        let d: Value = serde_json::from_slice(&relue.entree(FICHIER_DONNEES).unwrap().octets).unwrap();
        assert_eq!((d["documents_emis"].clone(), d["echeances"].clone()), (json!([]), json!([])));
    }

    #[test] // @security — aucune section absente ne réapparaît, même vide, même si la source en portait encore ; rien du compte hors des documents (ni adresse de contact, ni motif, ni identifiant du compte) ; schéma autonome, hors du contrat de l'API
    fn security_sections_absentes_et_rien_du_compte() {
        let reste = EntrepriseCopiee { nom: "Atelier resté".into(), ..Default::default() };
        let octets = archive_de(&produite(Some(reste))).unwrap();
        let relue = archive::relire(&octets).unwrap();
        let texte = String::from_utf8_lossy(&relue.entree(FICHIER_DONNEES).unwrap().octets).into_owned();
        let d: Value = serde_json::from_str(&texte).unwrap();
        for absente in ABSENTES {
            assert!(d.get(absente).is_none(), "{absente} : absente, jamais vide");
        }
        for e in &relue.entrees {
            let t = String::from_utf8_lossy(&e.octets);
            assert!(!t.contains("Atelier resté") && !t.contains("awa@exemple.invalid") && !t.contains("demande du titulaire") && !t.contains("11111111-1111-4111-8111-111111111111"), "{}", e.nom);
        }
        assert!(!relue.manifeste.to_string().contains('@'));
        let s = schema_conserves();
        assert!(!s.contains("#/components/") && s.contains("\"$schema\": \"https://json-schema.org/draft/2020-12/schema\""));
        assert!(!crate::openapi::document().contains("ConservesDonnees"));
    }
}
