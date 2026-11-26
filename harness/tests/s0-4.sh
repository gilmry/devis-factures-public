#!/usr/bin/env bash
# S0.4 — quatre crates étanches et la frontière du cœur homologable. Quatre classes de tests
# (backlog, Sprint 0). Chaque dépendance interdite est posée dans une COPIE du dépôt, jamais dans
# le dépôt ; `verify` doit alors échouer, et nommer la règle (contrôle D1 ou H1).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.4]"

# verify_rouge <copie> <motif attendu dans la sortie> : verify échoue et dit pourquoi.
verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -q "$2"; }
ajouter_dep() {  # ajouter_dep <copie> <crate> <ligne de dépendance> [section]
  local f="$1/$2/Cargo.toml" section="${4:-dependencies}"
  python3 -I - "$f" "$3" "$section" <<'PY'
import sys
f, ligne, section = sys.argv[1], sys.argv[2], sys.argv[3]
s = open(f).read()
tete = f"[{section}]\n"
s = s.replace(tete, tete + ligne + "\n", 1) if tete in s else s + f"\n{tete}{ligne}\n"
open(f, "w").write(s)
PY
}

# --- @happy : découpage en quatre crates, cœur à part, verify vert (les autres gates : ci.sh).
membres() { grep -q 'members = \["coeur", "coeur-adaptateurs", "domaine", "application", "adaptateurs", "http"\]' "$RACINE/Cargo.toml"; }
verifier "@happy l'espace de travail a les quatre crates de l'hexagone et les deux du cœur" membres
verifier "@happy verify vert sur le découpage" bash -c "bash '$RACINE/harness/verify.sh' | grep -q '🟢'"
# Les crates du cœur étaient vides au départ ; elles se peuplent à partir de S0.11 (écart de la voie 2
# de B0b) : le test garde ce qui ne change pas, leur présence et leur documentation de frontière.
verifier "@happy les crates du cœur existent et portent leur frontière (ADR-016, point 6 bis)" \
  bash -c "grep -q 'point 6 bis' '$RACINE/coeur/src/lib.rs' && grep -q 'point 6 bis' '$RACINE/coeur-adaptateurs/src/lib.rs'"

# --- @negative : dépendance interdite ajoutée à l'essai → verify échoue.
C="$(copie_du_depot)"; ajouter_dep "$C" domaine 'actix-web = "4"'
verifier "@negative domaine → actix-web : verify rouge (D1)" verify_rouge "$C" 'D1: domaine dépend de « actix-web »'
C="$(copie_du_depot)"; ajouter_dep "$C" application 'adaptateurs.workspace = true'
verifier "@negative application → adaptateurs : verify rouge (D1)" verify_rouge "$C" 'D1: application dépend de « adaptateurs »'
C="$(copie_du_depot)"; ajouter_dep "$C" domaine 'application = { path = "../application" }'
verifier "@negative domaine → application : verify rouge (D1)" verify_rouge "$C" 'D1: domaine dépend de « application »'
C="$(copie_du_depot)"; printf '\npub fn fuite() { let _ = sqlx::Error::PoolClosed; }\n' >> "$C/application/src/lib.rs"
verifier "@negative application qui appelle sqlx dans son code : verify rouge (H1)" verify_rouge "$C" 'H1:'
C="$(copie_du_depot)"; ajouter_dep "$C" coeur 'domaine.workspace = true'
verifier "@negative coeur → domaine (hors du cœur) : verify rouge (D1)" verify_rouge "$C" 'D1: coeur dépend de « domaine »'
C="$(copie_du_depot)"; ajouter_dep "$C" coeur-adaptateurs 'adaptateurs = { path = "../adaptateurs" }'
verifier "@negative coeur-adaptateurs → adaptateurs : verify rouge (D1)" verify_rouge "$C" 'D1: coeur-adaptateurs (cœur homologable) dépend de « adaptateurs »'

# --- @edge : la même dépendance interdite, par un chemin indirect ou sous une autre forme.
crate_relais() {  # crate_relais <copie> <nom> <ligne de dépendance> : une crate du dépôt qui tire <ligne>
  mkdir -p "$1/$2/src"; : > "$1/$2/src/lib.rs"
  printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n%s\n' "$2" "$3" > "$1/$2/Cargo.toml"
  sed -i "s/^members = \[/members = [\"$2\", /" "$1/Cargo.toml"
}
C="$(copie_du_depot)"; crate_relais "$C" relais 'actix-web = "4"'; ajouter_dep "$C" application 'relais = { path = "../relais" }'
verifier "@edge application → relais (crate du dépôt) → actix-web : verify rouge, les deux nommées" \
  bash -c "$(declare -f verify_rouge); verify_rouge '$C' 'application dépend de « relais »' && verify_rouge '$C' 'application dépend de « actix-web »'"
