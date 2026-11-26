-- Réversion de 1202 : le journal des effacements (story 1.7).
--
-- `journal_effacement` est en ajout seul et ne s'efface jamais : sa réversion la retire entière,
-- comme celle de 0850 retire `trace_remise`. Défaire cette migration sur des données réelles efface
-- la preuve des effacements faits (point irréversible : arbitrage humain avant toute réversion en
-- production). Elle se joue AVANT la réversion de 1201, qui retire la variante 'journal'.
DROP TABLE IF EXISTS journal_effacement;
