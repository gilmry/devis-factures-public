#!/usr/bin/env bash
# Parcours ajoutés au banc (S0.13) après celui de FC-1, sous le même angle : FC-5, « accès perdu »
# (story 1.3), puis les clients (stories 3.1 à 3.3 : deux comptes neufs du jeu d'essai, C et D), puis
# FC-4, le cloisonnement (story 1.4 : deux autres comptes neufs, E et F). Appelé par parcours.sh, contre le même serveur
# et le même jeu d'essai : usage : DF_PARCOURS_ADRESSE_B=… DF_PARCOURS_MDP=… bash harness/parcours-suite.sh e2e|visuel|film
# Le lien « nouveau mot de passe » de B naît PENDANT le parcours : un guetteur, sur le poste, le lit
# dans la base d'essai (accès réservé au harnais, comme celui de parcours.sh) et le dépose dans
# harness/parcours/sortie/, où le parcours l'attend.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:?usage : parcours-suite.sh e2e|visuel|film}"
BASE="${DF_PARCOURS_BASE_URL:-http://127.0.0.1:8080}"
B="${DF_PARCOURS_ADRESSE_B:?adresse B du jeu de test}"
MDP="${DF_PARCOURS_MDP:?mot de passe du jeu de test}"
source "$ROOT/harness/ensure-images.sh"
case "$B" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
SORTIE="$ROOT/harness/parcours/sortie"; mkdir -p "$SORTIE"; rm -f "$SORTIE/lien-nouveau-mot-de-passe.txt"
(
  for _ in $(seq 1 240); do
    c="$(docker exec devis-factures-postgres psql -U harnais -d "$DF_DB" -tAc \
      "SELECT corps FROM courriel_sortant WHERE destinataire = '$B' AND sorte = 'nouveau_mot_de_passe' ORDER BY depose_le DESC LIMIT 1" 2>/dev/null || true)"
    l="$(printf '%s' "$c" | sed -n 's/.*#\([0-9a-f]\{64\}\).*/\1/p' | head -1)"
    if [ -n "$l" ]; then printf '%s' "$l" > "$SORTIE/lien-nouveau-mot-de-passe.tmp" && mv "$SORTIE/lien-nouveau-mot-de-passe.tmp" "$SORTIE/lien-nouveau-mot-de-passe.txt"; exit 0; fi
    sleep 0.5
  done
) &
GUETTEUR=$!
trap 'kill "$GUETTEUR" 2>/dev/null || true' EXIT
GOLDENS=(); [ -n "${DF_PARCOURS_GOLDENS:-}" ] && GOLDENS=(-v "$DF_PARCOURS_GOLDENS":/goldens -e DF_PARCOURS_GOLDENS=/goldens)
jouer() {
  docker run --rm --network host --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$ROOT":/app -w /app/harness/parcours "${GOLDENS[@]}" \
    -e DF_PARCOURS_MODE="$MODE" -e DF_PARCOURS_BASE_URL="$BASE" -e DF_VISUAL_MODE="${DF_VISUAL_MODE:-compare}" \
    -e DF_PARCOURS_ADRESSE_B="$B" -e DF_PARCOURS_MDP="$MDP" \
    -e DF_PARCOURS_ADRESSE_C="${DF_PARCOURS_ADRESSE_C:-}" -e DF_PARCOURS_ADRESSE_D="${DF_PARCOURS_ADRESSE_D:-}" \
    -e DF_PARCOURS_ADRESSE_E="${DF_PARCOURS_ADRESSE_E:-}" -e DF_PARCOURS_ADRESSE_F="${DF_PARCOURS_ADRESSE_F:-}" \
    devis-factures-visual:local node "$1"
}
fail=0
jouer fc5.mjs || fail=1
# Les clients (3.1 à 3.3) : deux comptes neufs du jeu d'essai, C et D (D tente une fiche de C).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
C="${comptes% *}"; D="${comptes#* }"
case "$C" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$C" DF_PARCOURS_ADRESSE_D="$D" jouer clients.mjs || fail=1
# FC-4 (1.4) : deux comptes neufs de plus, E et F (F tente les fiches de E).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
E="${comptes% *}"; F="${comptes#* }"
case "$E" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_E="$E" DF_PARCOURS_ADRESSE_F="$F" jouer fc4.mjs || fail=1
# Les brouillons de devis (4.1) : deux comptes neufs de plus, passés en C et D (le second tente les
# brouillons du premier).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
G="${comptes% *}"; H="${comptes#* }"
case "$G" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$G" DF_PARCOURS_ADRESSE_D="$H" jouer devis.mjs || fail=1
# Pays, régime et déclarations (2.2) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
I="${comptes% *}"; J="${comptes#* }"
case "$I" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$I" DF_PARCOURS_ADRESSE_D="$J" jouer reglage.mjs || fail=1
# Chercher un client (3.5) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
K="${comptes% *}"; M="${comptes#* }"
case "$K" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$K" DF_PARCOURS_ADRESSE_D="$M" jouer recherche.mjs || fail=1
# Deux appareils, je choisis ma version (S1) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
N="${comptes% *}"; O="${comptes#* }"
case "$N" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$N" DF_PARCOURS_ADRESSE_D="$O" jouer versions.mjs || fail=1
# Créer un client depuis le brouillon (3.6) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
P="${comptes% *}"; Q="${comptes#* }"
case "$P" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$P" DF_PARCOURS_ADRESSE_D="$Q" jouer panneau.mjs || fail=1
# Mes identifiants (2.4) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
R="${comptes% *}"; S="${comptes#* }"
case "$R" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$R" DF_PARCOURS_ADRESSE_D="$S" jouer identifiants.mjs || fail=1
# Identifiants et qualités d'un client (3.4) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
T="${comptes% *}"; U="${comptes#* }"
case "$T" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$T" DF_PARCOURS_ADRESSE_D="$U" jouer identifiants-client.mjs || fail=1
# Chiffrer un devis (4.4 et suivantes) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
V="${comptes% *}"; W="${comptes#* }"
case "$V" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$V" DF_PARCOURS_ADRESSE_D="$W" jouer chiffrer.mjs || fail=1
# Ouvrir le service sans réseau (S6) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
X="${comptes% *}"; Y="${comptes#* }"
case "$X" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$X" DF_PARCOURS_ADRESSE_D="$Y" jouer hors-reseau.mjs || fail=1
# La forme de mes numéros (2.3) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
Z="${comptes% *}"; AA="${comptes#* }"
case "$Z" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$Z" DF_PARCOURS_ADRESSE_D="$AA" jouer numerotation.mjs || fail=1
# Envoyer un devis (4.7, voie A de S6) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
EA="${comptes% *}"; EB="${comptes#* }"
case "$EA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$EA" DF_PARCOURS_ADRESSE_D="$EB" jouer envoyer.mjs || fail=1
# Prestations habituelles (4.13) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
PA="${comptes% *}"; PB="${comptes#* }"
case "$PA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$PA" DF_PARCOURS_ADRESSE_D="$PB" jouer prestations.mjs || fail=1
# Retirer un client (3.7, voie A de S7) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
RA="${comptes% *}"; RB="${comptes#* }"
case "$RA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$RA" DF_PARCOURS_ADRESSE_D="$RB" jouer retirer.mjs || fail=1
# Suivre mes documents émis (7.2, voie A de S7) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
SA="${comptes% *}"; SB="${comptes#* }"
case "$SA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$SA" DF_PARCOURS_ADRESSE_D="$SB" jouer suivi.mjs || fail=1
# Le lien d'un devis remis au client (5.5, voie B de S7) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
LA="${comptes% *}"; LB="${comptes#* }"
case "$LA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
# 5.6 : le code part dans la file à l'adresse du client des devis ; un guetteur le lit à chaque
# nouveau message et le dépose dans sortie/code-reponse.txt, où le parcours l'attend.
CLIENT_LIEN="client-$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')@parcours.invalid"
rm -f "$SORTIE/code-reponse.txt"
(
  dernier=""
  for _ in $(seq 1 1200); do
    l="$(docker exec devis-factures-postgres psql -U harnais -d "$DF_DB" -tA -F ' ' -c \
      "SELECT id, corps FROM courriel_sortant WHERE destinataire = '$CLIENT_LIEN' AND sorte = 'code_reponse' ORDER BY depose_le DESC, id DESC LIMIT 1" 2>/dev/null | tr '\n' ' ' || true)"
    id="${l%% *}"
    # Le code seul sur sa ligne, lu dans le corps (jamais dans l'identifiant) ; rien encore : on attend.
    c="$(printf '%s' "${l#* }" | grep -o '\b[0-9]\{6\}\b' | head -1 || true)"
    if [ -n "$id" ] && [ "$id" != "$dernier" ] && [ -n "$c" ]; then
      printf '%s' "$c" > "$SORTIE/code-reponse.tmp" && mv "$SORTIE/code-reponse.tmp" "$SORTIE/code-reponse.txt"; dernier="$id"
    fi
    sleep 0.5
  done
) &
GUETTEUR_CODE=$!
trap 'kill "$GUETTEUR" "$GUETTEUR_CODE" 2>/dev/null || true' EXIT
DF_PARCOURS_ADRESSE_C="$LA" DF_PARCOURS_ADRESSE_D="$LB" DF_PARCOURS_ADRESSE_E="$CLIENT_LIEN" jouer lien.mjs || fail=1
kill "$GUETTEUR_CODE" 2>/dev/null || true
# Refaire un devis à partir d'un ancien (4.12, voie B de S7) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
FA="${comptes% *}"; FB="${comptes#* }"
case "$FA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$FA" DF_PARCOURS_ADRESSE_D="$FB" jouer refaire.mjs || fail=1
# Le document d'un devis envoyé (5.1 à 5.4, voie B de S8) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
DCA="${comptes% *}"; DCB="${comptes#* }"
case "$DCA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$DCA" DF_PARCOURS_ADRESSE_D="$DCB" jouer documents.mjs || fail=1
# Le service et votre pays (6.10, voie A de S8) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
DA="${comptes% *}"; DB_="${comptes#* }"
case "$DA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$DA" DF_PARCOURS_ADRESSE_D="$DB_" jouer dispositif.mjs || fail=1
# Les factures (6.2, 6.1, 6.3, voie A de S8) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
FCA="${comptes% *}"; FCB="${comptes#* }"
case "$FCA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$FCA" DF_PARCOURS_ADRESSE_D="$FCB" jouer factures.mjs || fail=1
# Transformer un devis accepté (6.1, voie A de S8) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
TA="${comptes% *}"; TB="${comptes#* }"
case "$TA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$TA" DF_PARCOURS_ADRESSE_D="$TB" jouer transformer.mjs || fail=1
# Les paiements reçus d'une facture (6.6, 6.7, 6.13, voie 1 de S10) : deux comptes neufs de plus, passés en C et D.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
PA="${comptes% *}"; PB="${comptes#* }"
case "$PA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$PA" DF_PARCOURS_ADRESSE_D="$PB" jouer paiements.mjs || fail=1
# La facture présentable et ses voies de remise (6.11, voie 1 de S10) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
RA="${comptes% *}"; RB="${comptes#* }"
case "$RA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$RA" DF_PARCOURS_ADRESSE_D="$RB" jouer facture-document.mjs || fail=1
# La copie structurée des données (1.5, voie 2 de S11) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
CA="${comptes% *}"; CB="${comptes#* }"
case "$CA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$CA" DF_PARCOURS_ADRESSE_D="$CB" jouer copie.mjs || fail=1
# Corriger une facture émise par un avoir (6.5, 6.4, 6.12, voie 1 de S11) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
VA="${comptes% *}"; VB="${comptes#* }"
case "$VA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$VA" DF_PARCOURS_ADRESSE_D="$VB" jouer avoirs.mjs || fail=1
# Annuler une facture par un avoir total (6.4, voie 1 de S11) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
AA_="${comptes% *}"; AB_="${comptes#* }"
case "$AA_" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$AA_" DF_PARCOURS_ADRESSE_D="$AB_" jouer annulation.mjs || fail=1
# Le registre des avoirs (6.8, voie 1 de S11) : deux comptes neufs de plus (le second sans pays).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
GA="${comptes% *}"; GB="${comptes#* }"
case "$GA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$GA" DF_PARCOURS_ADRESSE_D="$GB" jouer registre-avoirs.mjs || fail=1
# Le lien de consultation d'une facture et de ses avoirs (5.7, voie 1 de V12) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
LFA="${comptes% *}"; LFB="${comptes#* }"
case "$LFA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$LFA" DF_PARCOURS_ADRESSE_D="$LFB" jouer lien-facture.mjs || fail=1
# L'export d'une période pour son comptable (7.5, voie 2 de V12) : deux comptes neufs de plus.
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
XA="${comptes% *}"; XB="${comptes#* }"
case "$XA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$XA" DF_PARCOURS_ADRESSE_D="$XB" jouer export-comptable.mjs || fail=1
# Fermer son compte (1.6, voie 1 de V12) : deux comptes neufs de plus (le premier est fermé par le parcours).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
FCA="${comptes% *}"; FCB="${comptes#* }"
case "$FCA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$FCA" DF_PARCOURS_ADRESSE_D="$FCB" jouer fermer-compte.mjs || fail=1
# La facture d'acompte (6.9, V14) : deux comptes neufs de plus (le second reste sans pays).
comptes="$(docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" devis-factures-rust:local \
  ./target/debug/jeu-essai "$MDP" "$BASE")"
ACA="${comptes% *}"; ACB="${comptes#* }"
case "$ACA" in *@parcours.invalid) ;; *) echo "parcours-suite : jeu d'essai inattendu" >&2; exit 1 ;; esac
DF_PARCOURS_ADRESSE_C="$ACA" DF_PARCOURS_ADRESSE_D="$ACB" jouer acompte.mjs || fail=1
exit "$fail"
