#!/usr/bin/env bash
# Décision T13 (2026-11-20) — exceptions d'audit des dépendances Rust, à échéance, datées et
# motivées (harness/plancher/exceptions-audit.toml, lu par harness/plancher/exceptions-audit.py).
# Quatre classes, sur des fichiers temporaires (jamais dans le dépôt).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
T="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$$.XXXXXX")"
trap nettoyer_copies EXIT
echo "[T13 exceptions d'audit]"
LIRE="$RACINE/harness/plancher/exceptions-audit.py"
ecrire() { printf '%s\n' "$2" > "$T/$1.toml"; echo "$T/$1.toml"; }
une() { printf '[[exception]]\nid = "%s"\nmotif = "%s"\npose_le = %s\necheance = %s\n' "$1" "$2" "$3" "$4"; }

# --- @happy : le fichier du dépôt est lu ; chaque exception devient un --ignore.
verifier "@happy le fichier du dépôt est valable aujourd'hui" bash -c "python3 -I '$LIRE' '$RACINE/harness/plancher/exceptions-audit.toml' >/dev/null"
verifier "@happy une exception en cours : --ignore son identifiant" bash -c \
  "[ \"\$(python3 -I '$LIRE' '$(ecrire h "$(une RUSTSEC-2026-0001 'motif' 2026-11-20 2027-05-18)")' --aujourdhui 2026-12-01)\" = '--ignore RUSTSEC-2026-0001' ]"

# --- @negative : une exception échue fait échouer, nommée.
F="$(ecrire n "$(une RUSTSEC-2026-0002 'motif' 2026-11-20 2027-05-18)")"
verifier "@negative exception échue : rouge, nommée" bash -c \
  "! python3 -I '$LIRE' '$F' --aujourdhui 2027-05-19 2>'$T/n.err' >/dev/null && grep -q 'RUSTSEC-2026-0002 : exception échue' '$T/n.err'"

# --- @edge : le jour de l'échéance passe encore ; aucun fichier vide d'exception : rien à ignorer.
verifier "@edge le jour même de l'échéance : vert" bash -c "python3 -I '$LIRE' '$F' --aujourdhui 2027-05-18 >/dev/null"
verifier "@edge aucune exception : vert, aucune option" bash -c "[ -z \"\$(python3 -I '$LIRE' '$(ecrire e '# vide')')\" ]"
verifier "@edge échéance avant la pose : rouge" bash -c "! python3 -I '$LIRE' '$(ecrire e2 "$(une RUSTSEC-2026-0003 'motif' 2026-11-20 2026-11-01)")' --aujourdhui 2026-10-01 2>/dev/null >/dev/null"

# --- @security : sans motif, ou un identifiant qui injecterait une option : rouge, rien d'ignoré en silence.
verifier "@security exception sans motif : rouge" bash -c "! python3 -I '$LIRE' '$(ecrire s "$(une RUSTSEC-2026-0004 '' 2026-11-20 2027-05-18)")' --aujourdhui 2026-12-01 2>/dev/null >/dev/null"
verifier "@security identifiant piégé (--db /tmp) : rouge, non transmis" bash -c \
  "s=\$(python3 -I '$LIRE' '$(ecrire s2 "$(une 'RUSTSEC-2026-0005 --db /tmp' 'motif' 2026-11-20 2027-05-18)")' --aujourdhui 2026-12-01 2>/dev/null); [ \$? = 1 ] && ! grep -q -- '--db' <<<\"\$s\""

fin "T13 exceptions d'audit"
