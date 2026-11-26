#!/usr/bin/env python3
"""Exceptions d'audit des dépendances Rust (décision T13, 2026-11-20).

Lit `harness/plancher/exceptions-audit.toml` : chaque exception porte un identifiant d'avis
(`RUSTSEC-…`), un motif, une date de pose et une échéance. Écrit sur la sortie les options
`--ignore <id>` que `cargo audit` reçoit ; une exception échue (échéance passée), sans motif ou
mal formée fait échouer (code 1), nommée : une exception ne se prolonge pas en silence.

Usage : exceptions-audit.py <fichier.toml> [--aujourdhui AAAA-MM-JJ]
"""
import datetime
import re
import sys
import tomllib


def main(argv):
    if len(argv) < 2:
        print("usage : exceptions-audit.py <fichier.toml> [--aujourdhui AAAA-MM-JJ]", file=sys.stderr)
        return 2
    jour = datetime.date.today()
    if "--aujourdhui" in argv:
        jour = datetime.date.fromisoformat(argv[argv.index("--aujourdhui") + 1])
    with open(argv[1], "rb") as f:
        donnees = tomllib.load(f)
    fautes, options = [], []
    for e in donnees.get("exception", []):
        ident = str(e.get("id", ""))
        if not re.fullmatch(r"RUSTSEC-\d{4}-\d{4}", ident):
            fautes.append(f"identifiant d'avis mal formé : {ident!r}")
            continue
        if not str(e.get("motif", "")).strip():
            fautes.append(f"{ident} : sans motif")
        try:
            pose = datetime.date.fromisoformat(str(e.get("pose_le")))
            echeance = datetime.date.fromisoformat(str(e.get("echeance")))
        except ValueError:
            fautes.append(f"{ident} : date de pose ou échéance illisible")
            continue
        if echeance < pose:
            fautes.append(f"{ident} : échéance avant la pose")
        elif echeance < jour:
            fautes.append(f"{ident} : exception échue le {echeance} (à réexaminer : retirer la dépendance, ou reposer l'exception, datée et motivée)")
        options += ["--ignore", ident]
    for f in fautes:
        print(f, file=sys.stderr)
    print(" ".join(options))
    return 1 if fautes else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
