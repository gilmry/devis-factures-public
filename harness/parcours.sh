#!/usr/bin/env bash
# Banc des parcours (S0.13) : joue LE parcours de référence du socle dans Chromium, à 360 px, dans le
# conteneur du harnais, contre un serveur déjà en marche sur 127.0.0.1:8080 (base d'essai remise à
# neuf par le gate qui l'a lancé). Usage : bash harness/parcours.sh e2e|visuel|film
#   1. le jeu d'essai (bin `jeu-essai`, réservé au harnais) pose deux comptes fictifs et dépose dans
#      la file des courriels le message de A ;
#   2. le harnais lit le lien de ce message **directement dans la base d'essai** (accès réservé au
#      harnais : aucune route du service ne rend le corps d'un courriel) ;
#   3. le parcours est joué (harness/parcours/parcours.mjs) ; le lien de confirmation d'un compte créé
#      pendant le parcours (story 1.1) est lu de la même façon, par un guetteur (plus bas).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:?usage : parcours.sh e2e|visuel|film}"
BASE="${DF_PARCOURS_BASE_URL:-http://127.0.0.1:8080}"
source "$ROOT/harness/ensure-images.sh"; ensure_visual_image; ensure_visual_modules
[ -e "$ROOT/harness/parcours/node_modules" ] || ln -s ../visual/node_modules "$ROOT/harness/parcours/node_modules"
MDP="mot de passe du jeu d'essai"
adresses="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
A="${adresses% *}"; B="${adresses#* }"
case "$A" in *@parcours.invalid) ;; *) echo "parcours : jeu d'essai inattendu" >&2; exit 1 ;; esac
corps="$(docker exec devis-factures-postgres psql -U harnais -d "$DF_DB" -tAc \
  "SELECT corps FROM courriel_sortant WHERE destinataire = '$A' ORDER BY depose_le DESC LIMIT 1")"
LIEN="$(printf '%s' "$corps" | sed -n 's/.*#\([0-9a-f]\{64\}\).*/\1/p' | head -1)"
[ -n "$LIEN" ] || { echo "parcours : aucun lien dans la file pour $A" >&2; exit 1; }
# Story 1.1 : le parcours crée un compte par les écrans ; le message de confirmation naît PENDANT le
# parcours. Un guetteur, sur le poste, lit son lien dans la base d'essai (même accès réservé au
# harnais) et le dépose dans harness/parcours/sortie/, où le parcours l'attend. Adresse fictive,
# neuve à chaque passage.
INSCRIT="inscrit-$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')@parcours.invalid"
SORTIE="$ROOT/harness/parcours/sortie"; mkdir -p "$SORTIE"; rm -f "$SORTIE/lien-confirmation.txt"
(
  for _ in $(seq 1 240); do
    c="$(docker exec devis-factures-postgres psql -U harnais -d "$DF_DB" -tAc \
      "SELECT corps FROM courriel_sortant WHERE destinataire = '$INSCRIT' AND sorte = 'confirmation' ORDER BY depose_le DESC LIMIT 1" 2>/dev/null || true)"
    l="$(printf '%s' "$c" | sed -n 's/.*#\([0-9a-f]\{64\}\).*/\1/p' | head -1)"
    if [ -n "$l" ]; then printf '%s' "$l" > "$SORTIE/lien-confirmation.tmp" && mv "$SORTIE/lien-confirmation.tmp" "$SORTIE/lien-confirmation.txt"; exit 0; fi
    sleep 0.5
  done
) &
GUETTEUR=$!
trap 'kill "$GUETTEUR" 2>/dev/null || true' EXIT
# Goldens ailleurs (tests du socle : un golden altéré) : leur dossier est monté dans le conteneur.
GOLDENS=(); [ -n "${DF_PARCOURS_GOLDENS:-}" ] && GOLDENS=(-v "$DF_PARCOURS_GOLDENS":/goldens -e DF_PARCOURS_GOLDENS=/goldens)
# axe-core (rapport d'accessibilité) vient des modules du paquet frontend, installés en conteneur.
docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -w /app/frontend devis-factures-visual:local bash -lc \
  '[ -f node_modules/.verrou ] && cmp -s package-lock.json node_modules/.verrou || { npm ci --no-audit --no-fund >/dev/null 2>&1 && cp package-lock.json node_modules/.verrou; }' || true
docker run --rm --network host --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -w /app/harness/parcours "${GOLDENS[@]}" \
  -e DF_PARCOURS_MODE="$MODE" -e DF_PARCOURS_BASE_URL="$BASE" -e DF_VISUAL_MODE="${DF_VISUAL_MODE:-compare}" \
  -e DF_PARCOURS_ADRESSE_A="$A" -e DF_PARCOURS_ADRESSE_B="$B" -e DF_PARCOURS_MDP="$MDP" -e DF_PARCOURS_LIEN="$LIEN" \
  -e DF_PARCOURS_INSCRIT="$INSCRIT" \
  devis-factures-visual:local node parcours.mjs
# Stories 1.3 et 3.1 à 3.3 : les parcours FC-5 (accès perdu) et des clients, après FC-1, sous le même
# angle, sur le compte B du jeu d'essai (harness/parcours-suite.sh).
DF_PARCOURS_ADRESSE_B="$B" DF_PARCOURS_MDP="$MDP" bash "$ROOT/harness/parcours-suite.sh" "$MODE"
