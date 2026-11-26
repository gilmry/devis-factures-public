-- Retour de 0300 (S0.19) : retire les tables de l'émission, leurs déclencheurs et la fonction
-- commune. Réversion de la migration qui les crée, la seule où G2 étendu admet leur retrait ; elle
-- défait le schéma entier (sur une base qui porte de vrais documents, c'est une migration de schéma
-- en production : arbitrage humain, comme toute autre).
DROP TABLE IF EXISTS echeance_conservation;
DROP TABLE IF EXISTS certification;
DROP TABLE IF EXISTS compteur_numero;
DROP TABLE IF EXISTS document_emis;
DROP FUNCTION IF EXISTS ajout_seul();
