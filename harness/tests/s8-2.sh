#!/usr/bin/env bash
# Story 8.2 — extraire les documents conservés d'un compte fermé (FR-009 ; ADR-017, point 7).
# Part « harnais » de ses quatre classes : ce qui se lit dans les fichiers, et le programme de
# relecture `harness/relire-copie.py` éprouvé sur le périmètre « documents-conserves ».
#   - L'archive est au format de la copie de 1.5, périmètre « documents-conserves » : l'en-tête, la
#     date de fermeture du compte, `documents_emis`, `echeances` ; aucune section effacée à la
#     fermeture n'y figure, pas même vide. Son schéma est une sortie générée, comparée par le gate
#     `contrat`.
#   - La commande est une commande d'exploitation (`server exploitation extraire`) : aucune route,
#     aucun écran, aucun courriel ; la trace s'écrit avant que l'archive ne reçoive son nom.
#   - La trace (`trace_extraction`, migration 1301) est une table globale déclarée, en ajout seul,
#     jamais effacée (ni par la fermeture, ni par l'effacement à l'échéance de 1.7).
# L'extraction elle-même (compte fermé de la base d'essai, archive relue, trace) est jouée sur le
# binaire livré par le gate `integration` (http/tests/exploitation.rs, deux modes d'isolation), qui
# fait relire l'archive réelle hors du service, et en base par adaptateurs/tests/fermeture.rs.
# Chaque défaut est posé dans une COPIE du dépôt ou dans une archive synthétique, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap 'nettoyer_copies; rm -rf "$T"' EXIT
echo "[8.2]"
T="$(mktemp -d "${TMPDIR:-/tmp}/df-conserves-$$.XXXXXX")"
RELIRE="$RACINE/harness/relire-copie.py"
SCHEMA="$RACINE/openapi/documents-conserves.schema.json"
M=database/migrations/pending
MIG=1301_trace_extraction

