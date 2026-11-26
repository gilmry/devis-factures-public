#!/usr/bin/env python3
"""Programme de test de la copie structurée des données (story 1.5, ADR-018, point 2), et de
l'export d'une période pour son comptable (story 7.5, ADR-020), qui reprend son archive.

Relit une archive `copie-donnees-*.zip` **hors du service**, avec la seule bibliothèque standard,
et dit si elle est complète et relisible :
  - l'archive s'ouvre, chaque nom de fichier est sûr (ASCII, relatif, sans `..`) ;
  - `manifeste.json` est présent, **dernier**, marqué `complet`, et liste chaque autre fichier,
    dans l'ordre, avec sa taille et son empreinte SHA-256, qui correspondent ;
  - `donnees.json` est du JSON sans aucun nombre à virgule (les montants sont des entiers), son
    en-tête est celui du format, et il tient son schéma (`schema/donnees.schema.json`), relu par un
    validateur **strict** (un mot-clé de schéma inconnu est un refus, jamais ignoré) ;
  - chaque document émis a son fichier présent dans l'archive, ou `null` avec un motif ;
    `empreinte_contenu` se recalcule sur `instantane`.

Une archive `export-comptable-*.zip` (format « devis-factures.export-comptable ») est relue de même :
même manifeste ; `documents.csv` est en UTF-8 avec sa marque d'ordre des octets, séparé par `;`,
relu selon la RFC 4180 ; sa première ligne est la liste des colonnes du manifeste ; il porte autant
de lignes que le manifeste annonce de documents ; chaque montant est un entier ou une cellule vide ;
chaque ligne a son fichier présent dans l'archive (un PDF), ou une cellule vide et un motif ; aucun
fichier de `documents/` n'est sans ligne.

Une archive de **documents conservés d'un compte fermé** (story 8.2, ADR-017, point 7 : même format,
`perimetre` « documents-conserves ») est relue par les mêmes contrôles, et par ceux-ci, faits ici et
non laissés au schéma que l'archive apporte : `donnees.json` ne porte **que** l'en-tête,
`compte_ferme_le`, `documents_emis` et `echeances` (aucune section de la copie d'un compte ouvert n'y
figure, pas même vide) ; `echeances` a une entrée par document, dans le même ordre, chacune une date
ou `null` ; `compte_ferme_le` est le même au manifeste ; l'archive ne porte aucun fichier qui ne soit
le texte d'accompagnement, les données, leur schéma, le manifeste ou le fichier d'un document.

Usage : python3 -I harness/relire-copie.py <archive.zip> [--resume]
  --resume : écrit, si l'archive est complète, un résumé JSON (identifiants par section).
Code de sortie : 0 complète et relisible ; 1 incomplète ou invalide (motif écrit) ; 2 usage.
"""
import hashlib
import json
import re
import sys
import zipfile

FORMAT = "devis-factures.copie"
VERSION_FORMAT = 1
FORMAT_EXPORT = "devis-factures.export-comptable"
TABLEAU = "documents.csv"
MONTANTS_EXPORT = ("decimales", "total_hors_taxe", "total_taxe", "total_du", "net_a_payer_attendu")
TYPES_EXPORT = {"facture", "facture-acompte", "avoir"}
ETATS_EXPORT = {"", "non_payee", "payee_en_partie", "payee", "annule"}
DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
ENTIER = re.compile(r"^-?\d+$")
MANIFESTE = "manifeste.json"
DONNEES = "donnees.json"
SCHEMA = "schema/donnees.schema.json"
MOTIFS = {"document_non_emis", "fichier_trop_lourd", "rendu_en_echec"}
PERIMETRE_COMPTE = "compte"
PERIMETRE_CONSERVES = "documents-conserves"
ENTETE = ("format", "version_format", "produite_le", "perimetre")
SECTIONS_CONSERVES = ("compte_ferme_le", "documents_emis", "echeances")
# Les sections de la copie d'un compte ouvert, effacées à la fermeture : absentes des documents conservés.
SECTIONS_EFFACEES = ("profil", "entreprise", "identifiants_legaux", "clients", "prestations", "brouillons")
INSTANT = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z$")
NOM_SUR = re.compile(r"^[A-Za-z0-9_./-]{1,200}$")


