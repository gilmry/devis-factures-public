#!/usr/bin/env bash
# Construit l'image Rust (base publique) et lance PostgreSQL si absents. Sourcé par les gates.
# Volumes de cache cargo → compilations rapides après la première.
_racine() { cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd; }

# Port hôte de PostgreSQL, propre au projet (15432 et 15442 sont pris par d'autres projets du poste) ;
# à déplacer si besoin (DF_PG_PORT=25462).
DF_PG_PORT="${DF_PG_PORT:-15462}"

# Un dossier de compilation PAR ARBRE DE TRAVAIL : deux arbres (dépôt principal, arbre de story,
# clone) montés tous deux en /app sur le même dossier feraient juger « à jour », sur la foi des
# dates de fichiers, les binaires de l'autre arbre. Le dépôt principal garde devis_factures_target ;
# tout autre arbre a le sien, suffixé de l'empreinte de son chemin. Le cache des paquets est partagé.
# Empreinte de l'arbre : vide pour le dépôt principal, 12 caractères hexadécimaux du SHA-256 de son
# chemin pour tout autre arbre (arbre de travail `git worktree`, clone). Elle suffixe le volume de
# compilation (E25) et la base du harnais avec son login (E33).
_empreinte_arbre() {
  local racine commun
  racine="$(_racine)"
  commun="$(git -C "$racine" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
  if [ "$commun" = "$racine/.git" ] && [ "$(git -C "$racine" rev-parse --path-format=absolute --git-dir 2>/dev/null)" = "$commun" ] \
     && [ "$racine" = "${DF_DEPOT_PRINCIPAL:-$HOME/devis-factures}" ]; then
    echo ""
  else
    printf '%s' "$racine" | sha256sum | cut -c1-12
  fi
}
DF_EMPREINTE_ARBRE="$(_empreinte_arbre)"
_volume_target() { echo "devis_factures_target${DF_EMPREINTE_ARBRE:+_$DF_EMPREINTE_ARBRE}"; }
DF_TARGET_VOLUME="${DF_TARGET_VOLUME:-$(_volume_target)}"
CARGO_VOLS=(-v devis_factures_cargo:/usr/local/cargo/registry -v "$DF_TARGET_VOLUME":/app/target)
# Compilation incrémentale coupée dans les gates : ses sessions s'empilent dans le volume de
# compilation (des dizaines de Go en quelques jours) pour un gain faible sur une passe de gates.
# La rétablir le temps d'une mise au point : CARGO_INCREMENTAL=1 bash harness/<gate>.sh
CARGO_VOLS+=(-e "CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}")
# Informations de débogage coupées dans les gates : elles font l'essentiel du volume de compilation
# (48 Go de target/debug/deps après une seule passe de ci.sh, mesuré le 2026-11-23). Un test qui
# échoue donne toujours son fichier et sa ligne ; seule la pile détaillée se perd.
# Les rétablir le temps d'une mise au point : DF_CARGO_DEBUG=1 bash harness/<gate>.sh
CARGO_VOLS+=(-e "CARGO_PROFILE_DEV_DEBUG=${DF_CARGO_DEBUG:-0}" -e "CARGO_PROFILE_TEST_DEBUG=${DF_CARGO_DEBUG:-0}")
# Plafonds facultatifs pour une machine à court de mémoire (rien par défaut) :
# DF_CARGO_JOBS=1 DF_DOCKER_MEM=6g bash harness/ci.sh
[ -n "${DF_CARGO_JOBS:-}" ] && CARGO_VOLS+=(-e "CARGO_BUILD_JOBS=$DF_CARGO_JOBS")
[ -n "${DF_DOCKER_MEM:-}" ] && CARGO_VOLS+=(--memory "$DF_DOCKER_MEM")

ensure_rust_image() {
  local root; root="$(_racine)"
  docker image inspect devis-factures-rust:local >/dev/null 2>&1 && return 0
  echo "[harnais] build devis-factures-rust:local (rust:1.97.0-slim-bookworm)…" >&2
  docker build -q -t devis-factures-rust:local -f "$root/docker/rust.Dockerfile" "$root/docker" >/dev/null
}

