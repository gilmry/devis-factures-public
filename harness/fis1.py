#!/usr/bin/env python3
"""Garde FIS1, contrôles lexical et structurel (S0.18 ; ADR-016, point 8), appelée par
`harness/verify.sh`. Aucune valeur propre à un pays hors d'un profil.

Lexical : un lexique TIRÉ DES PROFILS (profils/*.toml et profils/fixtures/*.toml : codes et sigles
de monnaie, noms d'identifiants, libellés de mentions et de prélèvements, codes du dispositif de
plus d'une lettre, noms de dispositifs et de pays), complété de la courte liste `A_LA_MAIN`, est
cherché dans le domaine, l'application, les adaptateurs, la couche HTTP, les migrations, la spec du
contrat et les sources des écrans. `prototype/`, `docs/`, `profils/` (profils et jeux d'essai) et le
cœur (qui lit les profils) ne sont pas lus. Sans casse, sur des mots entiers ; les termes de deux
caractères (codes) se cherchent en majuscules seulement (« et », « fa » sont des mots) ; les codes
d'une lettre ne se cherchent pas (le contrôle structurel interdit la liste fermée).

Structurel : aucune construction de `Monnaie` ou de `Taux` dans le cœur hors du chargement d'un
profil (`coeur/src/profil/`) et des tests ; aucune valeur par défaut ni contrainte chiffrée sur une
colonne de montant, de monnaie ou de taux dans les migrations ; aucune liste fermée (`enum`) de
monnaies, de taux, de codes du dispositif ou de types de documents d'un pays dans le contrat ; aucun
profil de fixture dans le catalogue livré.

S0.21 : la **part d'exploitation** (`profils/*.exploitation.toml`, `profils/fixtures/*.exploitation.toml`)
entre au lexique (le délai E1 en heures : « N heures », « N h ») ; et, structurel, aucune ligne du
champ qui parle d'un délai, d'un avertissement ou d'une violation ne porte le nombre d'heures de E1
(ni ce délai en secondes) : aucun délai d'avertissement n'est écrit dans le code (story 8.1).

Aucune variable d'environnement n'est lue : le contrôle ne se désactive pas.
Sortie : une ligne « FIS1: … » par défaut, et le code 1 ; rien et 0 si tout est vert.
Usage : fis1.py <racine du dépôt> [--lexique]   (--lexique : affiche le lexique, pour relecture)
"""
import json
import re
import sys
import tomllib
from pathlib import Path

RACINE = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
DEFAUTS = []

# Courte liste tenue à la main : ce que les profils disent en texte libre, pas en valeur.
A_LA_MAIN = ["CFA", "FCFA", "CGI", "DGI", "SECeF", "e-MCF", "MCF", "OHADA"]

# Où chercher (ADR-016, point 8) ; le code porté de Carnet y est, à sa place dans l'hexagone.
CHAMP = ["domaine", "application", "adaptateurs", "http", "database/migrations", "openapi/api.json",
         "openapi/copie.schema.json", "openapi/export-comptable.colonnes.json", "openapi/documents-conserves.schema.json", "frontend/src"]
# copie.schema.json : schéma de la copie (1.5) ; export-comptable.colonnes.json : colonnes de l'export (7.5)
EXTENSIONS = {".rs", ".sql", ".json", ".ts", ".js", ".mjs", ".svelte", ".astro", ".css", ".html", ".toml", ".typ"}  # .typ : gabarits des documents (5.1)
COLONNES_D_ARGENT = re.compile(r"montant|monnaie|devise|taux|prix|total|taxe|tva|remise|solde", re.I)


def defaut(message):
    DEFAUTS.append(message)


def profils():
    fichiers = sorted((RACINE / "profils").glob("*.toml")) + sorted((RACINE / "profils/fixtures").glob("*.toml"))
    lus = []
    for f in fichiers:
        if f.name.endswith((".attendus.toml", ".exploitation.toml")):
            continue
        try:
            lus.append((f, tomllib.loads(f.read_text(encoding="utf-8"))))
        except (tomllib.TOMLDecodeError, OSError) as e:
            defaut(f"FIS1: profil illisible {f.relative_to(RACINE)} : {e}")
    return lus


