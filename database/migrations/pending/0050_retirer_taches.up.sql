-- E67 — retrait du domaine d'exemple du kit (« tâche ») : sa table part. La migration 0001, déjà
-- appliquée partout, ne se modifie pas (AGENTS.md) ; c'est celle-ci qui la défait. Numéro pris dans
-- la plage 0050 à 0099 (voie 2 du Sprint 1 ; la voie 1 prend 0100 et plus).
DROP TABLE IF EXISTS taches;
