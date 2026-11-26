#!/usr/bin/env bash
# Outils communs des tests du socle (harness/tests/s0-*.sh), sourcés, jamais lancés seuls.
# Chaque test est étiqueté par sa classe (@happy, @negative, @edge, @security) ; un échec met
# ECHECS à 1 sans arrêter les suivants. Les fixtures négatives (secret d'essai, dépendance
# interdite…) ne sont JAMAIS écrites dans le dépôt : seulement dans une copie temporaire.
RACINE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ECHECS=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; ECHECS=1; }
verifier() { local libelle="$1"; shift; if "$@"; then ok "$libelle"; else ko "$libelle"; fi; }

# Copie du dépôt tel qu'il est (fichiers suivis et nouveaux, sans les ignorés) dans un dossier
# temporaire, avec un dépôt git neuf d'un seul commit ; affiche son chemin.
copie_du_depot() {
  # Préfixe propre au script (son PID, `$$`, le même dans les sous-coquilles) : le ménage d'un autre
  # script, ou d'un autre arbre de travail qui joue le gate en même temps, ne touche pas ces copies.
  local dest; dest="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$$.XXXXXX")"
  (cd "$RACINE" && git ls-files -co --exclude-standard -z | while IFS= read -r -d '' f; do
     [ -e "$f" ] && printf '%s\0' "$f"; done | tar --null -T - -cf -) | tar -xf - -C "$dest"
  git -C "$dest" init -q && git -C "$dest" add -A \
    && git -C "$dest" -c user.name=socle -c user.email=socle@exemple.invalid commit -qm copie
  echo "$dest"
}
nettoyer_copies() { rm -rf "${TMPDIR:-/tmp}"/df-socle-"$$".* 2>/dev/null || true; }

fin() {  # fin <nom de la story>
  echo ""
  if [ "$ECHECS" = 0 ]; then echo "socle $1: 🟢"; else echo "socle $1: 🔴"; fi
  return "$ECHECS"
}
