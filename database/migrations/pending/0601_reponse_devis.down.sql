-- Retour de 0601 (story 4.8) : retire la table des réponses notées (réversion de la migration
-- créatrice, seule admise par G2 étendu ; sur une base à vrais documents, arbitrage).
DROP TABLE IF EXISTS reponse_devis;
