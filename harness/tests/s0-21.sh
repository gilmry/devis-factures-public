#!/usr/bin/env bash
# S0.21 — la part d'exploitation du profil, hors du cœur (ADR-016, point 3, amendements 2 et 3) :
# contrôles de `verify` (PRF1 : forme, schéma, fichier obligatoire, correspondance des lignes E1,
# fixture hors des parts livrées ; FIS1 : délai au lexique, aucun délai écrit dans le code) et de
# HOM1 (la part n'entre pas dans l'empreinte du cœur). La lecture par le programme (refus nommés,
# E1 « non renseigné ») est dans le gate `unit` (adaptateurs/src/exploitation.rs). Chaque défaut est
# posé dans une COPIE du dépôt, jamais dans le dépôt. Aucun délai n'est écrit ici : il se lit du
# fichier livré.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.21]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
empreinte() { python3 -I "$1/harness/empreinte-coeur.py" "$1" --empreinte; }
PART=profils/ne.exploitation.toml
H="$(sed -n 's/.*heures = \([0-9]*\).*/\1/p' "$RACINE/$PART" | head -1)"

# --- @happy
verifier "@happy dépôt : verify vert (parts d'exploitation du profil livré et de la fixture, lignes E1 de l'ADR)" \
  bash -c 'bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$RACINE"
verifier "@happy le délai E1 de la part livrée entre au lexique de FIS1" \
  bash -c '[ -n "$2" ] && python3 -I "$1/harness/fis1.py" "$1" --lexique | grep -qxF "$2 heures"' _ "$RACINE" "$H"

# --- @negative
C="$(copie_du_depot)"; sed -i '/^confiance = "etabli"$/d' "$C/$PART"
verifier "@negative valeur source sans confiance : verify rouge, nommée" verify_rouge "$C" "PRF1: $PART : valeur n° 1 (E1 delai_avertissement_violation) : valeur \`source\` sans \`confiance\`"
C="$(copie_du_depot)"; sed -i 's/^parametre = "E1"$/parametre = "E9"/' "$C/$PART"
verifier "@negative paramètre inconnu : verify rouge" verify_rouge "$C" 'paramètre inconnu'
C="$(copie_du_depot)"; printf '\n[[valeurs]\n' >> "$C/$PART"
verifier "@negative fichier mal formé : verify rouge" verify_rouge "$C" "PRF1: $PART : part d'exploitation mal formée"
C="$(copie_du_depot)"; sed -i 's#("profils/ne.exploitation.toml", include_str!("../../profils/ne.exploitation.toml"))#&, ("profils/fixtures/fr.exploitation.toml", include_str!("../../profils/fixtures/fr.exploitation.toml"))#' "$C/adaptateurs/src/exploitation.rs"
verifier "@negative fixture dans les parts livrées : verify rouge" verify_rouge "$C" 'une fixture est dans les parts d'"'"'exploitation livrées'

# --- @edge
C="$(copie_du_depot)"; rm "$C/profils/fixtures/fr.exploitation.toml"
verifier "@edge profil sans fichier d'exploitation : verify rouge (le fichier est obligatoire)" verify_rouge "$C" "fichier d'exploitation absent"
C="$(copie_du_depot)"; E0="$(empreinte "$C")"
sed -i 's/^revision = 1$/revision = 2/' "$C/$PART"; sed -i 's/^constatee_au = "2026-11-18"$/constatee_au = "2026-11-19"/' "$C/$PART"
verifier "@edge révision de la seule part d'exploitation : empreinte du cœur inchangée (HOM1), verify vert" \
  bash -c '[ "$(python3 -I "$1/harness/empreinte-coeur.py" "$1" --empreinte)" = "$2" ] && bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$C" "$E0"
C="$(copie_du_depot)"; sed -i 's/^constatee_au = "2026-11-18"$/constatee_au = "2026-11-19"/' "$C/$PART"; git -C "$C" commit -qam "part modifiée sans révision" -c user.name=socle -c user.email=socle@exemple.invalid 2>/dev/null || git -C "$C" -c user.name=socle -c user.email=socle@exemple.invalid commit -qam "part modifiée sans révision"
verifier "@edge part publiée modifiée sans nouvelle révision : verify rouge" verify_rouge "$C" "PRF1: $PART : profil publié modifié sans nouvelle révision"

# --- @security
C="$(copie_du_depot)"; printf '\n/// Délai d avertissement d une violation (essai de 8.1).\npub const DELAI_AVERTISSEMENT_H: u32 = %s;\n' "$H" >> "$C/application/src/exploitation.rs"
verifier "@security délai écrit à l'essai dans le code de 8.1 : FIS1 rouge" verify_rouge "$C" 'FIS1: application/src/exploitation.rs'
C="$(copie_du_depot)"; sed -i "s/heures = $H,/heures = $H.5,/" "$C/$PART"
verifier "@security aucun nombre à virgule : verify rouge" verify_rouge "$C" "E1 : délai en heures entières"
verifier "@security le cœur ne lit pas la part d'exploitation (aucun fichier du cœur ne la cite) ; elle n'est pas dans l'empreinte" \
  bash -c '! grep -rq "exploitation.toml" "$1/coeur" "$1/coeur-adaptateurs" && ! python3 -I "$1/harness/empreinte-coeur.py" "$1" --rapport | grep "^fichiers" | grep -q "exploitation"' _ "$RACINE"

# Le branchement au démarrage : la part se valide avant la base et l'écoute, un échec passe par le
# refus de démarrer (78) ; et le vrai serveur la valide (journal) avant de chercher sa base. Un
# fichier livré absent ne compile pas (include_str!) : « sans fichier » se lit « profil au catalogue
# sans part livrée », refusé par `verifier_catalogue` (gate `unit`).
exploitation_avant_tout() {
  python3 -I - "$RACINE/http/src/main.rs" <<'PY'
import sys
s = open(sys.argv[1], encoding="utf-8").read()
corps = s[s.index("async fn main()"):]
i = corps.find("parts_au_demarrage(")
assert i >= 0, "parts_au_demarrage n'est pas appelé"
for suite in ("connect_pool(", ".bind(", "HttpServer::new"):
    assert i < corps.index(suite), f"part d'exploitation vérifiée après {suite}"
assert "refus(format!(\"exploitation : {e}\"))" in corps[i:i + 300], "l'échec ne passe pas par refus (78)"
PY
}
verifier "@security le serveur valide la part d'exploitation avant la base et l'écoute ; échec = refus (78)" exploitation_avant_tout
source "$RACINE/harness/ensure-images.sh"
serveur_journal_exploitation() {
  local sortie code
  docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local cargo build --quiet --bin server || return 1
  sortie="$(docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local ./target/debug/server 2>&1)" && code=0 || code=$?
  [ "$code" = 78 ] && printf '%s' "$sortie" | grep -q '^exploitation : parts validées : NE$' && printf '%s' "$sortie" | grep -q DF_DATABASE_URL
}
verifier "@happy le vrai serveur valide la part d'exploitation livrée (NE) avant de chercher sa base" serveur_journal_exploitation

fin S0.21
