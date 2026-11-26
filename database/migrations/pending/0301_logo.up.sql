-- Story S4 — le logo de l'entreprise, et l'image figée à l'émission (ADR-017, point 2). Tables du
-- PROPRIÉTAIRE (compte_id, clé étrangère, politique forcée, PRO1). Plage 0300 à 0399 (voie 2).
--
-- 1. logo_entreprise : le logo en ligne, un par compte, REMPLACÉ à chaque dépôt (table effaçable :
--    effacée à la fermeture, comme entreprise). Les octets sont ceux du ré-encodage (aucune
--    métadonnée) ; l'empreinte est leur SHA-256.
CREATE TABLE logo_entreprise (
    compte_id UUID PRIMARY KEY REFERENCES compte (id) ON DELETE CASCADE,
    type_image VARCHAR(16) NOT NULL CHECK (type_image IN ('image/png', 'image/jpeg')),
    octets BYTEA NOT NULL,
    empreinte CHAR(64) NOT NULL,
    largeur INTEGER NOT NULL CHECK (largeur >= 1),
    hauteur INTEGER NOT NULL CHECK (hauteur >= 1),
    depose_le TIMESTAMPTZ NOT NULL
);

-- 2. image_emise : chaque image distincte imprimée sur un document émis, figée à l'émission ; EN
--    AJOUT SEUL (variante image_emise de la fonction commune de 0300). Elle ne cite que compte : le
--    logo en ligne peut être remplacé ou retiré, l'image figée reste.
CREATE TABLE image_emise (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    empreinte CHAR(64) NOT NULL,
    type_image VARCHAR(16) NOT NULL,
    octets BYTEA NOT NULL,
    PRIMARY KEY (compte_id, empreinte)
);

-- 3. image_document : la ligne d'un document qui imprime une image figée ; EN AJOUT SEUL
--    (variante rattachee : elle suit son document). Clés étrangères vers deux tables en ajout seul.
CREATE TABLE image_document (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    empreinte CHAR(64) NOT NULL,
    PRIMARY KEY (compte_id, document_id),
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (compte_id, empreinte) REFERENCES image_emise (compte_id, empreinte) ON DELETE RESTRICT
);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON image_emise
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('image_emise');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON image_emise
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('image_emise');
CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON image_document
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON image_document
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');

ALTER TABLE logo_entreprise ENABLE ROW LEVEL SECURITY;
ALTER TABLE logo_entreprise FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON logo_entreprise
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
ALTER TABLE image_emise ENABLE ROW LEVEL SECURITY;
ALTER TABLE image_emise FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON image_emise
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
ALTER TABLE image_document ENABLE ROW LEVEL SECURITY;
ALTER TABLE image_document FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON image_document
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

-- Mode « par rôle » : comme pour les tables de 0300, le rôle du propriétaire n'a ni la
-- modification, ni la suppression, ni le vidage des tables en ajout seul.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON image_emise, image_document FROM devis_factures_proprietaire';
  END IF;
END
$$;
