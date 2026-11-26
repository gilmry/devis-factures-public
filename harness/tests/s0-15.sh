#!/usr/bin/env bash
# S0.15 — le profil d'un pays : lire, valider ; profil du Niger et fixture France. Les quatre
# classes sont d'abord des tests Rust (coeur/src/profil/tests.rs, coeur-adaptateurs/tests/,
# adaptateurs/src/profils.rs), joués par le gate `unit` ; ce script éprouve le contrôle PRF1 de
# `verify` (second lecteur) sur des COPIES du dépôt, jamais sur le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
source "$RACINE/harness/ensure-images.sh"
trap nettoyer_copies EXIT
echo "[S0.15]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
verify_vert() { bash "$1/harness/verify.sh" | grep -q '🟢'; }
remplacer() {  # remplacer <fichier> <avant> <après> : une seule fois, et le motif doit exister
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys
f, a, b = sys.argv[1:]
s = open(f, encoding="utf-8").read()
assert a in s, f"motif absent de {f} : {a}"
open(f, "w", encoding="utf-8").write(s.replace(a, b, 1))
PY
}
NE=profils/ne.toml; FR=profils/fixtures/fr.toml

# --- @happy
verifier "@happy verify vert : les deux profils lus par le second lecteur (PRF1)" verify_vert "$RACINE"
deux_profils() { python3 -I -c "
import tomllib,sys
for f in sys.argv[1:]:
    d=tomllib.load(open(f,'rb')); assert d['valeurs'] and all('origine' in v for v in d['valeurs'])
    assert {v['parametre'] for v in d['valeurs']} == {f'P{n}' for n in range(1,15)}, f
" "$RACINE/$NE" "$RACINE/$FR"; }
verifier "@happy les deux profils portent P1 à P14, chaque valeur avec son origine" deux_profils

# --- @negative : chaque défaut, posé dans une copie, fait échouer verify et se nomme.
C="$(copie_du_depot)"; remplacer "$C/$NE" $'origine = "choix"\n' ''
verifier "@negative valeur sans origine : verify rouge" verify_rouge "$C" 'valeur sans `origine`'
C="$(copie_du_depot)"; remplacer "$C/$NE" 'confiance = "recoupe"' 'confiance = "support"'
verifier "@negative confiance « support » écrite telle quelle : verify rouge" verify_rouge "$C" 'confiance inconnue : « support »'
C="$(copie_du_depot)"; remplacer "$C/$FR" 'confiance = "etabli"' 'confiance = "usage constaté"'
verifier "@negative confiance « usage constaté » : verify rouge" verify_rouge "$C" 'confiance inconnue : « usage constaté »'
C="$(copie_du_depot)"; remplacer "$C/$NE" $'confiance = "etabli"\nnature_source = "norme"' 'nature_source = "norme"'
verifier "@negative valeur source sans confiance : verify rouge" verify_rouge "$C" 'valeur `source` sans `confiance`'
C="$(copie_du_depot)"; remplacer "$C/$NE" $'decide_par = "ADR-016, point 10"\nreserve = "usage' 'reserve = "usage'
verifier "@negative valeur choix sans decide_par : verify rouge" verify_rouge "$C" 'valeur `choix` sans `decide_par`'
C="$(copie_du_depot)"; remplacer "$C/$NE" 'parametre = "P14"' 'parametre = "P15"'
verifier "@negative paramètre inconnu : verify rouge" verify_rouge "$C" 'paramètre inconnu'
C="$(copie_du_depot)"; remplacer "$C/$NE" '[profil]' '[profil'
verifier "@negative profil mal formé : verify rouge" verify_rouge "$C" 'profil mal formé'
C="$(copie_du_depot)"; remplacer "$C/coeur-adaptateurs/src/catalogue.rs" '("profils/ne.toml", include_str!("../../profils/ne.toml"))' \
  '("profils/ne.toml", include_str!("../../profils/ne.toml")), ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"))'
verifier "@negative fixture dans le catalogue livré : verify rouge" verify_rouge "$C" 'une fixture est dans le catalogue livré'
C="$(copie_du_depot)"; remplacer "$C/docs/adr/ADR-016-socle-et-profils-par-pays.md" '| P14 | Fuseau **`Africa/Niamey`**' $'| P13 | Essai | — | état inédit sans ligne |\n| P14 | Fuseau **`Africa/Niamey`**'
verifier "@negative cellule « État » ajoutée sans ligne de correspondance : verify rouge, nommée" verify_rouge "$C" '« état inédit sans ligne »'
# Forme de la cellule (PRF1 durci, E34) : un fragment court ne suffit plus s'il n'est pas au début
# d'une sous-valeur et suivi d'une ponctuation.
cellule_essai() {  # cellule_essai <cellule> <motif attendu> : cellule ajoutée au point 10 d'une copie
  local C; C="$(copie_du_depot)"
  remplacer "$C/docs/adr/ADR-016-socle-et-profils-par-pays.md" '| P14 | Fuseau **`Africa/Niamey`**' "| P13 | Essai | — | $1 |"$'\n| P14 | Fuseau **`Africa/Niamey`**'
  verify_rouge "$C" "$2"
}
verifier "@negative cellule qui contient « 2026 » sans commencer par un fragment : verify rouge" \
  cellule_essai 'état inédit de 2026' '« état inédit de 2026 » (elle ne commence pas par un fragment)'
verifier "@negative fragment court suivi d'un mot (« 2026 inédit ») : verify rouge" \
  cellule_essai '2026 inédit' '« 2026 inédit » (elle ne commence pas par un fragment)'
verifier "@negative seconde sous-valeur qui nomme un état sans fragment au début : verify rouge" \
  cellule_essai '2026 ; établi inédit' 'sous-valeur « établi inédit »'
verifier "@negative étiquette qui nomme un état (« 2026 inédit : support ») : verify rouge" \
  cellule_essai '2026 inédit : support' 'étiquette qui nomme un état'
cellule_vert() { local C; C="$(copie_du_depot)"
  remplacer "$C/docs/adr/ADR-016-socle-et-profils-par-pays.md" '| P14 | Fuseau **`Africa/Niamey`**' "| P13 | Essai | — | $1 |"$'\n| P14 | Fuseau **`Africa/Niamey`**'
  verify_vert "$C"; }
verifier "@edge étiquette, fragment et explication sans état (« groupe : support ; corrige 06 § 2 ») : verify vert" \
  cellule_vert 'groupe : support ; corrige 06 § 2'
C="$(copie_du_depot)"; remplacer "$C/$FR" 'etat_adr = ["établi (norme)"]' 'etat_adr = ["fragment inventé"]'
verifier "@negative fragment inconnu de la correspondance : verify rouge" verify_rouge "$C" 'fragment inconnu de la correspondance : « fragment inventé »'
C="$(copie_du_depot)"; remplacer "$C/$NE" $'confiance = "etabli"\nnature_source = "norme"' $'confiance = "recoupe"\nnature_source = "norme"'
verifier "@negative confiance contraire à sa ligne de correspondance : verify rouge" verify_rouge "$C" 'contraire à ses fragments'

# --- @edge : un profil publié (suivi) ne change qu'avec une nouvelle révision.
C="$(copie_du_depot)"; remplacer "$C/$NE" 'taux = "19"' 'taux = "18"'
verifier "@edge valeur changée sans nouvelle révision : verify rouge" verify_rouge "$C" 'profil publié modifié sans nouvelle révision'
rev="$(python3 -I -c "import tomllib,sys; print(tomllib.load(open(sys.argv[1],'rb'))['profil']['revision'])" "$C/$NE")"
remplacer "$C/$NE" "revision = $rev" "revision = $((rev + 1))"
verifier "@edge la même valeur changée avec une nouvelle révision : verify vert" verify_vert "$C"
C="$(copie_du_depot)"; remplacer "$C/$NE" 'taux = "19"' 'taux = "18"'
git -C "$C" -c user.name=socle -c user.email=socle@exemple.invalid commit -qam "valeur changée"
verifier "@edge arbre propre : le dernier commit qui change un profil sans révision est vu" verify_rouge "$C" 'sans nouvelle révision'
C="$(copie_du_depot)"; mkdir -p "$C/profils/fixtures"; cp "$C/$FR" "$C/profils/fixtures/zz.toml"
verifier "@edge profil dont le fichier ne porte pas le code : verify rouge" verify_rouge "$C" 'se nomme fr.toml'

# --- @security
sans_flottant_toml() { python3 -I -c "
import tomllib,sys
def f(x):
    if isinstance(x,float): raise SystemExit('flottant')
    if isinstance(x,dict): [f(v) for v in x.values()]
    if isinstance(x,list): [f(v) for v in x]
for a in sys.argv[1:]: f(tomllib.load(open(a,'rb')))
" "$RACINE/$NE" "$RACINE/$FR"; }
verifier "@security aucun nombre flottant dans les profils (un décimal s'écrit en texte)" sans_flottant_toml
verifier "@security aucun profil gardé en base (aucune table de profil dans les migrations)" \
  bash -c "! grep -rniE 'create table[^;]*profil' '$RACINE/database' 2>/dev/null | grep -q ."
coeur_sans_jiff() {
  ! grep -q 'jiff' "$RACINE/coeur/Cargo.toml" "$RACINE/coeur-adaptateurs/Cargo.toml" \
    && ! awk -v RS='' '/name = "coeur(-adaptateurs)?"\n/' "$RACINE/Cargo.lock" | grep -q 'jiff'
}
verifier "@security le cœur ne dépend pas de jiff (manifestes et verrou)" coeur_sans_jiff
C="$(copie_du_depot)"; printf '\n[dependencies.jiff]\nversion = "0.2"\n' >> "$C/coeur/Cargo.toml"
verifier "@security jiff ajouté au cœur à l'essai : verify rouge (D1)" verify_rouge "$C" 'D1: coeur dépend de « jiff »'

# --- Refus de démarrer branché (écart V2-E13, fermé à la fusion des voies) : le serveur valide le
# catalogue livré avant tout, et un échec passe par `refus` (78). Le refus lui-même, sur un fuseau
# inconnu ou un profil mal formé, est prouvé par les tests Rust d'adaptateurs/src/profils.rs.
profils_avant_tout() {
  python3 -I - "$RACINE/http/src/main.rs" <<'PY'
import sys
s = open(sys.argv[1], encoding="utf-8").read()
corps = s[s.index("async fn main()"):]
i = corps.find("catalogue_au_demarrage(")
assert i >= 0, "catalogue_au_demarrage n'est pas appelé"
for suite in ("connect_pool(", ".bind(", "HttpServer::new"):
    assert i < corps.index(suite), f"profils vérifiés après {suite}"
assert "refus(format!(\"profils : {e}\"))" in corps[i:i + 300], "l'échec ne passe pas par refus (78)"
PY
}
verifier "@security le serveur valide le catalogue des profils avant la base et l'écoute ; échec = refus (78)" profils_avant_tout
serveur_journal_profils() {
  local sortie code
  docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local \
    cargo build --quiet --bin server || return 1
  sortie="$(docker run --rm -v "$RACINE":/app -w /app "${CARGO_VOLS[@]}" devis-factures-rust:local \
    ./target/debug/server 2>&1)" && code=0 || code=$?
  # Sans base, il refuse (78) pour la base, APRÈS avoir validé le catalogue livré.
  [ "$code" = 78 ] && printf '%s' "$sortie" | head -1 | grep -q '^profils : livrés et validés, fuseaux reconnus : NE$' \
    && printf '%s' "$sortie" | grep -q DF_DATABASE_URL
}
verifier "@happy le vrai serveur valide le catalogue livré (NE) avant de chercher sa base" serveur_journal_profils

fin S0.15
