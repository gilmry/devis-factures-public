-- Story 6.10 — la trace « avertissement montré » (ADR-016, point 6) : pour chaque document à émettre
-- (`sujet` : l'identifiant de ce qui sera émis, brouillon de facture compris), le dernier texte de
-- l'avertissement de non-certification que le SERVICE a montré avant la confirmation, et l'heure du
-- service. L'émission relit ce texte et le donne au cœur, qui le compare au texte du jour du profil.
-- Écrite par le service seul (aucune route n'accepte le texte de l'écran). Table du PROPRIÉTAIRE
-- (compte_id, politique forcée) ; aucune clé vers un brouillon : la trace ne dépend d'aucune table de
-- document et ne retient rien (la suppression du compte l'emporte). Le texte vu est figé, lui, dans
-- l'instantané du document émis. Numéro pris dans la plage 0800 à 0849 (voie A du Sprint 8).
CREATE TABLE avertissement_presente (
    compte_id UUID NOT NULL REFERENCES compte (id) ON DELETE CASCADE,
    sujet UUID NOT NULL,
    texte TEXT NOT NULL,
    presente_le TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (compte_id, sujet)
);

ALTER TABLE avertissement_presente ENABLE ROW LEVEL SECURITY;
ALTER TABLE avertissement_presente FORCE ROW LEVEL SECURITY;
CREATE POLICY proprietaire ON avertissement_presente
    USING (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid)
    WITH CHECK (compte_id = NULLIF(current_setting('df.compte', true), '')::uuid);
