-- Story 4.4 — prix unitaire hors taxe et remise d'une ligne de brouillon (FR-033 ; ADR-016, P1),
-- en ENTIERS d'unités mineures (aucun flottant, aucun décimal : architecture, Couche 1), avec le CODE
-- de leur monnaie, posé par le service depuis le profil du compte (jamais saisi). Une ligne sans prix
-- est « non renseignée » (NULL), jamais zéro. Ni défaut, ni contrainte chiffrée sur une colonne
-- d'argent (FIS1) : les bornes sont écrites dans le domaine ; seule la cohérence est vérifiée ici (une
-- remise suppose un prix ; un prix porte sa monnaie). Numéro pris dans la plage 0400 à 0499.
ALTER TABLE ligne_devis ADD COLUMN prix_unitaire BIGINT;
ALTER TABLE ligne_devis ADD COLUMN remise BIGINT;
ALTER TABLE ligne_devis ADD COLUMN monnaie TEXT;
ALTER TABLE ligne_devis ADD CONSTRAINT ligne_devis_prix_et_monnaie CHECK ((prix_unitaire IS NULL) = (monnaie IS NULL));
ALTER TABLE ligne_devis ADD CONSTRAINT ligne_devis_remise_sur_prix CHECK (remise IS NULL OR prix_unitaire IS NOT NULL);
