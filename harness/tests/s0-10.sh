#!/usr/bin/env bash
# S0.10 — la file des courriels du service. Part « harnais » de ses quatre classes : ce qui se lit
# dans les fichiers et la configuration des gates. Le reste est prouvé sur la vraie base par le gate
# `integration` (adaptateurs/tests/courriel.rs : dépôt, envoi au facteur d'essai, corps effacé,
# panne bornée, atomicité, redémarrage, deux tâches, serveur SMTP d'essai dont la réponse n'est pas
# gardée) et par les tests unitaires (gabarit fixe, liaison chiffrée exigée, domaines fictifs).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
echo "[S0.10]"
MIG="$RACINE/database/migrations/pending/0004_courriel_sortant.up.sql"

# --- @happy : la table est celle d'un propriétaire, la tâche démarre avec le serveur.
verifier "@happy table courriel_sortant : propriétaire, politique forcée, corps effaçable" \
  bash -c "grep -q 'compte_id UUID NOT NULL REFERENCES compte' '$MIG' && grep -q 'FORCE ROW LEVEL SECURITY' '$MIG' && grep -qE '^ *corps TEXT,' '$MIG'"
verifier "@happy le serveur démarre la tâche d'envoi (postier)" grep -q 'postier::demarrer' "$RACINE/http/src/main.rs"

# --- @negative : tentatives bornées ; état d'échec gardé avec une catégorie.
verifier "@negative tentatives bornées (TENTATIVES_MAX) et état « echoue »" \
  bash -c "grep -q 'pub const TENTATIVES_MAX: i32 = 5' '$RACINE/adaptateurs/src/courriel.rs' && grep -q \"'echoue'\" '$MIG'"

# --- @edge : un message verrouillé le temps de son envoi (deux tâches ne l'envoient pas deux fois).
verifier "@edge chaque message verrouillé le temps de son envoi (FOR UPDATE SKIP LOCKED)" grep -q 'FOR UPDATE SKIP LOCKED' "$RACINE/adaptateurs/src/courriel.rs"

# --- @security : aucun gate n'envoie de vrai courriel ; aucune réponse distante gardée.
verifier "@security aucun gate ne configure d'envoi réel (DF_SMTP_HOTE absente des scripts du harnais et du déploiement)" \
  bash -c "! grep -rn 'DF_SMTP_HOTE=' '$RACINE/harness' '$RACINE/deploiement' '$RACINE/docker' --include='*.sh' --include='*.py' --include='*Dockerfile*' | grep -v 'harness/tests/s0-10.sh' | grep -q ."
verifier "@security l'environnement de ce passage n'a pas d'envoi configuré" bash -c "[ -z \"\${DF_SMTP_HOTE:-}\" ]"
verifier "@security seule une catégorie d'erreur est gardée (64 caractères au plus, aucune colonne de réponse)" \
  bash -c "grep -q 'categorie_erreur VARCHAR(64)' '$MIG' && ! grep -qiE 'reponse|response' '$MIG'"
verifier "@security la table de la file passe par l'accès de plateforme énuméré, et lui seul" \
  bash -c "grep -q \"current_setting('df.plateforme', true) = 'envoi_courriels'\" '$MIG' && grep -q 'AccesPlateforme::EnvoiCourriels' '$RACINE/adaptateurs/src/courriel.rs'"

fin S0.10
