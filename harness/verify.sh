#!/usr/bin/env bash
# Gate `verify` — invariants structurels (exit 0 = 🟢, ≠0 = 🔴). Pur (grep/fichiers).
#   G1 secrets hors code · G2 migrations réversibles + SQL portable · H1 pureté hexagonale
#   (domaine/application sans infra) · C1 contrat OpenAPI présent · D1 règle de dépendance des
#   crates (métier pur, cœur homologable fermé) · N1 aucun nom d'exemple du kit · PRF1 profils
#   (forme d'une valeur, correspondance « État », fixture hors du livré, révision) · HOM1 cœur
#   homologable (dépendances figées, bloquant ; empreinte et rapport, non bloquant) · FIS1 aucune
#   valeur propre à un pays hors d'un profil (lexical et structurel, harness/fis1.py) · TI1 aucun
#   terme interdit (« certifié », « homologué », « conforme »…) dans ce que le service écrit.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fail=0
add() { echo "  ✗ $1"; fail=1; }

# Sources des crates de l'espace de travail ; un dossier attendu qui manque est un échec, pour qu'un
# contrôle ne passe jamais sur un chemin vide.
CRATES_DIRS=(coeur coeur-adaptateurs domaine application adaptateurs http)
for d in "${CRATES_DIRS[@]}"; do [ -d "$ROOT/$d/src" ] || add "structure : $d/src absent"; done
SOURCES=(); for d in "${CRATES_DIRS[@]}"; do [ -d "$ROOT/$d/src" ] && SOURCES+=("$ROOT/$d/src"); done

# G1 — pas de mot de passe en dur dans le code.
if [ "${#SOURCES[@]}" -gt 0 ] && grep -rniE 'password[[:space:]]*[:=][[:space:]]*"[^"]{3,}"' "${SOURCES[@]}" | grep -qv 'DF_DB_PASSWORD'; then
  add "G1: secret potentiel en dur dans les sources"
fi

# G2 — chaque *.up.sql a son *.down.sql ; SQL portable.
for up in "$ROOT"/database/migrations/pending/*.up.sql; do
  down="${up/.up.sql/.down.sql}"
  [ -f "$down" ] || add "G2: migration sans réversion : $(basename "$up")"
  if sed 's/--.*//' "$up" | grep -qiE '\bNOW\(\)|\bSERIAL\b|\bAUTO_INCREMENT\b'; then
    add "G2: SQL non portable (NOW()/SERIAL/AUTO_INCREMENT) dans $(basename "$up")"
  fi
done

# G2E — G2 étendu (S0.19 ; ADR-017, point 4) : aucune migration ni aucun code ne désactive, ne
# supprime ni ne remplace les déclencheurs des tables en ajout seul (hors de la réversion de leur
# migration créatrice et d'une migration nommée « recreer_ajout_seul » à l'identique) ; deux
# déclencheurs par table ; aucune table en ajout seul ne cite une table effaçable
# (harness/ajout-seul.py). Script absent : rouge.
if [ ! -f "$ROOT/harness/ajout-seul.py" ]; then add "G2E: harness/ajout-seul.py absent"
elif ! command -v python3 >/dev/null; then add "G2E: python3 absent (outil du poste, AGENTS.md)"
else
  g2e="$(python3 -I "$ROOT/harness/ajout-seul.py" "$ROOT" 2>&1)" || { [ -n "$g2e" ] || g2e="G2E: échec sans message"; while IFS= read -r l; do add "$l"; done <<< "$g2e"; }
fi

# H1 — domaine, application et cœur ne dépendent d'aucune infra. On cible les VRAIS usages de crate
# (`use X` ou `X::`), commentaires retirés — pas les noms de méthode (ex. le port `uuid()`).
CRATES='actix_web|actix_files|actix|sqlx|sea_orm|serde_json|serde|chrono|uuid|tokio|reqwest|adaptateurs|df_http'
PURS=(); for d in domaine application coeur; do [ -d "$ROOT/$d/src" ] && PURS+=("$ROOT/$d/src"); done
if [ "${#PURS[@]}" -gt 0 ] && find "${PURS[@]}" -name '*.rs' -print0 \
     | xargs -0 sed 's://.*::' \
     | grep -E "(use[[:space:]]+($CRATES))|(($CRATES)::)" >/dev/null; then  # lit tout : un `grep -q` qui sort tôt casse le tube (pipefail)
  add "H1: dépendance infrastructure dans une couche pure (domaine, application, cœur)"
fi

