-- Story 4.5 — traitement de taxe et nature de l'opération d'une ligne de brouillon (FR-034, FR-070 ;
-- ADR-016, P3, P4, P9) : des CLÉS du profil (aucune colonne ne porte le nom d'un traitement ni d'une
-- nature d'un pays ; aucune liste fermée), vérifiées par le domaine contre la règle du compte. Vide :
-- « non renseigné ». Numéro pris dans la plage 0400 à 0499 (voie 1 du Sprint 4).
ALTER TABLE ligne_devis ADD COLUMN traitement TEXT;
ALTER TABLE ligne_devis ADD COLUMN operation TEXT;
