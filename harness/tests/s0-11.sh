#!/usr/bin/env bash
# S0.11 — briques communes du métier, montants compris. Les quatre classes sont d'abord des tests
# Rust (coeur/src/commun/tests.rs, domaine/src/version.rs), joués par le gate `unit` ; ce script
# porte les contrôles qui se lisent sur les sources : aucun flottant, aucune bibliothèque, aucun
# constructeur public de `Monnaie` ni de `Taux` (ADR-016, point 4).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.11]"
COMMUN="$RACINE/coeur/src/commun"

# sans_flottant <dossier…> : aucun f32/f64, aucun littéral flottant, commentaires retirés.
sans_flottant() {
  ! find "$@" -name '*.rs' -print0 | xargs -0 cat | sed 's://.*::' | grep -E '\bf(32|64)\b' >/dev/null
}
constructeurs_fermes() {  # Monnaie et Taux : seul `pub(crate) fn depuis_profil` les construit
  local f
  grep -q 'pub(crate) fn depuis_profil' "$COMMUN/monnaie.rs" && grep -q 'pub(crate) fn depuis_profil' "$COMMUN/taux.rs" || return 1
  for f in "$COMMUN/monnaie.rs" "$COMMUN/taux.rs"; do
    # dans `impl Monnaie` et `impl Taux`, aucune fonction publique ne rend le type lui-même
    awk '/^impl (Monnaie|Taux) \{/{d=1;next} /^\}/{d=0} d' "$f" \
      | grep -E '^[[:space:]]*pub fn' | grep -qE -- '->[[:space:]]*(Result<)?(Self|Monnaie|Taux)\b' && return 1
    awk '/^pub struct (Monnaie|Taux) \{/{d=1;next} /^\}/{d=0} d' "$f" | grep -q 'pub ' && return 1
  done
  # dans tout le cœur (tests exclus), aucune fonction publique sans `self` ne rend une Monnaie ou un
  # Taux : le seul chemin est un profil chargé (`Profil::monnaie`, `Profil::taux`).
  find "$(dirname "$COMMUN")" -name '*.rs' ! -name tests.rs -print0 | xargs -0 cat | sed 's://.*::' \
    | grep -E '^[[:space:]]*pub fn [a-z_0-9]+\(' | grep -vE '\((&(mut )?)?self' \
    | grep -E -- '->.*\b(Taux|Monnaie)\b' >/dev/null && return 1
  return 0
}
monnaie_hors_profil() {  # aucun appel de depuis_profil hors du module `profil` et des fichiers de tests (tests.rs)
  ! grep -rn 'depuis_profil(' "$RACINE/coeur/src" "$RACINE/coeur-adaptateurs/src" "$RACINE/domaine/src" "$RACINE/application/src" \
      "$RACINE/adaptateurs/src" "$RACINE/http/src" 2>/dev/null \
    | grep -vE "^$COMMUN/(monnaie|taux)\.rs:|^$RACINE/coeur/src/profil/|/tests\.rs:" | grep -q .
}

# --- @happy : les briques sont dans le cœur, la version dans le domaine.
verifier "@happy le module commun est dans le cœur (identifiant, dates, texte, quantité, monnaie, taux)" \
  bash -c "for f in identifiant temps texte quantite monnaie taux arithmetique; do [ -f '$COMMUN/'\$f.rs ] || exit 1; done"
verifier "@happy la version reste dans le domaine (hors du cœur)" test -f "$RACINE/domaine/src/version.rs"

# --- @negative : un flottant ou un constructeur public posé à l'essai, dans une copie : refusé.
C="$(copie_du_depot)"; printf '\npub fn fuite(x: f64) -> f64 { x }\n' >> "$C/coeur/src/commun/monnaie.rs"
verifier "@negative un f64 dans le cœur est vu" bash -c "$(declare -f sans_flottant); ! sans_flottant '$C/coeur/src'"
C="$(copie_du_depot)"; sed -i 's/pub(crate) fn depuis_profil/pub fn depuis_profil/' "$C/coeur/src/commun/taux.rs"
verifier "@negative un constructeur public de Taux est vu" \
  bash -c "COMMUN='$C/coeur/src/commun'; $(declare -f constructeurs_fermes); ! constructeurs_fermes"

# --- @edge : la vérification lit les commentaires retirés (un f64 cité en commentaire passe).
C="$(copie_du_depot)"; printf '\n// pas de f64 ici, seulement ce commentaire\n' >> "$C/coeur/src/commun/monnaie.rs"
verifier "@edge un f64 cité en commentaire n'est pas un usage" bash -c "$(declare -f sans_flottant); sans_flottant '$C/coeur/src'"

# --- @security
verifier "@security aucun nombre flottant dans le cœur ni dans la version du domaine" \
  sans_flottant "$RACINE/coeur/src" "$RACINE/coeur-adaptateurs/src" "$RACINE/domaine/src/version.rs"
verifier "@security Monnaie et Taux : aucun constructeur public, champs privés" constructeurs_fermes
verifier "@security aucune Monnaie ni aucun Taux construit hors du profil et des tests (FIS1, structurel)" monnaie_hors_profil
verifier "@security le cœur ne déclare aucune dépendance (calcul exact écrit dans le cœur)" \
  bash -c "! awk '/^\[(dev-)?dependencies\]/{d=1;next} /^\[/{d=0} d && /^[A-Za-z0-9_-]/' '$RACINE/coeur/Cargo.toml' | grep -q ."

fin S0.11
