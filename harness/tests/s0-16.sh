#!/usr/bin/env bash
# S0.16 — la chaîne de calcul du socle et la même suite sur deux profils. Les quatre classes sont
# d'abord des tests Rust (coeur/src/calcul/tests.rs ; coeur-adaptateurs/tests/suite_commune.rs, la
# suite commune), joués par le gate `unit` ; ce script contrôle sur les sources que la chaîne
# n'écrit aucune valeur d'un profil, et que l'exemple officiel est transcrit tel que le complément
# le donne.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.16]"

# chaine_sans_valeur_de_pays <racine> : aucun terme tiré des profils (codes de monnaie, clés de
# traitements, régimes, prélèvements, déclarations, qualités, identifiants, taux) entre guillemets
# dans le code de la chaîne, tests exclus.
chaine_sans_valeur_de_pays() {
  python3 -I - "$1" <<'PY'
import re, sys, tomllib
from pathlib import Path
r = Path(sys.argv[1])
termes = set()
for f in [r / "profils/ne.toml", r / "profils/fixtures/fr.toml"]:
    d = tomllib.load(open(f, "rb"))
    termes.add(d["profil"]["code"])
    for v in d["valeurs"]:
        if "id" in v: termes.add(v["id"])
        val = v["valeur"]
        for k in ("code", "taux", "libelle", "nom"):
            if isinstance(val.get(k), str): termes.add(val[k])
        for t in val.get("bareme", []):
            termes.add(t["taux"]); termes.add(t["identifiant"])
        for k in ("declencheur", "condition"):
            for x in (val.get(k) or {}).values(): termes.add(x)
# un mot qui est aussi un nom de champ du contenu (vocabulaire du socle, ex. « exonere ») n'est pas
# une valeur de pays
champs = set()
for f in [r / "profils/ne.toml", r / "profils/fixtures/fr.toml"]:
    for v in tomllib.load(open(f, "rb"))["valeurs"]:
        champs |= set(v["valeur"])
termes -= champs
code = (r / "coeur/src/calcul/mod.rs").read_text(encoding="utf-8")
code = "\n".join(l.split("//")[0] for l in code.splitlines())
trouves = sorted(t for t in termes if f'"{t}"' in code)
if trouves:
    print("    valeurs de profil dans la chaîne :", trouves); sys.exit(1)
PY
}
exemple_officiel_transcrit() {  # le cas officiel des attendus = le texte du complément (compl. 2.1)
  grep -q '500,77 × 83 = 41 563,91 → lignes 41 500 et 64, total HT 41 564, TVA 19 % 7 897, TTC 49 461' "$RACINE/docs/conception/06-complement-recherche.md" \
  && python3 -I -c "
import tomllib,sys
d=tomllib.load(open(sys.argv[1],'rb'))
c=[c for c in d['cas'] if c['provenance']=='exemple_officiel']
assert len(c)==1; c=c[0]
assert [(l['prix']*int(l['quantite'])) for l in c['lignes']]==[41500,64]
assert (c['attendu_total_hors_taxe'],c['attendu_taxes'][0]['taxe'],c['attendu_total_toutes_taxes'])==(41564,7897,49461)
" "$RACINE/profils/ne.attendus.toml"
}

# --- @happy
verifier "@happy des valeurs attendues à côté de chaque profil" test -f "$RACINE/profils/ne.attendus.toml" -a -f "$RACINE/profils/fixtures/fr.attendus.toml"
verifier "@happy l'exemple officiel (41 564 HT, TVA 7 897, TTC 49 461) transcrit tel que le complément le donne" exemple_officiel_transcrit

# --- @negative : une valeur de profil écrite dans la chaîne, dans une copie : vue.
C="$(copie_du_depot)"; printf '\nfn fuite() -> &'"'"'static str { "reduit_10" }\n' >> "$C/coeur/src/calcul/mod.rs"
verifier "@negative une clé de traitement d'un profil écrite dans la chaîne : vue" bash -c "$(declare -f chaine_sans_valeur_de_pays); ! chaine_sans_valeur_de_pays '$C' >/dev/null"
C="$(copie_du_depot)"; sed -i 's/attendu_taxes = \[{ traitement = "normal", base = 41564, taxe = 7897 }\]/attendu_taxes = [{ traitement = "normal", base = 41564, taxe = 7898 }]/' "$C/profils/ne.attendus.toml"
verifier "@negative exemple officiel mal transcrit : vu" bash -c "RACINE='$C'; $(declare -f exemple_officiel_transcrit); ! exemple_officiel_transcrit 2>/dev/null"

# --- @edge : la même valeur citée en commentaire n'est pas un usage.
C="$(copie_du_depot)"; printf '\n// exemple : "reduit_10"\n' >> "$C/coeur/src/calcul/mod.rs"
verifier "@edge une valeur de profil citée en commentaire : pas un usage" chaine_sans_valeur_de_pays "$C"

# --- @security
verifier "@security aucune valeur de pays dans le code de la chaîne" chaine_sans_valeur_de_pays "$RACINE"
verifier "@security Calcul : champs privés, construit par la seule chaîne" \
  bash -c "! awk '/^pub struct Calcul \{/{d=1;next} /^\}/{d=0} d' '$RACINE/coeur/src/calcul/mod.rs' | grep -q 'pub '"
verifier "@security aucune donnée saisie ne porte de total (LigneSaisie : prix, quantité, remise, traitement, opération)" \
  bash -c "awk '/^pub struct LigneSaisie \{/{d=1;next} /^\}/{d=0} d' '$RACINE/coeur/src/calcul/mod.rs' | grep -E '^\s*pub ' | grep -vqE 'prix_unitaire|quantite|remise|traitement|operation' && exit 1 || exit 0"

fin S0.16
