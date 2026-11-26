---
livrable: Rapport de validation croisée
projet: Devis-Factures
persona: Validateur (BMAD, TOGAF phase F)
version: 2.0 (contre-validation ; la 1.0 est résumée en historique)
rédigé_le: 2026-11-19
livrables_validés:
  - docs/conception/01-product-brief.md
  - docs/conception/02-prd.md (v0.5)
  - docs/conception/03-epics-stories.md (v0.6.1)
  - docs/conception/04-architecture.md (v0.8) et 05-plan-vulnerabilites.md (v0.3)
  - docs/adr/ADR-001 à ADR-020 (ADR-013 remplacée par ADR-016)
  - docs/conception/06-referentiel-reglementaire.md et 06-complement-recherche.md (le complément prime)
  - PROJET.md (registre)
état_lu: commit b17b9e9 de la branche foyer/conception
signature_humaine:
  validé_par:
  rôle:
  date:
---

# Rapport de Validation croisée — Devis-Factures

*Livrable du Validateur · TOGAF Phase F. Verdict objectivé : on ne sort de BMAD qu'au PASS.*

## Historique

| Version | Date | Verdict | Résumé |
|---|---|---|---|
| 1.0 | 2026-11-18 (commit `776777c`) | **CONCERNS**, 98/100 | Lu : PRD v0.3, backlog v0.4 (75 stories), architecture v0.5, ADR-001 à 016. **Cinq bloquantes** : B1 (4.1, « ni somme d'argent » contredit par 4.4 et 4.6) ; B2 (compte fermé et seul chemin de suppression, conflit NF-11 / FR-009) ; B3 (5.4, fichier joint ou lien) ; B4 (1.5, format de la copie) ; B5 (ADR-016, correspondance « État » → confiance et date d'effet). **27 non bloquantes** : P1 à P3 (PM), A1 à A8 (Architecte), S1 à S10 (Scrum Master), R1 à R5 (registre), AN1 (Analyste). FR-009 et FR-038 sans couche d'architecture (45/47). |
| **2.0** | 2026-11-19 | **PASS**, 100/100 | Contre-validation des 32 corrections et validation du delta (sept exigences nouvelles, sept stories, ADR-017 à 020). Ce rapport. |

## Statut global : **PASS**

**Fidelity score** : **100/100**. Aucune correction bloquante ne reste : les cinq de la version 1 sont levées, avec leur preuve (section « Contre-validation »). Restent **onze corrections non bloquantes** (section 10) : aucune ne change le sens d'une story ; toutes peuvent se faire en chemin, et la plupart en une seule passe d'écriture.

> Calcul : (capacités Brief couvertes en PRD / total capacités) × 25 + (FRs couvertes en Architecture / total FRs) × 25 + (FRs couvertes en Stories / total FRs) × 25 + (4 classes couvertes / total 4×N) × 25

| Terme | Numérateur / dénominateur | Points |
|---|---|---|
| Capacités du brief (§ 7, 1 à 11) → exigences du PRD | 11 / 11 (PRD § 3 ; les sept exigences nouvelles se rattachent à § 7.1, 7.2, 7.4, 7.6, 7.11) | 25 |
| Exigences fonctionnelles → couches de l'architecture | **54 / 54**. Méthode de la version 1 : une exigence est couverte quand un module, une table, un cas d'usage ou un mécanisme nommé la porte, **pas** quand son numéro apparaît. Treize numéros (FR-002, 006, 007, 008, 024, 031, 039, 041, 057, 058, 070, 071, 072) ne sont pas cités tels quels dans `04-architecture.md`, mais leur mécanisme l'est (identité et sessions, ADR-009, rendu ADR-012, types de `document_emis`, registre des avoirs comme lecture de `document_emis`, G8 et S0.20, chaîne de calcul, P12) ; c'était déjà le cas en version 1. **FR-009** a désormais l'état « fermé », `FermerCompte`, `EffacerAEcheance` (l. 157, 190, 251, 708) ; **FR-038** a `AnnulerDevis` et l'état `annule` (l. 214, 710). Les sept nouvelles ont leur section (l. 371 à 445) et leurs couches (table des l. 589 à 597) | 25 |
| Exigences fonctionnelles → stories | 54 / 54 (table « Traçabilité » du backlog, contrôlée contre la colonne « Exigences » de la table des stories et contre le PRD § 13, dans les deux sens) | 25 |
| Quatre classes de tests | 54 / 54 exigences avec `@happy`, `@negative`, `@edge`, `@security` au PRD ; 84 / 84 stories avec les quatre classes | 25 |

**Comment ce rapport classe une correction** (inchangé). **Bloquante** : sans elle, un agent devrait deviner ou construirait faux ; elle nomme la première story qu'elle arrête. **Non bloquante** : elle se fait sans changer le sens d'aucune story.

