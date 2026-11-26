-- Story 6.3 — émettre une facture (FR-052, FR-070 part « émission » ; ADR-016, G1, G3, G4, G8).
-- Numéro pris dans la plage 0800 à 0849 (voie A de la vague V9).
--
-- 1. L'état d'une facture s'élargit : `brouillon` → `emise` (6.3) → `envoyee` (6.3, « marquer
--    envoyée »). Ni retour en brouillon, ni suppression : le seul chemin pour la corriger ou
--    l'annuler est l'avoir (6.4, 6.5).
ALTER TABLE brouillon_facture DROP CONSTRAINT brouillon_facture_etat_check;
ALTER TABLE brouillon_facture ADD CONSTRAINT brouillon_facture_etat_check CHECK (etat IN ('brouillon', 'emise', 'envoyee'));

-- 2. Une facture émise cite son document émis (clé composée : jamais celui d'un autre compte ;
--    RESTRICT : le document ne disparaît pas sous sa facture) ; un brouillon n'en cite aucun ; un
--    document n'est cité que par une facture. Comme le devis (0600) : la table reste EFFAÇABLE
--    (ADR-017, point 2), c'est elle qui cite la table en ajout seul.
ALTER TABLE brouillon_facture ADD COLUMN document_id UUID;
ALTER TABLE brouillon_facture ADD CONSTRAINT brouillon_facture_document FOREIGN KEY (compte_id, document_id)
    REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT;
ALTER TABLE brouillon_facture ADD CONSTRAINT brouillon_facture_document_si_emise CHECK ((etat = 'brouillon') = (document_id IS NULL));
CREATE UNIQUE INDEX brouillon_facture_document_unique ON brouillon_facture (compte_id, document_id) WHERE document_id IS NOT NULL;

-- 3. Une facture émise ne change plus (« refusé par le service et par la base ») : hors d'un
--    brouillon, la base refuse toute modification de son contenu, tout retour en brouillon, toute
--    transition autre que `emise` → `envoyee` (seuls l'état, la version et la date de modification
--    bougent alors), et toute écriture de ses lignes. La suppression d'une facture non brouillon, ou
--    de ses lignes, n'est permise qu'à l'effacement d'un compte fermé (ADR-017). Même forme que
--    `devis_fige` (0600, 0802). Ni NOW() ni horloge : aucune date lue.
CREATE FUNCTION facture_figee() RETURNS trigger
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp
AS $fonction$
DECLARE
    compte_de_la_ligne uuid;
    etat_de_la_facture text;
    etat_du_compte text;
BEGIN
    IF TG_TABLE_NAME = 'brouillon_facture' THEN
        compte_de_la_ligne := OLD.compte_id;
        etat_de_la_facture := OLD.etat;
    ELSE
        IF TG_OP = 'INSERT' THEN
            compte_de_la_ligne := NEW.compte_id;
            SELECT f.etat INTO etat_de_la_facture FROM brouillon_facture f WHERE f.compte_id = NEW.compte_id AND f.id = NEW.facture_id;
        ELSE
            compte_de_la_ligne := OLD.compte_id;
            SELECT f.etat INTO etat_de_la_facture FROM brouillon_facture f WHERE f.compte_id = OLD.compte_id AND f.id = OLD.facture_id;
        END IF;
    END IF;
    IF etat_de_la_facture IS NULL OR etat_de_la_facture = 'brouillon' THEN
        IF TG_OP = 'DELETE' THEN
            RETURN OLD;
        END IF;
        RETURN NEW;
    END IF;
    IF TG_OP = 'DELETE' THEN
        SELECT c.etat INTO etat_du_compte FROM compte c WHERE c.id = compte_de_la_ligne;
        IF etat_du_compte IS DISTINCT FROM 'ferme' THEN
            RAISE EXCEPTION 'facture figée : une facture % ne se supprime pas (%)', etat_de_la_facture, TG_TABLE_NAME;
        END IF;
        RETURN OLD;
    END IF;
    IF TG_TABLE_NAME <> 'brouillon_facture' THEN
        RAISE EXCEPTION 'facture figée : les lignes d''une facture % ne s''écrivent plus', etat_de_la_facture;
    END IF;
    IF (to_jsonb(NEW) - 'etat' - 'version' - 'modifie_le') <> (to_jsonb(OLD) - 'etat' - 'version' - 'modifie_le') THEN
        RAISE EXCEPTION 'facture figée : le contenu d''une facture % ne se modifie pas', OLD.etat;
    END IF;
    IF NOT (OLD.etat = 'emise' AND NEW.etat = 'envoyee') THEN
        RAISE EXCEPTION 'facture figée : transition % → % refusée', OLD.etat, NEW.etat;
    END IF;
    RETURN NEW;
END
$fonction$;

CREATE TRIGGER facture_figee BEFORE UPDATE OR DELETE ON brouillon_facture
    FOR EACH ROW EXECUTE FUNCTION facture_figee();
CREATE TRIGGER ligne_facture_figee BEFORE INSERT OR UPDATE OR DELETE ON ligne_brouillon_facture
    FOR EACH ROW EXECUTE FUNCTION facture_figee();
