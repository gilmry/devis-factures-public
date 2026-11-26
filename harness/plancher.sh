#!/usr/bin/env bash
# Gate `plancher` (S0.2) — le plancher mécanique (foyer/skills/gates.md) : exit 0 = 🟢, 1 = 🔴.
#
# Bloquant :
#   - secrets : gitleaks sur l'arbre de travail (fichiers suivis et nouveaux, hors prototype/ et
#     fichiers ignorés) ET sur tout l'historique git ; un secret trouvé fait échouer le gate et
#     nomme le fichier ; valeurs masquées partout (--redact) ;
#   - outils : un outil absent ou un rapport manquant fait échouer le gate (jamais de succès muet).
# Rapports (non bloquants sur leur contenu : un avis se trie en revue de jalon, plan de gestion des
# vulnérabilités) : inventaires CycloneDX Rust et npm, analyse des dépendances, licences ; et, depuis
# la fin du Sprint 2 (plan § 2, E77), **clippy** (avertissements listés ; un code qui ne compile pas
# fait échouer le gate) et l'**analyse des injections SQL** (requêtes non littérales, SQL construit
# par `format!` ou concaténation). Chacun nomme le commit, la date (celle du commit : même commit,
# mêmes rapports) et la version de l'outil.
# Clippy compile : le plancher est un **gate lourd** (`bash harness/gate-lourd.sh bash harness/plancher.sh`,
# ou par ci.sh). DF_PLANCHER_CLIPPY=0 le saute (copies du dépôt des tests du socle, qui ne
# compileraient chacune pour rien) ; le rapport le dit alors, il n'est jamais muet.
# Sortie : rapports/plancher/ (ignoré par git), ou DF_RAPPORTS.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/harness/ensure-images.sh"
OUT="${DF_RAPPORTS:-$ROOT/rapports/plancher}"
GITLEAKS_IMAGE="${DF_GITLEAKS_IMAGE:-ghcr.io/gitleaks/gitleaks:v8.30.1@sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f}"
UTILISATEUR="$(id -u):$(id -g)"
fail=0
ko() { echo "  ✗ $1"; fail=1; }

rm -rf "$OUT"; mkdir -p "$OUT/brut"
commit="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo inconnu)"
date="$(git -C "$ROOT" log -1 --format=%cI 2>/dev/null || date -Iseconds)"
modifie=non; [ -z "$(git -C "$ROOT" status --porcelain 2>/dev/null)" ] || modifie=oui
echo "plancher : commit ${commit:0:12} du $date (arbre modifié : $modifie)"

# --- 1. Secrets (bloquant) --------------------------------------------------------------------
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
gitleaks_ok=1
if ! docker image inspect "$GITLEAKS_IMAGE" >/dev/null 2>&1 && ! docker pull -q "$GITLEAKS_IMAGE" >/dev/null 2>&1; then
  ko "secrets : détecteur absent ($GITLEAKS_IMAGE introuvable) — le plancher ne passe pas sans lui"
  gitleaks_ok=0
fi
if [ "$gitleaks_ok" = 1 ]; then
  version_gitleaks="$(docker run --rm "$GITLEAKS_IMAGE" version 2>/dev/null)" || version_gitleaks=""
  [ -n "$version_gitleaks" ] || { ko "secrets : le détecteur ne répond pas"; gitleaks_ok=0; }
