#!/usr/bin/env bash
# Story 1.7 — effacer à l'échéance (ADR-017, points 4 à 6, amendée le 2026-11-23 : arbitrage
# S12V1-E20, modalité (a)). Part « harnais » de ses quatre classes : ce qui se lit dans les fichiers.
#   - La règle d'ajout seul n'est amendée que par UNE migration NOMMÉE, que le contrôle G2 étendu
#     (harness/ajout-seul.py) reconnaît par son nom exact et relit par une empreinte épinglée ; sa
#     réversion rend le texte de la migration créatrice à l'identique ; rien d'autre ne l'assouplit.
#   - La tâche est éteinte par défaut : aucun script du harnais ni du déploiement ne l'allume.
#   - L'accès de la tâche est énuméré (S0.9) ; `journal_effacement` est déclarée globale (PRO1).
# La preuve en base (deux modes d'isolation, données antidatées) est dans le gate `integration`
# (adaptateurs/tests/fermeture.rs). Chaque défaut est posé dans une COPIE du dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[1.7]"
M=database/migrations/pending
AMENDEMENT=1201_amender_ajout_seul_droit_encaissement

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
verify_vert() { bash "$1/harness/verify.sh" | grep -q "🟢"; }
# recreation <copie> <numéro> <fichier source du texte> : pose NNNN_recreer_ajout_seul, qui recrée la
# fonction au texte du fichier source (création de 0300, ou remplacement de 1201).
recreation() {
  python3 -I - "$1/$M" "$2" "$3" <<'PY'
import re, sys
from pathlib import Path
c, numero, source = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
f = re.search(r"CREATE (?:OR REPLACE )?FUNCTION ajout_seul\(\).*?\$fonction\$;", (c / source).read_text(encoding="utf-8"), re.S).group(0)
f = re.sub(r"^CREATE (?:OR REPLACE )?FUNCTION", "CREATE OR REPLACE FUNCTION", f)
(c / f"{numero}_recreer_ajout_seul.up.sql").write_text(f + "\n", encoding="utf-8")
(c / f"{numero}_recreer_ajout_seul.down.sql").write_text("SELECT 1;\n", encoding="utf-8")
PY
}

# --- @happy
verifier "@happy dépôt : verify vert avec l'amendement nommé ; droit_encaissement et journal_effacement reconnues en ajout seul" \
  bash -c 'bash "$1/harness/verify.sh" | grep -q "🟢" && python3 -I "$1/harness/ajout-seul.py" "$1" --tables > "$2" && grep -qx droit_encaissement "$2" && grep -qx journal_effacement "$2"' _ "$RACINE" "$(mktemp)"
verifier "@happy l'amendement ne touche à aucun déclencheur : il remplace la fonction, et rien d'autre" \
  bash -c '! sed "s/--.*//" "$1/$2/$3.up.sql" | grep -qiE "TRIGGER[[:space:]]+ajout_seul|DROP[[:space:]]|ALTER[[:space:]]+TABLE|CREATE[[:space:]]+TABLE"' _ "$RACINE" "$M" "$AMENDEMENT"
C="$(copie_du_depot)"; recreation "$C" 1249 "$AMENDEMENT.up.sql"
verifier "@happy recréation à l'identique APRÈS l'amendement, au texte amendé : admise" verify_vert "$C"

# --- @negative
C="$(copie_du_depot)"; sed -i "s/ELSIF TG_TABLE_NAME = 'droit_encaissement' THEN/ELSIF TG_TABLE_NAME = 'paiement' THEN/" "$C/$M/$AMENDEMENT.up.sql"
verifier "@negative amendement dont une condition est changée : verify rouge (G2 étendu), fichier nommé" \
  verify_rouge "$C" "G2E: $M/$AMENDEMENT.up.sql : amendement de ajout_seul dont le texte n'est pas celui que le contrôle a épinglé"
C="$(copie_du_depot)"; sed -i "s/NOT (plus_tardive < CURRENT_DATE)/NOT (plus_tardive <= CURRENT_DATE)/" "$C/$M/$AMENDEMENT.up.sql"
verifier "@negative amendement qui laisse effacer le jour même de l'échéance : verify rouge" verify_rouge "$C" "G2E: $M/$AMENDEMENT.up.sql"
C="$(copie_du_depot)"; cp "$C/$M/$AMENDEMENT.up.sql" "$C/$M/1203_amender_ajout_seul_encore.up.sql"; printf 'SELECT 1;\n' > "$C/$M/1203_amender_ajout_seul_encore.down.sql"
verifier "@negative second fichier d'amendement, même au texte épinglé : verify rouge (un seul nom est admis)" \
  verify_rouge "$C" "G2E: $M/1203_amender_ajout_seul_encore.up.sql"
