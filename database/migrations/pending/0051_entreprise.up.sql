-- Story 2.1 — identité de l'entreprise (FR-010) : une par compte. Table du PROPRIÉTAIRE
-- (compte_id, clé étrangère, politique forcée, PRO1) ; sa clé est le compte seul (E46) : la base
-- garantit une entreprise par compte. Textes en TEXT sans longueur : la borne est écrite une fois,
-- dans le domaine (architecture, « Longueurs maximales des textes ») ; un champ facultatif vide est
-- une chaîne vide. La version sert l'écriture conditionnelle (S0.12, ADR-009). Ni pays, ni régime,
-- ni identifiants : ils viennent avec 2.2 et 2.4, par migration additive. Numéro pris dans la plage
-- 0050 à 0099 (voie 2 du Sprint 1).
CREATE TABLE entreprise (
    compte_id UUID PRIMARY KEY REFERENCES compte (id) ON DELETE CASCADE,
    nom TEXT NOT NULL,
    forme TEXT NOT NULL,
    activite TEXT NOT NULL,
    adresse TEXT NOT NULL,
    ville TEXT NOT NULL,
    telephone TEXT NOT NULL,
    courriel TEXT NOT NULL,
    version BIGINT NOT NULL CHECK (version >= 1),
    cree_le TIMESTAMPTZ NOT NULL,
    modifie_le TIMESTAMPTZ NOT NULL
);

ALTER TABLE entreprise ENABLE ROW LEVEL SECURITY;
ALTER TABLE entreprise FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON entreprise
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
