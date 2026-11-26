#!/usr/bin/env bash
# Dossier de preuves d'une passe complète (S0.14) : les rapports du plancher (inventaires CycloneDX
# Rust et npm, dépendances, licences, secrets), le rapport HOM1 (cœur homologable) et le résultat de
# FIS1 (lexical et structurel ; le comportement est joué par `unit`), avec un manifeste qui signe
# chaque fichier (SHA-256) du commit et de sa date. Date du commit, pas de l'horloge : le même
# commit donne le même dossier, sur le poste comme sur la forge (workflow relancé : mêmes preuves).
# À lancer après `bash harness/ci.sh` (qui produit les rapports). Écrit dans <dossier>, remis à neuf.
# Usage : bash harness/preuves.sh <dossier>   Code : 0 dossier produit ; 1 rapport manquant ; 2 usage.
set -uo pipefail
[ "$#" = 1 ] || { echo "usage : bash harness/preuves.sh <dossier>" >&2; exit 2; }
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEST="$1"
RAPPORTS="${DF_RAPPORTS:-$ROOT/rapports/plancher}"
ATTENDUS=(sbom-rust.cdx.json sbom-npm.cdx.json dependances.json licences.json secrets.json clippy.json injections-sql.json)

manque=0
for f in "${ATTENDUS[@]}"; do [ -s "$RAPPORTS/$f" ] || { echo "preuves : rapport du plancher manquant : $f" >&2; manque=1; }; done
[ -s "$ROOT/rapports/hom1/rapport.txt" ] || { echo "preuves : rapport HOM1 manquant (rapports/hom1/rapport.txt)" >&2; manque=1; }
[ "$manque" = 0 ] || exit 1

rm -rf "$DEST" && mkdir -p "$DEST" || exit 1
for f in "${ATTENDUS[@]}"; do cp "$RAPPORTS/$f" "$DEST/plancher-$f"; done
cp "$ROOT/rapports/hom1/rapport.txt" "$DEST/hom1.txt"
if fis="$(python3 -I "$ROOT/harness/fis1.py" "$ROOT" 2>&1)"; then
  printf 'FIS1 : vert (lexical et structurel ; par le comportement : gate unit, suite commune)\n' > "$DEST/fis1.txt"
else
  printf 'FIS1 : rouge\n%s\n' "$fis" > "$DEST/fis1.txt"
fi
python3 -I "$ROOT/harness/fis1.py" "$ROOT" --lexique > "$DEST/fis1-lexique.txt"

commit="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo inconnu)"
date="$(git -C "$ROOT" log -1 --format=%cI 2>/dev/null || echo inconnue)"
modifie=non; git -C "$ROOT" diff --quiet HEAD -- 2>/dev/null || modifie=oui
python3 -I - "$DEST" "$commit" "$date" "$modifie" <<'PY'
import hashlib, json, sys
from pathlib import Path
dest, commit, date, modifie = Path(sys.argv[1]), *sys.argv[2:]
fichiers = [{"fichier": f.name, "sha256": hashlib.sha256(f.read_bytes()).hexdigest(), "octets": f.stat().st_size}
            for f in sorted(dest.iterdir()) if f.is_file() and f.name != "manifeste.json"]
m = {"commit": commit, "date_du_commit": date, "arbre_modifie": modifie, "fichiers": fichiers,
     "analyse_statique": "absente : aucun gate ne la porte encore (écart E44)"}
(dest / "manifeste.json").write_text(json.dumps(m, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
PY
echo "preuves : $DEST (commit ${commit:0:12} du $date, $(ls "$DEST" | wc -l) fichiers)"