C="$(copie_du_depot)"; sed -i "s/ne se modifie jamais/ne se modifie plus/" "$C/$M/$AMENDEMENT.down.sql"
verifier "@negative réversion de l'amendement qui ne rend pas le texte de la migration créatrice : verify rouge, nommée" \
  verify_rouge "$C" "G2E: $M/$AMENDEMENT.down.sql : réversion de l'amendement qui ne rend pas ajout_seul à l'identique de sa création"
C="$(copie_du_depot)"; printf '\nDROP TRIGGER ajout_seul_ligne ON droit_encaissement;\n' >> "$C/$M/$AMENDEMENT.up.sql"
verifier "@negative amendement qui retire aussi un déclencheur : verify rouge (seul le remplacement de la fonction y est permis)" \
  verify_rouge "$C" "G2E: $M/$AMENDEMENT.up.sql"
C="$(copie_du_depot)"; printf '\nALTER TABLE droit_encaissement DISABLE TRIGGER ajout_seul_ligne;\n' >> "$C/$M/$AMENDEMENT.down.sql"
verifier "@negative réversion de l'amendement qui désactive un déclencheur : verify rouge" verify_rouge "$C" "G2E: $M/$AMENDEMENT.down.sql"

# --- @edge
C="$(copie_du_depot)"; recreation "$C" 1249 0300_emission.up.sql
verifier "@edge recréation APRÈS l'amendement au texte d'AVANT (elle le déferait en silence) : verify rouge, nommée" \
  verify_rouge "$C" "G2E: $M/1249_recreer_ajout_seul.up.sql : migration de recréation qui ne recrée pas ajout_seul à l'identique"
C="$(copie_du_depot)"; recreation "$C" 0399 "$AMENDEMENT.up.sql"
verifier "@edge recréation AVANT l'amendement au texte amendé (elle l'anticiperait) : verify rouge" \
  verify_rouge "$C" "G2E: $M/0399_recreer_ajout_seul.up.sql"
C="$(copie_du_depot)"; sed -i "s/^EMPREINTE_AMENDEMENT = .*/EMPREINTE_AMENDEMENT = \"\"/" "$C/harness/ajout-seul.py"
verifier "@edge empreinte retirée du contrôle : l'amendement n'est plus admis (jamais un vert muet)" verify_rouge "$C" "G2E: $M/$AMENDEMENT.up.sql"

# --- @security
aucun_script_n_allume() {
  # Le nom du réglage ne paraît dans aucun script du harnais ni du déploiement (hors ce test), et
  # la valeur qui allume n'est écrite dans aucun fichier d'environnement suivi.
  ! grep -rIl 'DF_EFFACEMENT_A_ECHEANCE' "$RACINE/harness" "$RACINE/deploiement" "$RACINE/.github" 2>/dev/null | grep -v '/harness/tests/s1-7\.sh$' | grep -q . \
    && grep -qx 'DF_EFFACEMENT_A_ECHEANCE=' "$RACINE/.env.example"
}
verifier "@security aucun script du harnais, du déploiement ni de la CI ne pose le réglage qui allume la tâche ; .env.example le laisse vide" aucun_script_n_allume
verifier "@security l'interrupteur est strict : une seule valeur exacte allume, toute autre est refusée au démarrage" \
  bash -c "grep -q 'Some(v) if v == VALEUR_ALLUMEE => Ok(Self::Allumee)' '$RACINE/domaine/src/effacement.rs' && grep -q 'None | Some(\"\") => Ok(Self::Eteinte)' '$RACINE/domaine/src/effacement.rs' && grep -q 'interrupteur_depuis_env().unwrap_or_else(|e| refus(e))' '$RACINE/http/src/main.rs'"
verifier "@security l'effacement est un accès hors propriétaire énuméré, avec sa raison (liste de S0.9)" \
  bash -c "grep -q 'AccesPlateforme::EffacementAEcheance => \"tâche d' '$RACINE/adaptateurs/src/proprietaire.rs' && grep -q 'AccesPlateforme::EffacementAEcheance => \"effacement\"' '$RACINE/adaptateurs/src/proprietaire.rs'"
verifier "@security journal_effacement est déclarée table globale, avec sa raison (PRO1), et sa migration ne crée ni colonne de contenu ni clé étrangère" \
  bash -c "grep -qE '^journal_effacement : .{40,}' '$RACINE/database/tables-globales.txt' && ! sed 's/--.*//' '$RACINE/$M/1202_journal_effacement.up.sql' | grep -qiE 'REFERENCES|TEXT|BYTEA|JSON|adresse|numero|montant|instantane'"
verifier "@security aucune route ne déclenche l'effacement : la tâche n'est lancée qu'au démarrage du serveur" \
  bash -c "! grep -rn 'effacement' '$RACINE/http/src/catalogue.rs' '$RACINE/http/src/openapi.rs' | grep -q . && [ \"\$(grep -rl 'EffacerAEcheance {' '$RACINE/http/src' | wc -l)\" = 1 ]"

fin 1.7
