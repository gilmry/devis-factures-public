# Devis-Factures

Devis et factures pour indépendants et petites entreprises, pensé d'abord pour le Niger et d'abord
pour le téléphone.

> **Statut** : démonstration sur données fictives. Pas encore ouvert à de vrais utilisateurs
> (questions réglementaires en cours, voir `PROJET.md`).

## Ce que fait le service

- clients, devis, acceptation d'un devis par lien, factures, avoirs, paiements ;
- émission en PDF, numérotation et conservation des documents émis (tables en ajout seul) ;
- règles propres à chaque pays rangées dans des **profils** (`profils/`), jamais dans le code ;
- export pour le comptable, copie complète de ses données, fermeture du compte ;
- pages statiques qui tiennent sur un écran de 360 px et fonctionnent sans réseau.

## Architecture

Rust (Actix, sqlx, PostgreSQL) en hexagone : `domaine` → `application` → `adaptateurs` → `http`,
avec un cœur de facturation isolé (`coeur`, `coeur-adaptateurs`). Le front est construit par Astro
(`frontend/`), sur un client typé généré depuis le contrat OpenAPI (`openapi/api.json`).

La conception est dans `docs/conception/`, les décisions dans `docs/adr/`, le contrat de travail
(gates, configuration, règles) dans `AGENTS.md`.

## Démarrer

Seuls Docker, bash, git, curl et python3 sont nécessaires sur le poste :

```bash
git clone https://github.com/gilmry/devis-factures-public.git
cd devis-factures-public
bash harness/gate-lourd.sh bash harness/ci.sh   # tous les contrôles, en conteneurs
```

La configuration du serveur passe par l'environnement (préfixe `DF_`) ; `.env.example` en donne la
liste, sans valeur réelle.

## Licence

MIT (`LICENSE`). Les pièces reprises du kit Foyer et de Carnet sont listées dans `AVIS-TIERS.md`.
Signaler une faille : `SECURITY.md`.
