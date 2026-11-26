-- Retour de 4.5 : retire le traitement de taxe et la nature de l'opération des lignes de brouillon.
ALTER TABLE ligne_devis DROP COLUMN IF EXISTS operation;
ALTER TABLE ligne_devis DROP COLUMN IF EXISTS traitement;