class Refus(Exception):
    pass


def nom_sur(nom):
    return bool(NOM_SUR.match(nom)) and all(s not in ("", ".", "..") for s in nom.split("/"))


def sans_flottant(texte):
    raise Refus(f"nombre à virgule « {texte} » : un montant ou une quantité n'est jamais un flottant")


def lire_json(octets, quoi):
    try:
        return json.loads(octets.decode("utf-8"), parse_float=sans_flottant, parse_constant=sans_flottant)
    except Refus:
        raise
    except (UnicodeDecodeError, ValueError) as e:
        raise Refus(f"{quoi} illisible : {e}")


# --- Validateur de schéma JSON (2020-12), réduit aux mots-clés que le service écrit, strict -------

ANNOTATIONS = {"$schema", "$id", "title", "description", "default", "examples", "format", "deprecated"}
VALIDATEURS = {"type", "properties", "required", "additionalProperties", "items", "$ref", "$defs",
               "oneOf", "anyOf", "allOf", "enum", "const", "minimum", "maximum", "minLength", "maxLength",
               "minItems", "maxItems"}
TYPES = {
    "object": lambda v: isinstance(v, dict),
    "array": lambda v: isinstance(v, list),
    "string": lambda v: isinstance(v, str),
    "integer": lambda v: isinstance(v, int) and not isinstance(v, bool),
    "number": lambda v: isinstance(v, int) and not isinstance(v, bool),
    "boolean": lambda v: isinstance(v, bool),
    "null": lambda v: v is None,
}


def verifier_schema(s, chemin="#"):
    """Le schéma n'use que de mots-clés connus (sinon : refus, jamais ignoré en silence)."""
    if isinstance(s, bool):
        return
    if not isinstance(s, dict):
        raise Refus(f"schéma : {chemin} n'est pas un schéma")
    for k, v in s.items():
        if k not in ANNOTATIONS | VALIDATEURS:
            raise Refus(f"schéma : mot-clé inconnu « {k} » en {chemin}")
        if k in ("properties", "$defs"):
            for n, sous in v.items():
                verifier_schema(sous, f"{chemin}/{k}/{n}")
        elif k in ("items", "additionalProperties"):
            verifier_schema(v, f"{chemin}/{k}")
        elif k in ("oneOf", "anyOf", "allOf"):
            for i, sous in enumerate(v):
                verifier_schema(sous, f"{chemin}/{k}/{i}")


def resoudre(racine, ref):
    if not ref.startswith("#/"):
        raise Refus(f"schéma : référence externe refusée « {ref} »")
    noeud = racine
    for part in ref[2:].split("/"):
        if not isinstance(noeud, dict) or part not in noeud:
            raise Refus(f"schéma : référence introuvable « {ref} »")
        noeud = noeud[part]
    return noeud


