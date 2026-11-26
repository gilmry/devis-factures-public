-- Story 6.2 — le brouillon de facture (FR-051 ; architecture v0.8, « brouillon_facture ») et ses
-- lignes. Tables du PROPRIÉTAIRE (compte_id, clé étrangère vers compte, politique forcée, PRO1).
-- Numéro pris dans la plage 0800 à 0849 (voie A de la vague V9). Migration additive : rien de
-- l'existant ne change.
--
-- Mêmes colonnes que le brouillon de devis (0200, 0402, 0403, 0404), l'ÉCHÉANCE à la place de la
-- validité ; clé primaire (compte_id, id) sans unicité de id seul (identifiant tiré par l'écran).
-- Le client est facultatif (« à rattacher ») ; quand il est posé, la clé étrangère COMPOSÉE de
-- l'EN-TÊTE vers client est en RESTRICT (backlog v0.6.1) : la base refuse la suppression d'un client
-- cité, aussitôt, et le retrait (3.7) l'archive au lieu de le supprimer. Les lignes ne citent pas le
-- client. L'effacement d'un compte fermé (1.6) supprimera les brouillons de facture AVANT les clients,
-- table par table (ADR-017) ; la cascade depuis compte n'est pas un chemin de 1.6. Un brouillon n'a ni
-- référence, ni instantané, ni total gardé : aucune colonne pour eux.
--
-- devis_origine (6.1) : le devis accepté dont le brouillon est la transformation, sa trace ; un devis
-- n'est transformé qu'une fois (index unique). Posée par le service seul.
CREATE TABLE brouillon_facture (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    client_id UUID,
    etat VARCHAR(16) NOT NULL CHECK (etat IN ('brouillon')),
    echeance DATE,
    notes TEXT,
    conditions TEXT,
    exclusions_prelevement TEXT[] NOT NULL DEFAULT '{}',
    exclusions_sorte TEXT[] NOT NULL DEFAULT '{}',
    exclusions_motif TEXT[] NOT NULL DEFAULT '{}',
    devis_origine UUID,
    version BIGINT NOT NULL CHECK (version >= 1),
    cree_le TIMESTAMPTZ NOT NULL,
    modifie_le TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, id),
    CONSTRAINT brouillon_facture_client FOREIGN KEY (compte_id, client_id) REFERENCES client (compte_id, id) ON DELETE RESTRICT,
    CONSTRAINT brouillon_facture_devis FOREIGN KEY (compte_id, devis_origine) REFERENCES devis (compte_id, id) ON DELETE RESTRICT,
    CONSTRAINT brouillon_facture_exclusions_alignees CHECK (
        cardinality(exclusions_prelevement) = cardinality(exclusions_sorte)
        AND cardinality(exclusions_sorte) = cardinality(exclusions_motif))
);
CREATE UNIQUE INDEX brouillon_facture_devis_unique ON brouillon_facture (compte_id, devis_origine) WHERE devis_origine IS NOT NULL;

-- ligne_brouillon_facture : les lignes, dans leur ordre (rang à partir de 0), écrites et supprimées
-- avec leur brouillon. Mêmes règles que ligne_devis : quantité décimale exacte strictement positive ;
-- argent en entiers d'unités mineures, avec sa monnaie ; traitement et nature : clés du profil.
CREATE TABLE ligne_brouillon_facture (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    facture_id UUID NOT NULL,
    rang INTEGER NOT NULL CHECK (rang >= 0),
    designation TEXT NOT NULL,
    quantite NUMERIC NOT NULL CHECK (quantite > 0),
    unite TEXT,
    prix_unitaire BIGINT,
    remise BIGINT,
    monnaie TEXT,
    traitement TEXT,
    operation TEXT,
    PRIMARY KEY (compte_id, facture_id, rang),
    FOREIGN KEY (compte_id, facture_id) REFERENCES brouillon_facture (compte_id, id) ON DELETE CASCADE,
    CONSTRAINT ligne_brouillon_facture_prix_et_monnaie CHECK ((prix_unitaire IS NULL) = (monnaie IS NULL)),
    CONSTRAINT ligne_brouillon_facture_remise_sur_prix CHECK (remise IS NULL OR prix_unitaire IS NOT NULL)
);

ALTER TABLE brouillon_facture ENABLE ROW LEVEL SECURITY;
ALTER TABLE brouillon_facture FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON brouillon_facture
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

ALTER TABLE ligne_brouillon_facture ENABLE ROW LEVEL SECURITY;
ALTER TABLE ligne_brouillon_facture FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON ligne_brouillon_facture
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
