#!/usr/bin/env bash
# S0.19 — contrôles structurels de l'émission dans `verify` (harness/ajout-seul.py, contrôle G2
# étendu, et FIS1) : aucune migration ni aucun code ne désactive, ne supprime ni ne remplace les
# déclencheurs des tables en ajout seul, hors d'une migration nommée qui les recrée à l'identique ;
# chaque table en ajout seul a ses deux déclencheurs ; aucune ne cite une table effaçable ; aucune
# durée de conservation n'est écrite dans une migration. La preuve des refus en base (deux modes)
# est dans le gate `integration` (adaptateurs/tests/emission.rs). Chaque défaut est posé dans une
# COPIE du dépôt, jamais dans le dépôt.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
trap nettoyer_copies EXIT
echo "[S0.19]"

verify_rouge() { local sortie; sortie="$(bash "$1/harness/verify.sh")" && return 1; printf '%s' "$sortie" | grep -qF -- "$2"; }
verify_vert() { bash "$1/harness/verify.sh" | grep -q "🟢"; }
migration() {  # migration <copie> <nom> <contenu up> : pose NNNN_nom.up.sql et sa réversion
  printf '%s\n' "$3" > "$1/database/migrations/pending/0399_$2.up.sql"
  printf -- '-- réversion d essai\nSELECT 1;\n' > "$1/database/migrations/pending/0399_$2.down.sql"
}
TABLE_ESSAI='CREATE TABLE essai_ajout_seul (id UUID NOT NULL, compte_id UUID NOT NULL REFERENCES compte (id), PRIMARY KEY (compte_id, id));'
LIGNE='CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON essai_ajout_seul FOR EACH ROW EXECUTE FUNCTION ajout_seul('"'rattachee'"');'
VIDAGE='CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON essai_ajout_seul FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('"'rattachee'"');'

# --- @happy
verifier "@happy dépôt : verify vert ; trois tables en ajout seul reconnues (document_emis, certification, echeance_conservation)" \
  bash -c 'bash "$1/harness/verify.sh" | grep -q "🟢" && python3 -I "$1/harness/ajout-seul.py" "$1" --tables > "$2" && for t in certification document_emis echeance_conservation; do grep -qx "$t" "$2" || exit 1; done' _ "$RACINE" "$(mktemp)"
C="$(copie_du_depot)"; migration "$C" essai "$TABLE_ESSAI
$LIGNE
$VIDAGE"
verifier "@happy une table neuve en ajout seul qui reprend la fonction par ses deux déclencheurs : verify vert" verify_vert "$C"

# --- @negative : migration d'essai qui désactive, supprime ou remplace un déclencheur
C="$(copie_du_depot)"; migration "$C" essai 'ALTER TABLE document_emis DISABLE TRIGGER ajout_seul_ligne;'
verifier "@negative migration qui désactive un déclencheur : verify rouge (G2 étendu), fichier nommé" \
  verify_rouge "$C" 'G2E: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; migration "$C" essai 'ALTER TABLE document_emis ENABLE REPLICA TRIGGER ajout_seul_ligne;'
verifier "@negative migration qui passe un déclencheur en mode réplication (muet) : verify rouge" verify_rouge "$C" 'G2E: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; migration "$C" essai 'DROP TRIGGER IF EXISTS ajout_seul_table ON certification;'
verifier "@negative migration qui supprime un déclencheur : verify rouge" verify_rouge "$C" 'G2E: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; migration "$C" essai 'CREATE OR REPLACE FUNCTION ajout_seul() RETURNS trigger LANGUAGE plpgsql AS $f$ BEGIN RETURN OLD; END $f$;'
verifier "@negative migration qui remplace la fonction : verify rouge" verify_rouge "$C" 'G2E: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; migration "$C" essai 'DROP TABLE document_emis CASCADE;'
verifier "@negative migration qui retire une table en ajout seul : verify rouge" verify_rouge "$C" 'G2E: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; printf '\npub const COUPER: &str = "ALTER TABLE document_emis DISABLE TRIGGER ALL";\n' >> "$C/adaptateurs/src/emission.rs"
verifier "@negative code du programme qui coupe les déclencheurs : verify rouge" verify_rouge "$C" 'G2E: adaptateurs/src/emission.rs'
C="$(copie_du_depot)"; printf '\npub const REPLIQUE: &str = "SET session_replication_role = replica";\n' >> "$C/adaptateurs/src/emission.rs"
verifier "@negative code qui passe en réplication (déclencheurs muets) : verify rouge" verify_rouge "$C" 'G2E: adaptateurs/src/emission.rs'

