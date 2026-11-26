#!/usr/bin/env bash
# Story 1.5 — la copie structurée des données : le programme de test `harness/relire-copie.py` dit
# complète une archive bien formée, et incomplète ou invalide chaque défaut (archive tronquée,
# manifeste absent ou pas dernier, taille ou empreinte fausses, fichier hors du manifeste, chemin
# qui sort de l'archive, nombre à virgule, champ inconnu, empreinte de contenu qui ne se recalcule
# pas, mot-clé de schéma inconnu) ; le schéma commité de la copie est gardé par le gate `contrat`.
# Les archives d'essai sont fabriquées ici (synthétiques, schéma commité du dépôt), dans un dossier
# temporaire ; aucune n'est écrite dans le dépôt. La copie réelle, servie par le service, est
# relue par le même programme dans le parcours `copie` (banc des parcours) et par le gate `contrat`.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap 'nettoyer_copies; rm -rf "$T"' EXIT
echo "[1.5]"
T="$(mktemp -d "${TMPDIR:-/tmp}/df-copie-$$.XXXXXX")"
RELIRE="$RACINE/harness/relire-copie.py"

# fabriquer <défaut> <archive> : une archive synthétique, avec au plus un défaut nommé.
fabriquer() {
  python3 -I - "$1" "$2" "$RACINE/openapi/copie.schema.json" <<'PY'
import hashlib, json, sys, zipfile
defaut, sortie, schema_chemin = sys.argv[1:4]
schema = open(schema_chemin, encoding="utf-8").read()
inst = '{"contenu":"essai"}'
montant = {"unites_mineures": 1500, "monnaie": "XXX", "decimales": 0}
doc = {
    "id": "00000000-0000-4000-8000-000000000001", "type_document": "facture", "etat_emission": "emis",
    "etat_suivi": "emise", "origine_id": None, "reference": "F-1", "emis_le": "2026-11-21",
    "document_origine": None, "client": None, "fuseau": "Etc/UTC", "base_des_fuseaux": "essai",
    "profil_code": "XX", "profil_revision": 1, "profil_empreinte": "0" * 64, "coeur_version": "0.5.0",
    "coeur_empreinte": "1" * 64, "instantane": inst, "empreinte_contenu": hashlib.sha256(inst.encode()).hexdigest(),
    "paiements": [{"id": "00000000-0000-4000-8000-000000000002", "date": "2026-11-21", "montant": montant,
                   "moyen": "m", "note": None, "contre_passe": None, "enregistre_le": "2026-11-21T09:00:00Z", "droits": []}],
    "remises": [], "reponse": None, "fichier": "documents/facture-F-1.pdf", "motif_absence": None,
}
attente = dict(doc, id="00000000-0000-4000-8000-000000000003", etat_emission="en_attente_de_certification",
               reference=None, paiements=[], fichier=None, motif_absence="document_non_emis")
entete = {"format": "devis-factures.copie", "version_format": 1, "produite_le": "2026-11-21T09:00:00Z", "perimetre": "compte"}
donnees = dict(entete, profil=None, entreprise=None, identifiants_legaux=[], clients=[], prestations=[], brouillons=[], documents_emis=[doc, attente])
texte = json.dumps(donnees, ensure_ascii=False, indent=2)
if defaut == "flottant":
    texte = texte.replace('"unites_mineures": 1500', '"unites_mineures": 15.5')
if defaut == "champ_inconnu":
    donnees["compte_id"] = "00000000-0000-4000-8000-0000000000aa"; texte = json.dumps(donnees)
if defaut == "empreinte_contenu":
    texte = texte.replace(doc["empreinte_contenu"], "f" * 64)
if defaut == "fichier_sans_motif":
    texte = texte.replace('"motif_absence": "document_non_emis"', '"motif_absence": null')
if defaut == "mot_cle_inconnu":
    schema = schema.replace('"$defs"', '"patternProperties": {}, "$defs"', 1)
entrees = [("LISEZMOI.txt", "Copie d'essai.\n".encode()), ("donnees.json", texte.encode()),
           ("schema/donnees.schema.json", schema.encode()), ("documents/facture-F-1.pdf", b"%PDF-1.7 essai")]
if defaut == "echappe":
    entrees.append(("../hors.txt", b"x"))
liste = [{"nom": n, "taille": len(o), "sha256": hashlib.sha256(o).hexdigest()} for n, o in entrees]
if defaut == "sha":
    liste[1]["sha256"] = "0" * 64
if defaut == "taille":
    liste[3]["taille"] += 1
if defaut == "hors_manifeste":
    entrees.append(("intrus.txt", b"x"))
manifeste = json.dumps(dict(entete, fichiers=liste, complet=True)).encode()
if defaut == "pas_complet":
    manifeste = json.dumps(dict(entete, fichiers=liste, complet=False)).encode()
if defaut != "sans_manifeste":
    if defaut == "manifeste_pas_dernier":
        entrees.insert(2, ("manifeste.json", manifeste))
    else:
        entrees.append(("manifeste.json", manifeste))
with zipfile.ZipFile(sortie, "w", zipfile.ZIP_DEFLATED) as z:
    for n, o in entrees:
        z.writestr(n, o)
if defaut == "tronquee":
    o = open(sortie, "rb").read()
    open(sortie, "wb").write(o[: len(o) * 2 // 3])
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
verifier "@happy archive bien formée : complète et relisible (code 0)" bash -c 'python3 -I "$1" "$2" | grep -q "🟢"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy --resume : les identifiants par section, en JSON" \
  bash -c 'python3 -I "$1" "$2" --resume | python3 -I -c "import json,sys; r=json.load(sys.stdin); assert r[\"documents_emis\"]==[\"00000000-0000-4000-8000-000000000001\",\"00000000-0000-4000-8000-000000000003\"] and r[\"paiements\"]==[\"00000000-0000-4000-8000-000000000002\"] and r[\"fichiers\"]==[\"documents/facture-F-1.pdf\"]"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy le schéma commité de la copie est un JSON Schema 2020-12 autonome (références locales seulement)" \
  bash -c 'python3 -I -c "import json,sys; s=json.load(open(sys.argv[1])); t=json.dumps(s); assert s[\"\$schema\"].endswith(\"2020-12/schema\") and \"#/components/\" not in t and s[\"\$defs\"][\"CopieDonnees\"]" "$1"' _ "$RACINE/openapi/copie.schema.json"

# --- @negative
verifier "@negative archive tronquée : incomplète (code 1)" rouge tronquee "archive illisible"
verifier "@negative manifeste absent : incomplète" rouge sans_manifeste "manifeste absent"
verifier "@negative manifeste sans la marque « complet » : incomplète" rouge pas_complet "complet"
verifier "@negative empreinte fausse au manifeste : refus nommé" rouge sha "donnees.json : empreinte différente"
verifier "@negative taille fausse au manifeste : refus nommé" rouge taille "taille différente"
verifier "@negative usage sans archive : code 2" bash -c 'python3 -I "$1" >/dev/null 2>&1; [ $? = 2 ]' _ "$RELIRE"

# --- @edge
verifier "@edge manifeste présent mais pas dernier : refus" rouge manifeste_pas_dernier "pas la dernière entrée"
verifier "@edge fichier hors du manifeste : refus" rouge hors_manifeste "ne liste pas exactement"
verifier "@edge document sans fichier et sans motif : refus" rouge fichier_sans_motif "sans motif connu"
verifier "@edge empreinte de contenu qui ne se recalcule pas sur l'instantané : refus" rouge empreinte_contenu "ne se recalcule pas"

# --- @security
verifier "@security chemin qui sort de l'archive : refus" rouge echappe "nom de fichier refusé"
verifier "@security nombre à virgule (un montant flottant) : refus" rouge flottant "nombre à virgule"
verifier "@security champ inconnu (« compte_id ») : hors du schéma, refus" rouge champ_inconnu "champ inconnu « compte_id »"
verifier "@security mot-clé de schéma inconnu : refus, jamais ignoré" rouge mot_cle_inconnu "mot-clé inconnu"
C="$(copie_du_depot)"; python3 -I - "$C/openapi/copie.schema.json" <<'PY'
import sys
p = sys.argv[1]; s = open(p, encoding="utf-8").read()
open(p, "w", encoding="utf-8").write(s.replace('"empreinte_contenu"', '"empreinte_du_contenu"', 1))
PY
verifier "@security schéma de la copie modifié à la main : gate contrat rouge, nommé" \
  bash -c 'sortie="$(DF_CONTRAT_CIBLE="$1" DF_CONTRAT_ETAPES=comparer bash "$2/harness/run-contract.sh" 2>&1)" && exit 1; printf "%s" "$sortie" | grep -q "openapi/copie.schema.json dérive du code"' _ "$C" "$RACINE"

fin 1.5
