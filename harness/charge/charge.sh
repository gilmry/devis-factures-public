#!/usr/bin/env bash
# Banc de montée en charge (demande de Gilles Maury du 2026-11-19, registre PROJET.md) : combien
# d'utilisateurs simultanés le service tient-il sur un serveur à environ 5 € par mois ?
# Joué EN LOCAL seulement, jamais contre un hébergeur. Gate lourd, NON BLOQUANT, hors de ci.sh :
#   bash harness/gate-lourd.sh bash harness/charge/charge.sh
# Rapport commenté : docs/pilotage/montee-en-charge.md. Sorties brutes : rapports/charge/<date>/
# (ignoré par git), dont tableau.md, à recopier dans le rapport.
#
# Ce qui est joué :
#   1. les binaires release `server` et `jeu-essai` (comme deploiement/alwaysdata/construire.sh),
#      compilés dans l'image du harnais (harness/ensure-images.sh, mêmes volumes de cache) ;
#   2. « la machine » : PostgreSQL et le serveur dans UN conteneur (harness/charge/machine.sh),
#      limité au gabarit ci-dessous, sur un cœur réservé. harness/serve.sh n'est pas repris tel quel :
#      il compile en debug, sans limite, sur le port 8080 du poste et remet à neuf la base PARTAGÉE
#      du harnais ; ici la base est propre au banc et vit dans la machine limitée ;
#   3. des comptes fictifs (bin `jeu-essai`, adresses en `.invalid`), un par utilisateur virtuel ;
#   4. la charge : k6 (image épinglée), dans SON conteneur, sur d'autres cœurs, hors des limites de
#      la machine ; un passage par palier ; docker stats et pg_stat_activity relevés pendant ce temps.
# Codes de sortie : 0 le banc a tourné (quel que soit le résultat) ; 1 le banc n'a pas pu tourner ;
# 2 mauvais usage.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ICI="$ROOT/harness/charge"
[ "$#" -eq 0 ] || { echo "usage : bash harness/gate-lourd.sh bash harness/charge/charge.sh (réglages par l'environnement)" >&2; exit 2; }

# --- Paramètres du banc (modifiables par l'environnement) ---------------------------------------
# Gabarit fixé par Gilles Maury le 2026-11-20 : le serveur à 5 € par mois a 1 vCPU, 1 Go de mémoire
# et 50 Go de disque ; base et service ensemble. Le disque n'est pas limité par le banc (hypothèse du
# rapport) : l'occupation de la base est relevée à la fin (occupation.txt).
CPUS="${DF_CHARGE_CPUS:-1}"
MEMOIRE="${DF_CHARGE_MEMOIRE:-1g}"
# Cœur réservé à la machine (un vCPU = un cœur) ; k6 tourne sur d'autres cœurs.
NB_COEURS="$(nproc)"
COEUR_MACHINE="${DF_CHARGE_COEUR:-$((NB_COEURS - 1))}"
COEURS_K6="${DF_CHARGE_COEURS_K6:-0-$((NB_COEURS > 4 ? 3 : NB_COEURS - 2))}"
# Paliers : utilisateurs virtuels simultanés. Durée tenue de chaque palier, après une montée.
PALIERS="${DF_CHARGE_PALIERS:-10 80 160 320 400 480 640}"
MONTEE="${DF_CHARGE_MONTEE:-15s}"
DUREE="${DF_CHARGE_DUREE:-60s}"
# Arrêt après ce nombre de paliers qui ne tiennent pas le critère.
ARRET_APRES="${DF_CHARGE_ARRET_APRES:-1}"
# Temps de réflexion d'un utilisateur entre deux écrans, en secondes (tiré uniformément).
PENSEE_MIN="${DF_CHARGE_PENSEE_MIN:-2}"
PENSEE_MAX="${DF_CHARGE_PENSEE_MAX:-5}"
# Critère de tenue, écrit d'avance : p95 hors PDF, p95 du PDF (millisecondes), taux d'erreur.
P95_COURANT_MS="${DF_CHARGE_P95_COURANT_MS:-1000}"
P95_PDF_MS="${DF_CHARGE_P95_PDF_MS:-3000}"
ERREURS_MAX="${DF_CHARGE_ERREURS_MAX:-0.01}"
# Outils, épinglés par version ET empreinte (aucune autre requête vers l'extérieur).
K6_IMAGE="${DF_CHARGE_K6_IMAGE:-grafana/k6:1.4.0@sha256:6a3ee54ac0e9ff5527923f6295257453dd88012f32f40dadf0eb1b638cbb21c7}"
PG_IMAGE="${DF_CHARGE_PG_IMAGE:-postgres:16@sha256:f9a7b9ebf6f56201f949db745e47bc423c0f0f8294bafe991cc10bf74b029657}"
MACHINE="devis-factures-charge"
# ------------------------------------------------------------------------------------------------

