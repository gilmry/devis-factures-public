-- Retour de 2.4 : retire les identifiants légaux, les références bancaires et la version des identifiants.
ALTER TABLE entreprise DROP COLUMN IF EXISTS identifiants_version;
ALTER TABLE entreprise DROP COLUMN IF EXISTS references_bancaires;
DROP TABLE IF EXISTS identifiant_legal;
