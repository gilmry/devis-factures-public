# Coût comparé à la target, et proposition de barreau — Devis-Factures

*Rôle pilotage, 2026-11-19, v0.1. Abaque : `foyer/skills/abaque-cout-capacite.md`, § 1 :
`coût ≈ stories × tours/story × coût_tour + (stories × jours/story ÷ ratio_supervision) × coût_pair_jour`.
Tout chiffre marqué `[caler]` est un prior, à remplacer par du mesuré dès B0a.*

## Ce qui est connu

| Grandeur | Valeur | Source |
|---|---|---|
| Stories | 84 (+ B0.0) | backlog v0.6.2 |
| Tours | 517 (+ 1 pour B0.0), 620 avec la réserve de 20 % | backlog, « Estimation chiffrée » |
| Jours de supervision | 63,5 ; 76,2 avec la réserve | idem, prior `[caler]` (S 0,5 j, M 0,75 j, L 1 j) |
| Passes (Gantt) | ≈ 343 (optimiste) à ≈ 416 (verrou plein), ≈ 540 en série | `gantt-vagues.md` |
| Parallélisme observé dans le Gantt | 1,54 à 1,26, barrières comprises | idem ; c'est lui, pas le plafond de 2, qui divise les jours |

## Durée de supervision (wall-clock du superviseur)

Un jour de supervision du backlog vaut 63,5 / 517 ≈ **0,12 jour par tour** `[caler]` ; une passe du
Gantt dure ce que dure le tour le plus long des deux voies.

| Scénario | Passes | Jours de supervision, sans réserve | Avec la réserve de 20 % |
|---|---|---|---|
| En série, une seule voie | ≈ 540 | ≈ 66 | ≈ 80 |
| Deux voies, verrou plein | ≈ 416 | **≈ 51** | **≈ 61** |
| Deux voies, optimiste | ≈ 343 | **≈ 42** | **≈ 50** |

Ces jours sont du **temps du superviseur qui relit et valide**, pas une durée de calendrier : le
pilotage ne date rien.

**Le seul prior mesuré sur la même pile** est la télémétrie de Carnet
(`../rmm/harness/telemetrie/passes.csv` depuis la racine du projet, lue sans rien modifier) : 103 passes notées avec leur
nombre de tours, **451 tours en 1 851 minutes notées, ≈ 4 minutes par tour**, entre le 5 et le
10 novembre 2026. Prior **faible** : un quart des passes sont notées en moins d'une minute, donc
journalisées après coup. Ce qu'il suggère, sans le prouver : le temps de l'agent est petit devant
le temps de relecture que le backlog prévoit. Le poste dominant reste le superviseur, comme le dit
l'abaque, et c'est lui que le calage de B0a doit mesurer.

## Tokens et coût en euros

**Non chiffrés.** Ni le coût d'un tour, ni les tokens par tour, ni le prix du modèle ne sont mesurés
ou inscrits au registre, et la télémétrie de Carnet ne compte pas les tokens. Le pilotage n'invente
pas ces constantes. Ce qui se fait : le pilote **note les tokens de chaque passe**, d'après l'usage
que rapporte le runtime, dans la colonne « Tokens » du tableau du backlog au registre, à partir de
B0a ; le coût modèle se calcule alors sur S0.1 à S0.4 et s'extrapole aux 518 tours. L'abaque le
tient pour négligeable devant le coût du superviseur.

## Comparaison à la target de challenge

**Impossible : la target n'est pas fixée.** Le brief (§ 18) la laisse ouverte, question **Q13**
(enveloppe et temps de présence), toujours sans réponse au registre. Le pilotage ne la remplace pas
par un chiffre de son choix.

Ce qui en tient lieu jusqu'à la réponse, à titre de **référence de travail**, pas de target :

- le Gantt lui-même (≈ 343 à ≈ 416 passes, ≈ 42 à 51 jours de supervision) ;
- le **seuil de recalage** du backlog : plus d'un tiers d'écart entre les tours réels de S0.1 à S0.4
  et le prior recalcule tout le plan avant B0b ;
- la **réserve de 20 %**, consommée seulement sur décision de Gilles Maury.

