-- Réversion d'E67 : la table du domaine d'exemple, à l'identique de 0001 (vide).
CREATE TABLE IF NOT EXISTS taches (
  id VARCHAR(64) NOT NULL PRIMARY KEY,
  title VARCHAR(255) NOT NULL,
  done BOOLEAN NOT NULL DEFAULT FALSE,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_taches_created_at ON taches (created_at)
