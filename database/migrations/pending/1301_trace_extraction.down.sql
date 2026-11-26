-- Réversion de 1301 : la trace des extractions (story 8.2).
--
-- `trace_extraction` est en ajout seul et ne s'efface jamais : sa réversion la retire entière,
-- comme celle de 1202 retire `journal_effacement`. Défaire cette migration sur des données réelles
-- efface la preuve des extractions faites (point irréversible : arbitrage humain avant toute
-- réversion en production). La lecture du journal des effacements ouverte à l'extraction est
-- retirée avec elle ; la politique de 1202 n'est pas touchée.
DROP POLICY IF EXISTS extraction_lit ON journal_effacement;
DROP TABLE IF EXISTS trace_extraction;
