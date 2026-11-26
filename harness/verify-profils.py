#!/usr/bin/env python3
"""Contrôles des profils (S0.15), appelés par `harness/verify.sh` (contrôle PRF1).

Second lecteur, indépendant de celui du cœur (`tomllib`, bibliothèque standard de Python) :
  1. forme de chaque valeur (ADR-016, point 5), mêmes règles que `coeur::profil` ;
  2. chaque cellule « État » distincte des tables des points 10 et 11 de l'ADR-016 (hors lignes
     E1, contrôlées par S0.21) trouve sa ligne dans la table de correspondance du point 5, et en a
     la forme : chaque sous-valeur commence par un fragment (`forme_de_cellule`) ;
  3. chaque valeur nomme ses fragments (`etat_adr`), qui existent dans cette table, et porte
     l'origine, la confiance et la nature de source que ces lignes lui donnent ;
  4. la fixture n'est pas dans le catalogue livré ;
  5. un profil publié (suivi par git) ne change pas sans une nouvelle révision ;
  6. (S0.21) la **part d'exploitation** de chaque profil (`<code>.exploitation.toml`, obligatoire),
     dans la même forme de valeur, contre son schéma (`SCHEMA` de `adaptateurs/src/exploitation.rs`,
     hors du cœur) ; les cellules « État » des lignes E1 des points 10 et 11 et leurs fragments ;
     aucune fixture dans les parts livrées ; révision d'une part publiée ; E1 en heures entières.
Sortie : une ligne « ✗ … » par défaut, et le code 1 ; rien et 0 si tout est vert.
Usage : verify-profils.py <racine du dépôt>
"""
import re
import subprocess
import sys
import tomllib
from datetime import date
from pathlib import Path

RACINE = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
ADR = RACINE / "docs/adr/ADR-016-socle-et-profils-par-pays.md"
SCHEMA = RACINE / "coeur/src/profil/schema.rs"
CATALOGUE = RACINE / "coeur-adaptateurs/src/catalogue.rs"
EXPLOITATION = RACINE / "adaptateurs/src/exploitation.rs"
DEFAUTS = []


def defaut(message):
    DEFAUTS.append(message)


ORIGINES = {"source", "choix", "defaut_du_socle", "produit"}
CONFIANCES = {"etabli", "recoupe", "non_renseigne"}
NATURES = {"texte_2026", "texte_anterieur", "support", "usage", "referentiel", "extrait", "norme"}


def lire_schema():
    """Les paramètres et leurs clés, lus dans la table `CLES` du cœur (une seule source)."""
    texte = SCHEMA.read_text(encoding="utf-8")
    cles = {p: re.findall(r'"([a-z0-9_]+)"', liste)
            for p, liste in re.findall(r'\("(P\d+)",\s*&\[(.*?)\]\)', texte, re.S)}
    champs_bloc = re.search(r"pub const CHAMPS: &\[&str\] = &\[(.*?)\];", texte, re.S)
    champs = set(re.findall(r'"([a-z_]+)"', champs_bloc.group(1))) if champs_bloc else set()
    if not cles or not champs:
        defaut(f"PRF1: schéma des profils illisible : {SCHEMA.relative_to(RACINE)}")
    return cles, champs


def est_date(texte):
    try:
        return isinstance(texte, str) and len(texte) == 10 and date.fromisoformat(texte) is not None
    except ValueError:
        return False


def lire_schema_exploitation():
    """Le schéma de la part d'exploitation, lu dans l'adaptateur qui la lit (hors du cœur)."""
    texte = EXPLOITATION.read_text(encoding="utf-8") if EXPLOITATION.exists() else ""
    bloc = re.search(r"pub const SCHEMA: &\[\(&str, &\[&str\]\)\] = &\[(.*?)\];", texte, re.S)
    cles = {p: re.findall(r'"([a-z0-9_]+)"', liste) for p, liste in re.findall(r'\("(E\d+)",\s*&\[(.*?)\]\)', bloc.group(1) if bloc else "", re.S)}
    if not cles:
        defaut(f"PRF1: schéma de la part d'exploitation illisible : {EXPLOITATION.relative_to(RACINE)}")
    return cles