C="$(copie_du_depot)"; crate_relais "$C" relais 'adaptateurs = { path = "../adaptateurs" }'; ajouter_dep "$C" domaine 'relais = { path = "../relais" }'
verifier "@edge domaine → relais → adaptateurs : verify rouge" verify_rouge "$C" 'domaine dépend de « adaptateurs »'
C="$(copie_du_depot)"; crate_relais "$C" relais 'domaine.workspace = true'; ajouter_dep "$C" coeur-adaptateurs 'relais = { path = "../relais" }'
verifier "@edge coeur-adaptateurs → relais → domaine : verify rouge" verify_rouge "$C" 'coeur-adaptateurs (cœur homologable) dépend de « domaine »'
C="$(copie_du_depot)"; printf '\n[dependencies.sqlx]\nversion = "0.8"\n' >> "$C/domaine/Cargo.toml"
verifier "@edge dépendance écrite en table ([dependencies.sqlx]) : verify rouge" verify_rouge "$C" 'domaine dépend de « sqlx »'
C="$(copie_du_depot)"; printf '\n[target.'"'"'cfg(unix)'"'"'.dependencies]\ntokio = "1"\n' >> "$C/application/Cargo.toml"
verifier "@edge dépendance par cible ([target.'cfg(unix)'.dependencies]) : verify rouge" verify_rouge "$C" 'application dépend de « tokio »'
C="$(copie_du_depot)"; ajouter_dep "$C" domaine 'serde = "1"' build-dependencies
verifier "@edge dépendance de construction ([build-dependencies]) : verify rouge" verify_rouge "$C" 'domaine dépend de « serde »'
C="$(copie_du_depot)"; ajouter_dep "$C" application 'tokio.workspace = true' dev-dependencies
verifier "@edge témoin : une dépendance de test seule ([dev-dependencies]) reste permise" bash -c "bash '$C/harness/verify.sh' | grep -q '🟢'"
C="$(copie_du_depot)"; rm -rf "$C/domaine/src"
verifier "@edge dossier de sources absent : verify rouge, jamais vert sur un chemin vide" verify_rouge "$C" 'domaine/src absent'

# --- @security : le domaine ne tire aucune bibliothèque externe ; il ne dépend que de `coeur` (décision
# E12 de l'architecture v0.9, critère de S0.4 : « aucune bibliothèque externe » ; le cœur est du dépôt,
# bibliothèque standard seule), et `coeur` de rien.
deps_declarees() { awk '/^\[dependencies\]/{d=1;next} /^\[/{d=0} d && /^[A-Za-z0-9_-]/{sub(/[ .=].*/,""); print}' "$1"; }
domaine_hors_coeur() {
  local d; d="$(deps_declarees "$RACINE/domaine/Cargo.toml" | grep -vx coeur)"
  [ -z "$d" ] || { echo "    domaine dépend de : $d"; return 1; }
  [ -z "$(deps_declarees "$RACINE/coeur/Cargo.toml")" ] || { echo "    coeur a des dépendances"; return 1; }
}
verifier "@security domaine : aucune dépendance hors de coeur ; coeur : aucune (bibliothèque standard seule)" domaine_hors_coeur
lock_hors_coeur() {  # dans le verrou résolu : domaine ne tire que coeur, coeur ne tire rien
  local bloc
  bloc="$(awk -v RS='' 'index($0, "name = \"domaine\"\n") {print}' "$RACINE/Cargo.lock")"
  [ -n "$bloc" ] || { echo "    domaine absent de Cargo.lock"; return 1; }
  [ -z "$(printf '%s\n' "$bloc" | awk '/^dependencies = \[/{d=1;next} /^\]/{d=0} d' | tr -d ' ",' | grep -vx coeur)" ] \
    || { echo "    domaine tire autre chose que coeur dans Cargo.lock"; return 1; }
  bloc="$(awk -v RS='' 'index($0, "name = \"coeur\"\n") {print}' "$RACINE/Cargo.lock")"
  [ -n "$bloc" ] || { echo "    coeur absent de Cargo.lock"; return 1; }
  ! printf '%s' "$bloc" | grep -q '^dependencies = \[' || { echo "    coeur a des dépendances dans Cargo.lock"; return 1; }
}
verifier "@security Cargo.lock résolu : domaine ne tire que coeur, coeur ne tire rien" lock_hors_coeur
C="$(copie_du_depot)"; ajouter_dep "$C" domaine 'coeur-adaptateurs.workspace = true'
verifier "@security domaine → coeur-adaptateurs (du cœur, mais pas coeur) : verify rouge (D1)" verify_rouge "$C" 'D1: domaine dépend de « coeur-adaptateurs »'
C="$(copie_du_depot)"; ajouter_dep "$C" domaine 'serde = "1"'
verifier "@security domaine → serde (bibliothèque externe, même anodine) : verify rouge" verify_rouge "$C" 'domaine dépend de « serde »'

fin S0.4
