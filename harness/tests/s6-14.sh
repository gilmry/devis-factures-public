#!/usr/bin/env bash
# Story 6.14 — ne jamais se dire certifié : les termes interdits refusés partout où le service écrit
# (contrôle TI1 de `verify`, harness/termes.py ; liste et exceptions à côté des textes de P12, dans
# profils/). Chaque défaut est posé dans une COPIE du dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[6.14]"

ti1_vert() { python3 -I "$1/harness/termes.py" "$1" >/dev/null; }
ti1_rouge() { local sortie; sortie="$(python3 -I "$1/harness/termes.py" "$1")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }

# --- @happy
verifier "@happy dépôt propre : TI1 vert, et verify vert" bash -c 'python3 -I "$1/harness/termes.py" "$1" >/dev/null && bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$RACINE"
mention_lue() {  # la mention « non certifiée » du profil livré est lue, et acceptée par l'exception
  grep -q 'non certifiée' "$1/profils/ne.toml" || return 1
  local C; C="$(copie_du_depot)"; : > "$C/profils/termes-interdits.exceptions.txt"
  ti1_rouge "$C" 'profils/ne.toml:' && ti1_vert "$1"
}
verifier "@happy la mention « non certifiée » du profil est lue, et permise par la liste d'exceptions" mention_lue "$RACINE"

# --- @negative : « certifié » posé dans un texte d'écran, puis dans un gabarit de document, puis dans
# un gabarit de courriel : trois échecs nommés (fichier et terme).
C="$(copie_du_depot)"; printf '\nexport const essai = { pied: "Facture certifié par le service" } as const;\n' >> "$C/frontend/src/textes/devis.ts"
verifier "@negative « certifié » dans un texte d'écran : TI1 rouge, fichier et terme nommés" ti1_rouge "$C" "frontend/src/textes/devis.ts:"
verifier "@negative le même défaut fait échouer verify" verify_rouge "$C" 'TI1: frontend/src/textes/devis.ts'
C="$(copie_du_depot)"; printf '\npub const PIED_DE_DOCUMENT: &str = "Document certifié conforme";\n' >> "$C/application/src/envoi.rs"
verifier "@negative « certifié » dans un gabarit de document : TI1 rouge, nommé" ti1_rouge "$C" 'application/src/envoi.rs:'
C="$(copie_du_depot)"; printf '\npub const PIED_DE_COURRIEL: &str = "Envoyé par un service certifié.";\n' >> "$C/domaine/src/courriel.rs"
verifier "@negative « certifié » dans un gabarit de courriel : TI1 rouge, nommé" ti1_rouge "$C" "domaine/src/courriel.rs:"
# Fusion de V8 (rendu typst, remise par courriel) et de V9 (6.14) : le gabarit typst du document et
# le texte du courriel de remise sont dans le périmètre (S8VA-E8 l'annonçait pour le gabarit).
C="$(copie_du_depot)"; printf '\n#text[Document certifié conforme]\n' >> "$C/adaptateurs/gabarits/devis.typ"
verifier "@negative « certifié » dans le gabarit typst du devis : TI1 rouge, nommé" ti1_rouge "$C" 'adaptateurs/gabarits/devis.typ:'
C="$(copie_du_depot)"; printf '\n// jamais « certifié » dans un commentaire du gabarit\n' >> "$C/adaptateurs/gabarits/devis.typ"
verifier "@edge un commentaire du gabarit typst : ignoré" ti1_vert "$C"
C="$(copie_du_depot)"; sed -i '0,/Message envoyé par Devis-Factures/s//Message certifié envoyé par Devis-Factures/' "$C/domaine/src/remise.rs"
verifier "@negative « certifié » dans le courriel de remise du document : TI1 rouge, nommé" ti1_rouge "$C" 'domaine/src/remise.rs:'
C="$(copie_du_depot)"; sed -i '0,/"summary": "État du service"/s//"summary": "État du service homologué"/' "$C/openapi/api.json"
verifier "@negative « homologué » dans le contrat : TI1 rouge" ti1_rouge "$C" "openapi/api.json:"

# --- @edge
C="$(copie_du_depot)"; printf '\nexport const e1 = { a: "CERTIFIEE", b: "homologuees", c: "Acceptée par l’administration", d: "conformes" } as const;\n' >> "$C/frontend/src/textes/socle.ts"
casse_accent() { local s; s="$(python3 -I "$1/harness/termes.py" "$1")"; for t in certifiee homologuees "acceptee par l'administration" conformes; do printf '%s' "$s" | grep -qF "« $t »" || return 1; done; }
verifier "@edge autre casse, accent manquant, féminin et pluriel : refusés" casse_accent "$C"
C="$(copie_du_depot)"; mkdir -p "$C/prototype/src"; printf 'const m = "certifié";\n' > "$C/prototype/src/essai.ts"
printf '\nLe service sera homologué et certifié un jour.\n' >> "$C/docs/pilotage/README.md"
printf '\n// Commentaire : jamais « certifié ».\n' >> "$C/domaine/src/lib.rs"
verifier "@edge terme dans docs/, prototype/, ou un commentaire du code : ignoré" ti1_vert "$C"
C="$(copie_du_depot)"; printf '# vide\n' > "$C/profils/termes-interdits.txt"
verifier "@edge liste vide : le contrôle échoue au lieu de passer" ti1_rouge "$C" 'liste des termes interdits vide'
C="$(copie_du_depot)"; rm -f "$C/profils/termes-interdits.txt"
verifier "@edge liste absente : verify échoue" verify_rouge "$C" 'TI1: liste des termes interdits'

# --- @security
C="$(copie_du_depot)"; printf '\nexport const e2 = { a: "Service certifié" } as const;\n' >> "$C/frontend/src/textes/socle.ts"
desactivation_impossible() {
  local sortie
  sortie="$(env TI1=0 DF_TI1=0 DF_SANS_TI1=1 DF_VERIFY_SAUTER=TI1 SKIP=TI1 bash "$1/harness/verify.sh")" && return 1
  printf '%s' "$sortie" | grep -q 'TI1: frontend/src/textes/socle.ts' \
    && ! grep -qE 'os\.environ|getenv' "$1/harness/termes.py" \
    && ! grep -nE 'TI1' "$1/harness/verify.sh" | grep -qE '\$\{?[A-Z_]*(TI1|SAUTER|SKIP)'
}
verifier "@security TI1 ne se désactive par aucune variable d'environnement" desactivation_impossible "$C"
C="$(copie_du_depot)"; sed -i '0,/Authentification requise\./s//Authentification requise auprès du service homologué./' "$C/http/src/erreurs.rs"
verifier "@security un terme posé dans une pièce reprise de Carnet (http/src/erreurs.rs) : TI1 rouge" ti1_rouge "$C" 'http/src/erreurs.rs:'
C="$(copie_du_depot)"; printf '\n<p>Connexion certifiée</p>\n' >> "$C/frontend/src/composants/Connexion.svelte"
verifier "@security un écran repris de Carnet (frontend/src/composants/Connexion.svelte) : TI1 rouge" ti1_rouge "$C" 'frontend/src/composants/Connexion.svelte:'

fin 6.14