# --- @edge
C="$(copie_du_depot)"
python3 - "$C" <<'PY'
import re, sys
from pathlib import Path
c = Path(sys.argv[1]) / "database/migrations/pending"
f = re.search(r"CREATE FUNCTION ajout_seul\(\).*?\$fonction\$;", (c / "0300_emission.up.sql").read_text(), re.S).group(0)
identique = f.replace("CREATE FUNCTION", "CREATE OR REPLACE FUNCTION", 1)
(c / "0399_recreer_ajout_seul.up.sql").write_text(identique + "\n")
(c / "0399_recreer_ajout_seul.down.sql").write_text("SELECT 1;\n")
(c / "0398_recreer_ajout_seul_altere.up.sql").write_text(identique.replace("TOUJOURS", "parfois").replace("RAISE EXCEPTION 'ajout seul : une ligne de % ne se modifie jamais', TG_TABLE_NAME;", "RETURN NEW;") + "\n")
(c / "0398_recreer_ajout_seul_altere.down.sql").write_text("SELECT 1;\n")
PY
verifier "@edge migration nommée « recreer_ajout_seul » à l'identique : admise ; recréation altérée : verify rouge, nommée" \
  bash -c 'o="$(bash "$1/harness/verify.sh")"; printf "%s" "$o" | grep -q "G2E: database/migrations/pending/0398_recreer_ajout_seul_altere.up.sql" && ! printf "%s" "$o" | grep -q "0399_recreer_ajout_seul.up.sql"' _ "$C"
C="$(copie_du_depot)"; migration "$C" essai "$TABLE_ESSAI
$LIGNE"
verifier "@edge table en ajout seul sans le déclencheur de vidage : verify rouge" verify_rouge "$C" 'G2E: essai_ajout_seul : déclencheur ajout_seul_table (TRUNCATE) absent'
C="$(copie_du_depot)"; migration "$C" essai "$TABLE_ESSAI
CREATE TRIGGER ajout_seul_ligne BEFORE DELETE ON essai_ajout_seul FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
$VIDAGE"
verifier "@edge déclencheur de ligne qui ne couvre pas la modification : verify rouge" verify_rouge "$C" 'G2E: essai_ajout_seul : ajout_seul_ligne doit être BEFORE INSERT OR UPDATE OR DELETE'
C="$(copie_du_depot)"; migration "$C" essai 'CREATE TABLE essai_duree (id INTEGER, conservation_mois INTEGER DEFAULT 120);'
verifier "@edge durée de conservation par défaut dans une migration : FIS1 rouge" verify_rouge "$C" 'FIS1: database/migrations/pending/0399_essai.up.sql'
C="$(copie_du_depot)"; migration "$C" essai "SELECT CURRENT_DATE + INTERVAL '10 years';"
verifier "@edge durée écrite en intervalle dans une migration : FIS1 rouge" verify_rouge "$C" 'FIS1: database/migrations/pending/0399_essai.up.sql'

# --- @security : règle de structure des clés étrangères
C="$(copie_du_depot)"; migration "$C" essai "CREATE TABLE essai_ajout_seul (id UUID NOT NULL, compte_id UUID NOT NULL REFERENCES compte (id), client_id UUID NOT NULL, PRIMARY KEY (compte_id, id), FOREIGN KEY (compte_id, client_id) REFERENCES client (compte_id, id));
$LIGNE
$VIDAGE"
verifier "@security table d'essai en ajout seul avec une clé étrangère vers client : verify rouge" \
  verify_rouge "$C" 'G2E: essai_ajout_seul (ajout seul) cite client, table effaçable'
C="$(copie_du_depot)"; sed -i 's/^    client UUID,$/    client UUID REFERENCES compte (id),/' "$C/database/migrations/pending/0300_emission.up.sql"
verifier "@security la colonne client porte une clé étrangère : verify rouge" verify_rouge "$C" 'G2E: document_emis.client porte une clé étrangère'
C="$(copie_du_depot)"; migration "$C" essai 'ALTER TABLE certification ADD COLUMN client_id UUID REFERENCES client (id);'
verifier "@security clé ajoutée plus tard vers une table effaçable : verify rouge" verify_rouge "$C" 'G2E: certification (ajout seul) cite client, table effaçable'
C="$(copie_du_depot)"; rm "$C/harness/ajout-seul.py"
verifier "@security contrôle absent : verify rouge, jamais un vert muet" verify_rouge "$C" 'G2E: harness/ajout-seul.py absent'

fin S0.19
