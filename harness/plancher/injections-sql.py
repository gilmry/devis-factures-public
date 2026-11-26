#!/usr/bin/env python3
"""Analyse des injections SQL (plancher, plan de vulnérabilités § 2 ; architecture v0.9, E44).

Le projet écrit son SQL à la main (sqlx, ADR-006) : une requête doit être un **littéral**, les
valeurs passant par `.bind(...)`. Cette analyse relève, dans le code Rust (`src/` et `tests/` des
crates), ce qui s'écarte de cette forme :

  - `requete-non-litterale` : un appel `sqlx::query*` / `query_as*` / `query_scalar*` / `raw_sql`
    (ou `QueryBuilder`) dont le premier argument n'est pas un littéral de chaîne ;
  - `sql-construit` : un `format!`, une concaténation (`+`, `push_str`) ou un `concat!` qui porte un
    mot clé SQL (SELECT, INSERT, UPDATE, DELETE, ALTER, DROP, CREATE, GRANT, SET ROLE…).

Chaque relevé est classé :
  - `constante` : tout ce qui est interpolé est un nom en capitales (une constante du module, fixée à
    la compilation : liste de colonnes, clause commune), sans entrée de l'extérieur ;
  - `a-relire` : une variable est interpolée, ou l'argument n'est pas lisible ici : à relire à la main.
Les fichiers de test sont marqués (`test: true`) : ils ne sont pas dans le programme livré.

Rapport JSON sur la sortie standard (ou dans le fichier donné par --sortie). **Non bloquant** sur son
contenu (un rapport, trié en revue de jalon) ; le code de sortie n'est ≠ 0 que si l'analyse ne peut
pas se faire (racine absente, aucun fichier lu). Bibliothèque standard seule.

Usage : python3 -I harness/plancher/injections-sql.py <racine> [--sortie <fichier>]
"""
import json
import os
import re
import sys

CRATES = ["coeur", "coeur-adaptateurs", "domaine", "application", "adaptateurs", "http"]
APPEL = re.compile(r"\b(?:sqlx::)?(query|query_as|query_scalar|query_with|query_as_with|query_scalar_with|raw_sql)(?:::<[^>(]*>)?\s*\(")
BUILDER = re.compile(r"\bQueryBuilder\s*::\s*new\s*\(")
MOTS_SQL = re.compile(r"\b(SELECT|INSERT\s+INTO|UPDATE|DELETE\s+FROM|ALTER\s+TABLE|DROP\s+TABLE|CREATE\s+(?:TABLE|POLICY|INDEX|ROLE)|GRANT|REVOKE|SET\s+ROLE|SET\s+LOCAL|TRUNCATE)\b")
FORMAT = re.compile(r"\bformat!\s*\(")
CONCAT = re.compile(r"(\.push_str\s*\(|\bconcat!\s*\(|\"\s*\+\s*&?[A-Za-z_(]|[A-Za-z_)]\s*\+\s*&?\")")
INTERPOLE = re.compile(r"\{([^{}:]*)(?::[^{}]*)?\}")
LITTERAL = re.compile(r'\s*(?:&\s*)?(?:r#*)?"')


def sans_commentaires(texte):
    """Retire les commentaires `//` (hors chaînes) en gardant les lignes, pour les numéros."""
    sortie = []
    for ligne in texte.split("\n"):
        dans, i, coupe = False, 0, None
        while i < len(ligne):
            c = ligne[i]
            if c == '"' and (i == 0 or ligne[i - 1] != "\\"):
                dans = not dans
            elif not dans and ligne.startswith("//", i):
                coupe = i
                break
            i += 1
        sortie.append(ligne if coupe is None else ligne[:coupe])
    return "\n".join(sortie)


