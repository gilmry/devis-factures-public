# ADR-002 — Kit de départ : Rust, `kit-actix`

- **Statut** : acceptée
- **Décidée par** : Gilles Maury (PO méthode et technique), le 2026-11-18 (registre `PROJET.md`, tableau « Tranchés », ligne « Kit »)
- **Tracée par** : l'Architecte, le 2026-11-18
- **Amendée le 2026-11-18** : Gilles Maury a répondu à la question T1 : Carnet (`../rmm`, dérivé de `kit-actix`) est repris comme gabarit pour ce que le kit n'a pas (registre, lignes « Kit » et « T1 » ; ADR-015). Le kit reste le point de départ instancié en B0. La liste des manques ci-dessous reste vraie du kit nu ; ce que Carnet en couvre est au tableau de l'architecture.

## Contexte

Le cadre Foyer part d'un kit vert plutôt que d'une page blanche. Le prototype du dépôt est en Next.js avec des données dans le navigateur ; `MVP.md` évoquait Supabase pour la suite. Ni l'un ni l'autre n'est une contrainte : ce sont des idées du prototype.

## Décision

Le projet part de **`foyer/kit-actix`** (Rust, Actix, PostgreSQL), à vérifier vert à froid en phase B0.

La destination est celle du cadre : **architecture hexagonale**, **contrat d'API matérialisé** (spec OpenAPI et client généré), **frontend en îlots d'abord**.

Le prototype Next.js n'est pas la base technique (son sort : ADR-004).

## Alternatives écartées

Le registre donne la décision, pas ses motifs ni les options comparées. Ce qui suit est la lecture de l'Architecte.

- **Continuer le prototype Next.js avec Supabase** : exclue par la décision. Lecture de l'Architecte : pas de kit vert, pas de harnais de gates, logique métier dans les écrans.
- **`kit-fastapi` ou `kit-php`** : non retenus par la décision. À noter : ces deux kits portent déjà l'authentification et le cloisonnement par propriétaire, `kit-actix` non (voir Conséquences).

## Conséquences

Ce que le kit apporte et ce qui lui manque est relevé en détail dans `docs/conception/04-architecture.md` (tableau K1 à K13). Les manques qui pèsent le plus :

- **Aucune authentification ni notion de propriétaire** dans `kit-actix` (foyer#32, ouverte, taille L) : à porter depuis Carnet avant toute donnée (ADR-005, ADR-015). La question T1 est répondue.
- **Contrat à moitié matérialisé** : spec écrite à la main, générateur de client limité, pas de test spec-sync ni endpoints-exist (ADR-007).
- **Pas d'Astro** malgré ce qu'annonce la documentation du kit : une page écrite à la main et un îlot Svelte (ADR-008).
- Rien pour le courriel, le dépôt de fichier, la fabrication de document, le travail sans réseau.
- Le plancher du kit n'a ni SBOM ni analyse de dépendances ni détecteur de secrets.

Le Sprint 0 est donc plus lourd qu'avec un kit complet ; la reprise de Carnet le ramène à un portage (ADR-015). Les ajouts faits dans le projet et utiles à tous (authentification, harnais de contrat) ont vocation à être reversés au kit : décision de Gilles Maury.

La pile est Rust 1.97.0 figée par le kit ; les gates tournent dans des conteneurs, le PO n'installe rien.
