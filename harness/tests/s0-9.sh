#!/usr/bin/env bash
# S0.9 — chaque donnée a un propriétaire, et la base le vérifie elle-même. Part « harnais » de ses
# quatre classes : ce qui se lit dans les fichiers. Le reste est prouvé sur la vraie base, **dans les
# deux modes** (`DF_ISOLATION=role` puis `sans_role`), par le gate `integration`
# (adaptateurs/tests/proprietaire.rs : PRO1 sur le schéma réel et sur des tables d'essai, lectures,
# modifications et suppressions croisées refusées, connexion réutilisée, garde au démarrage).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.9]"
GLOBALES="$RACINE/database/tables-globales.txt"

# --- @happy : les deux modes sont joués par le gate integration ; la garde est au démarrage.
verifier "@happy le gate integration joue l'isolation dans les deux modes" \
  bash -c "grep -q 'for mode in role sans_role' '$RACINE/harness/run-integration.sh' && grep -q 'DF_ISOLATION=\"\$mode\"' '$RACINE/harness/run-integration.sh'"
verifier "@happy le serveur passe la garde du login avant d'écouter" grep -q 'garde_au_demarrage' "$RACINE/http/src/main.rs"

# --- @negative : une table créée sans propriétaire ni déclaration est vue par PRO1 (tests de la
# base) ; ici, chaque migration qui crée une table soit la déclare globale, soit pose la politique.
tables_couvertes() {
  local f t manque=0
  for f in "$RACINE"/database/migrations/pending/*.up.sql; do
    for t in $(sed -n 's/^CREATE TABLE \([a-z_]*\).*/\1/p' "$f"); do
      grep -q "^$t :" "$GLOBALES" && continue
      grep -q "ALTER TABLE $t FORCE ROW LEVEL SECURITY" "$f" && grep -q "CREATE POLICY [a-z_]* ON $t" "$f" \
        || { echo "    $t ($(basename "$f")) : ni globale, ni politique forcée"; manque=1; }
    done
  done
  return "$manque"
}
verifier "@negative chaque table des migrations est globale déclarée, ou porte sa politique forcée" tables_couvertes

# --- @edge : le compte posé l'est pour la seule transaction (set_config local), jamais sur la connexion.
verifier "@edge le compte est posé pour la transaction seule (set_config(…, true))" \
  bash -c "grep -q \"set_config('df.compte', \\\$1, true)\" '$RACINE/adaptateurs/src/proprietaire.rs' && ! grep -q 'after_connect' '$RACINE/adaptateurs/src/lib.rs'"

# --- @edge (E33, ferme V2-E31) : une base et un login par arbre de travail. Deux copies du dépôt
# (deux chemins) ont chacune les leurs, suffixés de l'empreinte de leur chemin, comme leur volume de
# compilation ; le dépôt principal garde devis_factures_app.
noms_de_l_arbre() {  # noms_de_l_arbre <racine> [DF_DEPOT_PRINCIPAL] : affiche « base volume »
  env -u DF_DB -u DF_TARGET_VOLUME ${2:+DF_DEPOT_PRINCIPAL="$2"} \
    bash -c 'source "$1/harness/ensure-images.sh"; echo "$DF_DB $DF_TARGET_VOLUME"' _ "$1"
}
base_par_arbre() {
  local a b e1 e2
  a="$(copie_du_depot)"; b="$(copie_du_depot)"
  e1="$(printf '%s' "$a" | sha256sum | cut -c1-12)"; e2="$(printf '%s' "$b" | sha256sum | cut -c1-12)"
  [ "$(noms_de_l_arbre "$a")" = "devis_factures_app_$e1 devis_factures_target_$e1" ] \
    && [ "$(noms_de_l_arbre "$b")" = "devis_factures_app_$e2 devis_factures_target_$e2" ] \
    && [ "$e1" != "$e2" ] \
    && [ "$(noms_de_l_arbre "$a" "$a")" = "devis_factures_app devis_factures_target" ]
}
verifier "@edge une base et un login par arbre de travail, suffixés de son empreinte ; le dépôt principal garde devis_factures_app" base_par_arbre
verifier "@edge oublier-arbre refuse le dépôt principal (code 2), rien n'y est supprimé" \
  bash -c 'a="$1"; env -u DF_DB -u DF_TARGET_VOLUME DF_DEPOT_PRINCIPAL="$a" bash "$a/harness/oublier-arbre.sh" 2>/dev/null; [ $? = 2 ]' _ "$(copie_du_depot)"

oublier_une_copie() {
  local c base n
  c="$(copie_du_depot)"
  base="$(noms_de_l_arbre "$c" | cut -d' ' -f1)"
  compter() { docker exec devis-factures-postgres psql -U harnais -d harnais -tAc \
    "SELECT (SELECT count(*) FROM pg_database WHERE datname = '$base') + (SELECT count(*) FROM pg_roles WHERE rolname = '$base')"; }
  env -u DF_DB -u DF_TARGET_VOLUME bash -c 'source "$1/harness/ensure-images.sh"; ensure_postgres && ensure_role_proprietaire && reset_schema' _ "$c" || return 1
  docker volume create "devis_factures_target_${base#devis_factures_app_}" >/dev/null
  n="$(compter)"; [ "$n" = 2 ] || { echo "    base et login de la copie absents ($n)"; return 1; }
  env -u DF_DB -u DF_TARGET_VOLUME bash "$c/harness/oublier-arbre.sh" >/dev/null || return 1
  n="$(compter)"; [ "$n" = 0 ] || { echo "    base ou login de la copie restés ($n)"; return 1; }
  ! docker volume inspect "devis_factures_target_${base#devis_factures_app_}" >/dev/null 2>&1
}
verifier "@edge une copie pose sa base et son login, puis oublier-arbre retire base, login et volume" oublier_une_copie

# --- @security : liste des tables globales avec leur raison ; accès hors propriétaire énumérés.
verifier "@security tables globales listées avec leur raison : compte, session, jeton_lien" \
  bash -c "for t in compte session jeton_lien; do grep -qE \"^\$t : .{10,}\" '$GLOBALES' || exit 1; done"
verifier "@security accès hors propriétaire énumérés (connexion, inscription, envoi des courriels), avec leur raison" \
  bash -c "grep -q 'enum AccesPlateforme' '$RACINE/adaptateurs/src/proprietaire.rs' && for v in Identite Inscription EnvoiCourriels; do grep -q \"AccesPlateforme::\$v => \\\"\" '$RACINE/adaptateurs/src/proprietaire.rs' || exit 1; done"
verifier "@security l'accès de plateforme n'est jamais posé par défaut sur une connexion" \
  bash -c "! grep -rn \"df.plateforme', 'oui'\\|SET df.plateforme\" '$RACINE/adaptateurs/src' '$RACINE/database'"

fin S0.9
