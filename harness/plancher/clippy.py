#!/usr/bin/env python3
"""Rapport clippy du plancher (plan de vulnérabilités § 2 ; architecture v0.9, E44 ; E77).

Lit la sortie `cargo clippy --message-format=json` (une ligne JSON par message) et écrit un rapport
signé : commit, date du commit, arbre modifié, version de l'outil, nombre d'avertissements par
lint, et la liste (fichier, ligne, lint, message). Les avertissements **ne bloquent pas** : ils se
trient en revue de jalon. Le code de sortie n'est ≠ 0 que si la sortie de clippy est illisible ou
vide (jamais un succès muet). Bibliothèque standard seule.

Usage : python3 -I harness/plancher/clippy.py <clippy.jsonl> <version> <commit> <date> <modifie> <sortie.json>
"""
import json
import sys
from collections import Counter


def main(args):
    if len(args) != 6:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    entree, version, commit, date, modifie, sortie = args
    avertissements, erreurs, lignes = [], [], 0
    vus = set()
    for brute in open(entree, encoding="utf-8"):
        brute = brute.strip()
        if not brute.startswith("{"):
            continue
        lignes += 1
        m = json.loads(brute)
        if m.get("reason") != "compiler-message":
            continue
        msg = m.get("message", {})
        niveau = msg.get("level")
        code = (msg.get("code") or {}).get("code") or ""
        spans = [s for s in msg.get("spans", []) if s.get("is_primary")] or msg.get("spans", [])
        lieu = spans[0] if spans else {}
        cle = (lieu.get("file_name"), lieu.get("line_start"), code, msg.get("message"))
        if cle in vus:  # une même ligne vue par deux cibles (lib et tests) : comptée une fois
            continue
        vus.add(cle)
        entree_ = {"fichier": lieu.get("file_name", ""), "ligne": lieu.get("line_start", 0),
                   "lint": code, "message": msg.get("message", "")}
        if niveau == "warning" and code:
            avertissements.append(entree_)
        elif niveau == "error":
            erreurs.append(entree_)
    if lignes == 0:
        print("clippy : sortie vide ou illisible", file=sys.stderr)
        return 1
    avertissements.sort(key=lambda a: (a["fichier"], a["ligne"], a["lint"]))
    rapport = {
        "outil": version,
        "commit": commit,
        "date": date,
        "arbre_modifie": modifie,
        "avertissements": len(avertissements),
        "erreurs": len(erreurs),
        "par_lint": dict(sorted(Counter(a["lint"] for a in avertissements).items(), key=lambda kv: (-kv[1], kv[0]))),
        "detail": avertissements,
        "detail_erreurs": erreurs,
    }
    open(sortie, "w", encoding="utf-8").write(json.dumps(rapport, ensure_ascii=False, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