source "$ROOT/harness/ensure-images.sh"; ensure_rust_image
HORODATAGE="$(date -u +%Y%m%dT%H%M%SZ)"
SORTIE="${DF_CHARGE_SORTIE:-$ROOT/rapports/charge/$HORODATAGE}"
mkdir -p "$SORTIE"
COMMIT="$(git -C "$ROOT" rev-parse --short HEAD)"
journal() { echo "[charge] $*" >&2; }

nettoyer() {
  [ -n "${ECHANTILLONNEUR:-}" ] && kill "$ECHANTILLONNEUR" 2>/dev/null || true
  docker logs "$MACHINE" > "$SORTIE/machine.log" 2>&1 || true
  docker rm -f -v "$MACHINE" >/dev/null 2>&1 || true
  docker ps -aq --filter "label=df.banc-charge=$HORODATAGE" | xargs -r docker rm -f -v >/dev/null 2>&1 || true
}
trap nettoyer EXIT
# Une machine d'un passage précédent interrompu (même nom) : retirée, elle n'appartient qu'au banc.
docker rm -f -v "$MACHINE" >/dev/null 2>&1 || true

journal "compilation release (server, jeu-essai)…"
docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local \
  cargo build --quiet --release --locked --bin server --bin jeu-essai >&2

# Secrets du passage, tirés ici, jamais écrits : mot de passe de la base et des comptes fictifs.
alea() { head -c 12 /dev/urandom | od -An -tx1 | tr -d ' \n'; }
MDP_BASE="$(alea)"; MDP_ADMIN="$(alea)"; MDP_COMPTES="banc $(alea)"

journal "machine : $CPUS vCPU (cœur $COEUR_MACHINE), $MEMOIRE de mémoire, sans échange ; base et service ensemble"
docker run -d --name "$MACHINE" --label "df.banc-charge=$HORODATAGE" \
  --cpus "$CPUS" --cpuset-cpus "$COEUR_MACHINE" --memory "$MEMOIRE" --memory-swap "$MEMOIRE" \
  -e POSTGRES_USER=admin -e POSTGRES_DB=admin -e POSTGRES_PASSWORD="$MDP_ADMIN" -e CHARGE_MDP_BASE="$MDP_BASE" \
  -e DF_DB_HOST=127.0.0.1 -e DF_DB_PORT=5432 -e DF_DB_NAME=banc -e DF_DB_USER=banc -e DF_DB_TLS=desactive \
  -e DF_HTTP_HOST=127.0.0.1 -e DF_HTTP_PORT=8080 -e DF_MIGRER=1 -e DF_COOKIE_SECURE=0 \
  -e DF_ADRESSE_PUBLIQUE=http://127.0.0.1:8080 -e DF_PUBLIC_DIR=/srv/public \
  ${DF_HTTP_KEEP_ALIVE_S:+-e DF_HTTP_KEEP_ALIVE_S="$DF_HTTP_KEEP_ALIVE_S"} \
  -v "$DF_TARGET_VOLUME":/cible:ro -v "$ROOT/public":/srv/public:ro -v "$ICI/machine.sh":/machine.sh:ro \
  --entrypoint bash "$PG_IMAGE" /machine.sh >/dev/null
