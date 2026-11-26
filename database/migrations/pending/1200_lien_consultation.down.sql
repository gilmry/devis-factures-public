-- Réversion de 1200 : lien de consultation (story 5.7).
--
-- `lien_document` est effaçable : ses liens de consultation sont retirés avec leurs colonnes.
-- `trace_remise` est en ajout seul : ses lignes de voie « lien » ne s'effacent pas ; les contraintes
-- d'origine sont rétablies NOT VALID (elles valent pour toute ligne nouvelle), et l'obligation d'un
-- message de la file redevient une contrainte nommée, que la migration retire en se rejouant.
ALTER TABLE trace_remise DROP CONSTRAINT trace_remise_destinataire_si_courriel;
ALTER TABLE trace_remise DROP CONSTRAINT trace_remise_courriel_si_courriel;
ALTER TABLE trace_remise ADD CONSTRAINT trace_remise_courriel_present CHECK (courriel_id IS NOT NULL) NOT VALID;
ALTER TABLE trace_remise DROP CONSTRAINT trace_remise_voie_check;
ALTER TABLE trace_remise ADD CONSTRAINT trace_remise_voie_check CHECK (voie = 'courriel') NOT VALID;

DELETE FROM lien_document WHERE usage = 'consultation';
ALTER TABLE lien_document DROP CONSTRAINT lien_document_validite_si_consultation;
ALTER TABLE lien_document DROP COLUMN fichiers_depuis;
ALTER TABLE lien_document DROP COLUMN fichiers_compte;
ALTER TABLE lien_document DROP COLUMN valable_jusqu_au;
ALTER TABLE lien_document DROP CONSTRAINT lien_document_usage_check;
ALTER TABLE lien_document ADD CONSTRAINT lien_document_usage_check CHECK (usage IN ('acceptation'));