# C1 — contrat OpenAPI présent (le drift d'api.ts est vérifié par le gate `contrat`).
[ -f "$ROOT/openapi/api.json" ] || add "C1: openapi/api.json absent"

# D1 — règle de dépendance des crates (S0.4), sur le graphe RÉSOLU des manifestes : dépendances
# directes ([dependencies], [build-dependencies], et leurs variantes par cible ; pas les
# dev-dependencies, qui n'entrent pas dans le programme), puis fermeture à travers les crates du
# dépôt, de sorte qu'un chemin indirect (A → B → actix) soit vu comme un chemin direct.
#   - domaine : aucune bibliothèque externe ; ne dépend, au plus, que de `coeur` (décision E12 de
#     l'architecture v0.9 : textes bornés et identifiants repris du cœur ; pas `coeur-adaptateurs`) ;
#   - application : ne dépend que de domaine et du cœur (ni adaptateurs, ni http, ni Actix…) ;
#   - cœur homologable (coeur, coeur-adaptateurs) : ne dépend d'aucune crate du dépôt hors du cœur ;
#     `coeur` lui-même n'a aucune dépendance (bibliothèque standard seule, ADR-016, point 6 bis).
# Un manifeste attendu qui manque est un échec, jamais un succès muet.
COEUR=(coeur coeur-adaptateurs)
membres_du_depot() {  # dossiers listés par [workspace] members
  awk '/^\[workspace\]/{w=1;next} /^\[/{w=0} w' "$ROOT/Cargo.toml" | tr -d '\n' \
    | sed -n 's/.*members[[:space:]]*=[[:space:]]*\[\([^]]*\)\].*/\1/p' | tr ',' '\n' | tr -d ' "' | grep -v '^$'
}
nom_du_paquet() { awk '/^\[package\]/{p=1;next} /^\[/{p=0} p && /^name[[:space:]]*=/{gsub(/.*=[[:space:]]*"|".*/,"");print;exit}' "$1"; }
deps_de() {  # noms des dépendances (hors dev) d'un manifeste
  awk '
    /^[[:space:]]*\[/ {
      s=$0; gsub(/[][[:space:]]/,"",s); gsub(/["'"'"']/,"",s)
      dep = (s=="dependencies" || s=="build-dependencies" || s ~ /^target\..*\.(dependencies|build-dependencies)$/)
      if (s ~ /^(dependencies|build-dependencies)\./) { n=s; sub(/^[a-z-]+\./,"",n); print n; dep=0 }
      if (s ~ /^target\..*\.(dependencies|build-dependencies)\./) { n=s; sub(/.*dependencies\./,"",n); print n; dep=0 }
      next }
    dep && /^[[:space:]]*[A-Za-z0-9_-]+([.][A-Za-z]+)?[[:space:]]*=/ { k=$0; sub(/^[[:space:]]*/,"",k); sub(/[.=[:space:]].*/,"",k); print k }
  ' "$1" | sort -u
}
declare -A PAQUET_DIR DEPS
membres="$(membres_du_depot)"
[ -n "$membres" ] || add "D1: aucun membre [workspace] dans Cargo.toml"
for m in $membres; do
  [ -f "$ROOT/$m/Cargo.toml" ] || { add "D1: manifeste absent : $m/Cargo.toml"; continue; }
  p="$(nom_du_paquet "$ROOT/$m/Cargo.toml")"; PAQUET_DIR[$p]="$m"
  DEPS[$p]="$(deps_de "$ROOT/$m/Cargo.toml" | tr '\n' ' ')"
done
fermeture() {  # fermeture <paquet> : toutes ses dépendances, directes et indirectes
  local -A vu=(); local file=("$1") x d
  while [ "${#file[@]}" -gt 0 ]; do
    x="${file[0]}"; file=("${file[@]:1}")
    for d in ${DEPS[$x]:-}; do
      [ -n "${vu[$d]:-}" ] && continue; vu[$d]=1; echo "$d"
      [ -n "${PAQUET_DIR[$d]:-}" ] && file+=("$d")
    done
  done
}
est_du_depot() { [ -n "${PAQUET_DIR[$1]:-}" ]; }
est_du_coeur() { local c; for c in "${COEUR[@]}"; do [ "$1" = "$c" ] && return 0; done; return 1; }
for attendu in domaine application "${COEUR[@]}"; do
  [ -n "${PAQUET_DIR[$attendu]:-}" ] || add "D1: crate attendue absente du [workspace] : $attendu"
done
for d in $(fermeture domaine); do
  [ "$d" = coeur ] || add "D1: domaine dépend de « $d » (seul coeur est permis, aucune bibliothèque externe)"
done
for d in $(fermeture application); do
  [ "$d" = domaine ] || est_du_coeur "$d" || add "D1: application dépend de « $d » (seuls domaine et le cœur sont permis)"
done
for d in $(fermeture coeur); do add "D1: coeur dépend de « $d » (bibliothèque standard seule)"; done
for c in "${COEUR[@]}"; do
  for d in $(fermeture "$c"); do
    est_du_depot "$d" && ! est_du_coeur "$d" && add "D1: $c (cœur homologable) dépend de « $d », hors du cœur"
  done
done

# N1 — aucun nom d'exemple du kit hors de prototype/ (référence d'écrans, ADR-004), de docs/ et du
# registre PROJET.md (conception et journal des décisions, qui citent le kit comme provenance) :
# ni dans le contenu (images,
# conteneurs, volumes, login de base, variables), ni dans les noms de fichiers. Seule mention
# permise : le chemin de provenance `foyer/kit-actix`.
NOMS_EXEMPLE='t[o]do|kit[-_]actix|\bKIT_[A-Z]'
lister_fichiers() {
  if git -C "$ROOT" rev-parse --git-dir >/dev/null 2>&1; then
    git -C "$ROOT" ls-files -co --exclude-standard
  else
    (cd "$ROOT" && find . -type f -not -path './.git/*' | sed 's|^\./||')
  fi | grep -vE '^(prototype|docs)/|^PROJET\.md$'
}
noms="$(lister_fichiers | grep -iE "$NOMS_EXEMPLE" || true)"
[ -z "$noms" ] || add "N1: nom d'exemple dans un nom de fichier : $(echo "$noms" | head -3 | tr '\n' ' ')"
contenu="$(cd "$ROOT" && lister_fichiers | while IFS= read -r f; do [ -f "$f" ] && printf '%s\0' "$f"; done \
  | xargs -0 -r grep -nIiE "$NOMS_EXEMPLE" 2>/dev/null | grep -v 'foyer/kit-actix' || true)"
[ -z "$contenu" ] || add "N1: nom d'exemple du kit dans le contenu : $(echo "$contenu" | head -3 | cut -c1-120 | tr '\n' ' ')"

# PRF1 — profils (S0.15) : forme de chaque valeur (ADR-016, point 5), correspondance de chaque
# cellule « État » des points 10 et 11, fixture absente du catalogue livré, révision d'un profil
# publié. Second lecteur, indépendant du cœur : `tomllib` (harness/verify-profils.py).
if ! command -v python3 >/dev/null; then add "PRF1: python3 absent (outil du poste, AGENTS.md)"
else
  prf="$(python3 -I "$ROOT/harness/verify-profils.py" "$ROOT" 2>&1)" || { [ -n "$prf" ] || prf="PRF1: échec sans message"; while IFS= read -r l; do add "$l"; done <<< "$prf"; }
fi

# HOM1 — cœur homologable (S0.17, ADR-016 point 6 bis). Bloquant : chaque dépendance du cœur est du
# cœur, ou figée à une version exacte ; aucune par chemin hors du cœur (ferme E30). Rapport (empreinte,
# version, changements depuis la dernière étiquette coeur-v*) : NON bloquant tant qu'aucun profil
# livré n'est raccordé ; rapports/hom1/rapport.txt.
if command -v python3 >/dev/null; then
  hom="$(python3 -I "$ROOT/harness/empreinte-coeur.py" "$ROOT" --controle 2>&1)" || { [ -n "$hom" ] || hom="HOM1: échec sans message"; while IFS= read -r l; do add "$l"; done <<< "$hom"; }
  rapport="$(python3 -I "$ROOT/harness/empreinte-coeur.py" "$ROOT" --rapport 2>&1)"; code=$?
  if [ "$code" = 0 ]; then printf '%s\n' "$rapport" | sed -n '1,6p' | sed 's/^/  ℹ /'
  else add "HOM1: rapport impossible : $(printf '%s' "$rapport" | head -1)"; fi
fi

# FIS1 — garde lexicale et structurelle (S0.18, ADR-016 point 8) : aucune valeur propre à un pays
# hors d'un profil. Lexique tiré des profils ; Monnaie et Taux construits au seul chargement d'un
# profil ; ni défaut ni contrainte chiffrée sur une colonne d'argent ; aucune liste fermée d'un pays
# dans le contrat ; aucune fixture livrée (harness/fis1.py). Aucune variable ne le désactive.
if ! command -v python3 >/dev/null; then add "FIS1: python3 absent (outil du poste, AGENTS.md)"
else
  fis="$(python3 -I "$ROOT/harness/fis1.py" "$ROOT" 2>&1)" || { [ -n "$fis" ] || fis="FIS1: échec sans message"; while IFS= read -r l; do add "$l"; done <<< "$fis"; }
fi

# TI1 — termes interdits (story 6.14 ; FR-072 ; ADR-016, point 6) : le service n'écrit jamais qu'il
# est certifié, homologué, ni que les documents sont conformes. Liste et exceptions à côté des textes
# de P12 (profils/termes-interdits*.txt) ; écrans, chaînes du code, contrat, textes du produit des
# profils (harness/termes.py). Liste vide ou script absent : rouge. Aucune variable ne le désactive.
if [ ! -f "$ROOT/harness/termes.py" ]; then add "TI1: harness/termes.py absent"
elif ! command -v python3 >/dev/null; then add "TI1: python3 absent (outil du poste, AGENTS.md)"
else
  ti="$(python3 -I "$ROOT/harness/termes.py" "$ROOT" 2>&1)" || { [ -n "$ti" ] || ti="TI1: échec sans message"; while IFS= read -r l; do add "$l"; done <<< "$ti"; }
fi

# AV1 — fichier d'avis des pièces reprises (S0.5, ADR-015, point de vigilance b) : il existe à la
# racine, porte le texte de la licence MIT et la mention « © Gilles Maury », et sa liste (entre les
# marques pieces:debut et pieces:fin) a au moins une ligne. Chaque ligne nomme un fichier d'arrivée
# qui existe, une origine connue (Carnet ou kit Foyer) et un commit d'origine écrit en hexadécimal.
AVIS="$ROOT/AVIS-TIERS.md"
if [ ! -f "$AVIS" ]; then
  add "AV1: fichier d'avis AVIS-TIERS.md absent"
else
  grep -q '^MIT License' "$AVIS" || add "AV1: AVIS-TIERS.md ne porte pas le texte de la licence MIT"
  grep -q '© Gilles Maury' "$AVIS" || add "AV1: AVIS-TIERS.md ne porte pas la mention « © Gilles Maury »"
  lignes="$(awk '/<!-- pieces:debut -->/{d=1;next} /<!-- pieces:fin -->/{d=0} d' "$AVIS" \
    | grep -E '^\|' | grep -vE '^\|[[:space:]]*-|^\|[[:space:]]*Fichier d.arrivée' || true)"
  if [ -z "$lignes" ]; then
    add "AV1: liste des pièces reprises vide dans AVIS-TIERS.md"
  else
    while IFS= read -r l; do
      arrivee="$(printf '%s' "$l" | awk -F'|' '{print $2}' | grep -oE '`[^`]+`' | head -1 | tr -d '`')"
      origine="$(printf '%s' "$l" | awk -F'|' '{gsub(/^[[:space:]]+|[[:space:]]+$/,"",$3); print $3}')"
      commit="$(printf '%s' "$l" | awk -F'|' '{print $5}' | grep -oE '`[0-9a-f]{7,40}`' | tr -d '`')"
      { [ -n "$arrivee" ] && [ -e "$ROOT/$arrivee" ]; } || add "AV1: fichier d'arrivée absent du dépôt : « ${arrivee:-?} »"
      case "$origine" in Carnet|"kit Foyer") ;; *) add "AV1: origine inconnue « $origine » pour ${arrivee:-?}" ;; esac
      [ -n "$commit" ] || add "AV1: commit d'origine absent ou mal écrit pour ${arrivee:-?}"
    done <<< "$lignes"
  fi
