#!/usr/bin/env bash
# Story 7.5 — l'export d'une période pour son comptable (ADR-020) : le programme de test
# `harness/relire-copie.py`, étendu au format « devis-factures.export-comptable », dit complète une
# archive bien formée, et incomplète ou invalide chaque défaut (manifeste absent, tableau sans sa
# marque d'ordre des octets, première ligne qui n'est pas la liste des colonnes, nombre de lignes,
# montant qui n'est pas un entier, fichier sans ligne, ligne sans fichier ni motif, date hors de la
# période, fin de ligne) ; la liste commitée des colonnes est gardée par le gate `contrat`.
# Les archives d'essai sont fabriquées ici (synthétiques), dans un dossier temporaire ; aucune n'est
# écrite dans le dépôt. L'export réel, servi par le service, est relu par le même programme dans le
# parcours `export-comptable` (banc des parcours).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap 'nettoyer_copies; rm -rf "$T"' EXIT
echo "[7.5]"
T="$(mktemp -d "${TMPDIR:-/tmp}/df-export-$$.XXXXXX")"
RELIRE="$RACINE/harness/relire-copie.py"
COLONNES="$RACINE/openapi/export-comptable.colonnes.json"

# fabriquer <défaut> <archive> : une archive synthétique, avec au plus un défaut nommé.
fabriquer() {
  python3 -I - "$1" "$2" "$COLONNES" <<'PY'
import hashlib, json, sys, zipfile
defaut, sortie, colonnes_chemin = sys.argv[1:4]
colonnes = json.load(open(colonnes_chemin, encoding="utf-8"))["colonnes"]
def ligne(**v):
    return [v.get(c, "") for c in colonnes]
lignes = [
    ligne(type="facture", reference="F-1", date_emission="2026-11-03", client='Atelier ; "Nord"', monnaie="XXX", decimales="0",
          total_hors_taxe="1500", total_taxe="0", total_du="1500", etat_paiement="non_payee", fichier="documents/facture-F-1.pdf"),
    ligne(type="avoir", reference="A-1", date_emission="2026-11-30", document_origine="F-1", client="'=1+1", monnaie="XXX", decimales="0",
          total_hors_taxe="1500", total_du="1500", fichier="documents/avoir-A-1.pdf"),
    ligne(type="facture-acompte", date_emission="2026-11-01", motif_absence_fichier="document_non_emis"),
]
if defaut == "flottant":
    lignes[0][colonnes.index("total_du")] = "15.5"
if defaut == "hors_periode":
    lignes[0][colonnes.index("date_emission")] = "2026-12-01"
if defaut == "sans_motif":
    lignes[2][colonnes.index("motif_absence_fichier")] = ""
if defaut == "devis":
    lignes[2][colonnes.index("type")] = "devis"
def cellule(c):
    return '"' + c.replace('"', '""') + '"' if any(x in c for x in ';"\r\n') else c
entete = list(colonnes)
if defaut == "colonnes":
    entete[0], entete[1] = entete[1], entete[0]
fin = "\n" if defaut == "fin_de_ligne" else "\r\n"
texte = "".join(";".join(cellule(c) for c in l) + fin for l in [entete] + lignes)
tableau = (b"" if defaut == "sans_marque" else b"\xef\xbb\xbf") + texte.encode("utf-8")
entrees = [("LISEZMOI.txt", "Export d'essai.\n".encode()), ("documents.csv", tableau),
           ("documents/facture-F-1.pdf", b"%PDF-1.7 essai"), ("documents/avoir-A-1.pdf", b"%PDF-1.7 avoir")]
if defaut == "orphelin":
    entrees.append(("documents/facture-F-9.pdf", b"%PDF-1.7 intrus"))
if defaut == "echappe":
    entrees.append(("../hors.txt", b"x"))
liste = [{"nom": n, "taille": len(o), "sha256": hashlib.sha256(o).hexdigest()} for n, o in entrees]
if defaut == "sha":
    liste[1]["sha256"] = "0" * 64
entete_m = {"format": "devis-factures.export-comptable", "version_format": 1, "produit_le": "2026-12-02T09:00:00Z",
            "periode": {"du": "2026-11-01", "au": "2026-11-30"}, "etat_paiement_au": "2026-12-02",
            "documents": 2 if defaut == "compte" else len(lignes), "colonnes": colonnes}
if defaut == "sans_periode":
    del entete_m["periode"]
manifeste = json.dumps(dict(entete_m, fichiers=liste, complet=defaut != "pas_complet")).encode()
if defaut != "sans_manifeste":
    entrees.append(("manifeste.json", manifeste))
with zipfile.ZipFile(sortie, "w", zipfile.ZIP_DEFLATED) as z:
    for n, o in entrees:
        z.writestr(n, o)
PY
}
relire() { python3 -I "$RELIRE" "$@"; }
# rouge <défaut> <motif attendu> : le programme sort 1 et nomme le défaut.
rouge() {
  local a="$T/$1.zip" sortie code
  fabriquer "$1" "$a" || return 1
  sortie="$(relire "$a")"; code=$?
  [ "$code" = 1 ] && printf '%s' "$sortie" | grep -qF -- "$2"
}

