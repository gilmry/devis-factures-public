-- Retour de 6.1 : l'état `converti` et sa transition retirés, la règle « devis figé » de 0600 rétablie
-- mot pour mot. Sur une base qui porte des devis convertis, le retour de la contrainte d'état échoue :
-- c'est une migration de schéma en production (arbitrage humain), rien n'est perdu en silence.
ALTER TABLE devis DROP CONSTRAINT IF EXISTS devis_etat_check;
ALTER TABLE devis ADD CONSTRAINT devis_etat_check CHECK (etat IN ('brouillon', 'envoye', 'accepte', 'refuse', 'annule'));
CREATE OR REPLACE FUNCTION devis_fige() RETURNS trigger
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
