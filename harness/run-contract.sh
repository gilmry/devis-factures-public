#!/usr/bin/env bash
# Gate `contrat` (S0.6, ADR-007) — anti-dérive du contrat matérialisé, **lourd** (cargo) :
#   1. openapi/api.json commité = document généré depuis les annotations du code ; de même
#      openapi/copie.schema.json, le schéma de la copie des données (story 1.5), tiré des types ;
#   2. frontend/src/genere/api.ts commité = client typé généré depuis le document (openapi-typescript),
#      sans `any`, et le client unique (frontend/src/client.ts) compile contre lui ;
#   3. une route sans annotation ne compile pas (doctest `compile_fail` du catalogue) ;
#   4. tests du document (exemples conformes, chaque code déclaré a son scénario, champ inconnu
#      refusé) et **scénarios joués sur la vraie base** : chaque code déclaré est produit.
# Repris de Carnet (harness/contrat.sh, commit 0599224c, licence MIT, AVIS-TIERS.md), adapté :
# en conteneur, sans client Rust ni catalogue MCP, avec les scénarios joués sur PostgreSQL.
#
# `--regenerer` réécrit les quatre fichiers (les trois ci-dessus et openapi/export-comptable.colonnes.json, story 7.5) (à relire et commiter) au lieu de comparer.
# DF_CONTRAT_CIBLE=<dossier> compare les fichiers de ce dossier (une copie du dépôt, pour les tests
# du socle) au lieu de ceux du dépôt ; DF_CONTRAT_ETAPES=comparer ne joue que les étapes 1 et 2.
# Exit 0 = 🟢, 1 = 🔴.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CIBLE="${DF_CONTRAT_CIBLE:-$ROOT}"
ETAPES="${DF_CONTRAT_ETAPES:-tout}"
source "$ROOT/harness/ensure-images.sh"; ensure_rust_image; ensure_visual_image
fail=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; fail=1; }
cargo_() { docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local cargo "$@"; }
# Modules npm du paquet frontend, installés dans le conteneur (jamais sur le poste), au nom de
# l'utilisateur du poste ; réinstallés seulement si le verrou a changé.
node_() { docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -v "$CIBLE":/cible -w /app/frontend devis-factures-visual:local bash -lc "$1"; }
NPM_PRET='[ -f node_modules/.verrou ] && cmp -s package-lock.json node_modules/.verrou || { npm ci --no-audit --no-fund >/dev/null 2>&1 && cp package-lock.json node_modules/.verrou; }'

if [ "${1:-}" = "--regenerer" ]; then
  cargo_ run -q -p df-http --bin openapi openapi/api.json \
    && cargo_ run -q -p df-http --bin openapi -- --copie openapi/copie.schema.json \
    && cargo_ run -q -p df-http --bin openapi -- --colonnes-export openapi/export-comptable.colonnes.json \
    && cargo_ run -q -p df-http --bin openapi -- --documents-conserves openapi/documents-conserves.schema.json \
    && node_ "$NPM_PRET && ./node_modules/.bin/openapi-typescript ../openapi/api.json -o src/genere/api.ts >/dev/null" \
    && echo "contrat : openapi/api.json, openapi/copie.schema.json, openapi/export-comptable.colonnes.json, openapi/documents-conserves.schema.json et frontend/src/genere/api.ts régénérés (à relire, puis commiter)"
  exit $?
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/df-contrat.XXXXXX")"; trap 'rm -rf "$tmp"' EXIT
chmod 777 "$tmp"

# 1. Le document commité est celui que le code produit.
if cargo_ run -q -p df-http --bin openapi > "$tmp/api.json" 2>"$tmp/cargo.log"; then
  if diff -q "$tmp/api.json" "$CIBLE/openapi/api.json" >/dev/null; then ok "openapi/api.json = document généré depuis le code"
  else ko "openapi/api.json dérive du code (modifié à la main, ou route ajoutée ou retirée) : bash harness/run-contract.sh --regenerer"; diff "$tmp/api.json" "$CIBLE/openapi/api.json" | head -8; fi
else ko "le programme d'export du contrat ne compile pas"; tail -20 "$tmp/cargo.log"; fi
# 1 bis. Story 1.5 : le schéma commité de la copie des données est celui que les types produisent.
if cargo_ run -q -p df-http --bin openapi -- --copie > "$tmp/copie.schema.json" 2>"$tmp/cargo-copie.log"; then
  if diff -q "$tmp/copie.schema.json" "$CIBLE/openapi/copie.schema.json" >/dev/null 2>&1; then ok "openapi/copie.schema.json = schéma de la copie généré depuis le code"
  else ko "openapi/copie.schema.json dérive du code (modifié à la main, ou types de la copie changés) : bash harness/run-contract.sh --regenerer"; diff "$tmp/copie.schema.json" "$CIBLE/openapi/copie.schema.json" 2>&1 | head -8; fi
