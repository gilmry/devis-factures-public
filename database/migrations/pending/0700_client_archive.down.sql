-- Retour de 0700 (story 3.7) : retire la date d'archivage ; tout client redevient courant.
ALTER TABLE client DROP COLUMN archive_le;