# Ports publiés sur 127.0.0.1 seulement : mot de passe et jeton de dev ne sortent pas de la machine.
ensure_postgres() {
  # Conteneur présent mais arrêté (poste redémarré) : on le relance, on ne le recrée pas (le nom est
  # pris, et son dossier de données porte l'autorité TLS du harnais).
  if docker ps -a --filter name=devis-factures-postgres --format '{{.Names}}' | grep -qx devis-factures-postgres; then
    docker ps --filter name=devis-factures-postgres --format '{{.Names}}' | grep -qx devis-factures-postgres \
      || docker start devis-factures-postgres >/dev/null
  else
    docker run -d --name devis-factures-postgres -e POSTGRES_DB=harnais -e POSTGRES_USER=harnais \
      -e POSTGRES_PASSWORD=harnais -p "127.0.0.1:$DF_PG_PORT:5432" postgres:16 >/dev/null
  fi
  local i
  for i in $(seq 1 60); do
    docker exec devis-factures-postgres pg_isready -U harnais -d harnais >/dev/null 2>&1 && { ensure_tls_postgres; return; }
    sleep 1
  done
  echo "[harnais] PostgreSQL n'a pas démarré à temps" >&2; return 1
}

# Liaison chiffrée (S0.3) : le PostgreSQL du harnais accepte TLS, avec un certificat signé par une
# autorité propre au harnais (tirée une fois, dans le dossier de données du conteneur). Le
# certificat de cette autorité est recopié hors du dépôt, dans DF_TLS_DIR, pour les gates qui
# vérifient le certificat (`DF_DB_TLS=verifie`, `DF_DB_CA`). Idempotent.
DF_TLS_DIR="${DF_TLS_DIR:-$HOME/.cache/devis-factures/tls}"
ensure_tls_postgres() {
  local i
  mkdir -p "$DF_TLS_DIR"
  if [ "$(docker exec devis-factures-postgres psql -U harnais -d harnais -tAc 'SHOW ssl')" != on ]; then
    docker exec -u postgres devis-factures-postgres sh -c '
      set -e; cd "$PGDATA"; umask 077
      openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=autorite du harnais devis-factures" \
        -keyout autorite.key -out autorite.crt 2>/dev/null
      openssl req -newkey rsa:2048 -nodes -subj "/CN=127.0.0.1" -keyout server.key -out server.csr 2>/dev/null
      printf "subjectAltName=IP:127.0.0.1,IP:::1,DNS:localhost\n" > server.ext
      openssl x509 -req -in server.csr -CA autorite.crt -CAkey autorite.key -CAcreateserial -days 3650 \
        -extfile server.ext -out server.crt 2>/dev/null
      rm -f server.csr server.ext' || { echo "[harnais] certificats TLS de PostgreSQL : échec" >&2; return 1; }
    _psql_admin -c "ALTER SYSTEM SET ssl = on" && _psql_admin -c "SELECT pg_reload_conf()"
    for i in $(seq 1 20); do
      [ "$(docker exec devis-factures-postgres psql -U harnais -d harnais -tAc 'SHOW ssl')" = on ] && break; sleep 0.5
    done
  fi
  docker exec devis-factures-postgres sh -c 'cat "$PGDATA/autorite.crt"' > "$DF_TLS_DIR/autorite.crt"
  [ "$(docker exec devis-factures-postgres psql -U harnais -d harnais -tAc 'SHOW ssl')" = on ] \
    || { echo "[harnais] PostgreSQL n'accepte pas TLS" >&2; return 1; }
}

# Login applicatif SANS PRIVILÈGE, celui d'un PostgreSQL géré par un hébergeur : propriétaire de sa
# base, ni superutilisateur, ni BYPASSRLS, ni créateur de rôles ou de bases. Tous les gates s'y
# connectent ; le superutilisateur `harnais` de l'image ne sert qu'à poser ce login et sa base.
# Le conteneur est propre au projet : aucun autre projet du poste n'y a de rôle ni de base.
# Une base et un login PAR ARBRE DE TRAVAIL (E33, ferme V2-E31) : le dépôt principal garde
# devis_factures_app ; tout autre arbre a les siens, suffixés de l'empreinte de son chemin, pour
# qu'un arbre ne trouve jamais dans la base les migrations d'un autre. Le rôle du propriétaire
# (NOLOGIN, sans privilège, S0.9) reste commun : ses droits sont posés base par base.
DF_DB="${DF_DB:-devis_factures_app${DF_EMPREINTE_ARBRE:+_$DF_EMPREINTE_ARBRE}}"
DB_ENV=(-e DF_DB_HOST=127.0.0.1 -e DF_DB_PORT="$DF_PG_PORT" -e DF_DB_NAME="$DF_DB" -e DF_DB_USER="$DF_DB" -e DF_DB_PASSWORD="$DF_DB")
_psql_admin() { docker exec -i devis-factures-postgres psql -U harnais -d harnais -q -v ON_ERROR_STOP=1 "$@" >/dev/null; }

