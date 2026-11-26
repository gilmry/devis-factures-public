#!/usr/bin/env bash
# run-demo.sh — documentation vidéo vivante (preuve de valeur, NON bloquant).
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/harness/ensure-images.sh"; ensure_visual_image; ensure_visual_modules
[ -e "$ROOT/harness/demo/node_modules" ] || ln -s ../visual/node_modules "$ROOT/harness/demo/node_modules"

cid=$(bash "$ROOT/harness/serve.sh")
trap 'docker stop "$cid" >/dev/null 2>&1 || true' EXIT

# S0.13 : le MÊME parcours que les gates e2e et visuel, filmé en cadence (une action par seconde).
# Le film de l'îlot d'exemple du kit est retiré avec lui (E67).
bash "$ROOT/harness/parcours.sh" film
docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -w /app/harness/demo devis-factures-visual:local node assembler-vitrine.mjs

echo ""
echo "doc vivante: 🟢 → harness/demo/vitrine/index.html"
