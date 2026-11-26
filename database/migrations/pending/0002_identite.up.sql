-- S0.8 — identité : comptes, sessions, liens à usage unique. Tables GLOBALES (consultées avant de
-- connaître le compte : ADR-015, point 4 ; ADR-005). Écrites à neuf ; celles de Carnet ont servi de
-- modèle (sans établissement, rôles ni second facteur). Aucun compte n'est créé ici. Seules les
-- empreintes des secrets sont gardées (SHA-256 des jetons, Argon2id des mots de passe).
CREATE TABLE compte (
    id UUID PRIMARY KEY,
    -- Adresse normalisée ; vide pour un compte fermé (ADR-017), d'où l'unicité sur les seules
    -- adresses posées.
    adresse VARCHAR(254) UNIQUE,
    adresse_de_contact VARCHAR(254),
    empreinte_mot_de_passe VARCHAR(255),
    etat VARCHAR(16) NOT NULL CHECK (etat IN ('en_attente', 'actif', 'ferme')),
    echecs INTEGER NOT NULL DEFAULT 0 CHECK (echecs >= 0),
    verrouille_jusqua TIMESTAMPTZ,
    cree_le TIMESTAMPTZ NOT NULL,
    ferme_le TIMESTAMPTZ
);

CREATE TABLE session (
    id UUID PRIMARY KEY,
    empreinte CHAR(64) NOT NULL UNIQUE,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    -- Une seule valeur aujourd'hui : la colonne garde la place du second facteur (ADR-014).
    etat VARCHAR(16) NOT NULL CHECK (etat IN ('complete')),
    cree_le TIMESTAMPTZ NOT NULL,
    expire_le TIMESTAMPTZ NOT NULL,
    revoquee_le TIMESTAMPTZ
);
CREATE INDEX session_compte ON session (compte_id);

CREATE TABLE jeton_lien (
    id UUID PRIMARY KEY,
    empreinte CHAR(64) NOT NULL UNIQUE,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    usage VARCHAR(32) NOT NULL CHECK (usage IN ('confirmation', 'nouveau_mot_de_passe')),
    cree_le TIMESTAMPTZ NOT NULL,
    expire_le TIMESTAMPTZ NOT NULL,
    utilise_le TIMESTAMPTZ
);
CREATE INDEX jeton_lien_compte ON jeton_lien (compte_id);
