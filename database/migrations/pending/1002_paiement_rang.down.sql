-- Défait 1002 : retire le rang d'écriture des paiements (la liste se relit alors par date et instant).
ALTER TABLE paiement DROP COLUMN rang;
