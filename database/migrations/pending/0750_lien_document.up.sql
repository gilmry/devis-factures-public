-- Story 5.5 — le lien d'un devis remis au client (ADR-011, amendement 3 ; ADR-019). Une ligne par
-- document émis et par usage (`acceptation` seulement ; `consultation` viendra avec 5.7). Seule
-- l'empreinte du jeton est gardée (SHA-256 de 32 octets tirés au hasard) ; redemander le lien
-- remplace l'empreinte sur la même ligne : l'ancien jeton cesse de valoir.
--
-- Table GLOBALE (déclarée dans database/tables-globales.txt, avec sa raison) : la route ouverte au
-- client la lit par l'empreinte, avant de connaître le compte ; la lecture du devis se fait ensuite
-- dans la transaction du propriétaire. Une table effaçable cite un document émis, jamais l'inverse :
-- la clé étrangère composée va de ce lien vers `document_emis`.
CREATE TABLE lien_document (
    id UUID PRIMARY KEY,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    document_id UUID NOT NULL,
    usage VARCHAR(32) NOT NULL CHECK (usage IN ('acceptation')),
    empreinte CHAR(64) NOT NULL UNIQUE,
    cree_le TIMESTAMPTZ NOT NULL,
    UNIQUE (compte_id, document_id, usage),
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE CASCADE
);
