#!/usr/bin/env bash
# S0.14 — les mêmes contrôles sur le poste et sur la forge. Part prouvée ici : le crochet pre-push
# (appelé directement, sur des copies, jamais par `git push`), le dossier de preuves, et la forme du
# workflow. Part NON prouvée tant que rien n'est poussé : le workflow tournant sur la forge.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.14]"
W="$RACINE/.github/workflows/ci.yml"
ZERO=0000000000000000000000000000000000000000

# Copie dont la suite est remplacée par un résultat connu (« exit 0 » ou « exit 1 ») ; le crochet et
# gate-lourd.sh sont les vrais, avec un verrou à part (le gate socle tient déjà celui du poste).
copie_suite() {  # copie_suite <code de la suite> : affiche le chemin
  local c; c="$(copie_du_depot)"
  printf '#!/usr/bin/env bash\necho "suite jouée" > "%s/.suite-jouee"\nexit %s\n' "$c" "$1" > "$c/harness/ci.sh"
  git -C "$c" -c user.name=socle -c user.email=socle@exemple.invalid commit -qam "suite d'essai"
  echo "$c"
}
pousser() {  # pousser <copie> [sha] : appelle le crochet comme git le ferait pour une branche
  local c="$1" sha="${2:-$(git -C "$1" rev-parse HEAD)}"
  (cd "$c" && printf 'refs/heads/essai %s refs/heads/essai %s\n' "$sha" "$ZERO" \
    | DF_VERROU="$c/.verrou" bash .githooks/pre-push >/dev/null 2>&1)
}

# --- @happy
C="$(copie_suite 0)"
verifier "@happy suite verte : le crochet laisse partir la poussée, après avoir joué la suite" \
  bash -c 'pousser() { '"$(declare -f pousser | sed '1,2d;$d')"'; }; pousser "$1" && test -f "$1/.suite-jouee"' _ "$C"
dossier_produit() {
  local d; d="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$$.XXXXXX")"
  bash "$RACINE/harness/preuves.sh" "$d/preuves" >/dev/null || return 1
  python3 -I - "$d/preuves" "$(git -C "$RACINE" rev-parse HEAD)" <<'PY'
import hashlib, json, sys
from pathlib import Path
d = Path(sys.argv[1]); m = json.loads((d / "manifeste.json").read_text(encoding="utf-8"))
assert m["commit"] == sys.argv[2] and m["date_du_commit"], m
noms = {f["fichier"] for f in m["fichiers"]}
for n in ("plancher-sbom-rust.cdx.json", "plancher-sbom-npm.cdx.json", "plancher-dependances.json",
          "plancher-licences.json", "plancher-secrets.json", "plancher-clippy.json", "plancher-injections-sql.json",
          "hom1.txt", "fis1.txt"):
    assert n in noms, f"{n} absent du dossier"
for f in m["fichiers"]:
    assert hashlib.sha256((d / f["fichier"]).read_bytes()).hexdigest() == f["sha256"], f["fichier"]
assert (d / "fis1.txt").read_text(encoding="utf-8").startswith("FIS1 : vert")
PY
}
verifier "@happy passe complète : dossier de preuves produit (plancher, HOM1, FIS1), signé du commit" dossier_produit
verifier "@happy forge, branche principale : la suite complète (bash harness/ci.sh), puis le dossier de preuves" \
  bash -c "grep -q \"if: github.ref == 'refs/heads/main'\" '$W' && grep -q 'run: bash harness/ci.sh' '$W' && grep -q 'run: bash harness/preuves.sh preuves' '$W'"
verifier "@happy forge, autre branche : le plancher et verify (critère de S0.14, E42 fermé)" \
  bash -c "grep -q \"if: github.ref != 'refs/heads/main'\" '$W' && [ \"\$(grep -c 'run: bash harness/' '$W')\" = 4 ] && grep -q 'run: bash harness/plancher.sh' '$W' && grep -q 'run: bash harness/verify.sh' '$W'"

# --- @negative
C="$(copie_suite 1)"
verifier "@negative gate rouge : poussée arrêtée en local" bash -c '! (cd "$1" && printf "refs/heads/e %s refs/heads/e %s\n" "$(git rev-parse HEAD)" '"$ZERO"' | DF_VERROU="$1/.verrou" bash .githooks/pre-push >/dev/null 2>&1)' _ "$C"
C="$(copie_suite 0)"; printf '\n// modifié\n' >> "$C/domaine/src/lib.rs"
verifier "@negative modification suivie non commitée : poussée refusée, sans jouer la suite" \
  bash -c '! (cd "$1" && printf "refs/heads/e %s refs/heads/e %s\n" "$(git rev-parse HEAD)" '"$ZERO"' | DF_VERROU="$1/.verrou" bash .githooks/pre-push >/dev/null 2>&1) && ! test -f "$1/.suite-jouee"' _ "$C"