**Pour Gilles Maury** (Q13, ne retient pas la fabrication) : une target en jours de supervision, ou
en passes, et le temps de présence qu'il donne par semaine, permettraient de dire si le plan tient.

**Le pair.** L'abaque recommande un binôme de supervision. Ici un seul superviseur tient les deux
voies : c'est un **risque écrit** (*bus factor* 1, savoir non transmis), pas une économie. Le
transmettre passe par la doc vivante, le registre et les ADR, que le plan tient à jour à chaque
vague.

**Coût récurrent** (hors fabrication, pour mémoire) : la démonstration vit sur une offre
d'hébergement mutualisée. Sa capacité se resonde en vague L ; une
saturation ouvrirait l'arbitrage « choix de tier » (`foyer/pilote/arbitrage.md`).

---

## Proposition d'ADR — barreau de delivery : Scrum

> **À tracer par l'Architecte** dans `docs/adr/` (numéro : le prochain libre au moment du tracé ;
> le pilotage ne crée pas la fiche, les ADR sont en retouche par d'autres rôles). **À valider par
> Gilles Maury.** En attendant : **appliqué comme défaut annoncé, révisable**, sous l'objectif du
> 2026-11-18.

- **Statut** : proposé, par le rôle pilotage, le 2026-11-19.
- **Contexte.** Le backlog compte 84 stories en 9 lots et 15 sprints. Gilles Maury fixe un plafond
  de **deux sous-agents en même temps** et un poste partagé où **un seul gate lourd** tourne à la
  fois. Il y a un seul superviseur, un seul dépôt, une seule branche d'intégration, et aucune autre
  équipe annoncée (le porteur du projet, propriétaire du dépôt, ne fabrique pas ; son accord ne conditionne que
  la poussée).
- **Ce que montre le Gantt** (`gantt-vagues.md`) :
  - parallélisme utile **1,26 à 1,54** en moyenne, barrières comprises, jamais plus de 2 ; sous 1,5 dans la moitié des
    vagues ;
  - les points de concours sont des **fichiers** (contrat généré, numéros de migration, verrous de
    dépendances, goldens), résolus par une fusion sérialisée, pas des dépendances entre équipes ;
  - un seul flux, du socle à la facture d'acompte, avec un chemin critique de 220 tours qui
    traverse tous les lots.
- **Décision proposée : Scrum**, une seule équipe : Gilles Maury (PO et superviseur), le pilote
  (Scrum Master de la boucle-sprint et lead developer, sans jamais trancher ni pousser), au plus
  deux sous-agents. Une vague = un sprint ; planning à l'ouverture (stories prêtes), revue sur la
  vitrine à la barrière, rétrospective = recalage du Gantt sur les tours réels. Les personas
  `scrum-master` et `lead-developer` s'activent ; `nexus-integration-team` et `rte` restent
  inactives.
- **Alternatives écartées.**
  - **Nexus** : il se justifie de 3 à 9 équipes sur un même produit
    (`foyer/personas/nexus-integration-team.md`). Ici une équipe et deux voies : une équipe
    d'intégration n'aurait aucun flux à intégrer, et coûterait une cérémonie de plus par vague.
  - **SAFe** : un train de plusieurs équipes et un incrément de programme. Hors d'échelle.
  - **Sans cadre** (fil de stories sans sprint) : 261 passes au lieu de 337 dans le plan optimiste,
    mais plus de tête verte ni de revue à intervalle régulier ; le PO perdrait ses points de
    contrôle sur un exemple qui doit être montré de bout en bout.
- **Conséquences.** Le coût des barrières (≈ 76 passes) est accepté. Le plafond de deux voies tient
  le *répondre-de* d'un seul superviseur.
- **Ce qui rouvrirait la question** (rescaling, nouvelle ADR) : un **second superviseur** en pair
  qui permettrait trois voies ou plus ; une **seconde équipe** sur le même produit (par exemple
  le porteur du projet qui fabrique) ; un **second produit** qui partagerait le socle. Le Gantt réévalué à
  chaque barrière dit si l'un de ces cas arrive.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
