#!/usr/bin/env bash
# S0.2 — le plancher complet : inventaire des composants, dépendances et licences, secrets.
# Quatre classes de tests (backlog, Sprint 0). Les secrets d'essai sont tirés au hasard à chaque
# passage et posés dans une COPIE du dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.2]"
RAPPORTS=(sbom-rust.cdx.json sbom-npm.cdx.json dependances.json licences.json secrets.json clippy.json injections-sql.json)
alea() { LC_ALL=C tr -dc "$2" < /dev/urandom | head -c "$1"; }  # alea <longueur> <alphabet>
plancher() {  # plancher <dépôt> <dossier des rapports> [env…] ; sortie dans <dossier>.log
  local depot="$1" out="$2"; shift 2
  # Les copies partagent un seul dossier de compilation (le plancher n'y lit que les métadonnées),
  # pour ne pas laisser un volume par copie.
  # Clippy (E77) ne tourne que sur le dépôt : une copie le saute (DF_PLANCHER_CLIPPY=0), son
  # rapport le dit.
  local vol=(); [ "$depot" = "$RACINE" ] || vol=(DF_TARGET_VOLUME=devis_factures_target_socle DF_PLANCHER_CLIPPY=0)
  env DF_RAPPORTS="$out" "${vol[@]}" "$@" bash "$depot/harness/plancher.sh" > "$out.log" 2>&1
}

# --- @happy : dépôt propre → plancher vert, trois sortes de rapports produits, signés du commit.
D="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$$.XXXXXX")"
plancher "$RACINE" "$D/a"; code=$?
verifier "@happy dépôt propre : plancher vert (code $code)" [ "$code" = 0 ]
tous_presents() { local r; for r in "${RAPPORTS[@]}"; do [ -s "$1/$r" ] || return 1; done; }
verifier "@happy inventaires CycloneDX Rust et npm, dépendances, licences, secrets : tous produits" tous_presents "$D/a"
npm_peuple() { python3 -I -c 'import json,sys; sys.exit(0 if json.load(open(sys.argv[1])).get("components") else 1)' "$1/sbom-npm.cdx.json"; }
verifier "@happy l'inventaire npm fusionné porte les composants du paquet livré (E77 : il était vide)" npm_peuple "$D/a"
commit="$(git -C "$RACINE" rev-parse HEAD)"
signes() {
  local r
  for r in dependances.json licences.json secrets.json; do
    grep -q "\"commit\": \"$commit\"" "$1/$r" && grep -q '"date": "' "$1/$r" || return 1
  done
  grep -q "\"value\": \"$commit\"" "$1/sbom-rust.cdx.json" && grep -q '"specVersion": "1.6"' "$1/sbom-rust.cdx.json" \
    && grep -q 'cargo-cyclonedx 0\.' "$1/sbom-rust.cdx.json" && grep -q 'cyclonedx-npm [0-9]' "$1/sbom-npm.cdx.json" \
    && grep -q '"cargo-audit": "0\.' "$1/dependances.json" && grep -q '"gitleaks": "v8\.' "$1/secrets.json"
}
verifier "@happy chaque rapport nomme le commit, la date et la version de son outil" signes "$D/a"
clippy_signe() { grep -q "\"commit\": \"$commit\"" "$1/clippy.json" && grep -q '"outil": "clippy 0\.' "$1/clippy.json" \
  && grep -q '"avertissements": [0-9]' "$1/clippy.json" && grep -q "\"commit\": \"$commit\"" "$1/injections-sql.json"; }
verifier "@happy clippy (avertissements comptés, version) et injections SQL : rapports signés du commit (E77)" clippy_signe "$D/a"

# --- @negative : un secret d'essai dans un fichier source, puis dans l'exemple de configuration.
cle_aws="AKIA$(alea 16 'A-Z2-7')"
jeton_gh="ghp_$(alea 36 'A-Za-z0-9')"
C1="$(copie_du_depot)"; printf '\n// essai\nconst CLE: &str = "%s";\n' "$cle_aws" >> "$C1/domaine/src/lib.rs"
plancher "$C1" "$D/n1"; code=$?
verifier "@negative secret dans un fichier source : plancher rouge (code $code)" [ "$code" = 1 ]
verifier "@negative … et l'échec nomme le fichier (domaine/src/lib.rs)" grep -q 'secret détecté.*domaine/src/lib.rs' "$D/n1.log"
C2="$(copie_du_depot)"; sed -i "s/^ALWAYSDATA_TOKEN=\$/ALWAYSDATA_TOKEN=$jeton_gh/" "$C2/.env.example"
plancher "$C2" "$D/n2"; code=$?
verifier "@negative secret dans l'exemple de configuration : plancher rouge (code $code)" [ "$code" = 1 ]
verifier "@negative … et l'échec nomme le fichier (.env.example)" grep -q 'secret détecté.*\.env\.example' "$D/n2.log"

