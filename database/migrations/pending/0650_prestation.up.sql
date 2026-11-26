-- Story 4.13 — les prestations habituelles (FR-081 ; architecture, « Prestations habituelles »). Table
-- du PROPRIÉTAIRE (compte_id, clé étrangère, politique forcée, PRO1), hors du cœur. Clé primaire
-- (compte_id, id), sans unicité de id seul (comme `client`, E39) : un identifiant tiré par l'écran d'un
-- autre compte n'existe pas pour celui-ci. Aucune table ne la cite : une ligne de brouillon qui reprend
-- une prestation en est une COPIE (modifier ou supprimer la prestation ne touche aucune ligne).
-- Prix unitaire hors taxe en ENTIER d'unités mineures, avec le CODE de sa monnaie, posé par le service
-- depuis le profil du compte (jamais saisi) ; sans prix : « non renseigné » (NULL), jamais zéro. Ni
-- défaut, ni contrainte chiffrée sur la colonne d'argent (FIS1) : seule la cohérence est vérifiée (un
-- prix porte sa monnaie). Traitement et nature : des CLÉS du profil, vérifiées par le domaine.
-- `designation_cle` : la désignation pliée comme le nom d'un client (3.5), écrite par l'adaptateur à
-- chaque écriture. Textes en TEXT : les bornes sont dans le domaine. Horodatages posés par le service.
-- Numéro pris dans la plage 0650 à 0699 (voie B du Sprint 6).
CREATE TABLE prestation (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    designation TEXT NOT NULL,
    designation_cle TEXT NOT NULL,
    unite TEXT,
    prix_unitaire BIGINT,
    monnaie TEXT,
    traitement TEXT,
    operation TEXT,
    version BIGINT NOT NULL CHECK (version >= 1),
    cree_le TIMESTAMPTZ NOT NULL,
    modifie_le TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, id),
    CONSTRAINT prestation_prix_et_monnaie CHECK ((prix_unitaire IS NULL) = (monnaie IS NULL))
);

ALTER TABLE prestation ENABLE ROW LEVEL SECURITY;
ALTER TABLE prestation FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON prestation
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
