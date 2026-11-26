# Gantt en passes d'agent — Devis-Factures

*Rôle pilotage, 2026-11-19, v0.1. Entrées : `wbs-dependances.md` (tours par tranche, 206
dépendances). L'axe est la **passe**, le tour de boucle supervisé ; **aucune date** n'est posée.*

## Comment le Gantt est calculé

- **Deux voies au plus** (plafond fixé par Gilles Maury, sous le `ratio_supervision` de l'abaque).
  Une voie tient une tranche à la fois ; un sous-agent par tranche, du rôle de la tranche.
- **Vagues strictes** : une vague ne commence qu'après la barrière de la précédente. Chaque barrière
  coûte **une passe** `[caler]`, pendant laquelle les deux voies de fabrication sont fermées
  (`gate-runner` lance `bash harness/ci.sh` sur la tête de `foyer/fabrication`).
- **Priorité** : à chaque passe, la tranche prête dont le chemin restant est le plus long.
- **Deux bornes**, parce que la règle « un seul gate lourd à la fois » dépend d'une durée que rien ne
  mesure encore, la part d'une passe passée à compiler :
  - **optimiste** : le verrou ne tient que le temps du gate ; la voie qui écrit n'attend jamais
    (vrai si écrire une couche prend au moins aussi longtemps que la compiler et la tester) ;
  - **verrou plein** : une tranche lourde (serveur, parcours `e2e`) tient le verrou **de bout en
    bout** ; l'autre voie n'avance que sur du léger (tranche écran, scripts de plancher, lexique
    FIS1, empreinte du cœur : S0.2, S0.17, S0.18, 6.14, B0.0).
  Le calage de B0a dit où l'on est entre les deux ; la réévaluation suit.
- **En série** (une seule voie) : 518 tours + 16 barrières + L, soit ≈ 540 passes. C'est la
  référence du gain.

**Chemin critique** (dépendances seules, sans barrière ni plafond) : **220 tours** (221 avec B0.0) :

S0.1 → S0.4 → S0.5 → S0.6 → S0.8 → S0.9 → S0.10 → S0.13 → S0.14 → 1.1 → 1.2 → 3.1 → 3.2 → 4.1 → 4.2 →
7.1 → 2.2 → 4.4 → 4.5 → 4.6 → 4.11 → 4.7 → 3.7 → 6.2 → 6.1 → 6.3 → 6.6 → 6.7 → 6.5 → 6.4 → 5.7 → 1.6 →
1.7 → 8.2.

Ce chemin passe par le socle d'identité (S0.5 à S0.10, tout porté de Carnet) : c'est là qu'un
retard coûte le plus, et c'est la vague B0b qui le porte. Sans les barrières de vague, deux voies
optimistes tiendraient 261 passes (parallélisme 1,98) ; les barrières en coûtent 76 (16 passes de
gate, une soixantaine de passes où une voie attend la fin de la vague). C'est le prix de Scrum, et
il est accepté parce que chaque vague finit sur une tête verte et livre quelque chose que le PO peut
voir.

## Les vagues

Rôles : **EC** `extracteur-couche`, **FI** `frontend-ilots`, **HA** `harnais` (geste 2 du bootstrap,
gates et plancher), **pilote** (agent principal). La barrière de chaque vague est tenue par
`gate-runner`. Les voies sont celles du plan optimiste ; en verrou plein, l'ordre est le même, les
tranches lourdes se suivent sans se chevaucher.

| Vague | Tours | Passes, optimiste | Passes, verrou plein | Parallélisme (opt. · plein) | Voie 1 | Voie 2 |
|---|---|---|---|---|---|---|
| B0a | 13 | 0–11 (11) | 0–11 (11) | 1.18 · 1.18 | B0.0 serveur·pilote → S0.1 serveur·HA → S0.4 serveur·HA → S0.3 serveur·EC | S0.2 serveur·HA |
| B0b | 71 | 11–48 (37) | 11–72 (61) | 1.92 · 1.16 | S0.5 serveur·EC → S0.6 serveur·EC → S0.8 serveur·EC → S0.9 serveur·EC → S0.10 serveur·EC → S0.13 serveur·FI → S0.14 serveur·HA | S0.11 serveur·EC → S0.15 serveur·EC → S0.7 serveur·EC → S0.16 serveur·EC → S0.18 serveur·HA → S0.17 serveur·HA → S0.12 serveur·EC → S0.6 écran·FI → S0.7 écran·FI |
| V1 | 26 | 48–66 (18) | 72–93 (21) | 1.44 · 1.24 | 1.1 serveur·EC → 1.2 serveur·EC → 2.1 serveur·EC → 2.1 écran·FI → 1.3 écran·FI | 1.1 écran·FI → 1.2 écran·FI → 1.3 serveur·EC |
| V2 | 26 | 66–83 (17) | 93–114 (21) | 1.53 · 1.24 | 3.1 serveur·EC → 3.2 serveur·EC → 3.2 écran·FI → 1.4 serveur·EC → 1.4 écran·FI | 3.1 écran·FI → 3.3 serveur·EC → 3.3 écran·FI |
| V3 | 48 | 83–114 (31) | 114–145 (31) | 1.55 · 1.55 | 4.1 serveur·EC → 4.2 serveur·EC → 7.1 serveur·EC → 2.2 serveur·EC → 2.2 écran·FI → S1 écran·FI → 3.6 écran·FI | 4.1 écran·FI → 4.2 écran·FI → 7.1 écran·FI → 3.5 serveur·EC → 3.5 écran·FI |
| V4 | 42 | 114–140 (26) | 145–176 (31) | 1.62 · 1.35 | 4.4 serveur·EC → 4.5 serveur·EC → 4.6 serveur·EC → 4.11 serveur·EC → 2.4 écran·FI → 3.4 écran·FI → 4.11 écran·FI | 2.4 serveur·EC → 3.4 serveur·EC → 4.4 écran·FI → 4.5 écran·FI → 4.6 écran·FI |
| V5 | 29 | 140–162 (22) | 176–197 (21) | 1.32 · 1.38 | S6 écran·FI → 4.3 écran·FI → 4.13 serveur·EC → 4.13 écran·FI | S2 écran·FI → 4.10 écran·FI |
| V6 | 41 | 162–191 (29) | 197–233 (36) | 1.41 · 1.14 | S0.19 serveur·EC → S0.20 serveur·EC → 4.7 serveur·EC → 4.8 serveur·EC → 4.8 écran·FI → 4.9 écran·FI | 2.3 serveur·EC → 2.3 écran·FI → 4.7 écran·FI → 4.9 serveur·EC |
| V7 | 41 | 191–213 (22) | 233–263 (30) | 1.86 · 1.37 | 3.7 serveur·EC → 3.7 écran·FI → 7.2 écran·FI → 7.4 écran·FI → 5.6 serveur·EC → 5.6 écran·FI | 7.2 serveur·EC → 7.4 serveur·EC → 5.5 serveur·EC → 5.5 écran·FI → 4.12 serveur·EC → 4.12 écran·FI |
| V8 | 30 | 213–239 (26) | 263–288 (25) | 1.15 · 1.20 | S4 serveur·EC → 5.1 serveur·EC → 5.1 écran·FI → 5.3 écran·FI → 5.4 serveur·EC → 5.4 écran·FI | S4 écran·FI → 5.2 écran·FI |
| V9 | 34 | 239–259 (20) | 288–311 (23) | 1.70 · 1.48 | 6.2 serveur·EC → 6.1 serveur·EC → 6.3 serveur·EC → 6.1 écran·FI → 6.3 écran·FI | 6.10 serveur·EC → 6.14 serveur·HA → 6.2 écran·FI → 6.10 écran·FI |
| V10 | 31 | 259–277 (18) | 311–335 (24) | 1.72 · 1.29 | 6.6 serveur·EC → 6.7 serveur·EC → 6.7 écran·FI → 7.3 serveur·EC → 7.3 écran·FI | 6.11 serveur·EC → 6.11 écran·FI → 6.6 écran·FI → 6.13 serveur·EC → 6.13 écran·FI |
| V11 | 35 | 277–299 (22) | 335–362 (27) | 1.59 · 1.30 | 6.5 serveur·EC → 6.4 serveur·EC → 5.7 serveur·EC → 5.7 écran·FI → 6.12 écran·FI | 6.5 écran·FI → 6.8 serveur·EC → 6.4 écran·FI → 6.12 serveur·EC → 6.8 écran·FI |
| V12 | 30 | 299–318 (19) | 362–387 (25) | 1.58 · 1.20 | 1.5 serveur·EC → 1.6 serveur·EC → 1.5 écran·FI → 7.5 écran·FI | 7.5 serveur·EC → 1.7 serveur·EC → 1.6 écran·FI |
| V13 | 13 | 318–328 (10) | 387–401 (14) | 1.30 · 0.93 | S0.21 serveur·EC → 8.1 serveur·EC | 8.2 serveur·EC |
| V14 | 8 | 328–337 (9) | 401–410 (9) | 0.89 · 0.89 | 6.9 serveur·EC → 6.9 écran·FI | — |
| L | ≈ 6 `[caler]` | 337–343 | 410–416 | 1 | `deployeur-heberge` : sonde (A1), preuve minimale (A2), déploiement (A5) | `gate-runner` : répétition locale du déploiement deux fois, smoke public (un passage) |

**Totaux : ≈ 343 passes (optimiste) à ≈ 416 (verrou plein)**, contre ≈ 540 en série. Parallélisme
moyen, barrières comprises : 1,54 à 1,26.

En V5 et V8, l'optimiste dépasse d'une passe le verrou plein : le second calcul sépare le parcours
de référence en tranche à part, pas le premier, et l'ordonnancement glouton n'est pas optimal.
L'écart est dans le bruit du prior.

**Ce que montre le Gantt.**

- Le parallélisme ne dépasse **jamais 2** et reste sous 1,5 dans la moitié des vagues : V6
  (l'émission, S0.19 puis S0.20 puis 4.7, en file), V8 (le rendu, 5.1 avant tout le reste), V13 et
  V14 (trois stories serveur, une story) n'ont presque rien à mettre en face. Aucun flux ne
  justifierait une seconde équipe.
- Les **points de concours** sont des fichiers, pas des équipes : le contrat généré, les numéros de
  migration, les verrous de dépendances, les goldens, le catalogue de textes, le fichier d'avis de
  Carnet. Ils se sérialisent à la fusion (règles plus bas).
- La vague la plus lourde est **B0b** (71 tours, 37 à 61 passes) : le portage du socle de Carnet.
  C'est aussi celle où le verrou coûte le plus (24 passes d'écart), parce que presque tout y compile.

## Vague B0 en détail

**B0a — le kit vert à froid.**

1. **B0.0** (pilote, après PA-1) : étiquette git locale `prototype-nextjs` sur l'état actuel ;
   `git mv` du prototype (`app/`, `lib/`, `public/`, fichiers Next.js et npm de la racine) vers
   `prototype/`, avec une note en tête (« référence d'écrans, non maintenu, ne fait pas foi ») ;
   `MVP.md` et `README.md` restent à la racine (ADR-004, points 1, 2 et 6). Un commit, validé par un
   humain.
2. **S0.1** (harnais) : `kit-actix` instancié à la racine, noms d'exemple retirés, préfixe du projet
   sur les variables ; `AGENTS.md` du projet dérivé de celui du kit, avec **une commande par gate,
   dans le conteneur, et son code de sortie** (`verify`, `contrat`, `unit`+`bdd`, `integration`,
   `e2e`, `visuel`, `doc-vivante`, `deploiement`, `ci.sh`), les règles de bridage et de verrou du
   poste (README, « Règles d'exécution »), l'ordre des couches et l'exclusion de `prototype/`.
   Barrière : `bash harness/ci.sh` vert sur un clone neuf, deux fois de suite.
3. **S0.2** (harnais, léger) et **S0.4** (harnais) en parallèle, puis **S0.3** (extracteur-couche).
4. **Calage** : tours, durée et tokens réels de S0.1 à S0.4 au registre. Proposition : reprendre en
   S0.1 l'outil de télémétrie de Carnet (`harness/telemetrie.sh`, une ligne par début et fin de
   passe), comme pièce de Carnet (un commit, fichier d'avis), pour que le calage soit mesuré et non
   reconstitué.

**B0b — le portage du socle de Carnet** (ADR-015 : le kit d'abord, puis **une pièce par commit**, qui
nomme le fichier et le commit de Carnet d'origine, avec ses tests ; jamais Carnet entier vidé
ensuite ; migrations écrites neuves ; Carnet lu, jamais modifié). Deux fils indépendants :

- **identité et échanges** : S0.5 (erreurs, santé, fichier d'avis) → S0.6 (contrat généré) → S0.8
  (sessions, mots de passe) → S0.9 (propriétaire, PRO1, mode sans rôle) → S0.10 (file des
  courriels) → S0.13 (banc des parcours, Chromium en conteneur) → S0.14 ;
- **métier et profils** : S0.11 (briques et montants, écrits neufs) → S0.15 (profils Niger et
  France) → S0.16 (suite commune) → S0.18 (FIS1) et S0.17 (HOM1) ; S0.7 (pages) et S0.12 (versions,
  créations rejouables) dès que leurs dépendances sont fermées.

Démonstration au PO après S0.13 (revue, pas un arrêt). Barrière : S0.14, part locale.

## Vague L en détail

Rôle `deployeur-heberge`, **séquence A** (premier déploiement, aucune instance à reprendre) :

- A1 **sonder** de nouveau l'hébergeur (documentation et essai jetable, réponses datées), dont la
  **capacité du compte** (une
  saturation ouvrirait l'arbitrage « choix de tier ») ;
- A2 preuve minimale (binaire du même framework, joint depuis Internet, gardé comme premier retour
  arrière) ; A3 est déjà un gate du projet (`integration` sans rôle, S0.9) ;
- A4 un ADR par écart, **arrêt** (PA-6) ;
- A5 répétition locale deux fois (gate `deploiement`), puis le script du kit
  (`foyer/kit-actix/deploiement/alwaysdata/deployer.sh`), qui crée base, utilisateur et site par
  l'API ; migrations jouées une fois, sur la base vide (pas d'arrêt : rien n'est en service) ;
  inactivité du site à 0 (la file des courriels vit dans le programme, K10) et sonde de santé
  planifiée ; un passage du smoke public ;
- A6 à A8 **sans objet** : pas de reprise, pas de bascule de domaine ;
- A9 version en service et son commit au registre ; la porte `exploitation` s'ouvre.

## Règles d'intégration (points de concours)

- **Une branche locale par story ouverte** (`story/<n°>`), dans un arbre de travail à part sous
  `/home/user` ; la tranche écran reprend la branche de sa tranche serveur. Au plus deux branches
  ouvertes, une par voie.
- **Branche d'intégration** `foyer/fabrication`, locale, partie de `foyer/conception` à la fin de la
  phase A bis. Le pilote fusionne une story à la fois, après ses gates verts sur sa branche, puis
  rejoue les gates sur la tête d'intégration.
- **Fichiers partagés, sérialisés à la fusion** : le contrat généré (spécification et client) se
  **régénère** après la fusion, jamais fusionné à la main (`gate-runner`) ; les numéros de migration
  s'attribuent à la fusion ; `Cargo.lock` et le verrou npm se régénèrent ; un golden existant ne se
  remplace qu'après relecture humaine ; catalogue de textes et fichier d'avis se fusionnent ligne à
  ligne.
- **Un commit par étape conclusive**, `nouveau(<story>): <étape>`.
- **Rien n'est poussé.** La forge (minutes payantes) ne voit rien tant que Gilles Maury n'a pas dit
  oui.

## Réévaluation

À chaque barrière, le pilote compare les tours réels de la vague au prior. Au-delà d'un tiers
d'écart, les vagues suivantes sont recalculées avant de repartir, et le registre le dit. Le graphe
aussi se corrige : une dépendance démentie par une passe réelle est retirée ou ajoutée, avec sa
raison.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