def valider(v, s, racine, chemin="$"):
    """Lève Refus au premier écart, avec le chemin de la valeur."""
    if s is True:
        return
    if s is False:
        raise Refus(f"{chemin} : aucune valeur permise")
    if "$ref" in s:
        valider(v, resoudre(racine, s["$ref"]), racine, chemin)
    if "type" in s:
        types = s["type"] if isinstance(s["type"], list) else [s["type"]]
        if not any(TYPES[t](v) for t in types):
            raise Refus(f"{chemin} : type attendu {types}, trouvé {type(v).__name__}")
    if "enum" in s and v not in s["enum"]:
        raise Refus(f"{chemin} : valeur hors de la liste")
    if "const" in s and v != s["const"]:
        raise Refus(f"{chemin} : valeur différente de la constante")
    if isinstance(v, int) and not isinstance(v, bool):
        if "minimum" in s and v < s["minimum"]:
            raise Refus(f"{chemin} : sous le minimum")
        if "maximum" in s and v > s["maximum"]:
            raise Refus(f"{chemin} : au-dessus du maximum")
    if isinstance(v, str):
        if "minLength" in s and len(v) < s["minLength"]:
            raise Refus(f"{chemin} : trop court")
        if "maxLength" in s and len(v) > s["maxLength"]:
            raise Refus(f"{chemin} : trop long")
    if isinstance(v, dict):
        for r in s.get("required", []):
            if r not in v:
                raise Refus(f"{chemin} : champ obligatoire absent « {r} »")
        props = s.get("properties", {})
        for k, x in v.items():
            if k in props:
                valider(x, props[k], racine, f"{chemin}.{k}")
            elif s.get("additionalProperties", True) is False:
                raise Refus(f"{chemin} : champ inconnu « {k} »")
            elif isinstance(s.get("additionalProperties"), dict):
                valider(x, s["additionalProperties"], racine, f"{chemin}.{k}")
    if isinstance(v, list):
        if "minItems" in s and len(v) < s["minItems"]:
            raise Refus(f"{chemin} : trop peu d'éléments")
        if "maxItems" in s and len(v) > s["maxItems"]:
            raise Refus(f"{chemin} : trop d'éléments")
        if "items" in s:
            for i, x in enumerate(v):
                valider(x, s["items"], racine, f"{chemin}[{i}]")
    for k in ("allOf",):
        for sous in s.get(k, []):
            valider(v, sous, racine, chemin)
    if "anyOf" in s or "oneOf" in s:
        cle = "oneOf" if "oneOf" in s else "anyOf"
        bons = 0
        for sous in s[cle]:
            try:
                valider(v, sous, racine, chemin)
                bons += 1
            except Refus:
                pass
        if bons == 0 or (cle == "oneOf" and bons > 1):
            raise Refus(f"{chemin} : {bons} branche(s) de « {cle} » tenue(s)")


# --- Relecture de l'archive ---------------------------------------------------------------------

