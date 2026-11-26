#!/usr/bin/env bash
# S0.1 — le kit posé dans le dépôt, vert à froid. Quatre classes de tests (backlog, Sprint 0).
# @happy du clone neuf : c'est la barrière elle-même (ci.sh sur un clone neuf, deux fois), tenue par
# gate-runner ; ici, ce qu'un gate peut prouver de l'intérieur.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
source "$RACINE/harness/ensure-images.sh"
trap nettoyer_copies EXIT
echo "[S0.1]"

# --- @happy : chaque gate de l'AGENTS.md a une commande qui existe, se lit, et le conteneur la sert.
gates_documentes() {
  local manque=0 script
  for script in $(grep -oE '`bash harness/[a-z-]+\.sh`|bash harness/[a-z-]+\.sh' "$RACINE/AGENTS.md" \
                  | grep -oE 'harness/[a-z-]+\.sh' | sort -u); do
    [ -f "$RACINE/$script" ] && bash -n "$RACINE/$script" || { echo "    commande absente ou illisible : $script"; manque=1; }
  done
  return "$manque"
}
verifier "@happy chaque commande de gate citée par AGENTS.md existe et se lit (bash -n)" gates_documentes
tous_dans_ci() {
  local g manque=0
  for g in plancher verify run-contract run-tests run-integration e2e-smoke run-visual repeter-deploiement run-socle; do
    grep -q "harness/$g.sh" "$RACINE/harness/ci.sh" || { echo "    $g absent de ci.sh"; manque=1; }
  done
  return "$manque"
}
verifier "@happy ci.sh enchaîne tous les gates bloquants de l'AGENTS.md" tous_dans_ci
verifier "@happy le contrat AGENTS.md donne le code de sortie des gates" grep -q '0 = 🟢' "$RACINE/AGENTS.md"

# --- @negative : une variable obligatoire manque → le programme refuse de démarrer et la nomme.
serveur_sans() {  # serveur_sans <attendu dans le message> <env…>
  local attendu="$1"; shift
  local sortie code
  sortie="$(docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" "$@" \
    devis-factures-rust:local ./target/debug/server 2>&1)" && code=0 || code=$?
  [ "$code" = 78 ] && printf '%s' "$sortie" | grep -q "$attendu"
}
docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local \
  cargo build --quiet --bin server
verifier "@negative sans base configurée : refus de démarrer (78), message qui nomme DF_DATABASE_URL" \
  serveur_sans DF_DATABASE_URL
verifier "@negative DF_DB_HOST sans mot de passe : refus (78), message qui nomme DF_DB_PASSWORD" \
  serveur_sans DF_DB_PASSWORD -e DF_DB_HOST=127.0.0.1

# --- @edge : relancer donne le même résultat ; les gates ne lisent ni ne construisent prototype/.
deux_fois_pareil() {
  local a b
  a="$(bash "$RACINE/harness/verify.sh"; bash "$RACINE/harness/run-contract.sh")"
  b="$(bash "$RACINE/harness/verify.sh"; bash "$RACINE/harness/run-contract.sh")"
  [ "$a" = "$b" ]
}
verifier "@edge verify et contrat relancés deux fois : même sortie" deux_fois_pareil
prototype_ignore() {
  local copie; copie="$(copie_du_depot)"
  # Le prototype reçoit tout ce qu'un gate refuserait : nom d'exemple, mot de passe en dur,
  # migration sans retour, Cargo.toml et package.json cassés.
  mkdir -p "$copie/prototype/src" "$copie/prototype/database/migrations/pending"
  # (noms d'exemple assemblés à l'exécution : ce fichier-ci ne doit pas les contenir, N1)
  printf 'const password = "mot-de-passe-du-prototype";\n// %s %s %s\n' "t""odo" "kit""_actix" "KIT""_X" > "$copie/prototype/src/piege.ts"
  printf 'CREATE TABLE t (id SERIAL);\n' > "$copie/prototype/database/migrations/pending/0001_x.up.sql"
  printf '[package\n' > "$copie/prototype/Cargo.toml"; printf '{ cassé' > "$copie/prototype/package.json"
  bash "$copie/harness/verify.sh" >/dev/null
}
verifier "@edge prototype/ piégé (nom d'exemple, secret, migration, manifestes cassés) : verify reste vert" prototype_ignore
aucun_gate_ne_vise_prototype() {
  ! grep -lE 'prototype/' "$RACINE"/harness/*.sh "$RACINE"/harness/visual/*.mjs "$RACINE"/harness/demo/*.mjs \
      "$RACINE"/docker/* "$RACINE"/Cargo.toml 2>/dev/null | grep -vE 'harness/(verify|gate-lourd|plancher)\.sh$' | grep -q .
}
verifier "@edge aucun script de gate, ni Cargo.toml, ne cite prototype/ (hors exclusions de verify et du plancher)" aucun_gate_ne_vise_prototype

n1_sensible() {
  local copie; copie="$(copie_du_depot)"
  printf '# %s\n' "t""odo-postgres" >> "$copie/harness/ci.sh"
  ! bash "$copie/harness/verify.sh" >/dev/null || return 1
  copie="$(copie_du_depot)"; : > "$copie/harness/$(printf '%s' "kit""_actix").txt"
  ! bash "$copie/harness/verify.sh" >/dev/null
}
verifier "@edge N1 voit un nom d'exemple remis dans un script, puis dans un nom de fichier" n1_sensible

# --- @security : aucun secret dans le dépôt instancié ; l'exemple de configuration est vide.
g1_sensible() {
  local copie; copie="$(copie_du_depot)"
  printf 'pub const X: &str = r#"password = "secret-en-dur""#;\n' >> "$copie/domaine/src/lib.rs"
  ! bash "$copie/harness/verify.sh" >/dev/null
}
verifier "@security G1 voit un mot de passe planté dans src/ (preuve de sensibilité)" g1_sensible
verifier "@security G1 vert sur le dépôt tel qu'il est" bash -c "bash '$RACINE/harness/verify.sh' | grep -q '🟢'"
exemple_vide() {
  [ -f "$RACINE/.env.example" ] || return 1
  ! grep -vE '^[[:space:]]*(#|$)' "$RACINE/.env.example" | grep -vE '^[A-Z0-9_]+=$' | grep -q .
}
verifier "@security .env.example ne porte aucune valeur (toutes les clés sont vides)" exemple_vide
verifier "@security aucun .env suivi par git" bash -c "! git -C '$RACINE' ls-files | grep -E '(^|/)\.env($|\.)' | grep -vx '.env.example' | grep -q ."

fin S0.1
