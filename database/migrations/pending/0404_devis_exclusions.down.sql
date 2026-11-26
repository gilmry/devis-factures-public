-- Retour de 4.11 : retire les exclusions et dispenses déclarées des brouillons.
ALTER TABLE devis DROP CONSTRAINT IF EXISTS devis_exclusions_alignees;
ALTER TABLE devis DROP COLUMN IF EXISTS exclusions_motif;
ALTER TABLE devis DROP COLUMN IF EXISTS exclusions_sorte;
ALTER TABLE devis DROP COLUMN IF EXISTS exclusions_prelevement;
