#!/usr/bin/env python3
"""Empreinte et rapport HOM1 du cœur homologable (S0.17 ; ADR-016, point 6 bis).

L'empreinte du cœur porte sur :
  - les **sources** des deux crates du cœur (`coeur/`, `coeur-adaptateurs/`) : manifestes, `src/`
    et journal des changements ; les fichiers de tests (`tests/`, `tests.rs`) n'entrent pas dans le
    programme et n'y sont pas ;
  - les **profils embarqués**, désignés par la liste `PROFILS_LIVRES` du catalogue (ni les
    fixtures, ni les valeurs attendues, ni la part d'exploitation) ;
  - les **dépendances figées** du cœur : leur fermeture lue dans `Cargo.lock` (nom, version,
    somme de contrôle), et non le verrou entier.
Le rapport (non bloquant tant qu'aucun profil livré n'est raccordé) dit la version, l'empreinte,
les dépendances, et les changements du cœur depuis la dernière étiquette `coeur-v*` ; sans
étiquette, il le dit et part du premier commit. Il est écrit dans `rapports/hom1/` (ignoré).

Usage : empreinte-coeur.py <racine> [--empreinte | --rapport | --controle]
  --empreinte : n'écrit que l'empreinte (64 caractères) ;
  --controle  : contrôle BLOQUANT des dépendances du cœur : chacune est une crate du cœur, ou une
                bibliothèque figée à une version exacte (« =x.y.z ») ; aucune dépendance par chemin
                hors du cœur (ferme E30) ; une ligne « ✗ » par défaut, code 1 ;
  --rapport   : écrit le rapport sur la sortie, et dans rapports/hom1/rapport.txt (défaut).
Code de sortie : 0 ; 2 si le cœur est illisible (ce n'est pas un rouge de HOM1, mais un défaut du
contrôle lui-même, que verify rapporte).
"""
import hashlib
import re
import subprocess
import sys
from pathlib import Path

RACINE = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
MODE = sys.argv[2] if len(sys.argv) > 2 else "--rapport"
CRATES = ("coeur", "coeur-adaptateurs")
PREFIXE_ETIQUETTE = "coeur-v"


def git(*args):
    r = subprocess.run(["git", "-C", str(RACINE), *args], capture_output=True, text=True)
    return r.returncode, r.stdout.strip()


def fichiers_suivis(dossier):
    code, sortie = git("ls-files", "-co", "--exclude-standard", "--", dossier)
    if code == 0:
        return [RACINE / f for f in sortie.splitlines() if (RACINE / f).is_file()]
    return [p for p in (RACINE / dossier).rglob("*") if p.is_file()]


def sources_du_coeur():
    retenus = []
    for c in CRATES:
        for p in fichiers_suivis(c):
            rel = p.relative_to(RACINE).as_posix()
            if "/tests/" in rel or p.name == "tests.rs" or "/target/" in rel:
                continue
            retenus.append(p)
    return sorted(retenus)


def profils_embarques():
    catalogue = (RACINE / "coeur-adaptateurs/src/catalogue.rs").read_text(encoding="utf-8")
    liste = re.search(r"pub const PROFILS_LIVRES[^=]*=\s*&\[(.*?)\];", catalogue, re.S)
    if not liste:
        raise SystemExit("HOM1: liste PROFILS_LIVRES introuvable")
    chemins = re.findall(r'include_str!\("\.\./\.\./([^"]+)"\)', liste.group(1))
    return sorted(RACINE / c for c in chemins)


def dependances_figees():
    """Fermeture des dépendances des crates du cœur, lue dans Cargo.lock."""
    verrou = (RACINE / "Cargo.lock").read_text(encoding="utf-8")
    paquets = {}
    for bloc in verrou.split("[[package]]")[1:]:
        nom = re.search(r'^name = "([^"]+)"', bloc, re.M)
        version = re.search(r'^version = "([^"]+)"', bloc, re.M)
        somme = re.search(r'^checksum = "([^"]+)"', bloc, re.M)
        deps = re.search(r"^dependencies = \[(.*?)\]", bloc, re.M | re.S)
        if nom:
            paquets.setdefault(nom.group(1), []).append({
                "version": version.group(1) if version else "?",
                "somme": somme.group(1) if somme else "",
                "deps": [d.split()[0] for d in re.findall(r'"([^"]+)"', deps.group(1))] if deps else [],
            })
    vus, file = set(), list(CRATES)
    resultat = []
    while file:
        n = file.pop()
        for p in paquets.get(n, []):
            for d in p["deps"]:
                if d not in vus and d not in CRATES:
                    vus.add(d)
                    file.append(d)
    for n in sorted(vus):
        for p in paquets.get(n, []):
            resultat.append(f"{n} {p['version']} {p['somme']}")
    return resultat


def version_du_coeur():
    versions = {}
    for c in CRATES:
        m = re.search(r'^version\s*=\s*"([^"]+)"', (RACINE / c / "Cargo.toml").read_text(encoding="utf-8"), re.M)
        versions[c] = m.group(1) if m else None
    journal = RACINE / "coeur/JOURNAL.md"
    tete = None
    if journal.exists():
        m = re.search(r"^## (\d+\.\d+\.\d+)", journal.read_text(encoding="utf-8"), re.M)
        tete = m.group(1) if m else None
    return versions, tete


