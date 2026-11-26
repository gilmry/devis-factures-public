-- Retour de S0.8 : retire les tables de l'identité, dans l'ordre inverse des clés étrangères.
DROP TABLE IF EXISTS jeton_lien;
DROP TABLE IF EXISTS session;
DROP TABLE IF EXISTS compte;
