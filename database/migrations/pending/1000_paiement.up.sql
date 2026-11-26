-- Story 6.6 — paiements reçus (FR-055, part « paiement » ; NF-11). Numéro pris dans la plage 1000 à
-- 1049 (voie 1, Sprint 10).
--
-- Un paiement s'AJOUTE aux paiements d'un document émis (une facture), qui ne change pas. EN AJOUT
-- SEUL, variante « rattachée » (ADR-017) : aucune ligne ne se modifie ni ne s'efface ; un paiement
-- erroné se contre-passe (une ligne de somme opposée qui le cite, `contre_passe`). La table ne cite
-- que `document_emis` (en ajout seul), jamais le brouillon de la facture (effaçable, G2E).
--
-- Aucune liste de moyens ici (le moyen est une clé du profil, P10, contrôlée par le service), aucune
-- contrainte chiffrée ni valeur par défaut sur la somme (FIS1) : le signe est la règle du service.
-- Toutes les dates et l'instant d'écriture viennent du service (aucun NOW() ici).
CREATE TABLE paiement (
    id UUID PRIMARY KEY,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    date_paiement DATE NOT NULL,
    montant BIGINT NOT NULL,
    monnaie TEXT NOT NULL,
    moyen TEXT NOT NULL,
    note TEXT,
    contre_passe UUID REFERENCES paiement (id),
    enregistre_le TIMESTAMPTZ NOT NULL,
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT,
    -- Un paiement ne se contre-passe qu'une fois (deux écritures simultanées : la seconde est refusée).
    CONSTRAINT paiement_contre_passe_une_fois UNIQUE (contre_passe)
);
CREATE INDEX paiement_document ON paiement (compte_id, document_id, date_paiement);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON paiement
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON paiement
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');

ALTER TABLE paiement ENABLE ROW LEVEL SECURITY;
ALTER TABLE paiement FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON paiement
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

-- Mode « par rôle » : le rôle du propriétaire n'a ni la modification, ni la suppression, ni le vidage.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON paiement FROM devis_factures_proprietaire';
  END IF;
END
$$;
