#!/usr/bin/env bash
# S0.3 — liaison chiffrée avec la base, réponses compressées, journal sans donnée personnelle.
# Quatre classes de tests (backlog, Sprint 0), contre le serveur réel et PostgreSQL du harnais
# (TLS, autorité propre au harnais). Une base en clair et une autorité étrangère sont tirées pour
# l'occasion, puis jetées.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
source "$RACINE/harness/ensure-images.sh"; ensure_rust_image; ensure_postgres; ensure_app_db
echo "[S0.3]"
PORT="${DF_SOCLE_PORT:-18482}"; BASE="http://127.0.0.1:$PORT"
CLAIR=devis-factures-postgres-clair; PORT_CLAIR=15463
TMP="$(mktemp -d)"; cid=""
arreter() { [ -z "$cid" ] || docker rm -f "$cid" >/dev/null 2>&1; cid=""; }
trap 'arreter; docker rm -f "$CLAIR" >/dev/null 2>&1; rm -rf "$TMP"' EXIT

docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local cargo build --quiet --bin server
# serveur <env…> : lance le serveur en tâche de fond ; serveur_refuse <motif> <env…> : il doit
# refuser de démarrer (78) et le dire.
serveur() {
  arreter
  cid=$(docker run -d --network host -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" -v "$DF_TLS_DIR":/tls:ro \
    -e DF_HTTP_HOST=127.0.0.1 -e DF_HTTP_PORT="$PORT" -e DF_MIGRER=1 "$@" devis-factures-rust:local ./target/debug/server)
  local i; for i in $(seq 1 40); do curl -sf "$BASE/api/v1/sante" >/dev/null 2>&1 && return 0; sleep 0.25; done
  docker logs "$cid" 2>&1 | tail -3; return 1
}
serveur_refuse() {
  local motif="$1"; shift; local sortie code
  sortie="$(timeout 60 docker run --rm --network host -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" -v "$DF_TLS_DIR":/tls:ro \
    -e DF_HTTP_HOST=127.0.0.1 -e DF_HTTP_PORT="$PORT" "$@" devis-factures-rust:local ./target/debug/server 2>&1)" && code=0 || code=$?
  echo "$sortie" > "$TMP/refus.log"
  [ "$code" = 78 ] && printf '%s' "$sortie" | grep -qE "$motif"
}
entetes() { curl -s -o /dev/null -D - "$@" | tr -d '\r' | tr 'A-Z' 'a-z'; }
# Un fichier d'îlot servi (le plus gros des scripts construits) : depuis E67, ceux des pages de /app.
ILOT="$(cd "$RACINE/public" && ls -S app/assets/*.js | head -1)"
porte_securite() {
  local h="$1" a
  for a in 'strict-transport-security: max-age=' 'x-content-type-options: nosniff' 'x-frame-options: deny' 'referrer-policy: '; do
    printf '%s' "$h" | grep -q "^$a" || { echo "    en-tête absent : ${a%%:*}"; return 1; }
  done
}

# --- @happy : démarrage sur une base qui exige… et prouve TLS, certificat vérifié ; réponse
# compressée avec ses en-têtes.
reset_schema
verifier "@happy démarrage, DF_DB_TLS=verifie, autorité du harnais : le serveur répond" \
  serveur "${DB_ENV[@]}" -e DF_DB_TLS=verifie -e DF_DB_CA=/tls/autorite.crt
toutes_chiffrees() {
  local n; n="$(docker exec devis-factures-postgres psql -U harnais -d harnais -tAc \
    "SELECT count(*) FILTER (WHERE NOT s.ssl), count(*) FROM pg_stat_ssl s JOIN pg_stat_activity a USING (pid) WHERE a.usename = '$DF_DB'")"
  [ "${n%%|*}" = 0 ] && [ "${n##*|}" -ge 1 ]
}
verifier "@happy toutes les connexions du serveur à la base sont chiffrées (pg_stat_ssl)" toutes_chiffrees
h="$(entetes -H 'Accept-Encoding: gzip' "$BASE/$ILOT")"
verifier "@happy îlot demandé en gzip : réponse compressée (Content-Encoding: gzip)" bash -c "printf '%s' '$h' | grep -q '^content-encoding: gzip'"
verifier "@happy … et elle porte les quatre en-têtes de sécurité du kit" porte_securite "$h"
lisible() { curl -s --compressed "$BASE/$ILOT" | cmp -s - "$RACINE/public/$ILOT"; }
verifier "@happy le contenu décompressé est l'îlot servi, octet pour octet" lisible
h="$(entetes -H 'Accept-Encoding: br' "$BASE/app/connexion/")"
verifier "@happy page demandée en brotli : compressée (br), en-têtes présents" bash -c "printf '%s' '$h' | grep -q '^content-encoding: br' && $(declare -f porte_securite); porte_securite \"\$0\"" "$h"

