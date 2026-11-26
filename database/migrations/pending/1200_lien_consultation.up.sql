-- Story 5.7 — le client consulte et télécharge sa facture par un lien (ADR-019). Numéro pris dans la
-- plage 1200 à 1249 (voie 1 de la vague V12). Aucune table nouvelle : le lien de consultation est une
-- ligne de `lien_document` (créée par 5.5, migration 0750), usage `consultation`.
--
-- 1. L'usage s'élargit ; le lien de consultation porte sa date de fin de validité (calculée par le
--    service : aucune durée ici, FIS1) et le compteur des fichiers fabriqués, avec le début de sa
--    fenêtre (ADR-019, point 4). Le lien d'acceptation n'en porte pas : il vaut jusqu'à la validité
--    du devis (ADR-011).
ALTER TABLE lien_document DROP CONSTRAINT lien_document_usage_check;
ALTER TABLE lien_document ADD CONSTRAINT lien_document_usage_check CHECK (usage IN ('acceptation', 'consultation'));
ALTER TABLE lien_document ADD COLUMN valable_jusqu_au DATE;
ALTER TABLE lien_document ADD COLUMN fichiers_compte INTEGER NOT NULL DEFAULT 0 CHECK (fichiers_compte >= 0);
ALTER TABLE lien_document ADD COLUMN fichiers_depuis TIMESTAMPTZ;
ALTER TABLE lien_document ADD CONSTRAINT lien_document_validite_si_consultation
    CHECK ((usage = 'consultation') = (valable_jusqu_au IS NOT NULL));

-- 2. La trace d'une remise (`trace_remise`, 5.4, en ajout seul) reçoit une voie de plus : `lien`.
--    Chaque lien de consultation créé y laisse une ligne, sans destinataire (texte vide) et sans
--    message de la file. Les déclencheurs d'ajout seul ne sont pas touchés (G2E) : seules des
--    contraintes de valeur changent ; aucune ligne existante n'est modifiée.
ALTER TABLE trace_remise DROP CONSTRAINT IF EXISTS trace_remise_courriel_present;
ALTER TABLE trace_remise DROP CONSTRAINT trace_remise_voie_check;
ALTER TABLE trace_remise ADD CONSTRAINT trace_remise_voie_check CHECK (voie IN ('courriel', 'lien'));
ALTER TABLE trace_remise ALTER COLUMN courriel_id DROP NOT NULL;
ALTER TABLE trace_remise ADD CONSTRAINT trace_remise_courriel_si_courriel
    CHECK ((voie = 'courriel') = (courriel_id IS NOT NULL));
ALTER TABLE trace_remise ADD CONSTRAINT trace_remise_destinataire_si_courriel
    CHECK ((voie = 'lien') = (destinataire = ''));
