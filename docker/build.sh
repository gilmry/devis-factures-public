#!/usr/bin/env bash
# Construit les images du kit à partir de bases PUBLIQUES (aucune image privée requise).
# À lancer une fois après clone. Idempotent.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "▶ devis-factures-rust:local (rust:1.97.0-slim-bookworm)…"
docker build -q -t devis-factures-rust:local -f "$ROOT/docker/rust.Dockerfile" "$ROOT/docker" >/dev/null

echo "▶ devis-factures-visual:local (node:22-bookworm + Chromium Playwright)…"
docker build -q -t devis-factures-visual:local "$ROOT/harness/visual" >/dev/null

echo "▶ devis-factures-plancher:local (rust + cargo-cyclonedx + cargo-audit, figés par empreinte)…"
docker build -q -t devis-factures-plancher:local -f "$ROOT/docker/plancher.Dockerfile" "$ROOT/docker" >/dev/null

echo "✓ images prêtes : devis-factures-rust:local, devis-factures-visual:local, devis-factures-plancher:local"
echo "  (PostgreSQL est lancé à la demande par les gates — image publique postgres:16)"