# fabriquer <défaut> <archive> : une archive synthétique de documents conservés, avec au plus un défaut nommé.
fabriquer() {
  python3 -I - "$1" "$2" "$SCHEMA" "$RACINE/openapi/copie.schema.json" <<'PY'
import hashlib, json, sys, zipfile
defaut, sortie, schema_chemin, schema_copie = sys.argv[1:5]
schema = open(schema_chemin, encoding="utf-8").read()
inst = '{"contenu":"essai"}'
doc = {
    "id": "00000000-0000-4000-8000-000000000001", "type_document": "facture", "etat_emission": "emis",
    "etat_suivi": "emise", "origine_id": None, "reference": "F-1", "emis_le": "2026-01-31",
    "document_origine": None, "client": None, "fuseau": "Etc/UTC", "base_des_fuseaux": "essai",
    "profil_code": "XX", "profil_revision": 1, "profil_empreinte": "0" * 64, "coeur_version": "0.5.0",
    "coeur_empreinte": "1" * 64, "instantane": inst, "empreinte_contenu": hashlib.sha256(inst.encode()).hexdigest(),
    "paiements": [], "remises": [], "reponse": None, "fichier": "documents/facture-F-1.pdf", "motif_absence": None,
}
attente = dict(doc, id="00000000-0000-4000-8000-000000000003", etat_emission="en_attente_de_certification",
               reference=None, fichier=None, motif_absence="document_non_emis")
entete = {"format": "devis-factures.copie", "version_format": 1, "produite_le": "2026-11-23T09:00:00Z", "perimetre": "documents-conserves"}
ferme = "2026-11-01T08:00:00Z"
echeances = [{"document_id": doc["id"], "echeance": "2036-01-31"}, {"document_id": attente["id"], "echeance": None}]
donnees = dict(entete, compte_ferme_le=ferme, documents_emis=[doc, attente], echeances=echeances)
manifeste_entete = dict(entete, compte_ferme_le=ferme)
if defaut == "aucun_document":
    donnees["documents_emis"], donnees["echeances"] = [], []
if defaut in ("clients_vide", "entreprise_nulle", "brouillons_vide", "section_et_schema_complaisant"):
    cle = {"clients_vide": "clients", "entreprise_nulle": "entreprise", "brouillons_vide": "brouillons", "section_et_schema_complaisant": "clients"}[defaut]
    donnees[cle] = None if cle == "entreprise" else []
if defaut == "section_et_schema_complaisant":
    # Un schéma embarqué retouché pour laisser passer la section : la relecture ne s'y fie pas.
    s = json.loads(schema); s["$defs"]["ConservesDonnees"]["properties"]["clients"] = {"type": "array"}; schema = json.dumps(s)
if defaut == "schema_de_la_copie":
    # Le schéma de la copie d'un compte ouvert, embarqué à la place : les sections y seraient permises.
    schema = open(schema_copie, encoding="utf-8").read()
    donnees = dict(entete, profil=None, entreprise=None, identifiants_legaux=[], clients=[], prestations=[], brouillons=[], documents_emis=[doc, attente])
if defaut == "sans_fermeture":
    del donnees["compte_ferme_le"]
if defaut == "fermeture_differe":
    manifeste_entete["compte_ferme_le"] = "2026-10-01T08:00:00Z"
if defaut == "echeance_manquante":
    donnees["echeances"] = echeances[:1]
if defaut == "echeance_en_desordre":
    donnees["echeances"] = echeances[::-1]
if defaut == "echeance_pas_une_date":
    donnees["echeances"] = [dict(echeances[0], echeance="dans dix ans"), echeances[1]]
if defaut == "echeance_d_un_autre":
    donnees["echeances"] = [dict(echeances[0], document_id="00000000-0000-4000-8000-0000000000ff"), echeances[1]]
if defaut == "adresse":
    donnees["adresse_de_contact"] = "awa@exemple.invalid"
if defaut == "perimetre_inconnu":
    donnees["perimetre"] = "tout"; manifeste_entete["perimetre"] = "tout"
texte = json.dumps(donnees, ensure_ascii=False, indent=2)
if defaut == "empreinte_contenu":
    texte = texte.replace(doc["empreinte_contenu"], "f" * 64)
entrees = [("LISEZMOI.txt", "Documents conservés d'essai.\n".encode()), ("donnees.json", texte.encode()), ("schema/donnees.schema.json", schema.encode())]
if defaut not in ("aucun_document", "fichier_absent"):
    entrees.append(("documents/facture-F-1.pdf", b"%PDF-1.7 essai"))
if defaut == "fichier_en_trop":
    entrees.append(("documents/intrus.pdf", b"%PDF-1.7 intrus"))
liste = [{"nom": n, "taille": len(o), "sha256": hashlib.sha256(o).hexdigest()} for n, o in entrees]
manifeste = json.dumps(dict(manifeste_entete, fichiers=liste, complet=defaut != "pas_complet")).encode()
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
verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
sans() { sed 's/--.*//' "$1"; }

# --- @happy
verifier "@happy dépôt : verify vert avec la commande, la table de trace et sa migration" bash -c 'bash "$1/harness/verify.sh" | grep -q "🟢"' _ "$RACINE"
fabriquer aucun "$T/bonne.zip"
verifier "@happy archive de documents conservés bien formée : complète et relisible (code 0), dite comme telle" \
  bash -c 'python3 -I "$1" "$2" | grep -q "documents conservés : 🟢.*compte fermé le 2026-11-01T08:00:00Z"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy --resume : documents, échéances (une par document, null dite), fichier absent et son motif" \
  bash -c 'python3 -I "$1" "$2" --resume | python3 -I -c "import json,sys; r=json.load(sys.stdin); a=\"00000000-0000-4000-8000-000000000001\"; b=\"00000000-0000-4000-8000-000000000003\"; assert r[\"perimetre\"]==\"documents-conserves\" and r[\"documents_emis\"]==[a,b] and r[\"echeances\"]=={a:\"2036-01-31\",b:None} and r[\"sans_fichier\"]=={b:\"document_non_emis\"} and r[\"fichiers\"]==[\"documents/facture-F-1.pdf\"], r"' _ "$RELIRE" "$T/bonne.zip"
verifier "@happy le schéma commité est un JSON Schema 2020-12 autonome, fermé, qui exige la date de fermeture et les échéances" \
  bash -c 'python3 -I -c "import json,sys; s=json.load(open(sys.argv[1])); t=json.dumps(s); d=s[\"\$defs\"][\"ConservesDonnees\"]; assert s[\"\$schema\"].endswith(\"2020-12/schema\") and \"#/components/\" not in t and d[\"additionalProperties\"] is False and sorted(d[\"required\"])==sorted(d[\"properties\"])==[\"compte_ferme_le\",\"documents_emis\",\"echeances\",\"format\",\"perimetre\",\"produite_le\",\"version_format\"]" "$1"' _ "$SCHEMA"
verifier "@happy le schéma est une sortie : exporté par le programme, comparé par le gate contrat, lu par FIS1 et TI1" \
  bash -c 'grep -q -- "--documents-conserves > " "$1/harness/run-contract.sh" && grep -q "openapi/documents-conserves.schema.json" "$1/harness/fis1.py" && grep -q "openapi/documents-conserves.schema.json" "$1/harness/termes.py"' _ "$RACINE"
verifier "@happy l'extraction est jouée par le gate integration sur le binaire livré, et son archive réelle relue hors du service" \
  bash -c 'grep -q "DF_ARCHIVE_TEMOIN=/temoin" "$1/harness/run-integration.sh" && grep -q "relire-copie.py\" \"\$TEMOIN/documents-conserves-\$mode.zip\"" "$1/harness/run-integration.sh" && grep -q "\"exploitation\", \"extraire\"" "$1/http/tests/exploitation.rs"' _ "$RACINE"
verifier "@happy la migration 1301 a sa réversion, qui retire la table et la politique de lecture du journal" \
  bash -c 'sans() { sed "s/--.*//" "$1"; }; sans "$1/$2/$3.down.sql" | grep -q "DROP TABLE IF EXISTS trace_extraction" && sans "$1/$2/$3.down.sql" | grep -q "DROP POLICY"' _ "$RACINE" "$M" "$MIG"

# --- @negative
verifier "@negative section « clients » présente, même vide : refus nommé" rouge clients_vide "clients"
verifier "@negative section « entreprise » présente, même nulle : refus nommé" rouge entreprise_nulle "entreprise"
verifier "@negative section « brouillons » présente, même vide : refus nommé" rouge brouillons_vide "brouillons"
verifier "@negative date de fermeture absente : refus" rouge sans_fermeture "compte_ferme_le"
verifier "@negative une échéance manque : refus nommé" rouge echeance_manquante "echeances"
verifier "@negative une échéance qui n'est pas une date : refus" rouge echeance_pas_une_date "une date ou null"
verifier "@negative un fichier annoncé absent de l'archive : refus" rouge fichier_absent "facture-F-1.pdf"
verifier "@negative manifeste sans la marque « complet » : incomplète" rouge pas_complet "complet"
verifier "@negative contenu figé altéré (empreinte de contenu) : refus" rouge empreinte_contenu "empreinte"

# --- @edge
fabriquer aucun_document "$T/vide.zip"
verifier "@edge aucun document conservé : archive complète, sections vides, dite comme telle" \
  bash -c 'python3 -I "$1" "$2" | grep -q "🟢.*0 document(s) émis"' _ "$RELIRE" "$T/vide.zip"
verifier "@edge échéances dans un autre ordre que les documents : refus" rouge echeance_en_desordre "echeances"
verifier "@edge échéance d'un document qui n'est pas dans l'archive : refus" rouge echeance_d_un_autre "echeances"
verifier "@edge date de fermeture différente au manifeste : refus nommé" rouge fermeture_differe "compte_ferme_le"
verifier "@edge périmètre inconnu : refus, jamais relu comme l'un des deux" rouge perimetre_inconnu "périmètre inconnu"
verifier "@edge la copie d'un compte ouvert (1.5) se relit toujours : son test du socle est vert" bash -c 'bash "$1/harness/tests/s1-5.sh" | grep -q "socle 1.5: 🟢"' _ "$RACINE"
verifier "@edge l'archive n'est jamais écrasée : fichier neuf (create_new), nom donné par lien dur, trace écrite avant le nom" \
  bash -c 'f="$1/http/src/exploitation.rs"; code="$(sed "/#\[cfg(test)\]/q" "$f")"; a=$(printf "%s\n" "$code" | grep -n "cas.tracer(" | head -1 | cut -d: -f1); b=$(printf "%s\n" "$code" | grep -n "std::fs::hard_link(" | head -1 | cut -d: -f1); [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ] && printf "%s\n" "$code" | grep -q "create_new(true)"' _ "$RACINE"

# --- @security
verifier "@security section effacée ET schéma embarqué retouché pour la laisser passer : refus quand même (la relecture ne se fie pas au schéma apporté)" \
  rouge section_et_schema_complaisant "clients"
verifier "@security schéma de la copie d'un compte ouvert embarqué à la place, sections vides : refus" rouge schema_de_la_copie "présente dans des documents conservés"
verifier "@security adresse de contact glissée dans les données : hors du schéma, refus" rouge adresse "adresse_de_contact"
verifier "@security fichier de documents/ sans document : refus" rouge fichier_en_trop "intrus"
C="$(copie_du_depot)"; python3 -I - "$C/openapi/documents-conserves.schema.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1], encoding="utf-8")); s["$defs"]["ConservesDonnees"]["properties"]["clients"] = {"type": "array"}
open(sys.argv[1], "w", encoding="utf-8").write(json.dumps(s, ensure_ascii=False, indent=2) + "\n")
PY
verifier "@security schéma commité modifié à la main : la garde du contrat le compare au schéma généré (défaut posé dans une copie, comparaison présente)" \
  bash -c '! diff -q "$1/openapi/documents-conserves.schema.json" "$2/openapi/documents-conserves.schema.json" >/dev/null && grep -q "diff -q \"\$tmp/conserves.schema.json\" \"\$CIBLE/openapi/documents-conserves.schema.json\"" "$2/harness/run-contract.sh"' _ "$C" "$RACINE"
verifier "@security aucune route, aucun contrat : l'extraction n'est ni au catalogue des routes ni dans openapi/api.json" \
  bash -c '! grep -n "extraire\|extraction\|documents.conserves\|Conserves" "$1/http/src/catalogue.rs" "$1/http/src/openapi.rs" "$1/openapi/api.json" "$1/frontend/src/genere/api.ts" | grep -q . && ! grep -n "actix_web\|HttpResponse\|web::" "$1/http/src/exploitation.rs" "$1/http/src/documents_conserves.rs" | grep -q .' _ "$RACINE"
verifier "@security la commande n'envoie rien : ni file des courriels ni envoi dans son code ; aucune option de destinataire" \
  bash -c 'code="$(sed "/#\[cfg(test)\]/q" "$1/http/src/exploitation.rs")"; ! printf "%s\n" "$code" | grep -q "BoiteEnvoi\|Facteur\|lettre::\|smtp" && ! grep -v "^[[:space:]]*//" "$1/application/src/extraction.rs" "$1/adaptateurs/src/extraction.rs" | grep -q "courriel\|BoiteEnvoi\|Facteur"' _ "$RACINE"
verifier "@security la trace est une table globale déclarée, avec sa raison, hors des listes de la fermeture" \
  bash -c 'grep -q "^trace_extraction[[:space:]]*:" "$1/database/tables-globales.txt" && ! sed -n "/pub const EFFACEES/,/];/p;/pub const GARDEES/,/];/p" "$1/adaptateurs/src/fermeture.rs" | grep -q "trace_extraction"' _ "$RACINE"
verifier "@security la trace est en ajout seul (déclencheurs), sous politique forcée, sans droit pour le rôle propriétaire, et ne garde que des empreintes" \
  bash -c 'u="$(sed "s/--.*//" "$1/$2/$3.up.sql")"; printf "%s" "$u" | grep -q "ajout_seul" && printf "%s" "$u" | grep -q "FORCE ROW LEVEL SECURITY" && printf "%s" "$u" | grep -q "REVOKE" && printf "%s" "$u" | grep -q "empreinte_adresse" && ! printf "%s" "$u" | grep -qiE "adresse_de_contact|adresse_de_remise|NOW\(\)|SERIAL|DISABLE"' _ "$RACINE" "$M" "$MIG"
verifier "@security l'effacement à l'échéance (1.7) et la fermeture n'écrivent ni n'effacent la trace" \
  bash -c '! grep -n "trace_extraction" "$1/adaptateurs/src/effacement.rs" "$1/adaptateurs/src/fermeture.rs" | grep -q .' _ "$RACINE"
verifier "@security l'accès « extraction » est énuméré, avec sa raison (liste de S0.9)" \
  bash -c "grep -q 'AccesPlateforme::Extraction => \"extraction\"' '$RACINE/adaptateurs/src/proprietaire.rs'"
aucun_script_n_extrait() {
  ! grep -rIlE 'exploitation[[:space:]]+extraire' "$RACINE/harness" "$RACINE/deploiement" "$RACINE/.github" 2>/dev/null | grep -v '/harness/tests/s8-2\.sh$' | grep -q .
}
verifier "@security aucun script du harnais, du déploiement ni de la CI ne lance l'extraction à la place de l'exploitant" aucun_script_n_extrait

fin 8.2
