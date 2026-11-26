#!/usr/bin/env python3
"""Contrôle G2 étendu et règle de structure des tables en ajout seul (S0.19 ; ADR-017, point 4,
« Limite nommée » et point 2, « Règle de structure »), appelé par `harness/verify.sh`.

Une table est **en ajout seul** quand une migration lui pose le déclencheur `ajout_seul_ligne` (qui
exécute la fonction commune `ajout_seul`, créée par la migration 0300). Contrôles, sur les
migrations (`database/migrations/pending/*.sql`, commentaires retirés) et sur le code du programme
(`<crate>/src/**/*.rs`, scripts de `deploiement/` et `harness/*.sh`) :

1. **Aucun retrait ni affaiblissement** : `DISABLE TRIGGER`, `ENABLE REPLICA|ALWAYS TRIGGER`, `DROP TRIGGER … ajout_seul_*`,
   `ALTER TRIGGER ajout_seul_*`, `DROP FUNCTION ajout_seul`, `CREATE OR REPLACE FUNCTION ajout_seul`,
   `ALTER FUNCTION ajout_seul`, `session_replication_role`, `DROP TABLE` d'une table en ajout seul.
   Trois exceptions : la réversion de la migration qui crée une table ou la fonction (elle défait ce
   que sa migration a fait) ; une migration **nommée** `…recreer_ajout_seul…` qui recrée la fonction
   **à l'identique** (texte en vigueur à sa place dans l'ordre des migrations, espaces normalisés) ;
   **l'amendement nommé** (story 1.7, ADR-017 amendée le 2026-11-23, arbitrage S12V1-E20) : un seul
   fichier, au **nom exact** `AMENDEMENT`, dont le texte de la fonction est **épinglé ici par son
   empreinte** (`EMPREINTE_AMENDEMENT`) et dont la réversion rend le texte de la migration créatrice
   **à l'identique**. Rien d'autre n'y est permis ; tout autre fichier qui remplace la fonction, ou
   ce fichier au texte changé d'une lettre, est un défaut. Amender de nouveau demande de changer ce
   contrôle, donc une décision relue.
2. **Deux déclencheurs par table** : `ajout_seul_ligne` `BEFORE INSERT OR UPDATE OR DELETE … FOR EACH
   ROW`, et `ajout_seul_table` `BEFORE TRUNCATE … FOR EACH STATEMENT`.
3. **Règle de structure** : une table en ajout seul ne porte de clé étrangère que vers `compte` ou
   vers une autre table en ajout seul ; la colonne `document_emis.client` n'en porte aucune.

Sortie : une ligne « G2E: … » par défaut, et le code 1 ; rien et 0 si tout est vert.
Usage : ajout-seul.py <racine> [--tables]   (--tables : liste les tables en ajout seul)
"""
import hashlib
import re
import sys
from pathlib import Path

RACINE = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
MIGRATIONS = RACINE / "database/migrations/pending"
DEFAUTS = []
# Le seul amendement admis de la fonction `ajout_seul` : nom exact du fichier (sans `.up.sql` ni
# `.down.sql`) et SHA-256 du texte de la fonction qu'il pose (commentaires retirés, espaces
# normalisés, `CREATE OR REPLACE` lu `CREATE`).
AMENDEMENT = "1201_amender_ajout_seul_droit_encaissement"
EMPREINTE_AMENDEMENT = "9fed62aa3514f5061360fe8115589153a9daa13703a5911ca301523f0a0eb04e"
REMPLACEMENT = re.compile(r"CREATE\s+OR\s+REPLACE\s+FUNCTION\s+ajout_seul\s*\(\s*\).*?\$(\w*)\$.*?\$\1\$\s*;", re.S | re.I)


def sans_commentaires(sql):
    return re.sub(r"--[^\n]*", "", sql)


def normaliser(t):
    return re.sub(r"\s+", " ", t).strip()


def lire_migrations():
    return sorted((f, sans_commentaires(f.read_text(encoding="utf-8"))) for f in MIGRATIONS.glob("*.sql"))


def fonction_de_reference(migrations):
    for f, sql in migrations:
        m = re.search(r"CREATE\s+FUNCTION\s+ajout_seul\s*\(\s*\).*?\$(\w*)\$.*?\$\1\$\s*;", sql, re.S | re.I)
        if m and f.name.endswith(".up.sql"):
            return f, normaliser(m.group(0))
    return None, None


def remplacement(sql):
    """Le `CREATE OR REPLACE FUNCTION ajout_seul` d'un fichier : (correspondance, texte normalisé lu
    comme un `CREATE`), ou (None, None)."""
    m = REMPLACEMENT.search(sql)
    if not m:
        return None, None
    return m, normaliser(re.sub(r"^CREATE\s+OR\s+REPLACE", "CREATE", m.group(0), flags=re.I))


