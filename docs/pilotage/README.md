# Pilotage — plan exécutable de Devis-Factures

*Livrable du rôle pilotage (phase A bis du parcours `nouveau`, `foyer/pilote/roles/pilotage.md`, persona
`foyer/personas/chef-de-projet.md`), écrit le 2026-11-19. Version 0.1.*

**Statut : proposé, non signé.** L'objectif fixé par Gilles Maury le 2026-11-18 (« une fois le
validateur à 100 %, tu réalises le backlog jusqu'à la mise en production ») couvre la décision de
fabriquer. Ce plan et son barreau (Scrum) sont donc **appliqués comme défauts annoncés, révisables** :
le pilote ne les attend pas pour démarrer la vague B0a, et Gilles Maury peut les renverser d'une
phrase. La signature reste due (case en bas de page).

**Entrées.** Backlog `docs/conception/03-epics-stories.md` **v0.6.2** (commit `89937dc`, mêmes tours,
tailles et sprints que la v0.6.1 : 84 stories, 9 lots, 15 sprints, 517 tours, 63,5 jours de
supervision, 76,2 avec la réserve de 20 %), architecture v0.8.1, validation v2.0 (PASS 100/100),
registre `PROJET.md`. Aucun de ces documents n'est modifié par le pilotage.

| Document | Contenu |
|---|---|
| [`wbs-dependances.md`](wbs-dependances.md) | WBS (lots → vagues → stories → tranches), les 206 dépendances déclarées et ce qui manque à leurs raisons |
| [`gantt-vagues.md`](gantt-vagues.md) | Gantt en passes d'agent, deux voies au plus, barrières, rôles par vague, règles d'intégration |
| [`cout-et-barreau.md`](cout-et-barreau.md) | Coût (tours, durée de supervision, tokens) comparé à la target, et proposition d'ADR du barreau |
| [`montee-en-charge.md`](montee-en-charge.md) | Banc de montée en charge en local (gabarit d'un serveur à 5 €), paliers mesurés, goulot, traduction en utilisateurs par jour |

## Le plan en une page

**Lexique.** Une **passe** est un tour de boucle supervisé : l'axe du Gantt, pas le calendrier. Une
**vague** est un sprint Scrum, au plus **deux sous-agents en même temps**. Une **barrière** est un
gate : rien de la vague suivante ne commence avant qu'il soit vert sur la tête de la branche
d'intégration.

| Vague | Contenu | Stories | Tours | Passes (optimiste · verrou plein) | Barrière de fin |
|---|---|---|---|---|---|
| **B0a** | Ranger le prototype (B0.0), poser `kit-actix` vert à froid avec l'`AGENTS.md` du projet (S0.1), plancher complet (S0.2), liaison chiffrée (S0.3), quatre crates (S0.4) | 4 + B0.0 | 13 | 11 · 11 | `bash harness/ci.sh` vert à froid sur un clone neuf, gate `deploiement` compris ; **calage** du prior sur S0.1 à S0.4 |
| **B0b** | Portage du socle de Carnet pièce par pièce (ADR-015) : erreurs, contrat, pages, identité, propriétaire, courriels, banc des parcours ; briques, profils, suite commune, cœur, FIS1 ; S0.14 | 14 | 71 | 37 · 61 | S0.14 (part locale) : tous les gates du socle verts, FIS1 et PRO1 compris |
| V1 | Mon compte et mon entreprise | 4 | 26 | 18 · 21 | `ci.sh` complet |
| V2 | Mes clients, et eux seuls — **fin du lot 1** | 4 | 26 | 17 · 21 | `ci.sh` + preuve de promotion du lot |
| V3 | Brouillons, clients retrouvés, pays et régime | 7 | 48 | 31 · 31 | `ci.sh` |
| V4 | Prix, taxe, totaux, prélèvements — **fin du lot 2** | 6 | 42 | 26 · 31 | `ci.sh` + preuve du lot |
| V5 | Sans réseau, prestations habituelles — **fin du lot 3** | 5 | 29 | 22 · 21 | `ci.sh` + preuve du lot |
| V6 | Émission, envoyer un devis, suivre sa réponse | 6 | 41 | 29 · 36 | `ci.sh` |
| V7 | Lien du client, accueil, suivi, refaire un devis, retirer un client | 6 | 41 | 22 · 30 | `ci.sh` |
| V8 | Document présentable et voies de remise — **fin du lot 4** (attend T13) | 5 | 30 | 26 · 25 | `ci.sh` + preuve du lot |
| V9 | Préparer et émettre une facture | 5 | 34 | 20 · 23 | `ci.sh` |
| V10 | Rendre la facture, encaisser, ce qui reste dû — **fin du lot 5** | 5 | 31 | 18 · 24 | `ci.sh` + preuve du lot |
| V11 | Avoirs, registre, lien d'une facture — **fin du lot 6** | 5 | 35 | 22 · 27 | `ci.sh` + preuve du lot |
| V12 | Copie, export comptable, fermeture, effacement (éteint) — **fin du lot 7** | 4 | 30 | 19 · 25 | `ci.sh` + preuve du lot |
| V13 | Part d'exploitation, violation, documents d'un compte fermé — **fin du lot 8** | 3 | 13 | 10 · 14 | `ci.sh` + preuve du lot |
| V14 | Facture d'acompte — **fin du lot 9** | 1 | 8 | 9 · 9 | `ci.sh` + promotion de `foyer/fabrication` |
| **L** | Premier déploiement (séquence A du déployeur) à `https://facture.carnet.movomodo.org`, données fictives | — | ≈ 6 `[caler]` | ≈ 6 | smoke public vert, version en service inscrite au registre |
| **Total** | | **84** + B0.0 | **518** + L | **≈ 343 · ≈ 416** | |

En V5 et V8, l'optimiste dépasse d'une passe le verrou plein : les deux calculs ne découpent pas la story de la même façon (le parcours de référence n'est une tranche à part que dans le second) et l'ordonnancement glouton n'est pas optimal. L'écart est dans le bruit du prior.

- **Chemin critique** (dépendances seules, sans barrière ni plafond) : **220 tours**, de S0.1 à 8.2 par
  le socle (S0.4 → S0.14), le compte, le devis chiffré (4.4 → 4.11 → 4.7), la facture (6.2 → 6.5 →
  5.7) et la fermeture du compte (1.6 → 1.7 → 8.2). Détail dans `gantt-vagues.md`.
- **Parallélisme utile** : 1,26 à 1,54 en moyenne, barrières comprises, sous le plafond de 2 que pose Gilles Maury. Le
  verrou « un seul gate lourd à la fois » coûte de 0 à 73 passes selon la part de la passe passée à
  compiler, ce que le calage de B0a mesure.
- **Durée de supervision** : **≈ 42 à 51 jours** sans réserve, **≈ 50 à 61** avec la réserve de 20 %
  (prior `[caler]`), contre ≈ 66 et ≈ 80 en série, barrières et L comprises (63,5 et 76,2 pour les seules stories). **Target de challenge non fixée** (Q13) : la
  comparaison est impossible, voir `cout-et-barreau.md`.
- **Barreau proposé : Scrum**, une seule équipe. Proposition d'ADR dans `cout-et-barreau.md`, à
  tracer par l'Architecte, à valider par Gilles Maury.

## Points d'arrêt

Le pilote s'arrête et pose la question **seulement** aux points ci-dessous (protocole
`foyer/pilote/arbitrage.md`). Partout ailleurs, il avance et l'écrit au registre.

| # | Quand | Ce qui est demandé à un humain | Preuve jointe | Ce qui attend |
|---|---|---|---|---|
| **PA-1** | Avant B0.0 | **T9/O8** : dire oui au rangement du prototype **en local** (étiquette git, `git mv` vers `prototype/`, note en tête), commit « validé par un humain » (ADR-004) | liste des fichiers déplacés, nom de l'étiquette, preuve que les gates ignorent `prototype/` | toute la fabrication ; la poussée attend en plus l'accord du porteur du projet |
| PA-2 | Fin de B0a | Seulement si le calage s'écarte du prior **de plus d'un tiers** et que le plan recalculé dépasse la réserve : la consommer ou réduire le périmètre (règle du backlog, « Calage ») | tours réels de S0.1 à S0.4, Gantt recalculé | B0b |
| **PA-3** | Au plus tard à l'ouverture de V6 | **T13** : quelle bibliothèque rend les fichiers (candidat du backlog : le générateur de Carnet, avis de sécurité acceptés par exception) | avis de sécurité, licence, ce que la story 5.1 en attend | 5.1 et ses suites (5.2 à 5.4, 6.11, 6.8, 5.7, 1.5, 7.5…) ; repli si la réponse manque : V9 et V10 passent avant V8 (aucune de leurs stories n'attend 5.1 sauf 6.11), arrêt si rien à la fin de V10 |
| **PA-4** | Fin de V14 | **Promotion** de la branche `foyer/fabrication` : promue, ou renvoyée avec quelle preuve manquante (gate `promotion`, rôle arbitre-de-promotion) | vitrine, gates verts sur la tête, quatre classes exécutées | vague L |
| **PA-5** | Avant L, à poser dès la fin de B0b | **Mise en ligne de la démonstration** : (a) **T3**, par qui partent les courriels (sans envoi, personne ne peut s'inscrire en ligne) ; (b) **qui peut créer un compte sur la démonstration**, puisque l'inscription est libre et que l'arbitrage « données réelles » reste fermé ; (c) T6 : un seul environnement en ligne, la démonstration, la recette étant la répétition locale (proposition) ; (d) NF-06 et NF-07 (surveillance, sauvegarde) n'ont pas de story alors que la cible est connue ; (e) jeton d'API de l'hébergeur rangé dans le `.env` local du projet et alias SSH du poste (geste humain, le pilote ne lit pas le `.env`) | registre, bloc « Cible de déploiement » ; architecture, T3 et K10 | vague L |
| PA-6 | Pendant L, étape A4 | Un **ADR par écart** de l'hébergeur qui change une décision prise (sonde rejouée, `foyer/pilote/roles/deployeur-heberge.md`) | sonde datée, ce que l'écart fait perdre | la suite de L |
| PA-7 | Après L | Toute **migration de schéma** dans un redéploiement (seul arrêt d'une livraison de routine) | différence des migrations entre la version en service et la tête, migration et son retour | ce redéploiement |

**Restent fermés** pendant tout le plan : le passage à des données réelles (comptable, C1 à C3, T5,
T7, T11, T12, O11), l'activation de l'effacement à l'échéance (1.7, éteint par défaut) et toute
poussée vers un dépôt distant. **Sans objet** : la bascule de domaine (le nom générique
`*.carnet.movomodo.org` résout déjà vers l'hébergeur, aucun DNS n'est à changer ; le rôle ne
touche jamais au DNS).

**Ne sont pas des arrêts** : la revue de chaque vague (vitrine produite, Gilles Maury la regarde
quand il veut, le pilote continue) ; la démonstration au PO après S0.13 (backlog, correction S7) ;
la part « forge » de S0.14, qui reste **non prouvée** tant que rien n'est poussé (la part locale
fait la barrière) ; le remplacement d'un golden visuel existant, qui demande une relecture humaine
regroupée à la revue de vague (la fusion de la story attend cette revue, pas la vague suivante).

## Répartition des rôles

| Chapeau | Qui | Depuis |
|---|---|---|
| PO, seul décideur ; superviseur qui relit et valide | Gilles Maury | 2026-11-18 |
| Pilote : tient les passes, fusionne, ne tranche jamais ; chapeaux **Scrum Master** (boucle-sprint : planning, revue, rétrospective = recalage du Gantt) et **lead developer** (relecture avant fusion ; la poussée reste à l'humain), activés par le barreau Scrum | agent principal Claude Code | 2026-11-19 |
| Deux voies de sous-agents au plus, une story ou une tranche chacune | sous-agents `foyer-<rôle>` | à partir de B0a |

| Vague | Rôles des deux voies | Barrière | En fin de vague |
|---|---|---|---|
| B0a | pilote (B0.0) ; `harnais` (S0.1, S0.2, S0.4, geste 2 du bootstrap) ; `extracteur-couche` (S0.3) | `gate-runner` | calage |
| B0b | `extracteur-couche` (pièces serveur de Carnet, profils, calcul) ; `harnais` (S0.17, S0.18, S0.14) ; `frontend-ilots` (client généré S0.6, pages S0.7, banc des parcours S0.13) | `gate-runner` | démonstration après S0.13 |
| V1 à V14 | `extracteur-couche` (tranche serveur : D, A, Ad, C, H) puis `frontend-ilots` (tranche écran : F1, F2, parcours de référence) ; `harnais` pour 6.14 | `gate-runner` | `arbitre-de-promotion` à chaque fin de lot (V2, V4, V5, V8, V10 à V14) |
| L | `deployeur-heberge` ; `gate-runner` (répétition locale, smoke public) | smoke public | registre : version en service ; la porte `exploitation` s'ouvre |

**Écart écrit sur `harnais`** : `foyer/pilote/README.md` lui attribue le geste 2 du bootstrap (reproductibilité), mais le rôle est rédigé pour le rétrofit ; ici ne s'appliquent que ses étapes 1 et 2 (environnement reproductible, plancher), la caractérisation d'un legacy est sans objet. Si Gilles Maury préfère, ces stories passent à `extracteur-couche`, sans rien changer au Gantt.

Le `gate-runner` et l'`arbitre-de-promotion` comptent dans le plafond de deux : à la barrière, les
deux voies de fabrication sont fermées. Le détail story par story est dans `gantt-vagues.md`.

## Règles d'exécution sur le poste partagé

- **Un seul gate lourd à la fois** (cargo, `e2e` Chromium, `ci.sh`), tous projets du poste
  confondus : chaque gate lourd se lance sous un verrou de fichier, `flock` sur
  `~/.cache/devis-factures/gate-lourd.lock`, et seulement après avoir vérifié qu'aucun autre projet
  ne compile (`uptime`, `docker ps`). Une voie compile, l'autre écrit ou relit.
- **Bridage** : `nice -n 19` ne touche pas les `rustc` lancés dans un conteneur. La limite passe donc
  par `KIT_CARGO_JOBS=4` (le harnais du kit la transmet au conteneur en `CARGO_BUILD_JOBS`) et par un
  `.cargo/config.toml` local (`[build] jobs = 4`) exclu par `.git/info/exclude`. `nice -n 19` reste
  sur la commande, pour ce qui tourne hors conteneur. S0.1 écrit ces règles dans l'`AGENTS.md`.
- **Disque** : arbres de travail sous `/home/user`, jamais sous `/mnt/c` ; un seul cache cargo et un
  seul `node_modules` partagés ; arbres supprimés à la fusion.
- **Toute la CI tourne en local.** Rien n'est poussé sans un oui explicite de Gilles Maury ; la
  livraison de la vague L envoie un binaire chez l'hébergeur, elle ne pousse aucune branche.

## Signature

| Quoi | Par | Le | État |
|---|---|---|---|
| Gantt et vagues (ce dossier, v0.1) | Gilles Maury | | **non signé** ; appliqué comme défaut annoncé depuis le 2026-11-19 |
| Barreau Scrum (proposition d'ADR) | Gilles Maury, après tracé par l'Architecte | | **proposé** ; appliqué comme défaut annoncé |

Le Gantt se réévalue à chaque barrière : un écart de plus d'un tiers entre les tours réels et le
prior d'une vague recalcule les vagues suivantes, et le registre le dit.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
