#!/usr/bin/env bash
# Story 8.1 — dire quels comptes une violation touche, et prévenir chacun (NF-16, mesures a et b).
# Part « harnais » de ses quatre classes : ce qui se lit dans les fichiers.
#   - La commande est une commande d'exploitation du binaire du serveur (`server exploitation
#     violation lister|prevenir`) : aucune route, aucun écran, contrat inchangé ; elle sort avant
#     que le serveur n'écoute.
#   - Aucun délai d'avertissement n'est écrit dans le code : il se lit de E1 (part d'exploitation
#     du profil, S0.21) ; la garde FIS1 le refuse, ici éprouvée sur les fichiers de la story.
#   - « Une seule fois par signalement » est tenu par la base (migration 1300, contrainte unique).
#   - L'accès est énuméré (liste de S0.9), sans politique transversale de plus.
# L'exercice lui-même (trois comptes du profil livré, liste, avertissements dans la file, temps
# mesuré comparé au délai) est joué sur le binaire livré par le gate `integration`
# (http/tests/exploitation.rs, deux modes d'isolation), et le relevé en base par
# adaptateurs/tests/fermeture.rs. Aucun courriel réel : aucun gate ne configure d'envoi.
# Chaque défaut est posé dans une COPIE du dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[8.1]"
M=database/migrations/pending
MIG=1300_avertissement_violation

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
sans_commentaire() { sed 's/--.*//' "$1"; }

# --- @happy
verifier "@happy dépôt : verify vert avec la commande et sa migration" bash -c 'bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$RACINE"
verifier "@happy la commande sort avant que le serveur n'écoute (aucun port, aucune migration, aucune tâche)" \
  bash -c 'a=$(grep -n "df_http::exploitation::principal" "$1/http/src/main.rs" | head -1 | cut -d: -f1); b=$(grep -n "catalogue_au_demarrage\|connect_pool()\|HttpServer::new" "$1/http/src/main.rs" | head -1 | cut -d: -f1); [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ]' _ "$RACINE"
verifier "@happy l'exercice est joué par le gate integration sur le binaire livré, dans la boucle des deux modes" \
  bash -c 'grep -q "cargo test --quiet -p df-http --test exploitation -- --ignored --test-threads=1" "$1/harness/run-integration.sh" && grep -q "CARGO_BIN_EXE_server" "$1/http/tests/exploitation.rs"' _ "$RACINE"
verifier "@happy la migration 1300 a sa réversion, qui retire la colonne et les contraintes" \
  bash -c 'sans() { sed "s/--.*//" "$1"; }; sans "$1/$2/$3.down.sql" | grep -q "DROP COLUMN signalement" && sans "$1/$2/$3.down.sql" | grep -q "DROP CONSTRAINT courriel_sortant_un_avertissement"' _ "$RACINE" "$M" "$MIG"

# --- @negative
C="$(copie_du_depot)"; printf '\nconst DELAI_AVERTISSEMENT_VIOLATION_H: u32 = 72;\n' >> "$C/http/src/exploitation.rs"
verifier "@negative délai d'avertissement écrit dans le code de la commande : verify rouge (FIS1), fichier nommé" \
  verify_rouge "$C" "FIS1: http/src/exploitation.rs"
C="$(copie_du_depot)"; printf '\npub const VIOLATION_DELAI_S: u64 = 259200;\n' >> "$C/domaine/src/violation.rs"
verifier "@negative le même délai écrit en secondes dans le domaine : verify rouge (FIS1)" verify_rouge "$C" "FIS1: domaine/src/violation.rs"
C="$(copie_du_depot)"; printf '\nconst DELAI_VIOLATION_H: u32 = 72;\n' >> "$C/application/src/violation.rs"
verifier "@negative … et dans le cas d'usage : verify rouge (FIS1)" verify_rouge "$C" "FIS1: application/src/violation.rs"

# --- @edge
verifier "@edge « une seule fois par signalement » : contrainte unique de la base, pas une promesse du code" \
  bash -c 'sed "s/--.*//" "$1/$2/$3.up.sql" | tr "\n" " " | grep -qE "CONSTRAINT courriel_sortant_un_avertissement[[:space:]]+UNIQUE[[:space:]]*\(compte_id, signalement\)" && grep -q "ON CONFLICT (compte_id, signalement) DO NOTHING" "$1/adaptateurs/src/violation.rs"' _ "$RACINE" "$M" "$MIG"
verifier "@edge la story ne crée aucune table et aucune politique : la file des courriels, déjà effaçable avec le compte" \
  bash -c '! sed "s/--.*//" "$1/$2/$3.up.sql" | grep -qiE "CREATE[[:space:]]+(TABLE|POLICY)|DISABLE|NOW\(\)|SERIAL"' _ "$RACINE" "$M" "$MIG"
verifier "@edge le rapport ne s'écrit que dans un fichier neuf (jamais écrasé)" \
  bash -c 'grep -q "create_new(true)" "$1/http/src/exploitation.rs"' _ "$RACINE"

# --- @security
verifier "@security aucune route, aucun contrat : la commande n'est ni au catalogue des routes ni dans openapi/api.json" \
  bash -c '! grep -n "exploitation\|violation" "$1/http/src/catalogue.rs" "$1/http/src/openapi.rs" "$1/openapi/api.json" | grep -q . && ! grep -n "actix_web\|HttpResponse\|web::" "$1/http/src/exploitation.rs" | grep -q .' _ "$RACINE"
verifier "@security l'accès « violation » est énuméré, avec sa raison (liste de S0.9)" \
  bash -c "grep -q 'AccesPlateforme::Violation => \"' '$RACINE/adaptateurs/src/proprietaire.rs' && grep -q 'AccesPlateforme::Violation => \"violation\"' '$RACINE/adaptateurs/src/proprietaire.rs'"
verifier "@security aucune migration n'ouvre de politique à l'accès « violation » sur une table du propriétaire (comptes parcourus un à un)" \
  bash -c '! grep -l "violation" "$1/$2"/*.up.sql | grep -v "/1300_avertissement_violation\.up\.sql$" | grep -v "/13[0-4][0-9]_trace_extraction\.up\.sql$" | grep -q . && ! sed "s/--.*//" "$1/$2/$3.up.sql" | grep -qi "df.plateforme"' _ "$RACINE" "$M" "$MIG"
aucun_script_ne_previent() {
  # Aucun script du harnais, du déploiement ni de la CI ne lance la commande (hors ses essais), et
  # aucun gate ne configure d'envoi de courriels pour l'exercice.
  ! grep -rIlE 'exploitation[[:space:]]+violation' "$RACINE/harness" "$RACINE/deploiement" "$RACINE/.github" 2>/dev/null | grep -v '/harness/tests/s8-1\.sh$' | grep -q . \
    && ! grep -q 'DF_SMTP' "$RACINE/harness/run-integration.sh"
}
verifier "@security aucun script ne lance la commande à la place de l'exploitant ; le gate qui joue l'exercice ne configure aucun envoi" aucun_script_ne_previent
verifier "@security le courriel d'avertissement ne porte ni lien ni secret : son gabarit ne prend que le destinataire et la référence" \
  bash -c "grep -q 'pub fn message_violation(destinataire: Adresse, signalement: &str)' '$RACINE/domaine/src/courriel.rs'"

fin 8.1
