#!/usr/bin/env bash
# Lance UN gate lourd (cargo, Chromium, ci.sh) selon les règles du poste partagé (AGENTS.md) :
#   - un seul gate lourd à la fois, tous projets du poste confondus : verrou de fichier
#     ~/.cache/devis-factures/gate-lourd.lock, et attente tant qu'un conteneur de compilation
#     d'un autre projet tourne (Carnet compris) ;
#   - bridage : nice -n 19 sur ce qui tourne hors conteneur, DF_CARGO_JOBS=4 transmis aux
#     conteneurs (CARGO_BUILD_JOBS), en plus du .cargo/config.toml local ([build] jobs = 4).
# Usage : bash harness/gate-lourd.sh bash harness/ci.sh
# Code de sortie : celui du gate.
set -uo pipefail
[ "$#" -gt 0 ] || { echo "usage : bash harness/gate-lourd.sh <commande du gate…>" >&2; exit 2; }
VERROU="${DF_VERROU:-$HOME/.cache/devis-factures/gate-lourd.lock}"
mkdir -p "$(dirname "$VERROU")"

# Une compilation d'un autre projet : un conteneur de build (image Rust ou de construction), ou un
# cargo/rustc lancé directement sur le poste (Carnet joue ses gates hors conteneur). Les processus
# des conteneurs du projet ne comptent pas ; un gate du projet déjà en cours est tenu par le verrou.
compilation_ailleurs() {
  docker ps --format '{{.Names}} {{.Image}} {{.Command}}' 2>/dev/null \
    | grep -v 'devis-factures' | grep -iE 'cargo|rustc|carnet-dev|carnet-constructeur' || true
  local pid
  for pid in $(pgrep -x 'cargo|rustc' 2>/dev/null); do
    grep -q 'devis.factures\|/app/' "/proc/$pid/cgroup" "/proc/$pid/environ" 2>/dev/null && continue
    [ -r "/proc/$pid/cwd" ] && readlink "/proc/$pid/cwd" | grep -q 'devis-factures' && continue
    echo "processus $pid ($(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null | cut -c1-80))"
  done
}
for _ in $(seq 1 120); do
  autre="$(compilation_ailleurs)"
  [ -z "$autre" ] && break
  echo "[gate-lourd] une compilation d'un autre projet tourne, attente : $(echo "$autre" | head -1)" >&2
  sleep 30
done
echo "[gate-lourd] charge : $(uptime | sed 's/.*load average: //')" >&2

export DF_CARGO_JOBS="${DF_CARGO_JOBS:-4}"
exec flock "$VERROU" nice -n 19 "$@"
