#!/usr/bin/env bash
# S0.6 — le contrat des échanges produit par le code, et vérifié. Part « harnais » de ses quatre
# classes : la détection des dérives par le gate `contrat` (sur une COPIE du dépôt où la spec ou le
# client est modifié à la main) et le contrôle R1 de `verify`. Le reste est prouvé par le gate
# `contrat` lui-même (route sans annotation qui ne compile pas, chaque code déclaré produit par un
# scénario, champ inconnu refusé) et par les tests Rust de `http` (gate `unit`).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.6]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -q "$2"; }
# contrat_rouge <copie> <motif> : le gate compare les fichiers de la copie au code du dépôt.
contrat_rouge() { local sortie; sortie="$(DF_CONTRAT_CIBLE="$1" DF_CONTRAT_ETAPES=comparer bash "$RACINE/harness/run-contract.sh" 2>&1)" && return 1; printf '%s' "$sortie" | grep -q "$2"; }

# --- @happy : spec et client présents, produits par le code ; aucun générateur maison du kit.
verifier "@happy openapi/api.json et frontend/src/genere/api.ts sont suivis" \
  bash -c "git -C '$RACINE' ls-files --error-unmatch openapi/api.json frontend/src/genere/api.ts >/dev/null 2>&1"
verifier "@happy le document est produit par un programme du dépôt (bin openapi)" test -f "$RACINE/http/src/bin/openapi.rs"
verifier "@happy le générateur maison du kit n'est plus là" bash -c "! test -e '$RACINE/frontend-taches/scripts/gen-api.mjs' && ! test -e '$RACINE/frontend/scripts/gen-api.mjs'"
verifier "@happy gate contrat vert sur le dépôt (étapes de comparaison)" \
  bash -c "DF_CONTRAT_ETAPES=comparer bash '$RACINE/harness/run-contract.sh' >/dev/null 2>&1"

# --- @negative : spec modifiée à la main ; client modifié à la main.
C="$(copie_du_depot)"; sed -i 's/"summary": "État du service"/"summary": "État du service, retouché à la main"/' "$C/openapi/api.json"
verifier "@negative spec modifiée à la main : contrat rouge" contrat_rouge "$C" 'openapi/api.json dérive du code'
C="$(copie_du_depot)"; printf '\nexport type Ajout = string;\n' >> "$C/frontend/src/genere/api.ts"
verifier "@negative client généré modifié à la main : contrat rouge" contrat_rouge "$C" 'api.ts dérive du document'

# --- @edge : route retirée du code mais restée dans la spec (un chemin de plus dans la copie).
C="$(copie_du_depot)"
python3 -I - "$C/openapi/api.json" <<'PY'
import json, sys
f = sys.argv[1]; d = json.load(open(f))
d["paths"]["/api/v1/retiree"] = {"get": {"operationId": "retiree", "responses": {"200": {"description": "ok"}}}}
open(f, "w").write(json.dumps(d, indent=2, ensure_ascii=False) + "\n")
PY
verifier "@edge route retirée du code, restée dans la spec : contrat rouge" contrat_rouge "$C" 'openapi/api.json dérive du code'

# --- @security : aucune adresse d'API ni appel réseau écrit à la main dans les écrans (R1).
C="$(copie_du_depot)"; printf '\n<script>fetch("/api/v1/sante");</script>\n' >> "$C/frontend/src/composants/MonCompte.svelte"
verifier "@security fetch( dans un îlot : verify rouge (R1)" verify_rouge "$C" 'R1: appel réseau'
C="$(copie_du_depot)"; printf '\nexport const ailleurs = "https://exemple.invalid/api";\n' >> "$C/frontend/src/textes/socle.ts"
verifier "@security adresse http(s) écrite à la main dans un écran : verify rouge (R1)" verify_rouge "$C" 'R1: appel réseau ou adresse'
C="$(copie_du_depot)"; rm -f "$C/frontend/src/client.ts"
verifier "@security client unique absent : verify rouge (R1)" verify_rouge "$C" 'R1: client unique'
verifier "@security les DTO d'entrée refusent les champs inconnus (deny_unknown_fields sur chaque Deserialize de http/)" \
  bash -c "! grep -rn -A1 'derive(.*Deserialize' '$RACINE/http/src' | grep -v 'deny_unknown_fields' | grep -v 'derive(' | grep -E '^\S+-[0-9]+-\s*(pub )?struct' | grep -q ."

fin S0.6