# --- @negative : liaison chiffrée exigée, base qui la refuse → refus de démarrer, nommé.
docker rm -f "$CLAIR" >/dev/null 2>&1
docker run -d --name "$CLAIR" -e POSTGRES_DB=clair -e POSTGRES_USER=clair -e POSTGRES_PASSWORD=clair \
  -p "127.0.0.1:$PORT_CLAIR:5432" postgres:16 >/dev/null
for _ in $(seq 1 60); do docker exec "$CLAIR" pg_isready -U clair -d clair >/dev/null 2>&1 && break; sleep 1; done
sleep 1
# Login sans privilège, comme celui d'un hébergeur : depuis S0.9, le serveur refuse de démarrer sur
# un superutilisateur (le compte d'amorce de l'image en est un).
docker exec "$CLAIR" psql -U clair -d clair -q -c "CREATE ROLE clair_app LOGIN PASSWORD 'clair_app' NOSUPERUSER NOBYPASSRLS NOCREATEROLE NOCREATEDB" \
  -c "CREATE DATABASE clair_app OWNER clair_app" >/dev/null
BASE_CLAIRE=(-e DF_DB_HOST=127.0.0.1 -e DF_DB_PORT="$PORT_CLAIR" -e DF_DB_NAME=clair_app -e DF_DB_USER=clair_app -e DF_DB_PASSWORD=clair_app)
verifier "@negative base sans TLS, DF_DB_TLS=exige : refus de démarrer (78), message qui le dit" \
  serveur_refuse 'liaison chiffrée avec la base impossible \(DF_DB_TLS=exige\)' "${BASE_CLAIRE[@]}" -e DF_DB_TLS=exige
verifier "@negative base sans TLS, DF_DB_TLS absent (défaut : exigé) : refus aussi" \
  serveur_refuse 'liaison chiffrée avec la base impossible \(DF_DB_TLS=exige\)' "${BASE_CLAIRE[@]}"
verifier "@negative DF_DB_TLS invalide : refus, la variable est nommée" \
  serveur_refuse 'DF_DB_TLS invalide' "${DB_ENV[@]}" -e DF_DB_TLS=peut-etre
temoin_clair() { serveur "${BASE_CLAIRE[@]}" -e DF_DB_TLS=desactive; }
verifier "@negative témoin : la même base en clair, demandée en clair (desactive), démarre" temoin_clair
arreter; docker rm -f "$CLAIR" >/dev/null 2>&1

# --- @edge : sans compression demandée, réponse lisible ; réponse très petite ; gate integration
# rejoué sur la liaison chiffrée.
reset_schema
serveur "${DB_ENV[@]}" >/dev/null
h="$(entetes "$BASE/$ILOT")"
sans_compression() { ! printf '%s' "$h" | grep -q '^content-encoding:' && curl -s "$BASE/$ILOT" | cmp -s - "$RACINE/public/$ILOT"; }
verifier "@edge navigateur sans compression : réponse en clair, lisible telle quelle" sans_compression
petite() { [ "$(curl -s --compressed -H 'Accept-Encoding: gzip' "$BASE/api/v1/session")" = '{"code":"non_authentifie","message":"Authentification requise."}' ]; }
verifier "@edge réponse très petite (refus sans session) demandée en gzip : lisible telle quelle" petite
integration_chiffree() {
  docker run --rm --network host -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" \
    devis-factures-rust:local cargo run --quiet --bin integration > "$TMP/integration.log" 2>&1 \
    && grep -q '✓ liaison chiffrée avec la base' "$TMP/integration.log"
}
verifier "@edge gate integration rejoué : vert, sur une liaison chiffrée (vérifiée côté base)" integration_chiffree

