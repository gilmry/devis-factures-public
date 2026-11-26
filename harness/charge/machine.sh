#!/usr/bin/env bash
# « La machine » du banc de montée en charge : PostgreSQL ET le serveur dans UN SEUL conteneur,
# donc sous les mêmes limites (processeur, mémoire), comme sur un petit serveur virtuel où la base
# et le service se partagent la machine. Lancé par harness/charge/charge.sh, jamais seul.
# Entrée (environnement) : CHARGE_MDP_BASE (mot de passe du login applicatif, tiré à chaque passage
# par charge.sh), et les variables DF_* du serveur.
set -euo pipefail
: "${CHARGE_MDP_BASE:?}"

# PostgreSQL de l'image publique (réglages par défaut d'une installation neuve).
docker-entrypoint.sh postgres &
PG=$!
# Le serveur définitif écoute en TCP ; le serveur temporaire de l'initialisation, non.
for _ in $(seq 1 120); do
  pg_isready -h 127.0.0.1 -U admin -d admin -q && break
  kill -0 "$PG" 2>/dev/null || { echo "[machine] PostgreSQL s'est arrêté" >&2; exit 1; }
  sleep 0.5
done
pg_isready -h 127.0.0.1 -U admin -d admin -q || { echo "[machine] PostgreSQL n'a pas démarré" >&2; exit 1; }

# Login applicatif SANS PRIVILÈGE, propriétaire de sa base (le serveur refuse un superutilisateur).
psql -U admin -d admin -q -v ON_ERROR_STOP=1 <<SQL >/dev/null
CREATE ROLE banc LOGIN PASSWORD '$CHARGE_MDP_BASE' NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS;
CREATE DATABASE banc OWNER banc;
SQL

# Le serveur, binaire release, migrations jouées au démarrage (DF_MIGRER=1).
DF_DB_PASSWORD="$CHARGE_MDP_BASE" /cible/release/server &
SRV=$!
trap 'kill "$SRV" "$PG" 2>/dev/null || true' TERM INT
wait -n "$SRV" "$PG"
echo "[machine] un processus s'est arrêté (code $?)" >&2
exit 1