fi
if [ "$gitleaks_ok" = 1 ]; then
  # L'arbre de travail tel qu'un commit le prendrait (ADR-004 : prototype/ n'est pas analysé ;
  # son contenu commité l'est quand même par le passage sur l'historique).
  (cd "$ROOT" && git ls-files -co --exclude-standard -z 2>/dev/null | grep -zv '^prototype/' \
     | while IFS= read -r -d '' f; do [ -f "$f" ] && printf '%s\0' "$f"; done | tar --null -T - -cf -) | tar -xf - -C "$TMP"
  config=(); [ -f "$ROOT/.gitleaks.toml" ] && config=(--config /src/.gitleaks.toml)
  docker run --rm --user "$UTILISATEUR" -v "$TMP":/src:ro -v "$OUT/brut":/out "$GITLEAKS_IMAGE" \
    dir /src "${config[@]}" --redact --no-banner --exit-code 3 --log-level error \
    --report-format json --report-path /out/secrets-arbre.json; code_arbre=$?
  if git -C "$ROOT" rev-parse --git-dir >/dev/null 2>&1; then
    # Montés à leur chemin réel : dans un arbre de story (`git worktree`), .git renvoie au dépôt
    # commun par un chemin absolu, qui doit exister aussi dans le conteneur.
    commun="$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)"
    montages=(-v "$ROOT":"$ROOT":ro)
    case "$commun" in "$ROOT"/*) ;; *) montages+=(-v "$commun":"$commun":ro) ;; esac
    config=(); [ -f "$ROOT/.gitleaks.toml" ] && config=(--config "$ROOT/.gitleaks.toml")
    docker run --rm --user "$UTILISATEUR" -e HOME=/tmp -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory \
      -e GIT_CONFIG_VALUE_0='*' "${montages[@]}" -v "$OUT/brut":/out "$GITLEAKS_IMAGE" \
      git "$ROOT" "${config[@]}" --redact --no-banner --exit-code 3 --log-level error \
      --report-format json --report-path /out/secrets-historique.json 2>"$OUT/brut/gitleaks-historique.log"; code_histo=$?
    # gitleaks peut finir en 0 alors que git n'a rien pu lire : une erreur de git est un échec.
    if grep -qE 'fatal:|ERR' "$OUT/brut/gitleaks-historique.log"; then
      ko "secrets : l'historique git n'a pas pu être lu ($(grep -m1 -oE 'fatal:[^"]*' "$OUT/brut/gitleaks-historique.log"))"
    fi
  elif [ -e "$ROOT/.git" ]; then
    ko "secrets : .git présent mais illisible, l'historique ne peut pas être analysé"
    echo '[]' > "$OUT/brut/secrets-historique.json"; code_histo=0
  else
    echo '[]' > "$OUT/brut/secrets-historique.json"; code_histo=0   # hors dépôt git : pas d'historique
  fi
  for c in "$code_arbre" "$code_histo"; do
    case "$c" in 0|3) ;; *) ko "secrets : le détecteur a échoué (code $c)";; esac
  done
  trouves="$(cat "$OUT/brut/secrets-arbre.json" "$OUT/brut/secrets-historique.json" 2>/dev/null \
    | grep -oE '"File": *"[^"]*"' | sed 's/"File": *"//; s/"$//' | sort -u)"
  if [ -n "$trouves" ]; then
    ko "secrets : secret détecté (valeur masquée) dans : $(echo "$trouves" | tr '\n' ' ')"
  elif [ "$fail" = 0 ]; then
    echo "  ✓ secrets : aucun dans l'arbre de travail ni dans l'historique ($version_gitleaks)"
  fi
fi

# --- 2. Rust : inventaire CycloneDX et analyse des dépendances (rapports) ---------------------
# Espace de travail : cargo-cyclonedx écrit un inventaire par crate ; celui du serveur (crate
# http/, binaire livré) couvre toutes les autres, qu'il tire. Les autres sont jetés.
# Décision T13 (2026-11-20) : les avis tirés par le générateur de documents sont des exceptions
# d'audit à échéance, datées et motivées (harness/plancher/exceptions-audit.toml) ; une exception
# échue, sans motif ou mal formée fait échouer le plancher, nommée.
if ! IGNORER="$(python3 -I "$ROOT/harness/plancher/exceptions-audit.py" "$ROOT/harness/plancher/exceptions-audit.toml" 2>"$OUT/brut/exceptions-audit.log")"; then
  ko "exceptions d'audit : $(tr '\n' ' ' <"$OUT/brut/exceptions-audit.log")"
fi
echo "  ℹ exceptions d'audit en cours : $(( $(wc -w <<<"$IGNORER") / 2 ))"
ensure_plancher_image
docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" \
  -v devis_factures_advisory:/audit -v "$OUT/brut":/out \
  -e UTILISATEUR="$UTILISATEUR" -e IGNORER="$IGNORER" devis-factures-plancher:local sh -c '
    set -u
    cargo cyclonedx --format json --spec-version 1.6 --override-filename sbom-rust.cdx >/out/cyclonedx.log 2>&1 \
      && { f=/app/http/sbom-rust.cdx.json; [ -f "$f" ] || f=/app/sbom-rust.cdx.json; [ -f "$f" ]; } \
      && mv "$f" /out/sbom-rust.cdx.json
    rm -f /app/sbom-rust.cdx.json /app/coeur/sbom-rust.cdx.json /app/coeur-adaptateurs/sbom-rust.cdx.json \
      /app/domaine/sbom-rust.cdx.json /app/application/sbom-rust.cdx.json /app/adaptateurs/sbom-rust.cdx.json \
      /app/http/sbom-rust.cdx.json
    cargo audit --db /audit/advisory-db $IGNORER --json >/out/cargo-audit.json 2>/out/cargo-audit.log || true
    printf "%s\n%s\n" "$(cargo cyclonedx --version)" "$(cargo audit --version)" >/out/versions-rust.txt
    chown -R "$UTILISATEUR" /out'
[ -s "$OUT/brut/sbom-rust.cdx.json" ] || { ko "inventaire Rust : cargo-cyclonedx n'a rien produit"; sed 's/^/    /' "$OUT/brut/cyclonedx.log" 2>/dev/null | tail -5; }
grep -q '"lockfile"' "$OUT/brut/cargo-audit.json" 2>/dev/null || { ko "dépendances Rust : cargo-audit n'a pas produit de rapport"; tail -3 "$OUT/brut/cargo-audit.log" 2>/dev/null | sed 's/^/    /'; }

# --- 2 bis. Défauts du code : clippy (rapport ; un code qui ne compile pas : échec) -----------
# Toutes les crates, toutes les cibles (tests compris), lints par défaut et `clippy::pedantic` en
# avertissements (« mode strict » du plan § 2, en rapport tant qu'il n'est pas bloquant).
if [ "${DF_PLANCHER_CLIPPY:-1}" = 0 ]; then
  printf '{"outil": "clippy", "commit": "%s", "date": "%s", "saute": "DF_PLANCHER_CLIPPY=0"}\n' "$commit" "$date" > "$OUT/clippy.json"
  echo "  ℹ clippy : sauté (DF_PLANCHER_CLIPPY=0)"
else
  docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" -v "$OUT/brut":/out \
    -e UTILISATEUR="$UTILISATEUR" devis-factures-plancher:local sh -c '
      cargo clippy --version >/out/version-clippy.txt
      cargo clippy --workspace --all-targets --message-format=json --quiet -- -W clippy::pedantic >/out/clippy.jsonl 2>/out/clippy.log
      code=$?; chown -R "$UTILISATEUR" /out; exit $code'; code_clippy=$?
  if python3 -I "$ROOT/harness/plancher/clippy.py" "$OUT/brut/clippy.jsonl" "$(cat "$OUT/brut/version-clippy.txt" 2>/dev/null)" \
       "$commit" "$date" "$modifie" "$OUT/clippy.json"; then
    n="$(python3 -I -c 'import json,sys; r=json.load(open(sys.argv[1])); print(r["avertissements"], r["erreurs"])' "$OUT/clippy.json")"
    if [ "$code_clippy" != 0 ]; then
      ko "clippy : le code ne compile pas (${n#* } erreur(s)) ; voir ${OUT#"$ROOT"/}/clippy.json"
    else
      echo "  ✓ clippy : ${n% *} avertissement(s), en rapport ($(cat "$OUT/brut/version-clippy.txt"))"
    fi
  else
    ko "clippy : aucun rapport (outil absent ou sortie illisible)"; tail -5 "$OUT/brut/clippy.log" 2>/dev/null | sed 's/^/    /'
  fi
fi

# --- 2 ter. Injections SQL : requêtes construites hors d'un littéral (rapport) ----------------
if python3 -I "$ROOT/harness/plancher/injections-sql.py" "$ROOT" --sortie "$OUT/brut/injections-sql.json"; then
  python3 -I - "$OUT/brut/injections-sql.json" "$commit" "$date" "$modifie" "$OUT/injections-sql.json" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))
r = {"commit": sys.argv[2], "date": sys.argv[3], "arbre_modifie": sys.argv[4], **r}
open(sys.argv[5], "w").write(json.dumps(r, ensure_ascii=False, indent=2) + "\n")
p = r["programme_livre"]
print(f"  ✓ injections SQL : {r['releves']} relevé(s), programme livré : {p['a_relire']} à relire, "
      f"{p['constante']} par constante ; tests : {r['tests']} (rapport)")
PY
else
  ko "injections SQL : l'analyse n'a pas pu se faire"
fi

# --- 3. npm (paquet livré : écrans `frontend/` ; l'îlot d'exemple du kit est retiré, E67) : inventaire
# et analyse (rapports). Un inventaire par paquet, puis fusionnés en un seul (composants uniques).
ensure_visual_image; ensure_plancher_modules
docker run --rm --user "$UTILISATEUR" -e HOME=/tmp -v "$ROOT":/app -v "$OUT/brut":/out \
  -w /app devis-factures-visual:local sh -c '
    set -u
    printf "%s\n%s\n" "cyclonedx-npm $(/app/harness/plancher/node_modules/.bin/cyclonedx-npm --version)" "npm $(npm --version)" >/out/versions-npm.txt
    n=0
    for paquet in frontend; do
      [ -f "/app/$paquet/package-lock.json" ] || continue   # aucune dépendance npm : rapports vides, datés
      n=$((n + 1))
      (cd "/app/$paquet" && /app/harness/plancher/node_modules/.bin/cyclonedx-npm --package-lock-only --output-reproducible \
        --output-format JSON --spec-version 1.6 --output-file "/out/sbom-npm-$paquet.cdx.json" >"/out/cyclonedx-npm-$paquet.log" 2>&1) || exit 11
      (cd "/app/$paquet" && npm audit --json --package-lock-only >"/out/npm-audit-$paquet.json" 2>"/out/npm-audit-$paquet.log"); [ -s "/out/npm-audit-$paquet.json" ] || exit 12
    done
    [ "$n" -gt 0 ] || exit 0
    node /app/harness/plancher/fusion-npm.mjs /out >/out/fusion-npm.log 2>&1 || exit 11
  '; code_npm=$?
case "$code_npm" in
  0) ;;
  11) ko "inventaire npm : cyclonedx-npm a échoué"; tail -3 "$OUT/brut/cyclonedx-npm.log" | sed 's/^/    /' ;;
  12) ko "dépendances npm : npm audit n'a pas produit de rapport" ;;
  *) ko "npm : outils absents (code $code_npm)" ;;
esac

# --- 4. Rapports mis en forme (commit, date, versions) ---------------------------------------
{
  printf '{'
  printf '"gitleaks": "%s", ' "${version_gitleaks:-absent}"
  sed -n 's/^cargo-cyclonedx-cyclonedx \(.*\)$/"cargo-cyclonedx": "\1", /p; s/^cargo-audit-audit \(.*\)$/"cargo-audit": "\1", /p' "$OUT/brut/versions-rust.txt" 2>/dev/null
  sed -n 's/^cyclonedx-npm \(.*\)$/"cyclonedx-npm": "\1", /p; s/^npm \(.*\)$/"npm": "\1", /p' "$OUT/brut/versions-npm.txt" 2>/dev/null
  printf '"plancher": "1"}\n'
} | tr -d '\n' > "$OUT/brut/versions.json"
docker run --rm --user "$UTILISATEUR" -v "$ROOT/harness/plancher":/outils:ro -v "$OUT":/rapports \
  devis-factures-visual:local node /outils/rapports.mjs /rapports "$commit" "$date" "$modifie" | sed 's/^/  /' \
  || ko "mise en forme des rapports : échec"
for r in sbom-rust.cdx.json sbom-npm.cdx.json dependances.json licences.json secrets.json clippy.json injections-sql.json; do
  [ -s "$OUT/$r" ] || ko "rapport manquant : $r"
done

echo ""
if [ "$fail" = 0 ]; then echo "plancher: 🟢 aucun secret, rapports produits dans ${OUT#"$ROOT"/}"; else echo "plancher: 🔴"; fi
exit "$fail"
