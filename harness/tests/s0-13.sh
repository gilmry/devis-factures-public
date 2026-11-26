#!/usr/bin/env bash
# S0.13 — le banc d'essai des parcours. Les @happy (parcours joué, comparé, filmé) sont tenus par les
# gates `e2e`, `visuel` et `doc-vivante`, qui jouent le MÊME parcours (harness/parcours.sh). Ici, les
# classes qui demandent de casser quelque chose : un golden altéré, un service qui ne démarre pas, le
# parcours rejoué deux fois, et ce qui se lit dans les fichiers (données fictives, aucune route qui
# rende le corps d'un courriel).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
source "$RACINE/harness/ensure-images.sh"
echo "[S0.13]"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/df-banc.XXXXXX")"; chmod 777 "$TMP"
cid=""
trap 'rm -rf "$TMP"; [ -n "$cid" ] && docker stop "$cid" >/dev/null 2>&1; true' EXIT

# --- @happy : les trois gates jouent le même parcours.
verifier "@happy e2e, visuel et doc-vivante jouent le même parcours (parcours.sh e2e|visuel|film)" \
  bash -c "grep -q 'parcours.sh\" e2e' '$RACINE/harness/e2e-smoke.sh' && grep -q 'parcours.sh\" visuel' '$RACINE/harness/run-visual.sh' && grep -q 'parcours.sh\" film' '$RACINE/harness/run-demo.sh'"
verifier "@happy le parcours est écrit en « Étant donné, Quand, Alors »" \
  bash -c "grep -q \"etantDonne('\" '$RACINE/harness/parcours/parcours.mjs' && grep -q \"quand('\" '$RACINE/harness/parcours/parcours.mjs' && grep -q \"alors('\" '$RACINE/harness/parcours/parcours.mjs'"

# --- @negative : service qui ne démarre pas → le parcours échoue vite, avec la raison.
debut=$(date +%s)
sortie="$(DF_PARCOURS_BASE_URL=http://127.0.0.1:1 docker run --rm --network host --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$RACINE":/app -w /app/harness/parcours -e DF_PARCOURS_BASE_URL=http://127.0.0.1:1 devis-factures-visual:local node parcours.mjs 2>&1)"; code=$?
duree=$(( $(date +%s) - debut ))
vite() { [ "$code" != 0 ] && [ "$duree" -le 40 ] && printf '%s' "$sortie" | grep -q 'le service ne répond pas sur http://127.0.0.1:1 :'; }
verifier "@negative service qui ne démarre pas : le parcours échoue vite (${duree} s), avec la raison" vite

# Un serveur pour les classes suivantes (base d'essai remise à neuf, comme dans les gates).
cid="$(bash "$RACINE/harness/serve.sh")"

# --- @negative : un écart d'un golden → visuel échoue et montre la différence.
cp "$RACINE"/harness/visual/goldens/parcours-*.png "$TMP/"
python3 -I - "$TMP/parcours-accueil.png" <<'PY'
import struct, sys, zlib
# Repeint d'un aplat le haut du golden (PNG RGBA 8 bits, sans filtre) : un écart franc.
f = sys.argv[1]; d = open(f, 'rb').read()
w, h = struct.unpack('>II', d[16:24])
ligne = b'\x00' + b'\xff\x00\x00\xff' * w
brut = ligne * h
def bloc(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c) & 0xffffffff)
png = b'\x89PNG\r\n\x1a\n' + bloc(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0)) + bloc(b'IDAT', zlib.compress(brut)) + bloc(b'IEND', b'')
open(f, 'wb').write(png)
PY
sortie="$(DF_PARCOURS_GOLDENS="$TMP" bash "$RACINE/harness/parcours.sh" visuel 2>&1)"; code=$?
ecart() { [ "$code" != 0 ] && printf '%s' "$sortie" | grep -q 'golden parcours-accueil.png : .* % de pixels changés ; différence : harness/parcours/sortie/parcours-accueil.diff.png'; }
verifier "@negative golden altéré : visuel échoue et montre la différence" ecart

# --- @edge : parcours rejoué deux fois de suite → même résultat (jeu d'essai neuf à chaque passage).
# Chaque passage garde sa sortie (harness/parcours/sortie/rejoue-<n>.log, S8VA-E19) ; à l'échec, ses
# lignes en échec sont montrées : un rouge se lit sans être rejoué.
deux() {
  local n journal
  mkdir -p "$RACINE/harness/parcours/sortie"
  for n in 1 2; do
    journal="$RACINE/harness/parcours/sortie/rejoue-$n.log"
    if ! bash "$RACINE/harness/parcours.sh" e2e >"$journal" 2>&1; then
      echo "    passage $n en échec (harness/parcours/sortie/rejoue-$n.log) :"
      grep -E '✗|🔴|Error' "$journal" | head -20 | sed 's/^/      /'
      return 1
    fi
  done
}
verifier "@edge parcours rejoué deux fois : vert les deux fois" deux

# Sa sortie est gardée aussi (rejoue-3.log, S8VA-E20) : le passage n'est pas jugé ici, seul le rapport.
verifier "@edge contrôle d'accessibilité automatique joué sur la page (rapport de jalon, non bloquant)" \
  bash -c "bash '$RACINE/harness/parcours.sh' e2e >'$RACINE/harness/parcours/sortie/rejoue-3.log' 2>&1; test -s '$RACINE/harness/parcours/sortie/accessibilite.json'"

# --- @security
verifier "@security aucune route du service ne renvoie le corps d'un courriel (aucun schéma ne porte corps, sujet ni destinataire)" \
  python3 -I -c "
import json, sys
d = json.load(open('$RACINE/openapi/api.json'))
props = {p for s in d.get('components', {}).get('schemas', {}).values() for p in (s.get('properties') or {})}
sys.exit(1 if props & {'corps', 'sujet', 'destinataire'} else 0)"
verifier "@security le lien est lu par le harnais dans la base d'essai (docker exec psql), jamais par une route" \
  bash -c "grep -q 'docker exec devis-factures-postgres psql' '$RACINE/harness/parcours.sh' && ! grep -q 'courriel' '$RACINE/http/src/catalogue.rs'"
verifier "@security films et goldens : données fictives seulement (adresses en .invalid, jeu d'essai du harnais)" \
  bash -c "grep -q '@parcours.invalid' '$RACINE/adaptateurs/src/bin/jeu_essai.rs' && ! grep -nE '@[a-z0-9-]+\\.(fr|com|ne|net|org)\\b' '$RACINE/harness/parcours/parcours.mjs' '$RACINE/adaptateurs/src/bin/jeu_essai.rs' | grep -q ."
verifier "@security le jeu d'essai n'est pas livré par le déploiement" bash -c "! grep -q 'jeu-essai' '$RACINE/deploiement/alwaysdata/construire.sh'"

fin S0.13
