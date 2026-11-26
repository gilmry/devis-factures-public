#!/usr/bin/env bash
# S0.5 — erreurs d'une seule façon, route de santé, fichier d'avis des pièces reprises. Ici, la part
# « harnais » de ses quatre classes : le fichier d'avis, son contrôle AV1 et la règle de provenance.
# La traduction des erreurs et la santé sont prouvées par les tests Rust de `http` (gate `unit`,
# étiquetés @happy, @negative, @edge, @security) et par le gate `e2e` (santé sur la vraie base).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.5]"
AVIS="$RACINE/AVIS-TIERS.md"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -q "$2"; }
# Lignes de la liste des pièces (hors en-tête et séparateur).
pieces() { awk '/<!-- pieces:debut -->/{d=1;next} /<!-- pieces:fin -->/{d=0} d' "$1" | grep -E '^\|' \
  | grep -vE '^\|[[:space:]]*-|^\|[[:space:]]*Fichier d.arrivée'; }

# --- @happy : le fichier d'avis existe, avec la licence, la mention et une liste non vide ; verify vert.
verifier "@happy AVIS-TIERS.md existe à la racine" test -f "$AVIS"
verifier "@happy il porte le texte de la licence MIT" grep -q '^MIT License' "$AVIS"
verifier "@happy il porte la mention « © Gilles Maury »" grep -q '© Gilles Maury' "$AVIS"
verifier "@happy sa liste des pièces n'est pas vide" bash -c "$(declare -f pieces); pieces '$AVIS' | grep -q ."
verifier "@happy au moins une pièce de Carnet est listée" bash -c "$(declare -f pieces); pieces '$AVIS' | grep -q '| Carnet |'"
verifier "@happy verify vert (contrôle AV1)" bash -c "bash '$RACINE/harness/verify.sh' | grep -q '🟢'"

# --- @negative : avis absent, licence ou mention retirée : verify rouge, et nomme la règle.
C="$(copie_du_depot)"; rm -f "$C/AVIS-TIERS.md"
verifier "@negative avis absent : verify rouge (AV1)" verify_rouge "$C" 'AV1: fichier d.avis AVIS-TIERS.md absent'
C="$(copie_du_depot)"; sed -i 's/© Gilles Maury//' "$C/AVIS-TIERS.md"
verifier "@negative mention « © Gilles Maury » retirée : verify rouge" verify_rouge "$C" 'AV1: .*© Gilles Maury'
C="$(copie_du_depot)"; sed -i 's/^MIT License$/Licence inconnue/' "$C/AVIS-TIERS.md"
verifier "@negative texte de la licence MIT retiré : verify rouge" verify_rouge "$C" 'AV1: .*licence MIT'

# --- @edge : avis présent mais liste vide ; pièce dont le fichier d'arrivée n'existe pas ; commit
# d'origine mal écrit ; origine inconnue.
C="$(copie_du_depot)"
python3 -I - "$C/AVIS-TIERS.md" <<'PY'
import re, sys
f = sys.argv[1]; s = open(f).read()
s = re.sub(r"(<!-- pieces:debut -->\n\| Fichier d'arrivée.*?\n\|---.*?\n).*?(<!-- pieces:fin -->)", r"\1\2", s, flags=re.S)
open(f, "w").write(s)
PY
verifier "@edge avis présent mais liste vide : verify rouge (AV1)" verify_rouge "$C" 'AV1: liste des pièces reprises vide'
C="$(copie_du_depot)"; sed -i 's/<!-- pieces:fin -->/| `nulle-part\/absent.rs` | Carnet | `x.rs` | `0599224c` |\n<!-- pieces:fin -->/' "$C/AVIS-TIERS.md"
verifier "@edge pièce listée dont le fichier d'arrivée n'existe pas : verify rouge" verify_rouge "$C" 'AV1: fichier d.arrivée absent du dépôt : « nulle-part/absent.rs »'
C="$(copie_du_depot)"; sed -i 's/<!-- pieces:fin -->/| `AGENTS.md` | Carnet | `x.rs` | `pas-un-commit` |\n<!-- pieces:fin -->/' "$C/AVIS-TIERS.md"
verifier "@edge commit d'origine mal écrit : verify rouge" verify_rouge "$C" "AV1: commit d'origine absent ou mal écrit"
C="$(copie_du_depot)"; sed -i 's/<!-- pieces:fin -->/| `AGENTS.md` | Ailleurs | `x.rs` | `0599224c` |\n<!-- pieces:fin -->/' "$C/AVIS-TIERS.md"
verifier "@edge origine inconnue : verify rouge" verify_rouge "$C" 'AV1: origine inconnue « Ailleurs »'

# --- @security : règle de provenance. Chaque pièce de Carnet listée est entrée par un commit dont le
# message cite son fichier d'origine et son commit d'origine, et ce commit porte aussi la ligne d'avis.
# (Joué sur l'historique du dépôt ; une copie sans historique ne prouverait rien.)
provenance() {
  local l arrivee source commit sha manque=0
  while IFS= read -r l; do
    arrivee="$(printf '%s' "$l" | awk -F'|' '{print $2}' | grep -oE '`[^`]+`' | head -1 | tr -d '`')"
    source="$(printf '%s' "$l" | awk -F'|' '{print $4}' | grep -oE '`[^`]+`' | head -1 | tr -d '`')"
    commit="$(printf '%s' "$l" | awk -F'|' '{print $5}' | grep -oE '[0-9a-f]{7,40}' | head -1)"
    # Le commit qui a fait entrer la ligne d'avis de la pièce ; il doit aussi toucher son fichier.
    sha="$(git -C "$RACINE" log --format=%H -S"| \`$arrivee\` |" -- AVIS-TIERS.md | tail -1)"
    if [ -z "$sha" ]; then echo "    $arrivee : aucun commit n'a fait entrer sa ligne d'avis"; manque=1; continue; fi
    git -C "$RACINE" show --format= --name-only "$sha" | grep -qxF "$arrivee" \
      || { echo "    $arrivee : le commit ${sha:0:7} de sa ligne d'avis ne touche pas le fichier"; manque=1; }
    git -C "$RACINE" show -s --format=%B "$sha" | grep -qF "$source" \
      || { echo "    $arrivee : le message de ${sha:0:7} ne cite pas « $source »"; manque=1; }
    git -C "$RACINE" show -s --format=%B "$sha" | grep -qF "${commit:0:8}" \
      || { echo "    $arrivee : le message de ${sha:0:7} ne cite pas le commit « ${commit:0:8} »"; manque=1; }
  done < <(pieces "$AVIS" | grep '| Carnet |')
  return "$manque"
}
if git -C "$RACINE" rev-parse --git-dir >/dev/null 2>&1 && [ "$(git -C "$RACINE" rev-list --count HEAD)" -gt 1 ]; then
  verifier "@security chaque pièce de Carnet a son commit, qui cite fichier et commit d'origine, avec sa ligne d'avis" provenance
else
  ok "@security provenance : historique absent (copie), contrôle joué sur le dépôt"
fi
verifier "@security aucun fichier de Carnet n'entre par un chemin hors du dépôt (aucun lien vers ../rmm)" \
  bash -c "! git -C '$RACINE' ls-files -s | awk '\$1==\"120000\"' | grep -q ."

fin S0.5