fi

# R1 — aucun appel réseau ni adresse écrite à la main dans les écrans (S0.6, repris de Carnet, son
# contrôle F1) : `fetch(`, `XMLHttpRequest`, `axios`, `EventSource`, `WebSocket` ou une adresse
# `http(s)://` dans les sources des écrans (frontend/src), hors du client
# unique (frontend/src/client.ts) et du client généré (frontend/src/genere/) : rouge.
ECRANS=(); for d in frontend/src; do [ -d "$ROOT/$d" ] && ECRANS+=("$ROOT/$d"); done
[ -f "$ROOT/frontend/src/client.ts" ] || add "R1: client unique frontend/src/client.ts absent"
if [ "${#ECRANS[@]}" -gt 0 ]; then
  appels="$(grep -rnE '\bfetch\(|XMLHttpRequest|axios|new EventSource|new WebSocket|https?://' "${ECRANS[@]}" \
      --include='*.ts' --include='*.js' --include='*.mjs' --include='*.svelte' --include='*.astro' 2>/dev/null \
    | grep -v "$ROOT/frontend/src/genere/" | grep -v "$ROOT/frontend/src/client.ts:" \
    | grep -vE ':[0-9]+:[[:space:]]*(//|\*)' || true)"
  [ -z "$appels" ] || add "R1: appel réseau ou adresse écrite à la main hors du client unique : $(echo "$appels" | head -2 | sed "s|$ROOT/||" | cut -c1-120 | tr '\n' ' ')"