sante() { docker exec "$MACHINE" bash -c 'exec 3<>/dev/tcp/127.0.0.1/8080 && printf "GET /api/v1/sante HTTP/1.0\r\n\r\n" >&3 && head -1 <&3' 2>/dev/null | grep -q ' 200'; }
for _ in $(seq 1 120); do sante && break; sleep 1; done
sante || { journal "le serveur ne répond pas"; docker logs --tail 30 "$MACHINE" >&2; exit 1; }
# Fils d'exécution du serveur (nombre de « workers » Actix sous la limite d'un cœur).
docker exec "$MACHINE" bash -c 'p=$(pgrep -f /cible/release/server | head -1); for t in /proc/$p/task/*; do cat "$t/comm"; done | sort | uniq -c' \
  > "$SORTIE/fils-du-serveur.txt" 2>/dev/null || true

# k6 partage le réseau de la machine (127.0.0.1:8080), pas ses limites.
k6() {
  docker run --rm --label "df.banc-charge=$HORODATAGE" --network "container:$MACHINE" --cpuset-cpus "$COEURS_K6" \
    --user "$(id -u):$(id -g)" -v "$ICI":/banc:ro -v "$SORTIE":/sortie \
    -e DF_CHARGE_MDP="$MDP_COMPTES" -e DF_CHARGE_PENSEE_MIN="$PENSEE_MIN" -e DF_CHARGE_PENSEE_MAX="$PENSEE_MAX" \
    -e DF_CHARGE_P95_COURANT_MS="$P95_COURANT_MS" -e DF_CHARGE_P95_PDF_MS="$P95_PDF_MS" -e DF_CHARGE_ERREURS_MAX="$ERREURS_MAX" \
    "$K6_IMAGE" run --no-usage-report --quiet "$@" /banc/scenario.js
}

# Comptes fictifs : un par utilisateur virtuel du plus haut palier (le jeu d'essai en pose deux).
MAX_VU=0; for p in $PALIERS; do [ "$p" -gt "$MAX_VU" ] && MAX_VU="$p"; done
journal "comptes fictifs : $MAX_VU…"
docker exec -e N="$(( (MAX_VU + 1) / 2 ))" -e MDP="$MDP_COMPTES" "$MACHINE" bash -c \
  'for i in $(seq 1 "$N"); do DF_DB_PASSWORD="$CHARGE_MDP_BASE" /cible/release/jeu-essai "$MDP" http://127.0.0.1:8080 | tr " " "\n"; done' \
  > "$SORTIE/comptes.txt"
grep -c '@parcours.invalid$' "$SORTIE/comptes.txt" | grep -qx "$(( (MAX_VU + 1) / 2 * 2 ))" || { journal "jeu d'essai incomplet"; exit 1; }
journal "préparation des comptes (entreprise, pays et régime)…"
k6 -e DF_CHARGE_MODE=preparer -e DF_CHARGE_VUS="$MAX_VU" >&2 || { journal "préparation en échec"; exit 1; }

# Pression mémoire de la machine (cgroup v2) : limite atteinte, OOM, défauts de page majeurs,
# relectures de pages évincées. Sans échange possible (--memory-swap = --memory).
memoire() {
  docker exec "$MACHINE" sh -c 'cat /sys/fs/cgroup/memory.events; grep -E "^(anon|file|pgmajfault|workingset_refault_file) " /sys/fs/cgroup/memory.stat' 2>/dev/null
}

# Relevés pendant un palier : processeur et mémoire de la machine, connexions à la base.
echantillonner() {
  local fichier="$1"
  while :; do
    printf '%s;%s;%s\n' "$(date +%s)" \
      "$(docker stats --no-stream --format '{{.CPUPerc}};{{.MemUsage}}' "$MACHINE" 2>/dev/null)" \
      "$(docker exec "$MACHINE" psql -U admin -d admin -tAc "SELECT count(*) FILTER (WHERE state = 'active'), count(*) FROM pg_stat_activity WHERE datname = 'banc'" 2>/dev/null | tr '|' ';')" \
      >> "$fichier"
  done
}

