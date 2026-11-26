-- Story 5.4 — remettre un document émis par courriel, le fichier en pièce jointe (ADR-012,
-- amendement 2 ; ADR-010, amendement 3). Numéro pris dans la plage 0850 à 0899 (voie B, Sprint 8).
--
-- 1. La file garde l'IDENTIFIANT du document émis, jamais le fichier : la tâche d'envoi le fabrique
--    depuis l'instantané au moment de l'envoi (rendu de 5.1), le joint, ne le garde pas. Une sorte
--    de plus, qui porte toujours son document ; les autres sortes n'en portent aucun.
ALTER TABLE courriel_sortant ADD COLUMN document_id UUID;
-- L'adresse de réponse : l'adresse confirmée du compte (défaut O6), pour la seule remise.
ALTER TABLE courriel_sortant ADD COLUMN repondre_a VARCHAR(254);
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_document
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant', 'code_reponse', 'remise_document'));
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_document_si_remise
    CHECK ((sorte = 'remise_document') = (document_id IS NOT NULL));
CREATE INDEX courriel_sortant_document ON courriel_sortant (compte_id, document_id) WHERE document_id IS NOT NULL;

-- 2. La trace d'une remise faite, EN AJOUT SEUL, variante « rattachée » (ADR-017) : le document
--    émis, la voie, le destinataire, le moment (écrit par le service, aucun NOW() ici) et le message
--    de la file qui l'a portée. Écrite par la tâche d'envoi quand le message est parti : par l'accès
--    de plateforme énuméré `envoi_courriels`, en ajout seulement ; lue par le propriétaire.
CREATE TABLE trace_remise (
    id UUID PRIMARY KEY,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    voie TEXT NOT NULL CHECK (voie = 'courriel'),
    destinataire VARCHAR(254) NOT NULL,
    courriel_id UUID NOT NULL,
    remise_le TIMESTAMPTZ NOT NULL,
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT
);
CREATE INDEX trace_remise_document ON trace_remise (compte_id, document_id);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON trace_remise
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON trace_remise
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');

ALTER TABLE trace_remise ENABLE ROW LEVEL SECURITY;
ALTER TABLE trace_remise FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON trace_remise
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
CREATE POLICY envoi_courriels ON trace_remise FOR INSERT
    WITH CHECK (current_setting('df.plateforme', true) = 'envoi_courriels');

-- Mode « par rôle » : le rôle du propriétaire n'a ni la modification, ni la suppression, ni le vidage.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON trace_remise FROM devis_factures_proprietaire';
  END IF;
END
$$;