# Le login et sa base, créés s'ils manquent (idempotent).
ensure_app_db() {
  _psql_admin <<SQL
DO \$\$ BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = '$DF_DB') THEN
    CREATE ROLE $DF_DB LOGIN PASSWORD '$DF_DB' NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS;
  END IF;
END \$\$;
SELECT 'CREATE DATABASE $DF_DB OWNER $DF_DB' WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = '$DF_DB')\gexec
SQL
}

# S0.9 : rôle du propriétaire, pour le mode d'isolation « par rôle » (DF_ISOLATION=role). Posé par
# l'administrateur de la base (le login applicatif ne peut pas créer de rôle) : sans privilège,
# jamais propriétaire des tables ; le login applicatif peut le prendre (SET ROLE). Idempotent.
ensure_role_proprietaire() {
  ensure_app_db
  _psql_admin <<SQL
DO \$\$ BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    CREATE ROLE devis_factures_proprietaire NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE;
  END IF;
END \$\$;
SET client_min_messages = warning;
GRANT devis_factures_proprietaire TO $DF_DB;
SQL
}

# Base VIDE appartenant au login applicatif. Le schéma y est posé par l'outil de migration
# (`DF_MIGRER=1` au démarrage du serveur, ou `migrate up`), jamais par un psql du harnais.
reset_schema() {
  ensure_app_db
  _psql_admin <<SQL
DROP DATABASE IF EXISTS $DF_DB WITH (FORCE);
CREATE DATABASE $DF_DB OWNER $DF_DB;
SQL
}

ensure_visual_image() {
  local root; root="$(_racine)"
  docker image inspect devis-factures-visual:local >/dev/null 2>&1 && return 0
  echo "[harnais] build devis-factures-visual:local (node:22-bookworm + Chromium)…" >&2
  docker build -q -t devis-factures-visual:local "$root/harness/visual" >/dev/null
}

# Modules du harnais visuel, installés DANS le conteneur (rien sur le poste), au nom de
# l'utilisateur du poste pour que les fichiers restent les siens ; versions du verrou (npm ci).
ensure_visual_modules() {
  local root; root="$(_racine)"
  [ -d "$root/harness/visual/node_modules/playwright" ] && return 0
  echo "[harnais] npm ci (harness/visual), dans le conteneur…" >&2
  docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -e PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 \
    -v "$root":/app -w /app/harness/visual devis-factures-visual:local \
    npm ci --no-audit --no-fund >/dev/null
}

# Image du gate `plancher` (S0.2) : rust + cargo-cyclonedx + cargo-audit, figés par empreinte.
ensure_plancher_image() {
  # Reconstruite quand son Dockerfile change (empreinte posée en étiquette) : un outil ajouté au
  # plancher (clippy, E77) entre sans geste à la main.
  local root empreinte; root="$(_racine)"
  empreinte="$(sha256sum "$root/docker/plancher.Dockerfile" | cut -c1-16)"
  [ "$(docker image inspect -f '{{index .Config.Labels "df.empreinte"}}' devis-factures-plancher:local 2>/dev/null)" = "$empreinte" ] && return 0
  echo "[harnais] build devis-factures-plancher:local (rust + cargo-cyclonedx + cargo-audit + clippy)…" >&2
  docker build -q --label "df.empreinte=$empreinte" -t devis-factures-plancher:local -f "$root/docker/plancher.Dockerfile" "$root/docker" >/dev/null
}

# Outils npm du plancher (cyclonedx-npm), installés dans le conteneur, au nom de l'utilisateur.
ensure_plancher_modules() {
  local root; root="$(_racine)"
  [ -x "$root/harness/plancher/node_modules/.bin/cyclonedx-npm" ] && return 0
  echo "[harnais] npm ci (harness/plancher), dans le conteneur…" >&2
  docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$root":/app -w /app/harness/plancher devis-factures-visual:local \
    npm ci --no-audit --no-fund >/dev/null
}
