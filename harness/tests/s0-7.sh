#!/usr/bin/env bash
# S0.7 — des pages légères, pensées pour le téléphone. Part « harnais » de ses quatre classes : les
# contrôles X1 (HTML brut) et T1 (textes au catalogue) de `verify`, joués sur une COPIE du dépôt, et
# la provenance des pages construites. Le rendu à 360 px, la CSP, la page « introuvable », les
# largeurs et tailles de texte extrêmes sont prouvés dans un vrai Chromium par le gate `visuel`
# (harness/visual/gabarit.mjs) ; la page servie et sa CSP, par le gate `e2e`.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.7]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -q "$2"; }

# --- @happy : pages construites et suivies, servies sous /app ; textes dans un catalogue.
verifier "@happy pages construites par Astro, suivies (public/app/index.html, 404.html)" \
  bash -c "git -C '$RACINE' ls-files --error-unmatch public/app/index.html public/app/404.html >/dev/null 2>&1"
verifier "@happy chaque page porte sa CSP par empreintes, default-src 'self'" \
  bash -c "for f in '$RACINE'/public/app/index.html '$RACINE'/public/app/404.html; do grep -q \"content-security-policy\\\" content=\\\"default-src 'self'\" \"\$f\" && grep -q \"script-src 'self' 'sha256-\" \"\$f\" || exit 1; done"
verifier "@happy catalogue de textes par domaine (frontend/src/textes/)" test -f "$RACINE/frontend/src/textes/socle.ts"
verifier "@happy golden de la page du gabarit à 360 px" bash -c "python3 -I -c \"import struct,sys; d=open('$RACINE/harness/visual/goldens/gabarit-360.png','rb').read(24); sys.exit(0 if struct.unpack('>I', d[16:20])[0]==360 else 1)\""

# --- @negative : texte écrit dans le balisage d'une page : verify rouge (T1).
C="$(copie_du_depot)"; printf '\n<p>Bienvenue sur le service</p>\n' >> "$C/frontend/src/pages/index.astro"
verifier "@negative texte dans le balisage d'une page : verify rouge (T1)" verify_rouge "$C" 'T1: texte écrit dans le balisage'

# --- @edge : un texte venu du catalogue ({…}) et un commentaire restent permis ; texte d'un gabarit.
C="$(copie_du_depot)"; printf '\n<!-- Un commentaire en français -->\n<p>{accueil.intro}</p>\n' >> "$C/frontend/src/pages/index.astro"
verifier "@edge témoin : expression du catalogue et commentaire : verify vert" bash -c "bash '$C/harness/verify.sh' | grep -q '🟢'"
C="$(copie_du_depot)"; sed -i 's|<header class="entete">{produit}</header>|<header class="entete">Devis et factures</header>|' "$C/frontend/src/layouts/Gabarit.astro"
verifier "@edge texte écrit dans le gabarit commun : verify rouge (T1)" verify_rouge "$C" 'T1:'

# --- @security : insertion de HTML brut refusée (X1), dans un îlot comme dans une page.
C="$(copie_du_depot)"; printf '\n{@html "<b>brut</b>"}\n' >> "$C/frontend/src/composants/MonCompte.svelte"
verifier "@security {@html …} dans un îlot : verify rouge (X1)" verify_rouge "$C" 'X1: insertion de HTML brut'
C="$(copie_du_depot)"; printf '\n<div set:html={accueil.intro} />\n' >> "$C/frontend/src/pages/index.astro"
verifier "@security set:html dans une page : verify rouge (X1)" verify_rouge "$C" 'X1:'
C="$(copie_du_depot)"; printf '\ndocument.body.innerHTML = "x";\n' >> "$C/frontend/src/client.ts"
verifier "@security innerHTML dans un script d'écran : verify rouge (X1)" verify_rouge "$C" 'X1:'
verifier "@security aucune police ni feuille de style chargée d'un autre site par les pages construites" \
  bash -c "! grep -rqE '(src|href)=\"?https?://|@import[^;]*https?://|url\\(https?://' '$RACINE/public/app'"

fin S0.7
