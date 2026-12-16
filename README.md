# Devis-Factures

Devis et factures pour indépendants, artisans et petites entreprises, pensé d'abord pour le Niger et
d'abord pour le téléphone.

> **Statut** : démonstration sur données fictives. Pas encore ouverte à de vrais utilisateurs : les
> règles fiscales sont sourcées mais pas encore validées par un comptable, et l'ouverture des
> inscriptions reste à arbitrer.

Ce dépôt est aussi un **exemple complet de fabrication avec [Foyer](https://github.com/gilmry/foyer)**,
un cadre où un agent IA construit le logiciel et où un humain garde chaque décision. La seconde moitié
de ce README raconte ce que cette fabrication a appris.

> **Une expérience, menée volontairement en mode un peu « YOLO ».** Le mandat donné à l'agent était
> de dérouler le parcours jusqu'au bout, sans attendre : il a tranché lui-même ce qui relève des
> standards et du réglementaire (sur recherche, source citée), l'humain n'intervenant qu'aux points
> d'arrêt. Le code n'a donc pas été relu ligne à ligne pendant sa fabrication. **C'est le but** :
> l'expérience consiste maintenant à **décortiquer ce code pour objectiver** ce qu'un tel mode produit,
> à partir de ce que les gates prouvent, de ce qu'ils ne prouvent pas, et de ce qu'une lecture humaine
> y trouve. Lisez-le dans cet esprit : comme une pièce à examiner, pas comme une référence.

## Ce que fait le service

- clients, devis, acceptation d'un devis par lien, factures, factures d'acompte, avoirs, paiements ;
- émission en PDF, numérotation sans trou, documents émis conservés en **ajout seul** (la base refuse
  de les modifier) ;
- règles propres à chaque pays rangées dans des **profils** (`profils/`), jamais dans le code ;
- export d'une période pour son comptable, copie complète de ses données, fermeture du compte ;
- pages qui tiennent sur un écran de 360 px, et brouillons préparés sans réseau.

## Architecture

Rust (Actix, sqlx, PostgreSQL) en hexagone, les dépendances allant vers l'intérieur :

```
domaine (pur) → application (cas d'usage, ports) → adaptateurs (sqlx) → http (Actix) → frontend (Astro)
```

À côté, un **cœur de facturation homologable** (`coeur`, `coeur-adaptateurs`) : calcul, émission,
numérotation, sans aucune dépendance, avec sa propre version et son empreinte, pour pouvoir être
présenté seul à une homologation. Le front est fait de pages statiques construites par Astro, sur un
client typé généré depuis le contrat OpenAPI (`openapi/api.json`), lui-même produit par le code.

Où lire la suite : la conception dans `docs/conception/`, les 20 décisions dans `docs/adr/`, le contrat
de travail (gates, configuration, règles) dans `AGENTS.md`, l'état du projet dans `PROJET.md`.

---

## Fabriqué avec Foyer

Foyer sépare trois choses : un **pilote** (l'agent, ici Claude Code, qui enchaîne les rôles), des
**gates** (des commandes dont le code de sortie dit vert ou rouge) et un **kit** (un squelette
d'application exécutable, ici `kit-actix` en Rust). La règle de fond tient en une question,
*« pourrai-je en répondre, et devant qui ? »* : l'agent produit et montre son raisonnement, l'humain
tranche.

### Le déroulé

| Quand | Phase | Ce qui s'est passé |
|---|---|---|
| 18 nov. 2026 | Conception | Cinq personas, chacun un agent distinct, enchaînés : Analyste (brief), Product Manager (PRD), Architecte (architecture et ADR), Scrum Master (backlog), Validateur. Le PRD passe de 36 à 54 exigences fonctionnelles, le backlog de 36 à 84 stories, au fil des allers-retours. |
| 19 nov. | Validation | Contre-validation indépendante : **PASS, fidélité 100/100**, après la levée de 5 points bloquants et de 26 non bloquants sur 27. |
| 19 nov. | Plan | WBS, 206 dépendances, Gantt en vagues de deux voies au plus, barreau Scrum. |
| 19 – 24 nov. | Fabrication | Socle (Sprint 0), puis 14 sprints : **84 stories sur 84**, chacune de la couche domaine jusqu'à l'écran et à son film. |
| 24 nov. | Livraison | Répétition locale du déploiement, puis mise en ligne de la démonstration ; test public vert. |

Six jours entre la création du registre et la démonstration en ligne. Le produit a été construit sur
`kit-actix`, avec pour gabarit **Carnet**, un autre projet fabriqué avec Foyer : 21 pièces en ont
été reprises, chacune tracée dans `AVIS-TIERS.md` avec le commit d'origine.

### En chiffres

| | |
|---|---|
| Stories livrées | 84, chacune avec ses quatre classes de tests (`@happy`, `@negative`, `@edge`, `@security`) |
| Décisions d'architecture | 20 ADR |
| Migrations de schéma | 41, toutes réversibles |
| Gates bloquants | 9, plus 2 de mesure (films, montée en charge) |
| Images de référence (régression visuelle) | 93 |
| Films des parcours (« doc vivante ») | 34, à 360 px, une action par seconde |
| Code Rust | ≈ 63 000 lignes, tests compris |
| Montée en charge | **400 utilisateurs simultanés tenus** sur le gabarit d'un serveur à 5 € par mois (1 processeur, 1 Go), 0 % d'erreur ; rupture à 480, par le rendu PDF |

### Ce que la méthode a apporté

**1. Un critère avant le code, et un code de sortie pour trancher.** Une story n'est pas finie quand
l'agent le dit, mais quand `bash harness/ci.sh` sort en 0. Les gates encodent les décisions de
conception pour qu'elles ne s'érodent pas : `verify` refuse une dépendance qui viole l'hexagone (D1)
ou une infrastructure dans le domaine (H1) ; `contrat` refuse un document OpenAPI qui diverge du code ;
un générateur fabrique, pour **chaque** route à identifiant, le scénario où un compte tente de lire
les données d'un autre, et le gate échoue s'il ne sait pas nourrir une route nouvelle.

**2. Le réglementaire en profils, gardé par un contrôle.** La consigne humaine était : un socle commun,
des ajustements par pays qui coulissent. Le gate FIS1 la rend vérifiable : aucune monnaie, aucun taux,
aucun nom de pays, aucun délai légal dans le code, les migrations, le contrat ou les écrans. Tout vit
dans `profils/ne.toml`, chaque valeur sourcée (`docs/conception/06-referentiel-reglementaire.md`) ou
marquée « non vérifiée », jamais devinée. Ajouter un pays, c'est écrire un profil.

**3. Les écarts s'écrivent, la conception ne se réécrit pas en douce.** Pendant la fabrication, les
documents de conception sont gelés. Chaque écart (une story qui ne tient pas, un choix imprévu, un
défaut trouvé entre deux voies) va dans `docs/pilotage/ecarts-*.md`, numéroté, avec sa décision. Il y
en a plusieurs centaines : c'est le vrai journal de ce que le plan n'avait pas prévu.

**4. L'irréversible reste humain.** Le code sait effacer les documents arrivés à échéance, prévenir
les comptes touchés par une fuite, extraire les documents d'un compte fermé, mais aucun script ni
aucun agent ne les déclenche sur de vraies données. Ces gestes sont des **points d'arrêt** que l'humain
arbitre, et `AGENTS.md` le dit à chaque endroit concerné. De même, rien n'est poussé sans un oui
explicite.

**5. Mesurer plutôt que supposer.** La capacité n'a pas été estimée, elle a été mesurée : un banc de
charge local, au gabarit exact du serveur visé, avec un critère écrit d'avance. Le premier passage a
trouvé deux défauts réels (la vérification du mot de passe bloquait les autres requêtes ; quelques
connexions se fermaient trop tôt), corrigés avant la livraison.

### Ce qui n'a pas marché, ou pas encore

- **L'estimation était fausse.** Le plan prévoyait ≈ 343 à 416 passes d'agent, soit 42 à 51 jours de
  supervision ; la fabrication a tenu en six jours. Le prior n'avait aucune mesure antérieure derrière
  lui, et le coût en tokens n'a pas été mesuré : on ne peut pas encore dire combien a coûté ce projet.
- **Le pilote a franchi un point d'arrêt.** La démonstration a été mise en ligne alors que la question
  « qui peut s'inscrire » n'était pas tranchée. Conséquence bornée (aucune inscription possible,
  aucune donnée personnelle gardée), mais l'écart est écrit tel quel dans `PROJET.md`.
- **Prouvé en local, pas chez l'hébergeur.** Les parcours connectés et le rendu PDF sont joués dans
  Chromium par le banc des parcours, mais pas encore sur l'instance en ligne.
- **Le réglementaire attend un comptable** et des réponses de l'administration (homologation du
  logiciel, conservation des données). C'est la condition de l'ouverture à de vraies données.
- **La suite complète est lente à froid** : environ 1 h 30 sur un portable, quelques minutes ensuite.

### La suite : décortiquer

Six jours de fabrication rapide laissent une question ouverte, que les gates verts ne suffisent pas
à fermer : **que vaut ce code ?** L'étape suivante de l'expérience est de le démonter pour objectiver
la réponse : relire les couches, confronter chaque garantie annoncée au code qui la porte, chercher
ce que les tests ne couvrent pas, et mesurer l'écart entre « les gates sont verts » et « c'est
correct ». Les constats viendront s'ajouter ici.

---

## Démarrer

Seuls Docker, bash, git, curl et python3 sont nécessaires sur le poste ; tout le reste tourne en
conteneurs :

```bash
git clone https://github.com/gilmry/devis-factures-public.git
cd devis-factures-public
bash harness/gate-lourd.sh bash harness/ci.sh   # tous les gates, dans l'ordre ; s'arrête au premier rouge
```

La configuration du serveur passe par l'environnement (préfixe `DF_`) ; `.env.example` en donne la
liste, sans valeur réelle, et `AGENTS.md` le rôle de chaque variable.

## Licence

MIT (`LICENSE`). Les pièces reprises du kit Foyer et de Carnet sont listées dans `AVIS-TIERS.md`.
Signaler une faille : `SECURITY.md`.


> **Projet gelé le 2026-12-16.** Les GitHub Actions, Dependabot et ses alertes de sécurité sont désactivés pendant le jalon zéro ; rien n'est supprimé ni archivé. Reprise : sur décision du mainteneur en gate review, en rallumant Actions et Dependabot avant toute reprise du développement.