def relire(chemin):
    try:
        z = zipfile.ZipFile(chemin)
    except (zipfile.BadZipFile, OSError) as e:
        raise Refus(f"archive illisible : {e}")
    with z:
        infos = z.infolist()
        noms = [i.filename for i in infos]
        for n in noms:
            if not nom_sur(n):
                raise Refus(f"nom de fichier refusé « {n} » (sortirait de l'archive, ou n'est pas ASCII)")
        if len(set(noms)) != len(noms):
            raise Refus("un nom de fichier en double")
        if MANIFESTE not in noms:
            raise Refus("archive incomplète : manifeste absent")
        if noms[-1] != MANIFESTE:
            raise Refus("le manifeste n'est pas la dernière entrée")
        try:
            contenus = {n: z.read(n) for n in noms}
        except (zipfile.BadZipFile, OSError, EOFError) as e:
            raise Refus(f"archive abîmée : {e}")
    manifeste = lire_json(contenus[MANIFESTE], "manifeste")
    if not isinstance(manifeste, dict) or manifeste.get("complet") is not True:
        raise Refus("archive incomplète : manifeste sans la marque « complet »")
    if manifeste.get("format") not in (FORMAT, FORMAT_EXPORT) or manifeste.get("version_format") != VERSION_FORMAT:
        raise Refus("manifeste : format ou version inconnus")
    liste = manifeste.get("fichiers")
    if not isinstance(liste, list) or [f.get("nom") for f in liste if isinstance(f, dict)] != noms[:-1]:
        raise Refus("le manifeste ne liste pas exactement les fichiers de l'archive, dans l'ordre")
    for f in liste:
        o = contenus[f["nom"]]
        if f.get("taille") != len(o):
            raise Refus(f"{f['nom']} : taille différente de celle du manifeste")
        if f.get("sha256") != hashlib.sha256(o).hexdigest():
            raise Refus(f"{f['nom']} : empreinte différente de celle du manifeste")
    if manifeste["format"] == FORMAT_EXPORT:
        return relire_export(manifeste, contenus), noms
    for n in (DONNEES, SCHEMA, "LISEZMOI.txt"):
        if n not in contenus:
            raise Refus(f"fichier attendu absent : {n}")
    donnees = lire_json(contenus[DONNEES], DONNEES)
    schema = lire_json(contenus[SCHEMA], SCHEMA)
    verifier_schema(schema)
    valider(donnees, schema, schema)
    for k in ENTETE:
        if donnees.get(k) != manifeste.get(k):
            raise Refus(f"en-tête : « {k} » diffère entre {DONNEES} et le manifeste")
    if donnees["perimetre"] == PERIMETRE_CONSERVES:
        verifier_conserves(donnees, manifeste)
    elif donnees["perimetre"] != PERIMETRE_COMPTE:
        raise Refus(f"périmètre inconnu « {donnees['perimetre']} »")
    else:
        for k in ("compte_ferme_le", "echeances"):
            if k in donnees or k in manifeste:
                raise Refus(f"« {k} » dans une copie de périmètre « {PERIMETRE_COMPTE} »")
    for d in donnees["documents_emis"]:
        if hashlib.sha256(d["instantane"].encode("utf-8")).hexdigest() != d["empreinte_contenu"]:
            raise Refus(f"document {d['id']} : l'empreinte de contenu ne se recalcule pas sur l'instantané")
        if d["fichier"] is None:
            if d["motif_absence"] not in MOTIFS:
                raise Refus(f"document {d['id']} : fichier absent sans motif connu")
        else:
            if d["fichier"] not in contenus or not d["fichier"].startswith("documents/"):
                raise Refus(f"document {d['id']} : fichier « {d['fichier']} » absent de l'archive")
            if not contenus[d["fichier"]].startswith(b"%PDF-"):
                raise Refus(f"document {d['id']} : le fichier n'est pas un PDF")
    if donnees["perimetre"] == PERIMETRE_CONSERVES:
        cites = {d["fichier"] for d in donnees["documents_emis"]}
        orphelins = [n for n in contenus if n not in cites and n not in ("LISEZMOI.txt", DONNEES, SCHEMA, MANIFESTE)]
        if orphelins:
            raise Refus(f"documents conservés : fichier sans document « {orphelins[0]} »")
    return donnees, noms


def verifier_conserves(donnees, manifeste):
    """Les contrôles propres aux documents conservés d'un compte fermé (story 8.2)."""
    for k in SECTIONS_EFFACEES:
        if k in donnees:
            raise Refus(f"section « {k} » présente dans des documents conservés (elle doit être absente, pas même vide)")
    attendues = set(ENTETE) | set(SECTIONS_CONSERVES)
    if set(donnees) != attendues:
        raise Refus(f"documents conservés : champs attendus {sorted(attendues)}, lus {sorted(donnees)}")
    ferme = donnees["compte_ferme_le"]
    if not isinstance(ferme, str) or not INSTANT.match(ferme):
        raise Refus("« compte_ferme_le » : un instant ISO 8601 en temps universel est attendu")
    if manifeste.get("compte_ferme_le") != ferme:
        raise Refus(f"en-tête : « compte_ferme_le » diffère entre {DONNEES} et le manifeste")
    echeances = donnees["echeances"]
    if not isinstance(echeances, list) or [e.get("document_id") if isinstance(e, dict) else None for e in echeances] != [d["id"] for d in donnees["documents_emis"]]:
        raise Refus("« echeances » : une entrée par document émis, dans le même ordre, est attendue")
    for e in echeances:
        if set(e) != {"document_id", "echeance"} or not (e["echeance"] is None or (isinstance(e["echeance"], str) and DATE.match(e["echeance"]))):
            raise Refus(f"échéance du document {e.get('document_id')} : une date ou null est attendu")


