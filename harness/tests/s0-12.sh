#!/usr/bin/env bash
# S0.12 — rien n'est écrasé, rien n'est créé deux fois (ADR-009). Les quatre classes sont des tests
# Rust, joués par le gate `unit` : cas d'usage sur un faux adaptateur (application/tests/ecriture.rs)
# et 409 avec la version en ligne (http/src/erreurs.rs). Ce script relit ce qui se lit dans les
# fichiers : la forme du 409 au contrat, la présence des quatre classes, la clé par compte du port.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
echo "[S0.12]"
T="$RACINE/application/tests/ecriture.rs"

# --- @happy : le contrat porte la forme du conflit ; le client généré la connaît.
conflit_au_contrat() { python3 -I - "$RACINE/openapi/api.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1], encoding="utf-8"))["components"]["schemas"]
c, e = s["ErreurConflit"], s["EnLigne"]
assert set(c["required"]) == {"code", "message", "en_ligne"}, c["required"]
assert c["properties"]["en_ligne"]["$ref"].endswith("/EnLigne")
assert set(e["required"]) == {"version", "donnee"} and e["properties"]["version"]["type"] == "integer"
PY
}
verifier "@happy le contrat décrit le 409 : code, message et version en ligne (version, donnée)" conflit_au_contrat
verifier "@happy le client généré connaît ErreurConflit" grep -q 'ErreurConflit: {' "$RACINE/frontend/src/genere/api.ts"
verifier "@happy création puis modification depuis la bonne version : testées" grep -q 'async fn happy_creation_puis_modification' "$T"

# --- @negative / @edge / @security : chaque critère a son test nommé.
for t in negative_modification_sans_version negative_version_perimee negative_identifiant_mal_forme_et_autre_contenu \
         edge_creation_rejouee_dix_fois edge_deux_modifications_simultanees edge_donnee_supprimee_entre_temps \
         security_identifiant_d_un_autre_compte security_conflit_du_seul_proprietaire; do
  classe="@${t%%_*}"
  verifier "$classe ${t#*_} : testé (application/tests/ecriture.rs)" grep -q "async fn $t()" "$T"
done
verifier "@edge 404 distinct du 409 à la traduction HTTP : testé" grep -q 'async fn introuvable_distinct_du_conflit' "$RACINE/http/src/erreurs.rs"

# --- @security : le port voit chaque donnée par (compte, identifiant) ; le 409 ne porte rien d'autre
# que la version en ligne et la vue de la donnée.
verifier "@security chaque opération du port prend le compte" \
  bash -c "[ \"\$(grep -cE 'compte: &str,' '$RACINE/domaine/src/ecriture.rs')\" = 2 ]"
verifier "@security le 409 ne porte que code, message et en_ligne (aucun identifiant, aucun compte)" \
  bash -c "python3 -I -c \"import json,sys; s=json.load(open(sys.argv[1]))['components']['schemas']; assert set(s['ErreurConflit']['properties'])=={'code','message','en_ligne'} and set(s['EnLigne']['properties'])=={'version','donnee'}\" '$RACINE/openapi/api.json'"

fin S0.12
