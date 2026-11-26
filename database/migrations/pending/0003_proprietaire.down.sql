-- Retour de S0.9 : retire les droits par défaut posés pour le rôle du propriétaire, s'il existe.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devis_factures_proprietaire') THEN
    EXECUTE 'ALTER DEFAULT PRIVILEGES IN SCHEMA public REVOKE SELECT, INSERT, UPDATE, DELETE ON TABLES FROM devis_factures_proprietaire';
    EXECUTE 'REVOKE USAGE ON SCHEMA public FROM devis_factures_proprietaire';
  END IF;
END
$$;
