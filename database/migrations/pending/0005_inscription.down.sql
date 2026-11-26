-- Retour de 1.1 : retire l'index et la sorte « compte_existant ». Les messages de cette sorte sont
-- effacés d'abord (la politique forcée cacherait ces lignes au propriétaire des tables : elle est
-- suspendue le temps de l'effacement, puis reposée).
DROP INDEX IF EXISTS courriel_sortant_destinataire;
ALTER TABLE courriel_sortant NO FORCE ROW LEVEL SECURITY;
DELETE FROM courriel_sortant WHERE sorte = 'compte_existant';
ALTER TABLE courriel_sortant FORCE ROW LEVEL SECURITY;
ALTER TABLE courriel_sortant DROP CONSTRAINT courriel_sortant_sorte_check;
ALTER TABLE courriel_sortant ADD CONSTRAINT courriel_sortant_sorte_check
    CHECK (sorte IN ('confirmation', 'nouveau_mot_de_passe'));
