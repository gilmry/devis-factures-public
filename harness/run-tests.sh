#!/usr/bin/env bash
# Gate `unit` + `bdd` (domaine + application, et tests unitaires des autres crates), sans DB — cargo test via Docker (base publique).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/harness/ensure-images.sh"; ensure_rust_image
# S0.19 : l'empreinte du cœur compilée dans le programme (adaptateurs/build.rs) doit être celle de
# HOM1 ; le test qui les compare la reçoit d'ici.
ATTENDUE="$(python3 -I "$ROOT/harness/empreinte-coeur.py" "$ROOT" --empreinte)"
exec docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" -e DF_EMPREINTE_COEUR_ATTENDUE="$ATTENDUE" \
  devis-factures-rust:local cargo test --quiet --workspace --lib --bins --tests
