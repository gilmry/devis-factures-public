-- S0.9 — isolation par propriétaire, mode « par rôle » (ADR-015, points 4 et 5). Écrite à neuf, sur
-- le modèle de la migration 0003_rls de Carnet. Le rôle `devis_factures_proprietaire` (sans
-- privilège, jamais propriétaire des tables) n'est PAS créé ici : le login de l'application n'a pas
-- le droit de créer un rôle ; c'est l'administrateur de la base qui le pose, si la cible le permet.
-- S'il existe, toute table créée ensuite par ce login lui est ouverte en lecture et en écriture ;
-- la politique forcée de chaque table du propriétaire fait le reste. Sans ce rôle (mode sans rôle),
-- rien n'est fait ici.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'GRANT USAGE ON SCHEMA public TO devis_factures_proprietaire';
    EXECUTE 'ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO devis_factures_proprietaire';
  END IF;
END
$$;
