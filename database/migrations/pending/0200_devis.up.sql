-- Stories 4.1 et 4.2 — le brouillon de devis (FR-030, FR-031) et ses lignes. Tables du
-- PROPRIÉTAIRE (compte_id, clé étrangère vers compte, politique forcée, PRO1). Numéro pris dans la
-- plage 0200 à 0299 (voie 1 du Sprint 3).
--
-- devis : clé primaire (compte_id, id), SANS unicité de id seul (architecture v0.9, E39, E46,
-- étendue par l'Architecte à toute table dont l'identifiant est tiré par l'écran). Le client est
-- FACULTATIF (O1, O10 : « à rattacher ») ; quand il est posé, la clé étrangère COMPOSÉE
-- (compte_id, client_id) → client (compte_id, id) fait refuser par la base le client d'un autre
-- compte, et la suppression d'un client cité (NO ACTION : vérifiée à la fin de l'instruction, pour
-- que l'effacement d'un compte en cascade passe ; écart S3V1-E3). Un brouillon n'a ni référence, ni
-- instantané, ni total gardé : aucune colonne pour eux. L'état n'a qu'une valeur aujourd'hui ;
-- l'émission (4.7) en ajoutera. Textes en TEXT, sans longueur (bornes écrites dans le domaine).
CREATE TABLE devis (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    client_id UUID,
    etat VARCHAR(16) NOT NULL CHECK (etat IN ('brouillon')),
    validite DATE,
    notes TEXT,
    conditions TEXT,
    version BIGINT NOT NULL CHECK (version >= 1),
    cree_le TIMESTAMPTZ NOT NULL,
    modifie_le TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, id),
    FOREIGN KEY (compte_id, client_id) REFERENCES client (compte_id, id)
);

-- ligne_devis : les lignes d'un brouillon, dans leur ordre (rang à partir de 0), écrites et
-- supprimées avec lui. La quantité est un décimal exact (NUMERIC sans précision imposée : la base
-- garde les chiffres écrits, zéros de la fraction compris) ; strictement positive.
CREATE TABLE ligne_devis (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    devis_id UUID NOT NULL,
    rang INTEGER NOT NULL CHECK (rang >= 0),
    designation TEXT NOT NULL,
    quantite NUMERIC NOT NULL CHECK (quantite > 0),
    unite TEXT,
    PRIMARY KEY (compte_id, devis_id, rang),
    FOREIGN KEY (compte_id, devis_id) REFERENCES devis (compte_id, id) ON DELETE CASCADE
);

ALTER TABLE devis ENABLE ROW LEVEL SECURITY;
ALTER TABLE devis FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON devis
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

ALTER TABLE ligne_devis ENABLE ROW LEVEL SECURITY;
ALTER TABLE ligne_devis FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON ligne_devis
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
