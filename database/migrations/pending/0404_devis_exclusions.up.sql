-- Story 4.11 — exclusions et dispenses d'un prélèvement déclarées pour un brouillon (FR-035, FR-071 ;
-- ADR-016, P9) : le prélèvement (clé du profil), la sorte (`exclusion` ou `dispense`, clés du profil)
-- et le motif tel que saisi, en trois tableaux de même longueur. Le service les garde et ne les
-- vérifie pas (l'instantané les gardera à l'envoi, 4.7). Aucune colonne ne porte le nom d'un
-- prélèvement d'un pays. Numéro pris dans la plage 0400 à 0499 (voie 1 du Sprint 4).
ALTER TABLE devis ADD COLUMN exclusions_prelevement TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE devis ADD COLUMN exclusions_sorte TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE devis ADD COLUMN exclusions_motif TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE devis ADD CONSTRAINT devis_exclusions_alignees CHECK (
    cardinality(exclusions_prelevement) = cardinality(exclusions_sorte)
    AND cardinality(exclusions_sorte) = cardinality(exclusions_motif));
