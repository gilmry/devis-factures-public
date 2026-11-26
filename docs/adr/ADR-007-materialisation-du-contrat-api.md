# ADR-007 — Matérialisation du contrat d'API

- **Statut** : proposée (à poser au Sprint 0, avant la première story)
- **Proposée par** : l'Architecte, le 2026-11-18
- **À valider par** : Gilles Maury
- **Amendée le 2026-11-18** : Carnet a déjà matérialisé son contrat selon les quatre éléments (son ADR-003, vérifié dans ses sources). On reprend son mécanisme au lieu d'étendre le générateur du kit. Les points 1, 2 et 4 de la décision sont réécrits ; l'alternative « générateur public » n'est plus écartée, elle est retenue.
- **Amendée le 2026-11-18 (2)** : Gilles Maury a tranché T10 (registre, tableau « Tranchés ») : **ce qui vient de lui, Carnet et kit Foyer, entre sous licence MIT**. La réserve « sous réserve de T10 » est levée ; le portage suit la méthode de l'ADR-015 (fichier d'avis, un commit par pièce).
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la règle « aucun échange ne porte de somme, de taxe ni de numéro » est levée. Un montant voyage en entier d'unités mineures avec le code de sa monnaie et son nombre de décimales ; le contrat ne contient aucune liste fermée de monnaies ni de taux (gate FIS1).

## Contexte

`foyer/skills/contrat-api.md` exige quatre éléments, non optionnels, dès le Sprint 0 : annotation exhaustive à la source, client généré, désérialisation stricte, tests de contrat en CI. Le PRD (§9bis) renvoie le contrat à l'Architecte.

État de `kit-actix`, relevé le 2026-11-18 :

| Élément | État |
|---|---|
| 1. Annotation à la source | **Absent.** La spec `openapi/todos.openapi.json` est écrite à la main |
| 2. Client généré | Présent, par un générateur maison (`frontend-todos/scripts/gen-api.mjs`) qui ne connaît que GET, POST, PATCH, DELETE, le seul paramètre `{id}`, les réponses 200 et 201 |
| 3. Désérialisation stricte | Présent (`deny_unknown_fields`) |
| 4. Tests de contrat | **Partiel.** Le gate `contrat` vérifie seulement que `api.ts` est à jour par rapport à la spec ; rien ne compare la spec au code, rien ne vérifie que chaque opération répond |

Une spec écrite à la main peut dériver du code sans qu'aucun gate ne le voie.

## Décision proposée

1. **Annotation à la source avec `utoipa`**, dans la version figée par Carnet (la 5 ; la première version de cette fiche relevait la 6.0.0, non retenue). Chaque route passe par un **catalogue de routes** qui ne compile pas sans annotation ; chaque réponse et chaque corps de requête déclare un **exemple** ; un programme du dépôt écrit `openapi/api.json`, commité, jamais édité. Repris de `http-a/src/{catalogue,openapi}.rs` et `http-a/src/bin/openapi.rs` de Carnet.
2. **Client généré par des outils publics** : `openapi-typescript` pour les types, `openapi-fetch` pour les appels, derrière un seul fichier d'accès réseau. Repris de `frontend/src/client.ts` de Carnet. Le générateur maison du kit n'est pas repris.
3. **Désérialisation stricte** maintenue sur tout DTO d'entrée.
4. **Gate `contrat`, repris de Carnet** : la spec régénérée et le client régénéré sont identiques à ceux du dépôt ; vérification des types du frontend ; et, dans les tests, **chaque code de réponse déclaré a un scénario joué**, chaque exemple est conforme à son schéma, aucun schéma n'expose un champ secret. Les scénarios générés depuis le document (champ inconnu refusé, appel sans session refusé) sont repris ; **le scénario généré d'accès croisé est à réécrire** pour un cloisonnement par propriétaire (ADR-015, point 4).
5. **Règles du contrat** : version `v1` ; le propriétaire ne figure dans aucune entrée ; chaque erreur porte un code stable et un message en français ; **aucun échange ne porte de somme, de taxe ni de numéro** tant que le point fiscal correspondant n'est pas confirmé (ADR-013) ; les évolutions sont additives. Retirer ou renommer un champ est une rupture : point irréversible, soumis à un humain.

## Alternatives écartées

- **Garder la spec écrite à la main** : c'est l'écart même que `contrat-api.md` interdit.
- **Étendre le générateur maison du kit** (proposition de la première version) : abandonnée ; Carnet a déjà fait le choix d'outils publics et l'a éprouvé.
- **Écrire la spec d'abord et générer le serveur** : pas d'outillage mûr retenu par le kit pour Actix.

## Conséquences

- Travail de socle : porter le mécanisme de Carnet, écrire le test croisé par propriétaire. T10 est tranchée (licence MIT) : méthode de l'ADR-015.
- Des dépendances de plus (`utoipa` côté Rust ; `openapi-typescript` et `openapi-fetch` côté npm), suivies par le plan de gestion des vulnérabilités.
- Les îlots ne peuvent plus appeler une adresse écrite à la main (vérifié par `verify`).
- Ce travail est utile à `kit-actix` lui-même : à reverser, décision de Gilles Maury.
