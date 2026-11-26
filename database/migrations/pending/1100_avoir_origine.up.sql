-- Story 6.5 (voie 1, Sprint 11) — l'avoir correctif. Aucune table nouvelle : un avoir est un document
-- émis (`document_emis`, type `avoir`) qui cite sa facture par `document_origine` (migration 0300, clé
-- étrangère sur le même compte). Cet index retrouve les avoirs d'une facture : sous le verrou de la
-- facture, à chaque avoir (plafond, P13), à chaque paiement (6.4 : facture couverte) et à chaque
-- lecture du suivi (N12 : reste attendu).
CREATE INDEX document_emis_origine ON document_emis (compte_id, document_origine) WHERE document_origine IS NOT NULL;