# --- L'export d'une période pour son comptable (story 7.5) ----------------------------------------

def cellules_csv(texte):
    """Le tableau relu selon la RFC 4180, séparateur « ; » : une liste de lignes de cellules."""
    lignes, ligne, c, cite, i = [], [], "", False, 0
    while i < len(texte):
        x = texte[i]
        if cite:
            if x == '"' and texte[i + 1:i + 2] == '"':
                c += '"'
                i += 1
            elif x == '"':
                cite = False
            else:
                c += x
        elif x == '"':
            if c:
                raise Refus(f"{TABLEAU} : guillemet au milieu d'une cellule")
            cite = True
        elif x == ";":
            ligne.append(c)
            c = ""
        elif x == "\r" and texte[i + 1:i + 2] == "\n":
            ligne.append(c)
            lignes.append(ligne)
            ligne, c = [], ""
            i += 1
        elif x in "\r\n":
            raise Refus(f"{TABLEAU} : fin de ligne qui n'est pas CRLF")
        else:
            c += x
        i += 1
    if cite:
        raise Refus(f"{TABLEAU} : guillemet jamais fermé")
    if c or ligne:
        raise Refus(f"{TABLEAU} : dernière ligne sans fin de ligne")
    return lignes


def relire_export(manifeste, contenus):
    for n in (TABLEAU, "LISEZMOI.txt"):
        if n not in contenus:
            raise Refus(f"fichier attendu absent : {n}")
    periode = manifeste.get("periode")
    if not isinstance(periode, dict) or not all(isinstance(periode.get(k), str) and DATE.match(periode[k]) for k in ("du", "au")) or periode["du"] > periode["au"]:
        raise Refus("manifeste : période absente ou mal formée")
    colonnes = manifeste.get("colonnes")
    if not isinstance(colonnes, list) or not colonnes or not all(isinstance(c, str) for c in colonnes):
        raise Refus("manifeste : liste des colonnes absente")
    octets = contenus[TABLEAU]
    if not octets.startswith(b"\xef\xbb\xbf"):
        raise Refus(f"{TABLEAU} : marque d'ordre des octets absente")
    try:
        texte = octets[3:].decode("utf-8")
    except UnicodeDecodeError as e:
        raise Refus(f"{TABLEAU} illisible : {e}")
    tableau = cellules_csv(texte)
    if not tableau or tableau[0] != colonnes:
        raise Refus(f"{TABLEAU} : la première ligne n'est pas la liste des colonnes du manifeste")
    lignes = [dict(zip(colonnes, l)) for l in tableau[1:]]
    if any(len(l) != len(colonnes) for l in tableau[1:]):
        raise Refus(f"{TABLEAU} : une ligne n'a pas le nombre de cellules des colonnes")
    if manifeste.get("documents") != len(lignes):
        raise Refus(f"{TABLEAU} : {len(lignes)} ligne(s), le manifeste annonce {manifeste.get('documents')} document(s)")
    cites = set()
    for n, l in enumerate(lignes, start=2):
        if l.get("type") not in TYPES_EXPORT:
            raise Refus(f"{TABLEAU}, ligne {n} : type de document inconnu « {l.get('type')} »")
        d = l.get("date_emission", "")
        if not DATE.match(d) or not periode["du"] <= d <= periode["au"]:
            raise Refus(f"{TABLEAU}, ligne {n} : date d'émission hors de la période")
        for k in MONTANTS_EXPORT:
            if k in l and l[k] != "" and not ENTIER.match(l[k]):
                raise Refus(f"{TABLEAU}, ligne {n} : « {k} » n'est ni un entier ni une cellule vide")
        if l.get("etat_paiement", "") not in ETATS_EXPORT:
            raise Refus(f"{TABLEAU}, ligne {n} : état de paiement inconnu")
        f = l.get("fichier", "")
        if f == "":
            if l.get("motif_absence_fichier") not in MOTIFS:
                raise Refus(f"{TABLEAU}, ligne {n} : fichier absent sans motif connu")
        else:
            if f not in contenus or not f.startswith("documents/") or f in cites:
                raise Refus(f"{TABLEAU}, ligne {n} : fichier « {f} » absent de l'archive, ou cité deux fois")
            if not contenus[f].startswith(b"%PDF-"):
                raise Refus(f"{TABLEAU}, ligne {n} : le fichier n'est pas un PDF")
            cites.add(f)
    orphelins = [n for n in contenus if n.startswith("documents/") and n not in cites]
    if orphelins:
        raise Refus(f"fichier sans ligne dans {TABLEAU} : {orphelins[0]}")
    return {
        "format": manifeste["format"],
        "version_format": manifeste["version_format"],
        "periode": periode,
        "etat_paiement_au": manifeste.get("etat_paiement_au"),
        "colonnes": colonnes,
        "lignes": lignes,
        "lisezmoi": contenus["LISEZMOI.txt"].decode("utf-8", errors="replace"),
    }


