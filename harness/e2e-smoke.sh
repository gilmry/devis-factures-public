#!/usr/bin/env bash
# Gate `e2e` (smoke HTTP) — parcours de référence, sans navigateur.
#
# Sans variable : serveur actix réel + PostgreSQL du harnais (base vide, migrations jouées par le
#   serveur à son démarrage), login sans privilège.
# Avec DF_E2E_BASE_URL=https://… : le même parcours contre une adresse déjà en service (un déploiement
#   réel, ou la répétition locale). Ni Docker, ni remise à zéro : le smoke n'écrit rien (aucun compte,
#   aucune donnée : E67), il lit la santé, les pages publiques, les en-têtes et le refus d'une route
#   protégée.
# DF_E2E_PROFIL=public : parcours ALLÉGÉ et ESPACÉ, à utiliser contre un hébergeur réel. Le frontal d'un
#   hébergement mutualisé prend une rafale de refus (404, chemins sensibles) pour une attaque et peut
#   bloquer l'adresse du poste, pour tous les sites du compte. Ce profil garde le parcours, quatre
#   fichiers non servis et les en-têtes ; il laisse les chemins détournés à la répétition locale
#   (gate `deploiement`). DF_E2E_PAUSE=<secondes> entre deux requêtes (1 par défaut dans ce profil).
#   Un seul passage par déploiement : ne jamais l'enchaîner.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [ -n "${DF_E2E_BASE_URL:-}" ]; then
  BASE="${DF_E2E_BASE_URL%/}"
  cible="$BASE"
else
  source "$ROOT/harness/ensure-images.sh"; ensure_rust_image; ensure_postgres
  BASE="http://127.0.0.1:8080"
  cible="local"

  # Compile le serveur (cache) puis le lance sur le binaire compilé.
  docker run --rm -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local cargo build --quiet --bin server --bin jeu-essai
  reset_schema

  cid=$(docker run -d --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" \
    "${DB_ENV[@]}" \
    -e DF_HTTP_HOST=127.0.0.1 -e DF_HTTP_PORT=8080 -e DF_MIGRER=1 -e DF_COOKIE_SECURE=0 -e DF_ADRESSE_PUBLIQUE=http://127.0.0.1:8080 \
    devis-factures-rust:local ./target/debug/server)
  trap 'docker stop "$cid" >/dev/null 2>&1 || true' EXIT
fi

PROFIL="${DF_E2E_PROFIL:-complet}"
case "$PROFIL" in
  complet) PAUSE="${DF_E2E_PAUSE:-0}" ;;
  public) PAUSE="${DF_E2E_PAUSE:-1}"; cible="$cible, profil public" ;;
  *) echo "DF_E2E_PROFIL : « complet » ou « public », reçu « $PROFIL »" >&2; exit 2 ;;
esac
requete() { [ "$PAUSE" = 0 ] || sleep "$PAUSE"; curl -s --max-time 20 "$@"; }
C=(requete)
for i in $(seq 1 40); do curl -s --max-time 20 -f "$BASE/api/v1/sante" >/dev/null 2>&1 && break; sleep 0.5; [ "$PROFIL" = complet ] || sleep 4; done

fail=0
code() { "${C[@]}" -o /dev/null -w '%{http_code}' "$@"; }
assert() { if [ "$2" = "$3" ]; then echo "  ✓ $1 ($3)"; else echo "  ✗ $1 : attendu $2, obtenu $3"; fail=1; fi; }
# --- S0.5 : santé sur la vraie base (programme et base répondent, ni version ni configuration) ;
# une erreur porte l'enveloppe unique {code, message}.
sante=$("${C[@]}" -w '\n%{http_code}' "$BASE/api/v1/sante")
assert "GET /api/v1/sante → 200" 200 "$(printf '%s' "$sante" | tail -n1)"
if printf '%s' "$sante" | head -n1 | grep -q '"statut":"ok"' && printf '%s' "$sante" | head -n1 | grep -q '"base":true' \
   && ! printf '%s' "$sante" | grep -qiE 'version|postgres|DF_'; then
  echo "  ✓ santé : statut ok, base jointe, ni version ni configuration"