else ko "le programme d'export du schéma de la copie ne compile pas"; tail -20 "$tmp/cargo-copie.log"; fi
# 1 ter. Story 7.5 : la liste commitée des colonnes de l'export comptable est celle que la ligne d'export produit.
if cargo_ run -q -p df-http --bin openapi -- --colonnes-export > "$tmp/colonnes.json" 2>"$tmp/cargo-colonnes.log"; then
  if diff -q "$tmp/colonnes.json" "$CIBLE/openapi/export-comptable.colonnes.json" >/dev/null 2>&1; then ok "openapi/export-comptable.colonnes.json = colonnes de l'export générées depuis le code"
  else ko "openapi/export-comptable.colonnes.json dérive du code (modifié à la main, ou ligne d'export changée) : bash harness/run-contract.sh --regenerer"; diff "$tmp/colonnes.json" "$CIBLE/openapi/export-comptable.colonnes.json" 2>&1 | head -8; fi
else ko "le programme d'export des colonnes de l'export comptable ne compile pas"; tail -20 "$tmp/cargo-colonnes.log"; fi
# 1 quater. Story 8.2 : le schéma commité de l'archive des documents conservés d'un compte fermé est celui que les types produisent.
if cargo_ run -q -p df-http --bin openapi -- --documents-conserves > "$tmp/conserves.schema.json" 2>"$tmp/cargo-conserves.log"; then
  if diff -q "$tmp/conserves.schema.json" "$CIBLE/openapi/documents-conserves.schema.json" >/dev/null 2>&1; then ok "openapi/documents-conserves.schema.json = schéma des documents conservés généré depuis le code"
  else ko "openapi/documents-conserves.schema.json dérive du code (modifié à la main, ou types changés) : bash harness/run-contract.sh --regenerer"; diff "$tmp/conserves.schema.json" "$CIBLE/openapi/documents-conserves.schema.json" 2>&1 | head -8; fi
else ko "le programme d'export du schéma des documents conservés ne compile pas"; tail -20 "$tmp/cargo-conserves.log"; fi

# 2. Le client commité est celui que le document produit ; sans `any` ; le client unique compile.
if node_ "$NPM_PRET && ./node_modules/.bin/openapi-typescript /cible/openapi/api.json -o /tmp/api.ts >/dev/null 2>&1 && cmp -s /tmp/api.ts /cible/frontend/src/genere/api.ts"; then
  ok "frontend/src/genere/api.ts = client généré depuis le document"
else ko "frontend/src/genere/api.ts dérive du document (modifié à la main, ou non régénéré) : bash harness/run-contract.sh --regenerer"; fi
if grep -nE '\bany\b' "$CIBLE/frontend/src/genere/api.ts" | grep -vE '^[0-9]+:\s*(//|\*|/\*)' | grep -q .; then ko "api.ts contient un any"; else ok "client TypeScript sans any"; fi
if node_ "$NPM_PRET && ./node_modules/.bin/tsc --noEmit -p . >/tmp/tsc.log 2>&1 || { cat /tmp/tsc.log; exit 1; }"; then ok "le client unique compile contre le client généré (tsc)"; else ko "frontend : tsc en erreur"; fi

if [ "$ETAPES" != comparer ]; then
  # 3. Une route sans annotation ne compile pas (et la même, annotée, compile).
  if cargo_ test -q -p df-http --doc catalogue > "$tmp/doc.log" 2>&1; then ok "route sans annotation : la compilation échoue (doctest compile_fail), annotée : elle compile"
  else ko "doctests du catalogue"; tail -20 "$tmp/doc.log"; fi
  # 4. Tests du document et scénarios joués sur la vraie base (login sans privilège, base remise à neuf).
  ensure_postgres && reset_schema
  if docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
       cargo test -q -p df-http --test contrat -- --include-ignored --nocapture > "$tmp/contrat.log" 2>&1; then
    ok "document : exemples conformes, chaque code déclaré a son scénario, champ inconnu refusé ; scénarios joués sur la base : $(grep -o 'scénarios : [0-9]* joué(s)' "$tmp/contrat.log" | sort -u | tr '\n' ' ')"
    ok "accès croisé (1.4) : $(grep -o 'scénarios croisés (1.4) : .*' "$tmp/contrat.log" | head -1 | sed 's/^scénarios croisés (1.4) : //')"
    ok "listes préparées, nommées (S4V1-E1) : $(grep -o 'listes préparées (ressource unique du compte) : .*' "$tmp/contrat.log" | head -1 | sed 's/^listes préparées (ressource unique du compte) : //')"
  else ko "tests de contrat"; grep -E 'panicked|assert|FAILED|error' "$tmp/contrat.log" | head -20; fi
  reset_schema
fi

echo ""
if [ "$fail" = 0 ]; then echo "contrat: 🟢 spec et client à jour, chaque code déclaré produit"; else echo "contrat: 🔴"; fi
exit "$fail"