def sans_bloc(sql, m):
    return sql[:m.start()] + "\n" * m.group(0).count("\n") + sql[m.end():]


def tables_en_ajout_seul(migrations):
    tables = {}
    for f, sql in migrations:
        if not f.name.endswith(".up.sql"):
            continue
        for m in re.finditer(r"CREATE\s+TRIGGER\s+(ajout_seul_\w+)\s+(.*?)\s+ON\s+(\w+)\s+(FOR\s+EACH\s+\w+)\s+EXECUTE\s+FUNCTION\s+ajout_seul\s*\(", sql, re.S | re.I):
            nom, evenements, table, portee = m.group(1).lower(), normaliser(m.group(2)).upper(), m.group(3).lower(), normaliser(m.group(4)).upper()
            tables.setdefault(table, {"fichier": f, "declencheurs": {}})["declencheurs"][nom] = (evenements, portee)
    return tables


def creee_par(migrations, table):
    for f, sql in migrations:
        if f.name.endswith(".up.sql") and re.search(rf"CREATE\s+TABLE\s+(IF\s+NOT\s+EXISTS\s+)?{table}\b", sql, re.I):
            return f
    return None


def interdits(tables):
    motifs = [
        (r"\bDISABLE\s+TRIGGER\b", "désactive un déclencheur"),
        (r"\bENABLE\s+(REPLICA|ALWAYS)\s+TRIGGER\b", "change le mode d'un déclencheur (muet hors réplication, ou en réplication)"),
        (r"\bDROP\s+TRIGGER\s+(IF\s+EXISTS\s+)?ajout_seul_\w+", "supprime un déclencheur d'ajout seul"),
        (r"\bALTER\s+TRIGGER\s+ajout_seul_\w+", "modifie un déclencheur d'ajout seul"),
        (r"\bDROP\s+FUNCTION\s+(IF\s+EXISTS\s+)?ajout_seul\b", "supprime la fonction ajout_seul"),
        (r"\bCREATE\s+OR\s+REPLACE\s+FUNCTION\s+ajout_seul\b", "remplace la fonction ajout_seul"),
        (r"\bALTER\s+FUNCTION\s+ajout_seul\b", "modifie la fonction ajout_seul"),
        (r"\bsession_replication_role\b", "passe la session en réplication (déclencheurs muets)"),
    ]
    if tables:
        noms = "|".join(sorted(tables))
        motifs.append((rf"\bDROP\s+TABLE\s+(IF\s+EXISTS\s+)?({noms})\b", "retire une table en ajout seul"))
    return [(re.compile(m, re.I), raison) for m, raison in motifs]


def controle_retraits(migrations, tables):
    ref_fichier, ref = fonction_de_reference(migrations)
    if ref is None:
        DEFAUTS.append("G2E: fonction ajout_seul introuvable dans les migrations (création attendue en 0300)")
    createurs = {creee_par(migrations, t) for t in tables} | {ref_fichier}
    reversions_admises = {f.with_name(f.name.replace(".up.sql", ".down.sql")) for f in createurs if f}
    motifs = interdits(tables)
    # Le texte en vigueur : celui de la migration créatrice, puis celui de l'amendement nommé à
    # partir de sa place (les migrations se jouent dans l'ordre de leur nom).
    amende = None
    for f, sql in migrations:
        if f.name == AMENDEMENT + ".up.sql":
            amende = remplacement(sql)[1]
    for f, sql in migrations:
        rel = f.relative_to(RACINE)
        if f in reversions_admises:
            continue
        if f.name == AMENDEMENT + ".up.sql":
            # Une seule chose permise : le remplacement de la fonction par le texte épinglé.
            m, texte = remplacement(sql)
            if not m or hashlib.sha256(texte.encode("utf-8")).hexdigest() != EMPREINTE_AMENDEMENT:
                DEFAUTS.append(f"G2E: {rel} : amendement de ajout_seul dont le texte n'est pas celui que le contrôle a épinglé")
                continue
            sql = sans_bloc(sql, m)
        elif f.name == AMENDEMENT + ".down.sql":
            # Sa réversion : le texte de la migration créatrice, à l'identique, et rien d'autre.
            m, texte = remplacement(sql)
            if not m or ref is None or texte != ref:
                DEFAUTS.append(f"G2E: {rel} : réversion de l'amendement qui ne rend pas ajout_seul à l'identique de sa création")
                continue
            sql = sans_bloc(sql, m)
        elif "recreer_ajout_seul" in f.name and f.name.endswith(".up.sql"):
            # Une seule chose permise : `CREATE OR REPLACE FUNCTION ajout_seul` au texte identique
            # à celui en vigueur à cette place (les déclencheurs restent posés) ; tout autre retrait
            # y reste interdit.
            en_vigueur = amende if amende is not None and f.name > AMENDEMENT + ".up.sql" else ref
            m, texte = remplacement(sql)
            if not m or en_vigueur is None or texte != en_vigueur:
                DEFAUTS.append(f"G2E: {rel} : migration de recréation qui ne recrée pas ajout_seul à l'identique")
                continue
            sql = sans_bloc(sql, m)
        for n, ligne in enumerate(sql.splitlines(), 1):
            for motif, raison in motifs:
                if motif.search(ligne):
                    DEFAUTS.append(f"G2E: {rel}:{n} : {raison}")
    code = []
    for c in ("coeur", "coeur-adaptateurs", "domaine", "application", "adaptateurs", "http"):
        code += sorted((RACINE / c / "src").rglob("*.rs")) if (RACINE / c / "src").is_dir() else []
    code += sorted((RACINE / "deploiement").rglob("*.sh")) if (RACINE / "deploiement").is_dir() else []
    code += sorted((RACINE / "harness").glob("*.sh"))
    for f in code:
        texte = f.read_text(encoding="utf-8", errors="replace")
        for n, ligne in enumerate(texte.splitlines(), 1):
            if re.match(r"\s*(//|#)", ligne):
                continue
            for motif, raison in motifs:
                if motif.search(ligne):
                    DEFAUTS.append(f"G2E: {f.relative_to(RACINE)}:{n} : {raison}")


