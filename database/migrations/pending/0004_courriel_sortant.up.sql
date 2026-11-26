-- S0.10 — file des courriels du service (ADR-010). Écrite à neuf, sur le modèle de la table
-- `courriel_sortant` de Carnet : table du PROPRIÉTAIRE (compte_id, clé étrangère, politique forcée,
-- PRO1). La tâche d'envoi la lit pour tous les comptes par un accès de plateforme énuméré
-- (df.plateforme = 'envoi_courriels'), et seulement ainsi. Le corps est effacé après l'envoi ; seule
-- une catégorie d'erreur est gardée, jamais la réponse du serveur distant.
CREATE TABLE courriel_sortant (
    id UUID PRIMARY KEY,
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    sorte VARCHAR(32) NOT NULL CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe')),
    destinataire VARCHAR(254) NOT NULL,
    sujet VARCHAR(200) NOT NULL,
    corps TEXT,
    etat VARCHAR(16) NOT NULL CHECK (etat IN ('en_attente', 'envoye', 'echoue')),
    tentatives INTEGER NOT NULL DEFAULT 0 CHECK (tentatives >= 0),
    categorie_erreur VARCHAR(64),
    depose_le TIMESTAMPTZ NOT NULL,
    prochain_essai_le TIMESTAMPTZ NOT NULL,
    envoye_le TIMESTAMPTZ
);
CREATE INDEX courriel_sortant_a_envoyer ON courriel_sortant (prochain_essai_le) WHERE etat = 'en_attente';
CREATE INDEX courriel_sortant_compte ON courriel_sortant (compte_id);

ALTER TABLE courriel_sortant ENABLE ROW LEVEL SECURITY;
ALTER TABLE courriel_sortant FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON courriel_sortant
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid
           OR current_setting('df.plateforme', true) = 'envoi_courriels')
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid
                OR current_setting('df.plateforme', true) = 'envoi_courriels');
