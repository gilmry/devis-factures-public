#!/usr/bin/env bash
# Gate `visuel` — régression d'apparence par goldens (Chromium). DF_VISUAL_MODE=capture|compare.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${DF_VISUAL_MODE:-compare}"
source "$ROOT/harness/ensure-images.sh"; ensure_visual_image; ensure_visual_modules

cid=$(bash "$ROOT/harness/serve.sh")
trap 'docker stop "$cid" >/dev/null 2>&1 || true' EXIT

# Sans exec : le trap doit arrêter le serveur une fois les comparaisons finies. Les goldens de
# l'îlot d'exemple du kit (page-taches, ilot-taches) sont retirés avec lui (E67).
# S0.7 : page du gabarit à 360 px (téléphone d'abord, CSP, page introuvable), golden gabarit-360.png.
docker run --rm --network host --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -w /app/harness/visual \
  -e DF_VISUAL_MODE="$MODE" -e DF_VISUAL_BASE_URL=http://127.0.0.1:8080 \
  devis-factures-visual:local node gabarit.mjs
# S0.13 : le MÊME parcours que le gate e2e, goldens à 360 px (parcours-*.png).
bash "$ROOT/harness/parcours.sh" visuel
