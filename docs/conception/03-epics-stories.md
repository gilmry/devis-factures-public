---
livrable: Epics et user stories (backlog exécutable)
projet: Devis-Factures
persona: Scrum Master (BMAD, TOGAF phase E)
version: 0.6.2 (à valider ; retouches non bloquantes V1, V2, V3, V5, V9 de la contre-validation 2.0 et borne du texte cherché de l'architecture v0.8.1, sans tour de plus ; v0.6.1 : alignement sur l'architecture v0.8 et le PRD v0.5, sans tour de plus ; v0.6 : sept exigences nouvelles du PRD v0.4 loties, d'après l'architecture v0.7, ADR-019 et ADR-020 ; v0.5 : reprise après la validation croisée, B1, S1 à S10)
rédigé_le: 2026-11-19
signature_humaine:
  validé_par:
  rôle:
  date:
  version_validée:
---

# Epics & User Stories — Devis-Factures

*Livrable du Scrum Master · TOGAF phase E. Le registre `PROJET.md` fait foi, et son **mandat du 2026-11-18** l'emporte sur ce qui le contredit ; l'architecture suivie est la version **0.8.1** (`04-architecture.md`, commits `f4b2ff1`, `8bed65c` et `c76ec43` ; ADR-001 à ADR-020, amendements des ADR-005, 011, 012, 016, 017, 018, 019 et 020 compris) ; le PRD suivi est la version **0.5** (`02-prd.md`, commit `abe68f1`), dont le § 13 est aligné sur ce backlog (vérifié dans les deux sens en v0.6.1).*

**Version 0.6.2 : ce que le Scrum Master a fait** (après la contre-validation `07-validation.md` v2.0, PASS 100/100, et l'architecture v0.8.1). Les retouches non bloquantes qui lui reviennent sont faites : **V1**, 5.7 reçoit le critère et le cas `@negative` du refus d'un document non imprimable sur un profil raccordé (ADR-019, point 3) ; **V2**, les titres de **6.5**, **4.5** et **S0.9** nomment FR-061, FR-070 et FR-004 ; **V3**, 5.4 nomme **N14** et en porte la marque ; **V5**, 1.6 ne dit plus « dix ans » mais renvoie à la durée **P11** du profil ; **V9**, les deux notes laissées au Validateur dans « En v0.6.1 » sont dites faites ; **3.5** cite la borne du texte cherché (architecture v0.8.1, Couche 1, « Longueurs maximales des textes »), appliquée **avant pliage**. **Aucun tour de plus, aucune taille, aucun sprint, aucun numéro ne change** ; contrôles rejoués par script. Le détail est dans « En v0.6.2 ».

**Version 0.6.1 : ce que le Scrum Master a fait** (après l'architecture v0.8 et le PRD v0.5). Les écarts que l'Architecte a laissés du côté du backlog (architecture v0.8, « Écarts restants du côté du backlog v0.6 ») sont repris : **6.2** et **3.7**, la clé vers `client` est celle de l'en-tête **`brouillon_facture`**, pas des lignes ; **1.6** nomme **`brouillon_facture`** et **`ligne_brouillon_facture`** dans les tables effacées ; **5.7**, le compteur des fichiers tient une **fenêtre fixe** de 24 heures, et redemander le lien le remet à zéro ; **7.5**, 366 jours sur une année bissextile sont acceptés, 367 refusés ; **3.5**, un texte vide n'est pas une recherche : c'est **`ListerClients`**, la liste entière. **Aucun tour de plus, aucune taille, aucun sprint, aucun numéro ne change** ; contrôles rejoués par script (étapes = tours, tailles, table = détail, dépendances, totaux, traçabilité dans les deux sens contre le § 13 du PRD v0.5). Le détail est dans « En v0.6.1 ».

**Version 0.6 : ce que le Scrum Master a fait** (après le PRD v0.4 et v0.4.1, l'architecture v0.7, les ADR-019 et ADR-020). Les **sept exigences nouvelles** ont chacune leur story : **3.5** (FR-025, chercher un client), **3.6** (FR-026, créer un client depuis le brouillon), **3.7** (FR-027, retirer un client), **4.12** (FR-080, refaire un devis), **4.13** (FR-081, prestations habituelles), **5.7** (FR-045, lien d'une facture), **7.5** (FR-063, export pour le comptable). Aucune ne dépasse 9 tours : aucune découpe. Cinq stories existantes reçoivent un critère, **sans tour de plus** : S0.19 (colonne `client` de `document_emis`), 5.5 (table `lien_document`), 6.2 (part « brouillon de facture » de FR-025, FR-026, FR-027, FR-081), 1.5 (section `prestations`, `archive_le`), 1.6 (effacement de `prestation`, des deux usages de `lien_document` et des clients archivés) ; 6.9 reçoit deux cas de test venus de 5.7 et 7.5. Les phrases périmées sur des exigences absentes sont retirées (6.11, 1.5, « Hors du backlog », « Restants », « Questions ») ; l'ADR-019 est suivie. **E1 reste dans S0.21** (découpage du Scrum Master, Sprint 13) : l'architecture v0.7, qui la range encore dans S0.15, devra s'aligner. Marques nouvelles : `[RÉEL : ATTEND R20]` (5.7), `[RÉEL : ATTEND R21]` (7.5), `[RÉEL : ATTEND R22]` (3.7) : elles ne retiennent pas la fabrication. **Aucun numéro existant ne change** ; tailles, sprints, totaux et traçabilité sont recalculés ; aucun poste L au Sprint 0. Ce qui change le sens d'une exigence est listé dans « En v0.6 ».

**Version 0.5 : ce que le Scrum Master a fait** (après `07-validation.md` et l'architecture v0.6). La correction bloquante **B1** est faite (4.1). Les critères que les décisions de l'Architecte contredisaient sont réécrits (S0.15, S0.19, 8.2), et les choix qui restaient « à l'Architecte, avec la story » sont remplacés par ce qui est décidé (1.5 : ADR-018 ; 1.6, 1.7, 8.1, 8.2 : ADR-017 ; 5.4 : ADR-012 et ADR-010 amendées ; S4, 5.1, 4.8, 5.6 : tables en ajout seul de l'ADR-017). Les dix corrections non bloquantes **S1 à S10** sont faites : 6.10 est découpée (nouvelle **6.14**), la part d'exploitation du profil sort de S0.15 (nouvelle **S0.21**), 4.7 reçoit les cas des critères reportés, les marques manquantes sont posées au titre. **Aucun numéro existant ne change.** Tailles, sprints, totaux et traçabilité sont recalculés ; **aucun poste de taille L au Sprint 0**. Ce qui change le sens d'un critère est listé dans « En v0.5 », sans exception.

**Version 0.4 : ce que le Scrum Master a fait.** L'ancien découpage en lot A (première tranche, sans somme) et lot B (« contre le profil, à relotir ») disparaît : le lot B ne dépend plus du comptable depuis le mandat. Tout le backlog est **reloti en neuf lots**, chacun une livraison qui a un sens pour le professionnel, dans l'ordre de fabrication de l'Architecte : socle (profils compris) → 2.2 → 4.4 à 4.6 → 4.7 → 5.x → 6.x. Les stories provisoires reçoivent leur numéro définitif. Chaque story est dimensionnée ; tout ce qui dépassait la taille L est découpé, et **aucune story du Sprint 0 n'est de taille L**. Les deux conflits connus sont réglés. Ce qui ne doit pas aller à de vrais utilisateurs avant une réponse humaine est marqué, sans retenir la fabrication. Les sprints, les tailles, les totaux et la traçabilité sont recalculés. **Aucune exigence du PRD n'a changé de sens** ; là où un critère est éprouvé par une autre story que celle que le PRD nomme, c'est dit dans les deux stories et dans la table de correspondance.

## Comment lire ce document

Une **epic** est un grand morceau du produit ; une **story** est une petite tranche livrable et vérifiable. Un **lot** est une livraison que le professionnel peut utiliser ; un **sprint** est une tranche de fabrication à la fin de laquelle le PO voit quelque chose (en local, la doc vivante : parcours filmé sur un écran de téléphone et sa vitrine, tant qu'aucune cible de déploiement n'est décidée).

**Numérotation.** `n.m` : story `m` de l'epic `n`. **`S0.n` se lit « socle, n »** : c'est l'epic 0, quel que soit le sprint où la story tombe (S0.19 et S0.20 sont fabriquées au Sprint 6, juste avant 4.7 ; S0.21 au Sprint 13, juste avant 8.1). Les numéros S0.1 à S0.14 sont ceux de la v0.2, repris par l'architecture ; les nouveaux prennent la suite (S0.15 à S0.20, puis S0.21 en v0.5) et ne suivent donc pas l'ordre de fabrication, que donnent les tables. *(v0.6)* Les stories des sept exigences nouvelles prennent la suite de leur épopée : 3.5 à 3.7, 4.12 et 4.13, 5.7, 7.5. `S1`, `S2`, `S4`, `S6` gardent leur nom de story proposée par l'Architecte (v0.2). Les numéros provisoires SP1, SP2, SP3 disparaissent (table de correspondance plus bas).

**Marques**, sur le titre de la story :

| Marque | Sens |
|---|---|
| `[PIÈCES DE CARNET]` | Contient au moins une pièce portée depuis Carnet. **Ce n'est pas un blocage** (T10 tranchée : licence MIT). La règle de provenance s'applique : un commit par pièce, qui cite le fichier et le commit d'origine, et la pièce ajoutée au fichier d'avis de la racine (posé par S0.5). |
| `[ATTEND T9/O8]` | Attend le rangement du prototype (ADR-004), préalable de S0.1. Le mandat le permet **en local** ; l'accord du porteur du projet ne conditionne que la **poussée**. |
| `[ATTEND T13]` | *(v0.4)* Attend la décision humaine sur la bibliothèque de rendu des fichiers (architecture v0.5, « Documents imprimables »). Ne retient que 5.1, donc le Sprint 8 et ce qui rend un fichier ensuite (5.2, 5.3, 5.4, 6.11, l'export imprimable de 6.8 ; *v0.6* : le fichier téléchargé par le lien d'une facture, 5.7, et les fichiers de l'export, 7.5). |
| `[T3 : en ligne seulement]` | La story dépose des courriels. **En local, rien à configurer** : sans envoi configuré, les messages restent dans la file des courriels, où les tests les lisent (ADR-010). Sur une instance en ligne, elle ne sert à rien tant que T3 n'a pas de réponse. |
| `[CONTRE LE PROFIL : Pn ; Gn]` | Fabricable contre le profil du pays (ADR-016) ; nomme les paramètres du profil (P1 à P14, et E1 pour la part d'exploitation, *v0.5*) et les garanties du socle (G1 à G8) dont la story dépend. |
| `[RÉEL : ATTEND R10]` | *(v0.4)* **Fabriquée et démontrée sur données fictives, pas ouverte à de vrais utilisateurs avant la réponse à R10** (positionnement face à l'outil de l'administration, PRD § 3). Porte sur les lots 5, 6 et 9 (épopée 6 et ce qui en dépend) ; *(v0.6)* et, hors de ces lots, sur 7.5 (lot 7), qui exporte des factures. **Les lots 5 et 6 partent ensemble** vers de vrais utilisateurs : une facture émise sans avoir pour la corriger contredirait G2. |
| `[RÉEL : ATTEND R8]` | *(v0.4)* Même sens, pour la facture d'acompte (6.9) : tant que R8 est ouverte, la facture finale ne montre pas les acomptes déduits. |
| `[RÉEL : ATTEND R18]` | *(v0.5, remplace `[RÉEL : ATTEND « qui lit » (FR-009)]`)* La capacité est fabriquée (8.2) ; qui peut demander les documents d'un compte fermé, et par quelle procédure, est la question R18 (ADR-017, point 7). Défaut en attendant : le titulaire seul, remise à l'adresse gardée. |
| `[RÉEL : ATTEND R17]`, `[RÉEL : ATTEND R19]` | *(v0.5)* Défauts réversibles de l'ADR-017, appliqués à la fabrication : l'adresse d'un compte fermé gardée pour deux usages (R17) ; le point de départ de la conservation et les documents d'un compte actif (R19). Pas à de vrais utilisateurs avant la réponse du juriste (et du comptable pour R19). |
| `[RÉEL : ATTEND R11]`, `[RÉEL : ATTEND T7]` | *(v0.5, correction S5)* R11 : rôle du service (sous-traitant) et texte de l'avertissement d'une violation ; T7 : responsable du plan de vulnérabilités et canal de signalement. La story se fabrique ; son emploi sur de vraies données attend la réponse. |
| `[PROPOSITION DU PM : Nn]` | *(v0.5, correction S5)* La story suit la proposition du PM sur une question de produit ouverte (N12, N13 ; *v0.6.2* : N14) ; elle ne retient ni la fabrication ni de vrais utilisateurs ; une autre réponse du PO est une révision de la story. *(v0.6)* Même sens avec le numéro de l'exigence qui porte les propositions marquées « proposition du PM, à valider » (FR-025, FR-027, FR-045, FR-063, FR-080, FR-081 ; PRD § 12). |
| `[RÉEL : ATTEND R20]`, `[RÉEL : ATTEND R21]`, `[RÉEL : ATTEND R22]` | *(v0.6)* Défauts réversibles de l'architecture v0.7, appliqués à la fabrication : la durée du lien d'une facture, 30 jours après sa création (R20, ADR-019 ; 5.7) ; la forme du tableau lue par le comptable (R21, ADR-020 ; 7.5) ; la garde d'une fiche client archivée, qui suit le compte (R22 ; 3.7). Pas à de vrais utilisateurs avant la réponse (PO pour R20, comptable pour R21, juriste pour R22) ; la fabrication n'attend pas. |
| `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]` | *(v0.5, correction S6)* La story livre une capacité dont l'**activation** sur une instance qui porte de vraies données est un point irréversible : arbitrage humain (`foyer/pilote/arbitrage.md`), comme une migration de schéma en production. Porte sur 1.7 (allumer l'effacement à l'échéance, ADR-017, point 6). |

Ces marques `[RÉEL : …]` s'ajoutent à l'arbitrage « passage à des données réelles », qui vaut pour tout le service (validation par un comptable, pièces C1 à C3, T5, T7, T11, T12, O11) ; elles ne le remplacent pas.

**Ce qui retient encore une story, en tout et pour tout** : T9/O8 (en local, retient S0.1 et donc tout) ; T13 (retient 5.1, au Sprint 8). Aucune autre réponse humaine ne retient la fabrication. T3 ne retient rien en local. *(v0.6)* R20, R21 et R22 ne retiennent rien non plus.

**Les points M1 à M9** *(v0.3, renommés pour lever l'homonymie avec les « pièces C1 à C3 » du registre)* : M1 monnaie · M2 arrondi et unités monétaires · M3 calcul des totaux · M4 taxe sur la valeur ajoutée · M5 état de paiement · M6 correction d'une facture émise · M7 mentions et forme du numéro · M8 numérotation sans saut ni doublon · M9 échelle de la numérotation. Ce sont les « points C1 à C9 » de la v0.2 ; l'ADR-016 et l'architecture les appellent « M1 à M9 » depuis la v0.6. Chacun a reçu une réponse sourcée, rangée dans le profil ou garantie par le socle (table au PRD v0.3, « Comment lire ») ; aucune n'est validée par un comptable, ce qui conditionne les données réelles, pas la fabrication.

**Règle tenue partout** *(réécrite en v0.3, mandat et ADR-016)* : **aucune valeur propre à un pays hors de son profil.** Aucun critère ne cite un taux, un montant légal, un libellé de mention, un nom d'identifiant ou un code de dispositif : il dit « celui du profil (Pn) ». L'oracle des tests, ce sont les valeurs attendues tenues à côté de chaque profil ; **la même suite tourne sans une ligne changée sur le profil du Niger et sur la fixture France** (gate FIS1, contrôle par le comportement). Une valeur « non renseignée » au profil ne se calcule pas et ne s'affiche sur aucun document émis (G7). **Le calcul appartient au service seul** (G6) : aucun montant n'est calculé par l'écran ni sur l'appareil, et aucun montant n'est montré hors réseau.

**Deux mots à ne pas confondre**, parce que l'architecture parle deux fois de « boîte d'envoi » :

- la **file des courriels** : côté service, la liste des messages électroniques que le service doit envoyer ;
- l'**attente sur l'appareil** : côté téléphone, les créations faites sans réseau, gardées jusqu'au retour du réseau.

### Comment une story est dimensionnée

L'abaque (`foyer/skills/abaque-cout-capacite.md`) donne la formule, pas les constantes. Le registre de Carnet, seul projet voisin sur la même pile, n'a aucune mesure de tours, de tokens ni de durée par story. **Tout ce qui suit est donc un prior, marqué `[caler]`, à remplacer par les mesures du Sprint 0.**

- **Tour** `[caler]` : une étape conclusive, c'est-à-dire une couche (ou une pièce de socle) écrite en rouge, vert, bleu, fermée par ses gates et committée. Une story compte : **une étape par couche ou pièce touchée**, **plus une** pour le parcours de référence quand elle touche un écran (`e2e`, visuel et doc vivante, rejoués sur le même parcours), **plus une** (notée `+1`) quand elle pose un mécanisme pour la première fois ou reprouve une pièce réduite.
- **Taille** `[caler]`, sur l'échelle du persona : jusqu'à 4 tours **S** (0,5 j) ; 5 à 7 tours **M** (0,75 j) ; 8 ou 9 tours **L** (1 j) ; **au-delà, la story se découpe**. La taille mesure le temps du superviseur, qui relit et valide.
- **Couches**, toujours dans l'ordre de `foyer/pilote/parcours.md` : **D** Domaine → **A** Application → **Ad** Adaptateurs (persistance, HTTP, autres) → **C** Contrat → **F1** Front D1 (appels par le client généré) → **F2** Front D2 (pages et îlots) ; **P** parcours de référence ; **H** harnais, gates, intégration continue.

### Definition of Done commune

- **Toute story** : les quatre classes de tests écrites et vertes · gates bloquants verts sur le head (`plancher` et `verify`, dont PRO1, et **FIS1 lexical et structurel à partir de S0.18** ; `contrat` ; `unit` et `bdd`, dont **la suite commune sur deux profils à partir de S0.16** ; `integration` dans les deux modes d'isolation ; `deploiement`) · rapport HOM1 produit à partir de S0.17 (non bloquant) · un commit par étape conclusive · registre mis à jour (tours, tokens, durée réels).
- **Gates lourds** : la suite complète tourne sur le poste avant chaque poussée, un gate lourd à la fois ; la forge (minutes payantes) ne joue la suite complète que sur la branche principale, et seulement plancher et `verify` ailleurs (S0.14).
- **Story qui touche un écran** : s'ajoutent les trois angles du **même** parcours de référence : `e2e` dans un navigateur à 360 px (bloquant), `visuel` (goldens à 360 px, bloquant), `doc-vivante` (non bloquant, non facultatif).
- **Story qui crée une table ou une route à identifiant** : elle hérite des contrôles de 1.4 (PRO1, test croisé par dépôt, scénario croisé généré par route) et les cite dans sa classe `@security`. Toute story qui ajoute une donnée tient à jour la section « Données et flux » de l'architecture (NF-13, mesure a).
- **Story `[PIÈCES DE CARNET]`** : chaque pièce portée a son commit, qui nomme le fichier d'origine et le commit de Carnet (ADR-015, point 1) ; elle arrive avec ses tests ; elle est ajoutée au fichier d'avis.
- **Story qui calcule ou émet** : la suite commune verte **sur les deux profils**, avec leurs valeurs attendues ; un cas `@security` par interdiction de chaque profil livré (G8, à partir de S0.20).
- **Story qui reprend un critère d'une autre** (« cas venu de… ») : le critère garde son sens ; la story d'origine le dit dans « Hors de la story ».

## Ce qui a changé

### En v0.6.2 (Scrum Master, après la contre-validation 2.0 et l'architecture v0.8.1)

| Source | Story | Ce qui est fait | Taille et tours | Sprint |
|---|---|---|---|---|
| V1, ADR-019, point 3 | **5.7** | Critère : un document « en attente de certification » ou « refusé par le dispositif » sur un profil raccordé n'a pas de lien, refus nommé ; cas `@negative`, joué sur un profil d'essai raccordé (les deux états sont portés par le socle, S0.19, et employés par aucun profil livré) | L 9, inchangée (étape D « document permis ») | 11 |
| V2 | **6.5** | Titre : FR-061 (part « avoirs liés au suivi ») nommée, comme la table | L 9, inchangée | 11 |
| V2 | **4.5** | Titre : FR-070 (part « choix du traitement ») nommée, comme la table | M 7, inchangée | 4 |
| V2 | **S0.9** | Titre : FR-004 et NF-04 nommées, comme la table | M 6, inchangée | 0 |
| V3, PRD § 12 | **5.4** | Note : N14 nommée ; marque `[PROPOSITION DU PM : N14]` au titre et à la table ; défaut appliqué : aucun lien dans le message de remise | L 9, inchangée | 8 |
| V5, ADR-016, ADR-017 point 3 amendé (v0.8.1) | **1.6** | « Ce qui reste ouvert » : « dix ans » devient « la durée de conservation P11 du profil » | L 9, inchangée | 12 |
| V4, architecture v0.8.1 (`c76ec43`) | **3.5** | « Ce qui est décidé », critère, étape A et `@negative` : le texte cherché est borné par « Longueurs maximales des textes » (Couche 1), compté sur le texte **saisi, avant pliage** ; au-delà, refus `texte_trop_long`, sans troncature. Le nombre n'est pas recopié : l'architecture est le seul endroit où il est écrit | L 8, inchangée (étape A, déjà « borne ») | 3 |
| V9 | « En v0.6.1 » | Les deux notes laissées au Validateur sont dites faites (5.7 par V1 ; titres de 6.5 et 4.5 par V2) ; les deux notes « (et … ) » du PRD reviennent au PM (V6) | — | — |

**Tours recomptés** sur les sept stories touchées : 5.7 = 9, 6.5 = 9, 4.5 = 7, S0.9 = 6, 5.4 = 9, 1.6 = 9, 3.5 = 8 ; étapes égales aux tours, tailles, table et détail inchangés. **Aucune retouche ne change le sens d'une exigence** : le refus de 5.7 était déjà décidé (« Ce qui est décidé ») ; la borne de 3.5 est un choix technique réversible de l'architecture, sans valeur de pays.

### En v0.6.1 (Scrum Master, après l'architecture v0.8 et le PRD v0.5)

| Source | Story | Ce qui est fait | Taille et tours | Sprint |
|---|---|---|---|---|
| Architecture v0.8, tables du brouillon de facture | **6.2** | Critère et étape Ad : clé de l'en-tête `brouillon_facture` vers `client` en `RESTRICT` (les lignes, `ligne_brouillon_facture`, ne citent pas le client) ; les deux tables nommées | L 8, inchangée | 9 |
| Architecture v0.8 | **3.7** | « Ce qui est décidé » et « Hors de la story » : même lecture, `brouillon_facture` cité comme source de « cité par un document » | M 7, inchangée | 7 |
| ADR-017 amendée (v0.8) | **1.6** | `brouillon_facture` et `ligne_brouillon_facture` nommées dans les tables effacées, au lieu de « les lignes de facture de 6.2 » | L 9, inchangée | 12 |
| ADR-019 amendée (v0.8), points 2 et 4 | **5.7** | « Dans les dernières 24 heures » devient « dans la fenêtre de 24 heures en cours » (fenêtre fixe, ouverte au premier fichier) ; `@edge` : redemander le lien remet le compteur à zéro | L 9, inchangée | 11 |
| ADR-020 amendée (v0.8), point 3 | **7.5** | `@edge` : 366 jours sur une année bissextile, acceptée ; 367, refusée | L 9, inchangée | 12 |
| Architecture v0.8, `ChercherClients` | **3.5** | Étape A, critère et `@edge` : un texte vide n'est pas une recherche, il donne `ListerClients`, la liste entière, sans borne | L 8, inchangée | 3 |

**Aucun tour de plus** : chaque retouche nomme ce que l'étape existante faisait déjà (6.2 crée ses tables dans son étape Ad ; 1.6 allonge la liste de son étape Ad « table par table » ; 5.7 tient le compteur dans sa seconde étape Ad ; 3.5 aiguille vers un cas d'usage existant, 3.2) ou ajoute un cas de test. **Aucune retouche ne change le sens d'une exigence.**

**Règle du document non imprimable (5.7)** : le refus du lien pour un document « en attente de certification » ou « refusé par le dispositif » sur un profil raccordé est bien porté par l'**ADR-019, point 3** (« Qui le demande, pour quoi ») ; la citation du point 4 de « En v0.6 » est rendue explicite (point 4 pour le compteur, point 3 pour ce refus). Le PRD v0.5 (FR-045) ne l'écrit pas lui-même : il renvoie à l'ADR-019. **Écart relevé, non corrigé ici** : 5.7 n'a ni critère ni cas de test pour ce refus (son `@negative` ne nomme que le brouillon et le devis) ; à trancher avec le Validateur. *(v0.6.2 : fait, V1 ; voir « En v0.6.2 ».)*

**Ce que le PRD v0.5 a écrit depuis la v0.6** : les quatre lectures de « En v0.6 » (FR-081 : monnaie posée par le service ; FR-080 : monnaie d'un prix repris ; FR-063 : 366 jours ; FR-045 : 20 fichiers par 24 heures) sont des précisions du PRD v0.5 (§ 13, « précisées en 0.5 ») ; le § 13 reprend la table de traçabilité de ce backlog. Le contrôle dans les deux sens ne trouve aucun écart de numéro ; deux notes « (et … ) » du PRD (FR-061 : 6.4, 6.9 ; NF-12 : S0.2) n'ont pas de pendant dans la table de ce backlog, et les titres de **6.5** (FR-061) et de **4.5** (FR-070) ne nomment pas l'exigence que la table leur attribue : écarts antérieurs à cette passe, laissés au Validateur. *(v0.6.2 : titres faits, V2 ; les deux notes du PRD reviennent au PM, V6.)*

### En v0.6 (Scrum Master, après le PRD v0.4.1 et l'architecture v0.7)

| Exigence ou source | Story | Ce qui est fait | Taille et tours | Sprint |
|---|---|---|---|---|
| FR-025 | **3.5** (nouvelle) | Chercher un client par son nom : colonne `nom_cle`, pliage, tâche qui complète les clés des fiches existantes ; liste et choix du client d'un brouillon de devis | **L 8** (proposé : M 7) | 3 |
| FR-026 | **3.6** (nouvelle) | Créer un client depuis le brouillon de devis, panneau du même îlot | S 3 | 3 |
| FR-081 | **4.13** (nouvelle) | Prestations habituelles : « Mes prestations », ajout à un brouillon de devis | **L 8** (proposé : M 7) | 5 |
| FR-080 | **4.12** (nouvelle) | Refaire un devis à partir d'un ancien | M 7 | 7 |
| FR-027 | **3.7** (nouvelle) | Retirer un client : le service supprime ou archive ; liste des archivés, lecture seule, rétablir | M 7 | 7 |
| FR-045, ADR-019 | **5.7** (nouvelle) | Lien de consultation d'une facture, d'une facture d'acompte, d'un avoir | **L 9** (proposé : L 8) | 11 |
| FR-063, ADR-020 | **7.5** (nouvelle) | Export d'une période pour son comptable | **L 9** (proposé : L 8) | 12 |
| Architecture v0.7, ADR-017 amendée | S0.19 | Colonne `client` de `document_emis`, sans clé étrangère : un critère | L 8, inchangée | 6 |
| ADR-019, ADR-011 amendée | 5.5 | Table `lien_document`, usage `acceptation`, globale, exception PRO1 : un critère | L 8, inchangée | 7 |
| Architecture v0.7 (« Brouillon de devis ou de facture ») | 6.2 | Part « brouillon de facture » de FR-025, FR-026, FR-027, FR-081 : un critère | L 8, inchangée | 9 |
| ADR-018 amendée | 1.5 | Section `prestations` ; `archive_le` sur chaque client : un critère | M 7, inchangée | 12 |
| ADR-017 et ADR-019 amendées | 1.6 | Effacés aussi : `prestation`, `lien_document` (deux usages), clients archivés ; cas « compte fermé » de FR-045 : un critère | L 9, inchangée | 12 |
| Cas venus de 5.7 et 7.5 | 6.9 | Lien de consultation et export d'une facture d'acompte : deux cas de test | L 8, inchangée | 14 |
| Phrases périmées | 6.11, 1.5, « Hors du backlog », « Restants », « Questions » | Les mentions d'exigences absentes (lien d'une facture, N6, N7, Q12) et de l'ADR-019 « non suivie » sont retirées | — | — |

**Pourquoi quatre tailles s'écartent de la proposition de l'Architecte** (son tableau compte une étape par couche ; l'abaque de ce backlog en compte une par pièce touchée) : **3.5** a deux pièces d'adaptateur, la clé écrite et cherchée, et la tâche du serveur qui complète les clés des fiches existantes par paquets, en accès de plateforme énuméré (même raison que les deux étapes Ad de 1.6) ; **4.13** a deux pièces d'application, le catalogue des prestations et l'ajout dans l'écriture du brouillon (version, copie, contrôle du traitement et de la monnaie) ; **5.7** a deux pièces d'adaptateur, la table et la trace, puis les routes publiques avec le fichier binaire et le compteur ; **7.5** de même, la lecture en flux, puis le CSV et l'archive. Aucune ne passe 9 tours.

**Pourquoi aucun tour de plus sur les stories touchées** : S0.19 pose la colonne `client` dans l'étape Ad qui crée déjà `document_emis` ; 5.5 nomme la table qu'elle créait déjà ; 6.2 réutilise les cas d'usage et les écrans du brouillon de devis (ses étapes le disaient) : recherche, panneau et ajout d'une prestation lui viennent avec eux ; 1.5 ajoute une section au DTO de la copie, dans l'étape A existante ; 1.6 allonge la liste des tables effacées dans son étape Ad « table par table » et reste à 9.

**Ce qui change le sens d'une exigence, sans exception** (le reste précise ou porte un cas, sans changer de sens) :

1. **4.13 (FR-081, `@security`)** : « aucune monnaie dans une prestation » se lit « aucune monnaie **saisie** ; quand un prix est saisi, le service **pose** le code de la monnaie du profil à côté, comme sur un brouillon » (architecture v0.7). Le PRD v0.4.1 ne l'a pas encore écrit.
2. **4.12 (FR-080)** : un prix ou une remise dont la monnaie n'est pas celle du profil du jour n'est **pas** repris : « non renseigné », avec un avertissement (architecture v0.7, « aucune monnaie supposée »). FR-080 dit « ses lignes (… prix, remises …) ».
3. **7.5 (FR-063)** : une période de **plus de 366 jours** est refusée (ADR-020, choix réversible de l'Architecte, réglable) ; FR-063 ne borne pas la période.
4. **5.7 (FR-045)** : au plus **20 fichiers fabriqués par lien et par 24 heures**, puis refus (ADR-019, point 4 ; *v0.6.1* : fenêtre fixe) ; et le lien est refusé pour un document non imprimable sur un profil raccordé (ADR-019, point 3). FR-045 dit seulement « essais répétés freinés ».

Les deux changements de sens de FR-063 (état de paiement, exception nommée ; cellule vide, jamais zéro) et le défaut « client archivé en lecture seule » de FR-027 sont **écrits au PRD v0.4.1** : 7.5 et 3.7 les suivent sans rien changer.

**Choix du Scrum Master, réversibles, sans exigence qui les dise** (à relire par le Validateur) : 3.5, la borne de 50 résultats ne vaut que pour une **recherche** ; un texte vide rend la liste de 3.2, entière (FR-021 : « je les vois tous ») ; 3.6 après 3.5 (une recherche sans résultat ouvre le panneau) ; **4.13 au lot 3** (Sprint 5, le plus léger), **5.7 au lot 6** (après les avoirs, dont elle compte le nombre) et **7.5 au lot 7** (après 1.5, dont elle reprend l'archive) : 5.7 et 7.5 portent sur des factures et suivent donc l'épopée 6 et sa marque R10 ; les cas « facture d'acompte » de FR-045 et FR-063 sont portés par **6.9** (Sprint 14), seule story où ce type existe.

**Sans changement de sens** : S0.19, 5.5, 6.2, 1.5, 1.6 (critère ajouté, rien de retiré) ; 3.5 (« client archivé », cas de FR-025 porté par 3.7) ; 5.7 (« compte fermé », cas de FR-045 porté par 1.6) ; 6.9 (deux cas de test).

### Correspondance des numéros v0.5 → v0.6

Aucun numéro ne change. Nouveaux : 3.5, 3.6, 3.7, 4.12, 4.13, 5.7, 7.5.

### En v0.5 (Scrum Master, après la validation)

| Correction | Story | Ce qui est fait | Taille et tours |
|---|---|---|---|
| **B1** (bloquante) | 4.1 | « ni somme d'argent » retiré du critère (reste : aucune référence) ; « Hors de la story » renvoie à 4.4, 4.6, 4.11 | L 9, inchangée |
| Architecte (B5) | S0.15 | Premier critère réécrit (forme d'une valeur du point 5) ; correspondance « État » → confiance vérifiée dans `verify` ; P14 et refus de démarrer sur un fuseau inconnu ; `jiff` entre ici | M 6 → M 7 |
| Architecte (A5), découpe | **S0.21** (nouvelle) | Part d'exploitation du profil (E1), hors du cœur, son empreinte ; sortie de S0.15 pour qu'elle ne passe pas en L au Sprint 0 ; fabriquée juste avant 8.1 | S 4 |
| Architecte (B2) | S0.19 | « Supprimer : refusé » devient le seul chemin de l'ADR-017 ; déclencheurs dans leur forme finale, `echeance_conservation`, `emis_le`, `conservation_mois`, `Horloge` dans le fuseau P14, règle des clés étrangères, G2 étendu | M 5 → **L 8** |
| Architecte (B2) | 1.6 | État « fermé », mot de passe ressaisi, effacement table par table, adresse de contact, échéances ; note « choix de l'Architecte » retirée | M 7 → **L 9** |
| Architecte (B2), S6 | 1.7 | Tâche `EffacerAEcheance` éteinte par défaut, `journal_effacement`, preuve dans les deux modes ; allumage sur données réelles marqué irréversible | S 4 → M 5 |
| Architecte (B4) | 1.5 | Format de l'ADR-018 ; schéma comparé par `contrat` ; `zip` ; note retirée ; dépend aussi de 5.1 | M 7, inchangée |
| Architecte (B2, B4) | 8.2 | Format de l'ADR-018, `perimetre` `"documents-conserves"` ; archive écrite pour l'exploitant, aucun courriel ; remise à l'adresse de contact (R18) ; `trace_extraction` | S 3 → S 4 |
| Architecte (A5), S5, S8 | 8.1 | Délai lu dans E1 (le plus court gouverne ; « non renseigné » nommé) ; compte fermé à son adresse de contact ; forme du périmètre ; dépend de 1.6 et S0.21 ; marques R11, T7, R17 | M 5, inchangée |
| Architecte (B3) | 5.4 | Fichier joint, sans lien ; borne de taille ; `trace_remise` ; transport de capture ; note retirée | M 7 → **L 9** |
| Architecte, S9 | 5.5 | `@edge` et critère : redemander le lien en tire un nouveau, l'ancien cesse de valoir | L 8, inchangée |
| Architecte | 4.8, 5.6 | Trace de la réponse dans `reponse_devis` (ajout seul) | M 7, inchangées |
| Architecte (A3) | 4.9 | Cas d'usage `AnnulerDevis` nommé | M 7, inchangée |
| Architecte | S4, 5.1 | Logo figé à l'émission dans `image_emise`, cité par `image_document` ; S4 crée les tables et branche l'émission ; 5.1 imprime le logo figé | S4 : M 7 → **L 8** ; 5.1 : L 8, inchangée |
| S1 | 4.7 | Cas de test des critères reportés (pays après un premier document, régime changé, qualité retirée) ; étape du refus dans `entreprise` | M 7 → **L 8** |
| S2 | 6.5, 6.9 | Critère « l'avoir / la facture d'acompte rendus portent la mention de non-certification et l'intitulé du profil » ; étape de gabarit ; traçabilité FR-040, FR-072 | 6.5 : L 8 → L 9 ; 6.9 : M 7 → **L 8** |
| S3, découpe | 6.10, **6.14** (nouvelle) | 6.10 : `+1` compté, « Étant donné » ajouté, contrôle lexical sorti ; 6.14 : termes interdits refusés partout où le service écrit | 6.10 : L 9 ; 6.14 : S 3 |
| S4 | 6.4 | Étapes Ad, C et F1 du geste « annuler » et du refus de paiement | S 4 → M 7 |
| S5 | S0.14, 4.4, 6.5, 6.7, 7.3, 8.1 | Marques au titre : T7 ; N13 (et critère « remise en montant ») ; N12 ; R11, T7 | 4.4 : L 8, inchangée |
| R17 à R19 (ADR-017) | 1.6, 1.7, 8.1, 8.2 | Marques au titre ; « qui lit » devient R18 | — |
| S6 | 1.7 | Marque `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]` | — |
| S7 | Sprint 0 | Point de démonstration au PO après S0.13 | — |
| S8 | 7.2, 8.1 | Critère du filtre par type et par état ; 8.1 (voir plus haut) | 7.2 : M 6, inchangée |
| S10 | 4.3 | Au retour du réseau : nets de ligne et total hors taxe ; taxes après le choix du traitement en ligne, sauf régime à traitement imposé | L 8, inchangée |

**Ce qui change le sens d'un critère, sans exception** (le reste précise ou déplace, sans changer de sens) :

1. **S0.19** : la suppression d'un document émis n'est plus « toujours refusée » ; elle est refusée **hors du seul chemin de l'ADR-017** (compte fermé, lendemain de l'échéance, document plus cité). La modification reste toujours refusée. **Contredit NF-11 du PRD v0.3** tant que le Product Manager ne l'a pas réécrite (proposition de l'architecture v0.6 ; reprise en cours).
2. **1.6** : la « confirmation » de la fermeture est la **ressaisie du mot de passe actuel** (ADR-017, point 1) ; ce qui est effacé est dit table par table ; un compte sans document émis voit aussi sa ligne effacée.
3. **1.7** : rien n'est effacé tant que la tâche n'est pas allumée (éteinte par défaut) ; l'effacement se fait le **lendemain** de l'échéance au plus tôt ; une durée P11 allongée repousse l'échéance, une durée raccourcie ne l'avance pas.
4. **5.4** : « un message qui donne accès au document » devient « un message qui porte le document **en pièce jointe, sans lien** » ; un fichier au-delà de la borne de taille ne part pas. Le prestataire d'envoi voit le contenu du document.
5. **5.1** (et 6.11) : le logo imprimé est **celui figé à l'émission**, plus celui du jour ; un devis envoyé avant tout dépôt de logo s'imprime sans logo.
6. **5.5** : redemander le lien donne **un nouveau lien** ; l'ancien cesse de valoir (la v0.4 laissait le choix).
7. **4.4** : la remise se saisit **en montant**, jamais en pourcentage, tant que N13 n'est pas tranchée (proposition du PM au PRD, désormais écrite en critère).
8. **8.1** : le délai de référence n'est plus un nombre d'heures écrit dans la story mais **E1**, le plus court des comptes touchés ; un compte dont E1 est « non renseigné » est nommé, sans délai inventé. La valeur du Niger est la même qu'avant.
9. **8.2** : l'archive est **écrite pour l'exploitant, sans courriel**, et remise par défaut à la seule adresse de contact (R18).
10. **6.14** : un texte du profil qui **dit** l'absence de certification (« non certifiée ») est permis par une liste d'exceptions ; le critère v0.4 (« jamais “certifié” ») ne le disait pas et aurait interdit la mention que FR-072 exige.
11. **6.5** : l'effet d'un avoir partiel sur le reste dû (N12) est écrit **en critère**, selon la proposition du PM (reste dû = net à payer attendu de la facture moins celui de ses avoirs émis) ; la v0.4 ne l'avait qu'en cas `@edge`. Même nature que la remise en montant de 4.4.

**Choix du Scrum Master, réversibles, sans exigence qui les dise** (à relire par le Validateur) : S0.21, le fichier d'exploitation d'un profil est **obligatoire** (refus de démarrer sans lui) ; 8.1, la **forme du périmètre** touché (table, puis identifiants, période ou « toute la table ») ; 8.2, **refus d'écraser** un fichier de sortie qui existe déjà ; 6.14, la **liste d'exceptions** à côté des termes interdits ; 4.7, « qualité retirée avant l'envoi : le prélèvement n'est plus dans le devis envoyé » (suite de 3.4, « les documents émis ensuite en tiennent compte »).

**Sans changement de sens** : 4.1 (B1 rétablit le texte de FR-030), 4.3 (S10 dit ce que 4.6 calcule déjà), 4.7 (cas de test des critères reportés), 6.5 et 6.9 (S2 rend explicite ce que FR-040 et FR-072 exigent), 6.10 (découpe), 7.2 (le filtre que ses tests supposaient), S0.15 (la correspondance est celle de l'ADR-016).

### Correspondance des numéros v0.4 → v0.5

| v0.4 | v0.5 | Ce qui a bougé |
|---|---|---|
| 6.10 | 6.10, 6.14 | Le contrôle des termes interdits sur tout ce que le service écrit passe à 6.14 |
| S0.15 | S0.15, S0.21 | La part d'exploitation du profil (E1) passe à S0.21, au Sprint 13 |
| 1.7 | 1.6, 1.7 | La règle et l'écriture de l'échéance passent à 1.6 (fermeture) ; 1.7 garde la tâche |

Aucun autre numéro ne change.

### En v0.4 (Scrum Master)

| Sujet | v0.3 | v0.4 |
|---|---|---|
| Lots | A (30, loti) et B (25, non loti) ; 7 stories nouvelles non loties | **Neuf lots, quinze sprints (0 à 14), 75 stories, toutes dimensionnées** |
| Ordre | Lot A, puis lot B à ordonner | Socle (profils compris) → compte, entreprise, clients → brouillons, pays, prix, totaux → sans réseau → envoi et remise du devis (épopée 5 entière) → facturation → avoirs → données → exploitation → acompte |
| Sprint 0 | 15 stories, dont 1.1 de taille L ; profils et cœur hors socle | **18 stories, 9 S et 9 M, aucune L** : 1.1 passe au Sprint 1 ; profils (S0.15, S0.16), cœur versionné (S0.17), FIS1 (S0.18) entrent |
| SP1 | Une story « probablement plus d'une » | **S0.15** (lire, valider ; profils du Niger et de France) et **S0.16** (chaîne de calcul, suite commune) |
| SP2 | Fusionnable avec S0.4 | Frontière des crates **fondue dans S0.4** ; version, empreinte et HOM1 en rapport : **S0.17** |
| SP3 | Au socle, ou dans 4.7 | **S0.19** (émission en ajout seul, référence sans trou) et **S0.20** (interdictions, G8), au Sprint 6 juste avant 4.7 : 4.7 aurait dépassé L |
| S0.2 | M, 5 tours, FIS1 compris | **S, 3 tours** ; FIS1 lexical et structurel sort en **S0.18**, après S0.15 (le lexique se tire des profils) |
| S0.4 | S, 2 tours | **S, 3 tours** (crates du cœur et leur règle) |
| S0.11 | S, 3 tours « à revoir » | **M, 5 tours** (types monétaires) ; dépend de S0.4 (elle s'écrit dans le cœur) |
| 4.1 | L, 8 tours « à revoir » | **L, 9 tours** (écran « sans client » en ligne) |
| 4.3 | M, 7 tours, avant les prix | **L, 8 tours**, **après 4.4 à 4.6** : prix saisis hors réseau, aucun montant, critères alignés sur FR-032 |
| 2.2 | Pays, régime, déclarations, identifiants | **2.2** (pays, régime, déclarations, guide de l'accueil) et **2.4** (identifiants, références bancaires) |
| 4.6 | « A grossi » | **4.6** (totaux, étapes 1 à 5, contrôle NF-15) et **4.11** (prélèvements, total dû, net à payer) |
| 5.1 | Tous les types de documents | **5.1** (devis, hors du cœur) et **6.11** (facture, dans le cœur, et ses voies de remise) ; l'avoir et l'acompte ajoutent leur golden (6.5, 6.9) |
| 5.5 | Consulter et répondre | **5.5** (consulter par le lien) et **5.6** (répondre avec un code) |
| 6.5 | « A grossi » | **6.5** (avoir, motif, plafond au total) et **6.12** (plafond par traitement et par prélèvement) |
| 6.6 | « A grossi » | **6.6** (paiement, moyen, contre-passation) et **6.13** (droit sur l'encaissement) |
| 6.7 | « A grossi » | M, 7 tours ; porte aussi les factures non payées à l'accueil et l'état de paiement au suivi |
| 6.4 | « Peut se fondre dans 6.5 » | **Gardée à part** (S, 4 tours) : son geste, son état déduit, sa place dans FC-10 |
| 2.3 | « Peut se réduire à une lecture » | **Gardée entière** (M) : le réglage est exigé par FR-012 |
| 1.6 | Fermer, conserver, effacer | **1.6** (fermer) et **1.7** (effacement à l'échéance, et pas avant) |
| Conflit 2.1 / FR-010, FR-011 | Champ « pays » en texte libre | **Retiré de 2.1** ; le pays est celui du profil, choisi en 2.2 |
| Conflit 7.1 / N11 | 7.1 ne livre qu'une part | Story **7.4** (devis qui attendent, documents récents) ; factures non payées dans **6.7** ; guide « pays et régime » dans **2.2** |
| NF-16 | Sans story | Story **8.1** (quels comptes, prévenir chacun, exercice) ; procédure et registre restent au plan de vulnérabilités (T7) |
| Lecture des documents d'un compte fermé | Sans story | Story **8.2** (la capacité, avec trace) ; « qui lit » reste à un humain |
| ITIL | Non activé | **Lot 8** : deux stories d'exploitation, à activer avant la première instance avec de vraies données |
| Marques | — | `[ATTEND T13]`, `[RÉEL : ATTEND R10]`, `[RÉEL : ATTEND R8]`, `[RÉEL : ATTEND « qui lit »]` |

### Correspondance des numéros v0.3 → v0.4

Le PRD v0.3 (§ 13 et titres des exigences) cite encore les numéros de la v0.3. Cette table fait le lien ; le PRD n'est pas modifié ici.

| v0.3 | v0.4 | Ce qui a bougé |
|---|---|---|
| SP1 | S0.15, S0.16 | Lire et valider ; chaîne de calcul et suite commune |
| SP2 | S0.4 (frontière), S0.17 (version, empreinte, HOM1) | Fusion partielle |
| SP3 | S0.19, S0.20 | Émission ; interdictions |
| S0.2 | S0.2, S0.18 | FIS1 lexical et structurel sorti |
| 1.6 | 1.6, 1.7 | Effacement à l'échéance sorti |
| 2.2 | 2.2, 2.4 | Identifiants sortis ; R6 et « régime du jour » éprouvés par 4.7 |
| 3.4 | 3.4 | Effet d'un identifiant absent sur un prélèvement éprouvé par 4.11 ; « qualité retirée après émission » par 4.7 ; fiche créée sans réseau par S2 |
| 4.6 | 4.6, 4.11 | Prélèvements et net à payer sortis ; « aucun montant hors réseau » éprouvé par 4.3 |
| 4.8 | 4.8, 5.6 | « Accepté par le lien » éprouvé par 5.6 |
| 4.9 | 4.9, 5.5, 5.6 | « Lien d'un devis annulé » éprouvé par 5.5 ; concurrence avec l'acceptation par 5.6 |
| 5.1 | 5.1, 6.11 (et 6.5, 6.9 pour leur type) | Facture rendue dans le cœur |
| 5.2, 5.3, 5.4 | Idem, plus 6.11 | Les voies valent pour la facture à partir de 6.11 |
| 5.5 | 5.5, 5.6 | Consulter ; répondre |
| 6.5 | 6.5, 6.12 | Plafond fin sorti |
| 6.6 | 6.6, 6.13 | Droit sur l'encaissement sorti ; paiement refusé sur une facture couverte éprouvé par 6.4 |
| 6.7 | 6.7 | Prend l'accueil et le suivi des factures ; effet d'un avoir partiel éprouvé par 6.5 |
| 6.10 | 6.10, 6.11 | La mention sur le document rendu passe à 6.11 |
| 7.1 | 7.1, 7.4, 6.7, 2.2 | FR-060 entièrement couverte |
| 7.2 | 7.2, 6.4, 6.5, 6.7, 6.9 | Vient au lot 4 avec les devis ; les factures, avoirs et acomptes ajoutent leur part |
| — | 7.4, 8.1, 8.2 | Nouvelles |

### En v0.3 (Product Manager)

**Ce qui a changé en v0.3** (Product Manager, après le mandat, l'ADR-016 amendée et le PRD v0.3)

| Sujet | v0.2 | v0.3 | Source |
|---|---|---|---|
| Étiquettes du lot B | `[ATTEND COMPTABLE]`, `[ATTEND PO]` | `[CONTRE LE PROFIL : Pn ; Gn]` ; défauts annoncés cités | Mandat ; ADR-016 ; registre, « Défauts annoncés » |
| Points C1 à C9 | « Points du comptable » | **Points M1 à M9**, réponses sourcées | PRD v0.3 |
| Règle tenue partout | Aucune somme, aucun terme fiscal | Aucune valeur propre à un pays hors de son profil | Mandat ; ADR-016, point 8 |
| S0.2 | FIS1 « aucun terme d'argent ni de fiscalité » | **FIS1 redéfini** : lexical et structurel ici ; par le comportement dans `unit` et `integration` | ADR-016, point 8 |
| S0.11 | Briques communes, aucune opération sur une quantité | **Plus** `Monnaie`, `Montant`, `Taux` ; quantité strictement positive | ADR-016, point 4 ; défaut « ligne de devis » |
| S0.8, 1.2, 4.3 | Session de 12 heures | 30 jours glissants, révocable | Défaut O9 |
| 4.1 | Client exigé à l'écran en ligne ; zéro et désignation vide « à confirmer » | Brouillon sans client permis en ligne ; quantité nulle et désignation vide refusées | Défauts O10, « ligne de devis » |
| 4.3 | — | Aucun montant calculé ni montré hors réseau | G6 ; PRD NF-15 |
| Lot B | 25 stories en attente, critères « sous réserve » | Mêmes 25 stories, **critères écrits contre le profil** ; 6.4 et 6.5 deviennent l'avoir | PRD v0.3 |
| Stories nouvelles | | SP1 socle des profils, SP2 cœur homologable, SP3 émission ; 1.6 fermer son compte ; 6.8 registre des avoirs ; 6.9 facture d'acompte ; 6.10 avertissement de non-certification. **Numéros provisoires, non loties** | Architecture v0.5 ; PRD v0.3 |

### En v0.2 (Scrum Master, depuis la première passe)

| Sujet | Avant (version 0.1) | Maintenant | Source |
|---|---|---|---|
| Sprint 0 | « À écrire par le Scrum Master » | 14 stories de socle, découpées par provenance (kit, Carnet, neuf), ordonnées, plus la story 1.1 | Architecture 0.2, ADR-015 |
| 1.1 Créer son compte | Adresse et mot de passe d'un coup | **Réécrite** : adresse, lien reçu, mot de passe choisi à l'activation ; absorbe S3 | O3, ADR-005 |
| 4.3 Brouillon sans connexion | Pour un client déjà enregistré | **Réécrite** : devis **sans client**, rattaché au retour du réseau ; découpée en deux (S6 puis 4.3) | O1, N1, ADR-009 |
| 3.1 | Création simple | **Élargie** : création rejouable (jamais de doublon), même chemin en ligne et hors réseau | ADR-009 |
| 2.1, 3.3, 4.2 | Cas « modifié à deux endroits » exclu | **Élargies** : refus si la donnée a changé ailleurs, rien n'est écrasé | N2, ADR-009 |
| 2.1 | Portait le logo | Le logo en sort (story S4) | Architecture, S4 |
| 4.2 | | Porte aussi « rattacher un client à un brouillon qui n'en a pas » (S5 non retenue comme story) | O1 |
| 1.3 | Mot de passe oublié | Porte aussi « changer son mot de passe » depuis « Mon compte » (exigence FR-006 depuis le PRD v0.2) | PRD §8, FR-006 |
| 5.4, 5.5 | `[ATTEND PO : N4]`, `[ATTEND PO : N3]` | N4 et N3 sont répondues ; restent O6 pour 5.4, O4 et O5 pour 5.5, et T3 pour les deux en ligne | Registre |
| Code repris de Carnet | Bloqué par T10 | **Débloqué** : T10 tranchée (licence MIT). Fichier d'avis et règle « un commit par pièce » posés par S0.5, première story qui porte une pièce de Carnet | Registre, T10 |
| Stories ajoutées au lot A | | S1, S2, S4 (proposées par l'Architecte) ; S6 (découpe de 4.3 par le Scrum Master) | |
| Story ajoutée au lot B | | 4.10, qui isole la question O2 | Architecture, O2 |

**Stories proposées par l'Architecte (v0.2) : ce qui est retenu, et pourquoi**

| Proposition | Décision du Scrum Master | Raison |
|---|---|---|
| S1 — Choisir entre deux versions | **Retenue**, story à part | Un seul écran sert trois données (entreprise, fiche client, brouillon). Le loger dans 2.1, 3.3 ou 4.2 le ferait construire trois fois, ou cacherait son coût dans la première. |
| S2 — Fiche client sans connexion | **Retenue**, story à part | Décidée par N1 (exigence FR-024 depuis le PRD v0.2). Elle réutilise l'attente sur l'appareil posée par 4.3 : petite, mais elle a son propre parcours. |
| S3 — Confirmer son adresse | **Absorbée par 1.1** | Depuis O3, on n'entre pas sans avoir confirmé : ce n'est plus une story distincte. |
| S4 — Logo de l'entreprise | **Retenue**, story à part, en dernier | Seul dépôt de fichier de la tranche, seule pièce d'image portée de Carnet. Dans 2.1, il la ferait dépasser la taille L. Il ne sert qu'au premier document présentable. |
| S5 — Rattacher un client à un brouillon | **Non retenue comme story : critère de 4.2** | Rattacher, c'est modifier le client d'un brouillon : même écran, même opération, mêmes couches que 4.2. Une story à part n'ajouterait qu'un filtre de liste. Le parcours « sans réseau » (4.3) se termine par ce rattachement. |

## Vue d'ensemble

**84 stories, 9 lots, 15 sprints** *(v0.6 ; 77 en v0.5, 75 en v0.4)*. Tailles et tours sont des priors `[caler]`.

### Les lots

| Lot | Sprints | Stories | S / M / L | Jours | Tours |
|---|---|---|---|---|---|
| Lot 1 — Mon compte, mon entreprise, mes clients | 0, 1, 2 | 26 | 10 / 13 / 3 | 17,75 | 135 |
| Lot 2 — Je prépare et je chiffre un devis | 3, 4 | 13 | 1 / 8 / 4 | 10,5 | 90 |
| Lot 3 — Je travaille sans réseau, et je reprends mes prestations | 5 | 5 | 2 / 1 / 2 | 3,75 | 29 |
| Lot 4 — J'envoie mon devis, je le remets, je suis la réponse | 6, 7, 8 | 17 | 3 / 8 / 6 | 13,5 | 112 |
| Lot 5 — Je facture et j'encaisse | 9, 10 | 10 | 1 / 7 / 2 | 7,75 | 65 |
| Lot 6 — Je corrige une facture par un avoir, je donne le lien d'une facture | 11 | 5 | 1 / 2 / 2 | 4 | 35 |
| Lot 7 — Mes données m'appartiennent | 12 | 4 | 0 / 2 / 2 | 3,5 | 30 |
| Lot 8 — Prêt pour de vraies données (exploitation) | 13 | 3 | 2 / 1 / 0 | 1,75 | 13 |
| Lot 9 — Je demande un acompte | 14 | 1 | 0 / 0 / 1 | 1 | 8 |
| **Total** | 0 à 14 | **84** | 20 / 42 / 22 | **63,5** | **517** |

**Pourquoi l'épopée 5 avant l'épopée 6.** R10 (PRD § 3) peut changer l'ordre des épopées 5 et 6. Les trois positions possibles font toutes passer le devis, sa remise et son suivi **avant** la facture (« en amont » et « l'un puis l'autre » : épopées 1 à 5 et 7, puis 6, *v0.6* : hors de 5.7 et 7.5, qui portent sur des factures et suivent l'épopée 6 ; « à sa place » suppose l'homologation, hors de cette version). Cet ordre est donc celui que **toute** réponse à R10 garde : les lots 1 à 4 sont le service « en amont de la facture », complet. R10 décide seulement si les lots 5, 6 et 9 vont à de vrais utilisateurs, ou se réduisent (une exigence « suivre une facture faite ailleurs » serait alors à écrire par le PM). La fabrication n'attend pas.

**Pourquoi le sans-réseau après les prix.** Placée avant 4.4, la story 4.3 aurait été refaite par 4.4 pour ajouter les prix à l'écran hors réseau, et son critère « aucun montant hors réseau » se serait vérifié à vide. FC-3 (« les retrouver en ligne une seule fois **avec leurs montants** ») le demande d'ailleurs.

### Les sprints

| Sprint | Lot | Stories | S | M | L | Jours | Tours |
|---|---|---|---|---|---|---|---|
| Sprint 0 — Le socle, profils compris | 1 | 18 | 9 | 9 | 0 | 11,25 | 83 |
| Sprint 1 — Mon compte et mon entreprise | 1 | 4 | 1 | 1 | 2 | 3,25 | 26 |
| Sprint 2 — Mes clients, et eux seuls | 1 | 4 | 0 | 3 | 1 | 3,25 | 26 |
| Sprint 3 — Mes brouillons de devis, mes clients retrouvés, mon pays et mon régime | 2 | 7 | 1 | 3 | 3 | 5,75 | 48 |
| Sprint 4 — Prix, taxe, totaux, prélèvements | 2 | 6 | 0 | 5 | 1 | 4,75 | 42 |
| Sprint 5 — Sans réseau, et mes prestations habituelles | 3 | 5 | 2 | 1 | 2 | 3,75 | 29 |
| Sprint 6 — Envoyer un devis et suivre sa réponse | 4 | 6 | 1 | 3 | 2 | 4,75 | 41 |
| Sprint 7 — Le lien du client, l'accueil et le suivi des devis ; refaire un devis, retirer un client | 4 | 6 | 0 | 5 | 1 | 4,75 | 41 |
| Sprint 8 — Le document présentable et ses voies de remise | 4 | 5 | 2 | 0 | 3 | 4 | 30 |
| Sprint 9 — Préparer et émettre une facture | 5 | 5 | 1 | 2 | 2 | 4 | 34 |
| Sprint 10 — Rendre la facture, encaisser, voir ce qui reste dû | 5 | 5 | 0 | 5 | 0 | 3,75 | 31 |
| Sprint 11 — Avoirs, registre, lien d'une facture | 6 | 5 | 1 | 2 | 2 | 4 | 35 |
| Sprint 12 — Copie, export pour le comptable, fermeture, effacement à l'échéance | 7 | 4 | 0 | 2 | 2 | 3,5 | 30 |
| Sprint 13 — Part d'exploitation du profil, violation de données, documents d'un compte fermé | 8 | 3 | 2 | 1 | 0 | 1,75 | 13 |
| Sprint 14 — Facture d'acompte | 9 | 1 | 0 | 0 | 1 | 1 | 8 |

### Story par story, dans l'ordre de fabrication

| N° | Story | Lot | Sprint | Taille | Tours | Marques | Dépend de | Exigences |
|---|---|---|---|---|---|---|---|---|
| S0.1 | Poser le kit dans le dépôt et le voir vert à froid | 1 | 0 | S | 2 | T9/O8 | — | socle |
| S0.2 | Compléter le plancher : inventaire des composants, dépendances et licences, détection de secrets | 1 | 0 | S | 3 | — | S0.1 | NF-05 |
| S0.3 | Chiffrer la liaison avec la base, alléger les réponses, tenir un journal sans donnée personnelle | 1 | 0 | S | 4 | — | S0.1 | NF-02, NF-05, NF-08 |
| S0.4 | Ranger le code en quatre modules étanches, et poser la frontière du cœur homologable | 1 | 0 | S | 3 | — | S0.1 | socle |
| S0.5 | Dire les erreurs d'une seule façon, et dire si le service va bien | 1 | 0 | S | 4 | Carnet | S0.4 | NF-09 |
| S0.6 | Le contrat des échanges est produit par le code, et vérifié | 1 | 0 | M | 5 | Carnet | S0.5 | socle |
| S0.7 | Des pages légères, pensées pour le téléphone | 1 | 0 | M | 6 | Carnet | S0.6 | NF-01, NF-02, NF-08 |
| S0.8 | Le mécanisme d'identité : sessions, mots de passe, liens à usage unique, verrou | 1 | 0 | M | 6 | Carnet | S0.6 | NF-05 |
| S0.9 | Chaque donnée a un propriétaire, et la base le vérifie elle-même | 1 | 0 | M | 6 | Carnet | S0.8 | FR-004, NF-04 |
| S0.10 | La file des courriels du service | 1 | 0 | M | 5 | Carnet T3 | S0.9 | socle |
| S0.11 | Les briques communes du métier, montants compris | 1 | 0 | M | 5 | — | S0.4 | NF-15 |
| S0.12 | Rien n'est écrasé, rien n'est créé deux fois | 1 | 0 | S | 4 | — | S0.5, S0.6, S0.11 | NF-03, NF-14 |
| S0.13 | Le banc d'essai des parcours : un vrai navigateur, deux comptes, un réseau qu'on coupe | 1 | 0 | M | 7 | Carnet | S0.7, S0.8, S0.10 | NF-01, NF-08, NF-10 |
| S0.15 | Le profil d'un pays : lire, valider ; profil du Niger et fixture France | 1 | 0 | M | 7 | — | S0.4, S0.11 | NF-12 |
| S0.16 | La chaîne de calcul du socle, et la même suite sur deux profils | 1 | 0 | M | 5 | — | S0.15 | NF-12, NF-15 |
| S0.17 | Le cœur homologable a sa version et son empreinte | 1 | 0 | S | 3 | — | S0.4, S0.15 | socle |
| S0.18 | Garde FIS1 : aucune valeur propre à un pays hors d'un profil (contrôles lexical et structurel) | 1 | 0 | S | 4 | — | S0.2, S0.6, S0.11, S0.15 | NF-12 |
| S0.14 | Les mêmes contrôles sur le poste et sur la forge | 1 | 0 | S | 4 | Carnet, réel : T7 | S0.2, S0.13, S0.16, S0.17, S0.18 | NF-05 |
| 1.1 | Créer son compte | 1 | 1 | L | 8 | Carnet T3 | S0.8, S0.9, S0.10, S0.12, S0.13, S0.14 | FR-001 |
| 1.2 | Se connecter, se déconnecter, retrouver ses données | 1 | 1 | S | 4 | Carnet | 1.1 | FR-002 |
| 1.3 | Retrouver l'accès quand on a oublié son mot de passe, et en changer | 1 | 1 | M | 6 | Carnet T3 | 1.2 | FR-003, FR-006 |
| 2.1 | Décrire l'identité de son entreprise | 1 | 1 | L | 8 | — | 1.2, S0.9, S0.12 | FR-010 |
| 3.1 | Ajouter un client | 1 | 2 | L | 8 | — | 1.2, S0.9, S0.12 | FR-020, NF-13 |
| 3.2 | Retrouver et consulter ses clients | 1 | 2 | M | 6 | — | 3.1 | FR-021 |
| 1.4 | Chacun ne voit que ses données | 1 | 2 | M | 5 | — | 3.1, 3.2, 2.1 | FR-004, NF-04 |
| 3.3 | Modifier une fiche client | 1 | 2 | M | 7 | — | 3.2 | FR-022 |
| 4.1 | Préparer un brouillon de devis | 2 | 3 | L | 9 | — | 3.2, S0.11, S0.12 | FR-030, NF-08 |
| 4.2 | Reprendre, modifier, supprimer un brouillon, et lui rattacher un client | 2 | 3 | M | 7 | — | 4.1 | FR-031 |
| S1 | Choisir entre deux versions quand une donnée a changé ailleurs | 2 | 3 | M | 7 | — | 2.1, 3.3, 4.2 | FR-007, NF-14 |
| 3.5 | Chercher un client par son nom | 2 | 3 | L | 8 | FR-025 (PM) | 3.2, 4.2 | FR-025 |
| 3.6 | Créer un client depuis le brouillon de devis | 2 | 3 | S | 3 | — | 3.1, 4.2, S1, 3.5 | FR-026 |
| 7.1 | Accueil : reprendre là où j'en étais | 2 | 3 | M | 6 | — | 4.2, 2.1 | FR-060 |
| 2.2 | Choisir son pays et son régime, faire ses déclarations | 2 | 3 | L | 8 | — | S0.15, 2.1, 7.1 | FR-011, FR-060 |
| 2.4 | Déclarer ses identifiants et ses références bancaires | 2 | 4 | M | 7 | — | 2.2 | FR-011 |
| 3.4 | Renseigner les identifiants et les qualités d'un client | 2 | 4 | M | 7 | — | 2.4, 3.3 | FR-023 |
| 4.4 | Saisir les prix et les remises des lignes | 2 | 4 | L | 8 | N13 (PM) | S0.11, S0.15, 2.2, 4.2 | FR-033 |
| 4.5 | Indiquer le traitement de taxe d'une ligne | 2 | 4 | M | 7 | — | 2.2, 4.4 | FR-034, FR-070 |
| 4.6 | Voir les montants et les totaux d'un devis | 2 | 4 | M | 7 | — | S0.16, 4.4, 4.5 | FR-035, FR-070, NF-15 |
| 4.11 | Voir les prélèvements, le total dû et le net à payer d'un devis | 2 | 4 | M | 6 | — | 4.6, 3.4, 2.2 | FR-035, FR-071 |
| S6 | Ouvrir le service sans réseau | 3 | 5 | M | 5 | — | 7.1, S0.13 | FR-039, NF-02 |
| 4.3 | Préparer un brouillon de devis sans connexion | 3 | 5 | L | 8 | — | S6, 4.2, 7.1, 4.4, 4.6 | FR-032, NF-03, NF-15 |
| S2 | Créer une fiche client sans connexion | 3 | 5 | S | 4 | — | 4.3, 3.1 | FR-024, NF-03 |
| 4.10 | Se déconnecter alors qu'un élément n'est pas encore en ligne | 3 | 5 | S | 4 | — | 4.3, S2 | FR-008, NF-03 |
| 4.13 | Garder ses prestations habituelles et les ajouter à un brouillon | 3 | 5 | L | 8 | FR-081 (PM) | 4.3, 4.4, 4.5, 3.5 | FR-081 |
| S0.19 | L'émission : un document émis ne change plus et porte une référence sans trou | 4 | 6 | L | 8 | — | S0.9, S0.12, S0.15, S0.17 | NF-11, FR-036, FR-009, FR-027 |
| S0.20 | Ce qu'un profil interdit ne s'émet pas | 4 | 6 | S | 4 | — | S0.19, S0.16 | FR-070 |
| 2.3 | Voir, et régler si le profil le permet, la forme de ses numéros | 4 | 6 | M | 7 | — | 2.2, S0.19 | FR-012 |
| 4.7 | Envoyer un devis | 4 | 6 | L | 8 | — | S0.19, S0.20, 2.3, 2.4, 4.11 | FR-036, FR-011 |
| 4.8 | Suivre la réponse à un devis envoyé | 4 | 6 | M | 7 | — | 4.7 | FR-037 |
| 4.9 | Annuler un devis déjà envoyé | 4 | 6 | M | 7 | — | 4.8 | FR-038 |
| 5.5 | Le client consulte son devis par un lien | 4 | 7 | L | 8 | — | 4.8 | FR-044, FR-045 |
| 5.6 | Le client accepte ou refuse avec un code | 4 | 7 | M | 7 | T3 | 5.5, S0.10 | FR-044, FR-037 |
| 7.2 | Suivre ses documents émis et leurs états | 4 | 7 | M | 6 | — | 4.8 | FR-061 |
| 7.4 | Accueil : ce qui attend une action, et les documents récents | 4 | 7 | M | 6 | — | 4.8, 7.1 | FR-060 |
| 4.12 | Refaire un devis à partir d'un ancien | 4 | 7 | M | 7 | FR-080 (PM) | 4.2, 4.5, 4.6, 4.7 | FR-080 |
| 3.7 | Retirer un client : l'archiver ou le supprimer | 4 | 7 | M | 7 | réel : R22 ; FR-027 (PM) | 3.3, 3.5, 4.2, S0.19, 4.7 | FR-027, FR-025 |
| S4 | Ajouter le logo de son entreprise, figé sur chaque document émis | 4 | 8 | L | 8 | Carnet | 2.1, S0.19 | FR-010 |
| 5.1 | Obtenir un devis présentable | 4 | 8 | L | 8 | T13 | 4.7, S0.20, S4 | FR-040 |
| 5.2 | Imprimer un document | 4 | 8 | S | 2 | — | 5.1 | FR-041 |
| 5.3 | Obtenir un fichier à envoyer soi-même | 4 | 8 | S | 3 | — | 5.1 | FR-042 |
| 5.4 | Envoyer un document par courriel depuis le service, fichier joint | 4 | 8 | L | 9 | T3 ; N14 (PM) | 5.1, 5.3, S0.10 | FR-043 |
| 6.2 | Préparer une facture sans devis | 5 | 9 | L | 8 | réel : R10 | 4.6, 4.11, 3.5, 3.6, 3.7, 4.13 | FR-051, FR-025, FR-026, FR-027, FR-081 |
| 6.1 | Transformer un devis accepté en facture | 5 | 9 | M | 7 | réel : R10 | 6.2, 4.8 | FR-050 |
| 6.10 | Avertir et marquer tant que le dispositif n'est pas raccordé | 5 | 9 | L | 9 | réel : R10 | S0.15, S0.19 | FR-072 |
| 6.14 | Ne jamais se dire certifié : les termes interdits refusés partout où le service écrit | 5 | 9 | S | 3 | réel : R10 | 6.10, S0.18 | FR-072 |
| 6.3 | Émettre une facture | 5 | 9 | M | 7 | réel : R10 | 6.10, 6.14, 6.2, 6.1, S0.20 | FR-052, FR-070 |
| 6.11 | Rendre une facture présentable, et la remettre par les mêmes voies qu'un devis | 5 | 10 | M | 5 | réel : R10 | 5.1, 5.2, 5.3, 5.4, 6.3, 6.10 | FR-040, FR-041, FR-042, FR-043, FR-072 |
| 6.6 | Enregistrer un paiement reçu | 5 | 10 | M | 7 | réel : R10 | 6.3 | FR-055, NF-11 |
| 6.13 | Le droit sur l'encaissement né d'un paiement | 5 | 10 | M | 6 | réel : R10 | 6.6 | FR-055, FR-071 |
| 6.7 | Voir si une facture est payée | 5 | 10 | M | 7 | réel : R10 ; N12 (PM) | 6.6, 7.2, 7.4 | FR-056, FR-071, FR-060, FR-061 |
| 7.3 | Voir les sommes en jeu | 5 | 10 | M | 6 | réel : R10 ; N12 (PM) | 6.7 | FR-062 |
| 6.5 | Corriger une facture émise par un avoir | 6 | 11 | L | 9 | réel : R10 ; N12 (PM) | 6.3, 6.11, 6.7 | FR-054, FR-061, NF-13, FR-040, FR-072 |
| 6.12 | Plafonner l'avoir par traitement de taxe et par prélèvement | 6 | 11 | S | 4 | réel : R10 | 6.5 | FR-054 |
| 6.4 | Annuler une facture émise, par un avoir total | 6 | 11 | M | 7 | réel : R10 | 6.5 | FR-053 |
| 6.8 | Tenir le registre des avoirs | 6 | 11 | M | 6 | réel : R10 | 6.5, 5.1 | FR-058 |
| 5.7 | Le client consulte et télécharge sa facture par un lien | 6 | 11 | L | 9 | réel : R10, R20 ; FR-045 (PM) | 5.5, 5.4, 6.11, 6.5, 6.4 | FR-045, FR-072 |
| 1.5 | Récupérer une copie structurée de ses données | 7 | 12 | M | 7 | — | S0.19, 5.1, 3.7, 4.13 | FR-005, NF-13 |
| 7.5 | Exporter les factures d'une période pour son comptable | 7 | 12 | L | 9 | réel : R10, R21 ; FR-063 (PM) | 1.5, 6.11, 6.7, 6.5 | FR-063 |
| 1.6 | Fermer son compte ; les documents émis restent conservés | 7 | 12 | L | 9 | réel : R17, R19 | 1.5, 5.7 | FR-009, FR-027, FR-045 |
| 1.7 | Les documents d'un compte fermé s'effacent à leur échéance, et pas avant | 7 | 12 | M | 5 | réel : R19 ; irréversible | 1.6 | FR-009, NF-11 |
| S0.21 | La part d'exploitation du profil, hors du cœur : le délai d'avertissement d'une violation | 8 | 13 | S | 4 | — | S0.15, S0.17, S0.18 | NF-12, NF-16 |
| 8.1 | Dire quels comptes une violation touche, et prévenir chacun | 8 | 13 | M | 5 | T3, réel : R11, T7, R17 | S0.9, S0.10, S0.21, 1.6 | NF-16 |
| 8.2 | Extraire les documents conservés d'un compte fermé, avec trace | 8 | 13 | S | 4 | réel : R18, R17 | 1.6, 1.5, 1.7 | FR-009 |
| 6.9 | Émettre une facture d'acompte | 9 | 14 | L | 8 | réel : R10 réel : R8 | 6.3, 6.5, 6.11, 6.7, 5.7, 7.5 | FR-057, FR-040, FR-072, FR-045, FR-063 |

### Ordre du Sprint 0

```
S0.1 kit vert ──┬─ S0.2 plancher ─────────────────────────────────────────────┐
                ├─ S0.3 liaison chiffrée, journal                             │
                └─ S0.4 crates + frontière du cœur ─┬─ S0.5 erreurs ─ S0.6 contrat ─┬─ S0.7 pages
                                                    │                │             └─ S0.8 identité ─ S0.9 cloisonnement ─ S0.10 courriels
                                                    └─ S0.11 briques et montants ─┼─ S0.12 versions, créations rejouables
                                                                     │            │
                                                                     └─ S0.15 profils ─┬─ S0.16 chaîne de calcul, suite commune
                                                                                       ├─ S0.17 version et empreinte du cœur (HOM1)
                                                       S0.2 + S0.6 + S0.11 + S0.15 ───┴─ S0.18 FIS1 lexical et structurel
                               S0.7 + S0.8 + S0.10 ─ S0.13 banc des parcours ─ ◆ démonstration au PO (v0.5, S7)
     S0.2 + S0.13 + S0.16 + S0.17 + S0.18 ─ S0.14 mêmes contrôles sur le poste et la forge   (ferme le Sprint 0)
```

**Calage** : S0.1 à S0.4 donnent les premières mesures. Si le nombre réel de tours s'écarte du prior de plus d'un tiers, tout le tableau est recalculé avant de poursuivre.

## Traçabilité : exigence → story

Chaque exigence du PRD v0.5 (54 fonctionnelles, 16 non fonctionnelles, comme au PRD v0.4.1 ; v0.5 : PRD v0.3, 47 et 16) est couverte, ou dite hors périmètre avec sa raison. Les stories sont citées dans l'ordre de fabrication ; chacune nomme dans son titre la part de l'exigence qu'elle porte. *(v0.5)* : FR-009 (S0.19 : structure de la conservation), FR-040 et FR-072 (6.5, 6.9 : avoir et facture d'acompte rendus ; 6.14 : termes interdits), NF-11 (1.7 : seul chemin de suppression), NF-12 et NF-16 (S0.21 : part d'exploitation, E1). *(v0.6)* : les sept exigences nouvelles ; FR-025, FR-026, FR-027 et FR-081 ont leur part « brouillon de facture » dans 6.2 ; FR-027 a sa colonne dans S0.19 et sa part « fermeture » dans 1.6 ; FR-045 sa table dans 5.5 et son cas « compte fermé » dans 1.6 ; FR-045 et FR-063 leur cas « facture d'acompte » dans 6.9 ; FR-072, la page du lien d'une facture (5.7).

| Exigence | Stories, dans l'ordre de fabrication | Lot de la première |
|---|---|---|
| FR-001 | 1.1 | 1 |
| FR-002 | 1.2 | 1 |
| FR-003 | 1.3 | 1 |
| FR-004 | S0.9, 1.4 | 1 |
| FR-005 | 1.5 | 7 |
| FR-006 | 1.3 | 1 |
| FR-007 | S1 | 2 |
| FR-008 | 4.10 | 3 |
| FR-009 | S0.19, 1.6, 1.7, 8.2 | 4 |
| FR-010 | 2.1, S4 | 1 |
| FR-011 | 2.2, 2.4, 4.7 | 2 |
| FR-012 | 2.3 | 4 |
| FR-020 | 3.1 | 1 |
| FR-021 | 3.2 | 1 |
| FR-022 | 3.3 | 1 |
| FR-023 | 3.4 | 2 |
| FR-024 | S2 | 3 |
| FR-025 | 3.5, 3.7 (client archivé), 6.2 (brouillon de facture) | 2 |
| FR-026 | 3.6, 6.2 (brouillon de facture) | 2 |
| FR-027 | S0.19 (colonne `client`), 3.7, 6.2 (brouillon de facture), 1.6 (fiche archivée effacée à la fermeture) | 4 |
| FR-030 | 4.1 | 2 |
| FR-031 | 4.2 | 2 |
| FR-032 | 4.3 | 3 |
| FR-033 | 4.4 | 2 |
| FR-034 | 4.5 | 2 |
| FR-035 | 4.6, 4.11 | 2 |
| FR-036 | S0.19, 4.7 | 4 |
| FR-037 | 4.8, 5.6 | 4 |
| FR-038 | 4.9 | 4 |
| FR-039 | S6 | 3 |
| FR-040 | 5.1, 6.11, 6.5, 6.9 | 4 |
| FR-041 | 5.2, 6.11 | 4 |
| FR-042 | 5.3, 6.11 | 4 |
| FR-043 | 5.4, 6.11 | 4 |
| FR-044 | 5.5, 5.6 | 4 |
| FR-045 | 5.5 (table `lien_document`), 5.7, 1.6 (compte fermé), 6.9 (facture d'acompte) | 4 |
| FR-050 | 6.1 | 5 |
| FR-051 | 6.2 | 5 |
| FR-052 | 6.3 | 5 |
| FR-053 | 6.4 | 6 |
| FR-054 | 6.5, 6.12 | 6 |
| FR-055 | 6.6, 6.13 | 5 |
| FR-056 | 6.7 | 5 |
| FR-057 | 6.9 | 9 |
| FR-058 | 6.8 | 6 |
| FR-060 | 7.1, 2.2, 7.4, 6.7 | 2 |
| FR-061 | 7.2, 6.7, 6.5 | 4 |
| FR-062 | 7.3 | 5 |
| FR-063 | 7.5, 6.9 (facture d'acompte) | 7 |
| FR-070 | 4.5, 4.6, S0.20, 6.3 | 2 |
| FR-071 | 4.11, 6.13, 6.7 | 2 |
| FR-072 | 6.10, 6.14, 6.11, 6.5, 5.7, 6.9 | 5 |
| FR-080 | 4.12 | 4 |
| FR-081 | 4.13, 6.2 (brouillon de facture) | 3 |
| NF-01 | S0.7, S0.13 | 1 |
| NF-02 | S0.3, S0.7, S6 | 1 |
| NF-03 | S0.12, 4.3, S2, 4.10 | 1 |
| NF-04 | S0.9, 1.4 | 1 |
| NF-05 | S0.2, S0.3, S0.8, S0.14 | 1 |
| NF-06 | **hors du backlog** : sauvegarde : dépend de la cible (T4), plateforme ; ITIL | — |
| NF-07 | **hors du backlog** : disponibilité : dépend de la cible (T4), plateforme ; ITIL | — |
| NF-08 | S0.3, S0.7, S0.13, 4.1 | 1 |
| NF-09 | S0.5 | 1 |
| NF-10 | S0.13 | 1 |
| NF-11 | S0.19, 6.6, 1.7 | 4 |
| NF-12 | S0.15, S0.16, S0.18, S0.21 | 1 |
| NF-13 | 3.1, 6.5, 1.5 | 1 |
| NF-14 | S0.12, S1 | 1 |
| NF-15 | S0.11, S0.16, 4.6, 4.3 | 1 |
| NF-16 | S0.21, 8.1 | 8 |

**Hors du backlog, et pourquoi** :

- **NF-06** (sauvegarde) et **NF-07** (disponibilité) : elles dépendent de la cible (T4) et de la plateforme, pas du code. Elles entreront avec la cible, comme stories ITIL du lot 8 ; aucune n'est écrite tant que la cible n'est pas connue.
- **NF-12, mesure c** (valeurs validées par un comptable) et **NF-13, mesure c** (formalité accomplie, pièce C3) : pièces de l'arbitrage « données réelles », pas des stories.
- **NF-16, mesure c** (procédure et registre des violations) : un écrit du plan de gestion des vulnérabilités (`05-plan-vulnerabilites.md`, responsable T7). 8.1 en livre la capacité et l'exercice.
- *(v0.6)* Les défauts N6, N7, Q12 et le lien d'une facture (N10) sont écrits au PRD v0.4 (FR-025 à FR-027, FR-080, FR-081 ; FR-063 ; FR-045) et lotis ci-dessus. Plus aucun défaut retenu n'est hors du backlog.

## Lot 1 — Mon compte, mon entreprise, mes clients

**Ce que le professionnel a à la fin** : il crée son compte depuis son téléphone, décrit son entreprise, tient son fichier clients, et personne d'autre ne voit ses données. Rien de chiffré encore. Le Sprint 0, qui ouvre ce lot, ne se voit pas pour l'utilisateur : c'est la capacité de fabriquer la suite sans régresser.

### Sprint 0 — Le socle, profils compris

**Ce que le PO voit à la fin** : le tableau des gates du registre, tous verts sur un clone neuf ; le banc des parcours qui joue, compare et filme une page du gabarit à 360 px ; la suite commune de calcul verte sur le profil du Niger et sur la fixture France, exemple officiel compris ; le premier rapport HOM1. **Ce qui peut commencer** : rien avant le rangement du prototype (T9/O8), fait en local sous le mandat ; ensuite plus rien, dans ce sprint, n'attend un humain.

**Point de démonstration au PO, en cours de sprint** *(v0.5, correction S7)* : **après S0.13**, le PO voit le banc des parcours jouer, comparer et filmer une page du gabarit à 360 px, et le tableau des gates verts sur un clone neuf. Ce n'est pas une story : c'est une preuve visible au milieu d'un sprint de onze jours. Les mesures de S0.1 à S0.4 (calage) y sont présentées.

*18 stories, 11,25 jours, 83 tours. Ordre : S0.1 → S0.2 → S0.3 → S0.4 → S0.5 → S0.6 → S0.7 → S0.8 → S0.9 → S0.10 → S0.11 → S0.12 → S0.13 → ◆ démonstration au PO → S0.15 → S0.16 → S0.17 → S0.18 → S0.14.*

#### Story S0.1 — Poser le kit dans le dépôt et le voir vert à froid · `[ATTEND T9/O8]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** superviseur **je veux** qu'un clone neuf du dépôt, avec une seule commande, passe tous les contrôles du kit **afin de** partir d'une base saine avant d'y ajouter quoi que ce soit.
- **Provenance** : `foyer/kit-actix` (licence MIT), instancié tel quel ; rien de Carnet.
- **Critères Gherkin** : `Étant donné` le rangement validé par Gilles Maury (ADR-004 ; en local sous le mandat) `Quand` le prototype est étiqueté puis déplacé dans `prototype/` et que le kit est instancié à la racine `Alors` `bash harness/ci.sh` passe dans le conteneur, sur un clone neuf, sans rien installer sur le poste. · `Étant donné` le kit instancié `Quand` on cherche ses noms d'exemple dans le dépôt, hors `prototype/` `Alors` il n'en reste aucun, et les variables d'environnement portent le préfixe du projet. · `Étant donné` le dépôt `Quand` un agent lit `AGENTS.md` `Alors` il y trouve, pour chaque gate, une commande qui marche dans le conteneur, et son code de sortie.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — clone neuf, une commande, tous les gates du kit verts, gate `deploiement` (répétition locale) compris.
  - `@negative` — une variable d'environnement obligatoire manque : le programme refuse de démarrer et nomme la variable.
  - `@edge` — la commande relancée deux fois de suite donne le même résultat ; les gates ne lisent ni ne construisent `prototype/`.
  - `@security` — aucun secret dans le dépôt instancié (contrôle G1 du kit) ; les fichiers d'exemple de configuration ne portent aucune valeur réelle.
- **Couches, dans l'ordre** : H seulement (dépôt, harnais, `AGENTS.md`).
- **Étapes (tours)** : H, H → 2
- **Taille** : S (0,5 j)
- **Dépend de** : T9/O8 (ADR-004). Le déplacement du prototype est un commit validé par un humain, avant l'instanciation ; il se fait en local, la poussée attend l'accord du porteur du projet.

#### Story S0.2 — Compléter le plancher : inventaire des composants, dépendances et licences, détection de secrets *(redimensionnée en v0.4)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** superviseur **je veux** que le plancher produise l'inventaire des composants et le rapport des dépendances et des licences, et qu'il refuse tout secret dans le dépôt **afin de** tenir sur preuve le niveau Essential.
- **Provenance** : neuf, sur le plancher du kit. Le plancher de Carnet n'est pas utilisé ici.
- **Critères Gherkin** : `Étant donné` le dépôt `Quand` le plancher tourne `Alors` il produit un inventaire des composants au format CycloneDX (Rust et npm), un rapport d'analyse des dépendances et un rapport des licences, chacun nommant le commit, la date et la version de l'outil. · `Étant donné` un secret d'essai posé dans un fichier `Quand` le plancher tourne `Alors` il échoue et nomme le fichier ; si l'outil de détection manque, il échoue aussi.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — dépôt propre : plancher vert, trois rapports produits.
  - `@negative` — secret d'essai dans un fichier source, puis dans un fichier de configuration d'exemple : deux échecs nommés.
  - `@edge` — plancher relancé deux fois sur le même commit : mêmes rapports ; dépôt sans dépendance npm encore : rapport vide, mais produit et daté.
  - `@security` — détecteur absent : échec, jamais un succès silencieux ; les rapports ne contiennent aucune valeur de secret.
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (inventaire des composants), H (dépendances et licences), H (secrets) → 3
- **Taille** : S (0,5 j)
- **Dépend de** : S0.1.
- **Hors de la story** *(v0.4)* : le gate FIS1. Son lexique se tire des profils, qui n'existent qu'avec S0.15 : ses contrôles lexical et structurel sont la story **S0.18** ; son contrôle par le comportement est dans **S0.16**. La v0.3 laissait le choix d'un lexique d'amorce tenu à la main : il n'est pas retenu, il ferait écrire deux fois le même contrôle.

#### Story S0.3 — Chiffrer la liaison avec la base, alléger les réponses, tenir un journal sans donnée personnelle
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** que mes données ne circulent jamais en clair et que les pages pèsent le moins possible **afin de** confier mes données au service et de l'utiliser sur un réseau lent.
- **Provenance** : neuf (liaison chiffrée, manque K6 ; compression, manque K5 ; journal) et kit (en-têtes de sécurité, conservés).
- **Critères Gherkin** : `Étant donné` une base qui exige une liaison chiffrée `Quand` le service démarre `Alors` il s'y connecte ; `Étant donné` une configuration qui demande une liaison chiffrée et une base qui la refuse `Alors` le service refuse de démarrer et le dit. · `Étant donné` une réponse du service `Quand` le navigateur accepte la compression `Alors` la réponse est compressée, et elle porte les en-têtes de sécurité du kit. · `Étant donné` une requête qui porte une adresse électronique, un mot de passe ou un lien `Quand` elle est traitée, réussie ou refusée `Alors` le journal ne contient aucune de ces valeurs.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — démarrage sur une base chiffrée ; réponse compressée avec ses en-têtes.
  - `@negative` — base qui refuse le chiffrement alors qu'il est exigé : refus de démarrer, nommé.
  - `@edge` — navigateur sans compression : réponse lisible quand même ; réponse très petite ; gate `integration` rejoué sur la liaison chiffrée.
  - `@security` — aucun en-tête de sécurité du kit perdu ; journal sans adresse, sans corps de requête, sans jeton ; certificat de la base non reconnu : refus.
- **Couches, dans l'ordre** : Ad (persistance, HTTP), H.
- **Étapes (tours)** : Ad (liaison chiffrée), Ad (compression et en-têtes), Ad (journal), +1 → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.1.

#### Story S0.4 — Ranger le code en quatre modules étanches, et poser la frontière du cœur homologable *(v0.4 : absorbe la première moitié de l'ancienne SP2)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** superviseur **je veux** que le métier, les cas d'usage, les adaptateurs et le HTTP soient quatre modules séparés, dont les dépendances sont vérifiées par un contrôle, et que le cœur homologable ait ses propres crates, qui ne dépendent de rien du reste, **afin que** la règle « le métier ne connaît rien » ne puisse pas être contournée par inadvertance.
- **Provenance** : découpage et noms **sur le modèle** de Carnet (`domaine/`, `application/`, `adaptateurs/`, `http/`), écrits à neuf à partir du kit : aucun fichier de Carnet n'est copié ici. Le contrôle H1 existe déjà dans le kit. La frontière du cœur est neuve (ADR-016, point 6 bis ; architecture v0.5, Couche 1).
- **Critères Gherkin** : `Étant donné` le kit instancié `Quand` il est découpé en quatre crates `Alors` tous les gates restent verts. · `Étant donné` le découpage `Quand` le domaine ou l'application tente de dépendre d'un adaptateur ou d'Actix `Alors` `verify` échoue. · `Étant donné` les crates du cœur homologable, vides au départ `Quand` l'une d'elles tente de dépendre d'une crate hors du cœur `Alors` `verify` échoue.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — gates verts après découpage.
  - `@negative` — dépendance interdite ajoutée à l'essai : `verify` échoue ; crate du cœur qui dépend d'une crate hors du cœur : `verify` échoue.
  - `@edge` — dépendance interdite ajoutée par un chemin indirect : refusée aussi.
  - `@security` — le domaine ne tire aucune bibliothèque externe (bibliothèque standard seule).
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (découpage en quatre crates), H (crates du cœur homologable, vides), H (contrôle des dépendances : métier pur, cœur qui ne dépend de rien du reste) → 3
- **Taille** : S (0,5 j)
- **Dépend de** : S0.1.

#### Story S0.5 — Dire les erreurs d'une seule façon, et dire si le service va bien · `[PIÈCES DE CARNET]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** qu'une erreur me dise en français clair ce qui ne va pas **afin de** savoir quoi faire, sans jamais lire un message technique.
- **Provenance** : Carnet, `http-a/src/erreurs.rs` (enveloppe unique) et `http-a/src/sante.rs`, repris tels quels. **C'est la première story qui porte une pièce de Carnet : elle pose le fichier d'avis et la règle de provenance** (registre, T10).
- **Critères Gherkin** : `Étant donné` une erreur d'application `Quand` elle est renvoyée `Alors` elle porte un code stable, un message en français, et le code HTTP prévu par l'architecture (validation 400, non identifié 401, introuvable 404, conflit 409, trop d'essais 429, indisponible 503, autre 500 sans détail). · `Étant donné` le service et sa base `Quand` on appelle la route de santé `Alors` elle dit si le programme et la base répondent. · `Étant donné` la première pièce reprise de Carnet `Quand` elle est committée `Alors` un fichier d'avis existe à la racine du dépôt, avec le texte de la licence MIT, la mention « © Gilles Maury » et la liste des pièces reprises (fichier d'origine, commit d'origine de Carnet). · `Étant donné` une pièce reprise de Carnet `Quand` elle entre dans le dépôt `Alors` elle a son propre commit, dont le message cite le fichier et le commit source de Carnet, et elle figure dans la liste du fichier d'avis.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — chaque erreur d'application traduite dans son code ; santé verte.
  - `@negative` — base arrêtée : santé rouge et réponse 503 ailleurs.
  - `@edge` — plusieurs erreurs de validation à la fois : toutes listées ; corps trop gros ou type annoncé inattendu : refus avant tout travail ; fichier d'avis présent mais liste vide : `verify` échoue.
  - `@security` — une erreur interne ne montre ni requête SQL, ni chemin de fichier, ni pile d'appels ; la route de santé ne révèle ni version ni configuration.
- **Couches, dans l'ordre** : A, Ad (HTTP), H (fichier d'avis et son contrôle).
- **Étapes (tours)** : H (fichier d'avis et contrôle de la liste), A (erreurs), Ad (traduction), Ad (santé) → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.4.
- **À noter** : le dépôt de Devis-Factures ne porte lui-même aucune licence ; c'est la question O11, pour Gilles Maury depuis le mandat (seul décideur), et une pièce de l'arbitrage « données réelles ». Le fichier d'avis ne la tranche pas : il ne couvre que les pièces reprises.

#### Story S0.6 — Le contrat des échanges est produit par le code, et vérifié · `[PIÈCES DE CARNET]`
- **Epic** : 0 — Socle · Must · **non optionnelle** (persona, `foyer/skills/contrat-api.md`)
- **Place** : Lot 1 ; Sprint 0
- **En tant que** superviseur **je veux** que la description des échanges entre les écrans et le service soit tirée du code, et que les écrans n'appellent le service que par un client tiré de cette description **afin qu'**un écran ne puisse jamais être en désaccord avec le service sans qu'un gate le dise.
- **Provenance** : Carnet, `http-a/src/{catalogue,openapi}.rs`, `http-a/src/bin/openapi.rs`, `harness/contrat.sh`, fin de `http-a/tests/contrat.rs`, `frontend/src/client.ts`. Le générateur maison du kit n'est pas repris.
- **Critères Gherkin** : `Étant donné` une route sans annotation `Quand` on compile `Alors` la compilation échoue. · `Étant donné` le code `Quand` le gate `contrat` tourne `Alors` il régénère `openapi/api.json` et le client, les compare à ceux du dépôt, et échoue au moindre écart. · `Étant donné` un code de réponse déclaré dans la spec `Quand` le gate tourne `Alors` un scénario joué le produit. · `Étant donné` une entrée qui porte un champ inconnu `Quand` elle arrive `Alors` elle est refusée (400).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — spec et client à jour : gate vert.
  - `@negative` — spec modifiée à la main ; route sans annotation ; code déclaré sans scénario : trois échecs.
  - `@edge` — route retirée du code mais restée dans la spec ; exemple non conforme à son schéma.
  - `@security` — champ inconnu refusé, **y compris un champ « propriétaire »** ; aucune adresse d'API écrite à la main dans les écrans (`verify`).
- **Couches, dans l'ordre** : Ad (HTTP), C, F1.
- **Étapes (tours)** : Ad (désérialisation stricte), C (annotation et catalogue), C (programme d'export), F1 (client généré, fichier unique d'accès), H (gate et tests de contrat) → 5
- **Taille** : M (0,75 j)
- **Dépend de** : S0.5.

#### Story S0.7 — Des pages légères, pensées pour le téléphone · `[PIÈCES DE CARNET]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** des pages qui s'affichent vite, sans défilement de côté, avec une barre de navigation en bas de l'écran **afin d'**utiliser le service d'une main sur mon téléphone.
- **Provenance** : Carnet, `frontend/astro.config.mjs` (pages statiques, politique de sécurité du contenu par empreintes), `frontend/src/layouts/Gabarit.astro`, adaptés ; navigation de téléphone à 360 px **neuve** ; styles repris à la main des écrans du prototype (référence visuelle, ADR-004).
- **Critères Gherkin** : `Étant donné` une page du service `Quand` elle s'ouvre à 360 px de large `Alors` il n'y a aucun défilement horizontal, les zones tactiles font au moins 44 px, et la navigation est une barre basse. · `Étant donné` une page `Quand` elle est servie `Alors` elle vient de la même origine que le service, avec sa politique de sécurité du contenu, et ne charge rien d'un autre site. · `Étant donné` les textes d'une page `Quand` on les cherche `Alors` ils sont dans un catalogue par domaine, pas dans le balisage.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — page gabarit rendue à 360 px, golden pris.
  - `@negative` — page inconnue : page « introuvable » en français, pas une erreur brute.
  - `@edge` — largeur plus petite que 360 px ; texte très long dans la barre ; taille de texte agrandie par l'utilisateur.
  - `@security` — script ou style ajouté sans empreinte : bloqué par la politique de sécurité du contenu ; insertion de HTML brut dans un îlot : refusée par `verify` ; affichage dans un cadre interdit.
- **Couches, dans l'ordre** : Ad (service des pages), F2.
- **Étapes (tours)** : Ad (pages servies par l'application), F2 (configuration et politique de sécurité du contenu), F2 (gabarit et catalogue de textes), F2 (navigation à 360 px), H (contrôles `verify` du front), +1 → 6
- **Taille** : M (0,75 j)
- **Dépend de** : S0.6.

#### Story S0.8 — Le mécanisme d'identité : sessions, mots de passe, liens à usage unique, verrou · `[PIÈCES DE CARNET]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** que le service sache de façon sûre qui je suis **afin que** mes données ne soient ouvertes qu'à moi.
- **Provenance** : Carnet, `http-a/src/auth.rs`, `application/src/identite.rs`, `adaptateurs/src/{compte,jetons,crypto}.rs`, **réduits** (sans établissement, invitation, rôle, second facteur, jeton de service) ; migrations écrites à neuf (`compte`, `session`, `jeton_lien`), celles de Carnet servant de modèle (ADR-015, point 1.4). Aucun écran : les écrans viennent avec 1.1, 1.2, 1.3.
- **Critères Gherkin** : `Étant donné` un compte actif `Quand` on ouvre une session avec la bonne adresse et le bon mot de passe `Alors` un cookie de session est posé (inaccessible aux scripts, réservé à la liaison chiffrée et au site), et la réponse porte un champ d'état. · `Étant donné` une session `Quand` une requête qui écrit n'a pas recopié le jeton anti-falsification `Alors` elle est refusée. · `Étant donné` 5 échecs de connexion sur un compte `Quand` on réessaie `Alors` le compte est verrouillé, de plus en plus longtemps, et le verrou survit à un arrêt du programme. · `Étant donné` une route protégée `Quand` l'appelant n'a pas de session `Alors` il reçoit 401, quel que soit le corps envoyé. · `Étant donné` une session fermée `Quand` son cookie est rejoué `Alors` il est refusé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — ouvrir, lire, fermer une session ; lien à usage unique créé puis consommé.
  - `@negative` — mauvais mot de passe ; adresse inconnue ; mot de passe de moins de 12 ou de plus de 128 caractères ; lien inconnu, expiré, déjà utilisé.
  - `@edge` — deux sessions du même compte ; session arrivée à échéance ; deux connexions au même instant sur un compte au bord du verrou ; arrêt et redémarrage du programme : sessions et verrous intacts.
  - `@security` — réponse identique que le compte existe ou non, verrouillé ou non, avec une vérification factice quand il n'existe pas ; seules les empreintes des secrets sont en base ; aucune écriture par GET ; aucun compte créé par une migration ; l'identité vient de la session seule, jamais du corps ni de l'adresse ; **aucun reste de rôle, d'invitation ou de second facteur** dans le code porté.
- **Couches, dans l'ordre** : D (`identite`), A, Ad (persistance, hachage, aléa, horloge ; HTTP), C.
- **Étapes (tours)** : D, A, Ad (persistance et hachage), Ad (session et anti-falsification), C, +1 → 6
- **Taille** : M (0,75 j)
- **Dépend de** : S0.6. La durée de session est un réglage : 30 jours glissants, révocable (défaut O9). L'échéance est repoussée à l'usage (architecture v0.5).

#### Story S0.9 — Chaque donnée a un propriétaire, et la base le vérifie elle-même · `[PIÈCES DE CARNET]` · FR-004, NF-04 (part « barrière en base », v0.6.2)
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** que la base elle-même refuse de montrer mes données à un autre compte, même si le code se trompe **afin d'**avoir deux barrières entre mes données et les autres.
- **Provenance** : Carnet, `adaptateurs/src/{tenant,persistance}.rs`, `adaptateurs/tests/isolation.rs`, `harness/integration-sans-role.sh`, **transposés** de l'établissement au compte ; politiques écrites à neuf sur le modèle de la migration `0003_rls`.
- **Critères Gherkin** : `Étant donné` une table métier `Quand` elle n'a pas la colonne du propriétaire, sa clé étrangère et sa politique forcée `Alors` le gate PRO1 échoue. · `Étant donné` deux comptes A et B `Quand` un accès est fait dans la transaction de A `Alors` aucune ligne de B n'est lue ni écrite, dans le mode « par rôle » comme dans le mode « sans rôle ». · `Étant donné` une transaction sans compte posé `Quand` elle lit une table métier `Alors` aucune ligne ne passe. · `Étant donné` un login de base trop puissant (superutilisateur, ou qui contourne la sécurité par ligne) `Quand` le service démarre `Alors` il refuse de démarrer.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — A lit et écrit ses lignes dans les deux modes.
  - `@negative` — table d'essai sans politique : PRO1 échoue ; table d'essai globale non déclarée dans la liste : PRO1 échoue.
  - `@edge` — même identifiant chez A et chez B ; transaction abandonnée puis connexion réutilisée par B : rien de A ne reste posé.
  - `@security` — lecture, modification et suppression croisées par appel direct du port : refusées dans les deux modes ; liste des tables globales écrite avec la raison de chacune (`compte`, `session`, `jeton_lien`) ; les accès hors propriétaire (connexion, inscription, envoi des courriels) sont énumérés.
- **Couches, dans l'ordre** : Ad (persistance), H.
- **Étapes (tours)** : Ad (transaction du propriétaire), H (politique modèle et gate PRO1), Ad (mode par rôle), H (mode sans rôle et son gate), Ad (garde au démarrage), +1 → 6
- **Taille** : M (0,75 j)
- **Dépend de** : S0.8.
- **Limite connue, hors de la story** : une requête qui oublierait la transaction du propriétaire verrait tout (question T12, à fermer avant des données réelles).
- **À noter** *(v0.4, complété en v0.5)* : la liste des accès hors propriétaire s'allonge avec 1.6 (fermeture : tables globales `compte`, `session`, `jeton_lien`, dans la transaction de fermeture), 1.7 (tâche d'effacement à l'échéance ; table globale `journal_effacement`), 8.1 et 8.2 (commandes d'exploitation) ; chacune l'y ajoute, avec sa raison (ADR-017, points 2 et 6).

#### Story S0.10 — La file des courriels du service · `[PIÈCES DE CARNET]` · `[T3 : en ligne seulement]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** que les messages que le service m'envoie partent même si le prestataire d'envoi est lent ou en panne un moment **afin de** recevoir mon lien sans recommencer.
- **Provenance** : Carnet, `adaptateurs/src/courriel.rs`, table `courriel_sortant`, tâche d'envoi de `http-a/src/bin/serveur.rs`, adaptés. Neuf : effacement du corps après l'envoi, tentative d'envoi juste après le dépôt.
- **Critères Gherkin** : `Étant donné` un cas d'usage qui dépose un message `Quand` son écriture échoue `Alors` aucun message n'est déposé ; et inversement. · `Étant donné` aucun envoi configuré `Quand` un message est déposé `Alors` il reste dans la file, lisible par les tests, et rien ne part. · `Étant donné` un envoi configuré vers un serveur d'essai `Quand` un message est déposé `Alors` une tentative part aussitôt ; en cas d'échec, d'autres suivent, en nombre borné. · `Étant donné` un message envoyé `Quand` on relit la file `Alors` son corps a été effacé ; il reste le destinataire, le moment et le résultat.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — dépôt, envoi au serveur d'essai, corps effacé.
  - `@negative` — serveur d'essai en panne : tentatives bornées, puis échec gardé avec une catégorie d'erreur.
  - `@edge` — programme arrêté entre le dépôt et l'envoi : le message part au redémarrage, une seule fois ; deux tâches d'envoi en même temps : pas de double envoi ; file vide.
  - `@security` — **aucun gate n'envoie de vrai courriel** ; la réponse du serveur distant n'est pas gardée (elle cite souvent l'adresse) ; le texte vient d'un gabarit fixe, sans rien de saisi par un tiers ; la liaison d'envoi est chiffrée ; la table est sous la politique du propriétaire (PRO1).
- **Couches, dans l'ordre** : D (port `BoiteEnvoi`), Ad.
- **Étapes (tours)** : D (port), Ad (table et dépôt dans la transaction), Ad (tâche d'envoi), Ad (effacement et tentative immédiate), +1 → 5
- **Taille** : M (0,75 j)
- **Dépend de** : S0.9. **T3** : rien à configurer en local. L'architecture a écarté le faux adaptateur d'envoi : c'est la file en base, sans envoi configuré, qui en tient lieu (ADR-010).

#### Story S0.11 — Les briques communes du métier, montants compris *(réécrite en v0.3, redimensionnée en v0.4)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** que ce que je saisis (un nom, une date, une quantité, un prix) soit gardé exactement comme je l'ai saisi, et qu'aucune somme ne soit jamais faussée par un arrondi caché **afin de** retrouver mes données et mes montants sans surprise.
- **Provenance** : neuf, Rust pur (module `commun`, que l'architecture v0.5 range dans le cœur homologable). S'écrit dans les crates du cœur posées par S0.4.
- **Critères Gherkin** : `Étant donné` un texte borné `Quand` on le construit vide alors qu'il est obligatoire, ou au-delà de sa longueur maximale `Alors` la construction échoue. · `Étant donné` une quantité saisie avec des décimales `Quand` elle est construite puis relue `Alors` elle est rendue chiffre pour chiffre, sans arrondi. · `Étant donné` une quantité **nulle ou négative** `Quand` on la construit `Alors` la construction échoue (défaut « ligne de devis » : strictement positive). · `Étant donné` une `Monnaie` `Quand` on cherche à la construire à partir d'un littéral hors du chargement d'un profil et des tests `Alors` il n'existe aucun constructeur public pour le faire (ADR-016, point 4). · `Étant donné` un `Montant` (entier signé d'unités mineures et sa monnaie) `Quand` on l'additionne à un montant d'une autre monnaie `Alors` c'est un refus, jamais une conversion. · `Étant donné` un montant multiplié par une `QuantiteExacte` ou par un `Taux` (décimal exact) `Quand` le résultat est produit `Alors` le calcul passe par un intermédiaire exact et ne subit **qu'un seul arrondi**, à la fin, selon la règle qu'on lui donne. · `Étant donné` une version `Quand` on enregistre `Alors` elle monte d'un cran.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — identifiant, version, date, texte borné, quantité, montant et taux construits et relus ; montant à zéro décimale et à deux décimales (nombre de décimales donné par un profil d'essai).
  - `@negative` — identifiant mal formé ; date impossible ; quantité qui n'est pas un nombre ; quantité nulle ; quantité négative ; addition de deux monnaies ; taux au-delà de l'échelle permise.
  - `@edge` — tests par propriétés sur les textes bornés, les quantités et les montants : toute valeur acceptée se relit à l'identique ; une somme de montants ne dépend pas de l'ordre ; quantité et montant aux bornes techniques ; texte fait d'espaces ; caractères accentués.
  - `@security` — aucun nombre flottant, nulle part ; aucune bibliothèque externe (le calcul exact est écrit dans le cœur) ; valeur démesurée refusée sans dépassement ; aucune monnaie, aucun taux ni aucun nombre de décimales écrit en dur (FIS1, structurel).
- **Couches, dans l'ordre** : D.
- **Étapes (tours)** : D (identifiant, version, horodatage, date), D (textes bornés, quantité exacte strictement positive), D (`Monnaie`, `Montant`, refus entre monnaies), D (`Taux`, multiplication sur intermédiaire exact, arrondi unique), +1 (première arithmétique exacte, tests par propriétés) → 5
- **Taille** : M (0,75 j)
- **Dépend de** : S0.4. S0.4 pose les crates du cœur où elle s'écrit.
- **À noter** : bornes techniques fixées par l'architecture v0.5 (quantité : au plus 9 chiffres avant la virgule et 6 après ; montant : 15 chiffres d'unités mineures ; taux : jusqu'à 6 décimales). Ce ne sont pas des règles fiscales. **La chaîne de calcul** (neuf étapes) n'est pas ici : elle est dans S0.16, avec les profils (S0.15).

#### Story S0.12 — Rien n'est écrasé, rien n'est créé deux fois
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** professionnel **je veux** qu'un double appui ou une coupure de réseau ne crée jamais deux fois la même chose, et qu'une modification faite ailleurs ne soit jamais écrasée à mon insu **afin de** faire confiance à ce que je vois.
- **Provenance** : neuf (aucun équivalent dans le kit ; Carnet n'a le motif que sur deux données). Posé sur l'enveloppe d'erreurs de S0.5.
- **Critères Gherkin** : `Étant donné` une création qui porte son identifiant `Quand` elle est rejouée à l'identique `Alors` rien de plus n'est créé et la réponse est la même que la première fois. · `Étant donné` le même identifiant `Quand` il arrive avec un autre contenu `Alors` c'est un conflit, pas un écrasement. · `Étant donné` une modification qui dit de quelle version elle part `Quand` la version en ligne a changé `Alors` le service refuse (409) et **renvoie la version en ligne**.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — création, puis modification depuis la bonne version.
  - `@negative` — modification sans version ; version périmée ; identifiant de création mal formé.
  - `@edge` — même création rejouée dix fois ; deux modifications au même instant depuis la même version : une seule passe ; donnée supprimée entre-temps : 404, distinct du 409.
  - `@security` — l'identifiant fourni par l'écran ne permet ni de lire ni d'écraser la donnée d'un autre compte : même 404 que si elle n'existait pas ; le 409 ne renvoie que la version du propriétaire.
- **Couches, dans l'ordre** : A, Ad (HTTP), C.
- **Étapes (tours)** : A (conflit et création rejouable, sur de faux adaptateurs), Ad (409 avec la version en ligne), C, +1 → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.5, S0.6, S0.11.
- **À noter** : la preuve sur la base réelle (écriture conditionnelle, deux requêtes simultanées) est portée par les deux premières données qui s'en servent : 2.1 (version) et 3.1 (création rejouable).

#### Story S0.13 — Le banc d'essai des parcours : un vrai navigateur, deux comptes, un réseau qu'on coupe · `[PIÈCES DE CARNET]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** PO **je veux** voir chaque parcours rejoué et filmé sur un écran de téléphone **afin de** valider sur preuve, sans installer quoi que ce soit.
- **Provenance** : Carnet, `harness/e2e.sh`, `harness/e2e/{parcours,visuel,accessibilite}.cjs`, `harness/doc-vivante.sh`, `harness/demo/`, adaptés et **mis en conteneur**. Neuf : coupure et retour du réseau, deux sessions, deux onglets, goldens à 360 px, lecture du lien dans la file des courriels.
- **Critères Gherkin** : `Étant donné` un clone neuf `Quand` on lance le gate `e2e` `Alors` il démarre le vrai service et un navigateur à 360 px dans le conteneur, et joue un parcours écrit en « Étant donné, Quand, Alors ». · `Étant donné` ce parcours `Quand` on lance `visuel` puis `doc-vivante` `Alors` le **même** parcours donne des goldens et un film avec sa vitrine. · `Étant donné` un parcours `Quand` il coupe puis rétablit le réseau `Alors` les requêtes échouent puis repassent. · `Étant donné` un parcours `Quand` il ouvre deux sessions isolées, ou deux onglets d'une même session `Alors` chacune garde ses cookies. · `Étant donné` un message déposé dans la file des courriels `Quand` le parcours a besoin de son lien `Alors` il le lit dans la base d'essai.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — un parcours minimal (ouvrir une page du gabarit) joué, comparé, filmé.
  - `@negative` — un écart d'un golden : `visuel` échoue et montre la différence ; service qui ne démarre pas : `e2e` échoue vite, avec la raison.
  - `@edge` — parcours relancé deux fois : même résultat (base d'essai remise à neuf) ; contrôle d'accessibilité automatique joué sur la page (rapport de jalon).
  - `@security` — la lecture d'un lien passe par un accès direct à la base d'essai, réservé au harnais : **aucune route du service ne renvoie le corps d'un courriel** ; les films et les goldens ne contiennent que des données fictives.
- **Couches, dans l'ordre** : H seulement.
- **Étapes (tours)** : H (mise en conteneur), H (parcours et lecture du lien), H (deux sessions, deux onglets), H (coupure et retour du réseau), H (goldens à 360 px), H (doc vivante), +1 → 7
- **Taille** : M (0,75 j)
- **Dépend de** : S0.7, S0.8, S0.10.

#### Story S0.15 — Le profil d'un pays : lire, valider ; profil du Niger et fixture France · `[CONTRE LE PROFIL : P1 à P14 ; G7]` · socle (NF-12) *(v0.4 : première moitié de l'ancienne SP1 ; v0.5 : critères réécrits d'après l'ADR-016 amendée, P14 ajouté, part d'exploitation sortie en S0.21)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** PO **je veux** que toute valeur propre à un pays vienne d'un profil sourcé, daté et relu, et qu'un profil mal formé empêche le service de démarrer **afin de** pouvoir répondre de chaque valeur et ajouter un pays sans toucher au code.
- **Provenance** : neuf (architecture v0.6, table du Sprint 0 ; ADR-016, points 3, 5, 9 à 11, amendement 2).
- **Contenu** : module `profil`, dans le cœur homologable (structure `Profil`, paramètres **P1 à P14** ; chaque valeur porte la **forme du point 5** de l'ADR-016 : `origine` (`source`, `choix`, `defaut_du_socle`, `produit`), `source`, `confiance` (`etabli`, `recoupe`, `non_renseigne`, les trois seules), `nature_source`, `reserve`, dates (`en_vigueur_du` et `en_vigueur_au`, ou `constatee_au` ; `texte_du` pour information), `decide_par`, `etat` (P9), `propose` (P4) ; « non renseigné » est une valeur du type) ; résolution d'une valeur à une date (règles du point 5 : `constatee_au` sans borne basse) ; révision et empreinte d'un profil ; port `CatalogueProfils` et son adaptateur, qui lit `profils/<code du pays>.toml`, embarqués dans le programme ; **profil du Niger** (ADR-016, point 10) et **fixture France** dans `profils/fixtures/` (point 11, chargée par les seuls tests), **écrits d'après la table de correspondance du point 5**, cellule « État » par cellule, sans aucun choix laissé à l'agent ; **P14 (fuseau)** : le nom de zone est vérifié au démarrage contre la base IANA **embarquée** par la bibliothèque `jiff` (crate `adaptateurs`, hors du cœur ; dépendance neuve, entrée ici, vérifiée en licence et en maintenance, inscrite au plan de vulnérabilités). Le cœur ne lit pas l'horloge et ne dépend pas de `jiff` (la conversion d'une date est S0.19). Les valeurs viennent de l'ADR-016 et d'elle seule ; aucune n'est validée par un comptable. La part d'exploitation du profil (E1) est **S0.21**.
- **Critères Gherkin** *(premier critère réécrit en v0.5, demande de l'Architecte)* : `Étant donné` un fichier de profil dont une valeur n'a pas d'`origine`, ou une valeur `source` sans `source`, `confiance`, `nature_source` ou date (`en_vigueur_du`, ou `constatee_au`), ou une valeur `choix`, `defaut_du_socle` ou `produit` sans `decide_par` `Quand` le service démarre ou que `verify` tourne `Alors` le démarrage est refusé et nommé, et `verify` échoue. · `Étant donné` une confiance autre que `etabli`, `recoupe` ou `non_renseigne` `Quand` le profil est lu `Alors` refus nommé. · `Étant donné` une valeur `choix`, `defaut_du_socle` ou `produit` `Quand` elle est lue `Alors` elle n'a pas de confiance et ne se lit jamais comme « non renseignée » ; seule `confiance = non_renseigne` déclenche G7. · `Étant donné` les tables des points 10 et 11 de l'ADR-016 `Quand` `verify` tourne `Alors` **chaque cellule « État » distincte** (hors des lignes E1, contrôlées par S0.21) trouve sa ligne dans la table de correspondance du point 5, et chaque valeur des deux fichiers porte les champs que cette ligne lui donne ; une cellule sans ligne fait échouer `verify` et la nomme. · `Étant donné` un profil dont le fuseau P14 n'est pas un nom de la base IANA embarquée `Quand` le service démarre `Alors` le démarrage est refusé et nommé. · `Étant donné` une date `Quand` on résout une valeur `Alors` on obtient celle qui était en vigueur à cette date ; une valeur `constatee_au` vaut avant comme après cette date, jusqu'à la date de début d'une valeur suivante. · `Étant donné` une valeur « non renseignée » `Quand` elle est lue `Alors` elle se lit comme telle, jamais comme zéro ni comme vide. · `Étant donné` le programme livré `Quand` on liste son catalogue `Alors` la fixture France n'y est pas. · `Étant donné` un profil publié `Quand` une valeur change `Alors` c'est une nouvelle révision, avec une nouvelle empreinte.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — chargement des deux profils ; chaque valeur relue avec son origine, sa source, sa confiance, sa nature de source et ses dates ; P14 du Niger et de la fixture France reconnus.
  - `@negative` — profil mal formé ; valeur sans `origine` ; valeur `source` sans confiance ; valeur `choix` sans `decide_par` ; confiance « support » ou « usage constaté » écrite telle quelle (refusée : la correspondance la traduit) ; paramètre inconnu ; fuseau inconnu ; fixture présente dans le catalogue livré : refus nommés ; cellule « État » ajoutée à l'essai sans ligne de correspondance : `verify` échoue.
  - `@edge` — valeur `constatee_au` résolue à une date antérieure (elle vaut ; le test le dit) ; valeur qui change à une date future ; mention à `en_vigueur_au` suivie d'une valeur `en_vigueur_du` non renseignée (fixture France, P3) ; prélèvement `declare_inactif` dont les éléments gardent leur propre confiance ; liste vide `choix` de la fixture (calculée, pas « non renseignée ») ; profil dont tous les éléments d'arrondi sont au défaut du socle (fixture) et profil qui en remplace une partie (Niger) ; `texte_du` présent, jamais employé pour résoudre.
  - `@security` — aucun profil saisi par l'utilisateur ni gardé en base ; aucun flottant ; `Monnaie` et `Taux` construits seulement ici et dans les tests ; le cœur ne dépend pas de `jiff` (contrôle de S0.4).
- **Couches, dans l'ordre** : D, Ad, H.
- **Étapes (tours)** : D (structure `Profil`, P1 à P14, forme d'une valeur du point 5, « non renseigné »), D (résolution à une date, `constatee_au`, révision, empreinte), Ad (`CatalogueProfils` : profils embarqués, validation au démarrage), Ad (fuseau P14 : `jiff` et sa base IANA embarquée, refus de démarrer sur un nom inconnu), Ad (fichiers : profil du Niger et fixture France, d'après la correspondance du point 5), H (validation dans `verify` : chaque cellule « État » a sa ligne ; fixture absente du livré), +1 → 7
- **Recompte** *(v0.5)* : une étape de plus pour le fuseau et sa bibliothèque (6 → 7, reste M). La correspondance du point 5 ne compte pas d'étape à part : elle est le contenu de l'étape « fichiers », qui l'écrit et que `verify` contrôle ; c'est l'étape la plus longue de la story, et la première à recaler si la mesure du Sprint 0 s'écarte. La part d'exploitation (E1) en est sortie (S0.21) : la garder aurait fait 9 tours, donc une L au Sprint 0.
- **Taille** : M (0,75 j)
- **Dépend de** : S0.4, S0.11.
- **Hors de la story** *(v0.5)* : la part d'exploitation `profils/<code du pays>.exploitation.toml` et E1 (S0.21, juste avant 8.1, son premier usage) ; la date calendaire d'une émission dans le fuseau P14, calculée par l'adaptateur `Horloge` (S0.19).

#### Story S0.16 — La chaîne de calcul du socle, et la même suite sur deux profils · `[CONTRE LE PROFIL : P1, P2, P4, P9 ; G6, G7]` · socle (NF-12, NF-15) *(v0.4 : seconde moitié de l'ancienne SP1)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** PO **je veux** que le calcul d'un document suive une seule chaîne, écrite une fois, et qu'elle passe sans une ligne changée sur le profil du Niger et sur la fixture France **afin de** prouver qu'aucune valeur de pays n'est restée dans le code.
- **Provenance** : neuf (ADR-016, points 4 et 8).
- **Contenu** : la chaîne de calcul du socle en **neuf étapes** (ADR-016, point 4), dans le cœur ; le **défaut du socle** pour l'arrondi, et le traçage, élément par élément, de ce qui vient du profil et de ce qui vient du défaut ; les prélèvements « ajouté au dû » et les retenues « du client » (étapes 6 à 8) et le **net à payer attendu**, champ distinct ; les **valeurs attendues** tenues à côté de chaque profil, dont l'exemple officiel retenu pour le Niger ; la **suite commune** dans `unit` (FIS1, contrôle par le comportement). Aucun écran : le premier qui montre un montant est 4.6.
- **Critères Gherkin** : `Étant donné` **la suite commune de calcul** `Quand` elle tourne sur le profil du Niger puis sur la fixture France `Alors` elle passe sur les deux **sans une ligne changée**, contre les valeurs attendues de chacun, dont l'exemple officiel retenu pour le Niger. · `Étant donné` une valeur « non renseignée » `Quand` elle est demandée par un calcul `Alors` l'étape qui en dépend n'est pas calculée (G7), sauf un élément d'arrondi qui prend le défaut du socle, tracé comme tel. · `Étant donné` une retenue du client dont la condition est remplie `Quand` la chaîne tourne `Alors` le net à payer attendu est un champ distinct ; sinon il est absent, pas égal au total dû. · `Étant donné` un prélèvement « déclaré, inactif » `Quand` la chaîne tourne `Alors` il n'a aucun effet. · `Étant donné` un droit sur l'encaissement `Quand` la chaîne tourne `Alors` il n'y entre pas (il naît d'un paiement : 6.13).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — chaîne jouée sur les deux profils, valeurs attendues atteintes.
  - `@negative` — valeur attendue faussée à l'essai : la suite échoue et nomme le profil et l'étape ; deux monnaies dans un même calcul : refus.
  - `@edge` — tests par propriétés (un seul arrondi par étape ; une somme ne dépend pas de l'ordre) ; arrondi pile sur la demie (défaut du socle nommé) ; liste de prélèvements vide (fixture) ; seuil atteint exactement ; borne technique des montants.
  - `@security` — aucun flottant ; aucune valeur de pays dans le code de la chaîne (la suite le prouve) ; aucun montant venu de l'extérieur n'entre dans la chaîne.
- **Couches, dans l'ordre** : D, H.
- **Étapes (tours)** : D (étapes 1 à 5), D (étapes 6 à 9 : prélèvements ajoutés au dû, total dû, retenues et net à payer, arrondi en espèces), D (défaut d'arrondi du socle, traçage profil ou défaut), H (suite commune sur deux profils dans `unit`, valeurs attendues, exemple officiel), +1 → 5
- **Taille** : M (0,75 j)
- **Dépend de** : S0.15.

#### Story S0.17 — Le cœur homologable a sa version et son empreinte · socle (ADR-016, point 6 bis) *(v0.4 : seconde moitié de l'ancienne SP2 ; la première, la frontière des crates, est dans S0.4)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** PO **je veux** que ce qui calcule et émet une facture ait sa propre version et son empreinte, et que chaque changement de ce cœur soit mesuré **afin de** pouvoir un jour faire homologuer ce cœur seul, sans que chaque correction d'écran impose une nouvelle homologation.
- **Provenance** : neuf (architecture v0.5, Couches 1 et 6).
- **Contenu** : version et journal des changements du cœur ; empreinte du cœur (sources du cœur, profils embarqués, dépendances figées) ; contrôle **HOM1** dans `verify`, **en simple rapport** tant qu'aucun profil livré n'est raccordé.
- **Critères Gherkin** : `Étant donné` le cœur `Quand` `verify` tourne `Alors` il calcule l'empreinte du cœur et rapporte ses changements depuis la dernière étiquette, **sans bloquer**. · `Étant donné` une dépendance ajoutée au cœur `Quand` `verify` tourne `Alors` elle apparaît au rapport. · `Étant donné` un changement hors du cœur `Quand` l'empreinte est recalculée `Alors` elle ne change pas ; `Étant donné` une révision d'un profil embarqué `Alors` elle change.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — cœur presque vide puis peuplé : empreinte calculée, rapport produit.
  - `@negative` — aucune étiquette précédente : le rapport le dit et part du premier commit, sans échouer en silence.
  - `@edge` — changement hors du cœur (empreinte inchangée) ; révision d'un profil embarqué (empreinte changée) ; fixture modifiée (empreinte livrée inchangée).
  - `@security` — dépendances du cœur figées à une version exacte ; aucun profil de fixture dans l'empreinte livrée.
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (empreinte du cœur), H (rapport HOM1 depuis la dernière étiquette), H (version et journal des changements) → 3
- **Taille** : S (0,5 j)
- **Dépend de** : S0.4, S0.15.
- **Hors de la story** : la part d'exploitation du profil, qui n'entre pas dans l'empreinte du cœur et a la sienne (S0.21, qui l'éprouve) ; l'inscription de la version et de l'empreinte du cœur dans chaque instantané (S0.19) ; le blocage du gate `deploiement` sur une empreinte non attestée, qui ne s'active qu'une fois un profil raccordé (hors de cette version).

#### Story S0.18 — Garde FIS1 : aucune valeur propre à un pays hors d'un profil (contrôles lexical et structurel) *(v0.4 : sortie de S0.2)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** PO **je veux** qu'un contrôle automatique refuse toute valeur propre à un pays écrite ailleurs que dans son profil **afin de** tenir sur preuve la règle du mandat.
- **Provenance** : neuf, dans `verify` (ADR-016, point 8).
- **Critères Gherkin** (FIS1 redéfini ; ici ses contrôles lexical et structurel) : `Étant donné` un lexique **tiré des profils eux-mêmes** (codes et sigles de monnaie, noms d'identifiants, libellés de mentions et de prélèvements, codes du dispositif de plus d'une lettre, noms de dispositifs et de pays), complété d'une courte liste tenue à la main `Quand` un de ces termes apparaît dans le domaine, l'application, les adaptateurs, la couche HTTP, les migrations, la spec du contrat ou les sources des écrans, hors du dossier des profils et de leurs jeux d'essai `Alors` le gate FIS1 échoue et nomme le fichier et le terme. · `Étant donné` le code `Quand` une `Monnaie` ou un `Taux` est construit hors du chargement d'un profil et des tests, ou qu'une colonne de montant, de monnaie ou de taux porte une valeur par défaut ou une contrainte chiffrée, ou que le contrat contient une liste fermée de monnaies, de taux, de codes du dispositif ou de types de documents d'un pays, ou que le catalogue livré contient un profil de fixture `Alors` FIS1 échoue (contrôle structurel).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — dépôt propre : FIS1 vert.
  - `@negative` — terme tiré d'un profil posé dans une migration, puis dans le contrat, puis dans le domaine, puis dans un écran : quatre échecs nommés ; `Taux` construit à partir d'un littéral hors des tests : échec structurel.
  - `@edge` — même terme dans `prototype/`, dans `docs/` ou dans le dossier des profils : ignoré ; terme écrit avec une autre casse : refusé ; lexique vide (aucun profil chargé) : le gate échoue au lieu de passer ; code d'une seule lettre : non cherché par motif (le contrôle structurel interdit la liste fermée).
  - `@security` — le gate lit aussi le code porté de Carnet ; il ne peut pas être désactivé par une variable d'environnement.
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (lexique tiré des profils, recherche lexicale), H (structurel : code et migrations), H (structurel : contrat et catalogue livré), +1 → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.2, S0.6, S0.11, S0.15. Le lexique se tire des profils (S0.15) : pas de lexique d'amorce tenu à la main.
- **À noter** : à partir de S0.18, FIS1 (lexical et structurel) est exigé par la Definition of Done de toute story ; le contrôle par le comportement l'est depuis S0.16.

#### Story S0.14 — Les mêmes contrôles sur le poste et sur la forge · `[PIÈCES DE CARNET]` · `[RÉEL : ATTEND T7]`
- **Epic** : 0 — Socle · Must
- **Place** : Lot 1 ; Sprint 0
- **En tant que** superviseur **je veux** que la même suite de contrôles tourne avant chaque poussée et sur la forge, et que ses rapports soient gardés **afin de** pouvoir répondre de ce qui est livré.
- **Provenance** : Carnet, `harness/hooks/`, `.github/workflows/ci.yml` (dossier de preuves), `SECURITY.md` (modèle), adaptés. Noms de jobs propres à Carnet retirés.
- **Critères Gherkin** : `Étant donné` une poussée `Quand` un gate bloquant est rouge `Alors` le crochet `pre-push` l'arrête. · `Étant donné` une poussée sur la branche principale `Quand` la forge tourne `Alors` elle joue `bash harness/ci.sh`, la même commande qu'en local ; sur une autre branche, seulement le plancher et `verify`. · `Étant donné` une passe complète `Quand` elle se termine `Alors` les rapports (inventaire des composants, dépendances, secrets, analyse statique) sont archivés avec le commit et la date, avec les résultats de FIS1 (S0.16, S0.18) et le rapport HOM1 (S0.17).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — passe complète verte, dossier de preuves produit.
  - `@negative` — gate rouge : poussée arrêtée en local, job rouge sur la forge.
  - `@edge` — poussée d'une branche sans changement de code ; workflow relancé : mêmes preuves.
  - `@security` — aucun secret dans les journaux de la forge ; les actions de la forge sont figées sur une version ; aucun gate n'a besoin d'un secret de production.
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (crochets), H (workflow court et workflow complet), H (dossier de preuves, FIS1 et HOM1 compris), H (politique de signalement) → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.2, S0.13, S0.16, S0.17, S0.18.
- **À noter** *(v0.4)* : la suite complète tourne sur le poste avant chaque poussée, les gates lourds un à la fois ; la forge, payante, ne joue la suite complète que sur la branche principale. S0.14 ferme le Sprint 0 : elle vient après S0.16 à S0.18 pour que la forge porte FIS1 et HOM1 dès le premier jour.
- **Ce qui attend un humain, sans bloquer la story** : la protection de la branche principale et le lien entre branches et environnements (T6) ; le nom du responsable et le canal de signalement à écrire dans `SECURITY.md` (T7), laissés « à désigner » : d'où la marque `[RÉEL : ATTEND T7]` *(v0.5, correction S5)*, qui ne retient pas la fabrication.

### Sprint 1 — Mon compte et mon entreprise

**Ce que le PO voit à la fin** : le film « je donne mon adresse, je reçois un lien, je choisis mon mot de passe, j'arrive sur un accueil vide » ; FC-5 (« accès perdu ») ; « je décris mon entreprise, je me déconnecte, je me reconnecte sur un autre appareil et je la retrouve ».

*4 stories, 3,25 jours, 26 tours. Ordre : 1.1 → 1.2 → 1.3 → 2.1.*

#### Story 1.1 — Créer son compte · `[PIÈCES DE CARNET]` · `[T3 : en ligne seulement]` · FR-001 (réécrite d'après O3)
- **Epic** : 1 — Comptes et accès · Must
- **Place** : Lot 1 ; Sprint 1
- **En tant que** professionnel **je veux** créer mon compte en donnant mon adresse électronique, puis en choisissant mon mot de passe depuis le lien que je reçois **afin de** garder mes données en ligne, à une adresse qui est bien la mienne.
- **Provenance** : neuf (inscription libre), sur le modèle de l'activation d'un compte invité de Carnet ; page d'activation adaptée de `frontend/src/pages/activer.astro`.
- **Critères Gherkin** :
  - `Étant donné` que je n'ai pas de compte `Quand` je donne mon adresse électronique `Alors` l'écran répond « si cette adresse peut recevoir un compte, un message vient de partir », et un message portant un lien à usage unique est déposé dans la file des courriels pour cette adresse.
  - `Étant donné` ce lien, encore valable `Quand` je l'ouvre et que je choisis un mot de passe accepté (12 à 128 caractères) `Alors` mon compte devient actif, il est vide, ma session est ouverte et j'arrive sur l'accueil.
  - `Étant donné` une adresse qui a déjà un compte `Quand` quelqu'un demande une inscription avec elle `Alors` l'écran répond la même phrase, aucun second compte n'est créé, et le message reçu dit qu'un compte existe et propose « mot de passe oublié ».
  - `Étant donné` un compte dont le lien n'a pas été suivi `Quand` on tente de se connecter avec son adresse `Alors` rien n'est accessible ; `Quand` la durée de validité du lien est dépassée `Alors` ce compte en attente est effacé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — adresse, lien lu dans la file des courriels, mot de passe, accueil vide.
  - `@negative` — adresse mal formée ; champ vide ; lien inconnu, déjà utilisé ou périmé ; mot de passe trop court ou trop long ; adresse déjà utilisée (aucun second compte).
  - `@edge` — même adresse écrite avec des majuscules ou des espaces autour ; deux demandes au même instant pour la même adresse (un seul compte en attente) ; adresse très longue ; lien ouvert sur un autre appareil que celui de la demande ; lien ouvert deux fois au même instant (une seule activation).
  - `@security` — la réponse de l'écran est identique que l'adresse ait un compte ou non ; **un seul message par adresse et par période, compté en base** ; le mot de passe n'est jamais affiché ni renvoyé ; le lien n'est gardé que par son empreinte, et le corps du message est effacé après l'envoi ; un compte en attente ne garde rien d'autre que son adresse ; essais répétés freinés.
- **Couches, dans l'ordre** : D (compte « en attente » puis « actif »), A (`DemanderInscription`, `ConfirmerAdresse`), Ad (persistance, garde-fou compté en base, effacement des comptes en attente ; HTTP), C, F1, F2 (pages « créer un compte », « message parti », « choisir mon mot de passe », accueil vide).
- **Étapes (tours)** : D, A, Ad, C, F1, F2, P, +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : S0.8, S0.9, S0.10, S0.12, S0.13, S0.14. S0.14 : le premier compte se fabrique sur un socle entièrement vert, intégration continue comprise.
- **Parcours de référence** : début de FC-1 (« premier usage »). `e2e` : les quatre critères, le lien étant lu dans la file. `visuel` : goldens des quatre pages à 360 px. `doc-vivante` : le film du premier compte, première pièce de la vitrine.
- **À noter** : la durée de validité du lien de confirmation et la « période » du garde-fou sont des réglages que ADR-005 nomme sans les chiffrer ; les tests les règlent eux-mêmes, donc la story est vérifiable sans ces valeurs, mais elles sont à fixer avant une instance en ligne. L'accueil livré ici est une page vide de bienvenue ; son contenu vient avec 7.1.

#### Story 1.2 — Se connecter, se déconnecter, retrouver ses données · `[PIÈCES DE CARNET]` · FR-002
- **Epic** : 1 — Comptes et accès · Must
- **Place** : Lot 1 ; Sprint 1
- **En tant que** professionnel **je veux** me connecter depuis n'importe quel appareil **afin de** retrouver mes données telles que je les ai laissées.
- **Provenance** : mécanisme posé par S0.8 ; page de connexion adaptée de `frontend/src/pages/connexion.astro` de Carnet ; page « Mon compte » neuve.
- **Critères Gherkin** : `Étant donné` un compte actif `Quand` je me connecte depuis un autre appareil `Alors` j'arrive sur l'accueil de ce compte. · `Étant donné` que je suis connecté `Quand` je me déconnecte `Alors` plus rien de mes données n'est consultable sur cet appareil, même par le retour en arrière du navigateur. · `Étant donné` que je ne suis pas connecté `Quand` j'ouvre une page protégée `Alors` je suis renvoyé à la connexion. · `Étant donné` la page « Mon compte » `Quand` je l'ouvre `Alors` j'y vois l'adresse de mon compte et le bouton « se déconnecter ».
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — connexion, accueil ; déconnexion.
  - `@negative` — mauvais mot de passe ; adresse inconnue ; champs vides ; compte en attente.
  - `@edge` — deux appareils à la fois ; session arrivée à échéance pendant une saisie : renvoi à la connexion avec un message clair, rien d'enregistré à moitié ; retour du réseau après une coupure : la session tient.
  - `@security` — même message que l'adresse soit inconnue ou le mot de passe faux ; verrou après 5 échecs, visible à l'écran sans dire si le compte existe ; après déconnexion, le retour en arrière ne montre rien ; le mot de passe n'est gardé nulle part par l'écran.
- **Couches, dans l'ordre** : Ad (HTTP : pages protégées non gardées en mémoire par le navigateur), F1, F2 (pages « se connecter », « Mon compte »).
- **Étapes (tours)** : Ad, F1, F2, P → 4
- **Taille** : S (0,5 j)
- **Dépend de** : 1.1.
- **Parcours de référence** : FC-1, étapes « se déconnecter, se reconnecter sur un autre appareil ». `e2e` : deux sessions isolées du harnais. `visuel` : goldens de « se connecter » (vide, erreur, verrouillé) et de « Mon compte ». `doc-vivante` : ajouté au film de FC-1.
- **À noter** : on reste connecté 30 jours glissants, révocable (défaut O9 ; réglage, pas une valeur en dur). La v0.2 retenait 12 heures.

#### Story 1.3 — Retrouver l'accès quand on a oublié son mot de passe, et en changer · `[PIÈCES DE CARNET]` · `[T3 : en ligne seulement]` · FR-003, FR-006
- **Epic** : 1 — Comptes et accès · Must
- **Place** : Lot 1 ; Sprint 1
- **En tant que** professionnel **je veux** choisir un nouveau mot de passe grâce à mon adresse électronique **afin de** ne pas perdre l'accès à mes données.
- **Provenance** : Carnet (mot de passe oublié de `application/src/identite.rs`, page `frontend/src/pages/mot-de-passe.astro`), réduit ; « changer son mot de passe » depuis « Mon compte » est neuf.
- **Critères Gherkin** : `Étant donné` un compte actif `Quand` je demande à changer de mot de passe et que je suis le lien reçu (valable une heure, une seule fois) `Alors` je choisis un nouveau mot de passe, l'ancien ne fonctionne plus, mes autres sessions sont fermées et un éventuel verrou est levé. · `Étant donné` une adresse sans compte `Quand` on fait la même demande `Alors` l'écran répond la même phrase et aucun message ne part. · `Étant donné` que je suis connecté `Quand` je change mon mot de passe depuis « Mon compte » en donnant l'actuel `Alors` le nouveau remplace l'ancien.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — demande, lien lu dans la file des courriels, nouveau mot de passe, connexion.
  - `@negative` — adresse sans compte ; nouveau mot de passe refusé (moins de 12 ou plus de 128 caractères) ; mot de passe actuel faux lors d'un changement.
  - `@edge` — deux demandes de suite : seule la dernière vaut ; lien utilisé après une heure ; lien utilisé deux fois ; demande pour un compte verrouillé.
  - `@security` — même réponse que l'adresse ait un compte ou non ; lien à usage unique, gardé par son empreinte ; demandes répétées freinées ; toutes les sessions fermées après le changement.
- **Couches, dans l'ordre** : A (`MotDePasseOublie`, `ReinitialiserMotDePasse`, `ChangerMotDePasse`), Ad, C, F1, F2 (pages « mot de passe oublié », « nouveau mot de passe », bloc de « Mon compte »).
- **Étapes (tours)** : A, Ad, C, F1, F2, P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 1.2.
- **Parcours de référence** : FC-5 (« accès perdu »). `e2e` : le parcours complet, lien lu dans la file. `visuel` : goldens des deux pages. `doc-vivante` : film de FC-5.
- **À noter** : « changer son mot de passe en donnant l'actuel » est décrit par FR-006 (PRD v0.2) et fermé par un défaut annoncé du registre (en donnant l'actuel ; les autres sessions sont fermées).

#### Story 2.1 — Décrire l'identité de son entreprise · FR-010 (sans le logo, voir S4)
- **Epic** : 2 — Entreprise · Must
- **Place** : Lot 1 ; Sprint 1
- **En tant que** professionnel **je veux** enregistrer une fois le nom, la forme, l'activité, l'adresse, la ville, le téléphone et l'adresse électronique de mon entreprise **afin de** ne jamais les ressaisir.
- **Critères Gherkin** : `Étant donné` un compte neuf `Quand` j'enregistre le nom et les coordonnées de mon entreprise `Alors` je les retrouve à ma prochaine connexion, sur tout appareil. · `Étant donné` une identité enregistrée `Quand` je la modifie `Alors` la nouvelle version remplace l'ancienne. · `Étant donné` une identité ouverte sur deux appareils `Quand` j'enregistre sur le second après avoir enregistré sur le premier `Alors` le service refuse, rien n'est écrasé, je suis prévenu que l'identité a changé ailleurs et ma saisie n'est pas perdue.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — saisie complète ; modification.
  - `@negative` — nom vide ou fait d'espaces ; adresse électronique mal formée ; champ inconnu envoyé.
  - `@edge` — seul le nom rempli ; textes très longs ; caractères accentués ; enregistrement sans changement ; deux enregistrements au même instant depuis la même version (un seul passe, sur la base réelle).
  - `@security` — texte piégé affiché sans effet ; identité lisible et modifiable par son seul propriétaire ; la table porte son propriétaire et sa politique (PRO1) ; une entreprise par compte, garanti par la base.
- **Couches, dans l'ordre** : D (`Entreprise`), A (`LireEntreprise`, `EnregistrerEntreprise`), Ad (table `entreprise`, écriture conditionnelle ; HTTP), C, F1, F2 (page « Mon entreprise »).
- **Étapes (tours)** : D, A, Ad, C, F1, F2, P, +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : 1.2, S0.9, S0.12.
- **Hors de la story** : le logo (S4) ; l'écran qui montre les deux versions et laisse choisir (S1) ; pays et régime (2.2), identifiants (2.4), forme des références de documents (2.3), **dont les zones n'apparaissent pas à l'écran**.
- **Parcours de référence** : FC-1, étape « décrire son entreprise ». `e2e` : saisie, déconnexion, relecture sur un autre appareil ; refus à deux onglets. `visuel` : goldens de « Mon entreprise » (vide, remplie, erreur). `doc-vivante` : ajouté au film de FC-1.
- **À noter** : « forme » et « activité » sont de l'identité (défaut annoncé H6). **Pays** *(v0.4, conflit réglé)* : 2.1 ne porte **aucun champ « pays »**. FR-010 n'en nomme pas, et FR-011 fait du pays de l'entreprise celui de son profil, choisi en 2.2 par une migration additive ; garder un texte libre en attendant aurait créé une donnée à migrer ou à jeter.

### Sprint 2 — Mes clients, et eux seuls

**Ce que le PO voit à la fin** : la première moitié de FC-1 (« j'ajoute un client et je le retrouve ») ; FC-4 (« un autre compte tente de lire et de modifier mes clients, et n'y arrive pas »).

*4 stories, 3,25 jours, 26 tours. Ordre : 3.1 → 3.2 → 1.4 → 3.3.*

#### Story 3.1 — Ajouter un client · FR-020 (élargie : création rejouable)
- **Epic** : 3 — Clients · Must
- **Place** : Lot 1 ; Sprint 2
- **En tant que** professionnel **je veux** enregistrer un client une fois (nom, particulier ou entreprise, adresse, téléphone, adresse électronique, notes) **afin de** ne plus ressaisir ses coordonnées.
- **Critères Gherkin** : `Étant donné` que je suis connecté `Quand` j'enregistre un client avec son nom et son type `Alors` sa fiche existe et je la vois. · `Étant donné` un formulaire sans nom `Quand` j'enregistre `Alors` rien n'est créé et je suis prévenu que le nom est obligatoire. · `Étant donné` un enregistrement dont la réponse s'est perdue `Quand` l'écran le renvoie `Alors` il n'existe qu'une seule fiche.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — particulier ; entreprise ; fiche complète.
  - `@negative` — nom vide ou fait d'espaces ; adresse électronique mal formée ; type hors liste.
  - `@edge` — seul le nom rempli (téléphone facultatif : NF-13, minimisation) ; deux clients du même nom (deux fiches) ; textes très longs ; double appui sur « enregistrer » (une seule fiche) ; même création rejouée après une coupure (une seule fiche, sur la base réelle).
  - `@security` — texte piégé sans effet ; la fiche n'appartient qu'à celui qui la crée ; l'identifiant tiré par l'écran ne permet pas de toucher la fiche d'un autre ; table sous politique (PRO1).
- **Couches, dans l'ordre** : D (`FicheClient`, `TypeDeClient`), A (`CreerClient`), Ad (table `client` ; HTTP), C, F1, F2 (page « nouveau client »).
- **Étapes (tours)** : D, A, Ad, C, F1, F2, P, +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : 1.2, S0.9, S0.12.
- **Hors de la story** : l'identifiant fiscal du client (3.4) ; la création sans réseau (S2).
- **Parcours de référence** : FC-1, étape « ajouter un client ». `e2e` : création, double appui. `visuel` : goldens de « nouveau client » (vide, erreur). `doc-vivante` : ajouté au film de FC-1.

#### Story 3.2 — Retrouver et consulter ses clients · FR-021
- **Epic** : 3 — Clients · Must
- **Place** : Lot 1 ; Sprint 2
- **En tant que** professionnel **je veux** voir la liste de mes clients et ouvrir une fiche **afin de** retrouver un client sans chercher dans mes papiers.
- **Critères Gherkin** : `Étant donné` plusieurs clients `Quand` j'ouvre la liste `Alors` je les vois tous, dans un ordre stable, avec leur nom, leur type et leur téléphone, lisibles à 360 px. · `Étant donné` la liste `Quand` j'ouvre un client `Alors` je vois toute sa fiche.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste, puis fiche.
  - `@negative` — fiche qui n'existe pas : message clair, pas d'erreur brute.
  - `@edge` — aucun client (un message invite à en créer un) ; plusieurs centaines de clients ; noms très longs.
  - `@security` — uniquement mes clients ; la fiche d'un autre est introuvable, exactement comme une fiche qui n'existe pas.
- **Couches, dans l'ordre** : A (`ListerClients`, `LireClient`), Ad, C, F1, F2 (pages « clients », « fiche client »).
- **Étapes (tours)** : A, Ad, C, F1, F2, P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 3.1.
- **Parcours de référence** : FC-2, étape « retrouver un client ». `e2e` : liste, fiche, fiche inconnue. `visuel` : goldens de la liste (vide, fournie) et de la fiche. `doc-vivante` : ouverture du film de FC-2.

#### Story 1.4 — Chacun ne voit que ses données · FR-004
- **Epic** : 1 — Comptes et accès · Must
- **Place** : Lot 1 ; Sprint 2
- **En tant que** professionnel **je veux** être le seul à voir et à modifier mes clients et mes documents **afin de** confier mes données au service.
- **Provenance** : barrière en base posée par S0.9 ; **neuf** : le scénario d'accès croisé produit automatiquement pour chaque route qui porte un identifiant (celui de Carnet ne se transpose pas, ADR-015 point 4).
- **Critères Gherkin** : `Étant donné` deux professionnels A et B `Quand` A consulte ses listes `Alors` il n'y voit rien de B. · `Étant donné` que A connaît l'adresse d'une fiche de B `Quand` A tente de l'ouvrir, de la modifier ou de la supprimer `Alors` le service répond comme si elle n'existait pas (même code, même corps) et rien n'est changé. · `Étant donné` une route nouvelle qui porte un identifiant `Quand` le gate `contrat` tourne `Alors` un scénario d'accès croisé est joué pour elle, sans que personne ait à l'écrire.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — A ne voit que ses données, dans chaque liste et chaque fiche.
  - `@negative` — A demande une fiche de B par son adresse directe : introuvable.
  - `@edge` — même nom de client chez A et chez B ; compte vide ; fiche tout juste créée par B.
  - `@security` — lecture, modification et suppression croisées tentées sur **toutes** les routes à identifiant ; champ « propriétaire » envoyé dans un corps : refusé ; test croisé par dépôt dans le gate `integration`, dans les deux modes.
- **Couches, dans l'ordre** : Ad (test croisé par dépôt), C (scénario produit par route), H (générateur de scénarios). Aucun écran nouveau : la page « introuvable » existe depuis S0.7.
- **Étapes (tours)** : Ad, C, H (générateur de scénarios croisés), P, +1 → 5
- **Taille** : M (0,75 j)
- **Dépend de** : 3.1, 3.2, 2.1.
- **Parcours de référence** : FC-4 (« cloisonnement »). `e2e` : deux sessions isolées, A tente les adresses de B. `visuel` : golden de la page « introuvable ». `doc-vivante` : film de FC-4.
- **Story transversale** : elle est **rejouée à chaque nouvelle donnée**. Toute story qui crée une table ou une route à identifiant (4.1, 4.2, S4, et toute la suite, documents émis, avoirs, paiements et registre compris) hérite de ses contrôles, et les cite dans sa classe `@security`.

#### Story 3.3 — Modifier une fiche client · FR-022 (élargie : modifiée à deux endroits)
- **Epic** : 3 — Clients · Must
- **Place** : Lot 1 ; Sprint 2
- **En tant que** professionnel **je veux** corriger ou compléter une fiche client **afin de** garder mon fichier à jour.
- **Critères Gherkin** : `Étant donné` une fiche `Quand` je change le téléphone et que j'enregistre `Alors` la fiche montre le nouveau téléphone. · `Étant donné` une fiche ouverte sur deux appareils `Quand` j'enregistre sur le second après avoir enregistré sur le premier `Alors` le service refuse, rien n'est écrasé, je suis prévenu et ma saisie n'est pas perdue.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — modification d'un ou de plusieurs champs.
  - `@negative` — nom effacé : refus, la fiche garde son contenu ; fiche qui n'existe plus.
  - `@edge` — saisie abandonnée (rien ne change) ; enregistrement sans changement ; deux enregistrements au même instant.
  - `@security` — fiche d'un autre non modifiable (contrôles de 1.4) ; texte piégé sans effet.
- **Couches, dans l'ordre** : D (`FicheClient` modifiable), A (`ModifierClient`), Ad, C, F1, F2 (page « modifier un client »).
- **Étapes (tours)** : D, A, Ad, C, F1, F2, P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 3.2.
- **Hors de la story** : l'écran des deux versions (S1). Le critère du PRD « mes brouillons pour ce client montrent la fiche à jour » se vérifie dans 4.1, quand les brouillons existent.
- **Parcours de référence** : FC-2 (variante « corriger une fiche »). `e2e` : modification ; refus à deux onglets. `visuel` : golden de « modifier un client ». `doc-vivante` : ajouté au film de FC-2.

## Lot 2 — Je prépare et je chiffre un devis

**Ce que le professionnel a à la fin** : il prépare un devis pour un client (ou sans client), retrouve un client en tapant une partie de son nom et en crée un sans quitter le brouillon *(v0.6)*, choisit son pays et son régime, saisit ses identifiants, ses prix et ses traitements de taxe, et voit les montants, les prélèvements, le total dû et le net à payer calculés par le service. Il ne peut pas encore l'envoyer.

### Sprint 3 — Mes brouillons de devis, mon pays et mon régime

**Ce que le PO voit à la fin** : FC-1 complet et FC-2 (préparer, reprendre, modifier, supprimer un brouillon) ; FC-9 (« deux appareils, je choisis ma version ») ; *(v0.6)* chercher un client par une partie de son nom, dans la liste et depuis un brouillon, et créer un client sans quitter le brouillon ; le choix du pays et du régime sur le profil du Niger.

*7 stories, 5,75 jours, 48 tours. Ordre : 4.1 → 4.2 → S1 → 3.5 → 3.6 → 7.1 → 2.2.* *(v0.6 : le sprint le plus chargé après le Sprint 0 ; si la mesure du Sprint 0 le demande, 3.6 glisse au Sprint 4 sans rien changer d'autre.)*

#### Story 4.1 — Préparer un brouillon de devis · FR-030 *(critères revus en v0.3 ; v0.5 : correction B1)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** préparer un devis en choisissant un de mes clients, ou sans client pour le moment, et en listant ce que je propose **afin de** ne ressaisir ni le client ni mon identité.
- **Contenu** : client choisi dans mon fichier **ou aucun** (« à rattacher », défaut O10) ; lignes (désignation obligatoire, quantité strictement positive, unité) ; date de validité facultative ; notes ; conditions. Prix, remise, traitement de taxe et montants : stories 4.4, 4.5, 4.6 et 4.11.
- **Critères Gherkin** : `Étant donné` au moins un client `Quand` je le choisis, j'ajoute deux lignes avec désignation et quantité, et j'enregistre `Alors` le brouillon existe, à l'état « brouillon », avec le client et les deux lignes dans l'ordre saisi. · `Étant donné` que je suis en ligne `Quand` j'enregistre un brouillon sans choisir de client `Alors` il est enregistré « à rattacher » (défaut O10). · `Étant donné` une ligne `Quand` sa quantité est **zéro** `Alors` elle est refusée avec un message, et rien n'est enregistré. · `Étant donné` une ligne `Quand` sa désignation est vide ou faite d'espaces `Alors` elle est refusée avec un message. · `Étant donné` un brouillon `Quand` je le consulte `Alors` il ne porte aucune référence de document. · `Étant donné` un brouillon pour un client `Quand` je modifie la fiche de ce client puis rouvre le brouillon `Alors` il montre la fiche à jour.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon avec client, lignes, validité, notes, conditions ; brouillon sans client, « à rattacher ».
  - `@negative` — quantité nulle ; quantité négative ; quantité qui n'est pas un nombre ; désignation vide ; date de validité mal formée.
  - `@edge` — aucune ligne ; cinquante lignes ; quantité à virgule, relue chiffre pour chiffre ; plus petite quantité strictement positive acceptée ; validité déjà passée (acceptée avec un avertissement) ; double appui sur « enregistrer » (un seul brouillon) ; brouillon et lignes enregistrés ensemble ou pas du tout ; aucun client enregistré (l'écran propose d'en créer un ou de continuer sans).
  - `@security` — brouillon non rattachable au client d'un autre, refusé par le service **et** par la base (clé composée) ; texte piégé dans une désignation ou une note, sans effet ; une quantité nulle envoyée directement au service est refusée par le service ; contrôles de 1.4 ; tables sous politique (PRO1).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D, A, Ad, C, F1, F2 (« nouveau devis » avec un client), F2 (sans client, « à rattacher » ; aucun client enregistré), P, +1 → 9
- **Taille** : L (1 j)
- **Dépend de** : 3.2, S0.11, S0.12.
- **Parcours de référence** : FC-1, dernière étape (« préparer un brouillon ») ; FC-2, première étape. `e2e` : les critères. `visuel` : goldens de « nouveau devis » (sans client, vide, rempli) et de « devis ». `doc-vivante` : clôt le film de FC-1.
- **Hors de la story** *(v0.5, correction B1)* : les prix et les remises (4.4), les montants indicatifs et les totaux (4.6), les prélèvements et le net à payer (4.11). Le critère v0.3 « il ne montre ni référence de document **ni somme d'argent** », propre à l'ancien lot A sans prix, est restreint à « aucune référence » : tel quel, il passait au rouge dès 4.4 (prix affiché) et 4.6 (montants indicatifs). C'est le texte de FR-030 au PRD v0.3 (« il ne porte aucune référence de document ; ses montants, s'il en a, sont ceux que le service a calculés ») : **aucun changement de sens de l'exigence** ; la part « ses montants sont ceux du service » est éprouvée par 4.6 (`@negative` « total envoyé par l'écran : jamais repris »), où elle devient vérifiable.
- **Ce qui a changé en v0.3** : défaut O10 (brouillon sans client permis aussi à l'écran en ligne) ; défaut « ligne de devis » (désignation obligatoire, quantité strictement positive), que la v0.2 proposait à confirmer.

#### Story 4.2 — Reprendre, modifier, supprimer un brouillon, et lui rattacher un client · FR-031 (élargie : modifié à deux endroits ; rattacher, décision O1)
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** retrouver mes brouillons, les compléter, leur donner un client ou les supprimer **afin de** préparer un devis en plusieurs fois.
- **Critères Gherkin** : `Étant donné` plusieurs brouillons `Quand` j'ouvre la liste des devis `Alors` je vois chacun avec son client et sa date de création ; un brouillon sans client y est marqué « à rattacher ». · `Étant donné` un brouillon `Quand` j'ajoute, retire ou déplace une ligne et que j'enregistre `Alors` il montre les lignes dans leur nouvel ordre. · `Étant donné` un brouillon « à rattacher » `Quand` je lui choisis un de mes clients et que j'enregistre `Alors` il montre ce client et n'est plus « à rattacher ». · `Étant donné` un brouillon `Quand` je le supprime après confirmation `Alors` il disparaît et ne peut plus être ouvert. · `Étant donné` un brouillon ouvert sur deux appareils `Quand` j'enregistre ou supprime sur le second après avoir enregistré sur le premier `Alors` le service refuse, rien n'est écrasé ni supprimé, et je suis prévenu.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste ; modification ; rattachement ; suppression confirmée.
  - `@negative` — brouillon qui n'existe plus ; suppression non confirmée (rien ne change).
  - `@edge` — aucun brouillon (un message invite à en créer un) ; toutes les lignes retirées ; client changé ; plusieurs brouillons « à rattacher » ; suppression d'un brouillon modifié ailleurs entre-temps.
  - `@security` — brouillon d'un autre ni lisible, ni modifiable, ni supprimable ; rattachement au client d'un autre refusé par le service et par la base ; contrôles de 1.4.
- **Couches, dans l'ordre** : D (modifier, rattacher), A (`ListerBrouillons`, `ModifierBrouillon`, `SupprimerBrouillon`), Ad, C, F1, F2 (pages « devis » en liste, « modifier un devis »).
- **Étapes (tours)** : D, A, Ad, C, F1, F2, P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 4.1.
- **Hors de la story** : l'écran des deux versions (S1).
- **Parcours de référence** : FC-2 (« reprendre, modifier, supprimer »). `e2e` : les cinq critères ; le brouillon sans client est créé par le service, pas par l'écran. `visuel` : goldens de la liste (vide, fournie, avec un « à rattacher ») et de « modifier un devis ». `doc-vivante` : film de FC-2.

#### Story S1 — Choisir entre deux versions quand une donnée a changé ailleurs · décision N2 · FR-007
- **Epic** : transversale (2 — Entreprise, 3 — Clients, 4 — Devis) · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** voir ma version et celle qui est en ligne quand une donnée a été modifiée sur un autre appareil, et garder celle que je veux **afin que** rien ne soit jamais écrasé à mon insu.
- **Critères Gherkin** : `Étant donné` l'identité de l'entreprise, une fiche client ou un brouillon, modifié ailleurs pendant ma saisie `Quand` j'enregistre `Alors` l'écran me montre les deux versions entières, la mienne et celle en ligne. · `Étant donné` les deux versions `Quand` je garde la mienne `Alors` elle est enregistrée à partir de la version en ligne et devient la version en ligne. · `Étant donné` les deux versions `Quand` je garde celle en ligne `Alors` ma saisie est abandonnée et rien ne change en ligne. · `Étant donné` une donnée supprimée ailleurs pendant ma saisie `Quand` j'enregistre `Alors` je le vois et je choisis de la recréer ou d'abandonner.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — garder la sienne ; garder celle en ligne ; sur chacune des trois données.
  - `@negative` — choix abandonné (retour arrière) : rien n'est enregistré, la saisie reste.
  - `@edge` — la donnée change une troisième fois pendant que je choisis : le choix est proposé à nouveau ; les deux versions sont identiques ; brouillon dont seules les lignes diffèrent.
  - `@security` — la version en ligne montrée est toujours la mienne, jamais celle d'un autre compte ; texte piégé dans l'une des versions, sans effet.
- **Couches, dans l'ordre** : F1 (lecture de la version en ligne renvoyée avec le refus), F2 (composant commun, branché sur trois pages).
- **Étapes (tours)** : F1, F2 (composant commun), F2 (« Mon entreprise »), F2 (fiche client), F2 (brouillon), P, +1 → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 2.1, 3.3, 4.2.
- **Hors de la story** : fusionner champ par champ (ADR-009 : le choix porte sur la version entière).
- **Parcours de référence** : nouveau parcours « deux appareils », hors des cinq flux du PRD, à ajouter à la doc vivante. `e2e` : deux onglets du harnais, sur une fiche client puis un brouillon. `visuel` : golden de l'écran des deux versions. `doc-vivante` : film court.
- **À noter** : tant que S1 n'est pas livrée, 2.1, 3.3 et 4.2 refusent et préviennent, sans laisser choisir. La décision N2 n'est tenue en entier qu'avec S1.

#### Story 3.5 — Chercher un client par son nom · FR-025 · `[PROPOSITION DU PM : FR-025]` *(v0.6 : nouvelle ; défaut N6)*
- **Epic** : 3 — Clients · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** retrouver un client en tapant une partie de son nom **afin de** le choisir vite, même quand mon fichier est long.
- **Ce qui est décidé** (architecture v0.7, « Clients : chercher, retirer » ; v0.8, cas d'usage `ChercherClients`) : l'adaptateur de persistance écrit, à chaque création ou modification d'une fiche, une colonne **`nom_cle`** : le nom décomposé (forme Unicode NFKD), sans marques diacritiques, en minuscules, espaces de tête et de fin retirés, espaces intérieurs réduits à un ; le texte cherché est plié par la même fonction (bibliothèque `unicode-normalization`, dans `adaptateurs`, hors du cœur, version figée, vérifiée en licence et en maintenance, inscrite au plan de vulnérabilités si elle n'est pas déjà dans l'arbre). Requête `nom_cle LIKE '%' || $1 || '%' ESCAPE '\'`, `%`, `_` et `\` échappés, dans la transaction du propriétaire, triée par `nom_cle`, **au plus 50 résultats** (au-delà, l'écran dit « affinez »). Aucun index en première version. **Fiches existantes** (créées depuis 3.1) : la migration ajoute `nom_cle` **vide** ; une **tâche du serveur**, au démarrage, complète les clés vides par paquets, une transaction par paquet, en accès de plateforme énuméré (S0.9), idempotente, qui supporte un arrêt. La recherche part du service après une pause de frappe de 300 ms (rien de l'existant n'est gardé sur l'appareil, N1). Le même échange sert à la liste des clients et au choix du client d'un brouillon de devis. *(v0.6.1)* **Un texte vide n'est pas une recherche** : il donne **`ListerClients`** (3.2), la liste entière, sans borne ni « affinez ». *(v0.6.2, architecture v0.8.1, commit `c76ec43`)* **Longueur du texte cherché** : celle du nom d'un client, lue dans `04-architecture.md`, **Couche 1, « Longueurs maximales des textes »** (seul endroit où le nombre est écrit), appliquée au texte **saisi, avant pliage** (`nom_cle` n'a pas de borne propre : NFKD peut allonger) ; au-delà, refus `Validation`, code `texte_trop_long`, **sans troncature**.
- **Critères Gherkin** : `Étant donné` mes clients `Quand` je tape une partie d'un nom dans la liste des clients `Alors` seuls les clients dont le nom la contient sont montrés, rangés par nom, au plus 50, et l'écran dit « affinez » au-delà. · `Étant donné` un brouillon de devis en ligne `Quand` je choisis son client `Alors` je peux chercher de la même façon. · `Étant donné` une recherche `Quand` elle ne trouve rien `Alors` l'écran le dit et propose de créer un client (depuis la liste : la page de 3.1 ; depuis un brouillon : le panneau de 3.6). · `Étant donné` une recherche `Quand` le nom est écrit avec ou sans accents, majuscules ou minuscules, ou avec des espaces autour `Alors` le résultat est le même (**proposition du PM**). · `Étant donné` un texte vide `Quand` la liste s'affiche `Alors` ce n'est pas une recherche : `ListerClients` donne la liste de 3.2, entière, sans borne (choix du Scrum Master, repris par l'architecture v0.8 : la borne ne vaut que pour une recherche). · *(v0.6.2)* `Étant donné` un texte saisi plus long que la borne du nom (architecture, Couche 1, « Longueurs maximales des textes ») `Quand` je cherche `Alors` c'est refusé (`texte_trop_long`) et nommé, sans troncature ; la longueur est comptée avant pliage. · `Étant donné` des fiches créées avant cette story `Quand` le service démarre `Alors` la tâche complète leurs clés ; une fiche dont la clé est encore vide reste dans la liste mais n'est pas trouvée par la recherche.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — recherche par début de nom, par partie de nom ; choix du client trouvé dans un brouillon de devis.
  - `@negative` — aucun résultat (message, proposition de création) ; texte saisi au-delà de la borne du nom (architecture, Couche 1, « Longueurs maximales des textes » ; *v0.6.2*), comptée avant pliage : refusé `texte_trop_long`, sans troncature ; texte à la borne exacte : accepté.
  - `@edge` — plusieurs centaines de clients (51 correspondances : 50 montrés, « affinez ») ; deux clients du même nom ; accents, majuscules, espaces autour ; texte qui contient `%`, `_` ou `\` (cherchés comme des caractères, jamais comme des jokers) ; lettre qui ne se décompose pas (limite nommée par l'architecture) ; tâche de démarrage arrêtée au milieu puis relancée (chaque clé écrite une fois) ; fiche modifiée : sa clé suit le nouveau nom ; *(v0.6.1)* texte vide avec plus de 50 clients : `ListerClients`, tous montrés, sans « affinez ».
  - `@security` — la recherche ne trouve que mes clients, dans les deux modes d'isolation ; texte piégé sans effet ; recherches répétées sans dépassement ; la tâche de démarrage est un accès hors propriétaire ajouté à la liste énumérée par S0.9 et n'écrit que `nom_cle` ; contrôles de 1.4.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (`ChercherClients` : texte plié, borne des 50 résultats, longueur du texte saisi bornée avant pliage, *v0.6.2*, clients du compte ; texte vide : `ListerClients`, la liste entière), Ad (`nom_cle` écrite à chaque écriture de fiche, fonction de pliage, requête échappée), Ad (migration de la colonne vide ; tâche du serveur qui complète les clés existantes, par paquets, accès de plateforme énuméré), C, F1, F2 (champ de recherche dans la liste et dans le choix du client du brouillon ; « affinez » ; « aucun résultat : créer »), P, +1 (premier pliage, dépendance neuve, première tâche de rattrapage au démarrage) → 8
- **Taille** : L (1 j)
- **Dépend de** : 3.2, 4.2.
- **Hors de la story** : le cas « client archivé » (non proposé dans un brouillon, retrouvé dans la liste des archivés) est porté par **3.7**, où l'archivage existe ; seuls les clients **courants** se proposent dans un brouillon dès 3.7. La recherche dans le brouillon de **facture** est portée par **6.2**. Chercher sans réseau, ou par un autre champ que le nom : hors de FR-025.
- **Parcours de référence** : FC-2, étape « retrouver un client », étendue par la recherche. `e2e` : recherche dans la liste, puis dans le choix du client d'un brouillon. `visuel` : goldens de la liste filtrée, de « aucun résultat », de « affinez ».

#### Story 3.6 — Créer un client depuis le brouillon de devis · FR-026 *(v0.6 : nouvelle ; défaut N6)*
- **Epic** : 3 — Clients · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** créer un nouveau client sans quitter le brouillon de devis que je prépare **afin de** ne pas perdre ma saisie ni la refaire.
- **Ce qui est décidé** (architecture v0.7) : **aucun mécanisme neuf**. La fiche se remplit dans un panneau **du même îlot** que le brouillon (pas de changement de page) : la saisie du brouillon reste en mémoire. À l'enregistrement : `CreerClient` (3.1) avec un identifiant tiré par l'écran (rejouable), puis `ModifierBrouillon` (4.2) avec ce client **et** toute la saisie en cours, en une écriture, depuis la version connue. Un 409 sur cette écriture ouvre le choix entre deux versions (S1) ; la fiche reste créée. En ligne seulement (N1, O1).
- **Critères Gherkin** : `Étant donné` un brouillon de devis ouvert en ligne `Quand` je choisis « nouveau client », je remplis sa fiche et j'enregistre `Alors` la fiche est créée selon les règles de 3.1, et le brouillon est rattaché à ce client, sans que ma saisie du brouillon soit perdue. · `Étant donné` une fiche incomplète (sans nom) `Quand` j'enregistre `Alors` rien n'est créé, le brouillon reste tel qu'il était, et je suis prévenu. · `Étant donné` que j'abandonne la création `Quand` je reviens au brouillon `Alors` il est tel que je l'ai laissé. · `Étant donné` une recherche de client sans résultat dans le brouillon (3.5) `Quand` je choisis de créer `Alors` le panneau s'ouvre avec le nom tapé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — client créé depuis un brouillon neuf ; depuis un brouillon « à rattacher ».
  - `@negative` — fiche sans nom ; adresse électronique mal formée ; abandon.
  - `@edge` — double appui sur « enregistrer » (une seule fiche) ; client du même nom qu'un client existant (deux fiches) ; brouillon modifié ailleurs pendant la création (409 : choix entre deux versions, S1 ; la fiche reste créée) ; réseau coupé au moment d'enregistrer (rien n'est perdu à l'écran ; la création rejouée ne double rien).
  - `@security` — la fiche appartient au créateur ; le brouillon ne peut être rattaché qu'à un client de son compte (contrôles de 1.4) ; texte piégé sans effet.
- **Couches, dans l'ordre** : F1, F2, P. Aucune route ni aucun cas d'usage nouveau.
- **Étapes (tours)** : F1 (enchaîner création rejouable et modification du brouillon depuis la version connue), F2 (panneau « nouveau client » dans l'îlot du brouillon), P → 3
- **Taille** : S (0,5 j)
- **Dépend de** : 3.1, 4.2, S1, 3.5.
- **Hors de la story** : sans réseau, la fiche notée (S2) et le brouillon préparé (4.3) restent séparés et se rattachent au retour (O1). Le panneau dans le brouillon de **facture** est porté par **6.2**.
- **Parcours de référence** : FC-2, étape « nouveau client depuis le brouillon ». `e2e` : création, abandon, 409. `visuel` : golden du panneau ouvert à 360 px.

#### Story 7.1 — Accueil : reprendre là où j'en étais · FR-060
- **Epic** : 7 — Suivi d'activité · Should
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** voir en arrivant mes derniers brouillons de devis, mes derniers clients et des raccourcis « nouveau devis » et « nouveau client » **afin de** reprendre mon travail en un geste.
- **Critères Gherkin** : `Étant donné` des brouillons et des clients `Quand` j'arrive sur l'accueil `Alors` « nouveau devis » est le premier geste proposé, et je vois les plus récents, avec pour chaque brouillon son client (ou « à rattacher ») et sa date, et j'en ouvre un en un geste. · `Étant donné` un compte neuf `Quand` j'arrive sur l'accueil `Alors` je suis guidé vers mes premières actions : décrire mon entreprise, ajouter un client.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — accueil avec des brouillons et des clients.
  - `@negative` — un brouillon supprimé entre-temps n'apparaît plus.
  - `@edge` — compte vide ; un seul élément ; un brouillon « à rattacher ».
  - `@security` — uniquement mes données ; contrôles de 1.4.
- **Couches, dans l'ordre** : A (`LireAccueil`, lecture seule), Ad (requêtes), C, F1, F2 (page « accueil »).
- **Étapes (tours)** : A, Ad, C, F1, F2, P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 4.2, 2.1.
- **Parcours de référence** : point de départ de FC-1 et de FC-2. `e2e` : accueil vide, puis fourni. `visuel` : goldens des deux. `doc-vivante` : ouvre les films de FC-1 et de FC-2.
- **À noter** *(v0.4, conflit réglé)* : défaut N11 (FR-060). Cette story livre « nouveau devis » en premier geste et la part « brouillons et clients ». Le reste de FR-060 a maintenant une story nommée : « ce qui attend une action » et « documents récents » pour les devis (**7.4**), les factures non payées (**6.7**), et le guide « choisir mon pays et mon régime » (**2.2**). Le signalement d'un brouillon « pas encore en ligne » vient avec 4.3.

#### Story 2.2 — Choisir son pays et son régime, faire ses déclarations · `[CONTRE LE PROFIL : P1, P3, P5 ; G4, G7]` · FR-011 (part « pays, régime, déclarations »), FR-060 (guide d'un compte neuf) *(v0.4 : découpée ; les identifiants sont 2.4)*
- **Epic** : 2 — Entreprise · Must
- **Place** : Lot 2 ; Sprint 3
- **En tant que** professionnel **je veux** choisir mon pays et mon régime parmi ceux que le service connaît, et faire les déclarations que la règle de mon pays prévoit **afin que** mes documents portent ce qu'elle demande.
- **Ce que le professionnel fait, et rien d'autre** : pays (parmi les profils livrés) ; régime (parmi ceux du profil) ; déclarations prévues par le profil. **Aucun taux, aucune mention, aucune monnaie saisis** : la monnaie est lue du profil.
- **Critères Gherkin** : `Étant donné` « Mon entreprise » `Quand` je choisis mon pays `Alors` seuls les profils livrés sont proposés (jamais une fixture), puis les régimes et les déclarations de ce profil. · `Étant donné` un pays choisi `Quand` je choisis mon régime `Alors` seuls les régimes du profil sont proposés, sous leurs noms d'affichage, et le service ne déduit jamais mon régime d'autre chose. · `Étant donné` un régime enregistré `Quand` j'en change `Alors` le nouveau vaut pour les documents émis ensuite. · `Étant donné` une valeur « non renseignée » `Quand` la page s'affiche `Alors` aucune zone ne la montre. · `Étant donné` un compte neuf `Quand` j'arrive sur l'accueil `Alors` le guide de démarrage propose aussi « choisir mon pays et mon régime » (FR-060).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — pays, régime, déclarations ; joué sur le profil du Niger et sur la fixture France (en essai), avec leurs valeurs attendues.
  - `@negative` — régime ou déclaration hors du profil ; pays qui n'est pas un profil livré.
  - `@edge` — profil sans déclaration (rien à déclarer, rien d'affiché) ; régime changé avant tout document.
  - `@security` — aucun taux, aucune monnaie ni aucune mention acceptés de l'écran (champ inconnu refusé) ; réglages réservés au propriétaire ; FIS1 lexical sur la page ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (pays, régime, déclarations de l'`Entreprise`), A (lire le profil de son pays, choisir), Ad (colonnes par migration additive ; HTTP), C (lecture du profil, sans liste fermée), F1, F2 (bloc « pays et régime », guide de l'accueil), P, +1 (premier écran tiré du profil) → 8
- **Taille** : L (1 j)
- **Dépend de** : S0.15, 2.1, 7.1. 7.1 pour le guide de démarrage de l'accueil.
- **Hors de la story** : les identifiants et les références bancaires (2.4). Deux critères de FR-011 ne se vérifient qu'avec une émission : le refus de changer de pays après un premier document émis (proposition R6) et « le document émis porte le régime du jour de son émission ». **Ils sont portés par 4.7**, première émission ; leur sens ne change pas.
- **Parcours de référence** : première étape de FC-6 ; FC-1 étendu. `e2e` : choix sur le profil du Niger. `visuel` : goldens du bloc « pays et régime ». `doc-vivante` : ajouté au film de FC-1.

### Sprint 4 — Prix, taxe, totaux, prélèvements

**Ce que le PO voit à la fin** : un devis chiffré sur le profil du Niger (identifiants, prix, traitements, totaux, prélèvements, net à payer, dits « indicatifs »), et la même suite sur la fixture France en essai ; FC-11, première moitié (un régime à interdictions : aucune taxe proposée ni calculée).

*6 stories, 4,75 jours, 42 tours. Ordre : 2.4 → 3.4 → 4.4 → 4.5 → 4.6 → 4.11.*

#### Story 2.4 — Déclarer ses identifiants et ses références bancaires · `[CONTRE LE PROFIL : P5 ; G7]` · FR-011 (part « identifiants ») *(v0.4 : découpée de 2.2)*
- **Epic** : 2 — Entreprise · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** enregistrer une fois les identifiants que la règle de mon pays demande, et mes références bancaires quand mon régime les demande **afin de** ne jamais les ressaisir.
- **Critères Gherkin** : `Étant donné` « Mon entreprise » `Quand` j'ouvre la zone des identifiants `Alors` les types d'identifiants du profil me sont proposés, avec leur caractère obligatoire et les documents qui les portent. · `Étant donné` un identifiant obligatoire sur un type de document `Quand` il est vide `Alors` l'enregistrement est permis, et le service le compte parmi ce qui manque pour émettre ce type, sous le nom du profil (le refus à l'émission est éprouvé par 4.7). · `Étant donné` un identifiant dont le profil ne donne pas la forme `Quand` je le saisis `Alors` aucun contrôle de forme ; `Quand` le profil en donne une `Alors` une saisie qui ne la respecte pas est refusée avec un message. · `Étant donné` un régime pour lequel le profil demande des références bancaires `Quand` j'ouvre « Mon entreprise » `Alors` je peux les saisir ; sinon aucune zone.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — identifiants et références bancaires enregistrés, sur les deux profils.
  - `@negative` — type d'identifiant inconnu du profil ; forme fausse quand le profil en donne une.
  - `@edge` — identifiant facultatif laissé vide ; révision du profil qui ajoute un identifiant obligatoire (il apparaît parmi ce qui manque) ; régime sans références bancaires (aucune zone).
  - `@security` — aucun nom d'identifiant d'un pays dans l'écran ni dans le contrat (FIS1) ; réservé au propriétaire ; table `identifiant_legal` sous politique (PRO1) ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (identifiant typé par le profil, sa forme), A, Ad (table `identifiant_legal`), C, F1, F2 (bloc « identifiants » de « Mon entreprise »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 2.2.
- **Parcours de référence** : FC-6, étape « identifiants ». `e2e`, `visuel` : bloc « identifiants » de « Mon entreprise ».

#### Story 3.4 — Renseigner les identifiants et les qualités d'un client · `[CONTRE LE PROFIL : P6, P9 ; G4, G7]` · FR-023
- **Epic** : 3 — Clients · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** enregistrer les identifiants et les qualités d'un client quand la règle de mon pays en demande **afin de** produire un document recevable et que les bons prélèvements s'appliquent.
- **Critères Gherkin** : `Étant donné` une fiche client `Quand` je l'ouvre en modification `Alors` les types d'identifiants du profil pour un client me sont proposés, avec leur caractère obligatoire, en distinguant particulier et entreprise quand le profil le fait. · `Étant donné` un identifiant facultatif vide `Quand` un document est émis `Alors` il ne porte ni l'identifiant ni un emplacement vide. · `Étant donné` une qualité prévue par le profil `Quand` je la déclare `Alors` elle est gardée et les documents émis ensuite en tiennent compte ; le service ne la déduit jamais.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — identifiants et qualité enregistrés, sur les deux profils.
  - `@negative` — type d'identifiant ou qualité hors du profil ; forme fausse quand le profil en donne une.
  - `@edge` — particulier sans identifiant ; qualité retirée puis déclarée à nouveau ; client particulier et client entreprise quand le profil les distingue.
  - `@security` — réservé au propriétaire de la fiche ; aucun nom d'identifiant d'un pays dans l'écran ni dans le contrat (FIS1) ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (identifiants du client typés par le profil, qualités), A, Ad (`identifiant_legal` pour un client ; qualités), C, F1, F2 (fiche client), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 2.4, 3.3.
- **Hors de la story** *(v0.4)* : l'effet d'un identifiant absent sur un prélèvement (4.11) ; « qualité retirée après un document émis : le document ne change pas » (4.7) ; une fiche créée sans réseau puis complétée en ligne (S2, qui vient après). Leur sens ne change pas : ils sont éprouvés là où ils deviennent vérifiables.

#### Story 4.4 — Saisir les prix et les remises des lignes · `[CONTRE LE PROFIL : P1 ; G6, G7]` · FR-033 · `[PROPOSITION DU PM : N13]`
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** indiquer le prix unitaire de chaque ligne et une remise éventuelle **afin de** chiffrer ma proposition.
- **Critères Gherkin** : `Étant donné` une ligne `Quand` je saisis son prix `Alors` il s'entend hors taxe, dans la monnaie du profil, gardé en entier d'unités mineures dont le nombre de décimales est lu du profil. · `Étant donné` un prix plus fin que l'unité mineure `Quand` j'enregistre `Alors` il est refusé, jamais arrondi en silence. · `Étant donné` une ligne sans prix `Quand` elle est affichée `Alors` le prix est « non renseigné », jamais zéro, et le brouillon n'est pas complet. · `Étant donné` un montant affiché `Quand` il est montré `Alors` sa forme vient du profil. · *(v0.5, correction S5 ; proposition du PM, N13)* `Étant donné` une ligne `Quand` je lui donne une remise `Alors` la remise se saisit **en montant** (même forme qu'un prix : entier d'unités mineures, monnaie et décimales du profil), au plus égale au brut de la ligne ; **aucune remise en pourcentage n'est proposée ni acceptée** tant que N13 n'est pas tranchée.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prix et remise en montant sur le profil du Niger (sans décimale) et sur la fixture France (deux décimales).
  - `@negative` — prix négatif ; prix qui n'est pas un nombre ; prix trop fin ; remise supérieure au brut ; remise envoyée en pourcentage (champ inconnu, refusé) ; prix au-delà de la borne technique.
  - `@edge` — prix nul (distinct de « non renseigné ») ; prix à la borne ; remise égale au brut ; quantité à virgule et prix entier.
  - `@security` — valeur démesurée refusée sans dépassement ; aucun flottant ni décimal dans les échanges, la base ou l'écran ; monnaie autre que celle du profil refusée ; prix réservés au propriétaire.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (prix unitaire en `Montant`, remise, « non renseigné »), A, Ad (colonnes de `ligne_devis`), C (montant : entier, code, décimales), F1, F2 (saisie, forme du profil), P, +1 (premier montant saisi de bout en bout) → 8
- **Taille** : L (1 j)
- **Dépend de** : S0.11, S0.15, 2.2, 4.2.
- **Note** : forme de la remise : question N13 du PRD ; la story suit la **proposition du PM** (en montant, aucun arrondi ajouté), écrite en critère en v0.5 pour que l'agent ne choisisse pas le pourcentage. Une réponse « pourcentage » du PO serait une révision de la story (un arrondi de plus dans la chaîne). Sans réseau, le prix se saisit et se garde ; rien ne se calcule (4.3).

#### Story 4.5 — Indiquer le traitement de taxe d'une ligne · `[CONTRE LE PROFIL : P3, P4, P9 ; G7, G8]` · FR-034, FR-070 (part « choix du traitement », v0.6.2)
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** indiquer comment chaque ligne est traitée au regard de la taxe sur la valeur ajoutée, parmi les seuls traitements que la règle de mon pays permet à mon régime **afin de** produire un document juste.
- **Critères Gherkin** : `Étant donné` un régime qui facture la taxe `Quand` je choisis le traitement d'une ligne `Alors` seuls les traitements que le profil **propose** pour ce régime sont offerts, sous leur libellé du profil. · `Étant donné` un régime qui ne facture pas la taxe `Quand` je prépare une ligne `Alors` aucun choix ni aucun champ de taxe n'existe ; la ligne reçoit le traitement que le profil impose. · `Étant donné` une ligne sans traitement choisi `Quand` elle est relue `Alors` elle reste « non renseignée » et le brouillon n'est pas complet. · `Étant donné` un profil qui a besoin de la nature de l'opération `Quand` je prépare une ligne `Alors` je la choisis parmi celles du profil ; sinon rien n'est demandé. · *(v0.4, FR-070)* `Étant donné` un régime qui porte des interdictions `Quand` je saisis un texte libre (désignation, note, conditions) `Alors` l'écran me prévient que ce texte n'est pas contrôlé et qu'il ne doit pas contenir ce que mon régime interdit (limite nommée : le service ne lit pas le texte libre).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — traitement choisi parmi ceux du régime, sur les deux profils ; régime sans taxe : aucun choix.
  - `@negative` — traitement hors de la liste du régime ; traitement « déclaré, non proposé » envoyé directement ; nature inconnue du profil.
  - `@edge` — régime changé entre deux saisies (les traitements devenus impossibles redeviennent « non renseignés », avec un avertissement) ; traitements différents sur un même document.
  - `@security` — traitement de taxe envoyé directement pour un régime qui ne facture pas la taxe : refusé (G8, FR-070) ; aucun taux ni code de dispositif saisi ou renvoyé par l'écran ; aucune liste fermée dans l'écran ni le contrat.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (traitement et nature de l'opération ; traitement imposé pour un régime sans taxe), A, Ad, C, F1, F2 (choix parmi ceux du régime ; avertissement sur le texte libre), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 2.2, 4.4.

#### Story 4.6 — Voir les montants et les totaux d'un devis · `[CONTRE LE PROFIL : P1, P2, P4 ; G6, G7, G8]` · FR-035 (part « totaux »), FR-070 (part « calcul »), NF-15 *(v0.4 : découpée ; prélèvements, total dû et net à payer sont 4.11)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** voir les montants de chaque ligne et les totaux de mon devis, calculés par le service selon la règle de mon pays **afin de** ne faire aucun calcul à la main.
- **Critères Gherkin** : `Étant donné` un brouillon en ligne complet `Quand` je l'enregistre ou le relis `Alors` le service renvoie les montants des étapes 1 à 5 de la chaîne du socle (lignes, total hors taxe, taxe par traitement, total toutes taxes) et l'écran les affiche tels quels, dits « indicatifs », dans la forme du profil. · `Étant donné` une ligne sans prix ou sans traitement `Quand` le brouillon est relu `Alors` les totaux qui en dépendent ne sont ni calculés ni montrés, et l'écran dit ce qui manque. · `Étant donné` un régime qui ne facture pas la taxe `Quand` les totaux sont montrés `Alors` aucune ligne, aucun taux ni aucun montant de taxe (FR-070). · `Étant donné` le code des écrans `Quand` `verify` tourne `Alors` il n'y trouve aucun calcul de montant (NF-15, mesure a).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — la **même suite** sur le profil du Niger et sur la fixture France, comparée aux valeurs attendues de chaque profil, dont l'exemple officiel retenu pour le Niger.
  - `@negative` — total envoyé par l'écran : jamais repris ; deux monnaies ; ligne sans traitement.
  - `@edge` — quantité à virgule ; cinquante lignes de traitements différents ; arrondi pile sur la demie (défaut du socle nommé) ; borne technique des montants.
  - `@security` — calcul par le service seul ; aucun flottant ; contrôle `verify` : aucun calcul de montant dans le code des écrans ; aucune valeur de pays dans le code du calcul (FIS1 sur ses trois contrôles).
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, H, P.
- **Étapes (tours)** : A (lire un brouillon avec ses montants, par la chaîne du cœur), Ad (HTTP), C (montants dans le contrat), F1, F2 (montants indicatifs, ce qui manque), H (contrôle `verify` : aucun calcul de montant dans les écrans), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : S0.16, 4.4, 4.5.
- **Hors de la story** : prélèvements, total dû et net à payer (4.11) ; aucun montant hors réseau (4.3, qui vient après).
- **Parcours de référence** : FC-6, étape « chiffrer » ; FC-11 « un régime à interdictions » (préparer sans aucune taxe). `visuel` : goldens des totaux sur les deux profils.

#### Story 4.11 — Voir les prélèvements, le total dû et le net à payer d'un devis · `[CONTRE LE PROFIL : P5, P6, P9 ; G6, G7]` · FR-035 (part « prélèvements »), FR-071 (part « ajouté au dû, net à payer ») *(v0.4 : découpée de 4.6)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 2 ; Sprint 4
- **En tant que** professionnel **je veux** voir sur mon devis les prélèvements que la règle de mon pays y ajoute, et ce que mon client me paiera réellement **afin de** proposer un prix juste.
- **Critères Gherkin** : `Étant donné` un prélèvement actif **ajouté au dû** dont la condition est remplie (déclaration de l'émetteur, identifiant ou qualité du client, nature de la ligne) `Quand` le devis est calculé `Alors` il apparaît sur une ligne distincte, sous le libellé du profil, et entre dans le total dû. · `Étant donné` un prélèvement dont le taux dépend de la présence d'un identifiant du client `Quand` il est absent `Alors` le calcul suit la valeur que le profil prévoit pour ce cas *(critère venu de 3.4)*. · `Étant donné` une **retenue du client** dont la condition est remplie `Quand` les totaux sont montrés `Alors` le **net à payer attendu** apparaît, distinct du total dû ; sinon il est absent. · `Étant donné` un prélèvement « déclaré, inactif » `Quand` le devis est calculé `Alors` il n'a aucun effet. · `Étant donné` une exclusion ou une dispense que le profil permet à l'émetteur de déclarer pour un document `Quand` je la déclare `Alors` elle est gardée avec ce qui l'a motivée, et le service ne la vérifie pas (l'instantané la garde à l'envoi : 4.7).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prélèvement ajouté au dû déclenché par une déclaration de l'émetteur ; retenue du client déclenchée par sa qualité, net à payer attendu distinct ; sur le profil du Niger, comparés aux valeurs attendues.
  - `@negative` — prélèvement inactif : aucun effet ; condition non remplie : aucun effet ; net à payer envoyé par l'écran : ignoré.
  - `@edge` — liste vide (fixture France) : aucune ligne de prélèvement, aucun net à payer ; plusieurs prélèvements ; assiette « toutes taxes » et assiette « hors taxe » ; seuil atteint exactement ; identifiant du client absent.
  - `@security` — aucun libellé, taux, seuil ni nom de prélèvement dans le code, le contrat ou l'écran (FIS1) ; aucun prélèvement actif ajouté ou retiré autrement que par les déclarations du profil ; aucun montant de prélèvement repris de l'écran.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (conditions du document : déclarations, identifiants et qualités du client, nature des lignes), Ad, C, F1, F2 (lignes de prélèvement, total dû, net à payer), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 4.6, 3.4, 2.2.
- **Parcours de référence** : FC-6, étape « chiffrer », sur le profil du Niger. `visuel` : goldens avec et sans net à payer.

## Lot 3 — Je travaille sans réseau, et je reprends mes prestations

**Ce que le professionnel a à la fin** : sur le terrain, sans réseau, il prépare un devis avec ses prix et note un nouveau client ; au retour du réseau, tout s'enregistre une seule fois, les montants apparaissent, il rattache le devis. *(v0.6)* En ligne, il garde ses prestations habituelles et les ajoute en un geste à un brouillon. Avec ce lot, la **première tranche** du PRD (§ 13) est complète.

### Sprint 5 — Sans réseau, et mes prestations habituelles

**Ce que le PO voit à la fin** : FC-3 complet : couper le réseau, préparer un devis avec ses prix (aucun montant montré) et une fiche client, rétablir le réseau, les retrouver une seule fois avec leurs montants, rattacher ; puis se déconnecter avec un élément en attente. *(v0.6)* « Mes prestations » : en enregistrer une, l'ajouter à un brouillon, saisir la quantité, voir les montants du service.

*5 stories, 3,75 jours, 29 tours. Ordre : S6 → 4.3 → S2 → 4.10 → 4.13.*

#### Story S6 — Ouvrir le service sans réseau · décision N1 · FR-039
- **Epic** : 4 — Devis · Must
- **Place** : Lot 3 ; Sprint 5
- **En tant que** professionnel **je veux** que le service s'ouvre sur mon téléphone même sans réseau, et qu'il me dise clairement que je suis hors réseau **afin de** pouvoir travailler sur le terrain.
- **Provenance** : neuf. Ni le kit ni Carnet n'ont rien sur ce sujet.
- **Critères Gherkin** : `Étant donné` que j'ai déjà ouvert le service sur cet appareil avec du réseau `Quand` je l'ouvre sans réseau `Alors` les pages s'affichent et un bandeau dit « hors réseau ». · `Étant donné` que je suis hors réseau `Quand` j'ouvre une page qui montre des données en ligne (mes clients, mes devis) `Alors` elle dit qu'il faut du réseau pour les voir, et ne montre rien d'ancien. · `Étant donné` une nouvelle version du service `Quand` je l'ouvre avec du réseau `Alors` les pages gardées sur l'appareil sont remplacées.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — ouverture sans réseau après une première visite ; bandeau présent, puis absent au retour du réseau.
  - `@negative` — appareil qui n'a jamais ouvert le service : rien ne s'ouvre, et c'est attendu ; page jamais visitée : message clair.
  - `@edge` — réseau qui va et vient ; mise à jour du service pendant une saisie ; mémoire de l'appareil pleine.
  - `@security` — **aucune réponse du service n'est gardée sur l'appareil** (ni clients, ni devis, ni session) ; après déconnexion, l'ouverture sans réseau montre la page de connexion et rien d'autre ; la politique de sécurité du contenu tient hors réseau.
- **Couches, dans l'ordre** : F2 (service worker, bandeau d'état du réseau).
- **Étapes (tours)** : F2 (pages gardées sur l'appareil), F2 (état du réseau), F2 (remplacement à la mise à jour), P, +1 → 5
- **Taille** : M (0,75 j)
- **Dépend de** : 7.1, S0.13.
- **Parcours de référence** : FC-3, première étape. `e2e` : coupure du réseau par le harnais. `visuel` : goldens du bandeau et de la page « il faut du réseau ». `doc-vivante` : ouvre le film de FC-3.

#### Story 4.3 — Préparer un brouillon de devis sans connexion · FR-032 · NF-15 *(réécrite en v0.4 : placée après les prix, critères alignés sur FR-032 du PRD v0.3)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 3 ; Sprint 5
- **En tant que** professionnel **je veux** préparer un nouveau devis quand je n'ai pas de réseau, sans client, et lui donner son client au retour du réseau **afin de** ne pas attendre d'être revenu en ville.
- **Provenance** : neuf.
- **Critères Gherkin** :
  - `Étant donné` que je me suis déjà connecté sur cet appareil et que le réseau manque `Quand` je prépare un nouveau brouillon (lignes avec désignation, quantité, unité et prix unitaire ; validité, notes, conditions) et que je l'enregistre `Alors` il est gardé en attente sur l'appareil, **sans client**, l'écran ne m'en propose aucun, et je vois qu'il n'est « pas encore en ligne ».
  - `Étant donné` que le réseau manque `Quand` je saisis ou modifie des lignes `Alors` **aucun total ni aucun montant calculé n'est montré** ; l'écran dit que les montants seront calculés une fois en ligne (NF-15, G6). Aucun traitement de taxe n'est proposé : il se choisit une fois en ligne (proposition du PM, FR-032).
  - `Étant donné` que le réseau manque `Quand` une ligne a une quantité nulle ou une désignation vide `Alors` elle est refusée dès la saisie, comme en ligne (4.1).
  - `Étant donné` un brouillon en attente sur l'appareil `Quand` le réseau revient et que le service est ouvert `Alors` il s'enregistre en ligne sans ressaisie, **une seule fois**, l'indication « pas encore en ligne » disparaît, il apparaît « à rattacher » dans mes devis, et les montants que le service sait calculer **sans traitement de taxe** apparaissent : montants nets des lignes et total hors taxe *(précisé en v0.5, correction S10)*. Les taxes, et ce qui en dépend, apparaissent une fois le traitement de chaque ligne choisi en ligne (4.5, 4.6) ; **sauf pour un régime à traitement imposé**, où tout se calcule dès le retour du réseau.
  - `Étant donné` ce brouillon « à rattacher » `Quand` je lui choisis un client (écran de 4.2) `Alors` il est rattaché.
  - `Étant donné` un brouillon en attente `Quand` le service le refuse au retour du réseau `Alors` il reste sur l'appareil, avec le motif, et je suis prévenu.
  - `Étant donné` un brouillon en attente `Quand` je demande à me déconnecter `Alors` je suis prévenu qu'il n'est pas encore en ligne (la suite est 4.10).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon préparé sans réseau et sans client, avec ses prix, retrouvé en ligne « à rattacher » avec ses montants nets et son total hors taxe, puis rattaché ; traitements choisis en ligne, taxes et total toutes taxes montrés ensuite ; même parcours pour un régime à traitement imposé (tout calculé dès le retour).
  - `@negative` — refus du service au retour du réseau, sans perte ; enregistrement sur l'appareil impossible : je suis prévenu aussitôt, rien n'est donné pour gardé ; appareil jamais connecté ; quantité nulle saisie hors réseau : refusée sur l'appareil.
  - `@edge` — coupure pendant l'envoi (pas de doublon) ; plusieurs brouillons en attente ; service fermé puis rouvert avant le retour du réseau ; mémoire de l'appareil pleine ; **session arrivée à échéance pendant l'absence de réseau** : le brouillon reste en attente, je me reconnecte, il part ; prix saisi hors réseau dans une forme que le service refuse au retour (le brouillon reste sur l'appareil avec le motif) ; l'accueil et la liste des devis signalent les brouillons « pas encore en ligne ».
  - `@security` — un brouillon en attente n'est ni montré ni envoyé sous un autre compte ouvert ensuite sur le même appareil ; il ne s'enregistre que sur le compte de son auteur ; aucune liste de clients ni aucune donnée en ligne n'est gardée sur l'appareil ; **aucun code de calcul de montant côté appareil** (contrôle `verify` posé par 4.6) ; aucun total envoyé par l'appareil n'est accepté par le service.
- **Couches, dans l'ordre** : F1, F2, P.
- **Étapes (tours)** : F1 (rejeu d'une création par le client généré), F2 (attente sur l'appareil), F2 (écran « nouveau devis » hors réseau : lignes et prix, sans client ni traitement), F2 (aucun montant hors réseau ; montants au retour), F2 (cloisonnement par compte, échec d'enregistrement local), F2 (signalements à l'accueil et dans la liste), P, +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : S6, 4.2, 7.1, 4.4, 4.6. 4.4 et 4.6 : les prix se saisissent hors réseau, les montants apparaissent au retour.
- **Hors de la story** : ce qui se passe **après** l'avertissement de déconnexion (défaut O2) : 4.10. La fiche client créée sans réseau : S2. Relire ou modifier l'existant sans réseau : hors de la première version (N1).
- **Parcours de référence** : FC-3 (« sans réseau »), prolongé jusqu'au rattachement, montants compris. `e2e` : coupure, saisie avec prix, aucun montant, retour, un seul brouillon en ligne avec ses montants, rattachement ; second compte sur le même appareil. `visuel` : goldens de « nouveau devis » hors réseau et de l'indication « pas encore en ligne ». `doc-vivante` : film de FC-3.
- **À noter** : le service n'a rien de nouveau à faire : il reçoit une création rejouable comme une autre. Limite connue et nommée par ADR-009 : une personne qui fouille le navigateur d'un téléphone déverrouillé peut lire ce qui est en attente ; ce risque reste à faire accepter par le PO avant de vrais utilisateurs. **Pourquoi après les prix** *(v0.4)* : placée avant 4.4, l'écran hors réseau aurait été refait par 4.4 pour y ajouter les prix, et le critère « aucun montant » se serait vérifié à vide.

#### Story S2 — Créer une fiche client sans connexion · décision N1 · FR-024
- **Epic** : 3 — Clients · Must
- **Place** : Lot 3 ; Sprint 5
- **En tant que** professionnel **je veux** noter un nouveau client quand je n'ai pas de réseau **afin de** ne pas perdre ses coordonnées en attendant.
- **Critères Gherkin** : `Étant donné` que le réseau manque `Quand` j'enregistre un nouveau client `Alors` sa fiche est gardée en attente sur l'appareil et je vois qu'elle n'est « pas encore en ligne ». · `Étant donné` une fiche en attente `Quand` le réseau revient `Alors` elle s'enregistre en ligne une seule fois et apparaît dans mes clients. · `Étant donné` une fiche et un brouillon en attente `Quand` le réseau revient `Alors` chacun s'enregistre, dans n'importe quel ordre, et le brouillon reste « à rattacher ».
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fiche créée hors réseau, retrouvée en ligne.
  - `@negative` — nom vide : refusé dès l'appareil ; refus du service au retour du réseau : la fiche reste en attente, avec le motif.
  - `@edge` — coupure pendant l'envoi (pas de doublon) ; plusieurs fiches en attente ; fiche créée sans réseau puis complétée en ligne avec ses identifiants et qualités (3.4 ; cas venu de 3.4) ; même nom qu'un client déjà en ligne (deux fiches, comme en ligne).
  - `@security` — fiche en attente ni montrée ni envoyée sous un autre compte ; texte piégé sans effet.
- **Couches, dans l'ordre** : F1 (rejeu), F2 (écran « nouveau client » hors réseau, signalement dans la liste).
- **Étapes (tours)** : F1 (rejeu), F2 (mise en attente), F2 (signalement), P → 4
- **Taille** : S (0,5 j)
- **Dépend de** : 4.3, 3.1.
- **Hors de la story** : rattacher d'office un brouillon à une fiche créée sans réseau (écarté par O1) ; la déconnexion avec une fiche en attente (défaut O2, story 4.10) ; identifiants et qualités du client (3.4, en ligne).
- **Parcours de référence** : FC-3, étendu à la fiche client. `e2e` : fiche et brouillon créés hors réseau, retour, rattachement du brouillon à cette fiche. `visuel` : golden de « nouveau client » hors réseau. `doc-vivante` : ajouté au film de FC-3.

#### Story 4.10 — Se déconnecter alors qu'un élément n'est pas encore en ligne · défaut O2 · FR-008
- **Epic** : 4 — Devis · Must
- **Place** : Lot 3 ; Sprint 5
- **En tant que** professionnel **je veux** savoir ce que devient un brouillon ou une fiche client resté en attente sur mon appareil quand je me déconnecte **afin de** ne rien perdre sans le savoir, et de ne rien laisser à la personne qui prendrait le téléphone après moi.
- **Critères Gherkin** : `Étant donné` au moins un élément « pas encore en ligne » `Quand` je demande à me déconnecter `Alors` le service me dit combien d'éléments ne sont pas en ligne et propose d'attendre leur envoi. · `Quand` j'attends et que le réseau est là `Alors` ils partent, puis je suis déconnecté. · `Quand` je confirme la déconnexion `Alors` les éléments en attente sont effacés de l'appareil et rien ne reste consultable.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — attendre l'envoi puis être déconnecté ; confirmer et ne rien laisser.
  - `@negative` — déconnexion abandonnée : rien n'est effacé.
  - `@edge` — plusieurs éléments ; déconnexion sans réseau (seuls « confirmer » et « rester » sont proposés) ; un élément qui part pendant l'avertissement.
  - `@security` — aucun élément lisible par le compte suivant ; aucune trace dans le stockage de l'appareil après confirmation.
- **Couches, dans l'ordre** : F2, P.
- **Étapes (tours)** : F2 (avertissement et compte des éléments en attente), F2 (attendre l'envoi, puis déconnecter), F2 (effacement local confirmé), P → 4
- **Taille** : S (0,5 j)
- **Dépend de** : 4.3, S2.

#### Story 4.13 — Garder ses prestations habituelles et les ajouter à un brouillon · `[CONTRE LE PROFIL : P1, P4 ; G6, G7]` · FR-081 · `[PROPOSITION DU PM : FR-081]` *(v0.6 : nouvelle ; défaut N6)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 3 ; Sprint 5
- **En tant que** professionnel **je veux** enregistrer une fois les prestations que je propose souvent, et les ajouter en un geste à un brouillon **afin de** ne pas les ressaisir à chaque devis.
- **Ce qui est décidé** (architecture v0.7, « Prestations habituelles ») : module **`prestations`**, table **`prestation`**, hors du cœur, propriétaire et politique par ligne (PRO1). Une prestation : désignation, unité, prix unitaire hors taxe facultatif, traitement de taxe et nature facultatifs (clés du profil, P4) ; ni référence ni instantané. **Monnaie** : le professionnel n'en saisit **jamais** ; quand il saisit un prix, le service **pose** le code de la monnaie du profil à côté de l'entier, comme sur un brouillon (garde « aucune monnaie supposée »). **`AjouterPrestation`** : une ligne **copiée** en fin de brouillon, avec la quantité saisie, dans l'écriture du brouillon (version) ; un traitement absent de la liste du régime du jour, ou un prix d'une autre monnaie que celle du profil du jour, devient « non renseigné », avec un avertissement. Modifier ou supprimer une prestation ne touche aucune ligne. Recherche par désignation : même pliage que 3.5 (`designation_cle`), même borne (proposition du PM). En ligne seulement (N1).
- **Critères Gherkin** : `Étant donné` « Mes prestations » `Quand` j'en enregistre une avec au moins sa désignation `Alors` elle est gardée et je la retrouve sur tout appareil ; je peux la modifier et la supprimer. · `Étant donné` un brouillon de devis en ligne `Quand` j'ajoute une prestation habituelle `Alors` une ligne est ajoutée avec ses valeurs, je saisis la quantité, et la ligne suit ensuite les règles de toute ligne (4.1, 4.4, 4.5) ; ses montants sont calculés par le service (4.6). · `Étant donné` une prestation modifiée ou supprimée `Quand` je relis un brouillon ou un document qui l'a reprise `Alors` sa ligne ne change pas : la ligne est une copie, pas un renvoi. · `Étant donné` une prestation dont le traitement de taxe n'est pas proposé pour mon régime du jour `Quand` je l'ajoute `Alors` la ligne reçoit « non renseigné » et je suis prévenu. · `Étant donné` un prix saisi dans une prestation `Quand` il est gardé `Alors` sa monnaie est celle du profil, posée par le service, jamais envoyée par l'écran *(v0.6 : voir « En v0.6 », point 1)*.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prestation enregistrée, ajoutée à un brouillon, quantité saisie, montants calculés par le service, sur les deux profils avec leurs valeurs attendues.
  - `@negative` — désignation vide ; prix négatif ou plus fin que l'unité mineure (4.4) ; traitement hors de la liste du régime ; ajout hors réseau (non proposé : la liste est en ligne, N1).
  - `@edge` — aucune prestation (la liste invite à en créer) ; prestation sans prix (la ligne montre « non renseigné ») ; changement de régime ; prix d'une autre monnaie (non repris, avertissement) ; plusieurs centaines de prestations (recherche par désignation, proposition du PM) ; double appui sur « ajouter » (une seule ligne : écriture depuis la version connue) ; brouillon modifié ailleurs pendant l'ajout (409, S1).
  - `@security` — prestations visibles et modifiables par leur seul propriétaire (PRO1, contrôles de 1.4) ; texte piégé sans effet ; aucun taux ni aucune monnaie **saisis** dans une prestation, champ inconnu refusé (FIS1).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (`Prestation` : désignation, unité, prix facultatif à monnaie posée, traitement et nature facultatifs), A (créer, modifier, supprimer, lister et chercher), A (`AjouterPrestation` : copie dans l'écriture du brouillon, contrôles du traitement et de la monnaie, avertissements), Ad (table `prestation`, politique, `designation_cle`), C, F1, F2 (« Mes prestations » ; « ajouter une prestation » dans le brouillon), P → 8
- **Taille** : L (1 j)
- **Dépend de** : 4.3, 4.4, 4.5, 3.5. 4.3 pour le cas hors réseau ; 3.5 pour le pliage.
- **Hors de la story** : l'ajout dans un brouillon de **facture** est porté par **6.2** ; la section `prestations` de la copie, par **1.5** ; l'effacement de `prestation` à la fermeture, par **1.6**.
- **Parcours de référence** : FC-2, étape « ajouter une prestation ». `e2e` : enregistrer, ajouter, saisir la quantité, voir les montants. `visuel` : goldens de « Mes prestations » (vide, fournie) et du brouillon après l'ajout.

## Lot 4 — J'envoie mon devis, je le remets, je suis la réponse

**Ce que le professionnel a à la fin** : il envoie un devis officiel, avec sa référence ; il le remet par lien (le client accepte ou refuse avec un code), en fichier, imprimé ou par courriel ; il voit à l'accueil les devis qui attendent une réponse et suit ses documents ; *(v0.6)* il refait un devis à partir d'un ancien et retire de son fichier un client dont il n'a plus besoin. **C'est le service « en amont de la facture », complet, quelle que soit la réponse à R10.** Le Sprint 8 attend T13.

### Sprint 6 — Envoyer un devis et suivre sa réponse

**Ce que le PO voit à la fin** : FC-6 jusqu'à l'envoi ; le début de FC-8 (« le devis envoyé ne change plus, même si la fiche, le régime ou le profil changent ») ; noter l'acceptation ou le refus ; un devis expiré tout seul ; annuler un devis envoyé. Les deux stories du socle S0.19 et S0.20 ouvrent le sprint.

*6 stories, 4,75 jours, 41 tours. Ordre : S0.19 → S0.20 → 2.3 → 4.7 → 4.8 → 4.9.*

#### Story S0.19 — L'émission : un document émis ne change plus et porte une référence sans trou · `[CONTRE LE PROFIL : P7, P8, P11, P12, P14 ; G1, G3, G4, G5]` · socle (NF-11), FR-036 (part « instantané »), FR-009 (part « structure de la conservation »), FR-027 (part « colonne `client` », v0.6) *(v0.4 : première moitié de l'ancienne SP3, fabriquée juste avant 4.7 ; v0.5 : déclencheurs dans leur forme finale, ADR-017)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** qu'un document émis ne change plus jamais, porte une référence sans trou ni doublon, et garde tout ce qu'il faut pour être relu **afin de** pouvoir en répondre.
- **Provenance** : neuf (architecture v0.6, module `emission`, tables `document_emis`, `compteur_numero`, `certification`, `echeance_conservation` ; ADR-017, points 2, 4 et 5 ; ADR-016, point 3, P14).
- **Contenu** : table des documents émis **en ajout seul** ; instantané (profil : code, révision, empreinte ; version et empreinte du cœur, posées par S0.17 ; valeurs résolues ; parties ; lignes ; montants ; **date d'émission dans le fuseau P14, nom du fuseau et version de la base des fuseaux qui ont servi ; durée de conservation P11 résolue à cette date**) ; empreinte du contenu ; port `Numeroteur` et compteur verrouillé dans la transaction de l'émission (référence attribuée par le service quand le profil le dit, P8) ; états d'émission, dont « en attente de certification » et « refusé par le dispositif », portés par le socle et employés par aucun profil livré ; port `EmissionCertifiee` sans adaptateur. **Adaptateur `Horloge`** (crate `adaptateurs`, `jiff` posée par S0.15) : il donne au cœur la date calendaire d'émission dans le fuseau P14 du profil de l'émetteur ; le cœur ne lit pas l'horloge. **Colonnes** `emis_le` (date calendaire, P14) et `conservation_mois` (durée P11 du jour d'émission, en mois ; **vide si P11 est « non renseigné »**) sur `document_emis` : des données figées, jamais une durée dans une migration (FIS1). **Déclencheurs des tables en ajout seul, dans leur forme finale** (ADR-017, point 4), écrits comme une fonction commune que chaque table en ajout seul créée plus tard reprend (`reponse_devis` 4.8, `trace_remise` 5.4, `image_emise` et `image_document` S4, `paiement` 6.6) : **modification toujours refusée** ; **suppression refusée sauf** compte « fermé » (lu dans `compte`), lendemain de la plus tardive des échéances du document (comparée à `CURRENT_DATE`, ni `NOW()` ni réglage de date), et ligne plus citée (clés étrangères en `RESTRICT`). La condition n'est jamais vraie tant que l'état « fermé » n'existe pas (1.6) : **pas de second déclencheur à écrire plus tard**, donc pas de migration qui affaiblit une garantie. **Table `echeance_conservation`**, vide, en ajout seul : elle nomme son document par son identifiant, sans clé étrangère ; insertion refusée si le compte n'est pas fermé, si `conservation_mois` est vide, si l'échéance précède l'émission augmentée de la durée, ou si elle précède une échéance déjà écrite (une échéance ne recule jamais) ; suppression permise seulement si le compte est fermé et que le document nommé n'existe plus. **Règle de structure** : aucune table en ajout seul ne cite une table effaçable (`document_emis` ne cite que `compte` et un autre `document_emis`). *(v0.6, architecture v0.7, ADR-017 amendée)* **Colonne `client`** sur `document_emis` : l'identifiant du client au moment de l'émission, **sans clé étrangère** (comme `echeance_conservation` nomme son document) ; elle dit qu'un client est cité par un document émis (3.7) sans faire citer une table effaçable ; après la fermeture, elle ne désigne plus rien et ne porte aucune donnée personnelle. **Contrôle G2 étendu** dans `verify` : il refuse toute migration et tout code qui désactive, supprime ou remplace ces déclencheurs, hors d'une migration nommée qui les recrée à l'identique (ADR-017, point 4, « Limite nommée »). **Aucun écran** : le premier usage est 4.7.
- **Critères Gherkin** *(premier critère réécrit en v0.5, demande de l'Architecte ; voir « En v0.5 » : la suppression n'est plus refusée « toujours »)* : `Étant donné` un document émis `Quand` on tente de le **modifier**, par le service ou directement en base `Alors` c'est **toujours** refusé. · `Étant donné` un document émis `Quand` on tente de le **supprimer**, par le service ou directement en base `Alors` c'est refusé **hors du seul chemin de l'ADR-017** (point 4 : compte fermé, lendemain de l'échéance, document plus cité) ; pour un compte actif, c'est refusé dans les deux modes d'isolation. · `Étant donné` une émission `Quand` l'instantané est pris `Alors` la date d'émission est la date calendaire dans le fuseau P14 du profil de l'émetteur, reçue de l'`Horloge`, et l'instantané porte le nom du fuseau, la version de la base et la durée P11 du jour ; `emis_le` et `conservation_mois` reprennent ces valeurs. · *(v0.6)* `Étant donné` une émission pour un client `Quand` le document est émis `Alors` la colonne `client` porte l'identifiant de ce client, celui que l'instantané nomme, **sans clé étrangère** ; une modification ou une suppression ultérieure de la fiche ne la change pas et n'est pas refusée par elle. · `Étant donné` un profil dont P11 est « non renseigné » `Quand` un document est émis `Alors` `conservation_mois` est vide, et aucune échéance ne pourra être écrite pour lui. · `Étant donné` une table en ajout seul `Quand` une migration ou un code tente d'en désactiver ou d'en remplacer les déclencheurs `Alors` `verify` échoue (G2 étendu). · `Étant donné` une table en ajout seul `Quand` elle porte une clé étrangère vers une table effaçable `Alors` le contrôle structurel échoue. · `Étant donné` des émissions simultanées pour un même émetteur et un même type `Quand` elles aboutissent `Alors` les références sont uniques, continues et dans l'ordre des dates. · `Étant donné` une émission refusée `Quand` elle échoue `Alors` aucune référence n'est consommée. · `Étant donné` un document émis `Quand` on le relit après une révision du profil, une modification de fiche ou un changement de régime `Alors` il est identique, et son instantané porte la version et l'empreinte du cœur qui l'a produit.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — émission d'un document d'essai sur les deux profils ; relecture de l'instantané (date, fuseau, version de la base, durée P11) ; `emis_le` et `conservation_mois` égaux à l'instantané.
  - `@negative` — mise à jour directe en base : refusée, toujours ; suppression directe en base pour un compte actif : refusée, **dans le mode par rôle et dans le mode sans rôle** ; insertion dans `echeance_conservation` pour un compte actif : refusée ; émission d'un document incomplet : refusée, aucune référence consommée ; migration d'essai qui désactive un déclencheur : `verify` échoue (G2 étendu).
  - `@edge` — cent émissions simultanées (aucun trou, aucun doublon) ; changement d'année (choix du socle en attendant R5) ; émission à 23 h 30, heure de Paris, un soir de changement d'heure (fixture France) : date calendaire du fuseau P14, pas celle de la base ; P11 « non renseigné » : `conservation_mois` vide ; état « en attente de certification » jamais atteint par un profil livré.
  - `@security` — référence jamais choisie par l'écran ; aucun réglage de session ni aucune horloge injectée ne lève le refus ; aucune durée de conservation écrite dans une migration (FIS1 structurel) ; table d'essai en ajout seul avec une clé étrangère vers `client` : contrôle structurel en échec ; *(v0.6)* la colonne `client` n'a aucune clé étrangère (contrôle structurel) ; table sous politique du propriétaire (PRO1) ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, H.
- **Étapes (tours)** : D (`DocumentEmis`, `Instantane` avec date, fuseau et durée P11, états d'émission, port `EmissionCertifiee`), A (émission générique, port `Numeroteur`, date reçue de l'`Horloge`), Ad (`Horloge` : date calendaire dans le fuseau P14, base embarquée), Ad (table en ajout seul, colonnes `emis_le`, `conservation_mois` et, *v0.6*, `client`, fonction de déclencheur commune dans sa forme finale), Ad (`echeance_conservation` vide et ses déclencheurs ; règle des clés étrangères), Ad (compteur verrouillé, émissions simultanées), H (G2 étendu et contrôle structurel des clés étrangères dans `verify` ; preuve des refus dans les deux modes dans `integration`), +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : S0.9, S0.12, S0.15, S0.17.
- **Hors de la story** : le contrôle des interdictions avant de sceller (S0.20) ; tout écran (4.7, 6.3) ; l'état « fermé » et l'écriture des échéances (1.6) ; la tâche d'effacement et les cas de suppression **acceptée** (1.7, avec des données antidatées).

#### Story S0.20 — Ce qu'un profil interdit ne s'émet pas · `[CONTRE LE PROFIL : P3 ; G8]` · FR-070 (part « contrôle ») *(v0.4 : seconde moitié de l'ancienne SP3)*
- **Epic** : 0 — Socle · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** que le service m'empêche d'émettre un document que la loi de mon pays interdit à mon régime **afin de** ne jamais commettre, par le service, une infraction que je ne connais pas.
- **Provenance** : neuf (ADR-016, points 2 et 4 ; architecture v0.5, Couche 1).
- **Critères Gherkin** : `Étant donné` un document prêt à être émis `Quand` l'émission est demandée `Alors` le service contrôle **tout ce qu'il écrit** (lignes, totaux, libellés, mentions, gabarit) contre les interdictions du régime du jour de l'émission, **avant de sceller l'instantané**. · `Étant donné` un document qui toucherait une interdiction `Quand` le contrôle échoue `Alors` l'émission est refusée avec un message qui nomme l'interdiction, rien n'est émis et aucune référence n'est consommée.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — document d'un régime à interdictions émis sans rien d'interdit ; même document sur la fixture France (liste vide, rien de refusé).
  - `@negative` — mention interdite introduite dans un instantané d'essai : émission refusée, nommée.
  - `@edge` — révision du profil qui ajoute une interdiction (un brouillon conforme hier est refusé aujourd'hui, avec le nom de l'interdiction) ; liste d'interdictions vide.
  - `@security` — **un cas `@security` par interdiction de chaque profil livré**, produit depuis le profil (ajouter une interdiction ajoute son cas) ; aucun contournement par le contrat (champ inconnu refusé).
- **Couches, dans l'ordre** : D, A, H.
- **Étapes (tours)** : D (contrôle des interdictions sur l'instantané), A (refus nommé avant de sceller, sans consommer de référence), H (un cas `@security` par interdiction de chaque profil livré, tiré du profil), +1 → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.19, S0.16.
- **Hors de la story** : l'absence de tout champ et de tout montant de taxe pour un régime qui ne facture pas la taxe (4.5, 4.6) ; le refus à l'émission d'une facture, éprouvé par 6.3 ; l'avertissement sur le texte libre (4.5).

#### Story 2.3 — Voir, et régler si le profil le permet, la forme de ses numéros · `[CONTRE LE PROFIL : P8 ; G1, G3]` · FR-012
- **Epic** : 2 — Entreprise · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** que mes documents portent des numéros conformes à la règle de mon pays **afin de** remettre des documents recevables.
- **Critères Gherkin** : `Étant donné` un profil qui ne permet aucun réglage `Quand` j'ouvre la zone « numérotation » `Alors` je vois comment mes documents seront numérotés, sans rien à régler. · `Étant donné` un profil qui permet un réglage `Quand` je le fais `Alors` il vaut pour les documents émis ensuite, sans toucher aux documents émis. · `Étant donné` un réglage qui casserait la suite `Quand` je l'enregistre `Alors` il est refusé, sauf si le profil le permet expressément.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — lecture sur le profil du Niger ; réglage permis sur un profil d'essai.
  - `@negative` — réglage que le profil ne permet pas ; préfixe ou masque hors de ce qu'il autorise.
  - `@edge` — réglage changé entre deux émissions (suite continue) ; passage d'une année à l'autre (choix du socle en attendant R5).
  - `@security` — réglage réservé au propriétaire, sans effet sur les documents émis ; aucun numéro choisi par l'écran.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (réglages que P8 permet ; refus de casser la suite), A (lire et régler la numérotation), Ad, C, F1, F2 (zone « numérotation » de « Mon entreprise »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 2.2, S0.19.
- **Note** : au Niger aujourd'hui, le profil ne permet aucun réglage (choix du socle : une suite par type de document, sans remise à zéro ; R5). *(v0.4)* Elle reste à part et entière : le réglage, inutile au Niger, est exigé par FR-012 et s'éprouve sur un profil d'essai. Elle vient avec la première émission (Sprint 6), là où la forme du numéro se voit.

#### Story 4.7 — Envoyer un devis · `[CONTRE LE PROFIL : P5, P6, P7, P8, P12 ; G1, G3, G4, G8]` · FR-036, FR-011 (critères reportés) *(v0.5 : cas de test des critères reportés, correction S1 ; passe en L)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** rendre mon devis officiel **afin de** le remettre à mon client.
- **Brouillon complet** : client ; au moins une ligne ; chaque ligne avec désignation, quantité strictement positive, prix et traitement (sauf régime sans taxe) ; identifiants que le profil exige sur un devis ; aucune interdiction touchée.
- **Critères Gherkin** : `Étant donné` un brouillon complet `Quand` je l'envoie `Alors` il passe à « envoyé », reçoit sa référence unique, chronologique et continue selon le profil, ses montants sont recalculés avec les valeurs du profil à la date d'envoi, et son instantané est pris. · `Étant donné` un brouillon incomplet ou « à rattacher » `Quand` je tente de l'envoyer `Alors` c'est refusé, avec la liste de ce qui manque. · `Étant donné` un devis envoyé `Quand` je tente de le modifier ou de le remettre en brouillon `Alors` c'est refusé, par le service et par la base. · `Étant donné` un devis envoyé `Quand` la fiche client, l'identité ou le profil changent `Alors` le devis ne change pas. · `Étant donné` un profil avec dispositif d'émission certifiée `Quand` j'envoie un devis `Alors` il ne passe pas par le dispositif et ne porte aucun avertissement (devis hors certification). · *(v0.4, critères reportés de 2.2, 2.4 et 3.4 : c'est la première émission)* `Étant donné` un premier document émis `Quand` je tente de changer de pays `Alors` c'est refusé (proposition R6) ; `Quand` je change de régime `Alors` le devis envoyé garde celui du jour de son envoi. · `Étant donné` un identifiant que le profil exige sur le devis `Quand` il manque `Alors` l'envoi est refusé avec le nom de l'identifiant. · `Étant donné` une qualité du client retirée après l'envoi `Alors` le devis envoyé ne change pas.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoi d'un brouillon complet sur les deux profils ; instantané relu ; changement de pays **avant** tout document émis : permis *(v0.5)*.
  - `@negative` — brouillon incomplet (chaque manque nommé) ; « à rattacher » ; identifiant exigé manquant ; modification ou suppression d'un devis envoyé ; *(v0.5, cas des critères reportés)* **changement de pays après un premier document émis** : refusé, avec un message, depuis « Mon entreprise » (R6).
  - `@edge` — deux envois simultanés (deux références distinctes, consécutives) ; double appui ; brouillon supprimé juste avant ; changement d'année ; révision du profil entre le brouillon et l'envoi ; *(v0.5)* **régime changé entre le brouillon et l'envoi** : le devis envoyé porte le régime du jour de l'envoi, et un brouillon dont un traitement est devenu impossible pour le nouveau régime est incomplet (le manque est nommé) ; **régime changé après l'envoi** : le devis envoyé garde celui de son envoi ; **qualité du client retirée après l'envoi** : le devis envoyé et son prélèvement ne changent pas ; qualité retirée avant l'envoi : le prélèvement qu'elle déclenchait n'est plus dans le devis envoyé.
  - `@security` — brouillon d'un autre non envoyable ; référence attribuée par le service seul ; aucune référence perdue ni dupliquée ; interdictions contrôlées avant de sceller ; *(v0.5)* changement de pays envoyé directement au service après un premier document : refusé par le service, quel que soit l'écran ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (règle « brouillon complet »), A (envoyer : émission de S0.19, contrôle de S0.20), A (`entreprise` : refus de changer de pays après un premier document émis, *v0.5, correction S1*), Ad (HTTP), C, F1, F2 (« envoyer », liste de ce qui manque ; refus de changer de pays dans « Mon entreprise »), P → 8
- **Taille** : L (1 j)
- **Dépend de** : S0.19, S0.20, 2.3, 2.4, 4.11.
- **Parcours de référence** : FC-6, étape « envoyer » ; FC-8 (un document émis ne change plus) commence ici. `e2e` : envoi, liste de ce qui manque. `visuel` : golden du devis envoyé.

#### Story 4.8 — Suivre la réponse à un devis envoyé · `[CONTRE LE PROFIL : G1]` · défauts N8, O4 · FR-037
- **Epic** : 4 — Devis · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** noter qu'un devis est accepté ou refusé, et voir ceux dont la validité est passée **afin de** savoir où en sont mes propositions.
- **Critères Gherkin** : `Étant donné` un devis envoyé `Quand` je note l'acceptation `Alors` il passe à « accepté » et son contenu ne change pas. · `Étant donné` un devis envoyé `Quand` je note le refus `Alors` il passe à « refusé ». · *(v0.5, ADR-017)* `Étant donné` une réponse notée `Quand` elle est enregistrée `Alors` sa trace (réponse, date et heure, « notée par le professionnel », document émis concerné) est écrite dans **`reponse_devis`, en ajout seul**, rattachée au document émis : elle ne se modifie pas et ne se supprime que par le chemin de l'ADR-017 (elle suit son document). · `Étant donné` un devis dont la date de validité est passée `Quand` je l'ouvre `Alors` il est « expiré », tout seul (défaut N8). · Client sans adresse électronique : le professionnel note la réponse ici (défaut O4).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoyé vers accepté, refusé, expiré ; trace de la réponse relue dans `reponse_devis`.
  - `@negative` — changements d'état interdits (brouillon accepté, converti refusé, expiré accepté) ; modification ou suppression directe d'une ligne de `reponse_devis` en base : refusée.
  - `@edge` — validité atteinte le jour même ; devis sans date de validité.
  - `@security` — état du devis d'un autre non modifiable ; `reponse_devis` sous politique du propriétaire (PRO1) et sans clé étrangère vers une table effaçable ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (transitions ; « expiré » déduit à la date de validité, défaut N8), A, Ad (état du devis ; table `reponse_devis` en ajout seul, sous les déclencheurs de S0.19), C, F1, F2 (noter la réponse), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 4.7.
- **Hors de la story** *(v0.4)* : le devis accepté par le lien, et la réponse du client au moment où le professionnel note la sienne : portés par 5.6, parce que le lien vient après.

#### Story 4.9 — Annuler un devis déjà envoyé · `[CONTRE LE PROFIL : G1, G3]` · défaut Q16 · FR-038
- **Epic** : 4 — Devis · Must
- **Place** : Lot 4 ; Sprint 6
- **En tant que** professionnel **je veux** retirer un devis envoyé par erreur **afin de** ne pas laisser courir une proposition fausse.
- **Critères Gherkin** : `Étant donné` un devis envoyé `Quand` je l'annule après confirmation `Alors` il passe à « annulé », reste consultable, et son contenu et sa référence ne changent pas.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — devis envoyé, annulé, consultable.
  - `@negative` — annuler un brouillon (il se supprime) ; annuler un devis converti ; annulation non confirmée.
  - `@edge` — devis expiré annulé.
  - `@security` — devis d'un autre hors d'atteinte ; la référence n'est pas libérée ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (transition `envoye` → `annule`, référence gardée), A (cas d'usage `AnnulerDevis`, nommé par l'architecture v0.6), Ad, C, F1, F2 (annuler avec confirmation), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 4.8.
- **Hors de la story** *(v0.4)* : le lien d'un devis annulé (5.5) et l'annulation au moment où le client accepte (5.6), portés là parce que le lien vient après ; leur sens ne change pas.

### Sprint 7 — Le lien du client, l'accueil et le suivi des devis

**Ce que le PO voit à la fin** : FC-7 (le client ouvre le lien, saisit son code, accepte ; puis refuse) ; l'accueil qui montre les devis qui attendent ; le suivi des devis envoyés ; *(v0.6)* refaire un devis envoyé (nouveau brouillon « à rattacher », montants du jour) ; retirer un client sans document (supprimé) et un client cité (archivé, en lecture seule, puis rétabli).

*6 stories, 4,75 jours, 41 tours. Ordre : 5.5 → 5.6 → 7.2 → 7.4 → 4.12 → 3.7.*

#### Story 5.5 — Le client consulte son devis par un lien · `[CONTRE LE PROFIL : G1, G4]` · défauts O4, O5 · FR-044 (part « consulter »), FR-045 (part « table `lien_document` », v0.6) *(v0.4 : découpée ; la réponse avec code est 5.6)*
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 7
- **En tant que** client d'un professionnel **je veux** ouvrir le devis qu'on m'a envoyé depuis mon téléphone, sans créer de compte **afin de** le lire où que je sois.
- **Table** *(v0.6, ADR-019 et ADR-011, amendement 3)* : **`lien_document`**, colonne `usage` (`acceptation` seulement à ce stade ; `consultation` vient avec 5.7), un lien par document et par usage (unicité `(compte, document, usage)`), clé étrangère composée vers `document_emis` (une table effaçable cite un document émis, jamais l'inverse). Table **globale**, comme `session` et `jeton_lien` : la route publique la lit **par l'empreinte, avant de connaître le compte** ; la lecture du document se fait ensuite dans la transaction du propriétaire. Exception PRO1 déclarée avec cette raison ; lecture par empreinte ajoutée aux accès hors propriétaire énumérés par S0.9.
- **Critères Gherkin** : `Étant donné` un devis envoyé `Quand` le professionnel demande son lien `Alors` il obtient une adresse propre à ce devis ; `Quand` il le redemande `Alors` il obtient un nouveau lien et l'ancien cesse de valoir *(v0.5)*. · `Étant donné` ce lien, avant la date de validité `Quand` le client l'ouvre `Alors` il voit ce devis, tel que l'instantané le porte, et rien d'autre (défaut O5). · `Étant donné` un devis qui n'est plus « envoyé » (accepté, refusé, expiré, ou **annulé par 4.9**) ou dont la validité est passée `Quand` le client ouvre le lien `Alors` il voit l'état et ne peut plus répondre *(le critère « lien d'un devis annulé » de 4.9 est porté ici)*. · `Étant donné` un client sans adresse électronique `Quand` le professionnel demande le lien `Alors` il est prévenu qu'il notera lui-même la réponse (défaut O4). · *(v0.6)* `Étant donné` un lien créé `Quand` on lit la base `Alors` il est une ligne de `lien_document`, usage `acceptation`, qui ne garde que l'empreinte du jeton ; la redemande remplace l'empreinte sur la même ligne ; PRO1 accepte la table comme globale, avec sa raison écrite.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — lien obtenu, ouvert, devis lu.
  - `@negative` — lien inconnu ou faux ; devis annulé ; devis refusé.
  - `@edge` — lien ouvert le jour de la validité ; devis expiré ; lien demandé deux fois : **un nouveau lien, l'ancien cesse de valoir** *(v0.5, correction S9 : le jeton n'étant gardé que par son empreinte, la même adresse ne peut pas être redonnée)*.
  - `@security` — lien impossible à deviner (jeton placé après le `#`, empreinte seule en base) ; aucun accès à un autre document, à une fiche ou à un autre client ; essais freinés ; aucune modification par le lien ; les routes ouvertes sans compte ne renvoient aucun identifiant d'autre chose ; *(v0.6)* `lien_document` déclarée table globale (PRO1), lecture par empreinte énumérée (S0.9), la lecture du devis faite dans la transaction du propriétaire.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (lien, jeton), A (créer le lien, lire par le lien), Ad (table `lien_document` avec sa colonne `usage`, routes `/api/public/…`, limites), C, F1, F2 (page du lien ; « obtenir le lien » sur le devis), P, +1 (premières routes ouvertes sans compte) → 8
- **Taille** : L (1 j)
- **Dépend de** : 4.8.
- **Parcours de référence** : FC-7, première moitié. `e2e` : ouverture sans compte, dans une session isolée. `visuel` : goldens de la page du lien (envoyé, annulé, expiré).

#### Story 5.6 — Le client accepte ou refuse avec un code · `[CONTRE LE PROFIL : G1, G4]` · défauts O4, O5 · `[T3 : en ligne seulement]` · FR-044 (part « répondre »), FR-037 (part « accepté par le lien ») *(v0.4 : découpée de 5.5)*
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 7
- **En tant que** client d'un professionnel **je veux** accepter ou refuser le devis depuis son lien **afin de** répondre vite, sans compte.
- **Critères Gherkin** : `Étant donné` un devis envoyé ouvert par son lien `Quand` le client veut répondre `Alors` il saisit d'abord le code reçu par courriel à l'adresse figée à l'envoi (N3). · `Étant donné` le code juste `Quand` il accepte ou refuse `Alors` le devis change d'état une seule fois, et sont gardés date, heure, adresse du code et version du devis (défaut O5), dans **`reponse_devis`, en ajout seul** (« répondu par le lien ») *(v0.5, ADR-017)*. · `Étant donné` un devis accepté par le lien `Quand` le professionnel l'ouvre `Alors` il le voit « accepté » *(critère venu de 4.8)*.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — code, acceptation ; même parcours avec refus.
  - `@negative` — code faux ; code périmé ; devis qui n'est plus « envoyé ».
  - `@edge` — deux réponses simultanées ; réponse du client au moment où le professionnel note la sienne, ou annule le devis (une seule transition gagne, l'autre voit l'état) *(cas venus de 4.8 et 4.9)* ; code demandé plusieurs fois.
  - `@security` — aucune réponse sans code ; essais comptés en base et freinés ; seule l'empreinte du code est gardée ; texte du courriel fixé par gabarit ; aucun courriel réel dans un gate ; la trace dans `reponse_devis` ne se modifie pas (refus en base).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (code, essais, transition par le lien), A (demander le code, répondre), Ad (code déposé dans la file, écriture conditionnelle, trace dans `reponse_devis` posée par 4.8), C, F1, F2 (îlot « répondre »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 5.5, S0.10.
- **Parcours de référence** : FC-7 entier. `e2e` : code lu dans la file des courriels. `visuel` : goldens de l'îlot « répondre ». `doc-vivante` : film de FC-7.

#### Story 7.2 — Suivre ses documents émis et leurs états · `[CONTRE LE PROFIL : G4 ; P8]` · FR-061
- **Epic** : 7 — Suivi d'activité · Should
- **Place** : Lot 4 ; Sprint 7
- **En tant que** professionnel **je veux** voir mes devis envoyés, mes factures, factures d'acompte et avoirs émis avec leur état **afin de** savoir ce qui attend une réponse ou un paiement.
- **Critères Gherkin** : `Étant donné` des documents émis `Quand` j'ouvre le suivi `Alors` je vois chacun avec son type, sa référence, son client tel que l'instantané le porte et son état. · *(v0.5, correction S8 : le filtre que les tests supposaient)* `Étant donné` le suivi `Quand` je filtre par type de document, par état, ou par les deux `Alors` seuls les documents de ce type et de cet état sont listés, et le filtre se lève en un geste.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste filtrée par type et par état (devis envoyés, acceptés, refusés, expirés, annulés).
  - `@negative` — aucun document émis.
  - `@edge` — nombreux documents ; devis dont la validité vient de passer.
  - `@security` — uniquement mes documents ; contrôles de 1.4.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (lister les documents émis, lecture des instantanés), Ad, C, F1, F2 (page « suivi »), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 4.8.
- **Hors de la story** *(v0.4 : 7.2 vient avec les devis, au lot 4)* : pour une facture, son état de paiement (6.7) ; les avoirs liés à une facture (6.5) ; la facture « annulée » (6.4) ; les factures d'acompte (6.9). Chacune de ces stories ajoute sa part au suivi et la cite dans ses tests.

#### Story 7.4 — Accueil : ce qui attend une action, et les documents récents · défaut N11 · FR-060 (part « ce qui attend une action ») *(v0.4 : nouvelle ; règle le conflit de 7.1)*
- **Epic** : 7 — Suivi d'activité · Should
- **Place** : Lot 4 ; Sprint 7
- **En tant que** professionnel **je veux** voir en arrivant les devis qui attendent la réponse de mon client et mes derniers documents émis **afin de** relancer sans chercher.
- **Critères Gherkin** : `Étant donné` des devis envoyés sans réponse `Quand` j'arrive sur l'accueil `Alors` ils apparaissent comme ce qui attend une action, avec leur référence, leur client tel que l'instantané le porte et leur validité. · `Étant donné` des documents émis `Quand` j'arrive sur l'accueil `Alors` je vois les plus récents. · `Étant donné` l'accueil `Quand` il s'affiche `Alors` « nouveau devis » reste le premier geste proposé. · `Étant donné` un devis accepté, refusé, expiré ou annulé `Alors` il n'attend plus rien.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — accueil avec des devis sans réponse et des documents récents.
  - `@negative` — devis accepté entre-temps : il n'apparaît plus parmi ce qui attend.
  - `@edge` — compte sans document émis (l'accueil de 7.1, inchangé) ; devis expiré le jour même ; nombreux devis sans réponse.
  - `@security` — uniquement mes documents ; contrôles de 1.4.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (`LireAccueil` étendu), Ad (requêtes), C, F1, F2 (bloc « ce qui attend une action »), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 4.8, 7.1.
- **Hors de la story** : les factures non payées ou payées en partie, parmi ce qui attend une action : portées par 6.7, qui crée l'état de paiement.
- **Parcours de référence** : point de départ de FC-6. `visuel` : golden de l'accueil fourni.

#### Story 4.12 — Refaire un devis à partir d'un ancien · `[CONTRE LE PROFIL : P1, P3, P4 ; G1, G3, G4, G6]` · FR-080 · `[PROPOSITION DU PM : FR-080]` *(v0.6 : nouvelle ; défaut N6)*
- **Epic** : 4 — Devis · Must
- **Place** : Lot 4 ; Sprint 7
- **En tant que** professionnel **je veux** partir d'un devis que j'ai déjà fait pour en préparer un nouveau **afin de** ne pas ressaisir des lignes que je propose souvent.
- **Ce qui est décidé** (architecture v0.7, « Refaire un devis ») : cas d'usage **`RefaireDevis`**, rejouable (l'écran tire l'identifiant du nouveau brouillon ; rejouer ne crée rien de plus). **Source des lignes** : pour un devis émis, **son instantané**, lu par l'interface étroite du cœur (lecture seule ; `devis` reste hors du cœur) ; pour un brouillon, ses lignes ; tout état d'origine est permis. **Copiés** : désignations, quantités, unités, prix unitaires, remises, traitements, natures, notes, conditions. **Non copiés** (propositions du PM) : le client (le brouillon est « à rattacher ») et la date de validité. **Jamais copiés** : référence, instantané, montant calculé. **Contrôles à la copie** : un traitement absent de la liste du régime du jour devient « non renseigné » ; un prix ou une remise dont la monnaie n'est pas celle du profil du jour devient « non renseigné » ; chacun produit un avertissement renvoyé avec le brouillon. En ligne seulement (N1).
- **Critères Gherkin** : `Étant donné` un devis, en brouillon ou émis, quel que soit son état `Quand` je demande à en refaire un `Alors` un **nouveau brouillon** est créé avec ses lignes, ses notes et ses conditions, et le devis d'origine ne change pas (G1). · `Étant donné` ce nouveau brouillon `Quand` je l'ouvre `Alors` il n'a ni référence ni instantané (G3) ; ses montants sont **calculés par le service** avec les valeurs du profil du jour, jamais repris de l'origine (G6). · `Étant donné` un devis d'origine émis `Quand` je refais un devis `Alors` les lignes viennent de son instantané ; le client n'est pas repris et le brouillon est « à rattacher » (**proposition du PM**). · `Étant donné` une ligne reprise dont le traitement n'est plus proposé pour mon régime du jour `Quand` le brouillon est créé `Alors` ce traitement devient « non renseigné » et je suis prévenu. · *(v0.6, voir « En v0.6 », point 2)* `Étant donné` un prix ou une remise dont la monnaie n'est pas celle du profil du jour `Quand` le brouillon est créé `Alors` il devient « non renseigné » et je suis prévenu. · `Étant donné` une date de validité sur l'origine `Quand` je refais un devis `Alors` elle n'est pas reprise (**proposition du PM**).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — refaire un devis envoyé ; refaire un brouillon ; sur les deux profils, montants du nouveau brouillon comparés aux valeurs attendues du jour.
  - `@negative` — devis d'origine qui n'existe pas ; refaire hors réseau (non proposé : l'existant n'est pas lu hors réseau, N1).
  - `@edge` — devis d'origine annulé, refusé ou expiré (permis) ; révision du profil depuis l'origine ; changement de régime (traitements revus, avertissement) ; prix d'une autre monnaie (non repris, avertissement) ; devis de cinquante lignes ; double appui (un seul brouillon).
  - `@security` — impossible de refaire le devis d'un autre (contrôles de 1.4) ; aucune référence ni aucun montant repris de l'origine ; texte piégé dans une ligne reprise sans effet ; l'instantané est lu en lecture seule par l'interface du cœur, jamais modifié.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (copie des lignes : ce qui est copié, ce qui ne l'est jamais, contrôles du traitement et de la monnaie, avertissements), A (`RefaireDevis`, rejouable, depuis un instantané ou depuis un brouillon), Ad (lecture de l'instantané par l'interface étroite du cœur ; écriture du nouveau brouillon), C, F1, F2 (« refaire un devis » sur la fiche d'un devis ; avertissements dans le brouillon créé), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 4.2, 4.5, 4.6, 4.7.
- **Hors de la story** : refaire une facture à partir d'une ancienne (hors de FR-080).
- **Parcours de référence** : FC-2, étape « refaire un devis ». `e2e` : refaire un devis envoyé, rattacher un client, voir les montants du jour. `visuel` : golden du brouillon créé, avec un avertissement.

#### Story 3.7 — Retirer un client : l'archiver ou le supprimer · FR-027, FR-025 (part « client archivé ») · `[RÉEL : ATTEND R22]` · `[PROPOSITION DU PM : FR-027]` *(v0.6 : nouvelle ; défaut N7)*
- **Epic** : 3 — Clients · Should
- **Place** : Lot 4 ; Sprint 7
- **En tant que** professionnel **je veux** retirer de mon fichier un client dont je n'ai plus besoin **afin de** garder une liste utile, sans rien perdre de ce qui doit rester.
- **Ce qui est décidé** (architecture v0.7, « Retirer un client » ; PRD v0.4.1, FR-027) : **le service choisit**, l'appelant ne choisit pas. « Cité par un document » (proposition du PM : brouillons compris) se lit sur deux sources : une ligne de `devis` (brouillon ou devis émis) ou, *v0.6.1*, de l'en-tête **`brouillon_facture`** (6.2 ; architecture v0.8) ; une ligne de `document_emis` dont la colonne `client` (S0.19) porte son identifiant. **`RetirerClient`**, une transaction du propriétaire : lire la fiche en la verrouillant (`FOR UPDATE`) et vérifier sa version ; si elle est citée, poser `archive_le` (version suivante) et répondre `archive` ; sinon effacer ses `identifiant_legal` puis la fiche, et répondre `supprime`. Aucun appel ne supprime un client cité. **Barrière en base** : la clé étrangère composée de `devis` vers `client` est en `RESTRICT`. **Client archivé** : absent de la liste courante et du choix d'un brouillon (refus `client_archive` à `CreerBrouillon`, et à `ModifierBrouillon` seulement quand le client change), lisible dans la liste des archivés, **en lecture seule** tant qu'il est archivé (défaut de l'Architecte, écrit au PRD v0.4.1) ; **`RetablirClient`** vide `archive_le`. Un brouillon qui l'avait déjà le garde et s'envoie (proposition du PM). **Garde d'une fiche archivée** : elle suit le compte, sans purge avant ; effacée à la fermeture (1.6) : défaut réversible, **R22**.
- **Critères Gherkin** : `Étant donné` un client sans aucun document `Quand` je le retire après confirmation `Alors` sa fiche est supprimée, avec ses identifiants et ses qualités, il n'apparaît plus nulle part, et le service dit qu'il l'a supprimé. · `Étant donné` un client qui a des documents (brouillons compris) `Quand` je le retire après confirmation `Alors` il est archivé : il n'est plus proposé pour un nouveau document, il sort de la liste courante, il reste lisible dans la liste des archivés, ses documents ne changent pas (G1, G4), et le service dit qu'il l'a archivé. · `Étant donné` un client archivé `Quand` je veux modifier sa fiche `Alors` le service le refuse et me propose de le rétablir d'abord. · `Étant donné` un client archivé `Quand` je le rétablis `Alors` il redevient un client courant (**proposition du PM**). · `Étant donné` un brouillon dont le client vient d'être archivé `Quand` je l'ouvre `Alors` il garde son client, ses lignes se modifient et il peut s'envoyer (**proposition du PM**). · *(cas venu de 3.5)* `Étant donné` un client archivé `Quand` je cherche un client dans un brouillon `Alors` il n'est pas proposé ; `Quand` je cherche dans la liste des archivés `Alors` je le retrouve.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — client sans document supprimé ; client avec un devis envoyé archivé, puis rétabli.
  - `@negative` — retrait non confirmé (rien ne change) ; client déjà supprimé (404) ; modification d'un client archivé (refusée) ; rattachement d'un client archivé à un brouillon (`client_archive`) ; aucune route ne permet de demander la suppression d'un client cité.
  - `@edge` — client qui n'a qu'un brouillon (archivé) ; brouillon supprimé puis client retiré (supprimé) ; client cité seulement par un document émis dont le brouillon a disparu (archivé, par la colonne `client`) ; « retirer » contre « rattacher » au même instant (le verrou ordonne : archivé, ou rattachement en 404 et brouillon inchangé) ; client modifié ailleurs pendant le retrait (409, S1) ; fiche créée sans réseau et pas encore en ligne (non concernée).
  - `@security` — impossible de retirer ou de rétablir le client d'un autre (contrôles de 1.4) ; une fiche supprimée ne laisse aucune donnée personnelle hors des instantanés ; un document émis garde le client de son instantané ; un code fautif qui supprimerait un client cité par un brouillon est refusé par la base (`RESTRICT`).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (fiche archivée : lecture seule, refus de la rattacher), A (`RetirerClient` : verrou, version, choix archiver ou supprimer ; `RetablirClient` ; refus `client_archive` dans les cas d'usage du brouillon), Ad (`archive_le`, suppression conditionnelle de la fiche et de ses identifiants, lecture de `document_emis.client`, clé étrangère de `devis` en `RESTRICT`), C, F1, F2 (« retirer » sur la fiche ; liste des archivés ; fiche archivée en lecture seule ; « rétablir »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 3.3, 3.5, 4.2, S0.19, 4.7. S0.19 pour la colonne `client` ; 4.7 pour un premier document émis qui la remplit.
- **Hors de la story** : le refus d'un client archivé dans le brouillon de **facture**, et la clé étrangère de son en-tête **`brouillon_facture`** vers `client` en `RESTRICT` (*v0.6.1* ; ses lignes, `ligne_brouillon_facture`, ne citent pas le client), sont portés par **6.2** ; l'effacement des clients archivés à la fermeture, par **1.6** ; `archive_le` dans la copie, par **1.5**.
- **Ce qui reste ouvert** : R22 (garder une fiche archivée toute la vie du compte est-il proportionné ?), au juriste avec R11 et R19 : défaut appliqué, d'où la marque.
- **Parcours de référence** : FC-2, étape « retirer un client ». `e2e` : supprimer un client sans document, archiver un client cité, le rétablir. `visuel` : goldens de la liste des archivés et de la fiche archivée.

### Sprint 8 — Le document présentable et ses voies de remise

**Ce que le PO voit à la fin** : le devis présentable, par profil, avec le logo ; imprimé, partagé en fichier, envoyé par courriel avec le fichier en pièce jointe (message capturé par le transport d'essai en local) ; un document émis qui garde son logo figé quand le logo change. **5.1 attend T13.**

*5 stories, 4 jours, 30 tours. Ordre : S4 → 5.1 → 5.2 → 5.3 → 5.4.*

#### Story S4 — Ajouter le logo de son entreprise, figé sur chaque document émis · `[PIÈCES DE CARNET]` · `[CONTRE LE PROFIL : G1, G4]` · FR-010 (part « logo ») *(v0.5 : logo figé à l'émission, ADR-017, point 2)*
- **Epic** : 2 — Entreprise · Should
- **Place** : Lot 4 ; Sprint 8
- **En tant que** professionnel **je veux** déposer le logo de mon entreprise **afin qu'**il figure sur mes documents, et que chaque document émis garde celui du jour de son émission.
- **Provenance** : Carnet, `adaptateurs/src/{image,logo}.rs` (image ré-encodée, métadonnées retirées), repris. Neuf : `image_emise` et `image_document` (ADR-017, point 2).
- **Ce que la story crée, et ce qu'elle branche** *(v0.5)* : elle **crée** les tables `image_emise` (empreinte, compte, octets ; une ligne par image distincte) et `image_document` (document, empreinte ; clé étrangère vers `image_emise`), toutes deux en ajout seul sous les déclencheurs de S0.19, et elle **branche l'émission générique** de S0.19 : à chaque émission, si l'entreprise a un logo, il est figé dans `image_emise` (s'il n'y est pas déjà), cité par son empreinte dans l'instantané, et le document reçoit sa ligne `image_document`. Un document émis **avant** le dépôt d'un logo n'en porte pas, et n'en portera jamais. Le rendu qui imprime le logo figé est 5.1 (devis), puis 6.11, 6.5 et 6.9.
- **Critères Gherkin** : `Étant donné` « Mon entreprise » `Quand` je dépose une image d'un type accepté et d'un poids accepté `Alors` je la vois sur la page, et je la retrouve sur tout appareil. · `Étant donné` un logo `Quand` je le remplace ou le retire `Alors` l'ancien n'est plus servi sur « Mon entreprise ». · *(v0.5)* `Étant donné` un logo `Quand` un document est émis `Alors` le logo est figé dans `image_emise` (une seule ligne par image distincte, même si dix documents l'impriment), cité par son empreinte dans l'instantané, et le document a sa ligne `image_document`. · `Étant donné` un document émis avec un logo `Quand` je remplace ou retire le logo de l'entreprise `Alors` le document garde l'image figée à son émission.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — dépôt ; remplacement ; retrait ; émission d'un document d'essai avec logo (image figée, ligne `image_document`).
  - `@negative` — fichier qui n'est pas une image ; image trop lourde ; type d'image hors liste ; modification ou suppression directe d'une ligne `image_emise` ou `image_document` en base : refusée.
  - `@edge` — image très grande en dimensions ; image minuscule ; logo remplacé puis retiré ; dépôt interrompu par une coupure ; deux documents émis avec le même logo (une seule `image_emise`) ; logo remplacé entre deux émissions (deux `image_emise`) ; émission sans logo (aucune ligne).
  - `@security` — fichier déguisé en image refusé ; image ré-encodée, sans ses métadonnées (lieu, appareil) ; logo resservi par une route protégée, avec un type fixe ; logo d'un autre introuvable (contrôles de 1.4) ; `image_emise` et `image_document` sous politique du propriétaire (PRO1), sans clé étrangère vers une table effaçable.
- **Couches, dans l'ordre** : A (`DeposerLogo`, `RetirerLogo` ; émission qui fige le logo), Ad (traitement d'image ; stockage en base et route ; `image_emise`, `image_document`), C, F1, F2 (bloc « logo » de « Mon entreprise »).
- **Étapes (tours)** : A (déposer, retirer ; l'émission fige le logo du jour), Ad (traitement d'image), Ad (stockage et route), Ad (`image_emise` et `image_document` en ajout seul, sous les déclencheurs de S0.19), C, F1, F2, P → 8
- **Taille** : L (1 j)
- **Dépend de** : 2.1, S0.19.
- **Parcours de référence** : « Mon entreprise », étendu. `e2e` : dépôt, remplacement, retrait, refus. `visuel` : goldens avec et sans logo. `doc-vivante` : ajouté au film de FC-1.
- **À noter** : sans antivirus dans un premier temps, comme Carnet (ADR-015) : écart à faire accepter. Les poids et dimensions acceptés sont des bornes techniques, à écrire dans la doc. Placée en v0.4 juste avant 5.1, premier document qui la montre.

#### Story 5.1 — Obtenir un devis présentable · `[CONTRE LE PROFIL : P1, P7 ; G4, G7, G8]` · `[ATTEND T13]` · FR-040 (part « devis ») *(v0.4 : la facture passe à 6.11, l'avoir à 6.5, la facture d'acompte à 6.9)*
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 8
- **En tant que** professionnel **je veux** que mes devis envoyés aient une présentation soignée, avec mon identité et celle du client **afin de** remettre un document qui me représente bien sans le mettre en page moi-même.
- **Critères Gherkin** : `Étant donné` un devis envoyé `Quand` je demande sa version à remettre `Alors` le service fabrique un fichier tiré de l'instantané seul (ADR-012 : une seule source de rendu). · `Quand` il est rendu `Alors` il porte les mentions du profil pour le devis et le régime de l'émetteur, dans l'ordre du profil ; une mention « non renseignée » ne s'imprime pas, sans emplacement vide ; le logo imprimé est **celui que l'instantané cite, lu dans `image_emise`** (figé à l'émission, S4), jamais le logo du jour ; un devis envoyé avant tout dépôt de logo s'imprime sans logo *(précisé en v0.5, ADR-017, point 2 ; ADR-012, amendement 2)*. · `Étant donné` un régime sans taxe `Alors` aucun bloc de taxe. · `Étant donné` un devis `Alors` il ne porte ni avertissement ni mention de non-certification (devis hors certification).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — un devis sur chaque profil, comparé à un golden par profil.
  - `@negative` — version à remettre d'un brouillon (refusée) ; document inexistant.
  - `@edge` — plusieurs pages ; sans logo ; logo remplacé ou retiré après l'envoi (le rendu garde le logo figé) ; devis envoyé avant le dépôt du logo (sans logo) ; identifiant facultatif absent ; révision du profil après l'envoi (rendu inchangé) ; net à payer présent mais non imprimé quand le profil ne le prévoit pas.
  - `@security` — texte piégé sans effet ; devis d'un autre inaccessible (1.4) ; gabarit sans aucun texte propre à un pays (FIS1) ; aucun élément de certification imité.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (obtenir le fichier d'un devis envoyé), Ad (port `RenduDocument`, bibliothèque choisie avec T13), Ad (gabarit du devis hors du cœur : mentions du profil, logo figé lu dans `image_emise`), C, F1, F2 (« obtenir le document »), P, +1 (premier rendu) → 8
- **Taille** : L (1 j)
- **Dépend de** : 4.7, S0.20, S4. **T13** (décision humaine sur la bibliothèque de rendu), avant la story.
- **Note** : le rendu du devis reste hors du cœur homologable ; celui de la facture est dans le cœur (6.11). **Bibliothèque de rendu : décision T13 avant cette story** ; elle retient aussi 5.2, 5.3, 5.4, 6.11 et l'export imprimable de 6.8, mais rien avant le Sprint 8.
- **Parcours de référence** : FC-6, étape « remettre ». `visuel` : golden du fichier du devis, par profil.

#### Story 5.2 — Imprimer un document · `[CONTRE LE PROFIL : G4]` · FR-041
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 8
- **En tant que** professionnel **je veux** imprimer un document émis **afin de** le remettre en main propre.
- **Critères Gherkin** : `Étant donné` un document émis `Quand` je demande l'impression `Alors` j'imprime le document présentable, sans les menus ni les boutons du service.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — impression d'un devis (la facture : 6.11).
  - `@negative` — impression d'un brouillon (refusée).
  - `@edge` — plusieurs pages ; depuis un téléphone.
  - `@security` — document d'un autre inaccessible.
- **Couches, dans l'ordre** : F2, P.
- **Étapes (tours)** : F2 (ouvrir le fichier de 5.1 pour l'imprimer, sans les menus du service), P → 2
- **Taille** : S (0,5 j)
- **Dépend de** : 5.1.

#### Story 5.3 — Obtenir un fichier à envoyer soi-même · `[CONTRE LE PROFIL : G4]` · FR-042
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 8
- **En tant que** professionnel **je veux** obtenir un document émis sous forme de fichier **afin de** l'envoyer moi-même par la messagerie que j'utilise déjà avec mon client.
- **Critères Gherkin** : `Étant donné` un document émis `Quand` je demande le fichier `Alors` je reçois un fichier à enregistrer ou partager depuis mon téléphone, identique au document présentable.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fichier de 5.1 obtenu et partagé (la facture : 6.11).
  - `@negative` — réseau coupé pendant la demande.
  - `@edge` — plusieurs pages ; fichier demandé deux fois (même contenu, au bit près).
  - `@security` — fichier d'un autre inaccessible ; rien d'autre que le document dans le fichier.
- **Couches, dans l'ordre** : F1, F2, P.
- **Étapes (tours)** : F1 (obtenir le fichier par le client généré), F2 (enregistrer ou partager depuis le téléphone), P → 3
- **Taille** : S (0,5 j)
- **Dépend de** : 5.1.

#### Story 5.4 — Envoyer un document par courriel depuis le service, fichier joint · `[CONTRE LE PROFIL : G1, G4]` · défaut O6 · `[T3 : en ligne seulement]` · FR-043 · `[PROPOSITION DU PM : N14]` *(v0.5 : fichier joint, sans lien, ADR-012 amendement 2 et ADR-010 amendement 3)*
- **Epic** : 5 — Remise des documents · Must
- **Place** : Lot 4 ; Sprint 8
- **En tant que** professionnel **je veux** que le service envoie un document émis à l'adresse électronique de mon client **afin de** ne pas rédiger moi-même le message.
- **Ce qui est décidé** *(v0.5, correction B3 tranchée par l'Architecte)* : le message porte le **fichier PDF du document en pièce jointe**, nommé `<type>-<reference>.pdf` (clé générique du type, jamais un libellé de pays), et **aucun lien**. La file des courriels garde **l'identifiant du document émis**, pas le fichier ; la tâche d'envoi fabrique le fichier depuis l'instantané au moment de l'envoi (rendu de 5.1), le joint par `lettre` (message en plusieurs parties : texte du gabarit, puis le fichier), ne le garde pas ; un nouvel essai refabrique le même fichier. Carnet n'envoie que du texte : la pièce jointe est neuve.
- **Critères Gherkin** *(premier critère précisé en v0.5)* : `Étant donné` un document émis et un client qui a une adresse `Quand` je demande l'envoi `Alors` le client reçoit un message qui porte le document en pièce jointe, identique au fichier de 5.3, sans lien, et je vois que l'envoi a été fait et quand (lu dans `trace_remise`). · `Étant donné` un envoi réussi `Quand` on relit la file `Alors` le corps est effacé ; restent la référence du document, le destinataire, le moment et le résultat. · `Étant donné` un document qui n'est pas « émis » (par exemple « en attente de certification ») `Quand` je demande l'envoi `Alors` rien ne part et la raison est dite. · `Étant donné` un fichier qui dépasse la **borne de taille** (réglage d'environnement, 5 Mo par défaut, ADR-012) `Quand` la tâche d'envoi le fabrique `Alors` il n'est pas envoyé, et le refus est nommé au professionnel. · `Étant donné` une remise par courriel `Quand` elle est faite `Alors` sa trace est écrite dans **`trace_remise`, en ajout seul**, rattachée au document émis. · `Étant donné` un client sans adresse `Quand` je demande l'envoi `Alors` je suis invité à la renseigner et rien n'est envoyé. · Le message part du service au nom de l'entreprise (N4) ; la réponse du client arrive à l'adresse confirmée du compte (défaut O6).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoi à un client qui a une adresse, joué par la tâche d'envoi avec un **transport de capture** dans `integration` : message en plusieurs parties, nom du fichier joint, et empreinte du fichier joint égale à celle du rendu de l'instantané.
  - `@negative` — pas d'adresse ; adresse mal formée ; envoi en échec signalé ; fichier au-delà de la borne : refusé et nommé ; document « en attente de certification » : rien ne part.
  - `@edge` — envoi répété (deux traces, deux messages, fichiers identiques au bit près) ; adresse changée après l'émission ; message non distribué ; programme arrêté entre le dépôt et l'envoi (le fichier est refabriqué au redémarrage, une seule fois) ; document de plusieurs pages.
  - `@security` — pas d'envoi à une adresse quelconque avec un contenu libre ; envois répétés freinés ; document d'un autre non envoyable ; réponses vers une adresse confirmée seulement ; **aucun courriel réel dans un gate** (transport de capture, en mémoire ou dans un fichier) ; le fichier joint n'est gardé ni dans la file ni sur le disque ; `trace_remise` non modifiable (refus en base), sous politique du propriétaire (PRO1).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (trace de remise), A (gabarit fixe, destinataire pris dans la fiche, envois comptés, borne de taille), Ad (dépôt dans la file avec l'identifiant du document ; `trace_remise` en ajout seul, sous les déclencheurs de S0.19 ; adresse de réponse confirmée), Ad (tâche d'envoi : fichier fabriqué depuis l'instantané, joint, non gardé ; transport de capture dans `integration`), C, F1, F2, P, +1 (première pièce jointe) → 9
- **Taille** : L (1 j)
- **Dépend de** : 5.1, 5.3, S0.10.
- **Note** *(v0.4, revue en v0.5)* : pour une facture, la remise par courriel est éprouvée par 6.11. Le **prestataire d'envoi voit désormais le contenu du document** (montants, identité du client) : à dire dans les textes d'information (PRD FR-043, architecture « Données et flux »). Ajouter le lien d'acceptation au message de remise d'un devis serait une décision de produit, additive, au Product Manager (**N14**, PRD § 12) ; elle n'est pas dans cette story : le défaut s'applique, **aucun lien dans le message de remise** (*v0.6.2*, V3).

## Lot 5 — Je facture et j'encaisse

`[RÉEL : ATTEND R10]` · **Ce que le professionnel a à la fin** : il transforme un devis accepté en facture, ou en prépare une sans devis, voit l'avertissement de non-certification, émet, remet la facture, enregistre ses paiements, voit si elle est payée et ce qui reste à encaisser. Va à de vrais utilisateurs **avec le lot 6**, jamais sans.

### Sprint 9 — Préparer et émettre une facture

**Ce que le PO voit à la fin** : FC-6 jusqu'à la facture émise (préparer, convertir, voir l'avertissement de non-certification, émettre) ; FC-11 complet (tentative de forcer une taxe interdite, refusée et nommée).

*5 stories, 4 jours, 34 tours. Ordre : 6.2 → 6.1 → 6.10 → 6.14 → 6.3.*

#### Story 6.2 — Préparer une facture sans devis · `[CONTRE LE PROFIL : P1, P3, P4 ; G6, G7]` · défaut Q15 · FR-051, FR-025, FR-026, FR-027 et FR-081 (part « brouillon de facture », v0.6) · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 9
- **En tant que** professionnel **je veux** préparer une facture directement **afin de** facturer une vente faite sans devis.
- **Critères Gherkin** : `Étant donné` que je suis connecté `Quand` je prépare une nouvelle facture `Alors` le brouillon suit les règles du brouillon de devis (4.1, 4.2, 4.4 à 4.6, 4.11), avec une date d'échéance à la place de la date de validité. · Un brouillon de facture n'a ni référence ni instantané ; ses montants sont indicatifs. · *(v0.6, part « brouillon de facture » de FR-025, FR-026, FR-027 et FR-081 ; architecture v0.7)* `Étant donné` un brouillon de facture en ligne `Quand` je choisis son client, en crée un, ou ajoute une prestation habituelle `Alors` la recherche (3.5), le panneau « nouveau client » (3.6) et l'ajout d'une prestation (4.13) s'y comportent comme dans le brouillon de devis ; un client **archivé** n'y est pas proposé et son rattachement est refusé (`client_archive`, 3.7) ; *(v0.6.1, architecture v0.8)* la clé étrangère de l'en-tête **`brouillon_facture`** vers `client` est en `RESTRICT` (les lignes, `ligne_brouillon_facture`, ne citent pas le client), et un client cité par un brouillon de facture s'archive au lieu de se supprimer.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon préparé, modifié, montants indicatifs calculés par le service (l'émission est 6.3).
  - `@negative` — mêmes refus que 4.1 (quantité nulle, désignation vide) ; échéance mal formée.
  - `@edge` — échéance antérieure au jour (avertissement) ; brouillon sans client (permis, ne s'émet pas).
  - `@security` — mêmes contrôles que 4.1 et 4.2 ; *(v0.6)* client archivé refusé, client d'un autre compte introuvable dans la recherche ; suppression d'un client cité par un brouillon de facture refusée par la base (`RESTRICT`).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (brouillon de facture : échéance au lieu de validité), A, Ad (tables `brouillon_facture` et `ligne_brouillon_facture`, migration additive ; *v0.6* : clé de l'en-tête `brouillon_facture` vers `client` en `RESTRICT`), C, F1, F2 (écrans du devis réutilisés, recherche, panneau « nouveau client » et ajout d'une prestation compris), P, +1 → 8
- **Taille** : L (1 j)
- **Dépend de** : 4.6, 4.11 ; *(v0.6)* 3.5, 3.6, 3.7, 4.13 (réutilisés, aucun tour de plus).

#### Story 6.1 — Transformer un devis accepté en facture · `[CONTRE LE PROFIL : P3, P4, P7 ; G4]` · FR-050 · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 9
- **En tant que** professionnel **je veux** créer la facture à partir d'un devis accepté **afin de** ne rien ressaisir.
- **Critères Gherkin** : `Étant donné` un devis accepté `Quand` je le transforme `Alors` un brouillon de facture est créé avec le même client et les mêmes lignes (prix, remises, traitements, natures compris), le devis passe à « converti », la facture garde la trace du devis. · Ses montants seront recalculés à l'émission avec les valeurs du profil du jour. · `Étant donné` un devis non accepté `Quand` je tente de le transformer `Alors` c'est refusé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — conversion d'un devis accepté, sur les deux profils.
  - `@negative` — devis en brouillon, envoyé, refusé, expiré, annulé ou déjà converti.
  - `@edge` — deux conversions simultanées (une seule facture) ; révision du profil entre l'acceptation et l'émission ; régime changé depuis l'envoi du devis.
  - `@security` — devis d'un autre non convertible.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (conversion : lignes reprises, trace du devis, devis « converti »), A, Ad, C, F1, F2 (« transformer en facture »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 6.2, 4.8.

#### Story 6.10 — Avertir et marquer tant que le dispositif n'est pas raccordé · `[CONTRE LE PROFIL : P7, P12 ; G4, G7]` · FR-072 (part « avertissement ») · `[RÉEL : ATTEND R10]` *(v0.5 : découpée, correction S3 ; le contrôle des termes interdits est 6.14)*
- **Epic** : 6 — Facturation et encaissements · Must (pour tout profil « requis, non raccordé »)
- **Place** : Lot 5 ; Sprint 9
- **En tant que** professionnel **je veux** savoir, avant chaque émission, que le document que je vais produire n'est pas une facture certifiée **afin de** ne pas croire, ni faire croire à mon client, que je suis en règle avec l'obligation de certification de mon pays.
- **Quand elle s'applique** : profil dont le dispositif est « requis, non raccordé » (le Niger) ; pour la facture, la facture d'acompte et l'avoir ; tous les régimes. Le devis n'est pas concerné. Les textes (avertissement, mention, intitulé) sont des **textes du produit rangés dans le profil**, « à valider » (R1).
- **Critères Gherkin** *(v0.5 : « Étant donné » ajouté au premier critère, correction S3)* : `Étant donné` un profil dont le dispositif est « requis, non raccordé » et un brouillon complet de facture, de facture d'acompte ou d'avoir `Quand` je demande son émission `Alors` l'avertissement du profil m'est montré avant la confirmation, et l'émission ne se fait qu'après. · `Étant donné` ce profil `Quand` j'ouvre mes réglages ou la page d'information du service `Alors` l'avertissement et l'état « requis, non raccordé » y figurent. · `Étant donné` un document émis sur ce profil `Alors` il ne porte aucun des éléments que le profil dit apportés par le dispositif (codes, éléments de sécurité, signature), ni emplacement vide qui les imite. · Le service ne dit jamais que l'obligation ne s'applique pas à un régime. · Un devis ne porte ni avertissement ni mention.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — avertissement vu avant l'émission d'un document d'essai, puis émission ; pour chaque régime (la facture de bout en bout : 6.3 ; l'avoir : 6.5 ; la facture d'acompte : 6.9).
  - `@negative` — émission par appel direct sans avertissement : refusée ; devis : aucun avertissement.
  - `@edge` — fixture France avant et après la date d'obligation de son dispositif ; révision du texte (les documents émis gardent leur mention).
  - `@security` — aucun texte d'avertissement ou de mention dans les écrans ni le gabarit (FIS1) ; la trace « avertissement vu » ne se fabrique pas par l'écran (elle est écrite par le service à la confirmation).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (règle « avertissement vu », par type de document et état du dispositif), A (l'émission exige la trace de l'avertissement : appel direct refusé), Ad, C, F1, F2 (avertissement avant l'émission), F2 (réglages et page d'information), P, +1 (première émission conditionnée à la trace d'un avertissement) → 9
- **Taille** : L (1 j)
- **Dépend de** : S0.15, S0.19.
- **Hors de la story** *(v0.4, complété en v0.5)* : la mention de non-certification et l'intitulé sur le document rendu, et « mention impossible à retirer » (6.11, rendu de la facture ; 6.5 et 6.9 pour l'avoir et la facture d'acompte) ; « jamais certifié, homologué, conforme… » sur tout ce que le service écrit : **6.14**, qui suit. Le critère garde son sens ; il passe dans la story qui pose son contrôle.

#### Story 6.14 — Ne jamais se dire certifié : les termes interdits refusés partout où le service écrit · `[CONTRE LE PROFIL : P12 ; G7]` · FR-072 (part « termes interdits ») · `[RÉEL : ATTEND R10]` *(v0.5 : nouvelle, découpée de 6.10, correction S3)*
- **Epic** : 6 — Facturation et encaissements · Must (pour tout profil « requis, non raccordé »)
- **Place** : Lot 5 ; Sprint 9
- **En tant que** professionnel **je veux** que le service n'écrive jamais, nulle part, qu'il est certifié ou que mes documents sont conformes **afin de** ne pas faire croire à mon client, ni croire moi-même, ce qui n'est pas.
- **Provenance** : neuf ; même mécanisme de recherche que FIS1 lexical (S0.18), sur une autre liste et un autre périmètre.
- **Critères Gherkin** *(critère venu de 6.10, sens inchangé)* : `Étant donné` la liste des termes interdits (« certifié », « homologué », « conforme », « accepté par l'administration », « ouvre droit à déduction », et leurs variantes ; liste du produit, tenue avec les textes de P12, « à valider », R1) `Quand` l'un d'eux apparaît dans ce que le service écrit (catalogue des textes des écrans, gabarits des documents et des courriels, messages d'erreur, contrat) `Alors` `verify` échoue et nomme le fichier et le terme. · `Étant donné` un texte du profil qui **dit** l'absence de certification (« non certifiée ») `Quand` le contrôle tourne `Alors` il est permis : le contrôle porte sur l'affirmation, pas sur le mot nié, par une liste d'exceptions écrite à côté de la liste.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — dépôt propre : contrôle vert ; mention « non certifiée » du profil acceptée.
  - `@negative` — « certifié » posé à l'essai dans un texte d'écran, puis dans un gabarit, puis dans un gabarit de courriel : trois échecs nommés.
  - `@edge` — autre casse, accent manquant, féminin et pluriel : refusés ; terme dans `docs/` ou `prototype/` : ignoré ; liste vide : le contrôle échoue au lieu de passer.
  - `@security` — le contrôle ne se désactive pas par une variable d'environnement ; il lit aussi les textes portés de Carnet.
- **Couches, dans l'ordre** : H.
- **Étapes (tours)** : H (liste des termes interdits et de leurs exceptions, à côté des textes de P12), H (recherche dans le catalogue des textes, les gabarits, les messages et le contrat, dans `verify`), +1 (premier contrôle lexical sur ce que le service écrit à l'utilisateur) → 3
- **Taille** : S (0,5 j)
- **Dépend de** : 6.10, S0.18.

#### Story 6.3 — Émettre une facture · `[CONTRE LE PROFIL : P5, P6, P7, P8, P12 ; G1, G2, G3, G4, G6, G8]` · FR-052, FR-070 (part « émission ») · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 9
- **En tant que** professionnel **je veux** rendre ma facture officielle **afin de** demander mon paiement.
- **Critères Gherkin** : `Étant donné` un brouillon de facture complet sur un profil « requis, non raccordé » `Quand` je demande l'émission `Alors` l'avertissement de non-certification m'est montré avant la confirmation (6.10). · `Étant donné` ma confirmation `Quand` la facture est émise `Alors` elle passe à « émise », reçoit sa référence (P8, G3), ses montants sont recalculés à la date d'émission, son instantané est pris avec la version et l'empreinte du cœur, et les interdictions du profil sont contrôlées avant de sceller (G8). · `Étant donné` une interdiction touchée `Alors` refus nommé, rien d'émis, aucune référence consommée. · `Étant donné` une facture émise `Quand` je tente de la modifier, de la remettre en brouillon ou de la supprimer `Alors` c'est refusé, par le service et par la base. · `Quand` je la remets au client `Alors` je peux la marquer « envoyée ». · Seul chemin pour la corriger ou l'annuler : l'avoir (6.4, 6.5).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — émission sur les deux profils ; instantané relu.
  - `@negative` — brouillon incomplet ; émission sans avertissement vu (appel direct : refusé) ; modification, suppression ou retour en brouillon d'une facture émise.
  - `@edge` — deux émissions simultanées ; double appui ; changement d'année ; révision du profil ; état « en attente de certification » porté par le socle et employé par aucun profil livré.
  - `@security` — **un cas par interdiction de chaque profil livré** ; référence attribuée par le service seul ; facture d'un autre inaccessible.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (règle « facture complète »), A (émettre : S0.19, S0.20, avertissement de 6.10), Ad, C, F1, F2 (émettre, marquer « envoyée »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 6.10, 6.14, 6.2, 6.1, S0.20.
- **À noter** *(v0.4)* : 6.10 et 6.14 viennent juste avant ; 6.3 en joue le parcours de bout en bout (avertissement vu, puis facture émise). Parcours de référence : FC-6, étape « émettre » ; FC-11 « un régime à interdictions » (tentative de forcer une taxe, refusée et nommée).

### Sprint 10 — Rendre la facture, encaisser, voir ce qui reste dû

**Ce que le PO voit à la fin** : FC-6 complet : la facture remise par les mêmes voies que le devis, avec sa mention de non-certification ; les paiements, le droit né d'un paiement, « payée » ; les sommes en jeu.

*5 stories, 3,75 jours, 31 tours. Ordre : 6.11 → 6.6 → 6.13 → 6.7 → 7.3.*

#### Story 6.11 — Rendre une facture présentable, et la remettre par les mêmes voies qu'un devis · `[CONTRE LE PROFIL : P1, P7, P12 ; G4, G7, G8]` · `[RÉEL : ATTEND R10]` · FR-040 à FR-043 (part « facture », défaut N10), FR-072 (part « mention ») *(v0.4 : découpée de 5.1)*
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 10
- **En tant que** professionnel **je veux** remettre mes factures comme mes devis (fichier, impression, courriel) **afin de** demander mon paiement sans rien remettre en page.
- **Critères Gherkin** : `Étant donné` une facture émise `Quand` je demande sa version à remettre `Alors` le service la rend depuis l'instantané seul, **par le rendu du cœur homologable** (identité stricte entre l'imprimé et l'instantané). · `Quand` elle est rendue `Alors` elle porte les mentions du profil pour la facture et le régime, dans l'ordre du profil ; le net à payer attendu ne s'imprime que si le profil le prévoit (P7). · `Étant donné` un profil « requis, non raccordé » `Alors` la facture porte la mention visible de non-certification et l'intitulé du profil, et rien qui imite un élément de certification, ni emplacement vide (FR-072). · Le logo imprimé est celui que l'instantané cite (`image_emise`, S4) *(v0.5)*. · `Étant donné` une facture émise `Quand` je l'imprime, l'obtiens en fichier ou la fais envoyer par courriel `Alors` les voies de 5.2 à 5.4 valent pour elle (défaut N10).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — facture rendue sur chaque profil, golden par profil ; remise par les trois voies.
  - `@negative` — version à remettre d'un brouillon de facture : refusée.
  - `@edge` — plusieurs pages ; net à payer présent mais non imprimé ; révision du profil après l'émission (rendu inchangé).
  - `@security` — aucun élément de certification imité ; mention impossible à retirer ; gabarit sans texte propre à un pays (FIS1) ; facture d'un autre inaccessible (1.4).
- **Couches, dans l'ordre** : Ad, F2, P.
- **Étapes (tours)** : Ad (rendu de la facture dans le cœur, par `RenduDocument`), Ad (mentions, net à payer, mention de non-certification), F2 (obtenir, imprimer, partager, envoyer depuis la fiche de la facture), P, +1 (premier rendu dans le cœur, identité imprimé et instantané) → 5
- **Taille** : M (0,75 j)
- **Dépend de** : 5.1, 5.2, 5.3, 5.4, 6.3, 6.10.
- **Hors de la story** : le rendu de l'avoir (6.5) et de la facture d'acompte (6.9), qui ajoutent chacun leur golden. Le **lien d'une facture** (« consulter et télécharger », défaut N10, FR-045) est la story **5.7** *(v0.6)*.
- **Parcours de référence** : FC-6, étape « remettre la facture ». `visuel` : golden du fichier de la facture, par profil.

#### Story 6.6 — Enregistrer un paiement reçu · `[CONTRE LE PROFIL : P1, P9, P10 ; G1, G6, G7]` · FR-055 (part « paiement ») *(v0.4 : le droit sur l'encaissement passe à 6.13)* · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 10
- **En tant que** professionnel **je veux** noter chaque somme reçue pour une facture, avec sa date, son moyen et une note **afin de** savoir ce qu'on me doit.
- **Critères Gherkin** : `Étant donné` une facture émise (la facture d'acompte : 6.9) `Quand` j'enregistre un paiement daté, avec sa somme et son **moyen** pris dans la liste du profil `Alors` il s'ajoute aux paiements de la facture, qui ne change pas. · La somme suit la forme d'un prix (entier d'unités mineures, décimales du profil). · Un paiement erroné se contre-passe ; rien n'est effacé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — un paiement ; plusieurs ; chaque moyen de la liste du profil.
  - `@negative` — paiement sur un brouillon ; date mal formée ; somme nulle ou négative ; moyen hors du profil ; somme trop fine.
  - `@edge` — trop-perçu (accepté avec un avertissement, proposition du PM) ; date future (refusée) ; contre-passation.
  - `@security` — facture d'un autre inaccessible ; paiement en ajout seul, refusé en base (NF-11) ; somme jamais reprise d'un calcul de l'écran ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (paiement, moyen, contre-passation), A, Ad (table `paiement` en ajout seul, sous les déclencheurs de S0.19), C, F1, F2 (page « paiement — nouveau »), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 6.3.
- **Hors de la story** *(v0.4)* : le droit sur l'encaissement (6.13) ; le paiement refusé sur une facture entièrement couverte par ses avoirs (6.4, qui vient après) ; le paiement d'une facture d'acompte (6.9).
- **Parcours de référence** : FC-6, étape « encaisser ».

#### Story 6.13 — Le droit sur l'encaissement né d'un paiement · `[CONTRE LE PROFIL : P9, P10 ; G1, G6, G7]` · `[RÉEL : ATTEND R10]` · FR-055 (part « droit »), FR-071 (part « droit sur l'encaissement ») *(v0.4 : découpée de 6.6)*
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 10
- **En tant que** professionnel **je veux** que le service calcule le droit que la règle de mon pays fait naître de certains paiements **afin de** savoir ce qui est dû, sans toucher à ma facture.
- **Critères Gherkin** : `Étant donné` un **droit sur l'encaissement** actif au profil dont la condition est remplie par un paiement (moyen, montant, document) `Quand` le paiement est enregistré `Alors` le droit est calculé par le service avec les valeurs du profil **à la date du paiement**, gardé avec le paiement (valeurs qui ont servi comprises), montré, et la facture et son total ne changent pas. · `Étant donné` un profil qui ne dit pas si le droit naît par paiement ou par document `Quand` plusieurs paiements le déclenchent `Alors` la règle d'attente écrite au profil s'applique, nommée à l'écran. · `Étant donné` un droit sur l'encaissement `Alors` il n'apparaît dans aucun total du document (FR-071).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — paiement par un moyen qui déclenche un droit et par un moyen qui n'en déclenche pas, avec les valeurs attendues du profil.
  - `@negative` — droit envoyé par l'écran : ignoré ; droit « déclaré, inactif » : aucun effet.
  - `@edge` — document juste au seuil ; plusieurs paiements qui déclenchent le même droit (règle d'attente nommée ; question R4) ; contre-passation d'un paiement qui avait fait naître un droit ; moyen dont le profil ne dit pas s'il déclenche le droit (aucun droit, G7).
  - `@security` — droit jamais repris de l'écran ; aucun libellé, taux ni seuil dans le code, le contrat ou l'écran (FIS1).
- **Couches, dans l'ordre** : D, A, Ad, C, F2, P.
- **Étapes (tours)** : D (condition et calcul du droit à la date du paiement), A, Ad (valeurs qui ont servi, gardées avec le paiement), C, F2 (droit montré), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 6.6.

#### Story 6.7 — Voir si une facture est payée · `[CONTRE LE PROFIL : P9 ; G6]` · défaut de produit · FR-056, FR-071 (part « net à payer »), FR-060 et FR-061 (part « factures », v0.4) · `[RÉEL : ATTEND R10]` · `[PROPOSITION DU PM : N12]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 5 ; Sprint 10
- **En tant que** professionnel **je veux** voir pour chaque facture si elle est non payée, payée en partie ou payée **afin de** relancer les bons clients.
- **Règle** : défaut de produit (ADR-016, point 2) : l'état se déduit en comparant les paiements au **net à payer attendu** de l'instantané (le total dû s'il n'y a pas de retenue) ; jamais gardé.
- **Critères Gherkin** : `Étant donné` une facture sans paiement `Alors` « non payée ». · `Étant donné` des paiements dont la somme est positive et inférieure au net à payer attendu `Alors` « payée en partie », avec le reste dû. · `Étant donné` des paiements qui l'atteignent `Alors` « payée ». · `Étant donné` une facture avec retenue du client `Quand` le client paie le net à payer attendu `Alors` « payée ». · Aucun moyen de saisir l'état. · *(v0.4)* `Étant donné` une facture non payée ou payée en partie `Quand` j'arrive sur l'accueil `Alors` elle apparaît parmi ce qui attend une action (FR-060, défaut N11) ; `Quand` j'ouvre le suivi (7.2) `Alors` son état de paiement y figure (FR-061).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — les trois états, avec et sans retenue.
  - `@negative` — état envoyé par l'écran : refusé ; état d'un brouillon : aucun.
  - `@edge` — paiement pile ; trop-perçu ; contre-passation qui fait redescendre l'état ; droit sur l'encaissement sans effet (6.13).
  - `@security` — état calculé par le service seul ; contrôles de 1.4.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (état déduit du net à payer attendu), A, Ad, C, F1, F2 (état sur la facture, au suivi et à l'accueil), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 6.6, 7.2, 7.4. 7.2 et 7.4, où l'état de paiement s'ajoute.
- **Hors de la story** *(v0.4)* : l'effet d'un avoir partiel sur l'état (N12, proposition du PM : reste dû = net à payer attendu de la facture moins celui de ses avoirs émis) : 6.5, qui vient après. La marque N12 est au titre parce que la règle de l'état, posée ici, est celle que la réponse du PO peut changer.
- **Parcours de référence** : FC-6, fin (« voir payée »).

#### Story 7.3 — Voir les sommes en jeu · `[CONTRE LE PROFIL : P1, P9 ; G6, G7]` · FR-062 · `[RÉEL : ATTEND R10]` · `[PROPOSITION DU PM : N12]`
- **Epic** : 7 — Suivi d'activité · Should
- **Place** : Lot 5 ; Sprint 10
- **En tant que** professionnel **je veux** voir ce qui me reste à encaisser **afin de** piloter mon activité.
- **Critères Gherkin** : `Étant donné` des factures non payées ou payées en partie `Quand` j'ouvre les sommes en jeu `Alors` je vois le reste à encaisser, calculé par le service sur le net à payer attendu de chaque facture moins ses paiements, dans la monnaie du profil. · `Étant donné` des devis envoyés sans réponse `Alors` leur total dû est montré à part. · `Étant donné` un montant qui dépend d'une valeur « non renseignée » `Alors` il n'est pas compté, et l'écran dit combien de documents sont laissés de côté.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — sommes d'un compte fourni, comparées à un calcul attendu.
  - `@negative` — aucun document : sommes nulles, dites comme telles.
  - `@edge` — facture avec retenue (le net à payer compte) ; trop-perçu ; droit sur l'encaissement (non compté).
  - `@security` — uniquement mes données ; aucune somme reprise de l'écran ; contrôles de 1.4.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (sommes calculées par le service), Ad (requêtes), C, F1, F2 (page « sommes en jeu »), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 6.7.
- **À noter** *(v0.4)* : au lot 5, marquée R10 comme lui. Si R10 répond « en amont de la facture », la part « devis envoyés sans réponse » se fabrique seule à la suite du lot 4 (taille S), et le reste suit l'épopée 6. L'effet d'un avoir partiel (N12) est éprouvé par 6.5.

## Lot 6 — Je corrige une facture par un avoir, je donne le lien d'une facture

`[RÉEL : ATTEND R10]` · **Ce que le professionnel a à la fin** : il corrige ou annule une facture émise par un avoir, dans le plafond que son pays permet, et tient le registre des avoirs quand le profil l'exige ; *(v0.6)* il donne à son client un lien où celui-ci consulte et télécharge sa facture ou son avoir, sans compte. 5.7 vient ici, et non au lot 4, parce qu'elle porte sur des factures (épopée 6, R10) et compte les avoirs d'une facture.

### Sprint 11 — Avoirs et registre

**Ce que le PO voit à la fin** : FC-10 : avoir partiel, avoir refusé au-delà du plafond (au total, puis sur un traitement), annulation par avoir total, registre des avoirs ; *(v0.6)* le client ouvre sans compte le lien d'une facture couverte par un avoir, voit qu'un avoir existe, télécharge le fichier ; le lien retiré ne montre plus rien.

*5 stories, 4 jours, 35 tours. Ordre : 6.5 → 6.12 → 6.4 → 6.8 → 5.7.*

#### Story 6.5 — Corriger une facture émise par un avoir · `[CONTRE LE PROFIL : P7, P8, P12, P13 ; G1, G2, G3, G4, G6, G8]` · FR-054, FR-061 (part « avoirs liés au suivi », v0.6.2), FR-040 et FR-072 (part « avoir rendu », v0.5) *(réécrite en v0.3)* · `[RÉEL : ATTEND R10]` · `[PROPOSITION DU PM : N12]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 6 ; Sprint 11
- **En tant que** professionnel **je veux** corriger une erreur sur une facture déjà émise en émettant un avoir **afin de** rester en règle sans toucher au document d'origine.
- **Critères Gherkin** : `Étant donné` une facture émise `Quand` je prépare un avoir `Alors` il est rattaché à elle, porte **la référence de la facture d'origine**, et ne contient que ce que le profil permet (même client, même objet, tout ou partie des mêmes articles, mêmes traitements). · `Étant donné` un profil qui exige un **motif** `Quand` il est vide `Alors` l'avoir est refusé ; sinon il est gardé dans l'instantané. · `Étant donné` le **plafond du cumul** du profil (aucun, ou au total ; le plafond par traitement et par prélèvement est 6.12) `Quand` l'avoir le ferait dépasser, avoirs déjà émis compris `Alors` refus qui dit ce qui dépasse et de combien ; rien n'est émis ; le contrôle se fait dans la transaction qui scelle l'avoir. · `Étant donné` un avoir complet `Quand` je l'émets `Alors` il est un document émis : référence de sa propre suite, instantané, montants du service, interdictions contrôlées, avertissement de non-certification sur un profil non raccordé (6.10) ; la facture d'origine ne change pas. · Sens des montants : celui du profil, ou le choix du socle (montants positifs sur un document inverse). · Pièces exigées pour un client particulier : **rien n'est collecté** tant que R9 n'est pas tranchée ; l'avoir s'émet sans elles. · *(v0.4, FR-061)* `Étant donné` une facture couverte par des avoirs `Quand` je la vois au suivi (7.2) `Alors` ses avoirs y sont liés. · *(v0.5, correction S2 ; FR-040, FR-072)* `Étant donné` un avoir émis `Quand` je demande sa version à remettre `Alors` il est rendu depuis l'instantané seul, par le rendu du cœur (6.11), avec **ses mentions propres** (P7 pour l'avoir, P13 : référence de la facture d'origine, motif quand il est exigé), dans l'ordre du profil ; sur un profil « requis, non raccordé », il porte **la mention visible de non-certification et l'intitulé du profil**, impossibles à retirer, et rien qui imite un élément de certification. · *(v0.5, N12, proposition du PM)* `Étant donné` une facture couverte en partie par un avoir `Quand` son état de paiement et les sommes en jeu sont calculés `Alors` le reste dû est le net à payer attendu de la facture moins celui de ses avoirs émis.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — avoir partiel sur une ligne ; avoir de toute la facture ; sur les deux profils, avec leurs plafonds et valeurs attendues ; avertissement vu avant l'émission (6.10) ; avoir rendu présentable (golden par profil, par le rendu de 6.11), mention de non-certification et intitulé du profil présents sur le profil du Niger.
  - `@negative` — dépassement au total ; motif vide exigé ; article ou traitement absent de la facture ; autre client ; avoir sur un brouillon.
  - `@edge` — avoir pile au plafond ; deux avoirs simultanés près du plafond (un seul passe) ; avoirs successifs jusqu'à couvrir la facture ; avoir après des paiements ; plafond « aucun » ; état de paiement et sommes en jeu après un avoir partiel (question N12, proposition du PM ; cas venus de 6.7 et 7.3).
  - `@security` — facture d'un autre introuvable ; plafond impossible à contourner en découpant ; montants jamais repris de l'écran ; aucune pièce d'identité stockée (NF-13, R9) ; mention de non-certification impossible à retirer de l'avoir rendu ; gabarit de l'avoir sans texte propre à un pays (FIS1).
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (avoir : rattachement, référence d'origine, motif, plafond au total), A (préparer ; émettre par S0.19, S0.20 et l'avertissement de 6.10), Ad (plafond contrôlé dans la transaction qui scelle), Ad (gabarit de l'avoir dans le cœur : mentions propres de P7 et P13, mention de non-certification et intitulé, *v0.5, correction S2*), C, F1, F2 (page « avoir — nouveau »), P, +1 (premier document inverse) → 9
- **Taille** : L (1 j)
- **Dépend de** : 6.3, 6.11, 6.7.
- **Hors de la story** *(v0.4)* : le plafond par traitement de taxe et par prélèvement (6.12) ; l'avoir sur une facture d'acompte (6.9).
- **Parcours de référence** : FC-10 « corriger par un avoir ». `e2e` : avoir partiel, refus au-delà du plafond. `visuel` : golden de l'avoir rendu, par profil.

#### Story 6.12 — Plafonner l'avoir par traitement de taxe et par prélèvement · `[CONTRE LE PROFIL : P13 ; G2, G6]` · `[RÉEL : ATTEND R10]` · FR-054 (part « plafond fin ») *(v0.4 : découpée de 6.5)*
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 6 ; Sprint 11
- **En tant que** professionnel **je veux** que le service refuse un avoir qui dépasserait ce que la règle de mon pays permet pour un traitement de taxe ou un prélèvement **afin de** rester en règle même quand le total, lui, passe.
- **Critères Gherkin** : `Étant donné` un profil dont le plafond du cumul est « par total, par traitement de taxe et par prélèvement » `Quand` un avoir dépasserait ce plafond sur un traitement ou sur un prélèvement, avoirs déjà émis compris, alors que le total passe `Alors` il est refusé, avec ce qui dépasse et de combien ; rien n'est émis. · Le contrôle se fait dans la transaction qui scelle l'avoir, sur les instantanés de la facture et de ses avoirs.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — avoir sur tout un traitement, accepté ; sur les deux profils, avec leurs plafonds et valeurs attendues.
  - `@negative` — dépassement sur un seul traitement ; dépassement sur un prélèvement.
  - `@edge` — pile au plafond d'un traitement ; deux avoirs simultanés près du plafond d'un traitement (un seul passe) ; plafond « aucun » ou « par total » (rien de plus n'est contrôlé).
  - `@security` — plafond impossible à contourner en découpant en plusieurs avoirs ; montants jamais repris de l'écran.
- **Couches, dans l'ordre** : D, A, Ad, F2.
- **Étapes (tours)** : D (cumul par traitement et par prélèvement), A (refus qui dit ce qui dépasse), Ad (contrôle dans la transaction, simultanéité), F2 (message de refus) → 4
- **Taille** : S (0,5 j)
- **Dépend de** : 6.5.

#### Story 6.4 — Annuler une facture émise, par un avoir total · `[CONTRE LE PROFIL : P13 ; G1, G2]` · FR-053 *(réécrite en v0.3)* · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must
- **Place** : Lot 6 ; Sprint 11
- **En tant que** professionnel **je veux** annuler une facture émise à tort **afin de** ne pas réclamer un paiement indu.
- **Règle** : annuler, c'est émettre un avoir qui couvre tout ce que les avoirs précédents n'ont pas couvert (G2). La facture ne change pas ; elle est dite « annulée », état **déduit**.
- **Critères Gherkin** : `Étant donné` une facture émise sans avoir `Quand` je demande son annulation et que je donne le motif quand le profil l'exige `Alors` un avoir total est préparé et s'émet selon 6.5 ; la facture, sa référence et son instantané ne changent pas ; elle est montrée « annulée ». · `Étant donné` une facture déjà créditée en partie `Quand` je l'annule `Alors` l'avoir ne couvre que le reste. · `Étant donné` une facture qui a reçu des paiements `Quand` je l'annule `Alors` les paiements restent tels quels et je suis prévenu.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — annulation sans paiement ; annulation d'une facture déjà créditée en partie.
  - `@negative` — annuler un brouillon ; annuler une facture entièrement couverte ; motif vide quand il est exigé ; paiement sur une facture entièrement couverte par ses avoirs : refusé (proposition du PM, FR-055 ; cas venu de 6.6).
  - `@edge` — deux annulations simultanées (une passe, l'autre est refusée par le plafond) ; facture avec paiements ; facture « annulée » montrée comme telle au suivi (7.2 ; cas venu de 7.2).
  - `@security` — facture d'un autre inaccessible ; aucun chemin pour marquer « annulée » sans avoir.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (« annulée » déduit des avoirs), A (annuler = avoir du reste ; refus d'un paiement sur une facture entièrement couverte, dans le cas d'usage du paiement de 6.6), Ad (route « annuler » ; refus de paiement contrôlé dans la transaction, *v0.5, correction S4*), C (geste « annuler » et refus de paiement dans le contrat, *v0.5*), F1, F2 (« annuler », état montré), P → 7
- **Taille** : M (0,75 j)
- **Dépend de** : 6.5.
- **À noter** *(v0.4)* : gardée à part de 6.5 : elle a son geste, son état déduit et sa place dans FC-10. La facture d'acompte annulée est éprouvée par 6.9. *(v0.5, correction S4)* : le nouveau geste « annuler » et le refus de paiement sur une facture couverte touchent l'adaptateur HTTP, le contrat et le client généré ; ces étapes manquaient (4 → 7 tours, S → M).

#### Story 6.8 — Tenir le registre des avoirs · `[CONTRE LE PROFIL : P13 ; G4, G7]` · FR-058 · `[RÉEL : ATTEND R10]`
- **Epic** : 6 — Facturation et encaissements · Must quand le profil l'exige
- **Place** : Lot 6 ; Sprint 11
- **En tant que** professionnel **je veux** consulter et exporter le registre de mes avoirs quand la règle de mon pays l'exige **afin de** le présenter à l'administration sans le tenir à la main.
- **Critères Gherkin** : `Étant donné` un profil qui exige un registre `Quand` je l'ouvre `Alors` une ligne par avoir émis, avec les colonnes du profil dans son ordre, tirées des instantanés seuls. · `Étant donné` une colonne exigée dont la donnée n'est pas collectée (R9) `Alors` la case est marquée « non collectée ». · `Quand` je choisis une période et que j'exporte `Alors` un fichier structuré et un fichier imprimable, identiques au registre affiché. · `Étant donné` un profil qui n'exige pas de registre `Alors` il n'est pas proposé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — registre de plusieurs avoirs sur le profil du Niger ; export.
  - `@negative` — registre demandé sur un profil qui ne l'exige pas ; période mal formée.
  - `@edge` — aucun avoir ; fiche client modifiée après l'avoir (le registre montre l'instantané) ; période à cheval sur deux années ; révision qui ajoute une colonne.
  - `@security` — limité aux avoirs du compte ; aucune donnée personnelle hors de ce que le profil exige ; export réservé au propriétaire.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (lecture des instantanés, colonnes du profil), Ad (export structuré et imprimable par `RenduDocument`), C, F1, F2 (page « registre des avoirs »), P → 6
- **Taille** : M (0,75 j)
- **Dépend de** : 6.5, 5.1.
- **À noter** *(v0.4)* : l'export imprimable passe par le rendu de 5.1 (décision T13). Parcours de référence : FC-10, fin (registre des avoirs).

#### Story 5.7 — Le client consulte et télécharge sa facture par un lien · `[CONTRE LE PROFIL : P7, P12, P14 ; G1, G4]` · FR-045, FR-072 (part « page du lien ») · `[RÉEL : ATTEND R10]` · `[RÉEL : ATTEND R20]` · `[PROPOSITION DU PM : FR-045]` *(v0.6 : nouvelle ; défaut N10, ADR-019)*
- **Epic** : 5 — Remise des documents · Should
- **Place** : Lot 6 ; Sprint 11
- **En tant que** client d'un professionnel **je veux** ouvrir depuis mon téléphone, sans compte, une facture qu'on m'a adressée et en télécharger le fichier **afin de** la garder et la payer.
- **Ce qui est décidé** (ADR-019, qui fait foi) : **le mécanisme du lien d'acceptation, sans le code**. Jeton de 32 octets **après le `#`**, empreinte SHA-256 seule en base ; ligne de **`lien_document`** (créée par 5.5), usage **`consultation`**, un lien par document et par usage : **redemander** remplace l'empreinte et les dates (l'ancien cesse de valoir), **retirer** efface la ligne. **Pour quoi** : une facture, une facture d'acompte ou un avoir **émis** ; refusé : brouillon, devis (il a son lien d'acceptation), document non imprimable sur un profil raccordé. **Durée** : `valable_jusqu_au` = **30 jours après la création** (défaut réversible, réglable par l'environnement, **R20**), échéance lue dans le fuseau P14. Chaque lien de consultation créé laisse une ligne **`trace_remise`** (voie `lien`, destinataire vide). **Bornes** : même 404 (`lien_invalide`) pour un lien inconnu, faux, retiré, remplacé, périmé ou d'un compte fermé ; **au plus 20 fichiers fabriqués par lien et par 24 heures**, compté en base (`fichiers_compte`, `fichiers_depuis`), puis 429 ; *(v0.6.1, ADR-019 amendée)* **fenêtre fixe** : elle s'ouvre au premier fichier fabriqué et dure 24 heures, une demande après sa fin en ouvre une nouvelle ; redemander le lien remet le compteur à zéro ; borne de taille de l'ADR-012 ; `Cache-Control: no-store`, `noindex`, `Referrer-Policy: no-referrer` ; aucun identifiant interne ni aucune donnée hors de la vue de l'instantané ; aucune écriture hors du compteur. **Page** : la page statique du lien (5.5), second îlot « consulter » ; la page dit **combien** d'avoirs existent, sans référence ni contenu (proposition du PM). **Téléchargement** : l'îlot envoie le jeton **dans le corps** d'un `POST` et reçoit le PDF (`Content-Disposition: attachment`, nom `<type>-<reference>.pdf`), fabriqué par `RenduDocument`, jamais gardé. Le lien **n'entre jamais dans le message de remise** (5.4, FR-043).
- **Critères Gherkin** : `Étant donné` une facture, une facture d'acompte ou un avoir émis `Quand` le professionnel demande son lien `Alors` il obtient une adresse propre à ce document, qu'il peut transmettre, valable 30 jours (R20) ; une ligne `trace_remise` est écrite. · `Étant donné` ce lien, encore valable `Quand` le client l'ouvre `Alors` il voit **ce document**, tel que son instantané le porte, et rien d'autre, et il peut en télécharger le fichier, identique au document présentable (6.11, FR-042). · `Étant donné` un profil dont le dispositif est « requis, non raccordé » `Quand` le client ouvre le lien `Alors` la page et le fichier portent la mention de non-certification du profil, et rien qui imite un élément de certification (FR-072). · `Étant donné` une facture couverte depuis par un avoir, ou annulée par un avoir total `Quand` le client ouvre le lien `Alors` elle est montrée inchangée, et la page dit combien d'avoirs existent, sans en montrer le contenu (**proposition du PM**). · `Étant donné` un lien retiré, remplacé en en redemandant un, ou dont la validité est passée `Quand` on l'ouvre `Alors` rien du document n'est montré, avec la même réponse qu'un lien inconnu. · *(v0.6, voir « En v0.6 », point 4)* `Étant donné` vingt fichiers déjà fabriqués par ce lien dans la fenêtre de 24 heures en cours *(v0.6.1 : fenêtre fixe, ADR-019, point 4)* `Quand` on en demande un de plus `Alors` c'est refusé (429) ; la page reste lisible. · *(v0.6.2, V1 ; ADR-019, point 3)* `Étant donné` un document « en attente de certification » ou « refusé par le dispositif » sur un profil raccordé `Quand` le professionnel demande son lien `Alors` c'est refusé, la raison est nommée, et aucune ligne `lien_document` ni `trace_remise` n'est écrite.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — le client ouvre le lien d'une facture, la voit, télécharge le fichier (empreinte égale à celle du rendu de l'instantané) ; même parcours pour un avoir ; le professionnel retire le lien.
  - `@negative` — lien inconnu ou faux ; lien retiré ; lien remplacé ; lien périmé (données antidatées) ; lien demandé pour un brouillon ou pour un devis (refusés) ; *(v0.6.2, V1)* lien demandé pour un document « en attente de certification », puis « refusé par le dispositif », sur un **profil d'essai raccordé** (les deux états sont portés par le socle, S0.19, et employés par aucun profil livré) : refusé et nommé, rien d'écrit ; vingt et unième fichier dans la fenêtre (429).
  - `@edge` — lien ouvert plusieurs fois ; lien ouvert après une révision du profil (le document ne change pas) ; facture « annulée » par avoir total ; échéance du lien le jour même, dans le fuseau P14 ; fenêtre du compteur écoulée (le compteur repart) ; *(v0.6.1)* lien redemandé après vingt fichiers : le compteur repart à zéro (ADR-019, point 2) ; fichier au-delà de la borne de taille (refusé, nommé). *(La facture d'acompte est portée par 6.9, le compte fermé par 1.6 : voir « Hors de la story ».)*
  - `@security` — un lien ne se devine pas ; le jeton n'apparaît ni dans le chemin, ni dans un paramètre, ni au journal ; il ne donne accès à aucun autre document, à aucune fiche, à aucun autre client ; la réponse ne porte aucun identifiant interne ; aucune modification ; essais répétés freinés (limite d'adresse réseau des routes ouvertes) ; réponses `no-store` et page `noindex` ; la lecture par empreinte est énumérée (S0.9) et la lecture du document se fait dans la transaction du propriétaire ; texte piégé de l'instantané sans effet.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (usage `consultation`, validité, document permis : émis, et imprimable sur un profil raccordé, *v0.6.2*), A (obtenir, redemander, retirer un lien ; consulter et obtenir le fichier par le lien ; nombre d'avoirs), Ad (usage `consultation` dans `lien_document`, `valable_jusqu_au`, compteur ; `trace_remise`), Ad (routes publiques « consulter » et « fichier » : `POST` avec le jeton dans le corps, réponse binaire, compteur et 429, en-têtes, même 404), C, F1, F2 (îlot « consulter » de la page du lien ; « obtenir le lien », « retirer le lien » sur la fiche d'un document émis), P, +1 (première réponse binaire sur une route ouverte sans compte, sous compteur) → 9
- **Taille** : L (1 j)
- **Dépend de** : 5.5, 5.4, 6.11, 6.5, 6.4. 5.5 pour la table ; 5.4 pour `trace_remise` ; 6.11 pour le rendu de la facture (donc T13) ; 6.5 et 6.4 pour les avoirs comptés et la facture annulée.
- **Hors de la story** : le cas « **compte fermé** » (le lien cesse de valoir) est porté par **1.6**, où la fermeture existe ; le lien d'une **facture d'acompte** par **6.9**, où ce type existe.
- **Ce qui reste ouvert** : R20 (durée du lien), au PO : défaut appliqué, d'où la marque.
- **Parcours de référence** : FC-6, étape « remettre la facture », par le lien. `e2e` : ouverture sans compte, dans une session isolée ; téléchargement. `visuel` : goldens de la page du lien d'une facture (valable, avec avoir, retiré).

## Lot 7 — Mes données m'appartiennent

**Ce que le professionnel a à la fin** : il récupère une copie structurée de toutes ses données, *(v0.6)* exporte les factures d'une période pour son comptable, peut fermer son compte, et ses documents émis restent conservés jusqu'à leur échéance, puis sont effacés. 1.5, 1.6 et 1.7 ne dépendent pas de R10 : si l'épopée 6 recule, elles viennent juste après le lot 4 (1.6 ne tient de 5.7 qu'un cas de test, qui passerait alors à 5.7). **7.5 porte sur des factures** : elle suit l'épopée 6 et sa marque R10, et recule avec elle.

### Sprint 12 — Copie, fermeture, effacement à l'échéance

**Ce que le PO voit à la fin** : « je télécharge mes données (l'archive relue par le programme d'essai), *(v0.6)* j'exporte le mois pour mon comptable (le tableau ouvert dans un tableur, les fichiers à côté), je ferme mon compte en ressaisissant mon mot de passe, mes documents émis restent conservés avec leur échéance » ; l'effacement à l'échéance, sur une base d'essai à données antidatées, tâche allumée ; la même tâche éteinte, qui n'efface rien.

*4 stories, 3,5 jours, 30 tours. Ordre : 1.5 → 7.5 → 1.6 → 1.7.*

#### Story 1.5 — Récupérer une copie structurée de ses données · `[CONTRE LE PROFIL : G4, G7]` · défaut Q9 · FR-005 *(v0.5 : format de l'ADR-018)*
- **Epic** : 1 — Comptes et accès · Must
- **Place** : Lot 7 ; Sprint 12
- **En tant que** professionnel **je veux** télécharger une copie complète de mes données, dans un format qu'un autre logiciel peut relire **afin de** les garder par-devers moi et de pouvoir les emporter ailleurs.
- **Format, décidé** *(v0.5, correction B4 tranchée par l'ADR-018)* : une archive ZIP `copie-donnees-AAAA-MM-JJ.zip` (date du jour dans le fuseau P14), servie en `application/zip` et à enregistrer ; dedans `LISEZMOI.txt`, `donnees.json` (JSON, UTF-8 ; en tête `format`, `version_format` = 1, `produite_le`, `perimetre` = `"compte"`), `schema/donnees.schema.json`, `documents/<type>-<reference>.pdf`, et `manifeste.json` **écrit en dernier** (chaque fichier, sa taille, son empreinte SHA-256, `"complet": true`). Règles de forme du contrat : montant en entier d'unités mineures avec monnaie et décimales, ISO 8601, UUID, clés du profil avec son code et sa révision, aucune liste fermée de pays. Le schéma est **produit par le programme** qui produit la spec (DTO annotés), sous `openapi/copie.schema.json`, et le gate `contrat` le régénère et le compare. Bibliothèque `zip`, **neuve**, hors du cœur (`adaptateurs`), figée par `Cargo.lock`, vérifiée en licence et en maintenance, inscrite au plan de vulnérabilités.
- **Critères Gherkin** : `Étant donné` un compte avec des données `Quand` je demande ma copie depuis « Mon compte » `Alors` je reçois un fichier qui contient l'identité de l'entreprise (pays, régime, déclarations, identifiants), les fiches clients (identifiants, qualités), les brouillons, et chaque document émis tel que son instantané le porte, avec ses paiements, ses traces (`trace_remise`, `reponse_devis`) et son fichier présentable, chacun dans une **structure décrite et lisible par un programme** : l'archive de l'ADR-018 *(précisé en v0.5)*. · *(v0.6, ADR-018 amendée)* `Étant donné` des prestations habituelles et des clients archivés `Quand` je récupère ma copie `Alors` `donnees.json` porte une section **`prestations`**, et chaque client porte **`archive_le`** (vide pour un client courant), décrits par le schéma comme le reste. · `Étant donné` un document émis `Quand` je le retrouve dans la copie `Alors` son `instantane` est recopié tel qu'il est gardé, avec son empreinte de contenu, jamais recalculé ; un document dont le fichier ne peut pas être fabriqué a `fichier` à `null` et un `motif_absence`. · `Étant donné` une archive `Quand` le manifeste manque, ou qu'une taille ou une empreinte ne correspond pas `Alors` elle est incomplète ; l'écran ne dit « copie prête » qu'à la fin du téléchargement. · `Étant donné` le code `Quand` la forme de la copie change sans que son schéma change `Alors` le gate `contrat` échoue. · `Étant donné` deux professionnels `Quand` l'un récupère ses données `Alors` la copie ne contient rien de l'autre.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — copie d'un compte fourni, relue par un **programme d'essai** qui ouvre l'archive, vérifie le manifeste, valide `donnees.json` contre le schéma et retrouve chaque élément.
  - `@negative` — demande sans session : refusée ; coupure pendant le téléchargement : rien de partiel présenté comme complet ; archive tronquée ou sans manifeste : le programme d'essai la dit incomplète ; DTO de la copie modifié sans régénérer le schéma : `contrat` échoue.
  - `@edge` — compte vide ; compte très fourni (durée mesurée et écrite : limite nommée par l'ADR-018, point 6) ; *(v0.6)* compte sans prestation (section vide) et client archivé (`archive_le` rempli) ; valeur « non renseignée » au profil (absente de la copie comme du document, ni zéro ni vide) ; brouillon « à rattacher » ; document « en attente de certification » (`fichier` à `null`, motif) ; écriture pendant la copie (rien n'y entre à moitié : une seule transaction de lecture).
  - `@security` — copie limitée aux données du compte, accessible à son seul propriétaire connecté, par une lecture (`GET`, aucune écriture) ; **jamais dans la copie** : empreinte de mot de passe, secrets et empreintes de session ou de lien, jetons d'acceptation, file des courriels, journaux ; aucun nombre flottant ; noms de fichiers en ASCII, sans chemin qui sorte de l'archive.
- **Couches, dans l'ordre** : A, Ad, C, F1, F2, P.
- **Étapes (tours)** : A (copie : tout le compte, instantanés tels quels, une transaction de lecture), Ad (archive ZIP en flux, `donnees.json`, fichiers présentables, manifeste écrit en dernier), C (schéma de la copie produit avec la spec et comparé par `contrat`), F1, F2 (« mes données » dans « Mon compte »), P, +1 → 7
- **Taille** : M (0,75 j)
- **Dépend de** : S0.19, 5.1 ; *(v0.6)* 3.7 et 4.13, pour `archive_le` et `prestations`.
- **Hors de la story** : recharger une copie (défaut Q9) ; l'export d'une période pour son comptable (FR-063, story **7.5**, qui reprend le code de l'archive et du manifeste écrit ici) ; la préparation en tâche avec un lien à usage unique, si la durée mesurée dépasse ce que la cible tolère (révision de l'ADR-018).
- **À noter** *(v0.4, revu en v0.5)* : la note « format, choix de l'Architecte » est retirée : l'ADR-018 le décide (couches et étapes inchangées, comme elle le dit). 5.1 est ajoutée aux dépendances : le fichier présentable passe par `RenduDocument`. Placée après les documents émis de tous types pour ne pas la refaire à chaque type ; si R10 fait reculer l'épopée 6, elle vient juste après le lot 4.

#### Story 7.5 — Exporter les factures d'une période pour son comptable · `[CONTRE LE PROFIL : P1, P14 ; G4, G7]` · FR-063 · `[RÉEL : ATTEND R10]` · `[RÉEL : ATTEND R21]` · `[PROPOSITION DU PM : FR-063]` *(v0.6 : nouvelle ; défaut Q12, ADR-020)*
- **Epic** : 7 — Suivi d'activité · Should
- **Place** : Lot 7 ; Sprint 12
- **En tant que** professionnel **je veux** obtenir en une fois les factures d'une période, en un fichier tableur et avec leurs documents **afin de** les remettre à mon comptable sans les recopier.
- **Ce qui est décidé** (ADR-020, qui fait foi) : une archive **`export-comptable-<du>-<au>.zip`**, produite par le code de la copie (1.5 : conteneur, manifeste écrit en dernier, marque de complétude) : `LISEZMOI.txt` (en français : période, règle des montants, règle des cellules vides, date de l'état de paiement, comment ouvrir le tableau), `documents.csv`, `documents/<type>-<reference>.pdf`, `manifeste.json` (`format` `"devis-factures.export-comptable"`, `version_format` 1, période, liste des colonnes). **CSV** (défaut réversible, **R21**) : RFC 4180, séparateur `;`, UTF-8 avec BOM, première ligne les clés des colonnes ; montants en **entiers d'unités mineures** tels que l'instantané les porte, avec `monnaie` et `decimales` sur chaque ligne ; dates ISO 8601 ; types par clé générique ; **cellule vide** pour une valeur absente, `0` pour un montant nul ; un texte saisi qui commence par `=`, `+`, `-`, `@`, une tabulation ou un retour chariot est précédé d'une apostrophe. **Colonnes** (version 1) : `type`, `reference`, `date_emission`, `document_origine`, `client`, `monnaie`, `decimales`, `total_hors_taxe`, `total_taxe`, `total_du`, `net_a_payer_attendu`, `etat_paiement`, `fichier`, `motif_absence_fichier` ; liste produite avec la spec (`openapi/export-comptable.colonnes.json`) et comparée par `contrat`. **Période** comprise, comparée à `emis_le` (P14), **au plus 366 jours** (réglable). Factures, factures d'acompte et avoirs émis (proposition du PM). **Exception nommée** (PRD v0.4.1) : `etat_paiement` est déduit à la date de l'export des paiements et du net à payer attendu. Une lecture (`GET`, sous session), une transaction de lecture, en flux ; jamais gardée.
- **Critères Gherkin** : `Étant donné` des documents émis `Quand` je choisis une période et je demande l'export `Alors` j'obtiens l'archive, avec **une ligne par document émis** dans la période, tirée des **instantanés** sauf l'état de paiement, et le fichier présentable de chaque document. · `Étant donné` un montant `Quand` il est exporté `Alors` il est celui de l'instantané, au chiffre près, en entier d'unités mineures avec sa monnaie et son nombre de décimales ; aucun montant n'est recalculé. · `Étant donné` un document exporté `Quand` sa colonne `etat_paiement` est écrite `Alors` c'est la seule qui ne vient pas de l'instantané : déduite, à la date de l'export, des paiements enregistrés et du net à payer attendu ; le `LISEZMOI.txt` dit à quelle date elle vaut. · `Étant donné` une valeur « non renseignée » `Quand` le document est exporté `Alors` sa cellule est **vide, jamais zéro**, et le `LISEZMOI.txt` le dit ; un montant nul s'écrit `0` (G7). · `Étant donné` une période sans document `Quand` je l'exporte `Alors` j'obtiens un export valide et vide, dit comme tel. · `Étant donné` un document non imprimable `Quand` il est exporté `Alors` sa ligne est écrite, sans fichier, avec son motif. · *(v0.6, voir « En v0.6 », point 3)* `Étant donné` une période de plus de 366 jours `Quand` je demande l'export `Alors` c'est refusé et nommé. · `Étant donné` le code `Quand` la ligne d'export change sans que la liste des colonnes change `Alors` le gate `contrat` échoue.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — export d'un mois avec factures et avoir, sur le profil du Niger et sur la fixture France (nombres de décimales différents) ; montants comparés aux instantanés ; archive relue par le programme d'essai de 1.5 (manifeste vérifié).
  - `@negative` — période mal formée ; fin avant le début ; période de 367 jours ; demande sans session ; liste des colonnes changée sans régénération (`contrat` échoue).
  - `@edge` — période à cheval sur deux années ; document émis le dernier jour de la période, tard le soir (date calendaire du fuseau P14) ; facture « annulée » par avoir total ; facture avec retenue (net à payer distinct) ; facture payée en partie (état de paiement à la date de l'export) ; très nombreux documents ; nom de client avec `;`, guillemet, fin de ligne ou accents ; document « en attente de certification » (sans fichier, motif) ; *(v0.6.1, ADR-020, point 3)* 366 jours sur une année bissextile, bornes comprises : acceptée ; 367 : refusée. *(La facture d'acompte est portée par 6.9.)*
  - `@security` — l'export ne contient que les documents du compte, accessible à son seul propriétaire connecté, par une lecture (`GET`) ; aucune donnée hors des instantanés, sauf l'exception nommée ; nom de client qui commence par `=` ou `@` : neutralisé par l'apostrophe ; aucune colonne nommée d'après une taxe, un identifiant ou un prélèvement d'un pays (FIS1, lexical) ; noms de fichiers en ASCII, sans chemin qui sorte de l'archive ; aucun nombre flottant.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (période, bornes ; ligne d'export ; règle des cellules et des montants), A (`ExporterPeriode` : documents de la période, état de paiement déduit, une transaction de lecture), Ad (lecture en flux des instantanés et des paiements), Ad (écriture du CSV : RFC 4180, BOM, neutralisation des formules ; archive, `LISEZMOI.txt` et manifeste repris de 1.5), C (colonnes produites avec la spec et comparées ; réponse binaire), F1, F2 (page « Export pour le comptable » : période, export), P, +1 (premier CSV, neutralisation des formules) → 9
- **Taille** : L (1 j)
- **Dépend de** : 1.5, 6.11, 6.7, 6.5. 1.5 pour l'archive et son manifeste ; 6.11 pour le rendu de la facture (donc T13) ; 6.7 pour l'état de paiement déduit ; 6.5 pour les avoirs.
- **Hors de la story** : les factures d'acompte entrent avec **6.9** sans retoucher le code (cas de test porté là) ; une ventilation par traitement de taxe (second tableau, additif, si un comptable la demande : R21) ; un accès donné au comptable (Q12) ; le registre des avoirs (6.8).
- **Ce qui reste ouvert** : R21 (forme lue par le logiciel du comptable), à faire confirmer par un comptable qui travaille au Niger : défaut appliqué, d'où la marque.
- **Parcours de référence** : **FC-12**, « exporter le mois pour son comptable » (PRD § 9, v0.5.1). `e2e` : choisir la période, recevoir l'archive, la relire. `visuel` : golden de la page « Export pour le comptable ».

#### Story 1.6 — Fermer son compte ; les documents émis restent conservés · `[CONTRE LE PROFIL : P11, P14 ; G1, G5, G7]` · défaut Q14 · FR-009, FR-027 (part « fiche archivée effacée »), FR-045 (part « compte fermé »), v0.6 · `[RÉEL : ATTEND R17]` · `[RÉEL : ATTEND R19]` *(v0.5 : mécanisme de l'ADR-017, points 1 à 3 et 5)*
- **Epic** : 1 — Comptes et accès · Should
- **Place** : Lot 7 ; Sprint 12
- **En tant que** professionnel **je veux** fermer mon compte et repartir avec une copie de mes données **afin de** cesser d'utiliser le service, sans que mes documents émis disparaissent avant la durée que la loi de mon pays impose.
- **Ce qui est décidé** *(v0.5, ADR-017 ; remplace « choix de l'Architecte »)* : état **« fermé »**, définitif (un compte fermé ne se rouvre pas ; la réinscription donne un compte neuf). Cas d'usage `FermerCompte`, depuis « Mon compte », par le titulaire connecté, **après ressaisie de son mot de passe actuel** (la « confirmation explicite » de FR-009). La fermeture est **une seule transaction** (propriétaire pour les tables métier, accès de plateforme énuméré par S0.9 pour `compte`, `session`, `jeton_lien`) : tout ou rien. **Table par table** (ADR-017, point 2) : `compte` gardé, état « fermé », `ferme_le` posé, empreinte du mot de passe effacée, échecs et verrou remis à zéro, **adresse déplacée de la colonne unique `adresse` vers `adresse_de_contact`** ; effacés : `session`, `jeton_lien`, `entreprise`, `identifiant_legal`, `client` (*v0.6* : clients courants **et archivés**, R22), `devis` et `ligne_devis`, *v0.6.1* : **`brouillon_facture`** et **`ligne_brouillon_facture`** (6.2 ; ADR-017 amendée, v0.8), `courriel_sortant` (messages en attente compris), *v0.6* : **`lien_document`, les deux usages** (acceptation et consultation, codes compris ; table globale, effacée par l'accès de plateforme comme `session`), **`prestation`**, `compteur_numero` ; gardés inchangés : `document_emis`, `certification`, `paiement`, `trace_remise`, `reponse_devis`, `image_document`, `image_emise`. **Échéances écrites** dans `echeance_conservation`, une ligne par document émis (ADR-017, point 5) : durée = la plus longue de `conservation_mois` (figée à l'émission) et de P11 du jour ; point de départ = la plus tardive de l'émission, du dernier paiement et de l'émission du dernier document qui le cite (défaut réversible, **R19**), en date calendaire du fuseau P14 ; une durée « non renseignée » n'écrit pas d'échéance. **Un compte sans document émis** : sa ligne `compte` est effacée dans la même transaction. L'adresse gardée ne sert qu'à deux usages, prévenir d'une violation (8.1) et remettre les documents conservés (8.2) : défaut réversible, **R17**.
- **Critères Gherkin** *(v0.5 : confirmation par le mot de passe, effacement table par table, échéances ; voir « En v0.5 »)* : `Étant donné` que je suis connecté `Quand` je demande la fermeture `Alors` le service me dit ce qui sera effacé, ce qui sera gardé et pour combien de temps (durée du profil), et me propose ma copie (1.5). · `Étant donné` ma confirmation **par la ressaisie de mon mot de passe actuel** `Quand` la fermeture est faite `Alors` mes sessions sont fermées, je ne peux plus me connecter, mes liens ne valent plus, mes messages en attente ne partent pas, et ce qui n'est pas un document émis ou l'une de ses lignes rattachées est effacé, dans une seule transaction. · `Étant donné` un mot de passe faux `Quand` je confirme `Alors` rien ne change. · *(v0.6, ADR-017 et ADR-019 amendées ; cas venu de 5.7)* `Étant donné` un compte qui a des clients archivés, des prestations, et des liens d'acceptation et de consultation `Quand` il est fermé `Alors` ses fiches archivées, ses prestations et ses lignes de `lien_document` des deux usages sont effacées dans la même transaction, et un lien de consultation ouvert ensuite reçoit la même réponse qu'un lien inconnu. · `Étant donné` un compte fermé `Quand` on cherche ses documents émis `Alors` ils existent, inchangés, avec leurs paiements, traces et images figées, et chacun a son échéance écrite (leur effacement est 1.7). · `Étant donné` un document dont la durée P11 est « non renseignée » `Quand` le compte est fermé `Alors` aucune échéance n'est écrite pour lui (il ne s'effacera jamais, G7). · `Étant donné` un compte sans document émis `Quand` il est fermé `Alors` sa ligne est effacée aussi. · `Étant donné` un compte fermé `Quand` quelqu'un s'inscrit avec la même adresse `Alors` un compte neuf, vide, est créé, la réponse de l'inscription est identique à toute autre (ADR-005), et les documents conservés ne lui sont pas rendus.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fermeture d'un compte fourni : copie proposée, mot de passe ressaisi, sessions fermées, brouillons et fiches (archivées comprises) effacés, prestations et liens effacés, documents émis gardés, une échéance par document.
  - `@negative` — fermeture non confirmée ; mot de passe faux (rien ne change) ; sans session ; connexion après fermeture (même réponse qu'une adresse inconnue, sans filtre à écrire : la colonne `adresse` ne la contient plus) ; « mot de passe oublié » pour l'adresse d'un compte fermé (même réponse qu'une adresse inconnue).
  - `@edge` — compte sans document émis (ligne effacée) ; même adresse réinscrite (compte neuf, vide ; proposition du PM) ; document payé après son émission et facture citée par un avoir (point de départ = la date la plus tardive) ; P11 révisée depuis l'émission (la durée la plus longue est retenue) ; durée « non renseignée » (aucune échéance) ; échec au milieu de la transaction (rien n'a changé) ; deux appareils connectés au moment de la fermeture (les deux sessions tombent).
  - `@security` — documents conservés lisibles par aucun autre compte ; aucun chemin d'effacement avant l'échéance ; aucun document conservé modifiable ; aucune échéance écrite pour un compte actif (refus en base, S0.19) ; l'adresse de contact n'est servie par aucune route ; l'accès de plateforme de la fermeture est ajouté à la liste énumérée par S0.9.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (compte « fermé », définitif ; échéance d'un document : durée la plus longue, point de départ le plus tardif, date du fuseau P14), A (`FermerCompte` : mot de passe ressaisi, une seule transaction), Ad (effacement table par table, *v0.6* : `prestation` et `lien_document` compris, *v0.6.1* : `brouillon_facture` et `ligne_brouillon_facture` nommées ; adresse vers `adresse_de_contact` ; ligne effacée sans document émis), Ad (échéances écrites dans `echeance_conservation`, accès de plateforme énuméré), C, F1, F2 (« fermer mon compte » : ce qui sera effacé, gardé, combien de temps ; ressaisie du mot de passe), P, +1 (premier effacement d'un compte entier, en une transaction qui mêle propriétaire et plateforme) → 9
- **Taille** : L (1 j)
- **Dépend de** : 1.5 ; *(v0.6)* 5.7, pour le seul cas du lien de consultation d'un compte fermé (si l'épopée 6 recule, ce cas passe à 5.7, et 1.6 n'attend pas).
- **Ce qui reste ouvert** *(v0.4, revu en v0.5)* : R17 (garder l'adresse pendant la durée de conservation **P11** du profil, pour ces deux usages, est-il proportionné ? *v0.6.2* : ADR-016 ; ADR-017, point 3, amendé en v0.8.1) et R19 (le point de départ de P11 se lit-il ainsi ?), au juriste et au comptable : défauts appliqués, d'où les marques ; qui peut demander les documents d'un compte fermé : R18 (8.2) ; le lieu de conservation est la pièce C2 (R3).

#### Story 1.7 — Les documents d'un compte fermé s'effacent à leur échéance, et pas avant · `[CONTRE LE PROFIL : P11 ; G1, G5, G7]` · FR-009 (part « conservation puis effacement »), NF-11 (seul chemin de suppression) · `[RÉEL : ATTEND R19]` · `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]` *(v0.4 : découpée de 1.6 ; v0.5 : tâche de l'ADR-017, point 6)*
- **Epic** : 1 — Comptes et accès · Should
- **Place** : Lot 7 ; Sprint 12
- **En tant que** professionnel **je veux** que mes documents émis restent conservés après la fermeture de mon compte, jusqu'à l'échéance que la loi de mon pays fixe, puis soient effacés **afin d'**être en règle sans y penser.
- **Ce qui est décidé** *(v0.5, ADR-017, points 4 à 6 ; remplace « choix de l'Architecte »)* : une tâche du serveur, **`EffacerAEcheance`**, qui passe au démarrage puis chaque jour, supporte un arrêt (rien en mémoire, tout relu en base, une transaction par compte ; relancée, elle ne refait rien) et emprunte **le seul chemin de suppression** que les déclencheurs de S0.19 laissent ouvert (compte fermé, lendemain de la plus tardive des échéances, document plus cité). **Ordre, dans la transaction d'un compte** : lignes rattachées (`paiement`, `certification`, `trace_remise`, `reponse_devis`, `image_document`), documents qui citent, documents cités, leurs lignes d'`echeance_conservation`, puis les `image_emise` qui ne sont plus citées ; quand le dernier document du compte est effacé, la ligne `compte` et son adresse de contact le sont aussi. **Avant d'effacer**, elle relit P11 à la date du jour : durée **allongée** → elle écrit une échéance plus tardive et n'efface pas ; **raccourcie** → elle garde l'échéance écrite (appliquer un raccourcissement est une décision humaine). Chaque document effacé laisse une ligne dans **`journal_effacement`** : table **globale**, en ajout seul, **jamais effacée**, déclarée dans la liste de S0.9 avec sa raison ; identifiant du compte et du document, type, échéance, effacé le ; aucun contenu, aucune donnée personnelle. **Éteinte par défaut** : réglage d'environnement absent = éteinte ; éteinte, elle n'efface rien, et les échéances s'écrivent quand même à chaque fermeture (1.6). Les gates l'allument sur leurs bases d'essai.
- **Point irréversible** *(v0.5, correction S6)* : **allumer la tâche sur une instance qui porte de vraies données** efface pour de bon des documents à valeur fiscale. C'est un arbitrage humain (`foyer/pilote/arbitrage.md`), comme une migration de schéma en production ; ni un agent ni le pilote ne l'allument seuls. Appliquer un raccourcissement de P11 à des documents déjà conservés en est un autre.
- **Critères Gherkin** *(v0.5 : précisés d'après l'ADR-017 ; sens inchangé)* : `Étant donné` un compte fermé `Quand` on cherche ses documents émis (instantanés, paiements, avoirs) `Alors` ils existent, inchangés, jusqu'à l'échéance du profil, puis sont effacés par le service (la tâche allumée), le lendemain de l'échéance au plus tôt. · `Étant donné` la tâche éteinte (réglage absent) `Quand` une échéance passe `Alors` rien n'est effacé. · `Étant donné` la tâche allumée `Quand` elle efface un document `Alors` elle suit l'ordre ci-dessus, dans une transaction par compte, et écrit une ligne de `journal_effacement` par document ; après le dernier document, la ligne `compte` est effacée. · `Étant donné` P11 allongée depuis la fermeture `Quand` la tâche passe `Alors` une échéance plus tardive est écrite et rien n'est effacé ; `Étant donné` P11 raccourcie `Alors` l'échéance écrite est gardée. · `Étant donné` un profil dont la durée est « non renseignée » `Alors` rien n'est effacé. · `Étant donné` un document conservé `Quand` on tente de l'effacer avant l'échéance, ou par un autre chemin que la tâche `Alors` la base le refuse.
- **Classes de tests (4×N — obligatoire)** *(preuve dans le gate `integration`, **dans les deux modes d'isolation**, par des **données antidatées** : date d'émission et échéance dans le passé ; jamais une horloge injectée dans un déclencheur)* :
  - `@happy` — échéance passée (données antidatées), tâche allumée, effacement dans l'ordre ; journal écrit ; ligne `compte` effacée avec le dernier document.
  - `@negative` — suppression le jour même de l'échéance : refusée ; avant l'échéance : refusée ; document encore cité (par un avoir, un paiement) : refusée ; échéance qui recule ou qui précède la durée figée : insertion refusée ; durée vide : aucune échéance, aucun effacement ; tâche éteinte : rien d'effacé.
  - `@edge` — échéance le lendemain de la fermeture ; programme arrêté au milieu d'un compte (la transaction n'a rien fait ; à la reprise, l'effacement se fait une seule fois) ; P11 allongée puis raccourcie ; facture, avoir et paiements d'un même compte (ordre : rattachées, citants, cités) ; `image_emise` citée par deux documents dont un seul est échu (elle reste) ; même adresse réinscrite (le compte neuf n'est pas touché).
  - `@security` — l'effacement est un accès hors propriétaire, ajouté à la liste énumérée par S0.9 ; `journal_effacement` déclarée table globale (PRO1), sans contenu ni donnée personnelle, et jamais effacée ; documents conservés lisibles par aucun autre compte et non modifiables ; en mode par rôle, seul le rôle de la tâche a le droit de supprimer ; aucun réglage de session ne lève le refus ; aucune donnée personnelle au journal du programme.
- **Couches, dans l'ordre** : A, Ad, H.
- **Étapes (tours)** : A (`EffacerAEcheance` : relire P11, échéance allongée ou gardée, ordre d'effacement), Ad (tâche du serveur : éteinte par défaut, supporte un arrêt, une transaction par compte ; droit de suppression du rôle de la tâche en mode par rôle), Ad (`journal_effacement`, table globale en ajout seul ; ligne `compte` effacée avec le dernier document), H (accès hors propriétaire énuméré, PRO1 ; preuve dans les deux modes par données antidatées), +1 (première suppression sur une table en ajout seul) → 5
- **Taille** : M (0,75 j)
- **Dépend de** : 1.6.
- **À noter** *(v0.5)* : la note « choix de l'Architecte » est retirée : l'ADR-017 décide le chemin, que S0.19 a posé dans sa forme finale ; 1.7 n'écrit aucun déclencheur. L'échéance d'un document (règle et écriture) est passée à 1.6, qui l'écrit à la fermeture. Les sauvegardes gardent un document effacé jusqu'à leur rotation (NF-07, avec la cible).

## Lot 8 — Prêt pour de vraies données (exploitation)

**Ce que l'exploitant a à la fin** : de quoi prévenir, dans le délai E1 que la part d'exploitation du profil de chaque compte fixe, les professionnels touchés par une violation de données, et extraire avec trace les documents d'un compte fermé. Stories ITIL : à activer **avant la première instance avec de vraies données** ; elles ne servent pas une démonstration sur données fictives.

### Sprint 13 — Part d'exploitation du profil, violation de données, documents d'un compte fermé

**Ce que le PO voit à la fin** : le rapport de l'exercice « violation » (comptes touchés, avertissements déposés, temps mesuré, comparé au délai E1 qui gouverne) ; une extraction tracée des documents d'un compte fermé, écrite pour l'exploitant et relue par le programme d'essai de 1.5.

*3 stories, 1,75 jours, 13 tours. Ordre : S0.21 → 8.1 → 8.2.*

#### Story S0.21 — La part d'exploitation du profil, hors du cœur : le délai d'avertissement d'une violation · `[CONTRE LE PROFIL : E1 ; G7]` · socle (NF-12, NF-16) *(v0.5 : nouvelle ; part d'exploitation de l'ADR-016, amendement 2, sortie de S0.15 pour ne pas faire passer S0.15 en L, et fabriquée juste avant 8.1, son premier usage)*
- **Epic** : 0 — Socle · Must avant de vraies données
- **Place** : Lot 8 ; Sprint 13
- **En tant que** PO **je veux** que les règles d'exploitation propres à un pays (aujourd'hui le délai dans lequel le service prévient un professionnel d'une violation) viennent d'un fichier du profil, sourcé et daté, **hors du cœur homologable** **afin qu'**aucun délai ne soit écrit dans le code et que le réviser n'impose jamais une nouvelle homologation.
- **Provenance** : neuf (ADR-016, points 3, 5, 10 et 11, amendement 2 ; architecture v0.6, Couche 7).
- **Contenu** : fichier `profils/<code du pays>.exploitation.toml`, embarqué dans le programme, **hors du cœur**, avec **sa propre empreinte** ; même forme de valeur que le profil (point 5 : `origine`, `source`, `confiance`, `nature_source`, `reserve`, dates) et même validation ; port de lecture et adaptateur **hors du cœur** ; un seul paramètre, **E1** ; valeurs écrites d'après l'ADR-016, point 10 (Niger) et point 11 (fixture France : « non renseigné (non instruit) »), par la correspondance du point 5. Le lexique de FIS1 (S0.18) se tire aussi de ce fichier.
- **Critères Gherkin** : `Étant donné` un fichier d'exploitation dont une valeur n'a pas d'`origine`, ou une valeur `source` sans `source`, `confiance`, `nature_source` ou date `Quand` le service démarre ou que `verify` tourne `Alors` le démarrage est refusé et nommé, et `verify` échoue. · `Étant donné` une révision du fichier d'exploitation `Quand` les empreintes sont recalculées `Alors` celle de la part d'exploitation change et **celle du cœur ne change pas** (HOM1, S0.17). · `Étant donné` E1 « non renseigné » (fixture France) `Quand` il est lu `Alors` il se lit comme tel, jamais comme zéro ni comme un délai par défaut. · `Étant donné` le code, les migrations et le contrat `Quand` FIS1 tourne `Alors` aucun délai d'avertissement n'y est écrit (le terme et la valeur de E1 entrent dans le lexique).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — chargement des fichiers d'exploitation du Niger et de la fixture France ; E1 relu avec sa source, sa confiance, sa réserve et ses dates (`texte_du`, `constatee_au`).
  - `@negative` — fichier mal formé ; valeur sans confiance ; paramètre inconnu ; fichier d'exploitation d'une fixture dans le catalogue livré : refus nommés.
  - `@edge` — E1 « non renseigné » (fixture France) ; profil sans fichier d'exploitation (refus de démarrer, nommé : le fichier est obligatoire, même vide de valeurs renseignées) ; révision de la seule part d'exploitation (empreinte du cœur inchangée).
  - `@security` — la part d'exploitation n'entre pas dans l'empreinte du cœur et le cœur ne la lit pas (contrôle de dépendances de S0.4) ; délai écrit à l'essai dans le code de 8.1 : FIS1 échoue ; aucun flottant.
- **Couches, dans l'ordre** : A, Ad, H.
- **Étapes (tours)** : A (port de lecture de la part d'exploitation, hors du cœur), Ad (adaptateur : fichiers embarqués, validation au démarrage, empreinte propre), Ad (fichiers du Niger et de la fixture France, E1 d'après la correspondance du point 5), H (`verify` : validation, empreinte du cœur inchangée, lexique FIS1 étendu au fichier) → 4
- **Taille** : S (0,5 j)
- **Dépend de** : S0.15, S0.17, S0.18.

#### Story 8.1 — Dire quels comptes une violation touche, et prévenir chacun · `[CONTRE LE PROFIL : E1]` · `[T3 : en ligne seulement]` · `[RÉEL : ATTEND R11]` · `[RÉEL : ATTEND T7]` · `[RÉEL : ATTEND R17]` · NF-16 (mesures a et b) *(v0.4 : nouvelle ; v0.5 : délai lu dans E1, compte fermé à son adresse de contact, forme du périmètre)*
- **Epic** : 8 — Exploitation (ITIL, activée en pré-production) · Must avant de vraies données
- **Place** : Lot 8 ; Sprint 13
- **En tant qu'**exploitant du service **je veux**, à partir de ce qu'une violation a touché, obtenir la liste des comptes concernés et déposer à chacun un avertissement **afin de** prévenir chaque professionnel dans le délai que le droit de son pays impose au sous-traitant (E1, part d'exploitation du profil de son compte).
- **Ce qui se fabrique ici, et ce qui n'est pas une story** : se fabriquent la commande d'exploitation, la liste des comptes, le dépôt des avertissements dans la file des courriels et l'exercice chronométré. **Ne sont pas ici** : la procédure et le registre des violations (NF-16, mesure c : plan de gestion des vulnérabilités, § 5, responsable T7) ; qui notifie l'autorité et le rôle du service (R11, pièce C3) ; le texte définitif de l'avertissement (à valider avec R11). **Aucun délai n'est écrit dans le code** : la commande lit E1 (*v0.5* ; la v0.4 citait un nombre d'heures, qui est la valeur E1 du Niger).
- **Forme du périmètre touché** *(v0.5, correction S8)* : un fichier d'entrée, lu par la commande, qui liste des éléments ; chaque élément nomme **une table** et **soit** des identifiants de lignes, **soit** une période d'écriture (début et fin, horodatages ISO 8601), **soit** « toute la table ». Une table métier se traduit en comptes par sa colonne du propriétaire ; une table globale (`compte`, `session`, `jeton_lien`) par ses propres lignes ; `journal_effacement` ne contient aucune donnée personnelle et ne touche aucun compte. Une table inconnue ou une forme mal écrite : refus nommé, rien de déposé.
- **Critères Gherkin** *(v0.5 : délai E1 au lieu d'un nombre d'heures, sens inchangé ; compte fermé à son adresse de contact, ADR-017)* : `Étant donné` un périmètre touché, dans la forme ci-dessus `Quand` l'exploitant lance la commande `Alors` elle rend la liste des comptes touchés, sans autre donnée personnelle que l'adresse de chacun (pour un compte fermé, son `adresse_de_contact`), et **le délai qui gouverne** : le plus court des délais E1 des profils des comptes touchés. · `Étant donné` un compte touché dont le profil a E1 « non renseigné » `Quand` la liste est rendue `Alors` le rapport le dit et nomme ces comptes ; aucun délai n'est inventé pour eux. · `Étant donné` cette liste `Quand` l'exploitant confirme `Alors` un avertissement, au texte fixé par gabarit, est déposé dans la file des courriels pour chaque compte, une seule fois ; un compte fermé est prévenu à son adresse de contact ; si la même adresse a été réinscrite, chacun des deux comptes touchés reçoit le sien. · `Étant donné` l'exercice rejoué sur une base d'essai `Quand` il se termine `Alors` le temps du signalement au dernier avertissement déposé est mesuré et écrit au rapport, comparé au délai E1 qui gouverne. · La commande n'a **aucune route HTTP** : c'est une commande du programme, comme `migrate`.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — exercice : périmètre de trois comptes du profil du Niger, liste juste, délai E1 rapporté, trois avertissements déposés.
  - `@negative` — périmètre vide ; table inconnue ; élément sans identifiants, sans période et sans « toute la table » : refus nommés.
  - `@edge` — commande relancée (aucun second avertissement) ; compte fermé dans le périmètre (prévenu à son adresse de contact) ; même adresse réinscrite (deux comptes, deux avertissements, jamais fusionnés) ; comptes de deux profils (le plus court E1 gouverne) ; compte sur la fixture France (E1 « non renseigné », nommé au rapport) ; périmètre sur une table globale.
  - `@security` — la commande est un accès hors propriétaire, ajouté à la liste énumérée par S0.9 ; elle n'est pas joignable par le réseau ; le rapport ne contient que des identifiants de comptes et le délai ; aucun délai écrit dans le code (FIS1, S0.21) ; aucun courriel réel dans un gate.
- **Couches, dans l'ordre** : A, Ad, H.
- **Étapes (tours)** : A (comptes touchés par un périmètre ; délai qui gouverne, lu dans E1), Ad (requêtes hors propriétaire, énumérées ; adresse de contact d'un compte fermé), Ad (commande d'exploitation : fichier du périmètre, dépôt des avertissements), H (exercice chronométré dans le harnais, comparé à E1), +1 → 5
- **Taille** : M (0,75 j)
- **Dépend de** : S0.9, S0.10, S0.21, 1.6. 1.6 pour le compte fermé et son adresse de contact (correction S8).

#### Story 8.2 — Extraire les documents conservés d'un compte fermé, avec trace · FR-009 (« qui lit, et comment » : la capacité, pas la décision) · `[RÉEL : ATTEND R18]` · `[RÉEL : ATTEND R17]` *(v0.4 : nouvelle ; v0.5 : format de l'ADR-018, remise de l'ADR-017, point 7)*
- **Epic** : 8 — Exploitation (ITIL, activée en pré-production) · Should
- **Place** : Lot 8 ; Sprint 13
- **En tant qu'**exploitant du service **je veux** extraire, sur une demande recevable, les documents émis conservés d'un compte fermé, au format de la copie de 1.5, et garder la trace de chaque extraction **afin de** répondre à une demande sans rouvrir le compte ni toucher aux documents.
- **Ce qui est décidé, et ce qui reste à un humain** *(v0.5, ADR-017, point 7 ; ADR-018, point 6)* : la commande **écrit l'archive dans un fichier remis à l'exploitant**, sur la machine où il la lance, et **affiche l'`adresse_de_contact`** du compte ; **elle n'envoie aucun courriel** (une archive de documents conservés peut dépasser la borne de taille d'un message, et l'exploitant la relit d'abord avec le programme d'essai de 1.5). **Défaut réversible (R18)** : le titulaire seul peut demander ; l'exploitant ne remet l'archive **qu'à l'adresse de contact** du compte, par le moyen que la procédure d'exploitation retient, hors du service ; une demande usurpée ne fait donc rien recevoir à l'usurpateur. **Toute autre demande** (administration fiscale, autorité judiciaire, ayant droit, liquidateur) : pas de défaut, décision écrite de l'éditeur au cas par cas, motif tracé. Le **lieu** de conservation reste la pièce C2 (R3).
- **Critères Gherkin** *(v0.5 : « même forme que 1.5 » réécrit, demande de l'Architecte ; règle de remise ajoutée)* : `Étant donné` un compte fermé dont des documents sont conservés `Quand` l'exploitant lance l'extraction `Alors` la commande écrit, dans un fichier sur la machine de l'exploitant, une archive **au format de l'ADR-018, `perimetre` `"documents-conserves"`** : `documents_emis` (instantanés, paiements, traces, avoirs), fichiers présentables, section `echeances` (l'échéance écrite de chaque document), `compte_ferme_le` ; les sections `entreprise`, `identifiants_legaux`, `clients`, `brouillons` et, *v0.6* (ADR-018 amendée), `prestations` sont absentes ; le manifeste est écrit en dernier. · `Étant donné` une extraction `Quand` elle se fait `Alors` la commande affiche l'adresse de contact du compte, **n'envoie aucun courriel** et ne dépose rien dans la file. · `Étant donné` une extraction `Quand` elle se fait `Alors` elle est tracée dans **`trace_extraction`**, en ajout seul, **jamais effacée** (moment, compte, motif saisi par l'exploitant, « demande du titulaire » et sa date par défaut, **empreinte** de l'adresse de remise), sans donnée personnelle en clair. · `Étant donné` un compte actif `Quand` on tente l'extraction `Alors` elle est refusée (le professionnel a 1.5). · La commande n'a aucune route HTTP.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — extraction d'un compte fermé fourni, relue par le programme d'essai de 1.5 (manifeste vérifié, `donnees.json` validé contre le schéma, `perimetre` `"documents-conserves"`) ; adresse de contact affichée.
  - `@negative` — compte actif ; compte inconnu ; motif vide ; fichier de sortie qui existe déjà (refus, rien n'est écrasé).
  - `@edge` — documents arrivés à échéance (effacés par 1.7 : absents, et c'est dit) ; deux extractions (deux traces) ; même adresse réinscrite (l'extraction ne lit que le compte fermé désigné) ; document conservé sans fichier présentable (`fichier` à `null`, motif).
  - `@security` — accès hors propriétaire ajouté à la liste énumérée par S0.9 ; non joignable par le réseau ; aucun courriel, rien dans la file des courriels ; la trace ne s'efface pas (pas même par 1.7) et ne garde que l'empreinte de l'adresse ; aucun document modifié ; aucune section absente ne réapparaît vide.
- **Couches, dans l'ordre** : A, Ad, H.
- **Étapes (tours)** : A (extraire : programme de 1.5, `perimetre` `"documents-conserves"`, section `echeances`), Ad (commande : archive écrite pour l'exploitant, adresse de contact affichée, aucun courriel), Ad (`trace_extraction`, en ajout seul, jamais effacée), H (accès énuméré, exercice relu par le programme d'essai de 1.5) → 4
- **Taille** : S (0,5 j)
- **Dépend de** : 1.6, 1.5, 1.7. 1.7 pour le cas des documents arrivés à échéance.

## Lot 9 — Je demande un acompte

`[RÉEL : ATTEND R8]` `[RÉEL : ATTEND R10]` · **Ce que le professionnel a à la fin** : il demande un acompte avant d'avoir fini. Seule au dernier lot, pour pouvoir être retirée sans rien défaire.

### Sprint 14 — Facture d'acompte

**Ce que le PO voit à la fin** : une facture d'acompte émise depuis un devis accepté et payée ; puis la facture finale, qui prévient que les acomptes ne sont pas déduits.

*1 story, 1 jour, 8 tours. Ordre : 6.9.*

#### Story 6.9 — Émettre une facture d'acompte · `[CONTRE LE PROFIL : P7, P8, P12 ; G1, G2, G3, G4, G7, G8]` · FR-057, FR-040 et FR-072 (part « facture d'acompte rendue », v0.5), FR-045 et FR-063 (part « facture d'acompte », v0.6) · `[RÉEL : ATTEND R10]` · `[RÉEL : ATTEND R8]`
- **Epic** : 6 — Facturation et encaissements · Should
- **Place** : Lot 9 ; Sprint 14
- **En tant que** professionnel **je veux** demander une part du prix avant d'avoir livré ou fini **afin de** financer le travail en cours.
- **Critères Gherkin** : `Étant donné` un profil qui offre la facture d'acompte `Quand` je prépare une facture `Alors` je peux choisir ce type, depuis un devis accepté (trace gardée) ou sans devis ; sinon le type n'est proposé nulle part. · Elle se prépare et s'émet comme une facture (6.2, 6.3) : avertissement de non-certification, référence de la suite de ce type, instantané, interdictions contrôlées. · Ses mentions propres non renseignées ne s'impriment pas. · `Étant donné` un devis avec des factures d'acompte `Quand` je prépare ou émets sa facture finale `Alors` les liens sont gardés ; **tant que le profil ne dit pas comment la facture finale reprend les acomptes, rien n'est déduit par calcul** et je suis prévenu. · Correction ou annulation : par un avoir. · *(v0.5, correction S2 ; FR-040, FR-072)* `Étant donné` une facture d'acompte émise `Quand` je demande sa version à remettre `Alors` elle est rendue depuis l'instantané seul, par le rendu du cœur (6.11), avec **ses mentions propres** (P7 pour la facture d'acompte), dans l'ordre du profil ; sur un profil « requis, non raccordé », elle porte **la mention visible de non-certification et l'intitulé du profil**, impossibles à retirer, et rien qui imite un élément de certification.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — facture d'acompte émise depuis un devis accepté, sur le profil du Niger ; paiement enregistré dessus ; avertissement vu avant l'émission (6.10) ; rendue présentable (golden, rendu de 6.11) ; listée au suivi (7.2) *(cas venus de 5.1, 6.6, 6.10, 6.11 et 7.2)*.
  - `@negative` — type demandé sur la fixture France (non offert) ; sur un devis non accepté ; brouillon incomplet.
  - `@edge` — plusieurs acomptes sur un devis ; facture finale après des acomptes (aucune déduction, avertissement) ; avoir sur une facture d'acompte ; annulation par avoir total *(cas venus de 6.4 et 6.5)* ; *(v0.6, cas venus de 5.7 et 7.5)* lien de consultation d'une facture d'acompte (ouvert, fichier téléchargé, mention de non-certification) ; export d'une période qui contient une facture d'acompte (sa ligne, type `facture-acompte`, et son fichier).
  - `@security` — facture d'acompte d'un autre inaccessible ; aucune déduction reprise de l'écran ; aucune mention propre à un pays dans le code ni dans le gabarit (FIS1) ; mention de non-certification impossible à retirer.
- **Couches, dans l'ordre** : D, A, Ad, C, F1, F2, P.
- **Étapes (tours)** : D (facture d'acompte : type offert par P7, liens au devis), A, Ad, Ad (gabarit de la facture d'acompte dans le cœur : mentions propres de P7, mention de non-certification et intitulé, *v0.5, correction S2*), C, F1, F2, P → 8
- **Taille** : L (1 j)
- **Dépend de** : 6.3, 6.5, 6.11, 6.7, 5.7, 7.5. 6.5 et 6.11 pour l'avoir et le rendu d'une facture d'acompte ; *(v0.6)* 5.7 et 7.5 pour deux cas de test, sans tour de plus (le code de 5.7 et de 7.5 prend le type sans changer).
- **Risque produit, marqué `[RÉEL : ATTEND R8]`** : tant que R8 est ouverte, la facture finale ne montre pas les acomptes déduits ; **pas à de vrais utilisateurs avant la réponse**. La fabrication n'attend pas : placée seule au dernier lot, elle se retire sans rien défaire.

## Stories transverses

- **Documentation vivante** : un film par flux du PRD § 9, produit par la story qui le clôt. FC-1 (1.1, 1.2, 2.1, 3.1, 4.1 ; étendu par 2.2), FC-2 (3.2, 3.3, 4.2, 7.1 ; *v0.6* : étendu par 3.5, 3.6, 4.13, 4.12, 3.7), FC-3 (S6, 4.3, S2, 4.10), FC-4 (1.4), FC-5 (1.3), FC-9 (S1), FC-6 (2.2, 2.4, 4.4 à 4.7, 4.11, 5.1, 6.1, 6.3, 6.11, 6.6, 6.7 ; ouvert par 7.4 ; *v0.6* : remise par le lien, 5.7), FC-7 (5.5, 5.6), FC-8 (4.7, puis 6.3), FC-10 (6.5, 6.4, 6.8), FC-11 (4.5, 4.6, S0.20, 6.3). *(v0.6)* 7.5 a son propre parcours ; le PRD § 9 n'a pas de flux pour les sept exigences nouvelles (au Product Manager d'en ajouter s'il le veut). Aucune story à part.
- **i18n** : interface en français (défaut Q8), textes dans un catalogue par domaine dès S0.7 ; la forme des montants vient du profil.
- **Émergence** : réserve de 20 % (voir l'estimation), consommée sur décision du superviseur.
- **Scaling** : non activé. Une seule petite équipe.
- **ITIL** : **activé en partie** (lot 8) : S0.21 (part d'exploitation du profil, E1), 8.1 (violation de données, NF-16) et 8.2 (documents d'un compte fermé). Le reste (surveillance, sauvegarde et restauration, procédures d'exploitation, incidents ; NF-06, NF-07) s'écrit avec la cible (T4, T6).
- **Avant de vraies données** (ce ne sont pas des stories) : validation des valeurs du profil par un comptable ; pièces C1 (R2), C2 (R3), C3 ; relecture externe de l'authentification et du cloisonnement (T11) ; état par défaut des connexions à la base (T12) ; chiffrement au repos (T5) ; responsable du plan de vulnérabilités (T7) ; licence du projet (O11) ; acceptation du risque « téléphone déverrouillé » (ADR-009) ; et les marques `[RÉEL : …]` de ce backlog ; *(v0.5)* l'arbitrage `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]` avant d'allumer l'effacement à l'échéance (1.7).
- **Révision d'un profil** : une réponse d'un comptable, ou une question R qui se ferme, se traduit par une révision du profil (aucune ligne de code hors du profil), relue comme du code, avec ses valeurs attendues ; une fois un profil raccordé, c'est aussi une nouvelle version du cœur (S0.17).

## Estimation chiffrée

**Ce qui est chiffré** : les jours de supervision et les tours, comme priors `[caler]`. **Ce qui ne l'est pas** : les tokens, le coût et la durée de calendrier (l'abaque `foyer/skills/abaque-cout-capacite.md` donne la formule sans constante, et rien n'est encore mesuré).

| Sprint | Stories | S | M | L | Jours de supervision | Tours |
|---|---|---|---|---|---|---|
| Sprint 0 — Le socle, profils compris | 18 | 9 | 9 | 0 | 11,25 | 83 |
| Sprint 1 — Mon compte et mon entreprise | 4 | 1 | 1 | 2 | 3,25 | 26 |
| Sprint 2 — Mes clients, et eux seuls | 4 | 0 | 3 | 1 | 3,25 | 26 |
| *Lot 1, sous-total* | *26* | *10* | *13* | *3* | *17,75* | *135* |
| Sprint 3 — Mes brouillons de devis, mes clients retrouvés, mon pays et mon régime | 7 | 1 | 3 | 3 | 5,75 | 48 |
| Sprint 4 — Prix, taxe, totaux, prélèvements | 6 | 0 | 5 | 1 | 4,75 | 42 |
| *Lot 2, sous-total* | *13* | *1* | *8* | *4* | *10,5* | *90* |
| Sprint 5 — Sans réseau, et mes prestations habituelles | 5 | 2 | 1 | 2 | 3,75 | 29 |
| *Lot 3, sous-total* | *5* | *2* | *1* | *2* | *3,75* | *29* |
| Sprint 6 — Envoyer un devis et suivre sa réponse | 6 | 1 | 3 | 2 | 4,75 | 41 |
| Sprint 7 — Le lien du client, l'accueil et le suivi des devis ; refaire un devis, retirer un client | 6 | 0 | 5 | 1 | 4,75 | 41 |
| Sprint 8 — Le document présentable et ses voies de remise | 5 | 2 | 0 | 3 | 4 | 30 |
| *Lot 4, sous-total* | *17* | *3* | *8* | *6* | *13,5* | *112* |
| Sprint 9 — Préparer et émettre une facture | 5 | 1 | 2 | 2 | 4 | 34 |
| Sprint 10 — Rendre la facture, encaisser, voir ce qui reste dû | 5 | 0 | 5 | 0 | 3,75 | 31 |
| *Lot 5, sous-total* | *10* | *1* | *7* | *2* | *7,75* | *65* |
| Sprint 11 — Avoirs, registre, lien d'une facture | 5 | 1 | 2 | 2 | 4 | 35 |
| *Lot 6, sous-total* | *5* | *1* | *2* | *2* | *4* | *35* |
| Sprint 12 — Copie, export pour le comptable, fermeture, effacement à l'échéance | 4 | 0 | 2 | 2 | 3,5 | 30 |
| *Lot 7, sous-total* | *4* | *0* | *2* | *2* | *3,5* | *30* |
| Sprint 13 — Part d'exploitation du profil, violation de données, documents d'un compte fermé | 3 | 2 | 1 | 0 | 1,75 | 13 |
| *Lot 8, sous-total* | *3* | *2* | *1* | *0* | *1,75* | *13* |
| Sprint 14 — Facture d'acompte | 1 | 0 | 0 | 1 | 1 | 8 |
| *Lot 9, sous-total* | *1* | *0* | *0* | *1* | *1* | *8* |
| **Total, sans réserve** | **84** | 20 | 42 | 22 | **63,5** | **517** |
| Réserve d'émergence, 20 % | | | | | 12,7 | 103 |
| **Total, avec réserve** | | | | | **76,2** | **620** |

**Tours par couche** (une ligne par couche, comme le demande le gabarit ; les jours ne se répartissent pas par couche, une story traverse toutes les siennes avant d'être relue) :

| Couche ou pièce | Tours | Stories concernées |
|---|---|---|
| D — Domaine | 48 | 42 |
| A — Application | 59 | 57 |
| Ad — Adaptateurs (persistance, HTTP, autres) | 93 | 65 |
| C — Contrat | 52 | 51 |
| F1 — Front D1 (client généré) | 53 | 53 |
| F2 — Front D2 (pages, îlots) | 75 | 59 |
| P — Parcours de référence (e2e, visuel, doc vivante) | 58 | 58 |
| H — Harnais, gates, intégration continue | 41 | 22 |
| +1 — Première pose d'un mécanisme | 38 | 38 |
| **Total** | **517** | **84** |

**Lecture** :

- **Jours de supervision** : 63,5 jours sans réserve, 76,2 avec (v0.5 : 57,5 et 69 ; v0.4 : 54,5 et 65,4). C'est le temps du superviseur qui relit et valide, pas une durée de calendrier.
- **Ce que le passage de la v0.3 à la v0.4 ajoute** : la v0.3 chiffrait le lot A seul (30 stories, 21,25 jours, 166 tours) et rien du lot B. Les 25 stories du lot B et les 7 nouvelles, une fois découpées, en ajoutent 45 ; le socle grossit des profils, du cœur versionné, de FIS1 et de l'émission (S0.15 à S0.20 : 6 stories, 27 tours).
- **Ce que le passage de la v0.4 à la v0.5 ajoute** : 2 stories, 3 jours, 24 tours. Deux stories nouvelles, issues de découpes (6.14 : 3 tours ; S0.21 : 4 tours) ; les décisions de l'Architecte font grossir S0.15 (+1 : fuseau P14), S0.19 (+3 : `Horloge`, `echeance_conservation`, G2 étendu), 1.6 (+2 : effacement table par table, échéances), 5.4 (+2 : pièce jointe), S4 (+1 : logo figé), 1.7 (+1 : tâche et journal), 8.2 (+1 : `trace_extraction`) ; les corrections du Validateur, 4.7 (+1, S1), 6.5 et 6.9 (+1 chacune, S2), 6.4 (+3, S4). 6.10 garde 9 tours : elle perd le contrôle lexical (H), passé à 6.14, et compte son `+1` (S3). **Aucun poste L au Sprint 0** ; six stories passent en L ailleurs (S0.19, 4.7, S4, 5.4, 1.6, 6.9 ; 6.5 l'était déjà), toutes à 9 tours au plus ; 6.4 passe de S à M, 1.7 de S à M.
- **Ce que le passage de la v0.5 à la v0.6 ajoute** : 7 stories, 6 jours, 51 tours, toutes issues des sept exigences nouvelles (une S, deux M, quatre L) ; aucune story existante ne change de taille ni de tours (S0.19, 5.5, 6.2, 1.5, 1.6 et 6.9 reçoivent un critère ou un cas sans étape de plus). Le Sprint 0 ne change pas. Le Sprint 3 monte à 5,75 jours (le plus lourd après le Sprint 0) ; s'il faut l'alléger, 3.6 glisse au Sprint 4.
- **Sprint 0** : 11,25 jours, 83 tours (82 en v0.4), 18 stories (9 S, 9 M). Plus lourd que celui de la v0.3 (9,75 jours avec 1.1), parce que le mandat y a ajouté les profils et le cœur ; plus léger d'un poste L, 1.1 étant passé au Sprint 1.
- **Première tranche** (succès du PRD § 13, FC-1 à FC-5 et FC-9, FIS1 et NF-15) : lots 1 à 3, soit 44 stories, 32 jours, 254 tours (v0.5 : 41, 29,5, 235 ; la v0.6 y ajoute 3.5, 3.6 et 4.13, le cœur du défaut N6).
- **Service « en amont de la facture »** (lots 1 à 4, ce que garde toute réponse à R10) : 61 stories, 45,5 jours, 366 tours.
- **Durée de calendrier, tokens, coût** : non calculables. Formule de l'abaque : `stories × tours par story × coût d'un tour + (stories × jours par story ÷ ratio de supervision) × coût d'un pair-jour`. Sont connus : 84 stories, 517 tours, 63,5 jours. Manquent : le coût d'un tour, le coût d'un pair-jour, le ratio de supervision, l'enveloppe du brief (Q13).

## Écarts avec le gabarit et le persona

- **Sprints par tranche visible, pas par couche.** L'ordre des couches est tenu **à l'intérieur de chaque story** (`foyer/pilote/parcours.md`, archétype full-stack) ; chaque sprint livre des parcours que le PO peut voir.
- **Sprint 0 en 18 stories et non une seule story habilitante.** Une seule dépasserait de loin la taille L. Le contrat d'échanges (S0.6) reste une sous-story non optionnelle.
- **« Quatre environnements » du bootstrap de délivrabilité : non tenus.** La cible (T4), les environnements et la recette (T6) sont ouverts. Le Sprint 0 livre la répétition locale du déploiement (gate `deploiement`) et l'intégration continue.
- **Stories du socle hors du Sprint 0.** S0.19 et S0.20 (émission) sont fabriquées au Sprint 6, juste avant leur premier usage (4.7), comme l'architecture le permet (« peut vivre dans la story 4.7 plutôt qu'au socle »). *(v0.5)* S0.21 (part d'exploitation du profil) est fabriquée au Sprint 13, juste avant 8.1, son seul usage : la garder dans S0.15 aurait fait passer celle-ci en L au Sprint 0.
- **Sprint 0 à 11,25 jours, sans plafond écrit** : un point de démonstration au PO est posé après S0.13 (correction S7).
- **Stories ITIL activées en partie** (lot 8) ; scaling non activé.
- *(v0.6)* **Deux stories d'une épopée placées dans le lot d'une autre** : 5.7 (remise) au lot 6 et 7.5 (suivi d'activité) au lot 7, parce qu'elles portent sur des factures et suivent l'épopée 6 ; 4.13 (devis) au lot 3, sprint le plus léger après ses dépendances.
- **Definition of Done** écrite une fois en tête.

## Conflits réglés, et ce qui reste

**Réglés en v0.4**

1. **2.1 et FR-010, FR-011 (champ « pays »)** : 2.1 ne porte plus de champ « pays ». FR-010 n'en nomme pas ; FR-011 fait du pays celui du profil, choisi en 2.2. Aucun sens d'exigence ne change.
2. **7.1 et N11 (FR-060)** : chaque part de FR-060 a sa story : 7.1 (« nouveau devis » en premier, brouillons et clients), 7.4 (devis qui attendent, documents récents), 6.7 (factures non payées), 2.2 (guide « pays et régime »). Le critère de 7.1 « l'accueil ne montre aucune somme ni référence », propre à l'ancien lot A, est retiré : il aurait contredit 7.4.
3. **S0.2 et SP1 (lexique de FIS1)** : FIS1 lexical et structurel est S0.18, après S0.15 ; pas de lexique d'amorce.
4. **4.3 et 4.4 (prix hors réseau)** : 4.3 vient après les prix et suit FR-032 (prix gardés, aucun montant, aucun traitement hors réseau).
5. **Critères invérifiables là où la v0.3 les posait** (cas d'avoir, d'acompte, de lien ou d'émission dans des stories qui précèdent ces notions) : chacun est porté par la story où il devient vérifiable, et c'est écrit des deux côtés (table de correspondance).

**Réglés en v0.5** (après `07-validation.md` et l'architecture v0.6)

6. **B1 — 4.1 contre 4.4 et 4.6** : le critère « ni somme d'argent » est restreint à « aucune référence », comme FR-030 ; renvoi aux stories des prix et des montants dans « Hors de la story ».
7. **1.7 (chemin de suppression, B2)** : tranché par l'ADR-017 ; S0.19 pose les déclencheurs dans leur forme finale, 1.6 l'état « fermé » et les échéances, 1.7 la tâche, éteinte par défaut, et son journal.
8. **5.4 (fichier joint ou lien, B3)** : tranché par l'ADR-012 (amendement 2) et l'ADR-010 (amendement 3) : fichier joint, sans lien.
9. **1.5 et 8.2 (format, B4)** : tranché par l'ADR-018.
10. **S0.15 (confiance et dates, B5)** : la correspondance du point 5 de l'ADR-016 est écrite ; S0.15 la suit et la vérifie.
11. **Architecture v0.5 (« pays » dans `entreprise`, table du Sprint 0, « point C1 à C9 »)** : repris par l'Architecte en v0.6 (A1 à A3).
12. **6.10 au-delà de 9 tours** : découpée en 6.10 et 6.14.

**Réglés en v0.6** (après le PRD v0.4.1 et l'architecture v0.7)

13. **N6, N7, Q12 et le lien d'une facture (N10)** : écrits au PRD (FR-025 à FR-027, FR-080, FR-081, FR-063, FR-045) et lotis (3.5, 3.6, 3.7, 4.12, 4.13, 7.5, 5.7).
14. **ADR-019 suivie** : 5.5 crée `lien_document` avec sa colonne `usage` ; 5.7 ajoute l'usage `consultation` ; 1.6 efface les deux usages. La phrase de 6.11 « le lien d'une facture n'a pas d'exigence » est retirée.
15. **ADR-020 suivie** : 7.5 reprend l'archive de 1.5.

**Réglés en v0.6.1** (après l'architecture v0.8 et le PRD v0.5)

16. **E1 en S0.21** : l'architecture v0.8 et l'ADR-016 (amendement 3) rangent la part d'exploitation dans S0.21, comme ce backlog ; le point 5 des restants est réglé.
17. **§ 13 du PRD** : le PRD v0.5 reprend la table de traçabilité de ce backlog ; contrôlée dans les deux sens, sans écart de numéro (voir « En v0.6.1 ») ; le point 1 des restants est réglé pour les numéros.
18. **Écarts laissés au backlog par l'architecture v0.8** (6.2, 3.7, 1.6, 5.7, 7.5, 3.5) : repris, sans tour de plus.

**Réglés en v0.6.2** (après la contre-validation 2.0 et l'architecture v0.8.1)

19. **Retouches V1, V2, V3, V5, V9** de `07-validation.md` v2.0 : faites (« En v0.6.2 »), sans tour de plus ; le cas de test manquant de 5.7 (point 4 des restants) est écrit.
20. **Borne du texte cherché (V4)** : écrite par l'architecture v0.8.1 et citée dans 3.5, sans recopier le nombre.

**Restants, hors de ce document** (pour le Validateur et les autres personas)

1. *(v0.6.1 : réglé pour les numéros, voir point 17.)* **PRD, § 13 et titres des FR** (P1 du rapport, chez le Product Manager) : à aligner sur la table de correspondance, **v0.4 et v0.5** : SP1 → S0.15, S0.16 ; SP2 → S0.4, S0.17 ; SP3 → S0.19, S0.20 ; 2.2 → 2.2, 2.4, 4.7 ; 4.6 → 4.6, 4.11 ; 5.1 → 5.1, 6.11, 6.5, 6.9 ; 5.5 → 5.5, 5.6 ; 6.5 → 6.5, 6.12 ; 6.6 → 6.6, 6.13 ; 1.6 → 1.6, 1.7, 8.2 ; NF-16 → S0.21, 8.1 ; FR-060 → 7.1, 7.4, 6.7, 2.2 ; *(v0.5)* FR-072 → 6.10, 6.14, 6.11, 6.5, 6.9 ; FR-040 → 5.1, 6.11, 6.5, 6.9 ; FR-009 → S0.19, 1.6, 1.7, 8.2 ; NF-11 → S0.19, 6.6, 1.7. Et la réécriture de NF-11, FR-005, FR-009, FR-043, NF-16 (architecture v0.6, « Ce que la validation change »), que ce backlog suit déjà. *(v0.6)* Les sept exigences nouvelles : titres et lignes « aucune » du § 13, mentions « sans story » des § 3 et § 12, à remplacer par FR-025 → 3.5, 3.7, 6.2 ; FR-026 → 3.6, 6.2 ; FR-027 → S0.19, 3.7, 6.2, 1.6 ; FR-045 → 5.5, 5.7, 1.6, 6.9 ; FR-063 → 7.5, 6.9 ; FR-080 → 4.12 ; FR-081 → 4.13, 6.2 ; et FR-072 → 5.7 en plus. **FR-081, `@security`** : « aucune monnaie dans une prestation » à lire « aucune monnaie **saisie** ; le service pose celle du profil » (« En v0.6 », point 1). Points 2 à 4 de « En v0.6 » (monnaie à la copie de FR-080 ; borne de 366 jours de FR-063 ; compteur de FR-045) : à écrire dans les exigences ou à refuser.
2. **Registre** : ligne du backlog à porter à **84 stories, 9 lots, 15 sprints, v0.6.2** (pilote).
3. *(v0.6, retiré : les défauts N6, N7, Q12 et N10 ont leurs exigences et leurs stories.)*
4. **Nouvelle validation du delta** : B1, S1 à S10, ce que la v0.5 change de sens (« En v0.5 »), et la v0.6 (sept stories, quatre lectures d'exigence, « En v0.6 ») ; *(v0.6.1)* les six retouches de « En v0.6.1 », et l'absence de cas de test pour le refus d'un document non imprimable en 5.7 (*v0.6.2* : réglée, point 19).
5. *(v0.6.1 : réglé, voir point 16.)* **Écart avec l'Architecte, à aligner par lui** : l'ADR-016 (Conséquences) et l'architecture v0.6 (« Ce que la validation change »), *v0.6 du backlog* : et encore la v0.7 (table « Sprint 0 », ligne S0.15), rangent la part d'exploitation (E1) **dans S0.15**. Le Scrum Master la **garde en S0.21** : la découpe est forcée par la règle « aucune L au Sprint 0 » (S0.15 aurait compté 9 tours) ; son placement au Sprint 13, juste avant 8.1, est un choix du Scrum Master (premier usage), réversible : S0.21 peut remonter au Sprint 0 sans rien changer d'autre (S, 4 tours, 0,5 jour de plus au Sprint 0).
6. *(v0.6, réglé : voir point 14 ; l'ADR-019 est suivie.)*

## Questions pour un humain

**Avant de fabriquer** : T9/O8 (rangement du prototype, en local).

**Avant le Sprint 8** : **T13** (bibliothèque de rendu des fichiers ; candidat : le générateur de Carnet, sous avis de sécurité acceptés par exception).

**Avant d'ouvrir à de vrais utilisateurs, par lot** (la fabrication n'attend pas) :

- **R10 — positionnement** (Gilles Maury) : décide si les lots 5, 6 et 9, *(v0.6)* et 7.5 au lot 7, vont à de vrais utilisateurs, et si l'épopée 6 se réduit. Ne change pas l'ordre de ce backlog (épopée 5 avant 6, déjà).
- **R8 — facture d'acompte** (comptable) : condition de 6.9 pour de vrais utilisateurs.
- **R18 — qui peut demander les documents d'un compte fermé, et par quelle procédure** (juriste ; ADR-017, point 7 ; autrefois « qui lit ») : condition de l'emploi de 8.2. Défaut appliqué : le titulaire seul, remise à l'adresse gardée.
- **R17 — adresse d'un compte fermé** (juriste, avec R11) : la garder jusqu'au dernier document conservé, pour deux usages (8.1, 8.2), est-il proportionné ? Pèse sur 1.6, 8.1, 8.2.
- **R19 — point de départ de la conservation, documents d'un compte actif** (comptable et juriste) : pèse sur 1.6 et 1.7.
- **R11 et T7** : rôle du service, correspondant, responsable du plan de vulnérabilités ; texte de l'avertissement de 8.1 ; nom et canal de `SECURITY.md` (S0.14).
- *(v0.6)* **R20 — durée du lien d'une facture** (PO ; ADR-019) : défaut appliqué, 30 jours après sa création, renouvelable. Pèse sur 5.7.
- *(v0.6)* **R21 — forme du tableau lue par le comptable** (comptable qui travaille au Niger ; ADR-020) : défaut appliqué, CSV `;`, UTF-8 avec BOM, entiers d'unités mineures, sans ventilation. Pèse sur 7.5.
- *(v0.6)* **R22 — garde d'une fiche client archivée** (juriste, avec R11 et R19) : défaut appliqué, elle suit le compte. Pèse sur 3.7 (et 1.6, qui l'efface à la fermeture).

**Point irréversible, à arbitrer le moment venu** *(v0.5, correction S6)* : **allumer la tâche d'effacement à l'échéance (1.7) sur une instance qui porte de vraies données**, et appliquer un raccourcissement de P11 à des documents déjà conservés (ADR-017, points 5 et 6). Arbitrage humain, comme une migration de schéma en production.

**Pour Gilles Maury, sur le produit** : N12 (avoir partiel et état de paiement ; marqué sur 6.5, 6.7, 7.3, proposition du PM appliquée), N13 (remise en montant ou en pourcentage ; marqué sur 4.4, remise en montant appliquée), *(v0.6)* les propositions du PM des sept exigences nouvelles (PRD § 12 : recherche insensible aux accents et à la casse ; brouillons comptés comme documents, client archivé rétablissable, brouillon d'un client archivé envoyable ; client et validité non repris ; recherche dans les prestations ; avoirs signalés sur le lien ; acomptes et avoirs dans l'export, ses colonnes), marquées sur 3.5, 3.7, 4.12, 4.13, 5.7, 7.5 et appliquées, R12 (troisième profil), Q10 (cibles des objectifs).

**Questions de l'ADR-016 qui pèsent sur des stories, sans les retenir** : R1 (6.10, 6.14, 6.11) · R4 (4.11, 6.13) · R5 (2.3, S0.19) · R6 (4.7) · R7 (S0.16, 4.6) · R8 (6.9) · R9 (6.5, 6.8) · R2, R3, R11 (arbitrage « données réelles »).

**Avant une instance en ligne** : T3, T4, T6, T7, T11, T12. **Pour chiffrer** : Q13 et les constantes de l'abaque.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
