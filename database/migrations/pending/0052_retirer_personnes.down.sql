-- Réversion de 0052 : rien à recréer. Avant 0052, aucune migration suivie ne posait `personnes` ;
-- une base livrée ne l'a jamais eue. La recréer ici laisserait, après un retour complet, une table
-- qu'aucune migration antérieure ne défait.
SELECT 1;