# Analyse des injections SQL (E77), jouée seule sur une copie : une requête construite par format!
# avec une valeur est relevée « à relire » ; un littéral lié par .bind ne l'est pas.
C5="$(copie_du_depot)"
cat >> "$C5/adaptateurs/src/lib.rs" <<'RS'

pub async fn essai_injection(pool: &PgPool, nom: &str) {
    let _ = sqlx::query(&format!("SELECT id FROM compte WHERE adresse = '{nom}'")).execute(pool).await;
    let _ = sqlx::query("SELECT id FROM compte WHERE adresse = $1").bind(nom).execute(pool).await;
}
RS
releve_injection() {
  python3 -I "$RACINE/harness/plancher/injections-sql.py" "$C5" | python3 -I -c '
import json, sys
r = json.load(sys.stdin)
h = [d for d in r["detail"] if d["fichier"] == "adaptateurs/src/lib.rs"]
sys.exit(0 if len(h) == 1 and h[0]["classe"] == "a-relire" and h[0]["interpoles"] == ["nom"] else 1)'
}
verifier "@negative requête SQL construite avec une valeur (format!) : relevée « à relire », le littéral lié non" releve_injection

# --- @edge : deux passages sur le même commit → mêmes rapports ; aucune dépendance npm → rapport
# vide, mais produit et daté.
C3="$(copie_du_depot)"
plancher "$C3" "$D/e1"; plancher "$C3" "$D/e2"
memes() {
  local r
  for r in "${RAPPORTS[@]}"; do
    cmp -s "$D/e1/$r" "$D/e2/$r" && continue
    echo "    diffère : $r"
    # Ce qui diffère, pour qu'un écart passager (base d'avis ou registre npm lus en ligne) se lise.
    diff <(python3 -I -m json.tool "$D/e1/$r") <(python3 -I -m json.tool "$D/e2/$r") | head -12 | sed 's/^/      /'
    return 1
  done
}
verifier "@edge deux passages sur le même commit : les sept rapports sont identiques" memes
C4="$(copie_du_depot)"; git -C "$C4" rm -q frontend/package-lock.json \
  && git -C "$C4" -c user.name=socle -c user.email=socle@exemple.invalid commit -qm 'sans npm'
plancher "$C4" "$D/e3"; code=$?
npm_vide() {
  [ "$code" = 0 ] && [ -s "$D/e3/sbom-npm.cdx.json" ] && grep -q '"components": \[\]' "$D/e3/sbom-npm.cdx.json" \
    && grep -q '"timestamp": "' "$D/e3/sbom-npm.cdx.json" && grep -q "\"value\": \"$(git -C "$C4" rev-parse HEAD)\"" "$D/e3/sbom-npm.cdx.json"
}
verifier "@edge aucune dépendance npm : plancher vert, inventaire npm vide mais produit, daté et signé" npm_vide

# --- @security : détecteur absent → échec, jamais un succès muet ; aucun rapport ne contient la
# valeur d'un secret.
plancher "$RACINE" "$D/s1" DF_GITLEAKS_IMAGE=devis-factures-detecteur-absent:0; code=$?
verifier "@security détecteur de secrets absent : plancher rouge (code $code), et il le dit" \
  bash -c "[ $code = 1 ] && grep -q 'détecteur absent' '$D/s1.log'"
aucune_valeur() { ! grep -rqF -e "$cle_aws" -e "$jeton_gh" "$D/n1" "$D/n1.log" "$D/n2" "$D/n2.log"; }
verifier "@security ni les rapports ni la sortie du plancher ne contiennent la valeur des secrets d'essai" aucune_valeur
rm -rf "$D"

fin S0.2
