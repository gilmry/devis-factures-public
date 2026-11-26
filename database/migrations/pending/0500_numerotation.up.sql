-- Story 2.3 — le réglage de la numérotation du professionnel (FR-012 ; P8, G1, G3) : au plus un
-- préfixe par type de document, que la règle du cœur a contrôlé contre le profil (séries distinctes
-- permises, bornes du socle, aucun préfixe en double). Une ligne par compte, créée au premier
-- réglage (sans ligne : le réglage vide, forme du socle, version 1). Les deux tableaux vont par
-- paires (le type à la place n, son préfixe à la même place). Aucun rang ni numéro ici : le rang
-- vient du compteur (`compteur_numero`, 0300). Table EFFAÇABLE (à effacer avec le compte fermé,
-- comme `entreprise` : à reporter à 1.6) ; aucune table en ajout seul ne la cite. Version propre
-- (S0.12, ADR-009) : 409 avec la version en ligne. L'émission la lit sous le verrou du compteur
-- (`FOR SHARE`). Numéro pris dans la plage 0500 à 0599 (voie 2 du Sprint 5).
CREATE TABLE numerotation (
    compte_id UUID PRIMARY KEY REFERENCES compte (id) ON DELETE CASCADE,
    types TEXT[] NOT NULL,
    prefixes TEXT[] NOT NULL,
    version BIGINT NOT NULL CHECK (version >= 2),
    modifie_le TIMESTAMPTZ NOT NULL,
    CHECK (cardinality(types) = cardinality(prefixes))
);

ALTER TABLE numerotation ENABLE ROW LEVEL SECURITY;
ALTER TABLE numerotation FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON numerotation
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
