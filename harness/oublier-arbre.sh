#!/usr/bin/env bash
# Oublie ce que le harnais a posé sur le poste pour UN arbre de travail ou un clone, avant de le
# supprimer : son volume de compilation (E25), sa base et son login dans le PostgreSQL du harnais
# (E33). Refuse sur le dépôt principal (rien à oublier, tout y est partagé). Idempotent.
# Usage : bash harness/oublier-arbre.sh   (depuis l'arbre à oublier)
# Code de sortie : 0 fait (ou rien à faire), 2 refusé (dépôt principal).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
unset DF_DB DF_TARGET_VOLUME
source "$ROOT/harness/ensure-images.sh"
if [ -z "$DF_EMPREINTE_ARBRE" ]; then
  echo "oublier-arbre : dépôt principal, rien n'est oublié" >&2; exit 2
fi
if docker ps --filter name=devis-factures-postgres --format '{{.Names}}' | grep -qx devis-factures-postgres; then
  _psql_admin <<SQL
SET client_min_messages = warning;
DROP DATABASE IF EXISTS $DF_DB WITH (FORCE);
DROP ROLE IF EXISTS $DF_DB;
SQL
fi
docker volume inspect "$DF_TARGET_VOLUME" >/dev/null 2>&1 && docker volume rm "$DF_TARGET_VOLUME" >/dev/null
echo "oublier-arbre : base et login $DF_DB, volume $DF_TARGET_VOLUME : supprimés"
