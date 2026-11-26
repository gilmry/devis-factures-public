#!/usr/bin/env bash
# S0.18 — garde FIS1 : aucune valeur propre à un pays hors d'un profil (ADR-016, point 8), contrôles
# lexical et structurel de `verify` (harness/fis1.py). Le contrôle par le comportement (même suite
# sur deux profils) est dans le gate `unit` depuis S0.16. Chaque défaut est posé dans une COPIE du
# dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.18]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
fis1_vert() { python3 -I "$1/harness/fis1.py" "$1" >/dev/null; }
fis1_rouge() { local sortie; sortie="$(python3 -I "$1/harness/fis1.py" "$1")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }

# --- @happy
verifier "@happy dépôt propre : FIS1 vert, et verify vert" bash -c 'python3 -I "$1/harness/fis1.py" "$1" >/dev/null && bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$RACINE"
lexique_tire() {
  local l; l="$(python3 -I "$RACINE/harness/fis1.py" "$RACINE" --lexique)"
  for t in XOF EUR 'F CFA' NIF RCCM Niger France 'Précompte IS/IBA' 'Timbre fiscal acquitté' FV Africa/Niamey; do
    printf '%s\n' "$l" | grep -qxF -- "$t" || { echo "    terme absent du lexique : $t"; return 1; }
  done
}
verifier "@happy le lexique est tiré des profils (monnaies, sigle, identifiants, mentions, prélèvements, codes du dispositif, pays)" lexique_tire

# --- @negative : un terme tiré d'un profil, posé à quatre endroits ; un Taux construit d'un littéral.
C="$(copie_du_depot)"
printf 'CREATE TABLE essai_fis1 (id INTEGER);\nCOMMENT ON TABLE essai_fis1 IS %s;\n' "'monnaie XOF'" > "$C/database/migrations/pending/0099_essai_fis1.up.sql"
printf 'DROP TABLE essai_fis1;\n' > "$C/database/migrations/pending/0099_essai_fis1.down.sql"
verifier "@negative terme d'un profil dans une migration : FIS1 rouge, fichier et terme nommés" \
  fis1_rouge "$C" 'database/migrations/pending/0099_essai_fis1.up.sql:2 : terme propre à un pays « XOF »'
C="$(copie_du_depot)"; sed -i '0,/"summary": "État du service"/s//"summary": "État du service, NIF du vendeur"/' "$C/openapi/api.json"
verifier "@negative terme d'un profil dans la spec du contrat : FIS1 rouge" fis1_rouge "$C" 'openapi/api.json:'
C="$(copie_du_depot)"; printf '\npub const SIGLE: &str = "F CFA";\n' >> "$C/domaine/src/lib.rs"
verifier "@negative terme d'un profil dans le domaine : FIS1 rouge" fis1_rouge "$C" 'domaine/src/lib.rs:'
C="$(copie_du_depot)"; printf '\n// Niger\n' >> "$C/frontend/src/client.ts"
verifier "@negative terme d'un profil dans un écran : FIS1 rouge" fis1_rouge "$C" 'frontend/src/client.ts:'
C="$(copie_du_depot)"; printf '\npub fn fuite() -> Option<Taux> { Taux::depuis_profil("19").ok() }\n' >> "$C/coeur/src/calcul/mod.rs"
verifier "@negative Taux construit d'un littéral hors des tests : FIS1 rouge (structurel)" \
  fis1_rouge "$C" 'coeur/src/calcul/mod.rs'
verifier "@negative le même défaut fait échouer verify" verify_rouge "$C" 'FIS1: coeur/src/calcul/mod.rs'
C="$(copie_du_depot)"
printf 'CREATE TABLE essai_fis1 (\n  id INTEGER,\n  montant_ttc BIGINT DEFAULT 0,\n  taux_normal NUMERIC CHECK (taux_normal <= 19)\n);\n' > "$C/database/migrations/pending/0099_essai_fis1.up.sql"
printf 'DROP TABLE essai_fis1;\n' > "$C/database/migrations/pending/0099_essai_fis1.down.sql"
migration_chiffree() { fis1_rouge "$1" '« montant_ttc »' && fis1_rouge "$1" '« taux_normal »'; }
verifier "@negative valeur par défaut et contrainte chiffrée sur des colonnes de montant et de taux : FIS1 rouge" migration_chiffree "$C"
C="$(copie_du_depot)"
python3 -I - "$C/openapi/api.json" <<'PY'
import json, sys
f = sys.argv[1]; d = json.load(open(f, encoding="utf-8"))
d.setdefault("components", {}).setdefault("schemas", {})["MonnaieEssai"] = {"type": "string", "enum": ["XOF", "EUR"]}
d["components"]["schemas"]["GroupeEssai"] = {"type": "string", "enum": ["A", "B", "C"]}
open(f, "w", encoding="utf-8").write(json.dumps(d, indent=2, ensure_ascii=False) + "\n")
PY
liste_fermee() { fis1_rouge "$1" 'MonnaieEssai : liste fermée' && fis1_rouge "$1" 'GroupeEssai : liste fermée'; }
verifier "@negative liste fermée de monnaies, puis de codes du dispositif d'une lettre, dans le contrat : FIS1 rouge" liste_fermee "$C"
C="$(copie_du_depot)"; sed -i 's|("profils/ne.toml", include_str!("../../profils/ne.toml"))|&, ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"))|' "$C/coeur-adaptateurs/src/catalogue.rs"
verifier "@negative profil de fixture dans le catalogue livré : FIS1 rouge" fis1_rouge "$C" 'le catalogue livré contient un profil de fixture'

# --- @edge
C="$(copie_du_depot)"
mkdir -p "$C/prototype/src"; printf 'const m = "XOF";\n' > "$C/prototype/src/fis1.ts"
printf '\nMonnaie XOF, sigle F CFA.\n' >> "$C/docs/pilotage/README.md"
printf '# Notes\nLe NIF du Niger, en XOF.\n' > "$C/profils/NOTES.md"
verifier "@edge même terme dans prototype/, docs/ et le dossier des profils : ignoré" fis1_vert "$C"
C="$(copie_du_depot)"; printf '\npub const M: &str = "xof";\n' >> "$C/domaine/src/lib.rs"
verifier "@edge terme écrit avec une autre casse (« xof ») : refusé" fis1_rouge "$C" '« XOF »'
C="$(copie_du_depot)"; rm -f "$C"/profils/*.toml "$C"/profils/fixtures/*.toml
verifier "@edge lexique vide (aucun profil lu) : FIS1 échoue au lieu de passer" fis1_rouge "$C" 'lexique vide'
C="$(copie_du_depot)"; printf '\n// groupe H, groupe B\n' >> "$C/domaine/src/lib.rs"
verifier "@edge code du dispositif d'une lettre : non cherché par motif" fis1_vert "$C"

# --- @security
carnet_lu() {  # chaque fichier repris de Carnet, hors des dossiers ignorés, est dans le champ lu
  python3 -I - "$RACINE" <<'PY'
import re, sys
from pathlib import Path
r = Path(sys.argv[1]); s = (r / "AVIS-TIERS.md").read_text(encoding="utf-8")
champ = ["domaine/", "application/", "adaptateurs/", "http/", "database/migrations/", "openapi/api.json", "frontend/src/"]
hors = ["harness/", "docs/", "prototype/", "profils/", "coeur/", "coeur-adaptateurs/", "frontend/package", "frontend/astro", "frontend/tsconfig", "LICENCE", "Cargo", "docker/", "deploiement/", "public/",
        ".githooks/", ".github/", "SECURITY.md"]  # crochet, workflow, politique : ni code ni écran
manque = []
for l in s.split("<!-- pieces:debut -->")[1].split("<!-- pieces:fin -->")[0].splitlines():
    cols = l.split("|")
    if len(cols) < 4 or "Carnet" not in cols[2]:
        continue
    m = re.search(r"`([^`]+)`", cols[1])
    if not m:
        continue
    f = m.group(1)
    if any(f.startswith(h) for h in hors):
        continue
    if not any(f.startswith(c) for c in champ):
        manque.append(f)
assert not manque, f"pièces de Carnet hors du champ de FIS1 : {manque}"
PY
}
verifier "@security le code porté de Carnet est dans le champ lu par FIS1" carnet_lu
C="$(copie_du_depot)"; printf '\n// NIF\n' >> "$C/http/src/erreurs.rs"
verifier "@security un terme posé dans une pièce de Carnet (http/src/erreurs.rs) : FIS1 rouge" fis1_rouge "$C" 'http/src/erreurs.rs:'
C="$(copie_du_depot)"; printf '\npub const SIGLE: &str = "F CFA";\n' >> "$C/domaine/src/lib.rs"
desactivation_impossible() {
  local sortie
  sortie="$(env FIS1=0 DF_FIS1=0 DF_SANS_FIS1=1 DF_VERIFY_SAUTER=FIS1 SKIP=FIS1 bash "$1/harness/verify.sh")" && return 1
  printf '%s' "$sortie" | grep -q 'FIS1: domaine/src/lib.rs' \
    && ! grep -qE 'os\.environ|getenv' "$1/harness/fis1.py" \
    && ! grep -nE 'FIS1' "$1/harness/verify.sh" | grep -qE '\$\{?[A-Z_]*(FIS1|SAUTER|SKIP)'
}
verifier "@security FIS1 ne se désactive par aucune variable d'environnement" desactivation_impossible "$C"

fin S0.18
