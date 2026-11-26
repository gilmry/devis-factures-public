//! L'archive d'une copie (story 1.5, ADR-018, point 2) : un conteneur ZIP **écrit d'un bloc**, et son
//! **manifeste écrit en dernier** (`manifeste.json` : l'en-tête du format, chaque fichier avec sa
//! taille et son empreinte SHA-256, et la marque `complet`). Une archive dont le manifeste manque,
//! ou dont une taille, une empreinte ou un nom ne correspond pas, est **incomplète** :
//! [`relire`] le dit, et `harness/relire-copie.py` aussi (programme de test hors du service).
//! Générique : l'export comptable (7.5, ADR-020) et les documents conservés (8.2) la reprennent avec
//! leurs propres fichiers et leur en-tête.
//!
//! Déterministe : mêmes entrées, mêmes octets (date des entrées fixée, ordre donné, compression
//! deflate). Aucun nom de fichier ne sort de l'archive (`domaine::copie::nom_sur`).
use std::io::{Cursor, Read, Write};

use domaine::copie::nom_sur;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

/// Le manifeste, toujours la dernière entrée de l'archive.
pub const MANIFESTE: &str = "manifeste.json";

/// Une entrée de l'archive : son nom (chemin relatif sûr) et ses octets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entree {
    pub nom: String,
    pub octets: Vec<u8>,
}

impl Entree {
    pub fn new(nom: impl Into<String>, octets: impl Into<Vec<u8>>) -> Self {
        Self { nom: nom.into(), octets: octets.into() }
    }
}

fn sha256_hex(o: &[u8]) -> String {
    Sha256::digest(o).iter().map(|b| format!("{b:02x}")).collect()
}

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).last_modified_time(DateTime::DEFAULT).unix_permissions(0o644)
}

/// Le manifeste de `entrees`, avec l'en-tête donné (format, version, date, périmètre…).
pub fn manifeste(entrees: &[Entree], entete: &Map<String, Value>) -> Value {
    let mut m = entete.clone();
    let fichiers: Vec<Value> = entrees.iter().map(|e| json!({ "nom": e.nom, "taille": e.octets.len(), "sha256": sha256_hex(&e.octets) })).collect();
    m.insert("fichiers".into(), Value::Array(fichiers));
    m.insert("complet".into(), Value::Bool(true));
    Value::Object(m)
}

/// Écrit l'archive : les entrées dans l'ordre donné, puis le manifeste. Refus nommé d'un nom qui
/// n'est pas sûr, en double, ou réservé au manifeste ; d'un en-tête qui porte déjà `fichiers` ou
/// `complet`.
pub fn ecrire(entrees: &[Entree], entete: &Map<String, Value>) -> Result<Vec<u8>, String> {
    for (i, e) in entrees.iter().enumerate() {
        if !nom_sur(&e.nom) {
            return Err(format!("archive : nom de fichier refusé « {} »", e.nom.escape_debug()));
        }
        if e.nom == MANIFESTE || entrees[..i].iter().any(|p| p.nom == e.nom) {
            return Err(format!("archive : nom de fichier en double ou réservé « {} »", e.nom));
        }
    }
    if entete.contains_key("fichiers") || entete.contains_key("complet") {
        return Err("archive : l'en-tête ne porte ni « fichiers » ni « complet » (le manifeste les écrit)".into());
    }
    let manifeste = serde_json::to_vec_pretty(&manifeste(entrees, entete)).map_err(|e| format!("archive : manifeste : {e}"))?;
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    for e in entrees.iter().chain(std::iter::once(&Entree::new(MANIFESTE, manifeste))) {
        z.start_file(e.nom.as_str(), options()).map_err(|x| format!("archive : {} : {x}", e.nom))?;
        z.write_all(&e.octets).map_err(|x| format!("archive : {} : {x}", e.nom))?;
    }
    Ok(z.finish().map_err(|x| format!("archive : {x}"))?.into_inner())
}

/// Ce qu'une archive relue a révélé : ses entrées (manifeste exclu) et son manifeste.
#[derive(Debug, Clone, PartialEq)]
pub struct ArchiveRelue {
    pub entrees: Vec<Entree>,
    pub manifeste: Value,
}

impl ArchiveRelue {
    pub fn entree(&self, nom: &str) -> Option<&Entree> {
        self.entrees.iter().find(|e| e.nom == nom)
    }
}