**Ce qui a été vérifié, et comment.** Lus en entier : ADR-017 à ADR-020 ; ADR-016 points 3 à 5, 10 et 11 ; les sept exigences nouvelles du PRD et FR-009, NF-11 ; les stories 3.5, 3.6, 3.7, 4.1, 4.12, 4.13, 5.4, 5.7, 6.2, 6.14, 7.5, 1.5, 1.6, 1.7, 8.2, S0.21 ; S0.15 et S0.19 pour leur contenu, leurs critères et leur premier cas de test ; les critères, étapes et dépendances de 4.3, 4.4, 4.7, 5.5, 6.4, 6.5, 6.9, 6.10, 7.2, 8.1 ; les sections de l'architecture « Couche 1 » à « Couche 3 » (par recherche), « Clients », « Refaire un devis », « Export », « Lien de consultation », « Ce que la validation change », « Ce que le PRD v0.4 change », « Données et flux », « Contrat API » (échanges v0.7) ; le registre (position, backlog, arbitrages). **Contrôles mécaniques rejoués par script** sur le backlog : 84 stories détaillées et 84 lignes de table, les mêmes ; nombre d'étapes égal au nombre de tours ; taille conforme à l'abaque (S ≤ 4, M 5 à 7, L 8 et 9) ; tours, tailles, sprints et dépendances de la table égaux au détail ; **aucune story ne dépend d'une story fabriquée après elle** ; total recalculé : **517 tours, 63,5 jours**, égal à la table ; Sprint 0 : 18 stories, 9 S, 9 M, **0 L** ; colonne « Exigences » égale à la table de traçabilité ; PRD § 13 égal à cette table sauf deux notes (V6) ; quatre classes présentes partout. **Comparaison bloc par bloc** entre la version lue en 1.0 (commit `776777c`) et `b17b9e9`, pour ne pas s'en tenir aux journaux des rôles : 9 stories nouvelles, 31 modifiées, 44 inchangées (dont S0.1 à S0.8, S0.10 à S0.13, S0.16, S0.18, ce qui garde la lecture du Sprint 0 de la version 1) ; 7 exigences nouvelles, 5 modifiées. Toute modification non annoncée par « En v0.5 », « En v0.6 » ou « En v0.6.1 » a été lue : S0.9 (accès énumérés de 1.6 et 1.7), S0.17 (part d'exploitation hors de l'empreinte), 6.3 (dépend de 6.14), 6.6 (déclencheurs de S0.19), 6.7 (règle N12 rappelée), FR-039 (note de numérotation), FR-060 (7.4 au lieu de 7.2) : **aucune ne change de sens**. Les cinq choix du Scrum Master « à relire par le Validateur » de la v0.5 sont acceptés : fichier d'exploitation obligatoire (S0.21, repris par l'ADR-016, amendement 3) ; forme du périmètre de 8.1 ; refus d'écraser un fichier de sortie (8.2) ; liste d'exceptions de 6.14 (la liste des termes est écrite au critère, « à valider », R1 ; les exceptions se déduisent des textes de P12 qui disent la non-certification) ; « qualité retirée avant l'envoi » (4.7). Recherche de valeurs de pays (taux, montants légaux, sigles, codes, durées, délais) dans le PRD, le backlog, l'architecture, les ADR-017 à 020 et le plan (section 9). Présence vérifiée, sur le poste, du kit et des pièces de Carnet du Sprint 0 (section 8bis). Aucun gate lancé ; aucun fichier modifié hors de ce rapport.

## Verdict par lot

| Lot | Stories | Verdict « Agent IA Ready » | Ce qui reste, non bloquant |
|---|---|---|---|
| **1** — Mon compte, mon entreprise, mes clients (Sprints 0 à 2) | 26 | **PASS** | B5 levée : S0.15 écrit les profils sans choix laissé. Préalable humain marqué : T9/O8 avant S0.1. Titre de S0.9 (V2) |
| **2** — Je prépare et je chiffre un devis (Sprints 3, 4) | 13 | **PASS** | B1 levée. 3.5 : borne du texte cherché (V4) ; titre de 4.5 (V2) |
| **3** — Sans réseau, prestations habituelles (Sprint 5) | 5 | **PASS** | — |
| **4** — J'envoie mon devis, je le remets (Sprints 6 à 8) | 17 | **PASS** | B3 levée. T13 avant 5.1, marquée. 5.4 : marque N14 (V3) |
| **5** — Je facture et j'encaisse (Sprints 9, 10) | 10 | **PASS** sur données fictives (R10 marquée) | — |
| **6** — Avoirs, lien d'une facture (Sprint 11) | 5 | **PASS** sur données fictives (R10, R20 marquées) | 5.7 : refus d'un document non imprimable sans critère ni cas (V1) ; titre de 6.5 (V2) |
| **7** — Mes données m'appartiennent (Sprint 12) | 4 | **PASS** (R10, R17, R19, R21 marquées ; 1.7 marquée irréversible) | B2 et B4 levées. 1.6 : « dix ans » en clair (V5) |
| **8** — Prêt pour de vraies données (Sprint 13) | 3 | **PASS** (R11, T7, R17, R18 marquées) | — |
| **9** — Je demande un acompte (Sprint 14) | 1 | **PASS** sur données fictives (R8, R10 marquées) | — |

**Global : PASS.** Le pipeline sort de BMAD : passage en Phase 2 (pilotage, phase A bis) **sur validation du superviseur**. Les onze non bloquantes se font dans une passe courte, de préférence avant la signature (section 11).

## Contre-validation de la version 1

### Les cinq bloquantes

| # | Levée ? | Preuve |
|---|---|---|
| **B1** | **Oui** | Backlog, story 4.1 (l. 1015 et suivantes) : le critère dit « il ne porte aucune référence de document » ; « Hors de la story » écrit le retrait de « ni somme d'argent » et renvoie à 4.4, 4.6, 4.11, et à 4.6 `@negative` pour « ses montants sont ceux du service ». |
| **B2** | **Oui** | **ADR-017** : trois états du compte, « fermé » définitif (point 1) ; ce que fait la fermeture, table par table (point 2) ; adresse déplacée vers `adresse_de_contact`, défaut R17 (point 3) ; **seul chemin de suppression** par déclencheurs, vérifié par la base sur ses données, sans `NOW()`, modification toujours refusée (point 4) ; échéance calculée par le service, qui ne recule jamais (point 5) ; tâche éteinte par défaut, `journal_effacement` (point 6). **PRD** : NF-11 réécrite (l. 1193 : « zéro modification, toujours ; zéro suppression avant l'échéance de conservation d'un compte fermé… ») ; § 10 (l. 1303) et critère de succès (l. 1496) alignés. **Architecture** : `EtatDuCompte`, `FermerCompte` (l. 157, 190), `compte` avec « fermé le » et « adresse de contact » (l. 251), `document_emis` (l. 264), `echeance_conservation` (l. 272). **Backlog** : S0.19 pose les déclencheurs dans leur forme finale (premier et deuxième critères) ; 1.6, 1.7, 8.1, 8.2 suivent l'ADR-017. |
| **B3** | **Oui** | ADR-012 (amendement 2) et ADR-010 (amendement 3) : fichier joint, sans lien. Story 5.4 : « Ce qui est décidé » (PDF joint, aucun lien, fichier refabriqué par la tâche d'envoi, non gardé), borne de taille, `trace_remise`, transport de capture ; PRD FR-043 (l. 848, et historique 0.4). |
| **B4** | **Oui** | **ADR-018** : archive ZIP, `donnees.json` et son schéma produit par le programme de la spec et comparé par `contrat`, manifeste écrit en dernier, `perimetre` `"compte"` ou `"documents-conserves"` ; amendée pour `prestations` et `archive_le`. Story 1.5 (« Format, décidé ») ; 8.2 (« format de l'ADR-018, `perimetre` `"documents-conserves"` »). |
| **B5** | **Oui** | **ADR-016, point 5, amendement 2** : forme d'une valeur (`origine`, `confiance` à trois valeurs, `nature_source`, `reserve`, dates, `texte_du`, `decide_par`, `etat`, `propose`) et **table de correspondance fragment par fragment** de la colonne « État », avec la règle de date de chaque fragment et les règles de lecture (sous-valeurs, « idem », explications, priorité « non renseigné » sur « non instruit »). Les 70 cellules « État » du point 10 (Niger, lignes P14 et E1 comprises) ont été extraites et relues, puis les 21 lignes du point 11 (fixture France) : chacune se décompose en fragments que la table nomme (relecture, pas contrôle exhaustif par programme ; les cellules longues ont été lues en entier à la source). Filet : S0.15 fait échouer `verify` sur toute cellule sans ligne (quatrième critère) ; l'agent est arrêté, il ne devine pas. |

### Les vingt-sept non bloquantes

| # | Levée ? | Preuve, ou ce qui reste |
|---|---|---|
| P1 | **Oui** | PRD § 13 (l. 1404 et suivantes) : numéros du backlog v0.6, « Lot en v0.2 » supprimée, SP1 à SP3 seulement cités comme anciens numéros. Reste deux notes « (et … ) » sans pendant au backlog : V6 |
| P2 | **Oui** | FR-025, 026, 027, 080, 081 (N6, N7), FR-045 (N10), FR-063 (Q12), chacune avec ses quatre classes (validées plus bas) |
| P3 | **Oui** | NF-16 renvoie à E1 (PRD historique 0.4, l. 53) ; le délai n'est plus écrit au PRD |
| A1 | **Oui** | Architecture l. 158 : « Le pays n'est pas un champ de l'identité » |
| A2 | **Oui** | ADR-016 « Homonymes » (l. 17) ; architecture l. 40 |
| A3 | **Oui** | Table du Sprint 0 de l'architecture alignée sur S0.15 à S0.21 (l. 890 et suivantes) ; `AnnulerDevis` et `annule` (l. 214, 710) |
| A4 | **Oui** | Plus de valeur du Niger en prose sans source ; restent des renvois (P11, art. 801, avec la pièce C2) et un exemple sans chiffre (l. 267, timbre de quittance) |
| A5 | **Oui** | ADR-016 point 3 : part d'exploitation, E1, exception nommée ; S0.21 ; 8.1 lit E1 |
| A6 | **Oui** | Plan v0.3, § 4 (délai propre au cœur) et § 5 (procédure, registre, délai E1 cité de l'ADR-016, point 10) |
| A7 | **Oui** | ADR-012, amendement 2 : la phrase est retirée ; « l'emplacement des mentions sur la page est un choix de produit » |
| A8 | **Oui** | ADR-016 : P14, `jiff` et base IANA embarquée ; S0.15 et S0.19 |
| S1 | **Oui** | 4.7 : cas `@negative` (pays après un premier document) et `@edge` (régime changé avant et après l'envoi, qualité retirée) ; étape A dans `entreprise` ; L 8 |
| S2 | **Oui** | 6.5 et 6.9 : critère « mention de non-certification et intitulé du profil », étape Ad de gabarit ; FR-040 et FR-072 les citent |
| S3 | **Oui** | 6.10 : « Étant donné » ajouté, `+1` compté ; contrôle lexical passé à 6.14 (S 3) |
| S4 | **Oui** | 6.4 : étapes D, A, Ad, C, F1, F2, P → 7 |
| S5 | **Oui** | Marques au titre : S0.14 (T7), 4.4 (N13, et critère « remise en montant »), 6.5, 6.7, 7.3 (N12), 8.1 (R11, T7, R17) |
| S6 | **Oui** | 1.7 : `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]` et « Point irréversible » |
| S7 | **Oui** | Backlog l. 444 et 542 : démonstration au PO après S0.13 |
| S8 | **Oui** | 7.2 : critère du filtre par type et par état ; 8.1 dépend de 1.6 et S0.21, forme du périmètre écrite |
| S9 | **Oui** | 5.5, premier critère : « un nouveau lien, l'ancien cesse de valoir » |
| S10 | **Oui** | 4.3 : au retour du réseau, nets de ligne et total hors taxe ; taxes après le choix du traitement, sauf régime à traitement imposé |
| R1 | **Oui** | Registre l. 80 : backlog **v0.6.1**, 84 stories, 15 sprints, PRD v0.5, architecture v0.8, ADR-001 à 020 (commit `b17b9e9`). L'écart « v0.6 au lieu de v0.6.1 » signalé à ce rapport est **déjà corrigé** |
| R2 | **Oui** | Ce que demandait la version 1 a été fait (position « validation rendue, passe de corrections en cours »). Depuis, la ligne a vieilli : « Prochaine action » (l. 60) annonce encore les stories des sept exigences et l'alignement du PRD, faits ; voir V10 |
| R3 | **Oui** | « En attente » : T9/O8 (S0.1), T13 (5.1) |
| R4 | **Oui** | « En attente », ligne « Mise en ligne » : NF-06, NF-07 avec T3, T4, T6 |
| R5 | **Oui** | ADR-005, 009, 014, 015, 016 portés, comme demandé. Deux autres lignes, que la version 1 n'avait pas relevées, disent encore « à tracer en phase A » (périmètre du premier produit : ADR-001 ; kit : ADR-002) ; voir V10 |
| AN1 | **Non** | Brief inchangé depuis le commit `902bbc2` : aucune ligne de tête ne renvoie au PRD pour le périmètre changé, § 12 « post-MVP » n'est pas à jour ; voir V11 |

## Validation du delta

### Les sept exigences et leurs stories

| Exigence | Brief → PRD | PRD → architecture | PRD → stories | Quatre classes (PRD / story) | Un agent boucle-t-il sans deviner ? |
|---|---|---|---|---|---|
| **FR-025** chercher un client | § 7.2, N6, Q3 | `ChercherClients`, `nom_cle`, pliage NFKD, requête échappée, 50 au plus, texte vide → `ListerClients` (l. 386 et suivantes) | 3.5 ; 3.7 (archivé) ; 6.2 (brouillon de facture) | ☑ / ☑ | **Oui**. La bibliothèque, la requête, la tâche de rattrapage et la borne sont écrites. Seule la longueur maximale du texte cherché n'est pas nommée (`@negative`) : V4 |
| **FR-026** créer un client depuis le brouillon | § 7.2, 7.4 | Aucun mécanisme neuf : `CreerClient` rejouable puis `ModifierBrouillon` depuis la version connue | 3.6 ; 6.2 | ☑ / ☑ | **Oui** |
| **FR-027** retirer un client | § 7.2, N7 | `RetirerClient` (verrou, version, archiver ou supprimer), `RetablirClient`, `archive_le`, `document_emis.client` sans clé étrangère, `RESTRICT` sur `devis` et `brouillon_facture` | S0.19 ; 3.7 ; 6.2 ; 1.6 | ☑ / ☑ | **Oui**. La concurrence « retirer » contre « rattacher » est tranchée |
| **FR-080** refaire un devis | § 7.4, N6 | `RefaireDevis` rejouable, lecture de l'instantané par l'interface du cœur, ce qui est copié et ce qui ne l'est jamais, contrôles de la copie | 4.12 | ☑ / ☑ | **Oui** |
| **FR-081** prestations habituelles | § 7.4, N6 | Module et table `prestation` hors du cœur, monnaie posée par le service, `AjouterPrestation`, `designation_cle` | 4.13 ; 6.2 | ☑ / ☑ | **Oui**. Le changement de sens (« aucune monnaie **saisie** ») est écrit au PRD v0.5 |
| **FR-045** lien d'une facture | § 7.6, N10, Q5 | ADR-019 ; `lien_document` (deux usages), jeton après `#`, routes publiques, compteur en fenêtre fixe, 404 unique | 5.5 (table) ; 5.7 ; 1.6 (compte fermé) ; 6.9 (facture d'acompte) | ☑ / ☑ | **Oui, avec une lacune de test** : le refus pour un document non imprimable sur un profil raccordé est dans « Ce qui est décidé » de 5.7 (« refusé : brouillon, devis, document non imprimable sur un profil raccordé »), qui reprend tout le point 3 de l'ADR-019, mais aucun critère ni cas ne l'éprouve : V1 |
| **FR-063** export pour le comptable | § 7.1, 7.11, Q12 | ADR-020 ; archive de l'ADR-018, CSV et ses règles, colonnes produites avec la spec, 366 jours, exception `etat_paiement` | 7.5 ; 6.9 | ☑ / ☑ | **Oui** |

Les cas que 5.7 et 7.5 renvoient ailleurs **existent là où ils sont renvoyés** : « compte fermé » (lien qui cesse de valoir) dans le critère v0.6 de 1.6 ; « facture d'acompte » (lien et export) dans le `@edge` de 6.9. Les quatre changements de sens remontés par le Scrum Master (« En v0.6 », points 1 à 4) sont écrits au PRD v0.5 (historique, l. 35 à 38), et les choix réversibles du Scrum Master (texte vide, borne de 50 pour la seule recherche, place des stories) sont repris par l'architecture v0.8.

**Estimation et place.** 3.5 L 8, 3.6 S 3, 3.7 M 7, 4.12 M 7, 4.13 L 8, 5.7 L 9, 7.5 L 9 : chacune sous la borne de 9 tours, `+1` compté où un mécanisme est neuf (premier pliage ; première réponse binaire ouverte sans compte ; premier CSV). Les dépendances tiennent l'ordre de fabrication (contrôle mécanique). 5.7 et 7.5 portent sur des factures et suivent l'épopée 6, avec la marque R10 : juste.

### Les ADR-017 à ADR-020

| ADR | Cohérence avec le PRD et le backlog | Défauts réversibles nommés, avec leur question | Réserve |
|---|---|---|---|
| **017** compte fermé | NF-11, FR-009 (PRD) ; S0.19, 1.6, 1.7, 8.1, 8.2 (backlog) ; amendements v0.7 et v0.8 suivis par 1.6 (`prestation`, `lien_document`, clients archivés, `brouillon_facture`, `ligne_brouillon_facture`) | R17, R18, R19 | Point 3 : « garder une adresse **dix ans** » en clair (V8) |
| **018** copie structurée | FR-005, 1.5, 8.2, 7.5 (même conteneur) | — (format technique) | — |
| **019** lien de consultation | FR-045, 5.5, 5.7, 1.6 ; règle « une table effaçable cite un document émis, jamais l'inverse » tenue par `lien_document` | R20 | Point 3 non éprouvé par un test de 5.7 (V1) |
| **020** export comptable | FR-063 (exception `etat_paiement`, cellule vide, 366 jours), 7.5, 6.9 | R21 | — |

Les quatre ADR sont « proposées » ou « en deux parts » : elles attendent la signature du superviseur, comme les autres, au passage en Phase 2.

## 1. Cohérence DDD

- Glossaire (ubiquitous language) cohérent Brief→PRD→Archi : ☑. Les trois réserves de la version 1 sont levées (pays hors de l'identité, « point M1 à M9 », « file des courriels » et « attente sur l'appareil »). Termes nouveaux tenus de bout en bout : client **archivé**, **prestation habituelle**, **lien de consultation**, **export**, compte **fermé**, **adresse de contact**, **échéance de conservation**.
- Bounded contexts stables : ☑. Un module neuf, `prestations`, hors du cœur ; les deux liens partagent un mécanisme et une table, pas un contexte nouveau.
- Invariants métier présents et codables : ☑. Le conflit G1 / G5 est réglé par l'ADR-017 (G1 amendée, ADR-016 amendement 2) et vérifié **par la base sur ses propres données**, dans les deux modes d'isolation ; la limite « désactiver un déclencheur en mode sans rôle » est nommée et gardée par G2 étendu.

## 2. Couverture SOLID

Chaque couche respecte les principes annoncés : ☑. Les cas d'usage du delta sont un par intention (`ChercherClients`, `RetirerClient`, `RetablirClient`, `RefaireDevis`, `AjouterPrestation`, `CreerLienConsultation`, `ConsulterParLien`, `FichierParLien`, `ExporterPeriode`, `FermerCompte`, `EffacerAEcheance`) ; FR-026 n'ajoute aucun cas d'usage (OCP) ; DRY tenu par la table commune des liens et par le code commun de l'archive (1.5, 7.5, 8.2).

## 3. Traçabilité

- Brief → PRD (toute capacité a ses exigences) : ☑ 11/11.
- PRD → Architecture (toute exigence a sa couche) : ☑ 54/54 (méthode au calcul du score).
- PRD → Stories (toute exigence a ses stories) : ☑ 54/54, et 14/16 non fonctionnelles ; NF-06 et NF-07 restent hors du backlog, portées au registre comme préalables de la mise en ligne (R4 levée).
- PRD § 13 ↔ backlog : égaux, ligne par ligne, sauf **deux notes** du PRD sans pendant dans la table du backlog : FR-061 « (et 6.4, 6.9) », NF-12 « (et S0.2 pour le plancher) » (V6).
- Titres : trois stories ne nomment pas une exigence que la table leur attribue : **6.5** (FR-061), **4.5** (FR-070), **S0.9** (FR-004) (V2). (6.11 cite « FR-040 à FR-043 » : la plage les couvre.)
- **PRD § 9 (flux critiques)** : aucun flux ne porte les exigences nouvelles, alors que les stories s'y rattachent (3.5, 3.6, 3.7, 4.12, 4.13 à FC-2 ; 5.7 à FC-6) et que 7.5 dit elle-même qu'aucun flux ne la porte (V7). Non bloquant : chaque story nomme son parcours de référence.

## 4. Architecture hexagonale

- Backend : dépendances vers l'intérieur : ☑. Les dépendances neuves restent dans `adaptateurs`, hors du cœur : `unicode-normalization` (3.5), `zip` (1.5), `jiff` (S0.15, l'`Horloge`) ; chacune inscrite au plan de vulnérabilités par sa story. Le cœur ne lit pas l'horloge.
- Frontend (hexagonale light) : ☑. Les écrans du delta passent par le client généré ; aucun montant calculé à l'écran (4.12, 4.13 : montants calculés par le service).
- **Contrat API matérialisé** : ☑. Échanges des sept exigences nommés (architecture, « Contrat API », bloc v0.7) ; deux sources neuves produites par le programme et comparées par `contrat` : `openapi/copie.schema.json` (1.5) et `openapi/export-comptable.colonnes.json` (7.5), chacune avec un critère qui fait échouer le gate.
- **Données et flux** (CyFun Essential) : ☑. Lignes nouvelles : compte fermé, fiches archivées, prestations, liens de consultation, export « jamais gardé », navigateur du client sans compte vers l'îlot « consulter ». La lacune de la version 1 (page du lien d'acceptation) est comblée (ligne v0.6).

## 5. Glossaire → code (mapping présent) : ☑

Table de l'architecture (l. 702 et suivantes) : `EtatDuCompte::Ferme`, `AdresseDeContact`, `EcheanceDeConservation`, `EtatDuDevis::Annule`, cas d'usage du delta.

## 6. BDD + Documentation Vivante (flux critiques couverts) : ☑

Les onze flux FC-1 à FC-11 sont clos par une story. Réserve : § 9 du PRD à étendre aux exigences nouvelles (V7).

## 7. TDD (stratégie de tests + couverture cible) : ☑

Inchangée, et étendue : preuve de l'effacement par **données antidatées**, jamais par une horloge injectée dans un déclencheur (1.7) ; transport de capture pour la pièce jointe (5.4) ; programme d'essai qui relit l'archive (1.5, 7.5, 8.2) ; suite commune sur deux profils pour 4.12, 4.13, 7.5.

## 7bis. Classes de tests 4×N (mécanisé)

- Matrice 4×N par FR présente dans le PRD : ☑ 54/54.
- 4 classes listées dans chaque story : ☑ 84/84.
- Aucune FR orpheline d'une classe : ☑. Réserve de contenu, du même ordre que S1 et S2 en version 1 : le refus de l'ADR-019, point 3, pour un document non imprimable n'a pas de cas dans 5.7 (V1).

## 8. Readiness organisationnelle

- Scrum : ☑ (15 sprints, ce que le PO voit à chacun, DoD commune, calage après S0.1 à S0.4, démonstration après S0.13).
- Nexus : sans objet (une seule équipe). SAFe : sans objet.
- ITIL (pré-prod) : ☑ en partie, comme en version 1 : lot 8 (S0.21, 8.1, 8.2) ; NF-06 et NF-07 attendent la cible (T4, T6), portées au registre.

### 8bis. Le Sprint 0 est-il exécutable avec le kit et Carnet ?

**Oui.** Il compte désormais 18 stories (S0.1 à S0.13, S0.15 à S0.18, S0.14), 83 tours, 11,25 jours, aucune de taille L ; S0.19 et S0.20 sont au Sprint 6, S0.21 au Sprint 13.

- Kit `/home/user/foyer/kit-actix` présent : `harness/ci.sh`, `harness/verify.sh` (G1, G2, H1, C1), `harness/repeter-deploiement.sh`, `src/bin/migrate.rs` (modèle des commandes de 8.1 et 8.2), `LICENSE`.
- Carnet `/home/user/rmm`, commit `0599224c` (celui que lit l'architecture) : les chemins nommés par la version 1 ont été re-testés un à un et existent tous (la liste n'a pas été ré-extraite des stories : S0.5 à S0.8, S0.10 à S0.13 sont inchangées, et les modifications de S0.9 et S0.14 n'ajoutent aucune pièce), dont `harness/e2e/*.cjs` et `adaptateurs/migrations/0003_rls.up.sql` ; et les pièces citées plus loin (`adaptateurs/src/{image,logo,pdf}.rs` pour S4 et le rendu). Carnet n'a toujours pas de fichier de licence à sa racine : le fichier d'avis de S0.5 reste la trace écrite (déjà exigé).
- Dépendance neuve au Sprint 0 : `jiff` (S0.15), ni chez le kit ni chez Carnet ; S0.15 l'entre avec sa vérification de licence et de maintenance.
- Préalable humain unique, marqué : T9/O8.

## 9. « Agent IA Ready »

- Specs assez précises pour qu'un agent boucle sans deviner : ☑. Plus aucun choix n'est laissé « à l'Architecte, avec la story » : ceux de la version 1 (1.5, 1.7, 5.4) et ceux des exigences nouvelles (FR-045, FR-063) sont tranchés par les ADR-017 à 020 et repris dans un bloc « Ce qui est décidé » de chaque story. Deux précisions manquent sans faire deviner une règle métier : la borne du texte cherché (V4) ; le cas de test du refus de 5.7 (V1).
- Critères d'acceptation testables : ☑ (« Étant donné / Quand / Alors » observables, y compris pour la base : données antidatées, refus des déclencheurs, gate `contrat`).
- Points irréversibles identifiés et marqués « validation humaine » : ☑. Allumer l'effacement sur des données réelles (1.7, `[IRRÉVERSIBLE : ARBITRAGE HUMAIN]`) ; appliquer un raccourcissement de P11 ; rupture de `version_format` (ADR-018, ADR-020) ou du contrat ; T9/O8 ; poussée vers le dépôt du porteur du projet.
- **Aucune valeur réglementaire hors d'un profil** : ☑. PRD et backlog : aucune valeur fiscale chiffrée dans un critère (recherche de taux, montants légaux, sigles, identifiants, codes, délais). Les nombres du delta sont des choix de produit ou de technique, nommés comme tels et réglables : 50 résultats, 300 ms, 30 jours (R20), 20 fichiers par 24 heures, 366 jours, 5 Mo ; aucun n'est propre à un pays. Le plan cite « 72 heures » **avec** sa source (ADR-016, point 10) : admissible. Deux occurrences de « dix ans » restent en prose, dans une question au juriste, sans être codables : 1.6 « Ce qui reste ouvert » et ADR-017, point 3 (V5, V8) ; même nature que A4 en version 1.
- **Chaque valeur de profil a sa source, sa confiance et sa date** : ☑ (B5 levée, voir plus haut).
- **Stories qui attendent une réponse humaine, marquées sans bloquer la fabrication** :

| Réponse | Marque au titre | Où | Bloque la fabrication ? |
|---|---|---|---|
| T9/O8 | `[ATTEND T9/O8]` | S0.1 | **Oui, en local**, voulu |
| T13 | `[ATTEND T13]` | 5.1 (et ce qui rend un fichier ensuite) | **Oui, avant le Sprint 8**, voulu |
| R10 | `[RÉEL : ATTEND R10]` | lots 5, 6, 9 ; 7.5 | Non |
| R8 | `[RÉEL : ATTEND R8]` | 6.9 | Non |
| R11, T7 | `[RÉEL : ATTEND R11]`, `[RÉEL : ATTEND T7]` | 8.1 ; S0.14 (T7) | Non |
| R17, R18, R19 | `[RÉEL : ATTEND R17]`, `…R18]`, `…R19]` | 1.6, 1.7, 8.1, 8.2 | Non |
| R20, R21, R22 | `[RÉEL : ATTEND R20]`, `…R21]`, `…R22]` | 5.7, 7.5, 3.7 | Non |
| N12, N13 | `[PROPOSITION DU PM : N12]`, `…N13]` | 6.5, 6.7, 7.3 ; 4.4 (avec le critère « remise en montant ») | Non |
| Propositions du PM sur les exigences nouvelles | `[PROPOSITION DU PM : FR-025]`, `…FR-027]`, `…FR-045]`, `…FR-063]`, `…FR-080]`, `…FR-081]` | 3.5, 3.7, 5.7, 7.5, 4.12, 4.13 | Non |
| N14 | **aucune** | 5.4 : la note dit « décision de produit, additive » sans nommer N14 ; le défaut (pas de lien d'acceptation dans le message) s'applique | Non ; marque manquante (V3) |

Ces questions, comme R1 à R22, N12 à N14 et les T…, ne baissent pas le score : chacune a un défaut réversible nommé et appliqué.

## 10. Incohérences détectées

Chacune est renvoyée au rôle qui doit la corriger.

### Bloquantes (0)

Aucune.

### Non bloquantes (11)

| # | Rôle | Correction |
|---|---|---|
| **V1** | Scrum Master | 5.7 : ajouter le critère « `Étant donné` un document « en attente de certification » ou « refusé par le dispositif » sur un profil raccordé `Quand` le professionnel demande son lien `Alors` c'est refusé et nommé » (ADR-019, point 3) et son cas `@negative`, joué sur un profil d'essai raccordé (les deux états sont portés par le socle, S0.19, et employés par aucun profil livré). Aucun tour de plus : l'étape D « document permis » le porte déjà |
| **V2** | Scrum Master | Titres : **6.5** nomme FR-061, **4.5** nomme FR-070 (part « choix du traitement »), **S0.9** nomme FR-004, comme la table de traçabilité les leur attribue |
| **V3** | Scrum Master | 5.4 : nommer N14 dans la note et poser `[PROPOSITION DU PM : N14]` au titre (défaut : aucun lien dans le message de remise, PRD § 12) |
| **V4** | Architecte, puis Scrum Master | **Longueurs maximales des textes** : aucun document ne les chiffre (S0.11 « au-delà de sa longueur maximale », 2.1 et 3.1 « textes très longs », 3.5 « texte au-delà de la longueur permise ») ; Carnet en a pour ses propres champs, pas pour ceux-ci. Les écrire une fois (architecture, `commun`, textes bornés : nom, désignation, note, adresse, texte cherché = nom), puis les citer dans 3.5. **Non bloquant**, comme en version 1 où 2.1 et 3.1 avaient déjà cette forme : c'est une borne technique, sans règle métier ni valeur de pays, réversible, qui ne change le résultat d'aucun critère hors de la borne elle-même |
| **V5** | Scrum Master | 1.6, « Ce qui reste ouvert » : « garder l'adresse **dix ans** » devient « pendant la durée de conservation P11 » |
| **V6** | Product Manager | PRD § 13 : retirer les deux notes sans pendant au backlog, FR-061 « (et 6.4, 6.9) » et NF-12 « (et S0.2 pour le plancher) », ou les faire porter par la table du backlog (Scrum Master) ; une seule des deux voies, pour que la traçabilité ne vive pas à deux endroits |
| **V7** | Product Manager | PRD § 9 : rattacher FR-025, 026, 027, 080, 081 à FC-2 et FR-045 à FC-6, comme les stories le font ; donner un flux à FR-063 (« exporter le mois pour son comptable », celui de 7.5) ou dire qu'il n'en a pas |
| **V8** | Architecte | Architecture, « Ce que le PRD v0.4 change pour le backlog » : la liste « Écarts restants du côté du backlog v0.6 » est faite (backlog v0.6.1, « En v0.6.1 ») et « Reste dû au PM : FR-081 » est écrit (PRD v0.5) : les marquer faits. ADR-017, point 3 : « garder une adresse dix ans » devient « pendant la durée P11 » |
| **V9** | Scrum Master | Backlog, « En v0.6.1 » : les deux notes laissées au Validateur (« Écart relevé, non corrigé ici » sur 5.7 ; titres de 6.5 et 4.5, notes « (et … ) » du PRD) sont tranchées par V1, V2 et V6 ; les dire faites une fois faites |
| **V10** | Pilote (registre) | « Position courante » : validation 2.0, PASS, passage en Phase 2 à faire valider par le superviseur ; « Prochaine action » : correction des non bloquantes V1 à V11, puis phase A bis. Ligne de signature : « architecture **v0.8**, backlog **v0.6.1**, PRD **v0.5**, ADR-001 à 020 » (au lieu de v0.5 et v0.4). Ligne « Vrais utilisateurs » : « qui lit » devient **R18**. « Tranchés » : périmètre du premier produit → ADR-001, kit → ADR-002 (au lieu de « à tracer en phase A ») |
| **V11** | Analyste | Brief (AN1 de la version 1, non faite) : une ligne en tête qui renvoie au PRD v0.5 et au registre pour le périmètre changé (avoirs, facture d'acompte, conformité au profil, lien d'une facture, export, prestations) ; § 12 « post-MVP » n'est plus à jour |

## 11. Recommandations

Avant passage en Phase 2 :

1. **Faire valider le PASS par le superviseur** (Gilles Maury) : c'est une décision engageante ; elle ouvre la phase A bis (pilotage : WBS, Gantt en passes d'agent, barreau).
2. **Une passe courte, avant la signature** : V1 à V3, V5 et V9 (Scrum Master, aucun tour de plus), V4 et V8 (Architecte, puis le Scrum Master cite la borne dans 3.5), V6 et V7 (PM), V10 (registre), V11 (Analyste). Aucune ne demande une nouvelle validation ; un contrôle mécanique du Scrum Master (traçabilité dans les deux sens, titres) suffit.
3. **Ne pas attendre pour fabriquer** : S0.1 démarre dès T9/O8 ; aucune story n'est retenue par une non bloquante.
4. **Garder les contrôles mécaniques** (étapes = tours, tailles, dépendances dans l'ordre, traçabilité dans les deux sens, titres) à chaque relotissement : ils ont tenu sur 84 stories.

### Ce qui reste à un humain (Gilles Maury), sans retenir ce rapport

- **Au passage en Phase 2** : validation de ce PASS ; signature des ADR « proposées » ou « en deux parts » (003 à 012, 014 à 020), de l'architecture v0.8, du PRD v0.5 et du backlog v0.6.1.
- **Avant de fabriquer** : T9/O8 (rangement du prototype, en local).
- **Avant le Sprint 8** : T13 (bibliothèque de rendu des fichiers).
- **Avant de vrais utilisateurs** : R10 (lots 5, 6, 9 et 7.5), R8, R11, T7, R17 à R22, N12 à N14 et les propositions du PM marquées ; allumer l'effacement (1.7) est un arbitrage irréversible.
- **Avant la mise en ligne** : T3, T4 (avec NF-06, NF-07), T6.
- **Avant des données réelles** : validation des profils par un comptable, pièces C1 à C3, T5, T11, T12, O11.

---
**Si FAIL/CONCERNS** : reboucler vers le(s) persona(s) concerné(s). **Si PASS** : le superviseur valide le passage au chef de projet (Phase 2).

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