def controle_declencheurs(tables):
    for t, d in sorted(tables.items()):
        ligne = d["declencheurs"].get("ajout_seul_ligne")
        vidage = d["declencheurs"].get("ajout_seul_table")
        if ligne is None:
            DEFAUTS.append(f"G2E: {t} : déclencheur ajout_seul_ligne absent")
        elif not (re.fullmatch(r"BEFORE INSERT OR UPDATE OR DELETE", ligne[0]) and ligne[1] == "FOR EACH ROW"):
            DEFAUTS.append(f"G2E: {t} : ajout_seul_ligne doit être BEFORE INSERT OR UPDATE OR DELETE … FOR EACH ROW (lu : {ligne[0]} {ligne[1]})")
        if vidage is None:
            DEFAUTS.append(f"G2E: {t} : déclencheur ajout_seul_table (TRUNCATE) absent")
        elif not (vidage[0] == "BEFORE TRUNCATE" and vidage[1] == "FOR EACH STATEMENT"):
            DEFAUTS.append(f"G2E: {t} : ajout_seul_table doit être BEFORE TRUNCATE … FOR EACH STATEMENT")


def blocs_de_table(migrations, table):
    """Le corps du CREATE TABLE de la table, et ses ALTER TABLE … ADD, dans les migrations montantes."""
    blocs = []
    for f, sql in migrations:
        if not f.name.endswith(".up.sql"):
            continue
        for m in re.finditer(rf"CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?{table}\s*\((.*?)\)\s*;", sql, re.S | re.I):
            blocs.append(m.group(1))
        for m in re.finditer(rf"ALTER\s+TABLE\s+(?:ONLY\s+)?{table}\s+(ADD\b.*?);", sql, re.S | re.I):
            blocs.append(m.group(1))
    return blocs


def controle_structure(migrations, tables):
    for t in sorted(tables):
        for bloc in blocs_de_table(migrations, t):
            for m in re.finditer(r"\bREFERENCES\s+(\w+)", bloc, re.I):
                cible = m.group(1).lower()
                if cible != "compte" and cible not in tables:
                    DEFAUTS.append(f"G2E: {t} (ajout seul) cite {cible}, table effaçable (ADR-017, point 2)")
    for bloc in blocs_de_table(migrations, "document_emis"):
        for ligne in bloc.splitlines():
            if re.match(r"\s*client\s+\w+", ligne, re.I) and re.search(r"\bREFERENCES\b", ligne, re.I):
                DEFAUTS.append("G2E: document_emis.client porte une clé étrangère (elle n'en a aucune, ADR-017 amendée)")
        if re.search(r"FOREIGN\s+KEY\s*\([^)]*\bclient\b[^)]*\)", bloc, re.I):
            DEFAUTS.append("G2E: document_emis.client porte une clé étrangère (elle n'en a aucune, ADR-017 amendée)")


def main():
    if not MIGRATIONS.is_dir():
        print("G2E: dossier des migrations absent")
        return 1
    migrations = lire_migrations()
    tables = tables_en_ajout_seul(migrations)
    if "--tables" in sys.argv[2:]:
        print("\n".join(sorted(tables)))
        return 0
    if not tables:
        DEFAUTS.append("G2E: aucune table en ajout seul reconnue (document_emis attendue) : le contrôle ne peut pas passer")
    controle_retraits(migrations, tables)
    controle_declencheurs(tables)
    controle_structure(migrations, tables)
    for d in dict.fromkeys(DEFAUTS):
        print(d)
    return 1 if DEFAUTS else 0


if __name__ == "__main__":
    sys.exit(main())
