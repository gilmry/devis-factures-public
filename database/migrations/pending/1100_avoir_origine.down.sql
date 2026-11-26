-- Défait 1100 : retire l'index des avoirs d'une facture (les lectures parcourent alors la table).
DROP INDEX document_emis_origine;
