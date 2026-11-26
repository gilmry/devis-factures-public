-- Retour de 3.5 : retire l'accès de la tâche de démarrage et la clé pliée.
DROP POLICY IF EXISTS cle_recherche_ecrire ON client;
DROP POLICY IF EXISTS cle_recherche_lire ON client;
ALTER TABLE client DROP COLUMN IF EXISTS nom_cle;
