-- Retour de 4.4 : retire le prix, la remise et la monnaie des lignes de brouillon.
ALTER TABLE ligne_devis DROP CONSTRAINT IF EXISTS ligne_devis_remise_sur_prix;
ALTER TABLE ligne_devis DROP CONSTRAINT IF EXISTS ligne_devis_prix_et_monnaie;
ALTER TABLE ligne_devis DROP COLUMN IF EXISTS monnaie;
ALTER TABLE ligne_devis DROP COLUMN IF EXISTS remise;
ALTER TABLE ligne_devis DROP COLUMN IF EXISTS prix_unitaire;