def empreinte():
    h = hashlib.sha256()
    lignes = []
    for p in sources_du_coeur() + profils_embarques():
        rel = p.relative_to(RACINE).as_posix()
        lignes.append(f"fichier {rel} {hashlib.sha256(p.read_bytes()).hexdigest()}")
    lignes += [f"dependance {d}" for d in dependances_figees()]
    for l in sorted(lignes):
        h.update(l.encode("utf-8") + b"\n")
    return h.hexdigest(), lignes


def rapport():
    e, lignes = empreinte()
    versions, tete = version_du_coeur()
    deps = dependances_figees()
    out = [
        "HOM1 — rapport du cœur homologable (non bloquant : aucun profil livré n'est raccordé)",
        f"version : {', '.join(f'{c} {v}' for c, v in versions.items())} ; journal : {tete or 'absent'}",
        f"empreinte : {e}",
        f"fichiers : {sum(1 for l in lignes if l.startswith('fichier '))} (sources du cœur et profils embarqués : "
        + ", ".join(p.relative_to(RACINE).as_posix() for p in profils_embarques()) + ")",
        f"dépendances figées : {len(deps)}" + ("".join(f"\n  - {d}" for d in deps) if deps else " (bibliothèque standard seule)"),
    ]
    code, etiquette = git("describe", "--tags", "--abbrev=0", "--match", f"{PREFIXE_ETIQUETTE}*")
    chemins = list(CRATES) + [p.relative_to(RACINE).as_posix() for p in profils_embarques()]
    if code != 0 or not etiquette:
        code, premier = git("rev-list", "--max-parents=0", "HEAD")
        premier = premier.splitlines()[0] if premier else ""
        out.append(f"aucune étiquette {PREFIXE_ETIQUETTE}* : changements comptés depuis le premier commit ({premier[:12] or 'aucun commit'})")
        base = premier
        inclure_base = True
    else:
        out.append(f"dernière étiquette : {etiquette}")
        base = etiquette
        inclure_base = False
    if base:
        # depuis l'étiquette (exclue) ; sans étiquette, tout l'historique, premier commit compris
        plage = ["HEAD"] if inclure_base else [f"{base}..HEAD"]
        code, commits = git("log", "--oneline", *plage, "--", *chemins)
        liste = [c for c in commits.splitlines() if c]
        out.append(f"commits qui touchent le cœur : {len(liste)}" + "".join(f"\n  - {c}" for c in liste[:20]))
        code, modifies = git("status", "--porcelain", "--", *chemins)
        if modifies:
            out.append("modifications non commitées du cœur :" + "".join(f"\n  - {m}" for m in modifies.splitlines()))
    if len(set(versions.values())) != 1 or tete not in versions.values():
        out.append("attention : versions des crates du cœur et tête du journal différentes")
    return "\n".join(out)


def deps_du_manifeste(texte):
    """(nom, spécification) des dépendances hors dev d'un manifeste (sections et tables)."""
    deps, section = [], None
    for ligne in texte.splitlines():
        l = ligne.strip()
        if l.startswith("["):
            nom = l.strip("[]").replace('"', "").replace("'", "")
            section = nom if re.fullmatch(r"(target\..*\.)?(build-)?dependencies(\..+)?", nom) else None
            if section and re.search(r"dependencies\.(.+)$", section):
                deps.append((re.search(r"dependencies\.(.+)$", section).group(1), "table"))
                section = "table"
            continue
        if section and section != "table" and "=" in l and not l.startswith("#"):
            deps.append((l.split("=", 1)[0].strip().split(".")[0], l.split("=", 1)[1].strip()))
        elif section == "table" and deps and "=" in l:
            n, spec = deps[-1]
            deps[-1] = (n, (spec + " " + l) if spec != "table" else l)
    return deps


def controle():
    racine = (RACINE / "Cargo.toml").read_text(encoding="utf-8")
    espace = dict(deps_du_manifeste(racine.replace("[workspace.dependencies]", "[dependencies]")))
    defauts = []
    for c in CRATES:
        for nom, spec in deps_du_manifeste((RACINE / c / "Cargo.toml").read_text(encoding="utf-8")):
            if nom in CRATES:
                continue
            reelle = espace.get(nom, spec) if "workspace" in spec else spec
            if "path" in reelle:
                defauts.append(f"HOM1: {c} dépend de « {nom} » par chemin, hors du cœur")
            elif not re.search(r'(^|version\s*=\s*)"=\d+\.\d+\.\d+', reelle):
                defauts.append(f"HOM1: {c} : dépendance « {nom} » non figée à une version exacte (« =x.y.z »)")
    return defauts


def main():
    if MODE == "--controle":
        defauts = controle()
        for d in defauts:
            print(d)
        return 1 if defauts else 0
    try:
        if MODE == "--empreinte":
            print(empreinte()[0])
            return 0
        texte = rapport()
    except (OSError, SystemExit) as erreur:
        print(f"HOM1: cœur illisible : {erreur}")
        return 2
    print(texte)
    dossier = RACINE / "rapports/hom1"
    dossier.mkdir(parents=True, exist_ok=True)
    (dossier / "rapport.txt").write_text(texte + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
