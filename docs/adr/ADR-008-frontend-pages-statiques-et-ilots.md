# ADR-008 — Frontend : pages statiques Astro, îlots Svelte, îlots d'abord dès la première page

- **Statut** : proposée
- **Proposée par** : l'Architecte, le 2026-11-18
- **À valider par** : Gilles Maury
- **Amendée le 2026-11-18** : Carnet fait déjà ce que cette fiche proposait de prouver : Astro en sortie statique, îlots Svelte 5, CSP par empreintes, pages servies par le programme Rust sur la même origine (vérifié dans `frontend/astro.config.mjs` et `http-a/src/bin/serveur.rs` de Carnet). Le « point à prouver au Sprint 0 » est levé pour la CSP. Tailwind est abandonné. Détail ci-dessous.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : les écrans affichent les montants à partir du nombre de décimales et du sigle reçus du service ; aucun calcul de somme dans le navigateur, aucun format de pays écrit dans un écran (gate FIS1).

## Contexte

La destination fixée par ADR-002 est « îlots d'abord ». `foyer/KITS.md` et l'`AGENTS.md` du kit annoncent « Astro + Svelte », mais `kit-actix` contient en réalité une page `public/index.html` écrite à la main et un îlot Svelte 5 construit par Vite. Il n'y a ni gabarit de page, ni navigation, ni plusieurs pages.

Le produit a une quinzaine d'écrans (PRD §8), utilisés d'abord sur téléphone, sur un réseau lent ou intermittent (NF-01, NF-02, NF-08). L'hébergement prouvé pour le kit sert un programme unique : pas de serveur Node en production.

## Décision proposée

- **Pages construites par Astro en mode statique** (aucun rendu côté serveur), déposées dans `public/` et servies par le programme Rust, **même origine** que l'API.
- **Îlots Svelte 5** pour tout ce qui est interactif ; ils n'appellent l'API que par le client généré (ADR-007).
- **Une page par écran**. L'identifiant d'une fiche ou d'un brouillon passe en paramètre d'adresse (`?id=…`) : pas de routage côté serveur, et des pages qui se mettent en cache telles quelles pour le travail sans réseau (ADR-009).
- **Îlots d'abord (D2) dès la première page** : le projet est neuf, il n'y a ni ancien rendu à remplacer ni dérive à mesurer.
- **L'arbitrage « bascule frontend D2 » de `foyer/pilote/arbitrage.md` n'est pas supprimé pour autant** : il suppose un ancien rendu à comparer, qui n'existe pas ici. Ce qu'il protège reste dû : la validation par le PO du premier écran sur preuve (parcours `e2e` vert, goldens du gate `visuel`) et le choix des parcours « critiques » filmés. À confirmer par Gilles Maury que cette lecture tient.
- **Styles** : ceux du gabarit de Carnet comme point de départ ; la mise en forme du prototype est reprise à la main. **Tailwind n'est pas conservé** (amendement) : Carnet s'en passe, sa CSP par empreintes est éprouvée avec ses propres styles, et c'est une dépendance de moins. Aucune feuille de style ni police chargée depuis un autre site.
- **Largeur de référence : 360 px.** Navigation en barre basse. Goldens du gate `visuel` à cette largeur.
- **Textes en français dans un catalogue par domaine**, pas dans le balisage (Q8 sur les langues reste ouverte).
- **CSP stricte** : `default-src 'self'`, pas de script en ligne.

**Amendement du 2026-11-18 : ce que Carnet apporte et ce qui reste**

- **Repris** : la configuration Astro (sortie statique, CSP par empreintes posée en balise dans chaque page), le gabarit commun, les pages de connexion, d'activation et de mot de passe, le fichier unique d'accès réseau, le contrôle d'accessibilité automatique du harnais.
- **Limite de la CSP en balise** : elle ne peut pas porter l'interdiction d'être affiché dans un cadre. Cette interdiction et les autres en-têtes de sécurité doivent être posés **par le serveur** ; `kit-actix` le fait, le serveur de Carnet ne le fait pas (seuls ses gabarits de serveur frontal en posent). À reprendre du kit.
- **Reste à construire** : la navigation de téléphone à 360 px (le gabarit de Carnet est fait pour un poste de travail), les pages du PRD, le service worker (ADR-009), la compression des réponses (la fonctionnalité est compilée dans Carnet, pas branchée).
- **Reste à mesurer au Sprint 0** : le poids du premier affichage face au budget proposé.
- **Non repris** : thèmes, gabarit du site public, constructeur de pages.

## Alternatives écartées

- **Une application d'une seule page** (routage dans le navigateur) : premier chargement plus lourd sur réseau lent ; contraire à « îlots d'abord ».
- **Rendu côté serveur par Node** : un second programme à héberger ; contraire à la loi des kits.
- **Rendu des pages par le programme Rust** (gabarits côté serveur) : mélange l'écran et le service, et empêche la mise en cache simple des pages hors réseau.
- **Garder Next.js pour les écrans** : écartée par ADR-002.
- **Le montage du kit tel quel** (une page à la main) : ne passe pas à quinze écrans sans réinventer un générateur de pages. Reste le repli.

## Conséquences

- Le squelette de pages est un travail du socle, absent du kit.
- La chaîne de construction a une étape Node (Astro, Vite) dans un conteneur ; rien de Node en production. Ces dépendances npm entrent dans le plan de gestion des vulnérabilités.
- Écart entre la documentation du kit et son contenu, à signaler à Gilles Maury ; ce que le projet construit peut être reversé.
- *(Périmé depuis l'ADR-016 ; noms mis à jour après le rapport de validation, correction A2.)* ~~Aucun format de somme n'est prévu dans les écrans tant que les points M1 et M2 (anciennement C1 et C2) ne sont pas confirmés (ADR-013).~~ Les écrans affichent un montant d'après le nombre de décimales et le sigle reçus du service (amendement ADR-016, en tête).