else echo "  ✗ santé : corps inattendu"; fail=1; fi
# E67 : une route protégée, sans session, refuse (401) dans l'enveloppe unique ; rien n'est écrit.
refus=$("${C[@]}" -w '\n%{http_code}' "$BASE/api/v1/session")
assert "GET /api/v1/session sans session → 401" 401 "$(printf '%s' "$refus" | tail -n1)"
if printf '%s' "$refus" | head -n1 | grep -q '"code":"non_authentifie"' && printf '%s' "$refus" | head -n1 | grep -q '"message":"'; then
  echo "  ✓ erreur dans l'enveloppe unique (code stable, message)"
else echo "  ✗ erreur hors de l'enveloppe : $refus"; fail=1; fi
# E67 : la racine renvoie à l'accueil de l'application (lui-même gardé : sans session, la connexion).
racine=$("${C[@]}" -o /dev/null -w '%{http_code} %{redirect_url}' "$BASE/")
assert "GET / → renvoi vers /app/" "302 $BASE/app/" "$racine"
# Les pages publiques de l'identité sont servies (aucune ne demande de session pour s'afficher).
for page in /app/connexion/ /app/inscription/; do
  assert "GET $page → 200" 200 "$(code "$BASE$page")"
done

# --- S0.7 : la page du gabarit est servie par le programme (même origine), avec sa politique de
# sécurité du contenu ; une page inconnue reçoit la page « introuvable », en français, en 404.
gabarit=$("${C[@]}" -w '\n%{http_code}' "$BASE/app/")
assert "GET /app/ → 200" 200 "$(printf '%s' "$gabarit" | tail -n1)"
if printf '%s' "$gabarit" | grep -q 'http-equiv="content-security-policy" content="default-src '"'"'self'"'" \
   && ! printf '%s' "$gabarit" | grep -qE '(src|href)="https?://'; then
  echo "  ✓ /app/ porte sa CSP (default-src 'self') et ne charge rien d'un autre site"
else echo "  ✗ /app/ : CSP absente ou ressource d'un autre site"; fail=1; fi
inconnue=$("${C[@]}" -w '\n%{http_code}' "$BASE/app/page-inconnue")
assert "page inconnue → 404" 404 "$(printf '%s' "$inconnue" | tail -n1)"
if printf '%s' "$inconnue" | grep -q 'Page introuvable'; then echo "  ✓ page inconnue : « Page introuvable », en français"
else echo "  ✗ page inconnue : pas la page « introuvable »"; fail=1; fi

