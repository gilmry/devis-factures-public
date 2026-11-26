-- Retrait du module de mesure du kit (foyer#28) du programme livré (architecture v0.9, « Ce que la
-- fabrication a établi », point 2). Sa table, `personnes`, n'a jamais été posée par une migration
-- suivie : le harnais la créait à part (`database/mesure/`, retiré) pour le gate `chiffrement`. Une
-- base qui la porte encore (celle d'un arbre de travail) la perd ici. Numéro pris dans la plage de
-- la voie 2 (0050 à 0099), à la suite de 0051.
DROP TABLE IF EXISTS personnes;
