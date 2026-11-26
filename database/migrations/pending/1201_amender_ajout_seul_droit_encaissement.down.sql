-- Réversion de 1201 : la fonction `ajout_seul()` retrouve le texte de la migration 0300, à
-- l'identique (le contrôle G2 étendu le relit). `droit_encaissement` redevient ineffaçable et la
-- variante 'journal' disparaît (la réversion de 1202, jouée avant, a retiré `journal_effacement`).
CREATE OR REPLACE FUNCTION ajout_seul() RETURNS trigger
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp
SET TimeZone = 'UTC'
AS $fonction$
DECLARE
    variante text := TG_ARGV[0];
    ligne jsonb;
    compte_de_la_ligne uuid;
    etat_du_compte text;
    document uuid;
    plus_tardive date;
    date_emission date;
    duree integer;
BEGIN
    IF variante IS NULL OR variante NOT IN ('document', 'rattachee', 'image_emise', 'echeance') THEN
        RAISE EXCEPTION 'ajout seul : variante inconnue « % » sur %', variante, TG_TABLE_NAME;
    END IF;
    IF TG_LEVEL = 'STATEMENT' THEN
        RAISE EXCEPTION 'ajout seul : % ne se vide pas (%)', TG_TABLE_NAME, TG_OP;
    END IF;
    IF TG_OP = 'UPDATE' THEN
        RAISE EXCEPTION 'ajout seul : une ligne de % ne se modifie jamais', TG_TABLE_NAME;
    END IF;
    IF TG_OP = 'INSERT' AND variante <> 'echeance' THEN
        RETURN NEW;
    END IF;
    IF TG_OP = 'INSERT' THEN
        ligne := to_jsonb(NEW);
    ELSE
        ligne := to_jsonb(OLD);
    END IF;
    compte_de_la_ligne := (ligne ->> 'compte_id')::uuid;
    SELECT c.etat INTO etat_du_compte FROM compte c WHERE c.id = compte_de_la_ligne;
    IF etat_du_compte IS DISTINCT FROM 'ferme' THEN
        RAISE EXCEPTION 'ajout seul : % refusé sur % : le compte n''est pas fermé', TG_OP, TG_TABLE_NAME;
    END IF;

    IF TG_OP = 'INSERT' THEN  -- echeance_conservation
        document := (ligne ->> 'document_id')::uuid;
        SELECT d.emis_le, d.conservation_mois INTO date_emission, duree
            FROM document_emis d WHERE d.compte_id = compte_de_la_ligne AND d.id = document;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'ajout seul : échéance d''un document absent';
        END IF;
        IF duree IS NULL THEN
            RAISE EXCEPTION 'ajout seul : durée de conservation non renseignée, aucune échéance possible';
        END IF;
        IF (ligne ->> 'echeance')::date < (date_emission + make_interval(months => duree))::date THEN
            RAISE EXCEPTION 'ajout seul : échéance antérieure à l''émission augmentée de la durée figée';
        END IF;
        IF EXISTS (SELECT 1 FROM echeance_conservation e
                   WHERE e.compte_id = compte_de_la_ligne AND e.document_id = document
                     AND e.echeance > (ligne ->> 'echeance')::date) THEN
            RAISE EXCEPTION 'ajout seul : une échéance ne recule jamais';
        END IF;
        RETURN NEW;
    END IF;

    -- Suppression, compte fermé.
    IF variante = 'image_emise' THEN
        RETURN OLD;
    END IF;
    IF variante = 'echeance' THEN
        IF EXISTS (SELECT 1 FROM document_emis d
                   WHERE d.compte_id = compte_de_la_ligne AND d.id = (ligne ->> 'document_id')::uuid) THEN
            RAISE EXCEPTION 'ajout seul : l''échéance d''un document encore conservé ne s''efface pas';
        END IF;
        RETURN OLD;
    END IF;
    IF variante = 'document' THEN
        document := (ligne ->> 'id')::uuid;
    ELSE
        document := (ligne ->> 'document_id')::uuid;
    END IF;
    SELECT max(e.echeance) INTO plus_tardive FROM echeance_conservation e
        WHERE e.compte_id = compte_de_la_ligne AND e.document_id = document;
    IF plus_tardive IS NULL OR NOT (plus_tardive < CURRENT_DATE) THEN
        RAISE EXCEPTION 'ajout seul : suppression refusée sur % avant le lendemain de l''échéance', TG_TABLE_NAME;
    END IF;
    RETURN OLD;
END
$fonction$;
