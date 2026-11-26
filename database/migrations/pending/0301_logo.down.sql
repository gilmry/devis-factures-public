-- Retour de 0301 (story S4) : retire le logo en ligne et les images figées (réversion de la
-- migration créatrice, seule admise par G2 étendu ; sur une base à vrais documents, arbitrage).
DROP TABLE IF EXISTS image_document;
DROP TABLE IF EXISTS image_emise;
DROP TABLE IF EXISTS logo_entreprise;
