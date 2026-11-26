# ADR-003 — Archétype : stateful full-stack

- **Statut** : proposée (défaut annoncé par l'Architecte, selon `foyer/pilote/defaults.md` ; réversible tant que rien n'est fabriqué)
- **Proposée par** : l'Architecte, le 2026-11-18
- **À valider par** : Gilles Maury, à la signature de l'architecture

## Contexte

`foyer/bmad/archetypes.md` demande d'engager un archétype avant de concevoir : il fixe les couches en scope, les gates et les points irréversibles. Le registre laisse ce choix à l'Architecte.

Le produit garde des données (comptes, clients, documents) et a des écrans utilisés sur téléphone.

## Décision

**Stateful full-stack.**

- *Stateful* : persistance, migrations réversibles, concurrence.
- *Full-stack* : frontend en îlots, contrat matérialisé entre l'écran et le service, triple harnais sur les parcours de référence.

## Alternatives écartées

- **Stateful API-first** (service seul, écrans plus tard) : écartée ; la valeur se juge sur téléphone, et le PO valide sur preuve visible.
- **Stateless** : sans objet depuis ADR-001.

## Conséquences

- Les sept couches du gabarit d'architecture sont en scope.
- Gates bloquants : `plancher`, `verify`, `contrat`, `unit`, `bdd`, `integration`, `e2e`, `visuel`, `deploiement`. `doc-vivante` produit la preuve de valeur, sans bloquer.
- Gates conditionnels de l'archétype (`foyer/skills/gates.md`) : analyse des injections SQL, fichier de retour de migration au plancher, CSP et XSS sur les îlots, en-têtes de sécurité, analyse dynamique sur les flux critiques.
- Définition de terminé d'une story avec écran : `e2e` + `visuel` + `doc-vivante`.
- **Points irréversibles cumulés**, qui arrêtent le pilote et remontent à un humain : toute migration de schéma en production ; toute rupture du contrat ; le mapping branche → environnement ; le passage à des données réelles.
