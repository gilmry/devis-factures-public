#!/usr/bin/env bash
# CI local — rejoue tous les gates (mêmes commandes qu'en CI, DRY). Images sur bases publiques,
# construites à froid par ensure-images.sh. « Clone → bash docker/build.sh → bash harness/ci.sh ».
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
run() { echo ""; echo "▶ $*"; "$@"; }

run bash "$ROOT/harness/plancher.sh"        # plancher : secrets (bloquant), SBOM, dépendances, licences (rapports)
run bash "$ROOT/harness/verify.sh"          # structurel (G1/G2/H1/C1/N1)
run bash "$ROOT/harness/run-contract.sh"    # client TYPÉ api.ts à jour vs OpenAPI (anti-drift)
run bash "$ROOT/harness/run-tests.sh"       # domaine + application (cargo test, sans DB)
run bash "$ROOT/harness/run-integration.sh" # PostgreSQL réel, login sans privilège — adaptateurs sqlx (seul adaptateur, ADR-006)
run bash "$ROOT/harness/e2e-smoke.sh"       # serveur actix réel (correctness HTTP)
run bash "$ROOT/harness/run-visual.sh"      # régression d'apparence (goldens Chromium)
run bash "$ROOT/harness/run-socle.sh"       # quatre classes de tests des stories de harnais (harness/tests/)
run bash "$ROOT/harness/repeter-deploiement.sh" # déploiement répété sur une cible jetable (Debian 12, sans compilateur)

echo ""
echo "CI: 🟢 tous les gates bloquants sont verts."