def resume(donnees, noms):
    if donnees["format"] == FORMAT_EXPORT:
        return {**donnees, "fichiers": [n for n in noms if n.startswith("documents/")]}
    if donnees["perimetre"] == PERIMETRE_CONSERVES:
        # Aucune section absente n'est rendue ici non plus, pas même vide.
        return {
            "format": donnees["format"],
            "version_format": donnees["version_format"],
            "perimetre": donnees["perimetre"],
            "compte_ferme_le": donnees["compte_ferme_le"],
            "documents_emis": [d["id"] for d in donnees["documents_emis"]],
            "echeances": {e["document_id"]: e["echeance"] for e in donnees["echeances"]},
            "sans_fichier": {d["id"]: d["motif_absence"] for d in donnees["documents_emis"] if d["fichier"] is None},
            "paiements": [p["id"] for d in donnees["documents_emis"] for p in d["paiements"]],
            "fichiers": [n for n in noms if n.startswith("documents/")],
        }
    return {
        "format": donnees["format"],
        "version_format": donnees["version_format"],
        "entreprise": donnees["entreprise"]["nom"] if donnees["entreprise"] else None,
        "clients": [c["id"] for c in donnees["clients"]],
        "clients_archives": [c["id"] for c in donnees["clients"] if c["archive_le"]],
        "prestations": [p["id"] for p in donnees["prestations"]],
        "brouillons": [b["id"] for b in donnees["brouillons"]],
        "documents_emis": [d["id"] for d in donnees["documents_emis"]],
        "paiements": [p["id"] for d in donnees["documents_emis"] for p in d["paiements"]],
        "fichiers": [n for n in noms if n.startswith("documents/")],
    }


def main(argv):
    args = [a for a in argv if not a.startswith("--")]
    options = [a for a in argv if a.startswith("--")]
    if len(args) != 1 or any(o != "--resume" for o in options):
        print("usage : python3 -I harness/relire-copie.py <archive.zip> [--resume]", file=sys.stderr)
        return 2
    try:
        donnees, noms = relire(args[0])
    except Refus as e:
        print(f"copie : 🔴 {e}")
        return 1
    if "--resume" in options:
        print(json.dumps(resume(donnees, noms), ensure_ascii=False))
    elif donnees["format"] == FORMAT_EXPORT:
        print(f"export : 🟢 archive complète et relisible ({len(noms)} fichiers, {len(donnees['lignes'])} ligne(s) au tableau)")
    elif donnees["perimetre"] == PERIMETRE_CONSERVES:
        print(f"documents conservés : 🟢 archive complète et relisible ({len(noms)} fichiers, {len(donnees['documents_emis'])} document(s) émis, compte fermé le {donnees['compte_ferme_le']})")
    else:
        print(f"copie : 🟢 archive complète et relisible ({len(noms)} fichiers, {len(donnees['documents_emis'])} document(s) émis)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