def valider_forme(chemin, profil, cles, champs, section="profil", suffixe=".toml"):
    nom = chemin.relative_to(RACINE)
    entete = profil.get(section)
    if set(profil) - {section, "valeurs"}:
        defaut(f"PRF1: {nom} : section inconnue : {sorted(set(profil) - {section, 'valeurs'})}")
    if not isinstance(entete, dict) or not re.fullmatch(r"[A-Z]{2}", str(entete.get("code", ""))):
        defaut(f"PRF1: {nom} : [{section}] sans code de pays (deux lettres capitales)")
        return
    if not isinstance(entete.get("revision"), int) or entete["revision"] < 1:
        defaut(f"PRF1: {nom} : révision absente")
    if not str(entete.get("nom", "")).strip():
        defaut(f"PRF1: {nom} : nom absent")
    if f"{entete['code'].lower()}{suffixe}" != chemin.name:
        defaut(f"PRF1: {nom} : le fichier se nomme {entete['code'].lower()}{suffixe}")
    valeurs = profil.get("valeurs") or []
    if not valeurs:
        defaut(f"PRF1: {nom} : aucune valeur")
    for rang, v in enumerate(valeurs, 1):
        ou = f"{nom} : valeur n° {rang} ({v.get('parametre', '?')} {v.get('cle', '?')}{' ' + v['id'] if 'id' in v else ''})"
        for k in set(v) - champs:
            defaut(f"PRF1: {ou} : champ inconnu : {k}")
        p = v.get("parametre")
        if p not in cles:
            defaut(f"PRF1: {ou} : paramètre inconnu")
        elif v.get("cle") not in cles[p]:
            defaut(f"PRF1: {ou} : clé inconnue pour {p}")
        if not isinstance(v.get("valeur"), dict):
            defaut(f"PRF1: {ou} : `valeur` absente")
        origine = v.get("origine")
        if origine is None:
            defaut(f"PRF1: {ou} : valeur sans `origine`")
            continue
        if origine not in ORIGINES:
            defaut(f"PRF1: {ou} : origine inconnue : {origine}")
            continue
        if "confiance" in v and v["confiance"] not in CONFIANCES:
            defaut(f"PRF1: {ou} : confiance inconnue : « {v['confiance']} »")
        if "nature_source" in v and v["nature_source"] not in NATURES:
            defaut(f"PRF1: {ou} : nature de source inconnue : « {v['nature_source']} »")
        for k in ("en_vigueur_du", "en_vigueur_au", "constatee_au", "texte_du"):
            if k in v and not est_date(v[k]):
                defaut(f"PRF1: {ou} : {k} : date impossible")
        if origine == "source":
            for k in ("source", "confiance", "nature_source"):
                if not str(v.get(k, "")).strip():
                    defaut(f"PRF1: {ou} : valeur `source` sans `{k}`")
            if "en_vigueur_du" not in v and "constatee_au" not in v:
                defaut(f"PRF1: {ou} : valeur `source` sans date (`en_vigueur_du`, ou `constatee_au`)")
        else:
            if not str(v.get("decide_par", "")).strip():
                defaut(f"PRF1: {ou} : valeur `{origine}` sans `decide_par`")
            if "confiance" in v:
                defaut(f"PRF1: {ou} : une valeur `{origine}` n'a pas de confiance")
        if p == "P9" and v.get("cle") == "prelevement" and origine == "source" and v.get("etat") not in ("actif", "declare_inactif"):
            defaut(f"PRF1: {ou} : prélèvement sans `etat` (actif ou declare_inactif)")
        if p == "P4" and v.get("cle") == "traitement" and v.get("propose") not in ("oui", "non"):
            defaut(f"PRF1: {ou} : traitement sans `propose` (oui ou non)")
        if not isinstance(v.get("etat_adr"), list) or not v["etat_adr"]:
            defaut(f"PRF1: {ou} : `etat_adr` absent")
        if p == "E1" and isinstance(v.get("valeur"), dict) and "heures" in v["valeur"]:
            h = v["valeur"]["heures"]
            if not isinstance(h, int) or isinstance(h, bool) or h <= 0:
                defaut(f"PRF1: {ou} : E1 : délai en heures entières et positives (aucun nombre à virgule)")


def nettoyer(cellule):
    return re.sub(r"\s+", " ", cellule.replace("**", "").replace("`", "")).strip()


