-- Story 2.4 — identifiants de l'entreprise et références bancaires (FR-011, part « identifiants » ;
-- ADR-016, P5) ; story 3.4 — identifiants d'un client (P6), dans la même table. Numéro pris dans la
-- plage 0400 à 0499 (voie 1 du Sprint 4).
--
-- identifiant_legal : une ligne par identifiant ; table du PROPRIÉTAIRE (compte_id, clé étrangère vers
-- compte, politique forcée, PRO1). Le porteur est l'entreprise du compte (client_id vide) ou une fiche
-- client (client_id posé, clé étrangère COMPOSÉE vers client, NO ACTION : retirer un client efface
-- d'abord ses identifiants, architecture « Clients : chercher, retirer »). AUCUNE colonne ne porte le
-- nom d'un identifiant d'un pays : `type_identifiant` est une CLÉ du profil (P5, P6), vérifiée par le
-- cas d'usage. Un type n'est déclaré qu'une fois par porteur. Valeur en TEXT, sans longueur (borne
-- écrite dans le domaine). Ordre de la saisie : `rang`.
CREATE TABLE identifiant_legal (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    client_id UUID,
    type_identifiant TEXT NOT NULL,
    valeur TEXT NOT NULL,
    rang INTEGER NOT NULL CHECK (rang >= 0),
    FOREIGN KEY (compte_id, client_id) REFERENCES client (compte_id, id)
);
CREATE UNIQUE INDEX identifiant_legal_entreprise ON identifiant_legal (compte_id, type_identifiant) WHERE client_id IS NULL;
CREATE UNIQUE INDEX identifiant_legal_client ON identifiant_legal (compte_id, client_id, type_identifiant) WHERE client_id IS NOT NULL;

ALTER TABLE identifiant_legal ENABLE ROW LEVEL SECURITY;
ALTER TABLE identifiant_legal FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON identifiant_legal
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

-- Les références bancaires de l'entreprise (texte libre, vide : chaîne vide), et la version propre
-- aux identifiants : identité (2.1), réglage (2.2) et identifiants (2.4) se saisissent dans trois
-- blocs de la même page sans se mettre en conflit l'un l'autre (écart S4V1-E4).
ALTER TABLE entreprise ADD COLUMN references_bancaires TEXT NOT NULL DEFAULT '';
ALTER TABLE entreprise ADD COLUMN identifiants_version BIGINT NOT NULL DEFAULT 1 CHECK (identifiants_version >= 1);
