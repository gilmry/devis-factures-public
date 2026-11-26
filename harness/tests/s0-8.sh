#!/usr/bin/env bash
# S0.8 — le mécanisme d'identité. Part « harnais » de ses quatre classes : ce qui se lit dans les
# fichiers (migrations, code porté, catalogue). Le reste est prouvé par les tests de l'application
# (faux adaptateurs, gate `unit`), par les tests d'intégration sur la vraie base (gate
# `integration` : sessions et verrous qui survivent à un redémarrage, échecs simultanés, empreintes
# seules en base) et par le gate `contrat` (401 généré sur chaque route de compte, quel que soit le
# corps ; 403 sans le jeton anti-falsification ; scénarios joués).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
echo "[S0.8]"
IDENTITE=("$RACINE/domaine/src/identite.rs" "$RACINE/application/src/identite.rs" "$RACINE/adaptateurs/src/compte.rs"
  "$RACINE/adaptateurs/src/jetons.rs" "$RACINE/adaptateurs/src/crypto.rs" "$RACINE/http/src/auth.rs" "$RACINE/http/src/identite.rs")
code_seul() { sed 's://.*$::' "$@"; }  # commentaires retirés : ils citent ce qui n'est PAS repris

# --- @happy : les tables de l'identité existent, réversibles ; les routes sont au catalogue.
verifier "@happy migration 0002_identite : compte, session, jeton_lien, avec son retour" \
  bash -c "grep -q 'CREATE TABLE compte' '$RACINE/database/migrations/pending/0002_identite.up.sql' && grep -q 'CREATE TABLE session' '$RACINE/database/migrations/pending/0002_identite.up.sql' && grep -q 'CREATE TABLE jeton_lien' '$RACINE/database/migrations/pending/0002_identite.up.sql' && test -f '$RACINE/database/migrations/pending/0002_identite.down.sql'"
verifier "@happy ouvrir, lire, fermer la session ; nouveau mot de passe par un lien : au catalogue" \
  bash -c "for o in session_ouvrir session_lire session_fermer mot_de_passe_choisir; do grep -q \"\\\"\$o\\\"\" '$RACINE/http/src/catalogue.rs' || exit 1; done"

# --- @negative : mot de passe de 12 à 128 caractères, partout la même règle (domaine).
verifier "@negative bornes du mot de passe : 12 et 128, dans le domaine seul" \
  bash -c "grep -q 'MOT_DE_PASSE_MIN: usize = 12' '$RACINE/domaine/src/identite.rs' && grep -q 'MOT_DE_PASSE_MAX: usize = 128' '$RACINE/domaine/src/identite.rs'"

# --- @edge : verrou et session gardés en base (rien en mémoire du programme).
verifier "@edge verrou en base (colonnes echecs, verrouille_jusqua) ; échec compté sous verrou de ligne" \
  bash -c "grep -q 'verrouille_jusqua TIMESTAMPTZ' '$RACINE/database/migrations/pending/0002_identite.up.sql' && grep -q 'FOR UPDATE' '$RACINE/adaptateurs/src/compte.rs'"

# --- @security
verifier "@security aucun compte créé par une migration" \
  bash -c "! grep -rniE 'INSERT[[:space:]]+INTO[[:space:]]+compte' '$RACINE/database'"
verifier "@security aucune colonne ne garde un secret en clair (empreintes seules)" \
  bash -c "! grep -niE '^[[:space:]]*(secret|jeton|mot_de_passe)[[:space:]]' '$RACINE/database/migrations/pending/0002_identite.up.sql'"
verifier "@security aucun reste de rôle, d'invitation, de second facteur ni d'établissement dans le code porté" \
  bash -c "$(declare -f code_seul); ! code_seul ${IDENTITE[*]} | grep -niE '\broles?\b|invit|mfa|totp|second_facteur|recuperation|etablissement|superviseur|bearer'" 
verifier "@security l'identité vient de la session seule (aucun compte_id lu dans un corps ou une adresse)" \
  bash -c "! grep -nE 'compte_id' '$RACINE/http/src/identite.rs' && ! grep -nE 'Path<|Query<' '$RACINE/http/src/identite.rs'"
verifier "@security aucune écriture par GET : chaque route GET du catalogue est une lecture (lire, lister, obtenir)" \
  bash -c "! grep -E '^[[:space:]]+route!\\(get ' '$RACINE/http/src/catalogue.rs' | grep -vE '\"[a-z_]+_(lire|lister|obtenir)\"\\),' | grep -q ."
verifier "@security cookie de session HttpOnly, Secure, SameSite=Strict ; double soumission comparée en temps constant" \
  bash -c "grep -q 'http_only(true)' '$RACINE/http/src/auth.rs' && grep -q 'SameSite::Strict' '$RACINE/http/src/auth.rs' && grep -q 'fold(0u8' '$RACINE/http/src/auth.rs'"

fin S0.8