def parts_exploitation():
    """Les parts d'exploitation (S0.21) : (fichier, contenu) ; illisible : un défaut."""
    fichiers = sorted((RACINE / "profils").glob("*.exploitation.toml")) + sorted((RACINE / "profils/fixtures").glob("*.exploitation.toml"))
    lus = []
    for f in fichiers:
        try:
            lus.append((f, tomllib.loads(f.read_text(encoding="utf-8"))))
        except (tomllib.TOMLDecodeError, OSError) as e:
            defaut(f"FIS1: part d'exploitation illisible {f.relative_to(RACINE)} : {e}")
    return lus


def delais_e1(parts):
    """Les délais E1 en heures écrits dans les parts d'exploitation."""
    heures = set()
    for _, d in parts:
        for v in d.get("valeurs") or []:
            h = (v.get("valeur") or {}).get("heures") if isinstance(v.get("valeur"), dict) else None
            if v.get("parametre") == "E1" and isinstance(h, int) and not isinstance(h, bool):
                heures.add(h)
    return sorted(heures)


def termes_de_nom(nom):
    """Un nom (identifiant, mention, prélèvement) : la phrase entière si elle a deux mots ou plus,
    et chaque sigle en majuscules qu'elle contient (« Numéro de TVA » : la phrase et « TVA »).
    Un mot seul en minuscules (« Adresse ») n'est pas propre à un pays : il n'est pas retenu."""
    nom = nom.strip()
    termes = set(re.findall(r"\b[A-Z][A-Z0-9]{1,}(?:/[A-Z0-9]+)?\b", nom))
    if len(nom.split()) >= 2:
        termes.add(nom)
    return termes


def lexique(lus):
    termes = set(A_LA_MAIN)
    for _, d in lus:
        p = d.get("profil", {})
        if p.get("code"):
            termes.add(str(p["code"]))
        if p.get("nom"):
            termes.add(re.sub(r"\s*\(.*?\)", "", str(p["nom"])).strip())  # « France (fixture) » → France
        for v in d.get("valeurs") or []:
            par, cle, val = v.get("parametre"), v.get("cle"), v.get("valeur") or {}
            if not isinstance(val, dict):
                continue
            if par == "P1":
                for k in ("code", "sigle"):
                    if val.get(k):
                        termes.add(str(val[k]))
            if par in ("P5", "P6") and cle == "identifiant" and val.get("nom"):
                termes |= termes_de_nom(str(val["nom"]))
            if val.get("mention") and val["mention"] not in ("aucune", "aucun"):
                termes |= termes_de_nom(str(val["mention"]))
            if par == "P9" and val.get("libelle"):
                termes |= termes_de_nom(str(val["libelle"]))
            if par == "P4" and cle == "code_dispositif" and val.get("code"):
                termes.add(str(val["code"]))
            if par == "P7" and cle == "codes_dispositif_types":
                termes |= {str(x) for x in val.values()}
            if par == "P12" and cle == "types_concernes":
                termes |= {str(x) for x in val.get("codes") or []}
            if par == "P12" and cle == "mode":
                termes |= {str(x) for x in val.get("voies") or []}
            if par == "P14" and val.get("nom"):
                termes.add(str(val["nom"]))
    # S0.21 : le délai E1 de la part d'exploitation.
    for h in delais_e1(parts_exploitation()):
        termes |= {f"{h} heures", f"{h} h"}
    # Les codes d'une lettre ne se cherchent pas par motif (ADR-016, point 8).
    return sorted(t for t in termes if len(t) >= 2)


def motif(terme):
    corps = r"[\s_-]+".join(re.escape(m) for m in re.split(r"[\s_-]+", terme))
    if len(terme) <= 2:
        # Majuscules seulement ; « FR-004 », « NF-12 » sont des exigences du PRD, pas des pays.
        return re.compile(rf"(?<![A-Za-z0-9]){corps}(?![A-Za-z0-9]|-\d)")
    return re.compile(rf"(?<![\w]){corps}(?![\w])", re.I)


def fichiers_du_champ():
    for c in CHAMP:
        p = RACINE / c
        if p.is_file():
            yield p
        elif p.is_dir():
            for f in sorted(p.rglob("*")):
                if f.is_file() and f.suffix in EXTENSIONS and "node_modules" not in f.parts and "dist" not in f.parts:
                    yield f


def controle_lexical(termes):
    motifs = [(t, motif(t)) for t in termes]
    for f in fichiers_du_champ():
        try:
            texte = f.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for n, ligne in enumerate(texte.splitlines(), 1):
            for t, m in motifs:
                if m.search(ligne):
                    defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : terme propre à un pays « {t} »")


