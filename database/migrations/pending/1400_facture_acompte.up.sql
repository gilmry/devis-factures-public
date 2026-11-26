-- Story 6.9 — la facture d'acompte (FR-057). Numéro pris dans la plage 1400 à 1449 (voie 1 de la
-- vague V14). Aucune table nouvelle : une facture d'acompte est un brouillon de facture d'un autre
-- TYPE, émis comme une facture (document émis de type `facture_acompte`, que 0300 connaît déjà).
--
-- 1. Le type de la facture, gardé par la base : `facture` (la facture finale, ou une facture sans
--    devis) ou `facture_acompte`. Les factures déjà là sont des factures. Le type ne vient jamais de
--    l'écran après la création : il est IMMUABLE (déclencheur ci-dessous), brouillon compris — c'est
--    lui qui choisit la suite de références et les règles du profil à l'émission.
ALTER TABLE brouillon_facture ADD COLUMN type_document VARCHAR(32) NOT NULL DEFAULT 'facture';
ALTER TABLE brouillon_facture ADD CONSTRAINT brouillon_facture_type_check CHECK (type_document IN ('facture', 'facture_acompte'));

-- 2. Un devis peut désormais avoir PLUSIEURS factures : autant de factures d'acompte qu'on veut, et
--    toujours au plus UNE facture finale (sa transformation, 6.1). L'unicité de 0801 est restreinte
--    à la facture finale ; un index simple retrouve toutes les factures d'un devis (les liens).
DROP INDEX brouillon_facture_devis_unique;
CREATE UNIQUE INDEX brouillon_facture_devis_unique ON brouillon_facture (compte_id, devis_origine)
    WHERE devis_origine IS NOT NULL AND type_document = 'facture';
CREATE INDEX brouillon_facture_devis ON brouillon_facture (compte_id, devis_origine) WHERE devis_origine IS NOT NULL;

-- 3. Le type et le devis d'origine d'une facture ne changent plus après sa création, quel que soit
--    son état (pour une facture émise, `facture_figee` de 0803 le refuse déjà : tout son contenu est
--    figé). Aucune table lue, aucune date lue.
CREATE FUNCTION facture_type_fige() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog, public, pg_temp
AS $fonction$
BEGIN
    IF NEW.type_document IS DISTINCT FROM OLD.type_document THEN
        RAISE EXCEPTION 'type de facture figé : % ne devient pas %', OLD.type_document, NEW.type_document;
    END IF;
    IF NEW.devis_origine IS DISTINCT FROM OLD.devis_origine THEN
        RAISE EXCEPTION 'devis d''origine figé : la trace du devis d''une facture ne se modifie pas';
    END IF;
    RETURN NEW;
END
$fonction$;

CREATE TRIGGER facture_type_fige BEFORE UPDATE ON brouillon_facture
    FOR EACH ROW EXECUTE FUNCTION facture_type_fige();
