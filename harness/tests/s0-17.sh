#!/usr/bin/env bash
# S0.17 — le cœur homologable a sa version et son empreinte ; contrôle HOM1 de `verify` (rapport
# non bloquant ; dépendances figées, bloquant). Tout est éprouvé sur des COPIES du dépôt (dépôt git
# neuf d'un commit, sans étiquette), jamais sur le dépôt ; aucune étiquette n'est posée sur le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.17]"

empreinte() { python3 -I "$1/harness/empreinte-coeur.py" "$1" --empreinte; }
verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
commit() { git -C "$1" add -A && git -C "$1" -c user.name=socle -c user.email=socle@exemple.invalid commit -qm "$2"; }
E0="$(empreinte "$RACINE")"

# --- @happy
verifier "@happy empreinte du cœur calculée (SHA-256)" bash -c "[[ '$E0' =~ ^[0-9a-f]{64}$ ]]"
C="$(copie_du_depot)"
verifier "@happy verify produit le rapport HOM1 (version, empreinte) et reste vert" \
  bash -c "bash '$C/harness/verify.sh' | grep -q 'ℹ empreinte : ' && grep -q 'version : coeur' '$C/rapports/hom1/rapport.txt'"
C="$(copie_du_depot)"; find "$C/coeur/src" -mindepth 1 -maxdepth 1 ! -name lib.rs -exec rm -rf {} +
verifier "@happy cœur presque vide puis peuplé : deux empreintes différentes" bash -c "[ \"\$(python3 -I '$C/harness/empreinte-coeur.py' '$C' --empreinte)\" != '$E0' ]"
V="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$RACINE/coeur/Cargo.toml")"
verifier "@happy version du cœur ($V) : mêmes versions des deux crates et tête du journal" \
  bash -c "[ -n '$V' ] && python3 -I '$RACINE/harness/empreinte-coeur.py' '$RACINE' --rapport | grep -qF 'version : coeur $V, coeur-adaptateurs $V ; journal : $V'"

# --- @negative : aucune étiquette précédente : le rapport le dit, part du premier commit, ne bloque pas.
C="$(copie_du_depot)"
verifier "@negative aucune étiquette : le rapport le dit et verify reste vert" \
  bash -c "s=\"\$(bash '$C/harness/verify.sh')\" && printf '%s' \"\$s\" | grep -q 'aucune étiquette coeur-v\* : changements comptés depuis le premier commit'"
C="$(copie_du_depot)"; rm "$C/coeur-adaptateurs/src/catalogue.rs"
verifier "@negative catalogue illisible : verify rouge, jamais un rapport muet" verify_rouge "$C" 'HOM1: rapport impossible'

# --- @edge
C="$(copie_du_depot)"; printf '\n// commentaire hors du cœur\n' >> "$C/domaine/src/lib.rs"; printf '\n# note\n' >> "$C/profils/fixtures/fr.toml"; printf '\n# note\n' >> "$C/profils/ne.attendus.toml"
verifier "@edge changement hors du cœur, fixture et attendus modifiés : empreinte inchangée" bash -c "[ \"\$(python3 -I '$C/harness/empreinte-coeur.py' '$C' --empreinte)\" = '$E0' ]"
C="$(copie_du_depot)"; sed -i -E 's/^revision = ([0-9]+)$/revision = 9\1/' "$C/profils/ne.toml"
verifier "@edge révision d'un profil embarqué : empreinte changée" bash -c "[ \"\$(python3 -I '$C/harness/empreinte-coeur.py' '$C' --empreinte)\" != '$E0' ]"
C="$(copie_du_depot)"; git -C "$C" tag "coeur-v$V"; printf '\n// correctif\n' >> "$C/coeur/src/lib.rs"; commit "$C" "correctif du cœur"
printf '\n// hors du cœur\n' >> "$C/domaine/src/lib.rs"; commit "$C" "hors du cœur"
verifier "@edge depuis la dernière étiquette : un seul commit du cœur rapporté" \
  bash -c "r=\"\$(python3 -I '$C/harness/empreinte-coeur.py' '$C' --rapport)\"; printf '%s' \"\$r\" | grep -q 'dernière étiquette : coeur-v$V' && printf '%s' \"\$r\" | grep -q 'commits qui touchent le cœur : 1'"

# --- @security
C="$(copie_du_depot)"; sed -i 's/^\[dependencies\]$/[dependencies]\nserde = "1"/' "$C/coeur-adaptateurs/Cargo.toml"
verifier "@security dépendance du cœur non figée : verify rouge" verify_rouge "$C" 'HOM1: coeur-adaptateurs : dépendance « serde » non figée'
C="$(copie_du_depot)"; sed -i 's/^\[dependencies\]$/[dependencies]\nserde = { version = "=1.0.228", default-features = false }/' "$C/coeur-adaptateurs/Cargo.toml"
verifier "@security dépendance figée à une version exacte : admise par HOM1" bash -c "python3 -I '$C/harness/empreinte-coeur.py' '$C' --controle"
C="$(copie_du_depot)"; sed -i 's/^\[dependencies\]$/[dependencies]\nailleurs = { path = "..\/..\/ailleurs" }/' "$C/coeur-adaptateurs/Cargo.toml"
verifier "@security dépendance par chemin hors du cœur (crate non membre) : verify rouge (E30 fermé)" verify_rouge "$C" 'dépend de « ailleurs » par chemin'
C="$(copie_du_depot)"
python3 -I - "$C/Cargo.lock" <<'PY'
import sys, re
f = sys.argv[1]; s = open(f).read()
s = re.sub(r'(name = "coeur-adaptateurs"\nversion = "[^"]+"\ndependencies = \[\n)', r'\1 "fauxdep",\n', s)
s += '\n[[package]]\nname = "fauxdep"\nversion = "1.2.3"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "00"\n'
open(f, "w").write(s)
PY
verifier "@security une dépendance ajoutée au cœur apparaît au rapport et change l'empreinte" \
  bash -c "python3 -I '$C/harness/empreinte-coeur.py' '$C' --rapport | grep -q 'fauxdep 1.2.3' && [ \"\$(python3 -I '$C/harness/empreinte-coeur.py' '$C' --empreinte)\" != '$E0' ]"
verifier "@security aucun profil de fixture dans l'empreinte livrée" \
  bash -c "! python3 -I '$RACINE/harness/empreinte-coeur.py' '$RACINE' --rapport | grep -q 'fixtures/'"

fin S0.17
