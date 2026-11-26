-- Story 8.1 — prévenir chaque compte qu'une violation de données touche (NF-16, mesures a et b ;
-- ADR-017, point 3). Numéro pris dans la plage 1300 à 1349 (Sprint 13).
--
-- Aucune table nouvelle : l'avertissement est un message de la file des courriels (S0.10), d'une
-- sorte de plus, déposé par la commande d'exploitation dans une transaction où le compte est posé
-- (la politique du propriétaire de 0004 s'applique telle quelle ; aucune politique transversale).
-- Il porte la RÉFÉRENCE DU SIGNALEMENT, écrite par l'exploitant : c'est elle qui fait qu'un compte
-- n'est prévenu qu'UNE fois pour un même signalement, par une contrainte d'unicité que la base
-- tient elle-même (une commande relancée, ou deux commandes à la fois, ne déposent rien de plus).
-- Les autres sortes n'en portent aucune (plusieurs valeurs vides ne se heurtent pas : SQL portable).
ALTER TABLE courriel_sortant ADD COLUMN signalement VARCHAR(64);
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe', 'compte_existant', 'code_reponse', 'remise_document', 'avertissement_violation'));
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_signalement_si_violation
    CHECK ((sorte = 'avertissement_violation') = (signalement IS NOT NULL));
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_un_avertissement UNIQUE (compte_id, signalement);