C="$(copie_suite 0)"
verifier "@negative ce qui part n'est pas HEAD : poussée refusée" \
  bash -c '! (cd "$1" && printf "refs/heads/e %s refs/heads/e %s\n" "$(git rev-parse HEAD~1)" '"$ZERO"' | DF_VERROU="$1/.verrou" bash .githooks/pre-push >/dev/null 2>&1)' _ "$C"
verifier "@negative job rouge sur la forge : aucun « continue-on-error », aucun « || true »" \
  bash -c "! grep -nE 'continue-on-error|\|\| *true' '$W'"

# --- @edge
C="$(copie_suite 1)"
verifier "@edge poussée qui ne fait que supprimer une branche distante : rien n'est joué" \
  bash -c '(cd "$1" && printf "(delete) %s refs/heads/vieille %s\n" '"$ZERO"' "$(git rev-parse HEAD)" | DF_VERROU="$1/.verrou" bash .githooks/pre-push >/dev/null 2>&1) && ! test -f "$1/.suite-jouee"' _ "$C"
C="$(copie_suite 0)"
deux_poussees() { (cd "$1" && for _ in 1 2; do printf 'refs/heads/e %s refs/heads/e %s\n' "$(git rev-parse HEAD)" "$ZERO" \
  | DF_VERROU="$1/.verrou" bash .githooks/pre-push >/dev/null 2>&1 || exit 1; done); }
verifier "@edge la même branche poussée deux fois sans changement : même résultat" deux_poussees "$C"
memes_preuves() {
  local d; d="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$$.XXXXXX")"
  bash "$RACINE/harness/preuves.sh" "$d/a" >/dev/null && bash "$RACINE/harness/preuves.sh" "$d/b" >/dev/null && diff -r "$d/a" "$d/b" >/dev/null
}
verifier "@edge passe relancée sur le même commit : mêmes preuves (date du commit, pas de l'horloge)" memes_preuves
verifier "@edge rapport manquant : pas de dossier de preuves (code 1)" \
  bash -c 'd="$(mktemp -d "${TMPDIR:-/tmp}/df-socle-$PPID.XXXXXX")"; DF_RAPPORTS="$d/vide" bash "$1/harness/preuves.sh" "$d/p" >/dev/null 2>&1; [ $? = 1 ]' _ "$RACINE"

# --- @security
verifier "@security aucun secret lu par la forge (aucun « secrets. »), jeton de lecture seule, non conservé" \
  bash -c "! grep -q 'secrets\.' '$W' && grep -qE '^permissions:' '$W' && grep -qE '^  contents: read$' '$W' && [ \"\$(grep -c 'persist-credentials: false' '$W')\" = 2 ]"
actions_figees() {
  local l manque=0
  while IFS= read -r l; do
    printf '%s' "$l" | grep -qE 'uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40}([[:space:]]|$)' || { echo "    non figée : $l"; manque=1; }
  done < <(grep -E '^[[:space:]-]*uses:' "$W")
  [ "$(grep -cE '^[[:space:]-]*uses:' "$W")" -gt 0 ] && return "$manque"
}
verifier "@security chaque action de la forge est figée sur une empreinte de commit" actions_figees
aucun_secret_de_production() {  # les gates de ci.sh ne développent jamais le jeton réel de l'hébergeur
  local f manque=0 vus=""
  for f in $(sed -n 's|^run bash "$ROOT/\(harness/[a-z0-9-]*\.sh\)".*|\1|p' "$RACINE/harness/ci.sh"); do
    vus+="$f "; [ -f "$RACINE/$f" ] || { echo "    $f absent"; manque=1; continue; }
    grep -nE '\$\{?ALWAYSDATA_TOKEN|source[^#]*\.env\b|\. [^#]*\.env\b' "$RACINE/$f" && manque=1
  done
  [ "$manque" = 0 ] && grep -q 'e2e-smoke' <<< "$vus"
}
verifier "@security aucun gate de ci.sh ne lit le jeton réel de l'hébergeur ni un .env (aucun secret de production)" aucun_secret_de_production
verifier "@security le crochet du dépôt est exécutable ; la politique de signalement existe (responsable : à désigner, T7)" \
  bash -c "test -x '$RACINE/.githooks/pre-push' && grep -q 'à désigner' '$RACINE/SECURITY.md'"

fin S0.14
