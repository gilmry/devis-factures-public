-- Story 3.4 — identifiants et qualités d'un client (FR-023 ; ADR-016, P6). Les identifiants vont dans
-- `identifiant_legal` (porteur : le client, migration 0400) ; les QUALITÉS sont des CLÉS du profil
-- (P6 qualite), déclarées par le professionnel, jamais déduites, vérifiées par le cas d'usage. Ils ont
-- leur PROPRE version (`identifiants_version`) : la fiche (3.3) et ce bloc se saisissent sur la même
-- page sans se mettre en conflit l'un l'autre (écart S4V1-E4). Aucune colonne ne porte le nom d'une
-- qualité d'un pays. Numéro pris dans la plage 0400 à 0499 (voie 1 du Sprint 4).
ALTER TABLE client ADD COLUMN qualites TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE client ADD COLUMN identifiants_version BIGINT NOT NULL DEFAULT 1 CHECK (identifiants_version >= 1);
