-- Story 1.1 — inscription libre : une sorte de message de plus dans la file des courriels (« un
-- compte existe déjà », sans lien), et l'index qui sert au garde-fou de l'inscription ouverte (au plus
-- un message par adresse toutes les 15 minutes, cinq par 24 heures, comptés en base : ADR-005).
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant'));
CREATE INDEX courriel_sortant_destinataire ON courriel_sortant (compte_id, destinataire, depose_le);
