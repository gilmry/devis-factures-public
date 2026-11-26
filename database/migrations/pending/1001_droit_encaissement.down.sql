-- Réversion de 1001 : droits sur l'encaissement (story 6.13).
--
-- `droit_encaissement` est en ajout seul : sa réversion la retire entière, comme 1000 retire
-- `paiement` ; défaire cette migration sur des données réelles efface les droits gardés (écart
-- S10V1, à trancher avant toute réversion en production).
DROP TABLE IF EXISTS droit_encaissement;
