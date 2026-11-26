-- Story 4.7 — envoyer un devis (FR-036 ; ADR-016, G1, G4 ; architecture, « devis »). Numéro pris
-- dans la plage 0600 à 0649 (voie A du Sprint 6).
--
-- 1. L'état d'un devis s'élargit : `brouillon` → `envoye` (4.7) → `accepte` | `refuse` (4.8) |
--    `annule` (4.9). « Expiré » ne se garde pas : il se déduit de la date de validité (défaut N8).
--    `converti` (6.1) viendra avec sa story.
ALTER TABLE devis DROP CONSTRAINT devis_etat_check;
ALTER TABLE devis ADD CONSTRAINT devis_etat_check CHECK (etat IN ('brouillon', 'envoye', 'accepte', 'refuse', 'annule'));

-- 2. Un devis envoyé cite son document émis (clé composée : jamais celui d'un autre compte ; RESTRICT :
--    le document ne disparaît pas sous son devis) ; un brouillon n'en cite aucun ; un document n'est
--    cité que par un devis. La table devis reste EFFAÇABLE (ADR-017, point 2) : c'est elle qui cite
--    la table en ajout seul, jamais l'inverse.
ALTER TABLE devis ADD COLUMN document_id UUID;
ALTER TABLE devis ADD CONSTRAINT devis_document FOREIGN KEY (compte_id, document_id)
    REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT;
ALTER TABLE devis ADD CONSTRAINT devis_document_si_envoye CHECK ((etat = 'brouillon') = (document_id IS NULL));
CREATE UNIQUE INDEX devis_document_unique ON devis (compte_id, document_id) WHERE document_id IS NOT NULL;

-- 3. Un devis envoyé ne change plus (« refusé par le service et par la base ») : hors d'un brouillon,
--    la base refuse toute modification de son contenu, tout retour en brouillon, toute transition
--    autre que `envoye` → `accepte` | `refuse` | `annule` (seuls l'état, la version et la date de
--    modification bougent alors), et toute écriture de ses lignes. La suppression d'un devis non
--    brouillon, ou de ses lignes, n'est permise qu'à l'effacement d'un compte fermé (ADR-017), comme
--    pour les tables en ajout seul. Ces déclencheurs ne sont PAS ceux de l'ajout seul (la table est
--    effaçable et cite client) : ils ne portent pas leur nom. Ni NOW() ni horloge : aucune date lue.
CREATE FUNCTION devis_fige() RETURNS trigger
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp
AS $fonction$
DECLARE
    compte_de_la_ligne uuid;
    etat_du_devis text;
    etat_du_compte text;
BEGIN
    IF TG_TABLE_NAME = 'devis' THEN
        compte_de_la_ligne := OLD.compte_id;
        etat_du_devis := OLD.etat;
    ELSE
        IF TG_OP = 'INSERT' THEN
            compte_de_la_ligne := NEW.compte_id;
            SELECT d.etat INTO etat_du_devis FROM devis d WHERE d.compte_id = NEW.compte_id AND d.id = NEW.devis_id;
        ELSE
            compte_de_la_ligne := OLD.compte_id;
            SELECT d.etat INTO etat_du_devis FROM devis d WHERE d.compte_id = OLD.compte_id AND d.id = OLD.devis_id;
        END IF;
    END IF;
    IF etat_du_devis IS NULL OR etat_du_devis = 'brouillon' THEN
        IF TG_OP = 'DELETE' THEN
            RETURN OLD;
        END IF;
        RETURN NEW;
    END IF;
    IF TG_OP = 'DELETE' THEN
        SELECT c.etat INTO etat_du_compte FROM compte c WHERE c.id = compte_de_la_ligne;
        IF etat_du_compte IS DISTINCT FROM 'ferme' THEN
            RAISE EXCEPTION 'devis figé : un devis % ne se supprime pas (%)', etat_du_devis, TG_TABLE_NAME;
        END IF;
        RETURN OLD;
    END IF;
    IF TG_TABLE_NAME <> 'devis' THEN
        RAISE EXCEPTION 'devis figé : les lignes d''un devis % ne s''écrivent plus', etat_du_devis;
    END IF;
    -- Le contenu d'abord (même état : seul le contenu changerait), puis la transition.
    IF (to_jsonb(NEW) - 'etat' - 'version' - 'modifie_le') <> (to_jsonb(OLD) - 'etat' - 'version' - 'modifie_le') THEN
        RAISE EXCEPTION 'devis figé : le contenu d''un devis % ne se modifie pas', OLD.etat;
    END IF;
    IF NOT (OLD.etat = 'envoye' AND NEW.etat IN ('accepte', 'refuse', 'annule')) THEN
        RAISE EXCEPTION 'devis figé : transition % → % refusée', OLD.etat, NEW.etat;
    END IF;
    RETURN NEW;
END
$fonction$;

CREATE TRIGGER devis_fige BEFORE UPDATE OR DELETE ON devis
    FOR EACH ROW EXECUTE FUNCTION devis_fige();
CREATE TRIGGER ligne_devis_figee BEFORE INSERT OR UPDATE OR DELETE ON ligne_devis
    FOR EACH ROW EXECUTE FUNCTION devis_fige();