# --- @security : en-têtes jamais perdus ; journal sans adresse, sans corps, sans jeton ;
# certificat de la base non reconnu → refus.
toujours_les_entetes() {
  local url enc
  for url in "$BASE/" "$BASE/app/" "$BASE/api/v1/sante" "$BASE/api/v1/session" "$BASE/api/v1/inconnue"; do
    for enc in gzip br zstd identity; do
      porte_securite "$(entetes -X GET -H "Accept-Encoding: $enc" "$url")" || { echo "    $url ($enc)"; return 1; }
    done
  done
}
verifier "@security les quatre en-têtes du kit sur page, API et erreur, quelle que soit la compression" toujours_les_entetes
COURRIEL="ada.$(date +%s)@exemple.invalid"; MDP="mdp-$(head -c 9 /dev/urandom | od -An -tx1 | tr -d ' \n')"
JETON="lien-$(head -c 12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
# E67 : sans le domaine d'exemple, plus aucune route à paramètre de chemin ; la preuve du motif
# passe par les routes de l'identité (adresse, mot de passe et jeton dans le corps, la chaîne de
# requête et les en-têtes).
curl -s -o /dev/null "$BASE/api/v1/sante?courriel=$COURRIEL&jeton=$JETON"
curl -s -o /dev/null -X POST "$BASE/api/v1/session" -H 'Content-Type: application/json' -d "{\"adresse\":\"$COURRIEL\",\"mot_de_passe\":\"$MDP\"}"
curl -s -o /dev/null -X POST "$BASE/api/v1/inscription" -H 'Content-Type: application/json' -d "{\"adresse\":\"$COURRIEL\",\"motdepasse\":\"$MDP\"}"
curl -s -o /dev/null -X DELETE "$BASE/api/v1/session" -H "Authorization: Bearer $JETON" -H "Cookie: df_session=$JETON"
curl -s -o /dev/null -X POST "$BASE/api/v1/mot-de-passe" -H 'Content-Type: application/json' -d "{\"jeton\":\"$JETON\",\"mot_de_passe\":\"$MDP\"}"
curl -s -o /dev/null "$BASE/lien/$JETON"
sleep 0.5
docker logs "$cid" > "$TMP/journal.log" 2>&1
verifier "@security le journal existe et compte les requêtes (méthode, motif de route, code)" \
  bash -c "grep -q 'requête POST /api/v1/session → 401' '$TMP/journal.log' && grep -q 'requête DELETE /api/v1/session → 401' '$TMP/journal.log'"
verifier "@security journal sans adresse électronique, sans mot de passe, sans jeton ni lien" \
  bash -c "! grep -qF -e '$COURRIEL' -e '$MDP' -e '$JETON' -e 'exemple.invalid' '$TMP/journal.log'"
verifier "@security journal sans corps de requête ni chaîne de requête" \
  bash -c "! grep -qE 'mot_de_passe|motdepasse|courriel=|\\?' '$TMP/journal.log'"
arreter
autre_autorite() {
  docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$TMP":/sortie postgres:16 sh -c \
    'openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=autorite etrangere" -keyout /tmp/k -out /sortie/etrangere.crt 2>/dev/null' \
    && cp "$TMP/etrangere.crt" "$DF_TLS_DIR/etrangere.crt"
}
autre_autorite
verifier "@security certificat de la base signé par une autre autorité (DF_DB_TLS=verifie) : refus de démarrer (78), nommé" \
  serveur_refuse 'liaison chiffrée avec la base impossible \(DF_DB_TLS=verifie\)' "${DB_ENV[@]}" -e DF_DB_TLS=verifie -e DF_DB_CA=/tls/etrangere.crt
verifier "@security DF_DB_TLS=verifie sans autorité : les autorités publiques ne reconnaissent pas la base, refus" \
  serveur_refuse 'liaison chiffrée avec la base impossible \(DF_DB_TLS=verifie\)' "${DB_ENV[@]}" -e DF_DB_TLS=verifie
verifier "@security aucun refus ne recopie le mot de passe de la base" bash -c "! grep -qF '$DF_DB@' '$TMP/refus.log'"
rm -f "$DF_TLS_DIR/etrangere.crt"

fin S0.3
