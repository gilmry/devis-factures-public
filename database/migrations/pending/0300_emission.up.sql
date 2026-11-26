-- S0.19 — l'émission (ADR-016, G1, G3, G4 ; ADR-017, points 2, 4 et 5). Tables du PROPRIÉTAIRE
-- (compte_id, clé étrangère, politique forcée, PRO1). Numéro pris dans la plage 0300 à 0399 (voie 2
-- du Sprint 3).
--
-- 1. La fonction commune des tables EN AJOUT SEUL, dans sa FORME FINALE (ADR-017, point 4). Toute
--    table en ajout seul créée plus tard (reponse_devis 4.8, trace_remise 5.4, image_emise et
--    image_document S4, paiement 6.6) la reprend par deux déclencheurs, sans la réécrire :
--      CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON <table>
--        FOR EACH ROW EXECUTE FUNCTION ajout_seul('<variante>');
--      CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON <table>
--        FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('<variante>');
--    Variantes : 'document' (la ligne est un document émis), 'rattachee' (la ligne se rattache au
--    document nommé par sa colonne document_id), 'image_emise', 'echeance'.
--    - Modification : TOUJOURS refusée. Vidage (TRUNCATE) : toujours refusé.
--    - Suppression : refusée SAUF si le compte de la ligne est « fermé » (lu dans compte) et, pour
--      un document ou une ligne rattachée, si la plus tardive des échéances du document est
--      strictement antérieure à CURRENT_DATE (le lendemain de l'échéance) ; la ligne plus citée est
--      imposée par les clés étrangères en RESTRICT. image_emise : compte fermé (image_document la
--      tient par sa clé). echeance_conservation : compte fermé et document nommé disparu.
--    - Insertion : libre, sauf dans echeance_conservation (compte fermé, durée figée non vide,
--      échéance au moins égale à l'émission augmentée de la durée, jamais avant une échéance déjà
--      écrite : une échéance ne recule jamais).
--    L'état « fermé » n'existe pas encore (1.6) : la suppression n'est jamais permise aujourd'hui,
--    et aucune migration n'aura à affaiblir ces déclencheurs. Ni NOW(), ni réglage de date, ni
--    horloge injectée : la base compare à CURRENT_DATE, calculée en temps universel (fuseau fixé
--    sur la fonction : un réglage de session ne la déplace pas). SECURITY DEFINER : la fonction lit
--    compte (table globale) même dans la transaction du rôle du propriétaire ; search_path fixé.
--    Le contrôle G2 étendu de `verify` refuse toute migration ou tout code qui désactive, supprime
--    ou remplace ces déclencheurs, hors d'une migration nommée qui les recrée à l'identique.
CREATE FUNCTION ajout_seul() RETURNS trigger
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

-- 2. Les documents émis. Clé (compte_id, id), comme client. Clés étrangères : vers compte, et vers
--    le document d'origine ; AUCUNE vers une table effaçable (ADR-017, point 2). La colonne client
--    porte l'identifiant du client au moment de l'émission, SANS clé étrangère (ADR-017 amendée).
--    emis_le (date calendaire dans le fuseau P14) et conservation_mois (durée P11 du jour, vide si
--    « non renseigné ») sont des DONNÉES figées : aucune durée n'est écrite ici (FIS1).
CREATE TABLE document_emis (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    type_document VARCHAR(32) NOT NULL CHECK (type_document IN ('devis', 'facture', 'facture_acompte', 'avoir')),
    etat VARCHAR(40) NOT NULL CHECK (etat IN ('emis', 'en_attente_de_certification', 'refuse_par_le_dispositif')),
    serie VARCHAR(64),
    rang BIGINT CHECK (rang >= 1),
    document_origine UUID,
    client UUID,
    emis_le DATE NOT NULL,
    conservation_mois INTEGER,
    fuseau TEXT NOT NULL,
    base_des_fuseaux TEXT NOT NULL,
    profil_code VARCHAR(8) NOT NULL,
    profil_revision INTEGER NOT NULL,
    profil_empreinte CHAR(64) NOT NULL,
    coeur_version VARCHAR(32) NOT NULL,
    coeur_empreinte CHAR(64) NOT NULL,
    monnaie VARCHAR(8) NOT NULL,
    total_du BIGINT,
    net_a_payer BIGINT,
    logo CHAR(64),
    instantane TEXT NOT NULL,
    empreinte_contenu CHAR(64) NOT NULL,
    PRIMARY KEY (compte_id, id),
    CHECK ((serie IS NULL) = (rang IS NULL)),
    UNIQUE (compte_id, type_document, serie, rang),
    FOREIGN KEY (compte_id, document_origine) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT
);

-- 3. Le compteur de chaque série, verrouillé dans la transaction de l'émission (G3). Table
--    EFFAÇABLE (effacée à la fermeture, ADR-017 point 2) : elle n'est pas en ajout seul.
CREATE TABLE compteur_numero (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    serie VARCHAR(64) NOT NULL,
    dernier BIGINT NOT NULL CHECK (dernier >= 0),
    dernier_emis_le DATE,
    PRIMARY KEY (compte_id, serie)
);

-- 4. Réponses d'un dispositif d'émission certifiée (ADR-016, point 7) : vide tant qu'aucun profil
--    livré n'est raccordé. En ajout seul, rattachée à son document.
CREATE TABLE certification (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    demande TEXT NOT NULL,
    reponse TEXT,
    moment TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, id),
    FOREIGN KEY (compte_id, document_id) REFERENCES document_emis (compte_id, id) ON DELETE RESTRICT
);

-- 5. Échéances de conservation (ADR-017, point 5) : VIDE (1.6 l'écrit à la fermeture). Elle nomme son
--    document par son identifiant, SANS clé étrangère (le document et son échéance se bloqueraient).
CREATE TABLE echeance_conservation (
    id UUID NOT NULL,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE RESTRICT,
    document_id UUID NOT NULL,
    echeance DATE NOT NULL,
    duree_mois INTEGER NOT NULL,
    depart DATE NOT NULL,
    profil_code VARCHAR(8) NOT NULL,
    profil_revision INTEGER NOT NULL,
    calculee_le DATE NOT NULL,
    PRIMARY KEY (compte_id, id)
);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON document_emis
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('document');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON document_emis
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('document');
CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON certification
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON certification
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('rattachee');
CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON echeance_conservation
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('echeance');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON echeance_conservation
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('echeance');

ALTER TABLE document_emis ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_emis FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON document_emis
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
ALTER TABLE compteur_numero ENABLE ROW LEVEL SECURITY;
ALTER TABLE compteur_numero FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON compteur_numero
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
ALTER TABLE certification ENABLE ROW LEVEL SECURITY;
ALTER TABLE certification FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON certification
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
ALTER TABLE echeance_conservation ENABLE ROW LEVEL SECURITY;
ALTER TABLE echeance_conservation FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON echeance_conservation
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);

-- 6. Mode « par rôle » : le rôle des transactions du propriétaire n'a ni la modification, ni la
--    suppression, ni le vidage des tables en ajout seul (ADR-017, point 4 : le droit de supprimer
--    n'ira qu'au rôle de la tâche d'effacement, 1.7). En mode « sans rôle », les déclencheurs sont la
--    seule barrière.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE UPDATE, DELETE, TRUNCATE ON document_emis, certification, echeance_conservation FROM devis_factures_proprietaire';
  END IF;
END
$$;
