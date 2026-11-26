-- Retour de 4.7 : retire le figement, la citation du document et les états de l'envoi. Sur une base
-- qui porte des devis envoyés, le retour de la contrainte d'état échoue : c'est une migration de
-- schéma en production (arbitrage humain), rien n'est perdu en silence.
DROP TRIGGER IF EXISTS ligne_devis_figee ON ligne_devis;
DROP TRIGGER IF EXISTS devis_fige ON devis;
DROP FUNCTION IF EXISTS devis_fige();
DROP INDEX IF EXISTS devis_document_unique;
ALTER TABLE devis DROP CONSTRAINT IF EXISTS devis_document_si_envoye;
ALTER TABLE devis DROP CONSTRAINT IF EXISTS devis_document;
ALTER TABLE devis DROP COLUMN IF EXISTS document_id;
ALTER TABLE devis DROP CONSTRAINT IF EXISTS devis_etat_check;
ALTER TABLE devis ADD CONSTRAINT devis_etat_check CHECK (etat IN ('brouillon'));
