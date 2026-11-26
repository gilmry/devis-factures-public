#!/usr/bin/env python3
"""TI1 — termes interdits (story 6.14 ; FR-072, part « termes interdits » ; ADR-016, point 6).

Le service n'écrit jamais, nulle part, qu'il est certifié, homologué, ni que les documents sont
conformes. Cherche chaque terme de `profils/termes-interdits.txt` dans ce que le service écrit :

- le catalogue des textes des écrans et les écrans eux-mêmes (`frontend/src/**/*.{ts,svelte,astro}`,
  hors du client généré, lu par le contrat ; commentaires retirés) ;
- les gabarits des documents et des courriels, les messages : les chaînes du code du programme
  (`domaine`, `application`, `adaptateurs`, `http`, `coeur`, `coeur-adaptateurs` : `src/`, hors des
  tests ; commentaires retirés, seules les chaînes littérales sont lues), et les gabarits typst des
  documents (`*.typ` de ces crates, tout leur texte, commentaires retirés : fusion de V8 et V9) ;
- le contrat (`openapi/api.json`, toutes ses chaînes) et le schéma de la copie des données
  (`openapi/copie.schema.json`, story 1.5) ;
- les textes du produit rangés dans les profils (valeurs de P12, profils livrés et fixtures).

Les pièces reprises de Carnet sont dans ces dossiers : elles sont lues comme le reste. `docs/` et
`prototype/` ne sont pas lus. Le texte est plié (minuscules, sans accents, apostrophe droite) ; les
locutions de `profils/termes-interdits.exceptions.txt` (l'absence de certification dite, « non
certifiée ») en sont retirées avant la recherche. Liste vide ou absente : échec (le contrôle ne passe
jamais à vide). Aucune variable d'environnement ne le règle. Sortie : une ligne par terme trouvé,
« fichier:ligne : terme interdit « … » » ; code 1 si au moins une, 0 sinon.
"""
import json
import re
import sys
import tomllib
import unicodedata
from pathlib import Path

CRATES = ["domaine", "application", "adaptateurs", "http", "coeur", "coeur-adaptateurs"]


def plier(t: str) -> str:
    t = unicodedata.normalize("NFD", t.replace("’", "'").replace("ʼ", "'"))
    return "".join(c for c in t if not unicodedata.combining(c)).lower()


def liste(chemin: Path) -> list[str]:
    if not chemin.is_file():
        return []
    return [plier(l.strip()) for l in chemin.read_text(encoding="utf-8").splitlines() if l.strip() and not l.lstrip().startswith("#")]


def chaines_rust(source: str):
    """(ligne, texte) de chaque chaîne littérale d'un source Rust, commentaires sautés."""
    i, n, ligne = 0, len(source), 1
    while i < n:
        c = source[i]
        if c == "\n":
            ligne += 1
            i += 1
        elif source.startswith("//", i):
            while i < n and source[i] != "\n":
                i += 1
        elif source.startswith("/*", i):
            prof = 0
            while i < n:
                if source.startswith("/*", i):
                    prof += 1
                    i += 2
                elif source.startswith("*/", i):
                    prof -= 1
                    i += 2
                    if prof == 0:
                        break
                else:
                    ligne += source[i] == "\n"
                    i += 1
        elif c == "'":
            m = re.match(r"'(\\.|\\u\{[0-9a-fA-F]+\}|[^\\'])'", source[i:])
            i += m.end() if m else 1
        elif re.match(r"b?r#*\"", source[i:]) and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            m = re.match(r"b?r(#*)\"", source[i:])
            fin = '"' + m.group(1)
            debut = i + m.end()
            j = source.find(fin, debut)
            j = n if j < 0 else j
            yield ligne, source[debut:j]
            ligne += source.count("\n", i, j)
            i = j + len(fin)
        elif c == '"':
            j = i + 1
            while j < n and source[j] != '"':
                j += 2 if source[j] == "\\" else 1
            yield ligne, source[i + 1 : j]
            ligne += source.count("\n", i, j)
            i = j + 1
        else:
            i += 1


