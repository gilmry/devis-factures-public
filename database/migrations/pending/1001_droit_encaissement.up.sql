-- Story 6.13 — le droit sur l'encaissement né d'un paiement (FR-055, part « droit » ; FR-071).
-- Numéro pris dans la plage 1000 à 1049 (voie 1, Sprint 10).
--
-- Le droit est calculé par le service (le cœur, avec les valeurs du profil à la date du paiement) et
-- GARDÉ AVEC LE PAIEMENT, valeurs qui ont servi comprises (texte canonique). Il n'entre dans aucun
-- total du document. EN AJOUT SEUL, variante « rattachée » (ADR-017) : aucune ligne ne se modifie ni
-- ne s'efface ; le droit d'un paiement contre-passé est annulé avec lui (lu, jamais effacé).
--
-- Aucun libellé, montant ni seuil ici (FIS1) : tout vient du profil, par le service.
CREATE TABLE droit_encaissement (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    paiement_id UUID NOT NULL REFERENCES paiement (id) ON DELETE RESTRICT,
    prelevement TEXT NOT NULL,
    libelle TEXT NOT NULL,
    montant BIGINT NOT NULL,
    regle_attente TEXT,
    valeurs TEXT NOT NULL,
    PRIMARY KEY (paiement_id, prelevement)
);
CREATE INDEX droit_encaissement_compte ON droit_encaissement (compte_id, paiement_id);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON droit_encaissement
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON droit_encaissement
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');

ALTER TABLE droit_encaissement ENABLE ROW LEVEL SECURITY;
ALTER TABLE droit_encaissement FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON droit_encaissement
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON droit_encaissement FROM devis_factures_proprietaire';
  END IF;
END
$$;
