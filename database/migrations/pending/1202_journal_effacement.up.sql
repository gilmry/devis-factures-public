-- Story 1.7 — le journal des effacements (ADR-017, point 6). Numéro pris dans la plage 1200 à 1249
-- (voie 1, Sprint 12).
--
-- Une ligne par document émis effacé à son échéance : la preuve qu'on a effacé à la bonne date, et
-- seulement alors. Identifiants, type, échéance, date de l'effacement : AUCUN contenu, AUCUNE donnée
-- personnelle (ni numéro, ni client, ni montant, ni adresse).
--
-- Table GLOBALE (database/tables-globales.txt) : elle survit au compte. Elle nomme donc le compte et
-- le document par leur identifiant, SANS clé étrangère (comme echeance_conservation nomme son
-- document) et sans colonne `compte_id` : elle n'est ni effacée ni gardée « avec le compte » à la
-- fermeture, elle n'appartient à personne.
--
-- EN AJOUT SEUL, variante 'journal' (migration 1201) : insertion seule ; modification, suppression
-- et vidage toujours refusés, quel que soit l'état du compte. JAMAIS EFFACÉE.
--
-- Qui y écrit : le seul accès de plateforme de la tâche d'effacement (df.plateforme =
-- 'effacement'), par une politique forcée ; qui la lit : ce même accès. Le propriétaire d'un compte
-- n'y voit rien, dans les deux modes ; en mode « par rôle », son rôle n'y a aucun droit.
CREATE TABLE journal_effacement (
    compte UUID NOT NULL,
    document UUID NOT NULL,
    type_document VARCHAR(32) NOT NULL CHECK (type_document IN ('devis', 'facture', 'facture_acompte', 'avoir')),
    echeance DATE NOT NULL,
    efface_le DATE NOT NULL,
    PRIMARY KEY (compte, document),
    -- Jamais le jour de l'échéance ni avant : le lendemain au plus tôt.
    CONSTRAINT journal_effacement_apres_l_echeance CHECK (efface_le > echeance)
);

CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON journal_effacement
    FOR EACH ROW EXECUTE FUNCTION ajout_seul('journal');
CREATE TRIGGER ajout_seul_table BEFORE TRUNCATE ON journal_effacement
    FOR EACH STATEMENT EXECUTE FUNCTION ajout_seul('journal');

ALTER TABLE journal_effacement ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_effacement FORCE ROW LEVEL SECURITY;
CREATE POLICY effacement ON journal_effacement
    USING (current_setting('df.plateforme', true) = 'effacement')
    WITH CHECK (current_setting('df.plateforme', true) = 'effacement');

-- Mode « par rôle » : le rôle du propriétaire n'a aucun droit sur le journal (les droits par défaut
-- de 0003 lui en donnaient sur toute table neuve).
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'REVOKE ALL ON journal_effacement FROM devis_factures_proprietaire';
  END IF;
END
$$;