def tables_de(texte, titre_section, colonne_etat, e1=False):
    """Les cellules « État » d'une table de section : lignes E1 exclues, ou elles seules (`e1`)."""
    debut = texte.index(titre_section)
    fin = texte.find("\n### ", debut + 1)
    section = texte[debut:fin if fin > 0 else None]
    cellules = []
    precedente = None
    for ligne in section.splitlines():
        if not ligne.startswith("| ") or ligne.startswith("|---") or ligne.startswith("| Param."):
            continue
        cols = [c.strip() for c in ligne.strip().strip("|").split("|")]
        if cols[0].startswith("E1") != e1 or len(cols) <= colonne_etat:
            continue
        cellule = nettoyer(cols[colonne_etat])
        if cellule == "idem" and precedente:  # « idem » reprend la cellule du dessus (point 5)
            cellule = precedente
        cellules.append(cellule)
        precedente = cellule
    return cellules


def correspondance(texte):
    """Fragments de la table du point 5 et contraintes de leur ligne."""
    debut = texte.index("| Fragment de la colonne « État » |")
    lignes = []
    for ligne in texte[debut:].splitlines()[2:]:
        if not ligne.startswith("|"):
            break
        lignes.append([c.strip() for c in ligne.strip().strip("|").split("|")])
    fragments = {}
    for cols in lignes:
        premiere = cols[0]
        cles = set(re.findall(r"\*\*(.+?)\*\*", premiere))
        for m in re.finditer(r"(P\d+ )?«\s*(.+?)\s*»", premiere):
            cles.add(f"{m.group(1) or ''}« {m.group(2)} »" if m.group(1) else m.group(2))
        cles = {nettoyer(k) for k in cles}
        origines = {o for o in ORIGINES if re.search(rf"(`|\*\*){o}(`|\*\*)|^{o}\b", cols[1])}
        conf = set()
        for mot, cle in (("établi", "etabli"), ("recoupé", "recoupe"), ("non renseigné", "non_renseigne")):
            if mot in cols[2].lower():
                conf.add(cle)
        natures = {n for n in NATURES if f"`{n}`" in cols[3]} if len(cols) > 3 else set()
        for k in cles:
            fragments[k] = {"origines": origines, "confiances": conf, "natures": natures}
    # Les deux tournures à sens fixe, écrites sous la table (point 5).
    if "« **en attendant, …** »" in texte or "« en attendant, … »" in texte or "**en attendant, …**" in texte:
        fragments["en attendant, …"] = {"origines": {"defaut_du_socle"}, "confiances": set(), "natures": set()}
    else:
        defaut("PRF1: tournure « en attendant, … » introuvable au point 5 de l'ADR-016")
    if "« **non proposée en première version** »" in texte:
        fragments["non proposée en première version"] = {"origines": set(), "confiances": set(), "natures": set()}
    else:
        defaut("PRF1: tournure « non proposée en première version » introuvable au point 5 de l'ADR-016")
    return fragments


def motif_de(cle):
    """Un fragment devient un motif : « … » remplace une suite quelconque de mots."""
    return re.compile(".*?".join(re.escape(x.strip()) for x in cle.split("…")))


# Forme d'une cellule « État » (ADR-016, point 5) : des sous-valeurs séparées par « ; », chacune
# nommée par un fragment de la table de correspondance, au DÉBUT de la sous-valeur, éventuellement
# après une étiquette (« groupe : support »). Un fragment court (un ou deux mots : « 2026 »,
# « support », « aucun ») est suivi d'une fin ou d'une ponctuation, jamais d'un mot : « 2026
# inédit » n'est pas « 2026 » ; un fragment de trois mots ou plus peut être suivi d'un complément
# (« aucun texte trouvé : champs libres de l'émetteur »). Une sous-valeur qui ne commence pas par un fragment est
# une explication (« corrige 06 § 2 ») : elle ne peut nommer aucun état. La première sous-valeur
# d'une cellule est toujours un état.
ETIQUETTE = r"(?:[^:;«»]{1,80}? : )?"
FIN_DE_FRAGMENT = r"(?=$| ?[;:.,(→=])"
FIN_DE_MOT = r"(?!\w)"


def fin_de(motif):
    """Fin exigée après un fragment : ponctuation pour un fragment court, fin de mot sinon."""
    mots = len(motif.pattern.replace("\\ ", " ").split())
    return FIN_DE_FRAGMENT if mots < 3 else FIN_DE_MOT
MOTS_D_ETAT = re.compile(
    r"(?<![\w/])(?:2026|établie?s?|recoupée?s?|support|texte antérieur|renseignée?s?|instruite?s?|"
    r"inactive?|active?|actif|\[Choix)(?!\w)", re.I)