# --- S0.9 : garde au démarrage, jouée sur le binaire lui-même (local seulement) : un login
# superutilisateur, ou un mode d'isolation inconnu, fait refuser le démarrage (code 78), nommé.
if [ -z "${DF_E2E_BASE_URL:-}" ]; then
  ADMIN=harnais
  garde() { docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" -e DF_HTTP_PORT=8099 "$@" \
    devis-factures-rust:local timeout 20 ./target/debug/server 2>&1; }
  sortie="$(garde -e DF_DB_USER="$ADMIN" -e DF_DB_PASSWORD="$ADMIN")" && c=0 || c=$?
  assert "login superutilisateur : refus de démarrer" 78 "$c"
  printf '%s' "$sortie" | grep -q 'superutilisateur' && echo "  ✓ … et le refus nomme la cause" || { echo "  ✗ refus sans cause : $sortie"; fail=1; }
  sortie="$(garde -e DF_ISOLATION=aucune)" && c=0 || c=$?
  assert "mode d'isolation inconnu : refus de démarrer" 78 "$c"
  # E68 : une durée ou un plafond de l'identité illisible fait refuser le démarrage, la variable nommée.
  sortie="$(garde -e DF_SESSION_DUREE_S=trente-jours)" && c=0 || c=$?
  assert "DF_SESSION_DUREE_S illisible : refus de démarrer" 78 "$c"
  printf '%s' "$sortie" | grep -q 'DF_SESSION_DUREE_S illisible' && ! printf '%s' "$sortie" | grep -q 'trente-jours' \
    && echo "  ✓ … le refus nomme la variable, sans recopier la valeur" || { echo "  ✗ refus sans la variable : $sortie"; fail=1; }
  sortie="$(garde -e DF_VERROU_INITIAL_S=7200 -e DF_VERROU_MAX_S=3600)" && c=0 || c=$?
  assert "premier verrou plus long que le dernier : refus de démarrer" 78 "$c"
fi

# --- Module de mesure du kit retiré du programme livré (E76) : même avec l'ancienne variable posée,
# ses routes ne répondent que comme une adresse inconnue (local seulement : un second serveur).
if [ -z "${DF_E2E_BASE_URL:-}" ]; then
  m=$(docker run -d --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" \
    -e DF_HTTP_HOST=127.0.0.1 -e DF_HTTP_PORT=8098 -e DF_COOKIE_SECURE=0 -e DF_CHIFFREMENT=clair \
    devis-factures-rust:local ./target/debug/server)
  for i in $(seq 1 40); do curl -s --max-time 5 -f "http://127.0.0.1:8098/api/v1/sante" >/dev/null 2>&1 && break; sleep 0.5; done
  appel() { curl -s -w '|%{http_code}' -X "$1" -H 'content-type: application/json' $([ "$1" = POST ] && echo "-d {}") "http://127.0.0.1:8098$2"; }
  for route in "POST /api/personnes" "GET /api/personnes/00000000-0000-4000-8000-000000000000" "GET /api/mesure/compteurs"; do
    rep="$(appel "${route%% *}" "${route#* }")"; inconnu="$(appel "${route%% *}" /api/adresse-inconnue)"
    if [ "$rep" = "$inconnu" ]; then echo "  ✓ @security $route : comme une adresse inconnue (${rep##*|}), même avec DF_CHIFFREMENT"
    else echo "  ✗ $route : ${rep##*|}, attendu ${inconnu##*|} comme une adresse inconnue"; fail=1; fi
  done
  docker stop "$m" >/dev/null 2>&1 || true
fi

# --- S0.13 : le parcours de référence du socle, dans Chromium à 360 px (banc des parcours). Local
# seulement : il lui faut le jeu d'essai et la base d'essai.
if [ -z "${DF_E2E_BASE_URL:-}" ]; then
  if bash "$ROOT/harness/parcours.sh" e2e; then echo "  ✓ parcours du banc (Chromium, 360 px)"; else echo "  ✗ parcours du banc"; fail=1; fi
fi

# --- Seuls public/ et l'API sont servis : ni sources, ni migrations, ni configuration, ni fichier caché.
chemins="/.env /.git/config /Cargo.toml /http/src/main.rs /domaine/Cargo.toml /database/migrations/pending/0001_create_taches.up.sql
  /lancer.sh /server /%2e%2e/Cargo.toml /..%2f.env"
[ "$PROFIL" = complet ] || chemins="/.env /Cargo.toml /database/migrations/pending/0001_create_taches.up.sql /lancer.sh"
for chemin in $chemins; do
  rep=$("${C[@]}" --path-as-is -w '\n%{http_code}' "$BASE$chemin")
  c=$(printf '%s' "$rep" | tail -n1)
  case "$c" in 400|403|404) ok=1 ;; *) ok=0 ;; esac
  if printf '%s' "$rep" | grep -qE 'DF_DATABASE_URL|CREATE TABLE|\[package\]|actix_web'; then ok=0; fi
  if [ "$ok" = 1 ]; then echo "  ✓ $chemin n'est pas servi ($c)"; else echo "  ✗ $chemin : réponse $c, ou contenu de fichier renvoyé"; fail=1; fi
done

# --- En-têtes de sécurité émis par l'application : sur le renvoi de la racine, une page et un refus de l'API.
for url in "$BASE/" "$BASE/app/" "$BASE/api/v1/session"; do
  h=$("${C[@]}" -o /dev/null -D - "$url" | tr -d '\r' | tr 'A-Z' 'a-z')
  for attendu in 'strict-transport-security: max-age=' 'x-content-type-options: nosniff' 'x-frame-options: deny' 'referrer-policy: '; do
    if printf '%s' "$h" | grep -q "^$attendu"; then echo "  ✓ ${url#"$BASE"} porte « ${attendu%%:*} »"; else echo "  ✗ ${url#"$BASE"} : en-tête « ${attendu%%:*} » absent"; fail=1; fi
  done
done

# --- 1.2 : rien de ce qui dépend d'une session n'est gardé par le navigateur (API et pages de /app/).
for url in "$BASE/api/v1/sante" "$BASE/app/"; do
  h=$("${C[@]}" -o /dev/null -D - "$url" | tr -d '\r' | tr 'A-Z' 'a-z')
  if printf '%s' "$h" | grep -q '^cache-control: no-store'; then echo "  ✓ ${url#"$BASE"} : cache-control no-store"; else echo "  ✗ ${url#"$BASE"} : cache-control no-store absent"; fail=1; fi
done

echo ""
if [ "$fail" = 0 ]; then echo "e2e (smoke HTTP, $cible): 🟢"; else echo "e2e ($cible): 🔴"; fi
exit "$fail"
