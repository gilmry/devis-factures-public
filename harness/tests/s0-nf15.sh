#!/usr/bin/env bash
# Story 4.6, couche H — NF-15 (mesure a) : aucun calcul ni aucune mise en forme d'un montant dans le
# code des écrans. Le contrôle NF15 de `verify` refuse, dans frontend/src (hors du client généré),
# tout usage du champ `unites_mineures` (l'écran affiche `affiche`, ressaisit `saisie`, écrits par le
# service) et toute fonction de calcul ou de mise en forme d'un nombre (`parseFloat`, `toFixed`,
# `toPrecision`, `Intl.NumberFormat`, `toLocaleString`). Quatre classes, sur des COPIES du dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[4.6 NF15]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -q "$2"; }

# --- @happy : le dépôt passe (les écrans n'affichent que ce que le service a écrit).
verifier "@happy verify vert sur le dépôt (NF15)" bash -c "bash '$RACINE/harness/verify.sh' >/dev/null 2>&1"

# --- @negative : un écran qui additionne des unités mineures.
C="$(copie_du_depot)"; printf '\n<script lang="ts">const total = (a: { unites_mineures: number }, b: { unites_mineures: number }) => a.unites_mineures + b.unites_mineures;</script>\n' >> "$C/frontend/src/composants/FicheDevis.svelte"
verifier "@negative unites_mineures dans un îlot : verify rouge (NF15)" verify_rouge "$C" 'NF15: calcul ou mise en forme'

# --- @edge : un nombre mis en forme par l'écran (arrondi ou séparateurs), même hors d'un îlot.
C="$(copie_du_depot)"; printf '\nexport const arrondi = (x: number) => x.toFixed(2);\n' >> "$C/frontend/src/textes/devis.ts"
verifier "@edge toFixed dans un catalogue de textes : verify rouge (NF15)" verify_rouge "$C" 'NF15: calcul ou mise en forme'
C="$(copie_du_depot)"; printf '\nexport const forme = new Intl.NumberFormat("fr");\n' >> "$C/frontend/src/textes/socle.ts"
verifier "@edge Intl.NumberFormat : verify rouge (NF15)" verify_rouge "$C" 'NF15: calcul ou mise en forme'

# --- @security : un montant lu en flottant.
C="$(copie_du_depot)"; printf '\nexport const lu = (s: string) => parseFloat(s);\n' >> "$C/frontend/src/textes/devis.ts"
verifier "@security parseFloat dans un écran : verify rouge (NF15)" verify_rouge "$C" 'NF15: calcul ou mise en forme'
verifier "@security le client généré seul porte unites_mineures (exclu du contrôle)" \
  bash -c "grep -q unites_mineures '$RACINE/frontend/src/genere/api.ts'"

fin "4.6 NF15"