ECHECS=0
for vus in $PALIERS; do
  journal "palier $vus utilisateurs ($MONTEE de montée, $DUREE tenus) — charge du poste : $(uptime | sed 's/.*load average: //')"
  uptime | sed 's/.*load average: //' > "$SORTIE/palier-$vus.uptime"
  : > "$SORTIE/palier-$vus.stats"
  memoire > "$SORTIE/palier-$vus.memoire-avant"
  echantillonner "$SORTIE/palier-$vus.stats" & ECHANTILLONNEUR=$!
  code=0
  k6 -e DF_CHARGE_MODE=charge -e DF_CHARGE_VUS="$vus" -e DF_CHARGE_MONTEE="$MONTEE" -e DF_CHARGE_DUREE="$DUREE" \
     -e DF_CHARGE_RESUME="/sortie/palier-$vus.json" >&2 || code=$?
  kill "$ECHANTILLONNEUR" 2>/dev/null || true; wait "$ECHANTILLONNEUR" 2>/dev/null || true; ECHANTILLONNEUR=""
  uptime | sed 's/.*load average: //' >> "$SORTIE/palier-$vus.uptime"
  memoire > "$SORTIE/palier-$vus.memoire-apres"
  etat="$(docker inspect -f '{{.State.Running}} {{.State.OOMKilled}}' "$MACHINE" 2>/dev/null || echo "absent absent")"
  echo "$etat" > "$SORTIE/palier-$vus.etat"
  [ -f "$SORTIE/palier-$vus.json" ] || { journal "palier $vus : pas de résumé (k6 code $code)"; exit 1; }
  if python3 -I "$ICI/tableau.py" tient "$SORTIE" "$vus" "$P95_COURANT_MS" "$P95_PDF_MS" "$ERREURS_MAX"; then
    journal "palier $vus : tenu"
  else
    journal "palier $vus : NON tenu"; ECHECS=$((ECHECS + 1))
  fi
  [ "$etat" = "true false" ] || { journal "la machine s'est arrêtée ($etat)"; break; }
  [ "$ECHECS" -ge "$ARRET_APRES" ] && break
done

docker exec "$MACHINE" psql -U admin -d banc -tAc \
  "SELECT 'devis émis : ' || (SELECT count(*) FROM document_emis) || ' ; taille de la base : ' || pg_size_pretty(pg_database_size('banc'))" \
  > "$SORTIE/base.txt" 2>/dev/null || true
# Occupation du disque par la base : taille et lignes de chaque table, dossier de données complet.
docker exec "$MACHINE" psql -U admin -d banc -q -c "VACUUM ANALYZE" >/dev/null 2>&1 || true
docker exec "$MACHINE" psql -U admin -d banc -q -c \
  "SELECT relname AS table, n_live_tup AS lignes, pg_total_relation_size(relid) AS octets FROM pg_stat_user_tables ORDER BY 3 DESC" \
  > "$SORTIE/occupation.txt" 2>/dev/null || true
docker exec "$MACHINE" psql -U admin -d banc -tAc \
  "SELECT 'comptes ' || (SELECT count(*) FROM compte) || ' ; clients ' || (SELECT count(*) FROM client) || ' ; devis ' || (SELECT count(*) FROM devis) || ' ; documents émis ' || (SELECT count(*) FROM document_emis) || ' ; base ' || pg_database_size('banc') || ' octets'" \
  >> "$SORTIE/occupation.txt" 2>/dev/null || true
docker exec "$MACHINE" sh -c 'echo "dossier de données : $(du -sb /var/lib/postgresql/data | cut -f1) octets ; journal (WAL) : $(du -sb /var/lib/postgresql/data/pg_wal | cut -f1) octets"' \
  >> "$SORTIE/occupation.txt" 2>/dev/null || true
cat > "$SORTIE/contexte.txt" <<EOF
commit $COMMIT, $(date -u '+%Y-%m-%d %H:%M UTC')
machine : $CPUS vCPU (cœur $COEUR_MACHINE sur $NB_COEURS), $MEMOIRE, sans échange, image $PG_IMAGE
k6 : $K6_IMAGE, cœurs $COEURS_K6
paliers : $PALIERS ; montée $MONTEE, tenue $DUREE ; réflexion $PENSEE_MIN à $PENSEE_MAX s
critère : p95 hors PDF < $P95_COURANT_MS ms, p95 PDF < $P95_PDF_MS ms, erreurs < $ERREURS_MAX
EOF
python3 -I "$ICI/tableau.py" tableau "$SORTIE" "$P95_COURANT_MS" "$P95_PDF_MS" "$ERREURS_MAX" > "$SORTIE/tableau.md"
cat "$SORTIE/contexte.txt" "$SORTIE/tableau.md" "$SORTIE/base.txt" 2>/dev/null
journal "sorties : $SORTIE"
