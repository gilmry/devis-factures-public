-- Réversion de 1000 : paiements reçus (story 6.6).
--
-- `paiement` est en ajout seul : sa réversion la retire entière, comme celle de 0850 retire
-- `trace_remise` ; défaire cette migration sur des données réelles efface les paiements notés
-- (écart S10V1, à trancher avant toute réversion en production).
DROP TABLE IF EXISTS paiement;