# --- @happy
fabriquer aucun "$T/bonne.zip"
verifier "@happy export bien formé : complet et relisible (code 0)" bash -c 'python3 -I "$1" "$2" | grep -q "export : 🟢"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy --resume : période, colonnes, lignes relues (cellule citée, apostrophe gardée) et fichiers, en JSON" \
  bash -c 'python3 -I "$1" "$2" --resume | python3 -I -c "import json,sys; r=json.load(sys.stdin); l=r[\"lignes\"]; assert r[\"periode\"]=={\"du\":\"2026-11-01\",\"au\":\"2026-11-30\"} and len(l)==3 and l[0][\"client\"]==\"Atelier ; \\\"Nord\\\"\" and l[1][\"client\"]==\"\\u0027=1+1\" and l[1][\"etat_paiement\"]==\"\" and l[2][\"fichier\"]==\"\" and r[\"fichiers\"]==[\"documents/facture-F-1.pdf\",\"documents/avoir-A-1.pdf\"]"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy la liste commitée des colonnes nomme le format, sa version, le tableau et ses colonnes" \
  bash -c 'python3 -I -c "import json,sys; c=json.load(open(sys.argv[1])); assert c[\"format\"]==\"devis-factures.export-comptable\" and c[\"version_format\"]==1 and c[\"fichier\"]==\"documents.csv\" and c[\"colonnes\"][0]==\"type\" and len(c[\"colonnes\"])==len(set(c[\"colonnes\"]))" "$1"' _ "$COLONNES"

# --- @negative
verifier "@negative manifeste absent : incomplet (code 1)" rouge sans_manifeste "manifeste absent"
verifier "@negative manifeste sans la marque « complet » : incomplet" rouge pas_complet "complet"
verifier "@negative empreinte fausse au manifeste : refus nommé" rouge sha "documents.csv : empreinte différente"
verifier "@negative manifeste sans période : refus nommé" rouge sans_periode "période absente"
verifier "@negative première ligne qui n'est pas la liste des colonnes du manifeste : refus" rouge colonnes "liste des colonnes du manifeste"

# --- @edge
verifier "@edge tableau sans sa marque d'ordre des octets : refus" rouge sans_marque "marque d'ordre des octets absente"
verifier "@edge fin de ligne qui n'est pas CRLF : refus" rouge fin_de_ligne "CRLF"
verifier "@edge nombre de lignes différent du manifeste : refus" rouge compte "le manifeste annonce 2 document(s)"
verifier "@edge date d'émission hors de la période : refus" rouge hors_periode "hors de la période"
verifier "@edge ligne sans fichier et sans motif : refus" rouge sans_motif "sans motif connu"

# --- @security
verifier "@security chemin qui sort de l'archive : refus" rouge echappe "nom de fichier refusé"
verifier "@security montant à virgule : refus (un montant est un entier ou une cellule vide)" rouge flottant "ni un entier ni une cellule vide"
verifier "@security fichier présent sans ligne au tableau : refus" rouge orphelin "fichier sans ligne"
verifier "@security un devis au tableau : refus (type inconnu de l'export)" rouge devis "type de document inconnu"
C="$(copie_du_depot)"; python3 -I - "$C/openapi/export-comptable.colonnes.json" <<'PY'
import sys
p = sys.argv[1]; s = open(p, encoding="utf-8").read()
open(p, "w", encoding="utf-8").write(s.replace('"etat_paiement"', '"etat_du_paiement"', 1))
PY
verifier "@security liste des colonnes modifiée à la main : gate contrat rouge, nommé" \
  bash -c 'sortie="$(DF_CONTRAT_CIBLE="$1" DF_CONTRAT_ETAPES=comparer bash "$2/harness/run-contract.sh" 2>&1)" && exit 1; printf "%s" "$sortie" | grep -q "openapi/export-comptable.colonnes.json dérive du code"' _ "$C" "$RACINE"

fin 7.5
