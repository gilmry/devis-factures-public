-- Story 4.8 — la réponse notée à un devis envoyé (ADR-017) : sa trace (accepté ou refusé, date et
-- heure du service, « notée par le professionnel », document émis concerné), EN AJOUT SEUL, variante
-- « rattachée » : elle suit son document émis (seule clé étrangère : vers `document_emis`, en ajout
-- seul, et vers `compte`). Une réponse par document : la seconde est refusée par la clé primaire.
-- L'horodatage est écrit par le service (aucun NOW() ici).
CREATE TABLE reponse_devis (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    reponse TEXT NOT NULL CHECK (reponse IN ('accepte', 'refuse')),
    notee_le TIMESTAMPTZ NOT NULL,
    notee_par TEXT NOT NULL CHECK (notee_par = 'professionnel'),
    PRIMARY KEY (compte_id, document_id),
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT
);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON reponse_devis
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON reponse_devis
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');

ALTER TABLE reponse_devis ENABLE ROW LEVEL SECURITY;
ALTER TABLE reponse_devis FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON reponse_devis
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

-- Mode « par rôle » : le rôle du propriétaire n'a ni la modification, ni la suppression, ni le vidage.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON reponse_devis FROM devis_factures_proprietaire';
  END IF;
END
$$;
