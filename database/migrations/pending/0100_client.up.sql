-- Stories 3.1 à 3.3 — la fiche client (FR-020 à FR-022). Table du PROPRIÉTAIRE (compte_id, clé
-- étrangère, politique forcée, PRO1). Clé primaire (compte_id, id), SANS unicité de id seul (E39,
-- E46) : un identifiant tiré par l'écran d'un autre compte n'existe pas pour celui-ci, et une
-- création sous cet identifiant crée la fiche du compte qui écrit, sans heurt ni indice. Toute table
-- qui citera un client le fera par une clé étrangère composée (compte_id, client) → client
-- (compte_id, id), en RESTRICT (architecture, Couche 3). Textes en TEXT, sans longueur : les bornes
-- sont écrites une fois, dans le domaine (architecture, « Longueurs maximales des textes »). Les
-- horodatages sont posés par le service, jamais par la base.
CREATE TABLE client (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    nom TEXT NOT NULL,
    type_client VARCHAR(16) NOT NULL CHECK (type_client IN ('particulier', 'entreprise')),
    adresse TEXT,
    ville TEXT,
    telephone TEXT,
    adresse_electronique TEXT,
    notes TEXT,
    version BIGINT NOT NULL CHECK (version >= 1),
    cree_le TIMESTAMPTZ NOT NULL,
    modifie_le TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, id)
);

ALTER TABLE client ENABLE ROW LEVEL SECURITY;
ALTER TABLE client FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON client
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
