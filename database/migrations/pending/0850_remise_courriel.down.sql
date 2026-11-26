-- Réversion de 0850 : remise par courriel (story 5.4).
--
-- `trace_remise` est en ajout seul : sa réversion la retire entière, comme celle de 0601 retire
-- `reponse_devis` ; défaire cette migration sur des données réelles efface la trace des remises
-- (écart S8VB, à trancher avant toute réversion en production). Les messages de remise encore dans
-- la file perdent leur document : la contrainte d'origine des sortes est rétablie NOT VALID.
DROP TABLE IF EXISTS trace_remise;
DROP INDEX courriel_sortant_document;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_document_si_remise;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant', 'code_reponse')) NOT VALID;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_document;
ALTER TABLE courriel_sortant DROP COLUMN document_id;
ALTER TABLE courriel_sortant DROP COLUMN repondre_a;