fi

# NF15 — aucun calcul ni aucune mise en forme d'un montant dans le code des écrans (story 4.6, NF-15
# mesure a ; G6) : dans frontend/src, hors du client généré, ni le champ `unites_mineures` (l'écran
# affiche `affiche` et ressaisit `saisie`, écrits par le service), ni `parseFloat`, `toFixed`,
# `toPrecision`, `Intl.NumberFormat`, `toLocaleString` : rouge. Commentaires exclus.
if [ "${#ECRANS[@]}" -gt 0 ]; then
  calculs="$(grep -rnE 'unites_mineures|parseFloat|\.toFixed\(|\.toPrecision\(|Intl\.NumberFormat|\.toLocaleString\(' "${ECRANS[@]}" \
      --include='*.ts' --include='*.js' --include='*.mjs' --include='*.svelte' --include='*.astro' 2>/dev/null \
    | grep -v "$ROOT/frontend/src/genere/" | grep -vE ':[0-9]+:[[:space:]]*(//|\*)' || true)"
  [ -z "$calculs" ] || add "NF15: calcul ou mise en forme d'un montant dans un écran : $(echo "$calculs" | head -2 | sed "s|$ROOT/||" | cut -c1-120 | tr '\n' ' ')"
fi

# X1 — aucune insertion de HTML brut dans un écran (S0.7) : `{@html`, `set:html`, `innerHTML`,
# `outerHTML`, `insertAdjacentHTML`, `document.write` : rouge (Svelte et Astro échappent le reste).
# T1 — les textes affichés des pages du produit (frontend/src : pages, gabarits, composants) viennent
# d'un catalogue par domaine (frontend/src/textes/), jamais du balisage : un texte écrit entre deux
# balises d'un .astro ou d'un .svelte : rouge.
if [ "${#ECRANS[@]}" -gt 0 ]; then
  brut="$(grep -rnE '\{@html|set:html|\.innerHTML|\.outerHTML|insertAdjacentHTML|document\.write' "${ECRANS[@]}" \
      --include='*.ts' --include='*.js' --include='*.mjs' --include='*.svelte' --include='*.astro' 2>/dev/null \
    | grep -vE ':[0-9]+:[[:space:]]*(//|\*)' || true)"
  [ -z "$brut" ] || add "X1: insertion de HTML brut dans un écran : $(echo "$brut" | head -2 | sed "s|$ROOT/||" | cut -c1-120 | tr '\n' ' ')"