def argument(texte, debut):
    """Le premier argument d'un appel dont la parenthèse ouvrante est juste avant `debut`."""
    profondeur, i, dans = 0, debut, False
    while i < len(texte):
        c = texte[i]
        if c == '"' and texte[i - 1] != "\\":
            dans = not dans
        elif not dans:
            if c in "([{":
                profondeur += 1
            elif c in ")]}":
                if profondeur == 0:
                    return texte[debut:i]
                profondeur -= 1
            elif c == "," and profondeur == 0:
                return texte[debut:i]
        i += 1
    return texte[debut:]


def classer(extrait):
    noms = [n.strip() for n in INTERPOLE.findall(extrait) if n.strip()]
    if noms and all(re.fullmatch(r"[A-Z][A-Z0-9_]*", n) for n in noms):
        return "constante", noms
    return "a-relire", noms


def analyser(racine):
    releves, lus = [], 0
    for crate in CRATES:
        base = os.path.join(racine, crate)
        for dossier in ("src", "tests"):
            d = os.path.join(base, dossier)
            for chemin, _, fichiers in os.walk(d):
                for f in sorted(fichiers):
                    if not f.endswith(".rs"):
                        continue
                    p = os.path.join(chemin, f)
                    rel = os.path.relpath(p, racine)
                    texte = sans_commentaires(open(p, encoding="utf-8").read())
                    lus += 1
                    # Un module de test en fin de fichier (`#[cfg(test)]`) n'entre pas dans le programme.
                    debut_tests = texte.find("#[cfg(test)]")
                    est_test = lambda pos: dossier == "tests" or (debut_tests >= 0 and pos > debut_tests)
                    vus = set()
                    for m in list(APPEL.finditer(texte)) + list(BUILDER.finditer(texte)):
                        arg = argument(texte, m.end())
                        if LITTERAL.match(arg) and not FORMAT.search(arg):
                            continue
                        ligne = texte.count("\n", 0, m.start()) + 1
                        classe, noms = classer(arg)
                        if not FORMAT.search(arg) and not INTERPOLE.search(arg):
                            classe = "a-relire"
                        vus.add(ligne)
                        releves.append({"fichier": rel, "ligne": ligne, "regle": "requete-non-litterale",
                                        "classe": classe, "interpoles": noms, "test": est_test(m.start()),
                                        "extrait": " ".join(arg.split())[:160]})
                    for m in list(FORMAT.finditer(texte)) + list(CONCAT.finditer(texte)):
                        fin = texte.find("\n", m.end())
                        arg = argument(texte, m.end()) if m.group(0).endswith("(") else texte[m.start():fin]
                        if not MOTS_SQL.search(arg):
                            continue
                        ligne = texte.count("\n", 0, m.start()) + 1
                        if ligne in vus:
                            continue
                        classe, noms = classer(arg)
                        releves.append({"fichier": rel, "ligne": ligne, "regle": "sql-construit",
                                        "classe": classe, "interpoles": noms, "test": est_test(m.start()),
                                        "extrait": " ".join(arg.split())[:160]})
    releves.sort(key=lambda r: (r["fichier"], r["ligne"]))
    return releves, lus


def main(args):
    if not args or args[0].startswith("-"):
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    racine, sortie = args[0], None
    if "--sortie" in args:
        sortie = args[args.index("--sortie") + 1]
    if not os.path.isdir(racine):
        print(f"injections SQL : racine absente : {racine}", file=sys.stderr)
        return 1
    releves, lus = analyser(racine)
    if lus == 0:
        print("injections SQL : aucun fichier Rust lu (jamais un succès muet)", file=sys.stderr)
        return 1
    livres = [r for r in releves if not r["test"]]
    rapport = {
        "outil": "injections-sql.py 1",
        "fichiers_lus": lus,
        "releves": len(releves),
        "programme_livre": {
            "constante": sum(r["classe"] == "constante" for r in livres),
            "a_relire": sum(r["classe"] == "a-relire" for r in livres),
        },
        "tests": sum(r["test"] for r in releves),
        "detail": releves,
    }
    texte = json.dumps(rapport, ensure_ascii=False, indent=2) + "\n"
    if sortie:
        open(sortie, "w", encoding="utf-8").write(texte)
    else:
        sys.stdout.write(texte)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
