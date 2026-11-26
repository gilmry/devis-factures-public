-- Story 2.2 — pays, régime et déclarations de l'entreprise (FR-011 ; ADR-016, point 9), colonnes
-- AJOUTÉES à la table de 2.1 (architecture, Couche 3 : « Pays, régime et déclarations arrivent avec
-- 2.2, par migration additive »). Aucune colonne ne porte le nom d'un pays, d'un régime ou d'une
-- déclaration : ce sont des CLÉS de profil (code du profil, clé P3, clés P5), vérifiées par le cas
-- d'usage contre le catalogue livré. Pays et régime se choisissent ensemble : tous deux posés, ou
-- aucun. Le réglage a SA version (`reglage_version`), distincte de celle de l'identité : deux saisies
-- indépendantes d'une même page ne se mettent pas en conflit l'une l'autre (écart S3V1-E19). Numéro
-- pris dans la plage 0200 à 0299 (voie 1 du Sprint 3).
ALTER TABLE entreprise ADD COLUMN pays TEXT;
ALTER TABLE entreprise ADD COLUMN regime TEXT;
ALTER TABLE entreprise ADD COLUMN declarations TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE entreprise ADD COLUMN reglage_version BIGINT NOT NULL DEFAULT 1 CHECK (reglage_version >= 1);
ALTER TABLE entreprise ADD CONSTRAINT entreprise_pays_et_regime CHECK ((pays IS NULL) = (regime IS NULL));