def sans_tests(texte):
    """Blanchit le module de tests en ligne d'un fichier Rust (`#[cfg(test)] mod x { … }`, en fin de
    fichier par convention), numéros de ligne gardés ; une déclaration `#[cfg(test)] mod x;` (tests
    dans un autre fichier, lui-même écarté) ne retire rien d'autre qu'elle."""
    m = re.search(r"#\[cfg\(test\)\]\s*mod\s+\w+\s*\{", texte)
    return texte if not m else texte[:m.start()] + "\n" * texte[m.start():].count("\n")


def controle_structurel(termes, lus):
    # 1. Monnaie et Taux construits seulement au chargement d'un profil et dans les tests.
    coeur = RACINE / "coeur/src"
    # Un appel de fonction associée (`Taux::depuis_profil(…)`) ou un littéral de structure
    # (`= Taux { … }`) ; pas un type en position de type (`-> &Monnaie {`).
    construction = re.compile(r"\b(Monnaie|Taux)\s*::\s*\w+\s*\(|(?:[=(,]|=>|return)\s*(Monnaie|Taux)\s*\{")
    for f in sorted(coeur.rglob("*.rs")) if coeur.is_dir() else []:
        rel = f.relative_to(RACINE)
        # Les deux types définissent leur constructeur (pub(crate)) dans leur propre module.
        if "profil" in f.relative_to(coeur).parts or f.name == "tests.rs" or rel.as_posix() in (
                "coeur/src/commun/monnaie.rs", "coeur/src/commun/taux.rs"):
            continue
        texte = sans_tests(f.read_text(encoding="utf-8"))
        for n, ligne in enumerate(texte.splitlines(), 1):
            if construction.search(ligne) and not re.match(r"\s*(//|pub struct|struct|impl)", ligne):
                defaut(f"FIS1: {rel}:{n} : `Monnaie` ou `Taux` construit hors du chargement d'un profil")
    for c in ("domaine", "application", "adaptateurs", "http"):
        for f in sorted((RACINE / c).rglob("*.rs")) if (RACINE / c).is_dir() else []:
            texte = sans_tests(f.read_text(encoding="utf-8"))
            for n, ligne in enumerate(texte.splitlines(), 1):
                if construction.search(ligne):
                    defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : `Monnaie` ou `Taux` construit hors du cœur")
    # 2. Migrations : ni valeur par défaut ni contrainte chiffrée sur une colonne d'argent ou de taux.
    for f in sorted((RACINE / "database/migrations").rglob("*.up.sql")):
        texte = re.sub(r"--[^\n]*", "", f.read_text(encoding="utf-8"))
        for n, ligne in enumerate(texte.splitlines(), 1):
            m = re.match(r"\s*(?:ALTER\s+TABLE\s+\S+\s+(?:ADD|ALTER)\s+(?:COLUMN\s+)?)?\"?(\w+)\"?\s+(.*)", ligne, re.I)
            if not m or not COLONNES_D_ARGENT.search(m.group(1)):
                continue
            reste = m.group(2)
            if re.search(r"\bDEFAULT\b\s*(?:'[^']*'|[-+]?\d)", reste, re.I) or re.search(r"\bCHECK\b[^\n]*\d", reste, re.I):
                defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : valeur par défaut ou contrainte chiffrée sur « {m.group(1)} »")
        for m in re.finditer(r"CHECK\s*\(([^;]*?)\)", texte, re.I | re.S):
            if COLONNES_D_ARGENT.search(m.group(1)) and re.search(r"\d", m.group(1)):
                defaut(f"FIS1: {f.relative_to(RACINE)} : contrainte chiffrée sur une colonne d'argent ou de taux : « {m.group(0)[:60]} »")
    # 2 bis. Migrations : aucune durée (de conservation ou autre) écrite en dur (S0.19 ; ADR-017,
    #        point 4) : ni défaut ni contrainte chiffrée sur une colonne de durée ou d'échéance, ni
    #        intervalle littéral chiffré. La durée est une donnée figée sur chaque ligne.
    for f in sorted((RACINE / "database/migrations").rglob("*.up.sql")):
        texte = re.sub(r"--[^\n]*", "", f.read_text(encoding="utf-8"))
        for n, ligne in enumerate(texte.splitlines(), 1):
            # Une colonne de durée (où qu'elle soit sur la ligne) suivie d'un défaut ou d'une contrainte chiffrés.
            m = re.search(r"\b(\w*(?:conservation|echeance|duree|delai)\w*)\s+[^,;]*?\b(?:DEFAULT\s*(?:'[^']*\d|[-+]?\d)|CHECK\b[^,;]*\d)", ligne, re.I)
            if m:
                defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : valeur par défaut ou contrainte chiffrée sur la durée « {m.group(1)} »")
            if re.search(r"\bINTERVAL\s*'[^']*\d|\bmake_interval\s*\([^)]*=>\s*\d|\d+\s*\*\s*INTERVAL\b", ligne, re.I):
                defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : durée écrite dans une migration (une durée est une donnée du profil)")
    # 2 ter. S0.21 : aucun délai d'avertissement d'une violation écrit dans le code (8.1 le lit de E1).
    delais = delais_e1(parts_exploitation())
    if delais:
        nombres = re.compile(r"(?<![\w.])(" + "|".join(str(n) for h in delais for n in (h, h * 3600)) + r")(?![\w.])")
        sujet = re.compile(r"d[ée]lai|avertiss|violation", re.I)
        for f in fichiers_du_champ():
            try:
                texte = f.read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError):
                continue
            for n, ligne in enumerate(texte.splitlines(), 1):
                if sujet.search(ligne) and nombres.search(ligne):
                    defaut(f"FIS1: {f.relative_to(RACINE)}:{n} : délai d'avertissement écrit dans le code (il se lit de E1, part d'exploitation)")
    # 3. Contrat : aucune liste fermée de valeurs d'un pays.
    pays = set(termes)
    for _, d in lus:
        for v in d.get("valeurs") or []:
            val = v.get("valeur") or {}
            if isinstance(val, dict):
                if v.get("parametre") == "P4" and v.get("cle") == "code_dispositif" and val.get("code"):
                    pays.add(str(val["code"]))  # codes d'une lettre : ici, oui
                if val.get("taux"):
                    pays.add(str(val["taux"]))
    # Le contrat, et le schéma de la copie des données (story 1.5) : aucune liste fermée d'un pays.
    for nom in ("openapi/api.json", "openapi/copie.schema.json", "openapi/export-comptable.colonnes.json", "openapi/documents-conserves.schema.json"):
        spec = RACINE / nom
        if not spec.is_file():
            continue
        try:
            doc = json.loads(spec.read_text(encoding="utf-8"))
        except json.JSONDecodeError as e:
            defaut(f"FIS1: {nom} illisible : {e}")
            doc = {}
        def parcourir(x, chemin, nom=nom):
            if isinstance(x, dict):
                if isinstance(x.get("enum"), list):
                    fermes = sorted({str(e) for e in x["enum"]} & pays, key=str)
                    if fermes:
                        defaut(f"FIS1: {nom} {chemin} : liste fermée de valeurs d'un pays ({', '.join(fermes)})")
                for k, v in x.items():
                    parcourir(v, f"{chemin}/{k}")
            elif isinstance(x, list):
                for i, v in enumerate(x):
                    parcourir(v, f"{chemin}/{i}")
        parcourir(doc, "")
    # 4. Catalogue livré sans fixture.
    cat = RACINE / "coeur-adaptateurs/src/catalogue.rs"
    texte = cat.read_text(encoding="utf-8") if cat.is_file() else ""
    liste = re.search(r"pub const PROFILS_LIVRES[^=]*=\s*&\[(.*?)\];", texte, re.S)
    if not liste:
        defaut("FIS1: catalogue livré illisible (PROFILS_LIVRES, coeur-adaptateurs/src/catalogue.rs)")
    elif "fixtures/" in liste.group(1):
        defaut("FIS1: le catalogue livré contient un profil de fixture")


def main():
    lus = profils()
    termes = lexique(lus)
    if "--lexique" in sys.argv[2:]:
        print("\n".join(termes))
        return 0
    if not lus or len(termes) <= len(A_LA_MAIN):
        defaut("FIS1: lexique vide (aucun profil lu dans profils/) : le contrôle ne peut pas passer")
    else:
        controle_lexical(termes)
    controle_structurel(termes, lus)
    for d in DEFAUTS:
        print(d)
    return 1 if DEFAUTS else 0


if __name__ == "__main__":
    sys.exit(main())
