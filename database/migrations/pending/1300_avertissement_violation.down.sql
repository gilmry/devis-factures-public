-- Réversion de 1300 : l'avertissement d'une violation (story 8.1).
--
-- Les avertissements encore dans la file sont retirés avec leur sorte : défaire cette migration sur
-- des données réelles efface la marque « déjà prévenu » de chaque compte (une commande relancée
-- ensuite préviendrait de nouveau ; à trancher avant toute réversion en production).
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_un_avertissement;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_signalement_si_violation;
DELETE FROM courriel_sortant WHERE sorte = 'avertissement_violation';
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant', 'code_reponse', 'remise_document'));
ALTER TABLE courriel_sortant DROP COLUMN signalement;
