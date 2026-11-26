-- Réversion de 1400 : le type de la facture (story 6.9).
--
-- Sur une base qui porte des factures d'acompte, cette réversion ÉCHOUE, bruyamment : retirer la
-- colonne ferait d'une facture d'acompte une facture, en silence, et un devis à plusieurs factures
-- ne tiendrait plus sous l'unicité de 0801. C'est une migration de schéma en production (point
-- irréversible : arbitrage humain, écart S14V1) ; rien n'est perdu en silence. La politique forcée
-- cacherait ces lignes au propriétaire des tables : elle est suspendue le temps de la lecture, puis
-- reposée (comme la réversion de 0005).
ALTER TABLE brouillon_facture NO FORCE ROW LEVEL SECURITY;
DO $verification$
BEGIN
    IF EXISTS (SELECT 1 FROM brouillon_facture WHERE type_document <> 'facture') THEN
        RAISE EXCEPTION 'réversion de 1400 refusée : des factures d''acompte existent (arbitrage humain)';
    END IF;
END
$verification$;
ALTER TABLE brouillon_facture FORCE ROW LEVEL SECURITY;
DROP TRIGGER IF EXISTS facture_type_fige ON brouillon_facture;
DROP FUNCTION IF EXISTS facture_type_fige();
DROP INDEX IF EXISTS brouillon_facture_devis;
DROP INDEX IF EXISTS brouillon_facture_devis_unique;
CREATE UNIQUE INDEX brouillon_facture_devis_unique ON brouillon_facture (compte_id, devis_origine) WHERE devis_origine IS NOT NULL;
ALTER TABLE brouillon_facture DROP CONSTRAINT IF EXISTS brouillon_facture_type_check;
ALTER TABLE brouillon_facture DROP COLUMN IF EXISTS type_document;
