// Script de construction des adaptateurs.
//
// 1. Les migrations sont embarquées dans les binaires (`sqlx::migrate!`) : recompiler quand elles
//    changent.
// 2. **Identité du cœur à l'exécution** (S0.19) : l'instantané d'un document émis porte la version
//    et l'**empreinte** du cœur qui l'a scellé. L'empreinte ne peut pas vivre dans le cœur (elle se
//    hacherait elle-même) : elle est calculée ici, à la construction, par la même règle que
//    `harness/empreinte-coeur.py --empreinte` (S0.17), et passée au programme par
//    `DF_COEUR_EMPREINTE`. Le gate `unit` vérifie que les deux calculs donnent la même valeur.
// 3. Version de `jiff-tzdb` (base des fuseaux embarquée), lue dans le verrou : `DF_JIFF_TZDB_VERSION`.
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const CRATES_DU_COEUR: [&str; 2] = ["coeur", "coeur-adaptateurs"];

fn hex(octets: &[u8]) -> String {
    Sha256::digest(octets).iter().map(|b| format!("{b:02x}")).collect()
}

/// Fichiers d'un dossier du cœur, comme `git ls-files -co --exclude-standard` les verrait : les
/// dossiers de construction et ce que `.gitignore` écarte (`target`, `node_modules`, `.env*`,
/// `*.pem`, `.DS_Store`) ne comptent pas.
fn fichiers(dossier: &Path, sortie: &mut Vec<PathBuf>) {
    let Ok(entrees) = fs::read_dir(dossier) else { return };
    for e in entrees.flatten() {
        let p = e.path();
        let nom = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if nom != "target" && nom != "node_modules" {
                fichiers(&p, sortie);
            }
        } else if !(nom == ".DS_Store" || nom.ends_with(".pem") || (nom.starts_with(".env") && nom != ".env.example")) {
            sortie.push(p);
        }
    }
}

fn relatif(racine: &Path, p: &Path) -> String {
    p.strip_prefix(racine).expect("sous la racine").to_string_lossy().replace('\\', "/")
}

/// Les profils embarqués : les `include_str!("../../…")` de la liste `PROFILS_LIVRES`.
fn profils_embarques(racine: &Path) -> Vec<PathBuf> {
    let catalogue = fs::read_to_string(racine.join("coeur-adaptateurs/src/catalogue.rs")).expect("catalogue du cœur");
    let debut = catalogue.find("pub const PROFILS_LIVRES").expect("PROFILS_LIVRES");
    let reste = &catalogue[debut..];
    let liste = &reste[reste.find("&[").expect("liste") + 2..reste.find("];").expect("fin de liste")];
    let mut chemins = Vec::new();
    let mut s = liste;
    while let Some(i) = s.find("include_str!(\"../../") {
        let apres = &s[i + "include_str!(\"../../".len()..];
        let fin = apres.find('"').expect("chemin fermé");
        chemins.push(racine.join(&apres[..fin]));
        s = &apres[fin..];
    }
    chemins.sort();
    chemins
}

struct Paquet {
    nom: String,
    version: String,
    somme: String,
    deps: Vec<String>,
}

fn paquets(verrou: &str) -> Vec<Paquet> {
    verrou
        .split("[[package]]")
        .skip(1)
        .map(|bloc| {
            let champ = |k: &str| {
                bloc.lines()
                    .find_map(|l| l.strip_prefix(&format!("{k} = \"")).and_then(|r| r.strip_suffix('"')))
                    .unwrap_or("")
                    .to_string()
            };
            let deps = match bloc.find("dependencies = [") {
                Some(i) => {
                    let r = &bloc[i + "dependencies = [".len()..];
                    r[..r.find(']').unwrap_or(r.len())]
                        .split('"')
                        .skip(1)
                        .step_by(2)
                        .filter_map(|d| d.split_whitespace().next().map(str::to_string))
                        .collect()
                }
                None => Vec::new(),
            };
            Paquet { nom: champ("name"), version: champ("version"), somme: champ("checksum"), deps }
        })
        .collect()
}

/// Fermeture des dépendances des crates du cœur (nom, version, somme), comme HOM1.
fn dependances_figees(tous: &[Paquet]) -> Vec<String> {
    let mut vus: Vec<String> = Vec::new();
    let mut file: Vec<String> = CRATES_DU_COEUR.iter().map(|s| s.to_string()).collect();
    while let Some(n) = file.pop() {
        for p in tous.iter().filter(|p| p.nom == n) {
            for d in &p.deps {
                if !vus.contains(d) && !CRATES_DU_COEUR.contains(&d.as_str()) {
                    vus.push(d.clone());
                    file.push(d.clone());
                }
            }
        }
    }
    vus.sort();
    let mut lignes = Vec::new();
    for n in vus {
        for p in tous.iter().filter(|p| p.nom == n) {
            lignes.push(format!("{} {} {}", p.nom, p.version, p.somme));
        }
    }
    lignes
}

fn main() {
    println!("cargo:rerun-if-changed=../database/migrations/pending");
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("racine de l'espace de travail").to_path_buf();
    for c in CRATES_DU_COEUR {
        println!("cargo:rerun-if-changed=../{c}");
    }
    println!("cargo:rerun-if-changed=../profils");
    println!("cargo:rerun-if-changed=../Cargo.lock");

    let mut sources = Vec::new();
    for c in CRATES_DU_COEUR {
        fichiers(&racine.join(c), &mut sources);
    }
    let mut lignes: Vec<String> = sources
        .iter()
        .filter(|p| {
            let rel = relatif(&racine, p);
            !(rel.contains("/tests/") || rel.ends_with("/tests.rs") || rel.contains("/target/"))
        })
        .chain(profils_embarques(&racine).iter())
        .map(|p| format!("fichier {} {}", relatif(&racine, p), hex(&fs::read(p).expect("fichier du cœur lisible"))))
        .collect();
    let verrou = fs::read_to_string(racine.join("Cargo.lock")).expect("Cargo.lock");
    let tous = paquets(&verrou);
    lignes.extend(dependances_figees(&tous).into_iter().map(|d| format!("dependance {d}")));
    lignes.sort();
    let mut h = Sha256::new();
    for l in &lignes {
        h.update(l.as_bytes());
        h.update(b"\n");
    }
    let empreinte: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    println!("cargo:rustc-env=DF_COEUR_EMPREINTE={empreinte}");
    let tzdb = tous.iter().find(|p| p.nom == "jiff-tzdb").map_or("inconnue".to_string(), |p| p.version.clone());
    println!("cargo:rustc-env=DF_JIFF_TZDB_VERSION={tzdb}");
}