def forme_de_cellule(cellule, motifs):
    """Rend None si la cellule a la forme du point 5, sinon le motif du refus."""
    ancres = [re.compile(ETIQUETTE + "(?:" + m.pattern + ")" + fin_de(m)) for m in motifs]
    pos, premiere = 0, True
    while pos <= len(cellule):
        fin_ancre = max((a.match(cellule, pos).end() for a in ancres if a.match(cellule, pos)), default=-1)
        if fin_ancre >= 0:
            etiquette = re.match(ETIQUETTE, cellule[pos:]).group(0)
            if etiquette and MOTS_D_ETAT.search(etiquette) and not any(
                    re.compile("(?:" + m.pattern + ")" + fin_de(m)).match(cellule, pos) for m in motifs):
                return f"étiquette qui nomme un état : « {etiquette.strip(' :')} »"
        suite = cellule.find(" ; ", max(fin_ancre, pos))
        segment = cellule[pos:suite if suite >= 0 else len(cellule)]
        if fin_ancre < 0:
            if premiere:
                return "elle ne commence pas par un fragment"
            # S0.21 : une sous-valeur étiquetée « réserve : » est une explication (elle va en
            # `reserve`), jamais un état, même si elle cite un texte de 2026 (ligne E1 du Niger).
            if MOTS_D_ETAT.search(segment) and not segment.startswith("réserve : "):
                return f"sous-valeur « {segment} » qui nomme un état sans commencer par un fragment"
        premiere = False
        if suite < 0:
            return None
        pos = suite + 3
    return None


def controler_correspondance(profils, e1=False):
    texte = ADR.read_text(encoding="utf-8")
    fragments = correspondance(texte)
    cellules = set(tables_de(texte, "### 10. Profil du Niger", 3, e1)) | set(tables_de(texte, "### 11. Fixture France", 2, e1))
    if not cellules or not fragments:
        defaut("PRF1: tables des points 5, 10 ou 11 de l'ADR-016 illisibles")
    motifs = [motif_de(k) for k in fragments]
    for cellule in sorted(cellules):
        motif = forme_de_cellule(cellule, motifs)
        if motif:
            defaut(f"PRF1: cellule « État » sans ligne de correspondance (ADR-016, point 5) : « {cellule} » ({motif})")
    for chemin, profil in profils:
        nom = chemin.relative_to(RACINE)
        for rang, v in enumerate(profil.get("valeurs") or [], 1):
            ou = f"{nom} : valeur n° {rang} ({v.get('parametre')} {v.get('cle')})"
            noms = v.get("etat_adr") or []
            inconnus = [f for f in noms if f not in fragments]
            for f in inconnus:
                defaut(f"PRF1: {ou} : fragment inconnu de la correspondance : « {f} »")
            lignes = [fragments[f] for f in noms if f in fragments]
            origines = set().union(*(l["origines"] for l in lignes)) if lignes else set()
            if origines and v.get("origine") not in origines:
                defaut(f"PRF1: {ou} : origine « {v.get('origine')} » contraire à ses fragments ({sorted(origines)})")
            if v.get("origine") == "source":
                confs = set().union(*(l["confiances"] for l in lignes)) if lignes else set()
                if confs and v.get("confiance") not in confs:
                    defaut(f"PRF1: {ou} : confiance « {v.get('confiance')} » contraire à ses fragments ({sorted(confs)})")
                nats = set().union(*(l["natures"] for l in lignes)) if lignes else set()
                if nats and v.get("nature_source") not in nats:
                    defaut(f"PRF1: {ou} : nature « {v.get('nature_source')} » contraire à ses fragments ({sorted(nats)})")


def controler_catalogue():
    """La liste `PROFILS_LIVRES` du catalogue embarqué ne cite aucune fixture."""
    texte = CATALOGUE.read_text(encoding="utf-8") if CATALOGUE.exists() else ""
    liste = re.search(r"pub const PROFILS_LIVRES[^=]*=\s*&\[(.*?)\];", texte, re.S)
    if not liste:
        defaut("PRF1: catalogue embarqué illisible (PROFILS_LIVRES, coeur-adaptateurs/src/catalogue.rs)")
    elif "fixtures/" in liste.group(1):
        defaut("PRF1: une fixture est dans le catalogue livré (coeur-adaptateurs/src/catalogue.rs)")


def revision_de(texte):
    try:
        d = tomllib.loads(texte)
        return (d.get("profil") or d.get("exploitation"))["revision"]
    except (tomllib.TOMLDecodeError, KeyError, TypeError):
        return None


