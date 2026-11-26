-- Retour de 6.3 : retire le figement, la citation du document et les états de l'émission. Sur une
-- base qui porte des factures émises, le retour de la contrainte d'état échoue : c'est une migration
-- de schéma en production (arbitrage humain), rien n'est perdu en silence.
DROP TRIGGER IF EXISTS ligne_facture_figee ON ligne_brouillon_facture;
DROP TRIGGER IF EXISTS facture_figee ON brouillon_facture;
DROP FUNCTION IF EXISTS facture_figee();
DROP INDEX IF EXISTS brouillon_facture_document_unique;
ALTER TABLE brouillon_facture DROP CONSTRAINT IF EXISTS brouillon_facture_document_si_emise;
ALTER TABLE brouillon_facture DROP CONSTRAINT IF EXISTS brouillon_facture_document;
ALTER TABLE brouillon_facture DROP COLUMN IF EXISTS document_id;
ALTER TABLE brouillon_facture DROP CONSTRAINT IF EXISTS brouillon_facture_etat_check;
ALTER TABLE brouillon_facture ADD CONSTRAINT brouillon_facture_etat_check CHECK (etat IN ('brouillon'));
