-- Story 5.6 — le client accepte ou refuse par le lien, avec un code (ADR-011, amendée).
--
-- 1. Le code en cours d'un lien : son empreinte LENTE seule (Argon2, jamais le code), son échéance, ses
--    essais ; et les demandes de code, comptées par fenêtre. Redemander le lien efface le code.
ALTER TABLE lien_document ADD COLUMN code_empreinte TEXT;
ALTER TABLE lien_document ADD COLUMN code_expire_le TIMESTAMPTZ;
ALTER TABLE lien_document ADD COLUMN code_essais INTEGER NOT NULL DEFAULT 0 CHECK (code_essais >= 0);
ALTER TABLE lien_document ADD COLUMN demandes_depuis TIMESTAMPTZ;
ALTER TABLE lien_document ADD COLUMN demandes INTEGER NOT NULL DEFAULT 0 CHECK (demandes >= 0);
ALTER TABLE lien_document ADD CONSTRAINT lien_document_code_complet CHECK ((code_empreinte IS NULL) = (code_expire_le IS NULL));

-- 2. Le message du code : une sorte de plus dans la file des courriels (gabarit fixe).
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant', 'code_reponse'));

-- 3. La trace d'une réponse par le lien, dans `reponse_devis` (ajout seul, posée par 4.8) : « notée par
--    le client », l'adresse à laquelle le code a été envoyé et la version du devis répondue ; une
--    réponse notée par le professionnel n'en porte aucune. Colonnes ajoutées, déclencheurs intacts.
ALTER TABLE reponse_devis ADD COLUMN adresse_code TEXT;
ALTER TABLE reponse_devis ADD COLUMN version_devis BIGINT;
ALTER TABLE reponse_devis DROP CONSTRAINT reponse_devis_notee_par_check;
ALTER TABLE reponse_devis ADD CONSTRAINT reponse_devis_notee_par_check CHECK (notee_par IN ('professionnel', 'client'));
ALTER TABLE reponse_devis ADD CONSTRAINT reponse_devis_voie_lien
    CHECK ((notee_par = 'client') = (adresse_code IS NOT NULL AND version_devis IS NOT NULL));
