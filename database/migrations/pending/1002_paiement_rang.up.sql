-- Story 6.6 (voie 1, Sprint 10, S10V1-E31) — l'ordre d'écriture des paiements. L'instant d'écriture
-- est à la seconde : deux paiements notés dans la même seconde se relisent dans l'ordre où ils ont
-- été notés, par un rang tiré par la base (jamais par le service). Migration à part de 1000 : une
-- migration déjà jouée ne se réécrit pas.
ALTER TABLE paiement ADD COLUMN rang BIGINT GENERATED ALWAYS AS IDENTITY;