fi
if [ -d "$ROOT/frontend/src" ]; then
  textes="$(find "$ROOT/frontend/src" \( -name '*.astro' -o -name '*.svelte' \) -not -path '*/genere/*' -print0 \
    | xargs -0 -r python3 -I -c '
import re, sys
for f in sys.argv[1:]:
    s = open(f, encoding="utf-8").read()
    s = re.sub(r"^---.*?^---", lambda m: "\n" * m.group(0).count("\n"), s, count=1, flags=re.S | re.M)
    s = re.sub(r"<(script|style)\b.*?</\1>", lambda m: "\n" * m.group(0).count("\n"), s, flags=re.S)
    s = re.sub(r"<!--.*?-->", lambda m: "\n" * m.group(0).count("\n"), s, flags=re.S)
    s = re.sub(r"\{[^{}]*\}", "", s)
    for m in re.finditer(r">([^<>]*)<", s):
        if re.search(r"[A-Za-zÀ-ÿ]{2,}", m.group(1)):
            print(f"{f}:{s.count(chr(10), 0, m.start()) + 1}: {m.group(1).strip()[:60]}")
' "$@" 2>/dev/null || true)"
  [ -z "$textes" ] || add "T1: texte écrit dans le balisage au lieu du catalogue : $(echo "$textes" | head -2 | sed "s|$ROOT/||" | tr '\n' ' ')"
fi

if [ "$fail" = 0 ]; then echo "verify: 🟢 tous les invariants sont verts."; else echo "verify: 🔴"; fi
exit "$fail"
