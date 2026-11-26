-- Retour de 3.4 : retire les qualités et la version des identifiants d'un client (ses lignes
-- d'identifiants sont retirées avec la table, par le retour de 0400).
DELETE FROM identifiant_legal WHERE client_id IS NOT NULL;
ALTER TABLE client DROP COLUMN IF EXISTS identifiants_version;
ALTER TABLE client DROP COLUMN IF EXISTS qualites;