def controler_exploitation(profils, champs):
    """S0.21 : une part d'exploitation par profil, dans sa forme ; fixture hors des parts livrées."""
    cles = lire_schema_exploitation()
    fichiers = sorted(p for p in (RACINE / "profils").rglob("*.exploitation.toml"))
    parts = []
    for f in fichiers:
        try:
            parts.append((f, tomllib.loads(f.read_text(encoding="utf-8"))))
        except tomllib.TOMLDecodeError as e:
            defaut(f"PRF1: {f.relative_to(RACINE)} : part d'exploitation mal formée : {e}")
    for chemin, part in parts:
        valider_forme(chemin, part, cles, champs, "exploitation", ".exploitation.toml")
    for chemin, profil in profils:
        code = str((profil.get("profil") or {}).get("code", "")).lower()
        attendu = chemin.with_name(f"{code}.exploitation.toml")
        if code and not attendu.exists():
            defaut(f"PRF1: profil {code.upper()} : fichier d'exploitation absent ({attendu.relative_to(RACINE)}, obligatoire)")
    controler_correspondance(parts, e1=True)
    texte = EXPLOITATION.read_text(encoding="utf-8") if EXPLOITATION.exists() else ""
    liste = re.search(r"pub const PARTS_LIVREES[^=]*=\s*&\[(.*?)\];", texte, re.S)
    if not liste:
        defaut("PRF1: parts d'exploitation livrées illisibles (PARTS_LIVREES, adaptateurs/src/exploitation.rs)")
    elif "fixtures/" in liste.group(1):
        defaut("PRF1: une fixture est dans les parts d'exploitation livrées (adaptateurs/src/exploitation.rs)")
    return fichiers


def controler_revisions(fichiers):
    """Un profil publié (commité) ne change pas sans une révision plus haute : l'arbre de travail
    contre le dernier commit, et le dernier commit qui touche le fichier contre le précédent (sur
    un arbre propre, à la barrière, c'est ce second contrôle qui porte)."""
    for chemin in fichiers:
        rel = chemin.relative_to(RACINE).as_posix()
        paires = []
        r = subprocess.run(["git", "-C", str(RACINE), "show", f"HEAD:{rel}"], capture_output=True)
        if r.returncode == 0:
            paires.append(("le dernier commit", r.stdout.decode("utf-8"), "l'arbre de travail", chemin.read_text(encoding="utf-8")))
        journal = subprocess.run(["git", "-C", str(RACINE), "log", "-n", "2", "--format=%H", "--", rel], capture_output=True, text=True)
        commits = journal.stdout.split() if journal.returncode == 0 else []
        if len(commits) == 2:
            textes = []
            for c in commits:
                t = subprocess.run(["git", "-C", str(RACINE), "show", f"{c}:{rel}"], capture_output=True)
                textes.append(t.stdout.decode("utf-8") if t.returncode == 0 else None)
            if None not in textes:
                paires.append((f"le commit {commits[1][:12]}", textes[1], f"le commit {commits[0][:12]}", textes[0]))
        for nom_avant, avant, nom_apres, apres in paires:
            if avant == apres:
                continue
            ra, rb = revision_de(avant), revision_de(apres)
            if ra is not None and rb is not None and rb <= ra:
                defaut(f"PRF1: {rel} : profil publié modifié sans nouvelle révision ({nom_apres} garde la révision {rb} de {nom_avant})")


def main():
    cles, champs = lire_schema()
    fichiers = sorted(p for p in (RACINE / "profils").rglob("*.toml")
                      if not p.name.endswith((".attendus.toml", ".exploitation.toml")))
    if not fichiers:
        defaut("PRF1: aucun profil dans profils/")
    profils = []
    for f in fichiers:
        try:
            profils.append((f, tomllib.loads(f.read_text(encoding="utf-8"))))
        except tomllib.TOMLDecodeError as e:
            defaut(f"PRF1: {f.relative_to(RACINE)} : profil mal formé : {e}")
    for chemin, profil in profils:
        valider_forme(chemin, profil, cles, champs)
    controler_correspondance(profils)
    controler_catalogue()
    exploitation = controler_exploitation(profils, champs)
    controler_revisions(fichiers + exploitation)
    for d in DEFAUTS:
        print(d)
    return 1 if DEFAUTS else 0


if __name__ == "__main__":
    sys.exit(main())
