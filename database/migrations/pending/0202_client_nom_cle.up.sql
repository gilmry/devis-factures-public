-- Story 3.5 — chercher un client par son nom (FR-025 ; architecture, « Clients : chercher, retirer »).
-- `nom_cle` : le nom plié (NFKD, sans marques diacritiques, minuscules, espaces réduits), écrit par
-- l'adaptateur à chaque création ou modification d'une fiche. Une migration SQL ne peut pas appeler le
-- pliage écrit en Rust : les fiches existantes reçoivent une clé VIDE, que la tâche du serveur complète
-- au démarrage, par paquets, en accès de plateforme énuméré (`df.plateforme = 'cle_recherche'`) ; une
-- fiche dont la clé est vide reste dans la liste mais n'est pas trouvée par la recherche. Aucun index
-- en première version (YAGNI). Numéro pris dans la plage 0200 à 0299 (voie 1 du Sprint 3).
ALTER TABLE client ADD COLUMN nom_cle TEXT NOT NULL DEFAULT '';

-- Accès de plateforme de la tâche de démarrage (S0.9 : motif énuméré, nommé par la politique qui
-- l'ouvre). La politique du propriétaire reste ; celle-ci s'y ajoute (politiques permissives : l'une
-- OU l'autre). La tâche n'écrit que `nom_cle` (prouvé par le gate integration).
-- Deux politiques, lire et mettre à jour : ni insérer ni supprimer.
CREATE POLICY cle_recherche_lire ON client FOR SELECT
    USING (current_setting('df.plateforme', true) = 'cle_recherche');
CREATE POLICY cle_recherche_ecrire ON client FOR UPDATE
    USING (current_setting('df.plateforme', true) = 'cle_recherche')
    WITH CHECK (current_setting('df.plateforme', true) = 'cle_recherche');
