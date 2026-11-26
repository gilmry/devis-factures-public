-- Réversion de 0751 : réponse par le lien (story 5.6).
--
-- `reponse_devis` est en ajout seul : une réponse « client » déjà écrite ne se retire pas. La
-- contrainte d'origine (« notée par le professionnel ») est donc rétablie NOT VALID : elle vaut
-- pour toute ligne nouvelle, sans exiger que les lignes déjà écrites la respectent. Les colonnes de
-- la trace (adresse du code, version répondue) sont retirées, comme la réversion de 0601 retire la
-- table entière : défaire cette migration sur des données réelles efface cette part de la trace
-- (écart S7VB, à trancher avant toute réversion en production).
ALTER TABLE reponse_devis DROP CONSTRAINT reponse_devis_voie_lien;
ALTER TABLE reponse_devis DROP CONSTRAINT reponse_devis_notee_par_check;
ALTER TABLE reponse_devis ADD CONSTRAINT reponse_devis_notee_par_check CHECK (notee_par = 'professionnel') NOT VALID;
ALTER TABLE reponse_devis DROP COLUMN version_devis;
ALTER TABLE reponse_devis DROP COLUMN adresse_code;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant')) NOT VALID;
ALTER TABLE lien_document DROP CONSTRAINT lien_document_code_complet;
ALTER TABLE lien_document DROP COLUMN demandes;
ALTER TABLE lien_document DROP COLUMN demandes_depuis;
ALTER TABLE lien_document DROP COLUMN code_essais;
ALTER TABLE lien_document DROP COLUMN code_expire_le;
ALTER TABLE lien_document DROP COLUMN code_empreinte;