/// Relit une archive et en vérifie la complétude : manifeste présent et dernier, marque `complet`,
/// chaque fichier listé une fois avec sa taille et son empreinte, aucun fichier hors liste, aucun nom
/// qui sorte de l'archive. Le premier défaut est nommé.
pub fn relire(octets: &[u8]) -> Result<ArchiveRelue, String> {
    let mut z = ZipArchive::new(Cursor::new(octets)).map_err(|e| format!("archive illisible : {e}"))?;
    let mut entrees = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| format!("archive : entrée {i} : {e}"))?;
        let nom = f.name().map_err(|e| format!("archive : entrée {i} : {e}"))?.to_string();
        if !nom_sur(&nom) {
            return Err(format!("archive : nom de fichier refusé « {} »", nom.escape_debug()));
        }
        let mut o = Vec::new();
        f.read_to_end(&mut o).map_err(|e| format!("archive : {nom} : {e}"))?;
        entrees.push(Entree { nom, octets: o });
    }
    let dernier = entrees.pop().ok_or("archive vide : manifeste absent")?;
    if dernier.nom != MANIFESTE {
        return Err(if entrees.iter().any(|e| e.nom == MANIFESTE) { "archive : le manifeste n'est pas la dernière entrée".into() } else { "archive incomplète : manifeste absent".into() });
    }
    let manifeste: Value = serde_json::from_slice(&dernier.octets).map_err(|e| format!("archive : manifeste illisible : {e}"))?;
    if manifeste.get("complet") != Some(&Value::Bool(true)) {
        return Err("archive incomplète : manifeste sans la marque « complet »".into());
    }
    let liste = manifeste.get("fichiers").and_then(Value::as_array).ok_or("archive : manifeste sans liste de fichiers")?;
    if liste.len() != entrees.len() {
        return Err(format!("archive : le manifeste liste {} fichiers, l'archive en porte {}", liste.len(), entrees.len()));
    }
    for (l, e) in liste.iter().zip(&entrees) {
        let nom = l.get("nom").and_then(Value::as_str).unwrap_or_default();
        if nom != e.nom {
            return Err(format!("archive : « {} » n'est pas à sa place dans le manifeste (« {nom} »)", e.nom));
        }
        if l.get("taille").and_then(Value::as_u64) != Some(e.octets.len() as u64) {
            return Err(format!("archive : {nom} : taille différente de celle du manifeste"));
        }
        if l.get("sha256").and_then(Value::as_str) != Some(sha256_hex(&e.octets).as_str()) {
            return Err(format!("archive : {nom} : empreinte différente de celle du manifeste"));
        }
    }
    Ok(ArchiveRelue { entrees, manifeste })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entete() -> Map<String, Value> {
        json!({ "format": "essai", "version_format": 1 }).as_object().unwrap().clone()
    }
    fn deux() -> Vec<Entree> {
        vec![Entree::new("LISEZMOI.txt", "bonjour"), Entree::new("documents/facture-F-1.pdf", b"%PDF-1.7".to_vec())]
    }

    #[test] // @happy — écrite puis relue : mêmes entrées, manifeste en dernier, complet ; déterministe
    fn happy_ecrire_relire() {
        let o = ecrire(&deux(), &entete()).unwrap();
        assert_eq!(ecrire(&deux(), &entete()).unwrap(), o, "mêmes entrées, mêmes octets");
        let r = relire(&o).unwrap();
        assert_eq!(r.entrees, deux());
        assert_eq!(r.manifeste["format"], "essai");
        assert_eq!(r.manifeste["fichiers"][1]["taille"], 8);
        assert_eq!(r.manifeste["fichiers"][0]["sha256"], sha256_hex(b"bonjour"));
        let mut z = ZipArchive::new(Cursor::new(&o[..])).unwrap();
        assert_eq!(z.by_index(2).unwrap().name().unwrap(), MANIFESTE);
    }

    #[test] // @negative — nom qui sort de l'archive, en double, réservé ; en-tête qui triche : refusés
    fn negative_noms_et_entete_refuses() {
        for mauvais in ["../x", "/x", "a\\b", "manifeste.json"] {
            assert!(ecrire(&[Entree::new(mauvais, "x")], &entete()).is_err(), "{mauvais}");
        }
        assert!(ecrire(&[Entree::new("a", "1"), Entree::new("a", "2")], &entete()).unwrap_err().contains("double"));
        let mut e = entete();
        e.insert("complet".into(), Value::Bool(true));
        assert!(ecrire(&[], &e).is_err());
    }

    #[test] // @edge — archive vide de fichiers : seulement le manifeste, relue complète ; archive tronquée,
            // ou sans manifeste : incomplète
    fn edge_vide_tronquee_sans_manifeste() {
        let o = ecrire(&[], &entete()).unwrap();
        assert!(relire(&o).unwrap().entrees.is_empty());
        let o = ecrire(&deux(), &entete()).unwrap();
        for n in [o.len() / 2, o.len() - 10] {
            assert!(relire(&o[..n]).is_err(), "tronquée à {n}");
        }
        let mut z = ZipWriter::new(Cursor::new(Vec::new()));
        z.start_file("LISEZMOI.txt", options()).unwrap();
        z.write_all(b"x").unwrap();
        let sans = z.finish().unwrap().into_inner();
        assert!(relire(&sans).unwrap_err().contains("manifeste absent"));
    }

    #[test] // @security — un fichier modifié après coup (même taille), un fichier ajouté hors du manifeste,
            // un manifeste qui n'est pas dernier : l'archive est refusée, nommée
    fn security_alteration_detectee() {
        let entrees = deux();
        let m = serde_json::to_vec(&manifeste(&entrees, &entete())).unwrap();
        let fabrique = |liste: &[(&str, &[u8])]| {
            let mut z = ZipWriter::new(Cursor::new(Vec::new()));
            for (n, o) in liste {
                z.start_file(*n, options()).unwrap();
                z.write_all(o).unwrap();
            }
            z.finish().unwrap().into_inner()
        };
        let altere = fabrique(&[("LISEZMOI.txt", b"BONJOUR"), ("documents/facture-F-1.pdf", b"%PDF-1.7"), (MANIFESTE, &m)]);
        assert!(relire(&altere).unwrap_err().contains("empreinte"));
        let ajoute = fabrique(&[("LISEZMOI.txt", b"bonjour"), ("documents/facture-F-1.pdf", b"%PDF-1.7"), ("intrus", b"x"), (MANIFESTE, &m)]);
        assert!(relire(&ajoute).is_err());
        let pas_dernier = fabrique(&[("LISEZMOI.txt", b"bonjour"), (MANIFESTE, &m), ("documents/facture-F-1.pdf", b"%PDF-1.7")]);
        assert!(relire(&pas_dernier).unwrap_err().contains("dernière"));
        let echappe = fabrique(&[("../x", b"x"), (MANIFESTE, &m)]);
        assert!(relire(&echappe).unwrap_err().contains("refusé"));
    }
}
