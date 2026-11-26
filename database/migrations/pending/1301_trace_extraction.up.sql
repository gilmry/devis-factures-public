-- Story 8.2 — la trace des extractions (ADR-017, point 7 ; « tables concernées » : `trace_extraction`
-- ne s'efface jamais). Numéro pris dans la plage 1300 à 1349 (voie 1, Sprint 13).
--
-- Une ligne par extraction des documents conservés d'un compte fermé : le moment, le compte, le
-- motif saisi par l'exploitant, la date de la demande, et des EMPREINTES (SHA-256) : celle de
-- l'adresse à laquelle l'archive se remet, celle de l'archive écrite. AUCUNE adresse en clair,
-- AUCUN contenu de document.
--
-- Table GLOBALE (database/tables-globales.txt) : elle survit au compte, effacement à l'échéance
-- compris (1.7). Elle nomme donc le compte par son identifiant, SANS clé étrangère et sans colonne
-- `compte_id` (comme journal_effacement) : elle n'est ni effacée ni gardée « avec le compte ».
--
-- EN AJOUT SEUL, variante 'journal' (migration 1201) : insertion seule ; modification, suppression
-- et vidage toujours refusés, quel que soit l'état du compte. JAMAIS EFFACÉE.
--
-- Qui y écrit : le seul accès de plateforme de la commande d'extraction (df.plateforme =
-- 'extraction'), par une politique forcée. Qui la lit : ce même accès, et celui de la commande
-- « violation » (story 8.1), en lecture seule, pour dire quels comptes une violation de cette table
-- touche. Le propriétaire d'un compte n'y voit rien, dans les deux modes ; en mode « par rôle »,
-- son rôle n'y a aucun droit.
CREATE TABLE trace_extraction (
    id UUID NOT NULL PRIMARY KEY,
    compte UUID NOT NULL,
    extrait_le TIMESTAMPTZ NOT NULL,
    motif VARCHAR(300) NOT NULL,
    demande_du DATE NOT NULL,
    empreinte_adresse VARCHAR(64),
    documents INTEGER NOT NULL,
    empreinte_archive VARCHAR(64) NOT NULL,
    CONSTRAINT trace_extraction_motif_ecrit CHECK (char_length(btrim(motif)) > 0),
    CONSTRAINT trace_extraction_documents_positif CHECK (documents >= 0),
    -- Une empreinte : soixante-quatre chiffres hexadécimaux, rien d'autre (jamais une adresse).
    CONSTRAINT trace_extraction_empreinte_adresse CHECK (empreinte_adresse IS NULL OR (char_length(empreinte_adresse) = 64 AND translate(empreinte_adresse, '0123456789abcdef', '') = '')),
    CONSTRAINT trace_extraction_empreinte_archive CHECK (char_length(empreinte_archive) = 64 AND translate(empreinte_archive, '0123456789abcdef', '') = '')
);
CREATE INDEX trace_extraction_par_compte ON trace_extraction (compte, extrait_le);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON trace_extraction
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('journal');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON trace_extraction
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('journal');

ALTER TABLE trace_extraction ENABLE ROW LEVEL SECURITY;
ALTER TABLE trace_extraction FORCE ROW LEVEL SECURITY;
CREATE POLICY extraction ON trace_extraction
    USING (current_setting('df.plateforme', true) = 'extraction')
    WITH CHECK (current_setting('df.plateforme', true) = 'extraction');
CREATE POLICY violation_lit ON trace_extraction FOR SELECT
    USING (current_setting('df.plateforme', true) = 'violation');

-- L'extraction dit combien de documents du compte ont déjà été effacés à leur échéance, et
-- reconnaît un compte effacé entier : elle LIT le journal des effacements, sans jamais y écrire
-- (la politique d'écriture de 1202 reste celle de la seule tâche d'effacement).
CREATE POLICY extraction_lit ON journal_effacement FOR SELECT
    USING (current_setting('df.plateforme', true) = 'extraction');

-- Mode « par rôle » : le rôle du propriétaire n'a aucun droit sur la trace (les droits par défaut
-- de 0003 lui en donnaient sur toute table neuve).
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE ALL ON trace_extraction FROM devis_factures_proprietaire';
  END IF;
END
$$;