def sans_commentaires_ts(source: str):
    """(ligne, texte) d'un source TypeScript, commentaires de ligne et de bloc retirés (grossier :
    `//` dans une chaîne d'adresse est gardé quand il suit `:`)."""
    source = re.sub(r"/\*.*?\*/|<!--.*?-->", lambda m: "\n" * m.group(0).count("\n"), source, flags=re.S)
    for k, l in enumerate(source.splitlines(), 1):
        yield k, re.sub(r"(?<!:)//.*$", "", l)


def textes_p12(chemin: Path):
    try:
        doc = tomllib.loads(chemin.read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, UnicodeDecodeError):
        return
    lignes = chemin.read_text(encoding="utf-8").splitlines()

    def feuilles(v):
        if isinstance(v, str):
            yield v
        elif isinstance(v, dict):
            for x in v.values():
                yield from feuilles(x)
        elif isinstance(v, list):
            for x in v:
                yield from feuilles(x)

    for val in doc.get("valeurs", []):
        if val.get("parametre") != "P12":
            continue
        for t in feuilles(val.get("valeur")):
            premier = t.splitlines()[0] if t else t
            k = next((k for k, l in enumerate(lignes, 1) if premier and premier in l), 0)
            yield k, t


def pieces(racine: Path):
    """(chemin relatif, [(ligne, texte)]) de tout ce que le service écrit."""
    front = racine / "frontend/src"
    if front.is_dir():
        for f in sorted(p for p in front.rglob("*") if p.suffix in (".ts", ".svelte", ".astro") and "genere" not in p.relative_to(front).parts):
            yield f, list(sans_commentaires_ts(f.read_text(encoding="utf-8")))
    for c in CRATES:
        src = racine / c / "src"
        if not src.is_dir():
            continue
        for f in sorted(src.rglob("*.rs")):
            r = f.relative_to(racine).as_posix()
            if "/tests/" in r or f.name == "tests.rs":
                continue
            yield f, list(chaines_rust(f.read_text(encoding="utf-8")))
        # Les gabarits des documents (typst, rendu de 5.1, embarqués par `include_str!`) : tout leur
        # texte, commentaires retirés (même syntaxe que TypeScript), comme le lit FIS1.
        for f in sorted((racine / c).rglob("*.typ")):
            r = f.relative_to(racine).as_posix()
            if "/tests/" in r or "/target/" in r:
                continue
            yield f, list(sans_commentaires_ts(f.read_text(encoding="utf-8")))
    for nom in ("openapi/api.json", "openapi/copie.schema.json", "openapi/export-comptable.colonnes.json", "openapi/documents-conserves.schema.json"):
        api = racine / nom
        if api.is_file():
            lignes = api.read_text(encoding="utf-8").splitlines()
            yield api, [(k, l) for k, l in enumerate(lignes, 1)]
    for f in sorted(list((racine / "profils").glob("*.toml")) + list((racine / "profils/fixtures").glob("*.toml"))):
        if f.name.endswith(".attendus.toml"):
            continue
        yield f, list(textes_p12(f))


def controler(racine: Path) -> list[str]:
    termes = liste(racine / "profils/termes-interdits.txt")
    if not termes:
        return ["TI1: liste des termes interdits vide ou absente (profils/termes-interdits.txt) : le contrôle ne passe pas à vide"]
    exceptions = liste(racine / "profils/termes-interdits.exceptions.txt")
    motif = re.compile(r"(?<![a-z0-9])(" + "|".join(re.escape(t) for t in sorted(termes, key=len, reverse=True)) + r")(?![a-z0-9])")
    retirer = [re.compile(r"(?<![a-z0-9])" + re.escape(e) + r"(?![a-z0-9])") for e in sorted(exceptions, key=len, reverse=True)]
    trouves = []
    for f, morceaux in pieces(racine):
        for ligne, texte in morceaux:
            t = plier(texte)
            for r in retirer:
                t = r.sub(" ", t)
            for m in motif.finditer(t):
                trouves.append(f"TI1: {f.relative_to(racine).as_posix()}:{ligne} : terme interdit « {m.group(1)} »")
    return trouves


def main() -> int:
    racine = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    trouves = controler(racine)
    for t in trouves:
        print(t)
    return 1 if trouves else 0


if __name__ == "__main__":
    sys.exit(main())
