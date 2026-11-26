-- Retour de 2.2 : retire le pays, le régime et les déclarations de l'entreprise.
ALTER TABLE entreprise DROP CONSTRAINT IF EXISTS entreprise_pays_et_regime;
ALTER TABLE entreprise DROP COLUMN IF EXISTS reglage_version;
ALTER TABLE entreprise DROP COLUMN IF EXISTS declarations;
ALTER TABLE entreprise DROP COLUMN IF EXISTS regime;
ALTER TABLE entreprise DROP COLUMN IF EXISTS pays;
