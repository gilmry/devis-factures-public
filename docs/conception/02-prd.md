---
livrable: PRD
projet: Devis-Factures
persona: Product Manager (BMAD, TOGAF phases B-C)
version: 0.5.1 (à valider)
rédigé_le: 2026-11-18
amendé_le: 2026-11-19
signature_humaine:
  validé_par:
  rôle:
  date:
  version_validée:
---

# PRD — Devis-Factures

*Livrable du Product Manager · TOGAF Phases B-C. Chaque exigence se rattache à une capacité du brief (`01-product-brief.md`), à une décision du registre (`PROJET.md`), ou, depuis la version 0.3, au mandat du 2026-11-18 et à l'ADR-016 (socle commun et profils par pays). Depuis la version 0.4, les ADR-017 (compte fermé) et ADR-018 (copie structurée) font foi pour FR-009 et FR-005.*

## Historique

| Version | Date | Ce qui change, et pourquoi |
|---|---|---|
| 0.1 | 2026-11-18 | Première rédaction : 36 exigences. |
| 0.2 | amendé le 2026-11-18 | Remise en cohérence avec N1 à N4, O1, O3, T2, l'architecture 0.2 et le backlog 0.2. Cinq exigences ajoutées (FR-006, FR-007, FR-008, FR-024, FR-039). **41 exigences.** Objectifs renommés OBJ-1 à OBJ-7. Rien de fiscal. |
| 0.3 | amendé le 2026-11-18 | **Mandat de Gilles Maury** (registre, bloc « Mandat ») : l'interdit fiscal est levé ; les règles viennent d'un référentiel sourcé, rangées dans un profil par pays ; elles ne sont pas validées par un comptable, ce qui conditionne le passage à des données réelles, pas la fabrication. Lecture de l'**ADR-016** amendée et de l'architecture **v0.5** (blocs « Ce que le mandat change… » et « Ce que le complément change pour le PRD et le backlog »). Détail ci-dessous. **47 exigences fonctionnelles, 16 non fonctionnelles.** |
| 0.4 | amendé le 2026-11-18 | **Après la validation** (`07-validation.md`, verdict CONCERNS) et la reprise de l'Architecte (architecture **v0.6**, section « Ce que la validation change pour le PRD et le backlog » ; **ADR-017**, **ADR-018** ; ADR-010, ADR-012 et ADR-016 amendées). Part PM de la bloquante B2, non bloquantes P1 à P3. Détail ci-dessous. **54 exigences fonctionnelles, 16 non fonctionnelles.** |
| 0.4.1 | amendé le 2026-11-18 | Petite passe, à la demande de l'Architecte (architecture **v0.7**, section « Ce que le PRD v0.4 change pour le backlog » ; **ADR-019**, **ADR-020**). FR-027, FR-045, FR-063 et le § 12 seulement. Aucune exigence ajoutée ni retirée. Le § 13 (traçabilité) n'est **pas** touché : un alignement suivra les stories du Scrum Master. Détail ci-dessous. |
| 0.5 | amendé le 2026-11-18 | **Alignement sur le backlog v0.6** (`03-epics-stories.md`, commits `036ec1b` et `76aaa4a`), d'après sa table « Traçabilité : exigence → story ». Titres des exigences, § 3, § 12 et § 13 ; quatre précisions de sens remontées par le Scrum Master (« En v0.6 », points 1 à 4), chacune vérifiée à sa source ; une proposition du PM sur FR-025. Aucune exigence ajoutée ni retirée : **54 fonctionnelles, 16 non fonctionnelles**. Détail ci-dessous. |
| 0.5.1 | amendé le 2026-11-19 | **Retouches non bloquantes V6 et V7 de la contre-validation** (`07-validation.md` v2.0, PASS). § 9 et § 13 seulement ; aucune exigence ajoutée, retirée ni changée de sens : **54 fonctionnelles, 16 non fonctionnelles**. Détail ci-dessous. |

**Ce que fait la version 0.5.1, point par point.** Aucun changement de sens d'une exigence.

- **V6, § 13** : les deux notes « (et … ) » sans pendant dans la table « Traçabilité : exigence → story » du backlog **v0.6.2** (`03-epics-stories.md`, commit `89937dc`) sont retirées : FR-061 « (et 6.4, 6.9) » et NF-12 « (et S0.2 pour le plancher) ». Vérifié contre ce backlog : sa table donne FR-061 → 7.2, 6.7, 6.5 et NF-12 → S0.15, S0.16, S0.18, S0.21 ; la colonne « Exigences » de 6.4 (FR-053), de 6.9 (FR-057, FR-040, FR-072, FR-045, FR-063) et de S0.2 (NF-05) ne les nomme pas. Une seule voie, celle du retrait : la traçabilité vit dans la table du backlog. Le titre de FR-061 garde « (et 6.4, 6.9 pour leur type) », comme celui de FR-023 nomme les stories qui en éprouvent un critère sans les porter.
- **V7, § 9** : les flux rattachent les exigences nouvelles depuis la v0.3, comme les stories le font dans leur « parcours de référence ». **FC-2** reçoit FR-025 (3.5), FR-026 (3.6), FR-081 (4.13), FR-080 (4.12), FR-027 (3.7) ; **FC-6** reçoit FR-045 (5.7, « remettre la facture, par le lien ») et FR-071 (4.11, « chiffrer »). **FC-12**, nouveau, est le parcours propre de 7.5, « exporter le mois pour son comptable » (FR-063). FR-009 et FR-057 sont dites **sans flux critique**, avec leur raison. FR-058, FR-070 et FR-072 étaient déjà portées (FC-10, FC-11, FC-6).

**Ce que fait la version 0.5, point par point.** Chaque changement de sens est dit ici ; aucun autre n'a été fait.

- **Les sept exigences de la v0.4 sont loties** (backlog v0.6) : FR-025 → 3.5, 3.7, 6.2 ; FR-026 → 3.6, 6.2 ; FR-027 → S0.19, 3.7, 6.2, 1.6 ; FR-045 → 5.5, 5.7, 1.6, 6.9 ; FR-063 → 7.5, 6.9 ; FR-080 → 4.12 ; FR-081 → 4.13, 6.2. Les mentions « aucune story », « sans story » et « à l'Architecte, puis à lotir » sont retirées (titres, § 3, § 12, § 13).
- **§ 13 aligné en entier** sur la table du backlog v0.6, dans les deux sens, y compris ce que le backlog v0.5 avait ajouté et que la v0.4 du PRD ne pouvait pas lire : FR-009 (S0.19), FR-040 (6.5, 6.9), FR-072 (6.14, 6.5, 5.7, 6.9), NF-11 (1.7 seul pour la suppression ; 1.6 n'y est plus citée), NF-12 et NF-16 (**S0.21** : la part d'exploitation du profil et E1 vivent dans S0.21, pas dans S0.15). Titres de FR-009 et FR-072 alignés.
- **FR-081, `@security`** (architecture v0.7, « Refaire un devis, prestations habituelles » ; ADR-016, point 4) : « aucune monnaie dans une prestation » devient « aucune monnaie **saisie** ; quand un prix est saisi, le service **pose** le code de la monnaie du profil à côté ». **Changement de sens** : une prestation porte un code de monnaie, que le professionnel ne choisit jamais. Ajouté : un prix d'une autre monnaie n'est pas repris à l'ajout dans un brouillon.
- **FR-080** (architecture v0.7, mêmes sources) : un prix ou une remise dont la monnaie n'est pas celle du profil du jour **n'est pas repris** : « non renseigné », avec un avertissement. **Changement de sens** : « ses lignes (… prix, remises …) » ne reprend plus tout prix sans condition.
- **FR-063** (**ADR-020**, choix réversible de l'Architecte, réglable) : une période de **plus de 366 jours** est refusée. **Changement de sens** : la période était sans borne.
- **FR-045** (**ADR-019**, choix réversible, réglable) : au plus **20 fichiers fabriqués par lien et par 24 heures**, puis refus. **Changement de sens** : « essais répétés freinés » reçoit une borne sur le téléchargement ; la consultation de la page ne fabrique rien et n'est pas comptée.
- **FR-025** (architecture v0.7, « Clients : chercher, retirer » ; story 3.5) : une **recherche** montre au plus **50 résultats**, rangés par nom, et l'écran dit « affinez » au-delà ; un texte vide rend la liste entière (FR-021). **Proposition du PM, à valider** (§ 12).

**Ce que fait la version 0.4.1, point par point.** Chaque changement de sens est dit ici ; aucun autre n'a été fait.

- **FR-045** : « à l'Architecte, avant le lotissement » devient un renvoi à l'**ADR-019** (même mécanisme que le lien d'acceptation, sans code ; une table commune). **Changement de sens** : le lien a désormais une **durée par défaut**, 30 jours après sa création, renouvelable en en redemandant un (l'ancien cesse alors de valoir) : question **R20** au § 12. Les deux renvois qui disaient « à spécifier » ou « à fixer par l'Architecte » (§ 8, § 10) renvoient à l'ADR-019.
- **FR-063** : « à l'Architecte, avant le lotissement » devient un renvoi à l'**ADR-020** (un tableau CSV et les fichiers, dans l'archive de l'ADR-018) ; la forme du tableau est un défaut, à confirmer par un comptable : question **R21**. **Deux changements de sens**, dans les critères : (1) la colonne « état de paiement » est une **exception nommée** à « tout vient de l'instantané » : elle est déduite, à la date de l'export, des paiements enregistrés (en ajout seul) et du net à payer attendu ; (2) « ni zéro ni vide inventé » devient « **une cellule vide, jamais zéro**, et le fichier d'accompagnement le dit » : dans un tableau, une valeur absente est une cellule vide.
- **FR-027** : le mécanisme de l'Architecte devient un **défaut, à confirmer** : le service choisit seul, **supprime** un client sans document et **archive** un client cité ; aucun appel ne permet de supprimer un client cité. Un défaut de plus, de l'Architecte aussi : un client archivé est **en lecture seule** jusqu'à ce qu'on le rétablisse. « À connaître » : la durée de garde d'une fiche archivée devient un défaut (elle suit le compte), question **R22**.
- **§ 12** : défauts posés par les ADR-019 et ADR-020 et par l'architecture v0.7 ; questions **R20 à R22**. § 3 : les renvois « à l'Architecte d'abord » de FR-045 et FR-063 renvoient aux deux ADR.

**Ce que fait la version 0.4, point par point.** Chaque changement de sens est dit ici ; aucun autre n'a été fait.

- **NF-11 réécrite** (B2, part PM) : elle ne contredit plus FR-009. **Changement de sens** : « ni suppression, directement en base : zéro » devient « zéro modification, toujours ; zéro suppression avant l'échéance de conservation d'un compte fermé ; après, la seule voie est la tâche d'effacement, sous les conditions que la base vérifie » (ADR-017, point 4). Les documents d'un compte **actif** ne s'effacent jamais (ADR-017, point 8). Alignés sur elle : le § 10 (« Document émis ») et le critère de succès n° 2 de la première version complète.
- **FR-009 complétée** d'après l'ADR-017. **Changements de sens**, tous dans les critères : la confirmation de la fermeture se fait **par le mot de passe actuel** ; ce qui est gardé comprend désormais **l'adresse électronique, pour deux usages seulement** (défaut, R17) ; l'échéance n'est plus « celle que le profil fixe » mais une échéance **calculée par le service à la fermeture** (durée P11 la plus longue, point de départ conservateur : défaut, R19), qui ne recule jamais ; l'effacement se fait **par la seule tâche d'effacement, le lendemain de l'échéance**, et cette tâche est **éteinte par défaut** : l'allumer sur une instance à données réelles est un arbitrage humain ; « qui peut lire » reçoit un **défaut** (le titulaire seul, remise à l'adresse gardée : R18). Trois questions nouvelles, R17 à R19, au § 12. Story : 1.6, 1.7, 8.2.
- **FR-005** : « le format exact est un choix de l'Architecte » devient un renvoi à l'**ADR-018** (archive ZIP, données décrites par un schéma, fichiers présentables, manifeste). Le sens ne change pas ; le critère « rien de partiel n'est présenté comme complet » se lit par le manifeste.
- **FR-043** : le message **joint le fichier** du document, **sans lien** (ADR-012, amendement 2 ; ADR-010, amendement 3). **Changement de sens** : « un message qui donne accès au document » devient « un message qui porte le document en pièce jointe » ; le prestataire d'envoi voit le contenu du document, ce que les textes d'information doivent dire. Ajouter le lien d'acceptation au message de remise d'un devis reste une **question de produit** (N14, § 12), pas tranchée ici.
- **NF-16** (avec P3) : le délai n'est plus écrit dans le PRD. Il est fixé par la loi du pays sur les données et tenu dans la **part d'exploitation du profil** (paramètre **E1**, ADR-016, points 3 et 10), jamais dans le code. Le sens ne change pas pour le Niger ; la règle vaut désormais pour tout profil.
- **P1 — références aux stories** : titres des exigences et § 13 alignés sur le backlog **v0.4** (`03-epics-stories.md`, tel qu'il est au commit de la validation), d'après sa table « Traçabilité : exigence → story » ; la table de correspondance v0.3 → v0.4 ne sert qu'à traduire SP1 à SP3 et les stories découpées. La colonne « Lot en v0.2 » est supprimée : les lots se lisent dans le backlog, pour que la traçabilité ne vive pas à deux endroits.
- **P2 — défauts retenus sans exigence** : **sept exigences nouvelles**, écrites d'après la lettre du registre (`PROJET.md`, « Défauts annoncés ») ; ce que le registre ne dit pas est marqué « proposition du PM, à valider » et listé au § 12. N6 : **FR-025** (chercher un client par son nom), **FR-026** (créer un client depuis le devis), **FR-080** (refaire un devis à partir d'un ancien), **FR-081** (prestations habituelles) ; N7 : **FR-027** (retirer un client) ; N10 : **FR-045** (lien d'une facture) ; Q12 : **FR-063** (export d'une période pour son comptable). **Aucune n'a de story** : au Scrum Master de les lotir ; FR-045 et FR-063 demandent d'abord un choix de l'Architecte (surface ouverte sans compte ; forme du fichier tableur).
- **Mises à jour de lecture** : homonymes (l'ADR-016 et l'architecture écrivent désormais « point M1 à M9 ») ; paramètres P14 (fuseau) et E1 (part d'exploitation) ajoutés à la liste des paramètres ; glossaire (« Compte », « Profil d'un pays ») ; § 9bis (échanges des exigences nouvelles).

**Ce que fait la version 0.3, point par point**

- **Étiquettes** : `[ATTEND COMPTABLE]` tombe sur FR-011, 012, 023, 033 à 037, 040 à 044, 050 à 056, 061, 062 ; chacune cite désormais le ou les paramètres de profil (P1 à P13) et les garanties du socle (G1 à G8) dont elle dépend, à sa ligne **Fondement**. `[ATTEND PO]` tombe aussi : les questions qui la portaient sont fermées par les **défauts annoncés** du registre (Q9, Q15, Q16, O2, O4, O5, O6, et N8 à N11, O9, O10 pour des critères). Toutes les exigences sont `[FABRICABLE]`.
- **Homonymie levée** : les « points C1 à C9 » de ce PRD deviennent les **points M1 à M9** (M pour `MVP.md` §12, d'où ils viennent). Les « pièces C1 à C3 » du registre gardent leur nom. Correspondance au tableau « Les neuf points M1 à M9 ».
- **Réécrites** : § 10 (modèle de données), critère de succès n° 2 de la première tranche (§ 13), NF-11, NF-12, NF-13, FR-030 (brouillon sans client aussi en ligne, quantité strictement positive), FR-005 (copie **structurée**). **Resserrées** : FR-011 (choix du pays et du régime, aucun taux saisi), FR-012 (ce que le profil permet), FR-034 (traitements du profil pour le régime). Toutes les autres exigences touchées par le mandat sont complétées (critères écrits contre le profil).
- **Créées**, avec l'endroit où chacune est portée :

| Demandé par l'Architecte | Où c'est porté |
|---|---|
| Avertissement et mention de non-certification (dispositif « requis, non raccordé ») | **FR-072** (nouvelle) |
| Avoir : motif, plafond, référence | **FR-054** (réécrite : « corriger une facture émise » devient l'avoir) et **FR-053** (annuler = avoir total) |
| Registre des avoirs | **FR-058** (nouvelle) |
| Facture d'acompte | **FR-057** (nouvelle) |
| Prélèvements et net à payer distinct du total toutes taxes | **FR-071** (nouvelle) ; repris dans FR-035, FR-055, FR-056, FR-062 |
| Interdiction de toute taxe sur le document d'un régime qui l'interdit, comme exigence de conformité | **FR-070** (nouvelle), écrite pour toute interdiction d'un profil ; le cas du Niger y est nommé |
| Conservation après la fermeture du compte | **FR-009** (nouvelle) |
| Pas de totaux calculés hors réseau | **NF-15** (nouvelle) et un critère explicite de **FR-032** et de FR-035 |
| Quantité nulle refusée | Critère explicite de **FR-030** (et de FR-032, même règle hors réseau) |
| Prévenir les professionnels touchés par une violation de données | **NF-16** (nouvelle) |
| Positionnement face à l'outil de l'administration (R10) | **Question de produit ouverte**, § 3, non tranchée |

## Comment lire ce document

**Ce qui fait foi.** Le registre `PROJET.md` l'emporte sur le brief, et le **mandat** du 2026-11-18 l'emporte sur ce qui le contredit dans le registre. Pour toute valeur réglementaire, l'**ADR-016** fait foi (points 2, 3, 10, 11), elle-même tirée du référentiel `06-referentiel-reglementaire.md` et de son complément `06-complement-recherche.md`, qui prime là où il le contredit. **Ce PRD ne pose aucune valeur réglementaire** : aucun taux, aucun montant légal, aucun libellé de mention, aucun nom d'identifiant, aucun code de dispositif n'est écrit dans une exigence. Une exigence dit « le régime, le traitement, le prélèvement, l'identifiant, la mention, le texte **du profil (Pn)** ».

**Une seule étiquette d'état** : `[FABRICABLE]`. Elle veut dire que l'exigence peut entrer en fabrication contre le profil : aucune réponse humaine ne la retient. Elle ne veut pas dire « peut commencer demain » : le backlog dit ce qui retient encore le démarrage (rangement du prototype en local, T9/O8) et ce qui ne sert en ligne qu'une fois l'envoi de courriel décidé (T3).

**Ligne « Fondement ».** Chaque exigence qui dépend du réglementaire cite :

- les **paramètres de profil** (P1 monnaie, P2 arrondi, P3 régimes, P4 taxe sur la valeur ajoutée, P5 identifiants de l'émetteur, P6 identifiants et qualités du client, P7 types de documents et mentions, P8 numérotation, P9 prélèvements additionnels, P10 paiement, P11 conservation, P12 dispositif d'émission certifiée, P13 avoir, *(0.4)* P14 fuseau) : ADR-016, point 3 ; et, *(0.4)* dans la **part d'exploitation** du profil, hors du cœur homologable, **E1** délai d'avertissement d'une violation de données (ADR-016, point 3, amendement 2) ;
- les **garanties du socle** (G1 un document émis ne change plus ; G2 correction par avoir ; G3 référence unique, chronologique et continue ; G4 instantané ; G5 conservation ; G6 calcul en entiers par le service seul ; G7 une valeur non renseignée ne s'affiche ni ne se calcule ; G8 ce qu'un profil interdit ne s'émet pas) : ADR-016, point 2 ;
- un **défaut de produit** quand la règle n'est ni l'un ni l'autre (registre, « Défauts annoncés », ou ADR-016 point 2 pour l'état de paiement).

**Comment une exigence écrite contre le profil se vérifie.** Les critères ne citent aucune valeur ; l'oracle des tests, ce sont les **valeurs attendues tenues à côté de chaque profil** (ADR-016, point 8). **La même suite tourne, sans une ligne changée, sur le profil du Niger et sur la fixture France** ; si elle ne passe que sur l'un, une valeur de pays est restée dans le code (gate FIS1, contrôle par le comportement). Une valeur « non renseignée, à valider » au profil n'entre dans aucun calcul et ne s'affiche sur aucun document émis (G7), sauf un **défaut du socle** nommé (l'arrondi), tracé comme tel dans l'instantané.

**Les neuf points M1 à M9.** Repris du registre (`MVP.md` §12). Ils ne sont plus « en attente du comptable » : chacun a reçu une réponse sourcée, rangée dans le profil ou garantie par le socle. **Ils restent non validés par un comptable** : c'est une pièce de l'arbitrage « passage à des données réelles ».

| Code (v0.3) | Ancien code (PRD v0.2) | Point | Réponse, rangée où |
|---|---|---|---|
| M1 | C1 | Monnaie | P1 ; type `Monnaie` du socle |
| M2 | C2 | Arrondi et unités monétaires, paiements compris | P2, ou **défaut du socle** nommé élément par élément ; G6 |
| M3 | C3 | Calcul des totaux | Chaîne de calcul du socle en neuf étapes (ADR-016, point 4) ; G6 |
| M4 | C4 | Taxe sur la valeur ajoutée | P3, P4 ; G8 |
| M5 | C5 | État de paiement | **Défaut de produit** (ADR-016, point 2) : déduit du net à payer attendu |
| M6 | C6 | Correction d'une facture émise | G1, G2 ; P13 |
| M7 | C7 | Mentions et forme du numéro | P5, P6, P7, P8 |
| M8 | C8 | Numérotation sans saut ni doublon | G3 ; P8 |
| M9 | C9 | Échelle de la numérotation | P8 (« par contribuable » au Niger, ADR-016 point 10) ; G3 |

**Homonymes à ne pas confondre** : **point M1 à M9** (ci-dessus) ; **pièce C1 à C3** (les trois constats du 06 § 17.1, pièces de l'arbitrage « données réelles » au registre : homologation, lieu de conservation, données personnelles) ; **contrôle C1 du kit** (dans son `verify`). *(0.4)* Depuis l'amendement 2 de l'ADR-016 et l'architecture v0.6, toutes deux écrivent « point M1 à M9 » ; leurs versions antérieures disaient « point C1 à C9 » : c'est le même objet.

**Les questions, avec leur code du registre.** `Qn` : questions du brief. `Nn` : questions nées de ce PRD. `On` : questions métier nées de l'architecture. `Tn` : questions techniques. `Rn` : questions de l'ADR-016 (R1 à R12) et, *(0.4)* de l'ADR-017 (R17 à R19) ; *(0.4.1)* de l'ADR-019 (R20), de l'ADR-020 (R21) et de l'architecture v0.7 (R22). Celles qui restent ouvertes sont au § 12. O1 à O11 désignent toujours des questions, jamais les objectifs du § 2 (OBJ-1 à OBJ-7).

**Traçabilité.** Chaque exigence nomme, dans son titre, les stories de `03-epics-stories.md` (*(0.5)* v0.6) qui la portent, dans l'ordre de fabrication. La table complète est au § 13. *(0.5)* Les exigences nouvelles de la v0.4 sont loties par le backlog v0.6.

**Lecture des critères.** « Étant donné … Quand … Alors … » décrit une situation, une action et le résultat attendu. Les quatre lignes `@happy`, `@negative`, `@edge`, `@security` nomment les quatre familles de vérifications que la méthode impose à chaque exigence.

---

## 1. Résumé exécutif

Devis-Factures est un service en ligne, utilisé d'abord sur téléphone, d'abord au Niger, où un professionnel qui travaille seul sur ses données tient son fichier clients, prépare ses devis, les remet à ses clients, les transforme en factures et suit ses encaissements.

Le problème à résoudre, tranché par le PO : **le temps perdu**. Aujourd'hui tout est refait à la main à chaque devis et à chaque facture. Le produit répond par un principe simple : **ce qui a été saisi une fois ne se ressaisit pas** (le client, l'identité de l'entreprise, les lignes d'un devis accepté).

Depuis le mandat, **le réglementaire se construit en un socle commun et des profils par pays** : une règle vaut partout (garantie du socle) ou vaut pour un pays (valeur de son profil), et rien d'un pays ne s'écrit ailleurs que dans son profil. Le Niger est le premier profil ; une fixture France, chargée par les seuls tests, prouve que le socle coulisse.

Ce PRD compte **54 exigences fonctionnelles, toutes fabricables**, et 16 non fonctionnelles ; sept d'entre elles, nouvelles en 0.4, n'ont pas encore de story. Deux bornes restent, qui ne sont pas des étiquettes :

- **Données réelles** : aucune valeur n'est validée par un comptable ; le dispositif d'émission certifiée du Niger est « requis, non raccordé » (pièce C1) ; le lieu de conservation et le transfert des données (pièces C2, C3) sont ouverts. **Ce sont des pièces de l'arbitrage « passage à des données réelles », pas des conditions de fabrication.**
- **Raccordement au dispositif du Niger** : il suppose l'homologation (R2). L'adaptateur qui raccorderait le service n'est pas une exigence de cette version ; le socle garde sa place (FR-072, ADR-016 point 6).

**Constat à regarder en face.** Tant que le Niger n'est pas raccordé, une facture produite par le service **n'est pas une facture certifiée**, alors que la loi l'exige au Niger pour tous les régimes (ADR-016, point 6). Le service le dit au professionnel avant chaque émission (FR-072). L'administration offre elle-même un outil de saisie qui produit des factures certifiées : où placer le service par rapport à lui est une **question de produit ouverte** (§ 3, R10), qui peut changer l'ordre des épopées 5 et 6.

## 2. Objectifs produit (mesurables)

Chaque objectif nomme sa mesure. **Les cibles ne sont pas fixées ici** : elles appartiennent au PO (question Q10, ouverte, absente des défauts annoncés). Aucune n'est inventée.

| # | Objectif | Mesure | Cible | Mesurable dès |
|---|---|---|---|---|
| OBJ-1 | Préparer un devis vite pour un client déjà connu | Temps écoulé entre l'ouverture de « nouveau devis » et l'enregistrement du brouillon, sur téléphone | À fixer par le PO (Q10) | Première tranche |
| OBJ-2 | Ne pas ressaisir un client | Part des brouillons de devis créés en choisissant un client déjà enregistré, ou rattachés ensuite à un client déjà enregistré | À fixer par le PO (Q10) | Première tranche |
| OBJ-3 | Ne rien perdre de ce qui est préparé sans connexion | Nombre de brouillons de devis et de fiches client préparés sans connexion et jamais retrouvés en ligne | Proposition du PM : zéro, à valider | Première tranche |
| OBJ-4 | Retrouver ses données en changeant d'appareil | Part des connexions depuis un nouvel appareil où le professionnel retrouve tous ses clients et brouillons | Proposition du PM : toutes, à valider | Première tranche |
| OBJ-5 | Ne pas ressaisir un devis accepté pour le facturer | Nombre de lignes ressaisies à la main lors du passage d'un devis accepté à sa facture | Zéro par construction (brief §5) | Avec l'épopée 6 (facture) |
| OBJ-6 | Faire un devis complet sur téléphone | Temps du premier écran à l'envoi (mesure du brief §17) | À fixer par le PO (Q10) | Avec l'émission d'un devis (FR-036) |
| OBJ-7 | Être réellement utilisé | Professionnels qui créent un compte et émettent au moins un document ; professionnels encore actifs un mois après (mesures du brief §17) | À fixer par le PO (Q10) | Avec des utilisateurs réels, donc après l'arbitrage « données réelles » |

## 3. Périmètre — MVP / Hors scope

### Dans la première version

| Fonction du brief (§11) | Exigences | État |
|---|---|---|
| F1 Compte, s'identifier, retrouver ses données | FR-001 à FR-009 | Fabricable |
| F2 Identité de l'entreprise et réglages | FR-010 ; FR-011, FR-012 | Fabricable ; pays, régime, identifiants et numérotation contre le profil |
| F3 Clients | FR-020 à FR-024 ; *(0.4)* FR-025 à FR-027 | Fabricable ; identifiants et qualités du client contre le profil ; *(0.5)* FR-025 à FR-027 loties (3.5, 3.6, 3.7 ; part « brouillon de facture » dans 6.2) |
| F4 Brouillon de devis | FR-030 à FR-035, FR-039 ; *(0.4)* FR-080, FR-081 | Fabricable ; prix, traitements et totaux contre le profil ; *(0.5)* FR-080, FR-081 loties (4.12, 4.13) |
| F5 Envoyer un devis, suivre sa réponse | FR-036 à FR-038 | Fabricable contre le profil |
| F9 Remettre un document au client (quatre voies) | FR-040 à FR-044 ; *(0.4)* FR-045 | Fabricable contre le profil ; en ligne, le courriel attend T3 ; *(0.4.1)* FR-045, mécanisme : ADR-019 ; *(0.5)* lotie (5.7) |
| F6 Convertir un devis accepté en facture | FR-050 | Fabricable contre le profil |
| F7 Facture : préparer, émettre, annuler, corriger | FR-051 à FR-054, FR-057, FR-058 | Fabricable contre le profil ; **avoir, registre des avoirs et facture d'acompte entrent dans la première version** (G2, P7, P13) |
| F8 Paiements et état de paiement | FR-055, FR-056 | Fabricable contre le profil |
| F10 Tableau de bord | FR-060 à FR-062 ; *(0.4)* FR-063 | Fabricable ; *(0.4.1)* FR-063, mécanisme : ADR-020 ; *(0.5)* lotie (7.5) |
| F11 Récupérer ses données | FR-005 | Fabricable (défaut Q9) |
| *(mandat, ADR-016)* Conformité au profil du pays | FR-070 à FR-072 | Fabricable ; nouvelles en 0.3 |

### Hors de la première version

Décidé par le PO **[registre]** :

- Paiement du service et abonnement : le service est gratuit d'abord.
- Plusieurs personnes sur un même compte ou sur les mêmes données : un compte est une seule personne.
- Relire ou modifier, sans réseau, ce qui est déjà enregistré en ligne (N1).
- Un second moyen de prouver son identité à la connexion (T2) : écart assumé et tracé (ADR-014).
- Recharger une copie de ses données (défaut Q9 : téléchargement seulement).
- Un accès donné à son propre comptable (défaut Q12 : export seulement, FR-063).

Repris de `MVP.md` §3, du brief §12 et de l'ADR-016 :

- **Le raccordement à un dispositif d'émission certifiée.** Au Niger, il suppose l'homologation du service (pièce C1, question R2) ; la voie matérielle demanderait un programme chez l'utilisateur que l'architecture n'a pas (ADR-016, point 6). Le socle porte dès maintenant les états et le point d'extension ; aucun adaptateur n'est fabriqué. Tant que le profil est « requis, non raccordé », FR-072 s'applique.
- Paiement par monnaie électronique intégré au service (un paiement **reçu** par ce moyen s'enregistre : FR-055).
- **Une autre monnaie que celle du profil** (P1 : autre monnaie non proposée en première version).
- Comptabilité.
- Un profil livré pour un autre pays que le Niger (troisième profil : question R12).

**Ne sortent plus du périmètre** : les avoirs (G2 : seul moyen de corriger une facture émise), la facture d'acompte (P7), les prélèvements additionnels (P9).

### Question de produit ouverte : le positionnement face à l'outil de l'administration (R10)

*Posée, non tranchée. Au PO (Gilles Maury, seul décideur).*

**Le constat** (ADR-016, section « Positionnement ») : l'administration fiscale du Niger offre un outil de saisie en ligne qui produit des factures certifiées, ouvert aux entreprises au forfait, public visé par Devis-Factures ; le référentiel le décrit comme gratuit (recoupé, sources secondaires). Pour la facture, cet outil fait aujourd'hui ce que le service, « requis, non raccordé », ne fait pas. Aucun texte lu ne décrit ses fonctions au-delà de la saisie et de la certification : ce PRD n'affirme rien de ce qu'il ne fait pas.

**Ce que le service apporte en plus, d'après ce PRD** : le devis, hors certification (FR-030 à FR-038) ; le brouillon préparé sans réseau (FR-032) ; le lien d'acceptation avec code (FR-044) ; le suivi des devis sans réponse, des factures impayées et des sommes en jeu (FR-060 à FR-062) ; les gestes qui font gagner du temps (défaut N6 : FR-025, FR-026, FR-080, FR-081), c'est-à-dire le problème d'origine (Q3).

**Trois positions possibles**, que l'architecture garde ouvertes toutes les trois :

| Position | Ce qu'elle voudrait dire pour le produit | Ce qu'elle changerait dans ce PRD |
|---|---|---|
| **En amont de la facture** | Le service fait le devis et le suivi ; la facture certifiée se fait ailleurs | Les épopées 1 à 5 et 7 passent d'abord ; l'épopée 6 recule, ou se réduit au suivi d'une facture faite ailleurs (exigence à écrire). Réserve juridique : R2 (un service qui produit aussi des factures non certifiées tombe-t-il sous les amendes d'éditeur ?) |
| **À sa place** | Le service produit la facture certifiée | Suppose l'homologation, le cœur homologable et sa cadence de livraison (ADR-016, point 6 bis), puis un adaptateur, hors de cette version |
| **L'un puis l'autre** | En amont d'abord, à sa place après l'homologation | Ordre : épopées 1 à 5 et 7, puis 6 |

**Ce que ce PRD fait en attendant** : il garde toutes les exigences de facturation (elles sont fabricables et ne coûtent rien à la position « à sa place »), et le Scrum Master est prévenu que la réponse peut changer l'ordre des épopées 5 et 6. **Ce PRD ne choisit pas.**

### Défauts annoncés retenus, écrits en exigences en 0.4

*(0.4, correction P2 du rapport de validation.)* Le registre retenait ces défauts sans exigence. Ils sont écrits d'après la lettre du registre ; ce qu'il ne dit pas est marqué « proposition du PM, à valider » dans l'exigence et listé au § 12. **Aucune n'a de story** : au Scrum Master de les lotir (N6 en priorité : c'est le problème d'origine, Q3).

| Défaut | Ce qu'il retient | Exigences |
|---|---|---|
| N6 — gagner du temps | Refaire un devis à partir d'un ancien ; liste de prestations habituelles ; créer un client depuis le devis ; chercher un client par son nom | FR-080, FR-081, FR-026, FR-025 |
| N7 — retirer un client | Archiver s'il a des documents, supprimer s'il n'en a aucun | FR-027 (touche aussi les données personnelles : ADR-016, point 12) |
| N10 — remise des factures | Les quatre voies, comme les devis ; le lien d'une facture sert à la consulter et la télécharger | FR-040 à FR-043 (par 6.11) ; **FR-045** pour le lien (*(0.4.1)* ADR-019) |
| Q12 — son propre comptable | Export des factures d'une période (fichier tableur et documents) ; pas d'accès comptable | FR-063 (*(0.4.1)* ADR-020) |

## 4. Glossaire DDD

Le vocabulaire du brief §8 est repris. Les définitions changées en 0.3 sont marquées *(0.3)*.

| Terme | Définition |
|---|---|
| **Professionnel** | La personne qui utilise le service pour ses propres devis et factures. |
| **Compte** | Ce qui permet au professionnel de s'identifier, par son adresse électronique et un mot de passe, et de retrouver ses données en ligne. Un compte est une seule personne. D'abord **en attente**, puis **actif** une fois l'adresse confirmée (O3) ; peut être **fermé** *(0.3, FR-009)*, définitivement : un compte fermé ne se rouvre pas *(0.4, ADR-017)*. |
| **Confirmation de l'adresse** | Le professionnel ouvre le lien reçu à l'adresse qu'il a donnée ; c'est là qu'il choisit son mot de passe. |
| **Entreprise** | L'identité du professionnel telle qu'elle figure sur ses documents. Un compte décrit une seule entreprise. *(0.3)* Elle a un **pays**, qui est celui de son profil, et un **régime**. |
| **Profil d'un pays** *(0.3)* | Fichier versionné du dépôt qui porte toutes les valeurs propres à un pays (P1 à P14), chacune datée, sourcée, avec sa confiance. *(0.4)* Il a une **part d'exploitation**, fichier distinct hors du cœur homologable (E1) : ADR-016, point 3. Ce n'est pas une saisie de l'utilisateur. Un profil publié ne se réécrit pas : il reçoit une **révision**. |
| **Garantie du socle** *(0.3)* | Règle qui vaut dans tous les pays instruits (G1 à G8). |
| **Défaut du socle** *(0.3)* | Standard de l'industrie appliqué là où le droit du pays se tait ou ne départage pas (aujourd'hui : l'arrondi). Nommé comme tel dans l'instantané. |
| **Valeur non renseignée** *(0.3)* | Valeur que le profil porte « non renseignée, à valider ». Ce n'est ni zéro ni vide : elle ne se calcule pas et ne s'affiche sur aucun document émis (G7). |
| **Régime** *(0.3)* | Situation fiscale déclarée par le professionnel, parmi celles de son profil (P3). Le service ne la déduit jamais. Un régime facture ou non la taxe sur la valeur ajoutée, et peut porter des **interdictions**. |
| **Interdiction** *(0.3)* | Ce que le document d'un régime ne peut pas porter, d'après le profil (P3). Ce qu'un profil interdit ne s'émet pas (G8). |
| **Déclaration de l'émetteur** *(0.3)* | Ce que le professionnel déclare de lui-même et qui déclenche un prélèvement (P5). |
| **Qualité du client** *(0.3)* | Ce que le professionnel déclare d'un client et qui déclenche une retenue (P6). |
| **Client** | La personne ou l'entreprise à qui le professionnel adresse un devis ou une facture. De type *particulier* ou *entreprise*. Le client n'a pas de compte ; il agit dans le service par le lien d'acceptation d'un devis. |
| **Fiche client** | Ce que le professionnel a enregistré sur un client. Elle peut changer dans le temps. *(0.4)* Elle peut être **archivée** (FR-027). |
| **Devis** | Proposition faite à un client, avec une date de validité éventuelle. Tant qu'il est en brouillon, un devis peut ne pas encore avoir de client. Le devis est **hors certification** (ADR-016, point 6). |
| **À rattacher** | Se dit d'un brouillon de devis qui n'a pas encore de client. État visible dans les listes. |
| **Facture** | Document qui demande le paiement d'une vente ou d'une prestation. |
| **Facture d'acompte** *(0.3)* | Facture qui demande une part du prix avant la livraison ou la fin de la prestation. Offerte seulement si le profil la déclare (P7). |
| **Avoir** *(0.3)* | Document émis, rattaché à une facture, qui la corrige en tout ou en partie. **Seul moyen** de corriger ou d'annuler une facture émise (G2). |
| **Registre des avoirs** *(0.3)* | Lecture, tirée des avoirs émis, que le profil peut exiger (P13). |
| **Ligne** | Un élément d'un devis ou d'une facture : désignation, quantité, unité, prix unitaire, remise éventuelle, **traitement de taxe**, et **nature de l'opération** quand le profil en a besoin. |
| **Quantité** *(0.3)* | Nombre exact, jamais arrondi, **strictement positif**. |
| **Montant** *(0.3)* | Nombre entier d'unités mineures de la monnaie du profil. Le nombre de décimales est lu du profil, jamais supposé. Jamais de nombre à virgule flottante. |
| **Traitement de taxe** *(0.3)* | Ce qui dit comment une ligne est traitée au regard de la taxe sur la valeur ajoutée, choisi parmi ceux que le profil propose pour le régime de l'émetteur (P4). Un cas « non renseigné » ne se confond avec aucun autre. |
| **Prélèvement** *(0.3)* | Somme autre que la taxe sur la valeur ajoutée que le profil peut déclarer (P9), de l'une de trois natures : **ajouté au dû à l'émission** ; **retenu par le client au paiement** ; **droit sur l'encaissement**, né d'un paiement enregistré. Un prélèvement est « actif » ou « déclaré, inactif ». |
| **Total hors taxe, total toutes taxes** *(0.3)* | Étapes de la chaîne de calcul du socle (ADR-016, point 4). Le prix unitaire saisi s'entend hors taxe. |
| **Total dû** *(0.3)* | Ce que le document appelle le montant dû par le client : total toutes taxes plus les prélèvements ajoutés au dû. |
| **Net à payer attendu** *(0.3)* | Total dû moins les retenues que le client fera au paiement. **Champ distinct**, absent quand aucune retenue ne s'applique. |
| **Brouillon** | Document en préparation : pas de numéro, modifiable, supprimable. *(0.3)* Ses montants sont calculés par le service, à titre indicatif, avec les valeurs du jour ; ils se recalculent à l'émission. |
| **En attente sur l'appareil**, ou **pas encore en ligne** | Se dit d'un nouveau brouillon de devis ou d'une nouvelle fiche client préparés quand le réseau manque. |
| **Hors réseau** | État du service quand l'appareil n'a pas de connexion : il s'ouvre, le dit, permet de préparer du nouveau, ne montre rien de ce qui est en ligne et **ne calcule aucun montant** *(0.3)*. |
| **Deux versions** | Quand une même donnée a été modifiée ailleurs pendant une saisie, le service montre les deux versions entières ; le professionnel choisit (N2). |
| **Émission** | Le moment où un document devient officiel : *envoi* pour un devis, *émission* pour une facture, une facture d'acompte ou un avoir. Il reçoit sa référence, son instantané, et son contenu est figé (G1). |
| **Numéro** *(0.3)* | Référence unique, chronologique et continue par émetteur (G3), attribuée à l'émission, jamais avant. Qui l'attribue, l'échelle, les séries et la forme viennent du profil (P8). |
| **Instantané** *(0.3)* | Tout ce qu'il faut pour relire un document émis sans rien relire ailleurs (G4) : le profil (code, révision, empreinte), la version du cœur de facturation, les valeurs résolues qui ont servi, l'identité de l'émetteur et du client à cet instant avec leurs déclarations et qualités, les lignes, tous les montants. L'affichage, le fichier et l'export ne lisent que lui. |
| **Dispositif d'émission certifiée** *(0.3)* | Ce que l'administration d'un pays impose pour certifier une facture (P12). Trois états : « sans objet », « **requis, non raccordé** », « raccordé ». |
| **États d'un devis** | Brouillon, envoyé, accepté, refusé, expiré, converti, annulé *(défaut Q16)*. |
| **États d'une facture** *(0.3)* | Brouillon, émise, envoyée. **Annulée** se dit d'une facture dont les avoirs couvrent tout le montant (G2) : c'est un état **déduit**, la facture elle-même ne change pas. |
| **Remise au client** | Le fait de faire parvenir un document émis à son client, par quatre voies : papier imprimé, fichier envoyé par le professionnel, courriel du service (*(0.4)* le fichier y est joint, FR-043), lien (d'acceptation pour un devis, FR-044 ; de consultation pour une facture, FR-045). |
| **Prestation habituelle** *(0.4)* | Ligne type que le professionnel enregistre une fois pour la reprendre dans ses brouillons (FR-081). Ce n'est pas un document. |
| **Lien d'acceptation** | Adresse remise au client, où il consulte un devis envoyé et y répond, sans compte, après avoir saisi un **code** reçu par courriel (N3). |
| **Acceptation**, **refus** | Passage d'un devis envoyé à l'état accepté ou refusé, par le client (lien et code) ou noté par le professionnel. |
| **Paiement** (ou encaissement) | Somme reçue pour une facture, à une date, avec un **moyen** (liste du profil) et une note éventuelle. Une facture peut en recevoir plusieurs. Un paiement enregistré ne se modifie pas ; une erreur se contre-passe. |
| **État de paiement** *(0.3)* | Non payée, payée en partie, payée. Jamais saisi : déduit des paiements enregistrés et du net à payer attendu de l'instantané (défaut de produit, ADR-016 point 2). |
| **Conversion** | Création d'un brouillon de facture à partir d'un devis accepté, en reprenant ses lignes. |
| **Identifiants** *(0.3)* | Numéros d'immatriculation et autres références de l'émetteur et du client. Leurs types, leur caractère obligatoire et les documents qui les portent viennent du profil (P5, P6) ; le PRD n'en nomme aucun. |
| **Mentions** *(0.3)* | Textes qu'un document doit ou peut porter, par type de document et par régime, dans l'ordre du profil (P7). |

**Persona sorti de la première version** : « la personne qui établit les documents dans une TPE ou une PME, à plusieurs » (brief §6). Un compte est une seule personne.

## 5. Bounded contexts → modules

| Module | Ce qu'il couvre | Origine |
|---|---|---|
| **Comptes et accès** | Créer un compte et confirmer son adresse, s'identifier, retrouver l'accès, changer son mot de passe, garantir que chacun ne voit que ses données, choisir entre deux versions d'une donnée, récupérer ses données, **fermer son compte** | Brief §9 ; registre O3, N2, Q9, Q14 |
| **Entreprise** | Identité, coordonnées, **pays et régime**, identifiants, déclarations, forme des numéros | Brief §9 ; ADR-016 |
| **Clients** | Le fichier clients, ses identifiants et qualités, y compris une nouvelle fiche notée sans réseau ; *(0.4)* recherche, création depuis le devis, archivage ou suppression | Brief §9 ; registre N1, N6, N7 ; ADR-016 |
| **Devis** | Brouillon (y compris préparé sans réseau, sans client, puis rattaché), prix, traitements, totaux, envoi, réponse du client | Brief §9 ; registre N1, O1 |
| **Facturation et encaissements** | Conversion, factures, factures d'acompte, avoirs et leur registre, paiements, état de paiement | Brief §9 ; ADR-016 |
| **Remise des documents** | Les quatre voies de remise ; le lien d'acceptation | Ajout du PM, né de Q5 |
| **Suivi d'activité** | Lecture des autres modules | Brief §9 |
| **Conformité au profil du pays** *(0.3)* | Ce que tout document émis doit tenir quel que soit son type : interdictions du profil, prélèvements et net à payer, avertissement de non-certification | Mandat ; ADR-016. Transversal aux modules Devis et Facturation ; l'architecture le range dans les modules `profil`, `emission` et `facturation` du cœur homologable |

## 6. Exigences fonctionnelles

### Module : Comptes et accès

#### FR-001 — Créer son compte · `[FABRICABLE]` · story 1.1
- **En tant que** professionnel **je veux** créer mon compte en donnant mon adresse électronique, puis en choisissant mon mot de passe depuis le lien que je reçois **afin de** garder mes données en ligne, à une adresse qui est bien la mienne.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je n'ai pas de compte `Quand` je donne mon adresse électronique `Alors` l'écran répond la même phrase quelle que soit l'adresse (« si cette adresse peut recevoir un compte, un message vient de partir ») et un message portant un lien à usage unique part vers cette adresse.
  - `Étant donné` ce lien, encore valable `Quand` je l'ouvre et que je choisis un mot de passe accepté `Alors` mon compte devient actif, il est vide, je suis connecté et j'arrive sur l'accueil.
  - `Étant donné` une adresse qui a déjà un compte `Quand` quelqu'un demande une inscription avec elle `Alors` l'écran répond la même phrase, aucun second compte n'est créé, et le message reçu dit qu'un compte existe et propose « mot de passe oublié ».
  - `Étant donné` un compte dont le lien n'a pas été suivi `Quand` on tente de se connecter avec son adresse `Alors` rien n'est accessible ; `Quand` la durée de validité du lien est dépassée `Alors` ce compte en attente est effacé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — adresse donnée, lien reçu et ouvert, mot de passe choisi, accueil vide.
  - `@negative` — adresse mal formée ; champ vide ; lien inconnu, déjà utilisé ou périmé ; mot de passe refusé par la règle de solidité ; adresse déjà utilisée (aucun second compte).
  - `@edge` — même adresse écrite avec des majuscules ou des espaces autour ; deux demandes au même instant pour la même adresse (un seul compte en attente) ; adresse très longue ; lien ouvert sur un autre appareil que celui de la demande ; lien ouvert deux fois au même instant (une seule activation).
  - `@security` — la réponse de l'écran est la même que l'adresse ait un compte ou non ; un seul message par adresse et par période ; le mot de passe n'est jamais affiché ni renvoyé ; un compte en attente ne garde rien d'autre que son adresse ; les essais répétés sont freinés.
- **Capacité du Brief rattachée** : §7.5 ; registre Q2, Q6, O3.
- **Note** : la règle de solidité du mot de passe, la durée de validité du lien et la période du garde-fou sont des modalités techniques chiffrées par l'architecture (ADR-005). Sur une instance en ligne, personne ne peut s'inscrire tant que l'envoi de courriel n'est pas décidé (T3).

#### FR-002 — Se connecter, se déconnecter, retrouver ses données · `[FABRICABLE]` · story 1.2
- **En tant que** professionnel **je veux** me connecter depuis n'importe quel appareil **afin de** retrouver mes clients et mes documents tels que je les ai laissés.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un compte avec des clients et des brouillons `Quand` je me connecte depuis un autre appareil `Alors` je retrouve les mêmes clients et les mêmes brouillons.
  - `Étant donné` que je suis connecté `Quand` je me déconnecte `Alors` plus aucune de mes données n'est consultable sur cet appareil sans me reconnecter.
  - `Étant donné` que je ne suis pas connecté `Quand` j'ouvre une page protégée `Alors` je suis renvoyé à la connexion.
  - `Étant donné` la page « Mon compte » `Quand` je l'ouvre `Alors` j'y vois l'adresse de mon compte et de quoi me déconnecter.
  - `Étant donné` une session ouverte `Quand` je l'utilise au moins une fois pendant sa durée `Alors` elle reste ouverte, sa durée repartant de cet usage (défaut O9 : durée glissante, révocable).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — connexion réussie, données retrouvées ; déconnexion.
  - `@negative` — mauvais mot de passe ; adresse inconnue ; champs vides.
  - `@edge` — connexion sur deux appareils à la fois ; session expirée pendant une saisie ; retour du réseau après une coupure.
  - `@security` — même message que l'adresse soit inconnue ou le mot de passe faux ; essais répétés freinés ; une page protégée ouverte sans connexion renvoie à la connexion ; après déconnexion, le retour en arrière du navigateur ne montre rien.
- **Capacité du Brief rattachée** : §7.5 ; registre « service en ligne avec comptes », T2 ; défaut O9.
- **Second facteur (T2)** : absent en première version, **écart assumé et tracé** (ADR-014), réexamen au passage aux données réelles et au plus tard à la date proposée par l'architecture.
- **Durée de session** : défaut annoncé O9 (30 jours glissants, révocable), chiffré par l'architecture ; c'est un réglage, pas une valeur en dur.

#### FR-003 — Retrouver l'accès quand on a oublié son mot de passe · `[FABRICABLE]` · story 1.3
- **En tant que** professionnel **je veux** choisir un nouveau mot de passe grâce à mon adresse électronique **afin de** ne pas perdre l'accès à mes données.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un compte existant `Quand` je demande à changer de mot de passe et que je suis le lien reçu à mon adresse confirmée `Alors` je choisis un nouveau mot de passe, l'ancien ne fonctionne plus et mes autres sessions sont fermées.
  - `Étant donné` une adresse sans compte `Quand` on fait la même demande `Alors` l'écran répond la même phrase et aucun message ne part.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — demande, message reçu, nouveau mot de passe, connexion.
  - `@negative` — adresse sans compte ; nouveau mot de passe refusé par la règle de solidité.
  - `@edge` — deux demandes de suite (seule la dernière vaut) ; message utilisé après son délai ; message utilisé deux fois.
  - `@security` — la réponse est la même que l'adresse ait un compte ou non ; le message ne sert qu'une fois et pour un temps limité ; les demandes répétées sont freinées.
- **Capacité du Brief rattachée** : §7.5 ; registre O3 ; **défaut N9** (par un lien envoyé à l'adresse confirmée).

#### FR-004 — Chacun ne voit que ses données · `[FABRICABLE]` · stories S0.9, 1.4
- **En tant que** professionnel **je veux** être le seul à voir et à modifier mes clients et mes documents **afin de** confier mes données au service.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` deux professionnels A et B, chacun avec ses clients et ses brouillons `Quand` A consulte ses listes `Alors` il n'y voit rien de B.
  - `Étant donné` que A connaît l'adresse d'une fiche de B `Quand` A tente de l'ouvrir, de la modifier ou de la supprimer `Alors` le service répond comme si elle n'existait pas et rien n'est changé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — A ne voit que ses données dans chaque liste et chaque fiche.
  - `@negative` — A demande une fiche de B par son adresse directe : refus.
  - `@edge` — A et B ont un client du même nom ; B vient de créer une fiche ; A a un compte vide.
  - `@security` — tentative de lecture, de modification et de suppression des données d'un autre par tous les points d'échange du service ; tentative de rattacher un brouillon de A à un client de B ; *(0.3)* tentative d'émettre un avoir sur la facture d'un autre, d'enregistrer un paiement sur la facture d'un autre, de lire le registre des avoirs d'un autre.
- **Capacité du Brief rattachée** : §7.5 ; invariant I11 ; registre Q2.
- **Note** : cette exigence s'applique à chaque module présent et futur, et se vérifie à nouveau à chaque nouvelle sorte de donnée : documents émis, paiements, avoirs compris.

#### FR-005 — Récupérer une copie structurée de ses données · `[FABRICABLE]` · story 1.5 · *réécrite en 0.3, format fixé en 0.4 (ADR-018)*
- **En tant que** professionnel **je veux** télécharger une copie complète de mes données, dans un format qu'un autre logiciel peut relire **afin de** les garder par-devers moi et de pouvoir les emporter ailleurs.
- **Ce que contient la copie** : l'identité de l'entreprise (pays, régime, déclarations, identifiants compris), les fiches clients (identifiants et qualités compris), les brouillons, et chaque document émis **tel que son instantané le porte** (lignes, montants, valeurs du profil qui ont servi, références), avec ses paiements et, pour chaque document émis, son fichier présentable (FR-040).
- **Format** *(0.4)* : celui de l'**ADR-018**. Une **archive ZIP** unique qui contient un texte « lisez-moi », les **données structurées** dans un seul fichier, leur **description** (schéma produit par le programme et vérifié comme le contrat, jamais écrite à la main), le **fichier présentable** de chaque document émis, et un **manifeste** écrit en dernier, qui marque la copie complète. Les règles de forme sont celles du contrat (§ 9bis) : un montant est un entier d'unités mineures avec sa monnaie et ses décimales ; régimes, traitements, identifiants et qualités par leur clé du profil ; aucune liste fermée propre à un pays.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un compte avec des données `Quand` je demande ma copie depuis « Mon compte » `Alors` je reçois un fichier qui contient toutes les sortes de données ci-dessus, chacune dans une **structure décrite et lisible par un programme** (pas seulement des fichiers à lire à l'œil), dans le format de l'ADR-018.
  - `Étant donné` un document émis `Quand` je le retrouve dans la copie `Alors` ses montants et ses mentions sont ceux de son instantané, au chiffre près, et non recalculés.
  - `Étant donné` deux professionnels `Quand` l'un récupère ses données `Alors` la copie ne contient rien de l'autre.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — copie d'un compte fourni (clients, brouillons, devis émis, factures, avoir, paiements), relue par un programme d'essai qui retrouve chaque élément.
  - `@negative` — demande sans session : refusée ; réseau coupé pendant le téléchargement : rien de partiel n'est présenté comme complet (une archive sans manifeste, ou dont le manifeste ne correspond pas, est incomplète : ADR-018, point 5).
  - `@edge` — compte vide (copie valide, vide) ; compte très fourni ; document émis avec une valeur « non renseignée » au profil (absente de la copie comme du document, G7) ; brouillon « à rattacher ».
  - `@security` — la copie ne contient que les données du compte ; elle n'est accessible qu'à son propriétaire connecté ; aucune empreinte de mot de passe ni aucun secret de session dans la copie.
- **Fondement** : G4 (la copie lit l'instantané) ; G7.
- **Capacité du Brief rattachée** : §7.11 ; **défaut Q9** (téléchargement d'une copie complète, pas de rechargement) ; portabilité dans un format électronique structuré (ADR-016, point 12 ; compl. 4.1).
- **Hors de cette exigence** : recharger une copie (défaut Q9) ; l'export d'une période pour son comptable (défaut Q12 : FR-063). *(0.4)* Le format est fixé par l'**ADR-018** ; la même forme sert aux documents conservés d'un compte fermé (FR-009, story 8.2).

#### FR-006 — Changer son mot de passe · `[FABRICABLE]` · story 1.3 (critère « en changer »)
- **En tant que** professionnel connecté **je veux** changer mon mot de passe depuis « Mon compte » **afin de** le remplacer quand je le veux, sans passer par « mot de passe oublié ».
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je suis connecté `Quand` je change mon mot de passe depuis « Mon compte » en donnant l'actuel `Alors` le nouveau remplace l'ancien et mes autres sessions sont fermées (défaut annoncé).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — mot de passe actuel juste, nouveau accepté : le nouveau fonctionne, l'ancien non.
  - `@negative` — mot de passe actuel faux ; nouveau refusé par la règle de solidité ; champ vide.
  - `@edge` — nouveau identique à l'actuel ; changement fait alors qu'une autre session est ouverte sur un autre appareil (elle est fermée).
  - `@security` — impossible de changer sans donner l'actuel ; le mot de passe n'est jamais affiché ni renvoyé ; essais répétés freinés ; on ne change que le mot de passe de son propre compte.
- **Capacité du Brief rattachée** : §7.5 ; défaut annoncé « changer son mot de passe ».

#### FR-007 — Choisir entre deux versions quand une donnée a changé ailleurs · `[FABRICABLE]` · story S1
- **En tant que** professionnel **je veux** voir ma version et celle qui est en ligne quand une donnée a été modifiée sur un autre appareil, et garder celle que je veux **afin que** rien ne soit jamais écrasé à mon insu.
- **Données concernées** : l'identité de l'entreprise (FR-010, FR-011), une fiche client (FR-022, FR-023), un brouillon de devis ou de facture (FR-031, FR-051).
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une de ces données, modifiée ailleurs pendant ma saisie `Quand` j'enregistre `Alors` rien n'est écrasé, ma saisie n'est pas perdue, et l'écran me montre les deux versions entières : la mienne et celle en ligne.
  - `Étant donné` les deux versions `Quand` je garde la mienne `Alors` elle devient la version en ligne.
  - `Étant donné` les deux versions `Quand` je garde celle en ligne `Alors` ma saisie est abandonnée et rien ne change en ligne.
  - `Étant donné` une donnée supprimée ailleurs pendant ma saisie `Quand` j'enregistre `Alors` je le vois, et je choisis de la recréer ou d'abandonner.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — deux appareils, même fiche client modifiée : les deux versions sont montrées, je garde la mienne ; puis le même cas où je garde celle en ligne.
  - `@negative` — enregistrement sur une donnée changée ailleurs : refusé tant que je n'ai pas choisi ; choix abandonné en cours : rien ne change.
  - `@edge` — la donnée change une troisième fois pendant que je choisis (le choix est proposé à nouveau) ; donnée supprimée ailleurs ; les deux versions sont identiques ; chacune des sortes de données.
  - `@security` — les deux versions montrées sont celles de mon compte et de lui seul.
- **Capacité du Brief rattachée** : §7.5 ; registre N2.
- **Hors de cette exigence** : fusionner champ par champ (ADR-009). Un document émis n'est jamais concerné : il ne se modifie pas (G1).

#### FR-008 — Se déconnecter alors qu'un élément n'est pas encore en ligne · `[FABRICABLE]` · story 4.10 · *réécrite en 0.3*
- **En tant que** professionnel **je veux** savoir ce que devient un brouillon de devis ou une fiche client resté en attente sur mon appareil quand je me déconnecte **afin de** ne rien perdre sans le savoir, et de ne rien laisser à la personne qui prendrait le téléphone après moi.
- **Critères d'acceptation (Gherkin)** (défaut O2) :
  - `Étant donné` au moins un élément « pas encore en ligne » `Quand` je demande à me déconnecter `Alors` le service me dit combien d'éléments ne sont pas encore en ligne et me propose d'attendre leur envoi.
  - `Étant donné` cet avertissement `Quand` je choisis d'attendre et que le réseau est là `Alors` les éléments s'envoient, puis je suis déconnecté.
  - `Étant donné` cet avertissement `Quand` je confirme la déconnexion `Alors` les éléments en attente sont **effacés de l'appareil**, et rien ne reste consultable après la déconnexion.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — j'attends l'envoi, puis je suis déconnecté ; je confirme, et l'appareil ne garde rien.
  - `@negative` — j'abandonne la déconnexion : je reste connecté, rien n'est effacé.
  - `@edge` — plusieurs éléments en attente ; déconnexion demandée sans réseau (attendre n'est pas possible : seul le choix « confirmer » ou « rester » est proposé) ; un élément qui part pendant que l'avertissement est affiché.
  - `@security` — un élément en attente n'est jamais lisible par le compte suivant sur le même appareil ; après confirmation, aucune trace de l'élément dans le stockage de l'appareil.
- **Capacité du Brief rattachée** : §7.4, §7.5 ; registre Q4, N1 ; **défaut O2**.
- **Note** : FR-002 (« plus rien n'est consultable après la déconnexion ») reste vraie sans exception.

#### FR-009 — Fermer son compte ; les documents émis restent conservés, puis s'effacent à l'échéance · `[FABRICABLE]` · stories S0.19 (structure de la conservation), 1.6, 1.7, 8.2 · *ajoutée en 0.3, complétée en 0.4 (ADR-017)*
- **En tant que** professionnel **je veux** fermer mon compte et repartir avec une copie de mes données **afin de** cesser d'utiliser le service, sans que mes documents émis disparaissent avant la durée que la loi de mon pays impose.
- **Ce qui fait foi** *(0.4)* : l'**ADR-017**. Ce PRD n'en recopie pas le mécanisme (états du compte, sort de chaque donnée, déclencheurs de la base, tâche d'effacement) ; il en garde ce que le professionnel voit et ce qui reste à décider. Un compte fermé **ne se rouvre pas** (point 1). Un compte **sans document émis** n'a rien à conserver : tout est effacé à la fermeture, sa ligne de compte comprise (point 2).
- **Trois défauts réversibles** *(0.4, ADR-017)*, qui s'appliquent en attendant une réponse humaine et ne retiennent pas la fabrication ; chacun est une question ouverte (§ 12) :
  - **R17 — l'adresse électronique d'un compte fermé** est gardée jusqu'à l'effacement du dernier document conservé, **pour deux usages seulement** : prévenir le titulaire d'une violation qui toucherait ses documents (NF-16) et lui remettre ses documents conservés ; rien d'autre (point 3). Elle ne permet ni de se connecter ni de bloquer une réinscription.
  - **R18 — qui peut demander les documents d'un compte fermé** : le **titulaire seul**, et la remise se fait **à l'adresse gardée, nulle part ailleurs** ; toute autre demande (administration fiscale, autorité judiciaire, ayant droit, liquidateur) n'a pas de défaut : l'éditeur décide au cas par cas, par écrit, et l'extraction est tracée (point 7 ; story 8.2).
  - **R19 — point de départ de la conservation, et comptes actifs** : la plus tardive des dates entre l'émission du document, son dernier paiement et l'émission du dernier document qui le cite ; un document n'est donc jamais effacé avant ceux qui le citent. Un compte **actif** garde ses documents émis tant qu'il est actif, même au-delà de l'échéance (points 5 et 8).
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je suis connecté `Quand` je demande la fermeture de mon compte depuis « Mon compte » `Alors` le service me dit ce qui sera effacé, ce qui sera gardé (mes documents émis, et mon adresse pour les deux seuls usages de R17) et pour combien de temps (durée du profil, P11), et me propose ma copie (FR-005) avant de confirmer.
  - `Étant donné` ma demande de fermeture `Quand` je la confirme `Alors` je dois **ressaisir mon mot de passe actuel** : c'est la confirmation explicite (ADR-017, point 1) ; sans lui, ou avec un mot de passe faux, rien ne change.
  - `Étant donné` ma confirmation `Quand` la fermeture est faite `Alors` toutes mes sessions sont fermées, je ne peux plus me connecter, et mes données qui ne sont pas des documents émis (brouillons, fiches clients, identité modifiable, messages encore en attente, liens) sont effacées, en une seule fois : la fermeture réussit en entier ou ne change rien.
  - `Étant donné` un compte fermé `Quand` on cherche ses documents émis (instantanés, paiements, avoirs, traces de remise et de réponse) `Alors` ils existent toujours, inchangés, jusqu'à leur **échéance de conservation**, que le service calcule à la fermeture d'après la durée P11 du profil et le point de départ de R19, et qui ne recule jamais (ADR-017, point 5).
  - `Étant donné` un document d'un compte fermé dont l'échéance est passée `Quand` la tâche d'effacement passe, et qu'elle est allumée `Alors` il est effacé **par ce seul chemin**, **le lendemain** de son échéance au plus tôt, après les données qui s'y rattachent et les documents qui le citent, et l'effacement laisse une trace sans contenu ni donnée personnelle (ADR-017, points 4 et 6).
  - `Étant donné` un profil dont la durée de conservation est « non renseignée » `Quand` un compte de ce pays est fermé `Alors` aucun document émis n'est effacé (G5, G7 : l'effacement avant l'échéance est impossible, et une échéance inconnue ne se calcule pas).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fermeture d'un compte fourni : copie reçue, mot de passe ressaisi, sessions fermées, brouillons et fiches effacés, documents émis gardés, échéances écrites ; à l'échéance simulée (données antidatées), tâche allumée : effacés, trace d'effacement présente.
  - `@negative` — fermeture non confirmée, ou mot de passe actuel faux : rien ne change ; fermeture demandée sans session : refusée ; tentative de connexion après fermeture : même réponse qu'une adresse inconnue ; effacement demandé pour un compte actif, ou avant le lendemain de l'échéance : refusé par la base.
  - `@edge` — compte sans aucun document émis (tout est effacé, compte compris) ; compte fermé la veille de l'échéance d'un document ancien ; document cité par un avoir plus récent (il attend l'échéance de l'avoir) ; révision du profil qui allonge la durée après la fermeture (échéance repoussée) ou la raccourcit (échéance gardée) ; tâche d'effacement éteinte (rien n'est effacé, les échéances sont écrites) ; même adresse réinscrite après la fermeture (compte neuf et vide ; les documents conservés ne lui sont pas rendus : **proposition du PM, à valider**, gardée par l'ADR-017).
  - `@security` — les documents conservés d'un compte fermé ne sont lisibles par aucun autre compte, ni par le compte neuf de la même adresse ; aucun chemin du produit ne permet de les effacer avant l'échéance ; un document conservé ne se modifie jamais (G1), pas même pendant l'effacement ; l'adresse gardée ne sert à aucun autre message que les deux usages de R17 ; l'inscription répond la même chose qu'un compte fermé ait existé ou non.
- **Fondement** : G1, G5, G7 ; P11, P14 (date calendaire de l'échéance) ; ADR-017.
- **Capacité du Brief rattachée** : question Q14 du brief ; **défaut Q14** (« les documents émis sont gardés pendant la durée légale de conservation du profil du pays, puis effacés ; le professionnel en reçoit une copie »).
- **Point irréversible** *(0.4)* : la tâche d'effacement est **éteinte par défaut**. L'allumer sur une instance qui porte de vraies données est un **arbitrage humain** (ADR-017, point 6 ; story 1.7).
- **Ce qui reste ouvert** : R17, R18, R19 (au juriste, et au comptable pour R19), avec leurs défauts ci-dessus. Le **lieu** de conservation est la pièce C2 (question R3). Un document effacé survit dans les sauvegardes jusqu'à leur rotation, dont la durée se fixe avec la cible (NF-06) et se dit dans les textes d'information.

### Module : Entreprise

#### FR-010 — Décrire l'identité de son entreprise · `[FABRICABLE]` · stories 2.1 (identité) et S4 (logo)
- **En tant que** professionnel **je veux** enregistrer une fois le nom, la forme, l'activité, l'adresse, la ville, le téléphone, l'adresse électronique et le logo de mon entreprise **afin de** ne jamais les ressaisir sur mes documents.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un compte neuf `Quand` j'enregistre le nom de mon entreprise et ses coordonnées `Alors` je les retrouve à ma prochaine connexion, sur tout appareil.
  - `Étant donné` une identité enregistrée `Quand` je la modifie `Alors` la nouvelle version remplace l'ancienne pour mes prochains documents, et les documents déjà émis ne changent pas (G1, G4).
  - `Étant donné` une identité ouverte sur deux appareils `Quand` j'enregistre sur le second après avoir enregistré sur le premier `Alors` rien n'est écrasé, je suis prévenu et ma saisie n'est pas perdue (N2 ; FR-007).
  - `Étant donné` « Mon entreprise » `Quand` je dépose une image acceptée comme logo `Alors` je la vois sur la page et je la retrouve sur tout appareil ; `Quand` je la remplace ou la retire `Alors` l'ancienne n'est plus montrée.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — saisie complète ; modification.
  - `@negative` — nom d'entreprise vide ; adresse électronique mal formée ; logo qui n'est pas une image ou trop lourd.
  - `@edge` — seul le nom est rempli ; textes très longs ; caractères accentués ; logo remplacé puis retiré.
  - `@security` — texte piégé dans un champ affiché tel quel, sans effet ; fichier déguisé en image refusé ; identité visible et modifiable par son seul propriétaire.
- **Capacité du Brief rattachée** : §7.3.
- **Hors de cette exigence** : pays, régime, déclarations, identifiants (FR-011), forme des numéros (FR-012).
- **Pays** *(0.3)* : le pays de l'entreprise est **celui de son profil**, choisi en FR-011 ; il n'est plus saisi ici comme un texte libre. Au Scrum Master de dire si la story 2.1 garde un champ « pays » d'adresse en attendant 2.2.
- **Forme et activité** : de l'identité, pas des mentions (défaut annoncé H6).

#### FR-011 — Choisir son pays et son régime, déclarer ses identifiants · `[FABRICABLE]` · stories 2.2 (pays, régime, déclarations), 2.4 (identifiants), 4.7 (pays refusé après un premier document, régime du jour) · *resserrée en 0.3*
- **En tant que** professionnel **je veux** choisir mon pays et mon régime parmi ceux que le service connaît, faire mes déclarations et enregistrer une fois mes identifiants **afin que** mes documents portent ce que la règle de mon pays demande, sans que j'aie à la connaître.
- **Ce que le professionnel fait, et rien d'autre** : choisir son **pays** parmi les profils livrés ; choisir son **régime** parmi ceux du profil (P3, avec leurs noms et synonymes d'affichage) ; faire les **déclarations** que le profil prévoit (P5) ; saisir ses **identifiants**, dont la liste, le caractère obligatoire et les documents qui les portent viennent du profil (P5) ; saisir ses **références bancaires** quand le profil les demande pour son régime. **Il ne saisit aucun taux, aucune mention, aucune monnaie** : la monnaie est celle du profil (P1), lue et non choisie.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` « Mon entreprise » `Quand` je choisis mon pays `Alors` la liste ne propose que les profils livrés (jamais une fixture d'essai), et le service me montre ensuite les régimes, les déclarations et les identifiants de ce profil.
  - `Étant donné` un pays choisi `Quand` je choisis mon régime `Alors` seuls les régimes du profil sont proposés, sous leurs noms d'affichage, et le service ne déduit jamais mon régime d'autre chose.
  - `Étant donné` un identifiant que le profil déclare obligatoire sur un type de document `Quand` il est vide `Alors` l'enregistrement est permis, mais l'émission de ce type de document est refusée tant qu'il manque, avec le nom de l'identifiant (FR-036, FR-052).
  - `Étant donné` un identifiant dont le profil ne renseigne pas la forme `Quand` je le saisis `Alors` aucun contrôle de forme n'est fait (G7) ; `Quand` le profil en donne une `Alors` une saisie qui ne la respecte pas est refusée avec un message.
  - `Étant donné` un premier document émis `Quand` je tente de changer de pays `Alors` c'est refusé (**proposition de l'Architecte, question R6**) ; `Quand` je change de régime `Alors` le nouveau vaut pour les documents émis ensuite, et les documents déjà émis gardent le leur (G4).
  - `Étant donné` une valeur du profil « non renseignée » `Quand` « Mon entreprise » s'affiche `Alors` aucune zone ne la montre, ni vide, ni grisée (G7).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — pays, régime, déclarations, identifiants et références bancaires enregistrés ; le même parcours joué sur le profil du Niger et sur la fixture France (en essai seulement), avec les valeurs attendues de chaque profil.
  - `@negative` — régime qui n'est pas du profil ; déclaration que le profil ne prévoit pas ; type d'identifiant inconnu du profil ; identifiant de forme fausse quand le profil en donne une ; changement de pays après un document émis.
  - `@edge` — régime changé entre un brouillon et son émission (le document émis porte le régime du jour de l'émission) ; profil sans déclaration (rien à déclarer, rien d'affiché) ; identifiant facultatif laissé vide ; révision du profil qui ajoute un identifiant obligatoire.
  - `@security` — aucun taux, aucune monnaie et aucune mention ne peuvent être envoyés par l'écran (champ inconnu refusé) ; réglages visibles et modifiables par leur seul propriétaire ; aucune valeur propre à un pays dans l'écran (FIS1, lexical).
- **Fondement** : P1, P3, P5 ; G4, G7.
- **Capacité du Brief rattachée** : §7.3 ; invariants I9, I10 ; mandat ; ADR-016, point 9.

#### FR-012 — Voir, et régler si le profil le permet, la forme de ses numéros · `[FABRICABLE]` · story 2.3 · *resserrée en 0.3*
- **En tant que** professionnel **je veux** que mes devis, factures, factures d'acompte et avoirs portent des numéros conformes à la règle de mon pays **afin de** remettre des documents recevables.
- **Ce que le professionnel règle** : **seulement ce que le profil permet** (P8 : séries permises, masque, préfixes par type). Quand le profil ne permet aucun réglage, il n'y a rien à régler et l'écran ne montre aucun réglage. Qui attribue le numéro (le service ou un dispositif) et l'échelle viennent du profil, pas de l'utilisateur.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un profil qui ne permet aucun réglage `Quand` j'ouvre la zone « numérotation » `Alors` je vois comment mes documents seront numérotés, sans rien à régler.
  - `Étant donné` un profil qui permet un réglage `Quand` je le fais `Alors` il vaut pour les documents émis ensuite, et aucun document déjà émis ne change (G1).
  - `Étant donné` un réglage qui casserait la suite (remise à zéro, retour en arrière, doublon) `Quand` je l'enregistre `Alors` il est refusé, sauf si le profil le permet expressément (G3).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — lecture de la forme sur le profil du Niger ; réglage permis sur un profil d'essai qui en permet un.
  - `@negative` — réglage que le profil ne permet pas ; préfixe ou masque hors de ce que le profil autorise.
  - `@edge` — réglage changé entre deux émissions (la suite reste continue) ; passage d'une année à l'autre (la suite suit P8 ; au Niger, choix du socle en attendant R5).
  - `@security` — réglage modifiable par son seul propriétaire ; sans effet sur les documents déjà émis ; aucun numéro choisi par l'écran.
- **Fondement** : P8 ; G1, G3.
- **Capacité du Brief rattachée** : §7.3 ; invariants I1 à I3, I12.
- **Question ouverte** : R5 (une suite par type de document sans remise à zéro, proposée par le socle, ou une suite par exercice avec le millésime).

### Module : Clients

#### FR-020 — Ajouter un client · `[FABRICABLE]` · story 3.1
- **En tant que** professionnel **je veux** enregistrer un client une fois (nom, particulier ou entreprise, adresse, téléphone, adresse électronique, notes) **afin de** ne plus ressaisir ses coordonnées à chaque document.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je suis connecté `Quand` j'enregistre un client avec au moins son nom et son type `Alors` sa fiche existe et il apparaît dans ma liste.
  - `Étant donné` un formulaire sans nom `Quand` j'enregistre `Alors` rien n'est créé et je suis prévenu que le nom est obligatoire.
  - `Étant donné` un enregistrement dont la réponse s'est perdue en route `Quand` l'écran le renvoie `Alors` il n'existe qu'une seule fiche.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — client particulier ; client entreprise ; fiche complète.
  - `@negative` — nom vide ou fait d'espaces ; adresse électronique mal formée.
  - `@edge` — seul le nom est rempli ; deux clients du même nom (deux fiches) ; textes très longs ; double appui sur « enregistrer » (une seule fiche).
  - `@security` — texte piégé dans un champ, sans effet à l'affichage ; la fiche appartient à celui qui la crée et à personne d'autre.
- **Capacité du Brief rattachée** : §7.2.
- **Note** *(0.3)* : le téléphone du client reste **facultatif** (ADR-016, point 12 : identifiant de portée générale au regard de la loi sur les données).
- **Hors de cette exigence** : identifiants et qualités du client (FR-023) ; la fiche notée sans réseau (FR-024).

#### FR-021 — Retrouver et consulter ses clients · `[FABRICABLE]` · story 3.2
- **En tant que** professionnel **je veux** voir la liste de mes clients et ouvrir une fiche **afin de** retrouver un client sans chercher dans mes papiers.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` plusieurs clients enregistrés `Quand` j'ouvre la liste `Alors` je les vois tous, rangés dans un ordre stable, lisibles sur un téléphone.
  - `Étant donné` une liste `Quand` j'ouvre un client `Alors` je vois toutes les informations de sa fiche.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste, puis fiche.
  - `@negative` — fiche demandée qui n'existe pas : message clair, pas d'erreur brute.
  - `@edge` — aucun client (un message invite à en créer un) ; plusieurs centaines de clients ; noms très longs.
  - `@security` — la liste ne contient que mes clients ; la fiche d'un autre est introuvable pour moi.
- **Capacité du Brief rattachée** : §7.2.

#### FR-022 — Modifier une fiche client · `[FABRICABLE]` · story 3.3
- **En tant que** professionnel **je veux** corriger ou compléter une fiche client **afin de** garder mon fichier à jour.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une fiche existante `Quand` je change le téléphone et que j'enregistre `Alors` la fiche montre le nouveau téléphone, et mes brouillons pour ce client montrent la fiche à jour.
  - `Étant donné` une fiche ouverte sur deux appareils `Quand` j'enregistre sur le second après avoir enregistré sur le premier `Alors` rien n'est écrasé, je suis prévenu et ma saisie n'est pas perdue (N2 ; FR-007).
  - `Étant donné` un document déjà émis pour ce client `Quand` je modifie la fiche `Alors` le document émis ne change pas (G1, G4).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — modification d'un ou de plusieurs champs.
  - `@negative` — nom effacé : refus, la fiche garde son ancien contenu.
  - `@edge` — abandon de la saisie ; aucun changement puis enregistrement ; la même fiche modifiée à deux endroits.
  - `@security` — impossible de modifier la fiche d'un autre ; texte piégé sans effet.
- **Capacité du Brief rattachée** : §7.2 ; invariant I7.

#### FR-023 — Renseigner les identifiants et les qualités d'un client · `[FABRICABLE]` · story 3.4 (et 4.11 : identifiant absent ; 4.7 : qualité retirée après l'émission ; S2 : fiche créée sans réseau) · *réécrite en 0.3*
- **En tant que** professionnel **je veux** enregistrer les identifiants d'un client et ses qualités, quand la règle de mon pays en demande **afin de** produire un document recevable et que les bons prélèvements s'appliquent.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une fiche client `Quand` je l'ouvre en modification `Alors` le service me propose les types d'identifiants que mon profil prévoit pour un client (P6), avec leur caractère obligatoire et les documents qui les portent, en distinguant particulier et entreprise quand le profil le fait.
  - `Étant donné` un identifiant facultatif laissé vide `Quand` un document est émis pour ce client `Alors` le document ne porte ni l'identifiant ni un emplacement vide.
  - `Étant donné` une qualité que le profil prévoit (par exemple une qualité qui déclenche une retenue, P6) `Quand` je la déclare sur la fiche `Alors` elle est gardée, et les documents émis ensuite pour ce client en tiennent compte (FR-071) ; elle n'est jamais déduite par le service.
  - `Étant donné` un prélèvement dont le profil fait dépendre le taux de la présence d'un identifiant du client (P9) `Quand` cet identifiant est absent `Alors` le calcul suit la valeur que le profil prévoit pour ce cas, et l'instantané garde ce qui a déclenché le choix.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — identifiants et qualité enregistrés, joués sur les deux profils avec leurs valeurs attendues.
  - `@negative` — type d'identifiant inconnu du profil ; qualité que le profil ne prévoit pas ; identifiant de forme fausse quand le profil en donne une.
  - `@edge` — client particulier sans identifiant ; qualité retirée après un document émis (le document émis ne change pas) ; fiche client créée sans réseau puis complétée en ligne.
  - `@security` — identifiants et qualités visibles et modifiables par le seul propriétaire de la fiche ; aucun nom d'identifiant d'un pays dans l'écran ni dans le contrat (FIS1).
- **Fondement** : P6, P9 ; G4, G7.
- **Capacité du Brief rattachée** : §7.2 ; brief §11 F3 ; ADR-016.

#### FR-024 — Créer une fiche client sans connexion · `[FABRICABLE]` · story S2
- **En tant que** professionnel **je veux** noter un nouveau client quand je n'ai pas de réseau **afin de** ne pas perdre ses coordonnées en attendant.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je me suis déjà connecté sur cet appareil et que le réseau manque `Quand` j'enregistre un nouveau client `Alors` sa fiche est gardée en attente sur l'appareil et je vois qu'elle n'est « pas encore en ligne ».
  - `Étant donné` une fiche en attente `Quand` le réseau revient `Alors` elle s'enregistre en ligne une seule fois et apparaît dans mes clients.
  - `Étant donné` une fiche et un brouillon de devis en attente `Quand` le réseau revient `Alors` chacun s'enregistre, dans n'importe quel ordre, et le brouillon reste « à rattacher ».
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fiche notée sans réseau, retrouvée en ligne au retour du réseau.
  - `@negative` — fiche sans nom (refusée dès la saisie) ; le service refuse la fiche au retour du réseau (elle reste sur l'appareil, je suis prévenu) ; appareil jamais connecté.
  - `@edge` — réseau qui coupe pendant l'envoi (pas de doublon) ; plusieurs fiches en attente ; fiche et brouillon en attente ensemble ; application fermée puis rouverte avant le retour du réseau ; déconnexion demandée avec une fiche en attente (FR-008).
  - `@security` — une fiche en attente n'est pas lisible par un autre compte ouvert ensuite sur le même appareil ; elle ne s'enregistre que sur le compte de son auteur.
- **Capacité du Brief rattachée** : §7.2 ; registre N1.
- **Hors de cette exigence** : identifiants et qualités du client sans réseau (ils se complètent en ligne, FR-023).

#### FR-025 — Chercher un client par son nom · `[FABRICABLE]` · stories 3.5, 3.7 (client archivé), 6.2 (brouillon de facture) · *ajoutée en 0.4, précisée en 0.5*
- **En tant que** professionnel **je veux** retrouver un client en tapant une partie de son nom **afin de** le choisir vite, même quand mon fichier est long.
- **Critères d'acceptation (Gherkin)** (défaut N6) :
  - `Étant donné` mes clients `Quand` je tape une partie d'un nom dans la liste des clients `Alors` seuls les clients dont le nom la contient sont montrés.
  - `Étant donné` un brouillon de devis ou de facture en ligne `Quand` je choisis son client `Alors` je peux chercher de la même façon.
  - `Étant donné` une recherche `Quand` elle ne trouve rien `Alors` l'écran le dit et propose de créer un client (FR-020, FR-026).
  - `Étant donné` une recherche `Quand` le nom est écrit avec ou sans accents, majuscules ou minuscules `Alors` le résultat est le même (**proposition du PM, à valider**).
  - *(0.5)* `Étant donné` une recherche `Quand` plus de 50 clients y répondent `Alors` 50 sont montrés, rangés par nom, et l'écran invite à affiner ; `Quand` le texte cherché est vide `Alors` la liste est entière, sans borne (FR-021) (**proposition du PM, à valider** ; borne de l'architecture v0.7, story 3.5).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — recherche par début de nom, par partie de nom ; choix du client trouvé dans un brouillon.
  - `@negative` — aucun résultat (message, proposition de création) ; recherche vide (toute la liste).
  - `@edge` — plusieurs centaines de clients (*(0.5)* 51 correspondances : 50 montrés, invitation à affiner) ; deux clients du même nom ; accents, majuscules, espaces autour ; client archivé (non proposé dans un brouillon, retrouvé dans la liste des archivés : FR-027).
  - `@security` — la recherche ne trouve que mes clients ; texte piégé sans effet ; recherches répétées sans dépassement.
- **Capacité du Brief rattachée** : §7.2 ; **défaut N6** ; registre Q3 (temps perdu).
- **Hors de cette exigence** : chercher sans réseau (N1 : rien de l'existant n'est montré hors réseau) ; chercher par un autre champ que le nom.

#### FR-026 — Créer un client depuis le devis · `[FABRICABLE]` · stories 3.6, 6.2 (brouillon de facture) · *ajoutée en 0.4*
- **En tant que** professionnel **je veux** créer un nouveau client sans quitter le brouillon de devis que je prépare **afin de** ne pas perdre ma saisie ni la refaire.
- **Critères d'acceptation (Gherkin)** (défaut N6) :
  - `Étant donné` un brouillon de devis ou de facture ouvert en ligne `Quand` je choisis « nouveau client », je remplis sa fiche et j'enregistre `Alors` la fiche est créée selon les règles de FR-020, et le brouillon est rattaché à ce client, sans que ma saisie du brouillon soit perdue.
  - `Étant donné` une fiche incomplète (sans nom) `Quand` j'enregistre `Alors` rien n'est créé, le brouillon reste tel qu'il était, et je suis prévenu.
  - `Étant donné` que j'abandonne la création `Quand` je reviens au brouillon `Alors` il est tel que je l'ai laissé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — client créé depuis un brouillon neuf ; depuis un brouillon « à rattacher ».
  - `@negative` — fiche sans nom ; adresse électronique mal formée ; abandon.
  - `@edge` — double appui sur « enregistrer » (une seule fiche, FR-020) ; client du même nom qu'un client existant (deux fiches) ; brouillon modifié ailleurs pendant la création (FR-007).
  - `@security` — la fiche appartient au créateur ; le brouillon ne peut être rattaché qu'à un client de son compte.
- **Capacité du Brief rattachée** : §7.2, §7.4 ; **défaut N6**.
- **Hors de cette exigence** : sans réseau, la fiche notée (FR-024) et le brouillon préparé (FR-032) restent séparés et se rattachent au retour (O1) : FR-026 ne vaut qu'en ligne.

#### FR-027 — Retirer un client : l'archiver ou le supprimer · `[FABRICABLE]` · stories S0.19 (colonne `client`), 3.7, 6.2 (brouillon de facture), 1.6 (fiche archivée effacée à la fermeture) · *ajoutée en 0.4*
- **En tant que** professionnel **je veux** retirer de mon fichier un client dont je n'ai plus besoin **afin de** garder une liste utile, sans rien perdre de ce qui doit rester.
- **Règle** (défaut N7) : un client **qui a des documents** s'**archive** ; un client **qui n'en a aucun** se **supprime**. **Proposition du PM, à valider** : « des documents » s'entend des documents émis **et** des brouillons, puisqu'un brouillon est un document en préparation (§ 4) ; le service choisit lui-même entre archiver et supprimer, et le dit.
- *(0.4.1)* **Mécanisme** (architecture v0.7, « Clients : chercher, retirer » ; **défaut de l'Architecte, à confirmer**) : **le service supprime** un client qui n'est cité par aucun document, brouillon compris, et **archive** un client cité ; il répond lequel des deux il a fait. L'appelant ne choisit pas : aucun appel ne permet de supprimer un client cité. Un client archivé est **en lecture seule** tant qu'il est archivé (défaut de l'Architecte, à confirmer : on le rétablit pour le modifier).
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un client sans aucun document `Quand` je le retire après confirmation `Alors` sa fiche est supprimée, avec ses identifiants et ses qualités, et il n'apparaît plus nulle part.
  - `Étant donné` un client qui a des documents `Quand` je le retire après confirmation `Alors` il est archivé : il n'est plus proposé pour un nouveau document, il sort de la liste courante, il reste lisible dans la liste des clients archivés, et ses documents ne changent pas (G1, G4).
  - *(0.4.1)* `Étant donné` un client archivé `Quand` je veux modifier sa fiche `Alors` le service le refuse et me propose de le rétablir d'abord (**défaut de l'Architecte, à confirmer**).
  - `Étant donné` un client archivé `Quand` je le rétablis `Alors` il redevient un client courant (**proposition du PM, à valider**).
  - `Étant donné` un brouillon dont le client vient d'être archivé `Quand` je l'ouvre `Alors` il garde son client et peut s'envoyer (**proposition du PM, à valider**).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — client sans document supprimé ; client avec un devis envoyé archivé, puis rétabli.
  - `@negative` — retrait non confirmé (rien ne change) ; client déjà supprimé ; tentative de supprimer, par un appel direct, un client qui a des documents (refusée : il s'archive).
  - `@edge` — client qui n'a qu'un brouillon (archivé) ; brouillon supprimé puis client retiré (supprimé) ; client modifié ailleurs pendant le retrait (FR-007) ; fiche créée sans réseau et pas encore en ligne (le retrait ne la concerne pas tant qu'elle n'est pas en ligne).
  - `@security` — impossible de retirer le client d'un autre ; une fiche supprimée ne laisse aucune donnée personnelle hors des instantanés des documents émis ; un document émis garde le client de son instantané.
- **Capacité du Brief rattachée** : §7.2 ; **défaut N7** ; données personnelles (ADR-016, point 12 : durée de garde des données des personnes).
- **À connaître** : l'identité du client figée dans l'instantané d'un document émis reste gardée selon FR-009 et G5, quel que soit le sort de la fiche. *(0.4.1)* Durée de garde d'une fiche archivée : **défaut** (architecture v0.7, question **R22**) : elle suit le compte, sans purge avant ; elle est effacée à la fermeture (FR-009 ; ADR-017, point 2). Les données de tiers qu'elle porte sont celles d'une fiche courante.

### Module : Devis

#### FR-030 — Préparer un brouillon de devis · `[FABRICABLE]` · story 4.1 · *réécrite en 0.3*
- **En tant que** professionnel **je veux** préparer un devis en choisissant un de mes clients, ou sans client pour le moment, et en listant ce que je propose **afin de** ne ressaisir ni le client ni mon identité.
- **Contenu du brouillon** : le client (choisi dans mon fichier, **ou aucun** : le brouillon est alors « à rattacher »), des lignes (désignation, quantité, unité ; le prix, la remise, le traitement de taxe et la nature de l'opération : FR-033, FR-034), une date de validité facultative, des notes, des conditions.
- **Règle de la ligne** (défaut annoncé « ligne de devis ») : **la désignation est obligatoire ; la quantité est strictement positive.** Zéro et négatif sont refusés.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` au moins un client enregistré `Quand` je choisis ce client, j'ajoute deux lignes avec désignation et quantité, et j'enregistre `Alors` le brouillon existe, à l'état « brouillon », avec le client et les deux lignes dans l'ordre saisi.
  - `Étant donné` que je suis en ligne `Quand` j'enregistre un brouillon sans choisir de client `Alors` il est enregistré « à rattacher » (défaut O10) ; il ne pourra pas être envoyé sans client (FR-036).
  - `Étant donné` une ligne `Quand` sa quantité est **zéro** `Alors` elle est refusée avec un message qui dit que la quantité doit être plus grande que zéro, et rien n'est enregistré.
  - `Étant donné` une ligne `Quand` sa désignation est vide ou faite d'espaces `Alors` elle est refusée avec un message.
  - `Étant donné` un brouillon `Quand` je le consulte `Alors` il ne porte aucune référence de document ; ses montants, s'il en a, sont ceux que le service a calculés (FR-035).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon avec client, lignes, validité, notes, conditions ; brouillon sans client, « à rattacher ».
  - `@negative` — quantité nulle ; quantité négative ; quantité qui n'est pas un nombre ; désignation vide ; date de validité mal formée.
  - `@edge` — brouillon sans aucune ligne ; cinquante lignes ; quantité à virgule (relue chiffre pour chiffre, sans arrondi) ; plus petite quantité strictement positive acceptée par les bornes techniques ; date de validité déjà passée (acceptée avec un avertissement) ; double appui sur « enregistrer » (un seul brouillon).
  - `@security` — impossible de rattacher le brouillon au client d'un autre professionnel ; texte piégé dans une désignation ou une note, sans effet ; une quantité nulle envoyée directement au service, sans passer par l'écran, est refusée par le service.
- **Fondement** : chaîne de calcul du socle (une quantité n'est jamais arrondie : ADR-016, point 4) ; défaut annoncé « ligne de devis ».
- **Capacité du Brief rattachée** : §7.4 ; registre Q3 (temps perdu), O1, **défauts O10 et « ligne de devis »**.
- **Ce qui a changé en 0.3** : le brouillon sans client est permis aussi en ligne (O10) ; la quantité nulle et la ligne sans désignation sont refusées (la v0.2 les laissait « à confirmer par le porteur du projet ») ; le brouillon n'est plus « sans prix ».

#### FR-031 — Reprendre, modifier, supprimer un brouillon de devis, et lui rattacher un client · `[FABRICABLE]` · story 4.2
- **En tant que** professionnel **je veux** retrouver mes brouillons, les compléter, leur donner un client ou les supprimer **afin de** préparer un devis en plusieurs fois.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` plusieurs brouillons `Quand` j'ouvre la liste des devis `Alors` je vois chaque brouillon avec son client et sa date de création ; un brouillon sans client y est marqué « à rattacher ».
  - `Étant donné` un brouillon « à rattacher » `Quand` je lui choisis un de mes clients et que j'enregistre `Alors` il montre ce client et n'est plus « à rattacher ».
  - `Étant donné` un brouillon `Quand` j'ajoute, je retire ou je déplace une ligne et que j'enregistre `Alors` le brouillon montre les lignes dans leur nouvel ordre.
  - `Étant donné` un brouillon `Quand` je le supprime après confirmation `Alors` il disparaît de la liste, ne peut plus être ouvert, et **ne consomme aucun numéro** (G3).
  - `Étant donné` un brouillon ouvert sur deux appareils `Quand` j'enregistre ou supprime sur le second après avoir enregistré sur le premier `Alors` rien n'est écrasé ni supprimé, et je suis prévenu (N2 ; FR-007).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste ; modification ; rattachement d'un client ; suppression confirmée.
  - `@negative` — brouillon demandé qui n'existe plus ; suppression non confirmée (rien ne change) ; ligne modifiée avec une quantité nulle (refusée, FR-030).
  - `@edge` — aucun brouillon ; toutes les lignes retirées ; client changé sur le brouillon ; le même brouillon modifié à deux endroits.
  - `@security` — impossible de lire, modifier ou supprimer le brouillon d'un autre ; impossible de rattacher un brouillon au client d'un autre.
- **Fondement** : G3 (un brouillon n'a pas de numéro).
- **Capacité du Brief rattachée** : §7.4 ; `MVP.md` §7 ; registre O1, N2.

#### FR-032 — Préparer un brouillon de devis sans connexion · `[FABRICABLE]` · story 4.3
- **En tant que** professionnel **je veux** préparer un nouveau devis quand je n'ai pas de réseau, sans client, et lui donner son client au retour du réseau **afin de** ne pas attendre d'être revenu en ville pour le faire.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que je me suis déjà connecté sur cet appareil et que le réseau manque `Quand` je prépare un nouveau brouillon (lignes avec désignation, quantité, unité et prix unitaire, validité, notes, conditions) et que je l'enregistre `Alors` il est gardé en attente sur l'appareil, **sans client**, l'écran ne m'en propose aucun, et je vois qu'il n'est « pas encore en ligne ».
  - `Étant donné` que le réseau manque `Quand` je saisis ou modifie des lignes `Alors` **aucun total ni aucun montant calculé n'est montré** ; l'écran dit que les montants seront calculés une fois en ligne (NF-15, G6).
  - `Étant donné` que le réseau manque `Quand` une ligne a une quantité nulle ou une désignation vide `Alors` elle est refusée dès la saisie, comme en ligne (FR-030).
  - `Étant donné` un brouillon en attente sur l'appareil `Quand` le réseau revient et que le service est ouvert `Alors` il s'enregistre en ligne sans ressaisie, **une seule fois**, l'indication « pas encore en ligne » disparaît, il apparaît « à rattacher » dans mes devis, et ses montants calculés par le service apparaissent.
  - `Étant donné` ce brouillon « à rattacher » `Quand` je lui choisis un client (FR-031) `Alors` il est rattaché.
  - `Étant donné` un brouillon en attente `Quand` le service le refuse au retour du réseau `Alors` il reste sur l'appareil, avec le motif, et je suis prévenu.
  - `Étant donné` un brouillon en attente `Quand` je demande à me déconnecter `Alors` FR-008 s'applique.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon préparé sans réseau et sans client, retrouvé en ligne « à rattacher » avec ses montants calculés, puis rattaché.
  - `@negative` — le service refuse le brouillon au retour du réseau (rien n'est perdu) ; appareil jamais connecté ; quantité nulle saisie hors réseau (refusée sur l'appareil).
  - `@edge` — réseau qui coupe pendant l'envoi (pas de doublon) ; plusieurs brouillons en attente ; application fermée puis rouverte avant le retour du réseau ; mémoire de l'appareil pleine ; session terminée avant le retour du réseau (le brouillon attend que je me reconnecte) ; prix saisi hors réseau dans une forme que le service refuse au retour (le brouillon reste sur l'appareil avec le motif).
  - `@security` — un brouillon en attente n'est pas lisible par un autre compte ouvert ensuite sur le même appareil ; il ne s'enregistre que sur le compte de son auteur ; **aucun code de calcul de montant n'existe côté appareil** (vérifié par une revue outillée de l'écran, NF-15) ; aucun total envoyé par l'appareil n'est accepté par le service.
- **Fondement** : G6 (calcul par le service seul).
- **Capacité du Brief rattachée** : §7.4 ; registre Q4, N1, O1 ; architecture v0.5, « Travail sans réseau et conflits ».
- **Hors de cette exigence** : ouvrir le service sans réseau (FR-039) ; noter un nouveau client sans réseau (FR-024) ; relire ou modifier l'existant sans réseau (N1) ; choisir un traitement de taxe sans réseau (la liste vient du profil, lue en ligne : **proposition du PM**, le traitement se choisit une fois en ligne).
- **À connaître** : une personne qui fouille le navigateur d'un téléphone déverrouillé peut lire ce qui est en attente (limite nommée par ADR-009) ; ce risque reste à faire accepter par le PO avant de vrais utilisateurs.

#### FR-033 — Saisir les prix et les remises des lignes · `[FABRICABLE]` · story 4.4 · *complétée en 0.3*
- **En tant que** professionnel **je veux** indiquer le prix unitaire de chaque ligne et une remise éventuelle **afin de** chiffrer ma proposition.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une ligne `Quand` je saisis son prix unitaire `Alors` il s'entend **hors taxe**, dans la monnaie de mon profil (P1), et il est gardé comme un nombre entier d'unités mineures de cette monnaie, dont le nombre de décimales est lu du profil.
  - `Étant donné` un prix saisi avec plus de décimales que la monnaie du profil n'en a `Quand` j'enregistre `Alors` il est refusé avec un message, jamais arrondi en silence (un prix plus fin que l'unité mineure est hors de la première version : ADR-016, point 4).
  - `Étant donné` une ligne `Quand` je saisis une remise de ligne `Alors` le net de la ligne est calculé par le service (FR-035).
  - `Étant donné` une ligne sans prix `Quand` elle est affichée `Alors` le prix est montré « non renseigné », jamais comme zéro, et le brouillon n'est pas complet (FR-036).
  - `Étant donné` un montant affiché `Quand` il est montré `Alors` sa forme (décimales, sigle, place du sigle, séparateurs) vient du profil (P1), et rien n'est écrit en dur dans l'écran.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prix et remise saisis, joués sur le profil du Niger (monnaie sans décimale) et sur la fixture France (deux décimales), avec les valeurs attendues de chaque profil.
  - `@negative` — prix négatif ; prix qui n'est pas un nombre ; prix plus fin que l'unité mineure ; remise supérieure au brut de la ligne ; prix au-delà de la borne technique.
  - `@edge` — prix nul (permis, montré comme un montant nul, distinct de « non renseigné ») ; prix à la borne technique ; remise égale au brut ; quantité à virgule et prix entier (un seul arrondi, au net de ligne : FR-035).
  - `@security` — valeur piégée ou démesurée refusée sans dépassement ; aucun nombre à virgule flottante ni décimal dans les échanges, la base ou l'écran ; une monnaie autre que celle du profil, envoyée directement au service, est refusée ; prix visibles par le seul propriétaire.
- **Fondement** : P1 ; G6, G7 ; chaîne de calcul du socle (ADR-016, point 4).
- **Capacité du Brief rattachée** : §7.4.
- **Forme de la remise** : non fixée par l'ADR-016 (« remise de ligne »). **Proposition du PM** : une remise en montant, qui n'ajoute aucun arrondi ; une remise en pourcentage est un choix de produit, à trancher par le PO (question N13, § 12).

#### FR-034 — Indiquer le traitement de taxe d'une ligne · `[FABRICABLE]` · story 4.5 · *resserrée en 0.3*
- **En tant que** professionnel **je veux** indiquer comment chaque ligne est traitée au regard de la taxe sur la valeur ajoutée, parmi les seuls traitements que la règle de mon pays permet à mon régime **afin de** produire un document juste.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un régime qui facture la taxe (P3) `Quand` je choisis le traitement d'une ligne `Alors` la liste ne contient que les traitements que le profil **propose** pour ce régime (P4), sous leur libellé du profil ; les traitements « déclarés, non proposés » n'y figurent pas.
  - `Étant donné` un régime qui ne facture pas la taxe (P3) `Quand` je prépare une ligne `Alors` **aucun choix de traitement n'est proposé, aucun champ de taxe n'existe** ; la ligne reçoit le seul traitement que le profil impose à ce régime.
  - `Étant donné` une ligne dont le traitement n'est pas encore choisi `Quand` elle est enregistrée puis relue `Alors` elle est toujours « non renseignée », n'est confondue avec aucun autre cas, et le brouillon n'est pas complet.
  - `Étant donné` un profil qui a besoin de la **nature de l'opération** (par exemple pour un prélèvement, P9) `Quand` je prépare une ligne `Alors` je choisis sa nature parmi celles du profil ; `Quand` le profil n'en a pas besoin `Alors` rien n'est demandé.
  - `Étant donné` un traitement auquel le profil attache une mention (par exemple une exonération, P4) `Quand` le document est émis `Alors` la mention du profil y figure, sans texte écrit ailleurs.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — traitement choisi parmi ceux du régime, sur les deux profils ; régime sans taxe : aucun choix, traitement imposé.
  - `@negative` — traitement hors de la liste du régime ; traitement « déclaré, non proposé » envoyé directement ; nature d'opération inconnue du profil.
  - `@edge` — régime changé entre deux saisies (les traitements de la ligne sont revus, ceux devenus impossibles redeviennent « non renseignés » et je suis prévenu) ; lignes de traitements différents sur un même document ; profil à un seul traitement proposé.
  - `@security` — un traitement de taxe envoyé directement au service pour un régime qui ne facture pas la taxe est refusé (G8, FR-070) ; aucun taux ni code de dispositif n'est saisi ni renvoyé par l'écran ; aucune liste fermée de traitements dans l'écran ni dans le contrat (FIS1).
- **Fondement** : P3, P4, P9 ; G7, G8.
- **Capacité du Brief rattachée** : §7.4 ; invariant I9.

#### FR-035 — Voir les montants et les totaux d'un devis · `[FABRICABLE]` · stories 4.6 (totaux), 4.11 (prélèvements, total dû, net à payer) · *complétée en 0.3*
- **En tant que** professionnel **je veux** voir les montants de chaque ligne et les totaux de mon devis, calculés par le service selon la règle de mon pays **afin de** ne faire aucun calcul à la main.
- **Ce que le service calcule, dans l'ordre de la chaîne du socle** (ADR-016, point 4) : brut de ligne ; net de ligne, arrondi une fois ; total hors taxe ; par traitement de taxe, la base et la taxe, arrondie une fois ; total toutes taxes ; prélèvements ajoutés au dû (FR-071) ; **total dû** ; retenues du client et **net à payer attendu** quand il y en a (FR-071) ; arrondi du paiement en espèces (à zéro tant que le profil n'en déclare pas). Chaque arrondi suit le profil (P2) ou, élément par élément, le **défaut du socle**.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un brouillon en ligne dont toutes les lignes ont un prix et un traitement `Quand` je l'enregistre ou le relis `Alors` le service renvoie les montants de chaque étape, et l'écran les affiche tels quels, sans rien recalculer.
  - `Étant donné` une ligne sans prix ou sans traitement `Quand` le brouillon est relu `Alors` les totaux qui en dépendent ne sont ni calculés ni montrés, et l'écran dit ce qui manque (G7).
  - `Étant donné` un brouillon `Quand` ses montants sont montrés `Alors` ils sont dits « indicatifs » : calculés avec les valeurs du profil du jour, ils seront recalculés à l'émission (ADR-016, point 5).
  - `Étant donné` un régime qui ne facture pas la taxe `Quand` les totaux sont montrés `Alors` aucune ligne, aucun taux et aucun montant de taxe n'apparaissent (G8, FR-070).
  - `Étant donné` une retenue du client qui s'applique `Quand` les totaux sont montrés `Alors` le **net à payer attendu** apparaît, distinct du total dû ; `Quand` aucune retenue ne s'applique `Alors` il n'apparaît pas.
  - `Étant donné` que le réseau manque `Quand` je regarde un brouillon en attente `Alors` aucun montant calculé n'est montré (FR-032, NF-15).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — **la même suite** jouée sur le profil du Niger et sur la fixture France, chaque cas comparé aux valeurs attendues tenues à côté du profil, dont l'**exemple officiel** que l'ADR-016 retient pour le Niger (point 8, P2).
  - `@negative` — total envoyé par l'écran (ignoré ou refusé, jamais repris) ; deux monnaies dans un même document (refus) ; ligne sans traitement.
  - `@edge` — quantité à virgule ; une seule ligne ; cinquante lignes de traitements différents ; base d'un traitement nulle ; arrondi pile sur la demie (défaut du socle nommé dans l'instantané quand le profil ne départage pas) ; borne technique des montants atteinte.
  - `@security` — le total est établi par le service, jamais repris d'une valeur envoyée par l'écran ; aucun nombre à virgule flottante dans le calcul (revue outillée) ; aucune valeur de pays dans le code du calcul (FIS1 lexical, structurel et par le comportement).
- **Fondement** : P1, P2, P4, P9 ; G6, G7, G8 ; défaut du socle pour l'arrondi (ADR-016, point 4).
- **Capacité du Brief rattachée** : §7.4 ; invariant I10.
- **Question ouverte qui peut changer une valeur, pas l'exigence** : R7 (mode d'arrondi au Niger ; le défaut du socle s'applique, nommé).

#### FR-036 — Envoyer un devis · `[FABRICABLE]` · stories S0.19 (instantané, référence), 4.7 · *complétée en 0.3*
- **En tant que** professionnel **je veux** rendre mon devis officiel **afin de** le remettre à mon client.
- **Un brouillon de devis est complet** quand : il a un client ; il a au moins une ligne ; chaque ligne a une désignation, une quantité strictement positive, un prix et un traitement de taxe (sauf régime qui n'en a pas) ; les identifiants que le profil exige sur un devis (P5, P7) sont renseignés pour l'émetteur et, s'il le faut, pour le client (P6) ; aucune interdiction du profil n'est touchée (FR-070).
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un brouillon complet `Quand` je l'envoie `Alors` il passe à l'état « envoyé », il reçoit sa référence unique, chronologique et continue selon la règle du profil (P8, G3), ses montants sont **recalculés avec les valeurs du profil à la date d'envoi**, et son instantané est pris (G4).
  - `Étant donné` un brouillon incomplet `Quand` je tente de l'envoyer `Alors` c'est refusé, avec la liste de ce qui manque ; un brouillon « à rattacher » ne s'envoie pas.
  - `Étant donné` un devis envoyé `Quand` je tente de modifier ses lignes, ses dates, son client ou de le remettre en brouillon `Alors` c'est refusé (G1).
  - `Étant donné` un devis envoyé `Quand` je modifie ensuite la fiche du client, l'identité de mon entreprise, ou que le profil reçoit une révision `Alors` le devis envoyé ne change pas (G1, G4).
  - `Étant donné` un profil qui a un dispositif d'émission certifiée `Quand` j'envoie un devis `Alors` le devis ne passe pas par le dispositif et ne porte aucun avertissement de non-certification (devis hors certification : ADR-016, point 6).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoi d'un brouillon complet, sur les deux profils ; instantané relu et comparé aux valeurs attendues.
  - `@negative` — envoi d'un brouillon incomplet (chaque manque nommé) ; brouillon « à rattacher » ; identifiant exigé manquant ; modification ou suppression d'un devis envoyé (refusée par le service **et** par la base).
  - `@edge` — deux envois lancés en même temps (deux références distinctes et consécutives) ; double appui sur « envoyer » (un seul envoi) ; brouillon supprimé juste avant ; passage d'une année à l'autre (la suite suit P8) ; révision du profil entre le brouillon et l'envoi (les valeurs de la date d'envoi s'appliquent).
  - `@security` — impossible d'envoyer le brouillon d'un autre ; la référence est attribuée par le service, jamais choisie par l'écran ; aucune référence n'est perdue ni dupliquée sous envois simultanés ; contrôle des interdictions avant de sceller (G8).
- **Fondement** : P5, P6, P7, P8, P12 (hors certification) ; G1, G3, G4, G8.
- **Capacité du Brief rattachée** : §7.7 ; invariants I1 à I5, I7.
- **Question ouverte** : R5 (forme de la suite).

#### FR-037 — Suivre la réponse à un devis envoyé · `[FABRICABLE]` · stories 4.8, 5.6 (accepté par le lien)
- **En tant que** professionnel **je veux** noter qu'un devis est accepté ou refusé, et voir ceux dont la validité est passée **afin de** savoir où en sont mes propositions.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un devis envoyé `Quand` je note que le client l'a accepté `Alors` il passe à l'état « accepté » et son contenu ne change pas (G1).
  - `Étant donné` un devis envoyé `Quand` je note que le client l'a refusé `Alors` il passe à l'état « refusé ».
  - `Étant donné` un devis accepté ou refusé par le client via le lien (FR-044) `Quand` j'ouvre le devis `Alors` je le vois « accepté » ou « refusé » sans rien avoir noté.
  - `Étant donné` un devis envoyé dont la date de validité est passée `Quand` je l'ouvre `Alors` il est « expiré », **tout seul** (défaut N8), et ne peut plus être accepté.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoyé vers accepté ; envoyé vers refusé ; envoyé vers expiré à sa date.
  - `@negative` — changement d'état interdit (un brouillon ne s'accepte pas ; un devis converti ne se refuse plus ; un devis expiré ne s'accepte plus).
  - `@edge` — le client répond par le lien au moment où le professionnel note une autre réponse (une seule compte) ; date de validité atteinte le jour même ; devis sans date de validité (n'expire jamais).
  - `@security` — impossible de changer l'état du devis d'un autre.
- **Fondement** : G1.
- **Capacité du Brief rattachée** : §7.7 ; **défauts N8 et O4** (un client sans adresse électronique ne peut pas répondre par le lien ; le professionnel note la réponse ici).

#### FR-038 — Annuler un devis déjà envoyé · `[FABRICABLE]` · story 4.9 (et 5.5 : lien d'un devis annulé ; 5.6 : concurrence avec l'acceptation) · *complétée en 0.3*
- **En tant que** professionnel **je veux** retirer un devis envoyé par erreur **afin de** ne pas laisser courir une proposition fausse.
- **Critères d'acceptation (Gherkin)** (défaut Q16) :
  - `Étant donné` un devis envoyé `Quand` je l'annule après confirmation `Alors` il passe à l'état « annulé », il reste consultable, son contenu et sa référence ne changent pas (G1, G3).
  - `Étant donné` un devis annulé `Quand` le client ouvre son lien `Alors` il voit qu'il est annulé et ne peut plus y répondre.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — devis envoyé, annulé, toujours consultable.
  - `@negative` — annuler un brouillon (il se supprime, il ne s'annule pas) ; annuler un devis converti ; annulation non confirmée.
  - `@edge` — annulation au moment où le client accepte par le lien (une seule transition gagne, l'autre voit l'état) ; devis expiré annulé.
  - `@security` — impossible d'agir sur le devis d'un autre ; l'annulation ne libère pas sa référence.
- **Fondement** : G1, G3.
- **Capacité du Brief rattachée** : §7.7 ; invariant I6 ; **défaut Q16** (`MVP.md` §7 l'emporte sur §4).

#### FR-039 — Ouvrir le service sans réseau · `[FABRICABLE]` · story S6
- **En tant que** professionnel **je veux** que le service s'ouvre sur mon téléphone même sans réseau, et qu'il me dise clairement que je suis hors réseau **afin de** pouvoir travailler sur le terrain.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` que j'ai déjà ouvert le service sur cet appareil avec du réseau `Quand` je l'ouvre sans réseau `Alors` les pages s'affichent et un bandeau dit « hors réseau ».
  - `Étant donné` que je suis hors réseau `Quand` j'ouvre une page qui montre des données en ligne `Alors` elle dit qu'il faut du réseau pour les voir, et ne montre rien d'ancien.
  - `Étant donné` une nouvelle version du service `Quand` je l'ouvre avec du réseau `Alors` les pages gardées sur l'appareil sont remplacées.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — service déjà ouvert une fois, rouvert sans réseau : pages affichées, bandeau « hors réseau ».
  - `@negative` — appareil sur lequel le service n'a jamais été ouvert ; page de données en ligne ouverte sans réseau.
  - `@edge` — le réseau revient pendant que le service est ouvert ; le réseau tombe en cours de saisie ; nouvelle version publiée entre deux ouvertures.
  - `@security` — sans réseau, aucune donnée déjà enregistrée en ligne n'est montrée ni gardée sur l'appareil ; rien de ce qui appartient à un compte n'est visible sans session ouverte.
- **Capacité du Brief rattachée** : §7.4 ; registre Q4, N1.

*(0.4)* Les deux exigences suivantes viennent du défaut N6 ; la plage FR-030 à FR-039 étant pleine, elles prennent les numéros FR-080 et FR-081. Elles restent dans le module Devis.

#### FR-080 — Refaire un devis à partir d'un ancien · `[FABRICABLE]` · story 4.12 · *ajoutée en 0.4, précisée en 0.5*
- **En tant que** professionnel **je veux** partir d'un devis que j'ai déjà fait pour en préparer un nouveau **afin de** ne pas ressaisir des lignes que je propose souvent.
- **Critères d'acceptation (Gherkin)** (défaut N6) :
  - `Étant donné` un devis, en brouillon ou émis, quel que soit son état `Quand` je demande à en refaire un `Alors` un **nouveau brouillon** est créé avec ses lignes (désignations, quantités, unités, prix, remises, traitements, natures), ses notes et ses conditions, et le devis d'origine ne change pas (G1).
  - `Étant donné` ce nouveau brouillon `Quand` je l'ouvre `Alors` il n'a **ni référence ni instantané** (G3) ; ses montants sont **recalculés par le service** avec les valeurs du profil du jour, jamais repris du devis d'origine (G6 ; ADR-016, point 5).
  - `Étant donné` un devis d'origine émis `Quand` je refais un devis `Alors` les lignes viennent de son instantané ; **le client n'est pas repris** et le brouillon est « à rattacher » (**proposition du PM, à valider** : refaire sert surtout pour un autre client ; FR-031 permet de le choisir).
  - `Étant donné` une ligne reprise dont le traitement de taxe n'est plus proposé pour mon régime du jour `Quand` le brouillon est créé `Alors` ce traitement redevient « non renseigné » et je suis prévenu (FR-034).
  - *(0.5)* `Étant donné` une ligne reprise dont le prix ou la remise est dans une autre monnaie que celle du profil du jour `Quand` le brouillon est créé `Alors` ce prix ou cette remise **n'est pas repris** : il devient « non renseigné » et je suis prévenu ; aucune monnaie n'est supposée ni convertie (architecture v0.7 ; ADR-016, point 4).
  - `Étant donné` une date de validité sur le devis d'origine `Quand` je refais un devis `Alors` elle n'est pas reprise (**proposition du PM, à valider**).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — refaire un devis envoyé ; refaire un brouillon ; sur les deux profils, montants du nouveau brouillon comparés aux valeurs attendues du jour.
  - `@negative` — devis d'origine qui n'existe pas ; refaire hors réseau (impossible : l'existant n'est pas lu hors réseau, N1).
  - `@edge` — devis d'origine annulé, refusé ou expiré (permis) ; révision du profil depuis le devis d'origine ; changement de régime (traitements revus) ; *(0.5)* prix d'origine dans une autre monnaie que celle du profil du jour (non repris, avertissement) ; devis de cinquante lignes ; double appui (un seul brouillon).
  - `@security` — impossible de refaire le devis d'un autre ; aucune référence ni aucun montant repris de l'origine ; texte piégé dans une ligne reprise sans effet.
- **Fondement** : G1, G3, G4, G6 ; P4 ; ADR-016, point 5.
- **Capacité du Brief rattachée** : §7.4 ; **défaut N6** ; registre Q3 (temps perdu).
- **Hors de cette exigence** : refaire une facture à partir d'une ancienne (non demandé par le registre).

#### FR-081 — Garder une liste de prestations habituelles · `[FABRICABLE]` · stories 4.13, 6.2 (brouillon de facture) · *ajoutée en 0.4, précisée en 0.5*
- **En tant que** professionnel **je veux** enregistrer une fois les prestations que je propose souvent, et les ajouter en un geste à un brouillon **afin de** ne pas les ressaisir à chaque devis.
- **Ce qu'est une prestation habituelle** : une ligne type, propre au compte : désignation, unité, prix unitaire hors taxe (facultatif), traitement de taxe (facultatif), nature de l'opération quand le profil en a besoin. Ce n'est pas un document ; elle n'a ni référence ni instantané.
- **Critères d'acceptation (Gherkin)** (défaut N6) :
  - `Étant donné` « Mes prestations » `Quand` j'en enregistre une avec au moins sa désignation `Alors` elle est gardée et je la retrouve sur tout appareil ; je peux la modifier et la supprimer.
  - `Étant donné` un brouillon de devis ou de facture en ligne `Quand` j'ajoute une prestation habituelle `Alors` une ligne est ajoutée avec ses valeurs, je saisis la quantité, et la ligne suit ensuite les règles de toute ligne (FR-030, FR-033, FR-034).
  - `Étant donné` une prestation modifiée ou supprimée `Quand` je relis un brouillon ou un document qui l'a reprise `Alors` sa ligne ne change pas : la ligne est une copie, pas un renvoi.
  - `Étant donné` une prestation dont le traitement de taxe n'est pas proposé pour mon régime du jour `Quand` je l'ajoute `Alors` la ligne reçoit « non renseigné » et je suis prévenu (FR-034).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prestation enregistrée, ajoutée à un brouillon, quantité saisie, montants calculés par le service.
  - `@negative` — désignation vide ; prix négatif ou plus fin que l'unité mineure (FR-033) ; traitement hors de la liste du régime ; ajout hors réseau (la liste est en ligne : non proposée hors réseau, N1).
  - `@edge` — aucune prestation (la liste invite à en créer) ; prestation sans prix (la ligne montre « non renseigné ») ; changement de régime ; plusieurs centaines de prestations (recherche par désignation : **proposition du PM, à valider**).
  - `@security` — prestations visibles et modifiables par leur seul propriétaire ; texte piégé sans effet ; aucun taux dans une prestation ; *(0.5)* aucune monnaie **saisie** : quand un prix est saisi, le service **pose** le code de la monnaie du profil à côté, comme sur un brouillon ; une monnaie envoyée par l'écran est refusée ; à l'ajout dans un brouillon, un prix d'une autre monnaie que celle du profil du jour n'est pas repris (« non renseigné », avertissement) (le prix suit P1, le traitement P4 : FIS1 ; architecture v0.7 ; ADR-016, point 4).
- **Fondement** : P1, P4 ; G6, G7 ; *(0.5)* ADR-016, point 4 (aucune monnaie supposée).
- **Capacité du Brief rattachée** : §7.4 ; **défaut N6** ; registre Q3 (temps perdu).

### Module : Remise des documents

Les quatre voies sont décidées par le PO. Toutes portent sur un **document émis**, et toutes lisent **son instantané, et lui seul** (G4). Défaut N10 : les quatre voies valent aussi pour les factures, factures d'acompte et avoirs (story 6.11 pour la facture) ; le lien d'une facture sert à la consulter et la télécharger (*(0.4)* FR-045).

#### FR-040 — Obtenir un document présentable · `[FABRICABLE]` · stories 5.1 (devis), 6.11 (facture), 6.5 (avoir), 6.9 (facture d'acompte) · *complétée en 0.3*
- **En tant que** professionnel **je veux** que mon devis, ma facture, ma facture d'acompte ou mon avoir ait une présentation soignée, avec mon identité et celle du client **afin de** remettre un document qui me représente bien sans le mettre en page moi-même.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un document émis `Quand` je demande sa version à remettre `Alors` elle est tirée de **l'instantané seul**, pas des fiches actuelles ni du profil du jour.
  - `Étant donné` un document émis `Quand` il est rendu `Alors` il porte les mentions que le profil prévoit pour son type et pour le régime de l'émetteur (P7), **dans l'ordre du profil** ; une mention « non renseignée » ne s'imprime pas, et aucun emplacement vide ne la remplace (G7).
  - `Étant donné` un document d'un régime qui ne facture pas la taxe `Quand` il est rendu `Alors` aucun bloc de taxe n'existe sur la page (G8).
  - `Étant donné` une facture, une facture d'acompte ou un avoir sur un profil dont le dispositif est « requis, non raccordé » `Quand` il est rendu `Alors` il porte la mention de non-certification du profil (FR-072) et rien qui imite un élément de certification.
  - `Étant donné` un montant `Quand` il est rendu `Alors` sa forme vient du profil (P1), telle que l'instantané l'a gardée.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — un document de chaque type, sur le profil du Niger et sur la fixture France, comparé à un golden par profil.
  - `@negative` — version à remettre demandée pour un brouillon (refusée : un brouillon n'est pas un document émis) ; document qui n'existe pas.
  - `@edge` — document de nombreuses lignes sur plusieurs pages ; sans logo ; identifiant facultatif absent ; révision du profil après l'émission (le rendu ne change pas) ; net à payer présent dans l'instantané mais dont le profil ne prévoit pas l'impression (non imprimé : FR-071).
  - `@security` — texte piégé sans effet dans le document ; document d'un autre inaccessible ; **le gabarit ne contient aucun texte propre à un pays** (FIS1) ; aucune mention de certification, aucun code, aucune signature ni emplacement qui les imite sur un profil non raccordé.
- **Fondement** : P1, P7, P12 ; G4, G7, G8.
- **Capacité du Brief rattachée** : §7.6 ; invariant I7.
- **Choix de produit, non sourcé** : l'emplacement des mentions sur la page (le 06 ne le donne pas). Questions ouvertes qui peuvent changer une mention, pas l'exigence : R1, R4, R8.

#### FR-041 — Imprimer un document · `[FABRICABLE]` · stories 5.2, 6.11
- **En tant que** professionnel **je veux** imprimer un document émis **afin de** le remettre en main propre.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un document émis `Quand` je demande l'impression `Alors` j'imprime le document présentable (FR-040), sans les menus ni les boutons du service.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — impression d'un document émis de chaque type.
  - `@negative` — impression demandée pour un brouillon (refusée, comme FR-040).
  - `@edge` — plusieurs pages ; impression depuis un téléphone.
  - `@security` — document d'un autre inaccessible.
- **Fondement** : G4 ; P12 (formats de rendu exigés, une fois un profil raccordé).
- **Capacité du Brief rattachée** : §7.6 ; registre Q5.

#### FR-042 — Obtenir un fichier à envoyer soi-même · `[FABRICABLE]` · stories 5.3, 6.11
- **En tant que** professionnel **je veux** obtenir un document émis sous forme de fichier **afin de** l'envoyer moi-même par la messagerie que j'utilise déjà avec mon client.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un document émis `Quand` je demande le fichier `Alors` je reçois un fichier que je peux enregistrer ou partager depuis mon téléphone, **identique** au document présentable (FR-040).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — fichier obtenu et partagé.
  - `@negative` — réseau coupé pendant la demande.
  - `@edge` — document de plusieurs pages ; fichier demandé deux fois (même contenu, au bit près).
  - `@security` — fichier d'un autre inaccessible ; le fichier ne contient rien d'autre que le document.
- **Fondement** : G4.
- **Capacité du Brief rattachée** : §7.6 ; registre Q5.

#### FR-043 — Envoyer un document par courriel depuis le service · `[FABRICABLE]` · stories 5.4, 6.11 · *complétée en 0.3, fichier joint en 0.4*
- **En tant que** professionnel **je veux** que le service envoie un document émis à l'adresse électronique de mon client **afin de** ne pas rédiger moi-même le message.
- **Forme du message** *(0.4, ADR-012 amendement 2 ; ADR-010 amendement 3)* : le message **porte le fichier du document en pièce jointe**, le même que celui de FR-042, et **aucun lien**. Le fichier est fabriqué depuis l'instantané au moment de l'envoi et n'est pas gardé par la file des courriels. Le fichier joint se garde sur le téléphone du client sans réseau.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un document émis et un client qui a une adresse électronique `Quand` je demande l'envoi `Alors` le client reçoit un message qui **porte le document en pièce jointe**, identique au document présentable (FR-040, FR-042), sans lien, et je vois que l'envoi a été fait et quand.
  - `Étant donné` un client sans adresse électronique `Quand` je demande l'envoi `Alors` je suis invité à la renseigner et rien n'est envoyé.
  - `Étant donné` un message de remise `Quand` le client le reçoit `Alors` il le voit venir du service au nom de l'entreprise du professionnel ; `Quand` il y répond `Alors` sa réponse arrive à **l'adresse confirmée du compte** (N4 ; défaut O6).
  - `Étant donné` un document qui n'est pas « émis » (par exemple « en attente de certification »), ou un fichier qui dépasse la **borne de taille** que l'architecture fixe (ADR-012, réglable) `Quand` je demande l'envoi `Alors` rien ne part et la raison m'est dite.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — envoi à un client qui a une adresse : message en plusieurs parties, fichier joint nommé par le type générique et la référence, empreinte du fichier joint égale à celle du rendu de l'instantané (vérifié sans envoi réel, par un transport de capture).
  - `@negative` — pas d'adresse ; adresse mal formée ; l'envoi échoue (le professionnel en est informé) ; fichier au-delà de la borne (refusé, nommé) ; document non émis.
  - `@edge` — envoi répété du même document (le même fichier, refabriqué) ; adresse du client changée après l'émission (le message part à l'adresse de la fiche du jour ; le document, lui, garde l'instantané) ; message non distribué ; nouvel essai après un échec (même fichier).
  - `@security` — impossible de faire envoyer un message à une adresse quelconque avec un contenu libre ; envois répétés freinés ; impossible d'envoyer le document d'un autre ; le message ne se fait jamais passer pour l'adresse personnelle du professionnel ; les réponses ne partent que vers une adresse confirmée ; le message ne contient aucun lien ; le fichier n'est gardé ni dans la file ni après l'envoi.
- **Fondement** : G4.
- **Capacité du Brief rattachée** : §7.6 ; registre Q5, N4 ; défaut O6.
- **À dire dans les textes d'information** *(0.4)* : le **prestataire d'envoi voit le contenu du document** remis (montants, identité du client), et plus seulement un lien (ADR-012, amendement 2 ; architecture v0.6, « Données et flux »).
- **Question de produit ouverte** *(0.4)* : joindre aussi le **lien d'acceptation** au message de remise d'un devis (N14, § 12). Ce serait additif ; en attendant, le professionnel demande le lien et le transmet (FR-044).
- **Sur une instance en ligne** : attend la décision sur l'envoi de courriel (T3).

#### FR-044 — Lien où le client accepte le devis · `[FABRICABLE]` · stories 5.5 (consulter), 5.6 (répondre avec le code) · *complétée en 0.3*
- **En tant que** client d'un professionnel **je veux** ouvrir le devis qu'on m'a envoyé et y répondre depuis mon téléphone, sans créer de compte **afin de** répondre vite.
- **Critères d'acceptation (Gherkin)** (N3 ; défauts O4, O5) :
  - `Étant donné` un devis envoyé `Quand` le professionnel demande son lien `Alors` il obtient une adresse propre à ce devis, qu'il peut transmettre.
  - `Étant donné` ce lien, avant la date de validité du devis `Quand` le client l'ouvre `Alors` il voit **ce devis**, tel que son instantané le porte, et rien d'autre.
  - `Étant donné` ce lien `Quand` le client veut répondre `Alors` il doit d'abord saisir le code qu'il a reçu par courriel, à l'adresse que le devis a figée à l'envoi.
  - `Étant donné` le code juste `Quand` le client accepte ou refuse `Alors` le devis passe à l'état « accepté » ou « refusé », une seule fois, et sont gardés la date, l'heure, l'adresse à laquelle le code a été envoyé et la version du devis.
  - `Étant donné` un devis accepté, refusé, expiré, annulé ou converti, ou une date de validité passée `Quand` le client ouvre le lien `Alors` il voit l'état du devis et ne peut plus répondre.
  - `Étant donné` un client sans adresse électronique `Quand` le professionnel veut un lien `Alors` le service lui dit que le client ne pourra pas répondre par le lien et qu'il notera lui-même la réponse (FR-037).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — le client ouvre le lien, saisit son code et accepte ; même parcours où il refuse.
  - `@negative` — lien inconnu ou faux ; code faux ; code périmé ; devis qui n'est plus « envoyé ».
  - `@edge` — deux réponses au même instant (une seule compte) ; lien ouvert le jour de la date de validité ; lien ouvert pendant que le professionnel note une autre réponse ; code demandé plusieurs fois.
  - `@security` — un lien ne se devine pas ; il ne donne accès à aucun autre document, à aucune fiche, à aucun autre client ; aucune réponse n'est possible sans le code ; essais répétés freinés ; le lien ne permet aucune modification du devis.
- **Fondement** : G1, G4.
- **Capacité du Brief rattachée** : registre Q5, N3 ; défauts O4, O5.
- **Sur une instance en ligne** : attend T3. La valeur juridique d'une acceptation donnée ainsi reste à faire valider avant des données réelles (06 § 12).

#### FR-045 — Lien où le client consulte et télécharge sa facture · `[FABRICABLE]` · stories 5.5 (table commune des liens), 5.7, 1.6 (compte fermé), 6.9 (facture d'acompte) · *ajoutée en 0.4, complétée en 0.4.1, précisée en 0.5*
- **En tant que** client d'un professionnel **je veux** ouvrir depuis mon téléphone, sans compte, une facture qu'on m'a adressée et en télécharger le fichier **afin de** la garder et la payer.
- **Portée** (défaut N10, dans sa lettre) : le lien d'une facture sert à **la consulter et la télécharger**, rien d'autre. Il vaut pour la facture, la facture d'acompte et l'avoir émis (N10 : les quatre voies valent pour eux). Il n'y a ni code ni réponse : le client n'agit pas sur une facture.
- **Mécanisme** *(0.4.1)* : c'est une **seconde surface ouverte sans compte**. Forme du lien, limites, page, téléchargement et révocation sont fixés par l'**ADR-019** (le même mécanisme que le lien d'acceptation, sans code ; une table commune aux deux liens) ; ce PRD ne les recopie pas. **Durée de validité** (défaut réversible, **question R20**, § 12) : **30 jours après la création du lien** ; le professionnel peut en redemander un, ce qui remet la durée à zéro et fait cesser l'ancien. Le lien **n'entre jamais dans le message de remise** (FR-043 : fichier joint, sans lien) ; le professionnel le demande et le transmet, comme le lien d'acceptation.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une facture, une facture d'acompte ou un avoir émis `Quand` le professionnel demande son lien `Alors` il obtient une adresse propre à ce document, qu'il peut transmettre.
  - `Étant donné` ce lien, encore valable `Quand` le client l'ouvre `Alors` il voit **ce document**, tel que son instantané le porte, et rien d'autre, et il peut en télécharger le fichier, identique au document présentable (FR-040, FR-042).
  - `Étant donné` un profil dont le dispositif est « requis, non raccordé » `Quand` le client ouvre le lien `Alors` la page et le fichier portent la mention de non-certification du profil, et rien qui imite un élément de certification (FR-072).
  - `Étant donné` une facture couverte depuis par un avoir `Quand` le client ouvre le lien `Alors` il voit que des avoirs existent (**proposition du PM, à valider** : sans en montrer le contenu, chaque avoir ayant son propre lien).
  - `Étant donné` un lien que le professionnel a retiré, ou remplacé en en redemandant un, ou dont la validité est passée (*(0.4.1)* défaut : 30 jours après sa création, R20) `Quand` on l'ouvre `Alors` rien du document n'est montré.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — le client ouvre le lien d'une facture, la voit, télécharge le fichier ; même parcours pour un avoir.
  - `@negative` — lien inconnu ou faux ; lien retiré ; lien périmé ; lien demandé pour un brouillon (refusé : pas un document émis).
  - `@edge` — lien ouvert plusieurs fois ; lien ouvert après une révision du profil (le document ne change pas) ; facture « annulée » par avoir total ; compte du professionnel fermé (le lien cesse de valoir : ADR-017, point 2, pour les liens).
  - `@security` — un lien ne se devine pas ; il ne donne accès à aucun autre document, à aucune fiche, à aucun autre client ; il ne permet aucune modification ; essais répétés freinés ; *(0.5)* au plus **20 fichiers fabriqués par lien et par 24 heures**, puis refus (ADR-019 : choix réversible, réglable ; la consultation de la page ne fabrique rien et n'est pas comptée) ; aucune donnée du compte hors de l'instantané de ce document.
- **Fondement** : G1, G4 ; P7, P12 (mention de non-certification).
- **Capacité du Brief rattachée** : §7.6 ; registre Q5 ; **défaut N10**.
- **Sur une instance en ligne** : ne demande pas de courriel ; attend la cible comme toute page publique.

### Module : Facturation et encaissements

#### FR-050 — Transformer un devis accepté en facture · `[FABRICABLE]` · story 6.1 · *complétée en 0.3*
- **En tant que** professionnel **je veux** créer la facture à partir d'un devis accepté **afin de** ne rien ressaisir.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un devis accepté `Quand` je le transforme en facture `Alors` un brouillon de facture est créé avec le même client et les mêmes lignes (désignations, quantités, unités, prix, remises, traitements, natures), sans ressaisie ; le devis passe à « converti » ; la facture garde la trace du devis d'origine.
  - `Étant donné` ce brouillon de facture `Quand` il sera émis `Alors` ses montants seront recalculés avec les valeurs du profil à la date d'émission, pas repris de l'instantané du devis (ADR-016, point 5).
  - `Étant donné` un devis qui n'est pas accepté `Quand` je tente de le transformer `Alors` c'est refusé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — conversion d'un devis accepté, sur les deux profils.
  - `@negative` — devis en brouillon, envoyé, refusé, expiré, annulé ou déjà converti.
  - `@edge` — deux conversions lancées en même temps (une seule facture) ; révision du profil entre l'acceptation et l'émission ; régime de l'émetteur changé depuis l'envoi du devis (les traitements devenus impossibles redeviennent « non renseignés », FR-034).
  - `@security` — impossible de convertir le devis d'un autre.
- **Fondement** : P3, P4, P7 ; G4.
- **Capacité du Brief rattachée** : §7.8.

#### FR-051 — Préparer une facture sans devis · `[FABRICABLE]` · story 6.2 · *complétée en 0.3*
- **En tant que** professionnel **je veux** préparer une facture directement **afin de** facturer une vente faite sans devis.
- **Critères d'acceptation (Gherkin)** (défaut Q15 : oui) :
  - `Étant donné` que je suis connecté `Quand` je prépare une nouvelle facture `Alors` le brouillon suit les mêmes règles que le brouillon de devis (FR-030, FR-031, FR-033 à FR-035), avec une date d'échéance à la place de la date de validité.
  - `Étant donné` un brouillon de facture `Quand` je le consulte `Alors` il n'a ni référence ni instantané, et ses montants sont indicatifs.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — brouillon de facture préparé, modifié, émis (FR-052).
  - `@negative` — mêmes refus que FR-030 (quantité nulle, désignation vide) ; date d'échéance mal formée.
  - `@edge` — date d'échéance antérieure à la date du jour (acceptée avec un avertissement) ; brouillon sans client (permis, ne s'émet pas).
  - `@security` — mêmes contrôles que FR-030 et FR-031.
- **Fondement** : P1, P3, P4 ; G6, G7.
- **Capacité du Brief rattachée** : §7.9 ; brief §10bis ; **défaut Q15**.
- **Note** : le délai par défaut et le plafond d'une échéance peuvent venir du profil (P10) ; au Niger, aucun texte trouvé : champs libres.

#### FR-052 — Émettre une facture · `[FABRICABLE]` · story 6.3 · *complétée en 0.3*
- **En tant que** professionnel **je veux** rendre ma facture officielle **afin de** demander mon paiement.
- **Un brouillon de facture est complet** aux mêmes conditions qu'un brouillon de devis (FR-036), avec les identifiants et mentions que le profil exige sur une facture (P5, P6, P7).
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un brouillon de facture complet, sur un profil dont le dispositif est « requis, non raccordé » `Quand` je demande l'émission `Alors` l'avertissement de non-certification m'est montré avant que je confirme (FR-072).
  - `Étant donné` ma confirmation `Quand` la facture est émise `Alors` elle passe à « émise », reçoit sa référence unique, chronologique et continue (P8, G3), ses montants sont recalculés avec les valeurs du profil à la date d'émission, son instantané est pris (G4) avec la version et l'empreinte du cœur de facturation, et le contrôle des interdictions du profil est passé avant de sceller (G8, FR-070).
  - `Étant donné` une facture émise `Quand` je tente de modifier son contenu, de la remettre en brouillon ou de la supprimer `Alors` c'est refusé, par le service **et** par la base (G1).
  - `Étant donné` une facture émise `Quand` je la remets au client `Alors` je peux la marquer « envoyée ».
  - `Étant donné` une facture émise `Quand` je veux la corriger ou l'annuler `Alors` le seul chemin proposé est l'avoir (FR-053, FR-054 ; G2).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — émission sur les deux profils ; instantané relu et comparé aux valeurs attendues.
  - `@negative` — brouillon incomplet (chaque manque nommé) ; émission sans avoir vu l'avertissement (refusée) ; modification, suppression ou retour en brouillon d'une facture émise.
  - `@edge` — deux émissions au même instant (références distinctes et consécutives, aucune perdue) ; double appui ; changement d'année (la suite suit P8) ; révision du profil entre le brouillon et l'émission ; état « en attente de certification » porté par le socle mais employé par aucun profil livré (aucune facture n'y entre).
  - `@security` — référence attribuée par le service seul ; facture d'un autre inaccessible ; une interdiction du profil touchée : refus nommé, rien d'émis, aucune référence consommée.
- **Fondement** : P5, P6, P7, P8, P12 ; G1, G2, G3, G4, G6, G8.
- **Capacité du Brief rattachée** : §7.9 ; invariants I1 à I7.

#### FR-053 — Annuler une facture émise, par un avoir total · `[FABRICABLE]` · story 6.4 (et le paiement refusé sur une facture couverte, de FR-055) · *réécrite en 0.3*
- **En tant que** professionnel **je veux** annuler une facture émise à tort **afin de** ne pas réclamer un paiement indu.
- **Règle** : annuler, c'est émettre **un avoir qui couvre tout ce que les avoirs précédents n'ont pas encore couvert** (G2). La facture ne change pas ; elle est dite « annulée » parce que ses avoirs la couvrent entièrement.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une facture émise sans avoir `Quand` je demande son annulation et que je donne le motif (quand le profil l'exige, P13) `Alors` un avoir total est préparé, rattaché à la facture, et s'émet selon FR-054 ; la facture, son numéro et son instantané restent inchangés, et elle est montrée « annulée ».
  - `Étant donné` une facture déjà couverte en partie par un avoir `Quand` je demande son annulation `Alors` l'avoir préparé ne couvre que le reste, dans les limites du plafond du profil (P13).
  - `Étant donné` une facture qui a reçu des paiements `Quand` je l'annule `Alors` les paiements restent enregistrés tels quels, et je suis prévenu qu'ils existent.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — annulation d'une facture sans paiement ; d'une facture déjà créditée en partie.
  - `@negative` — annuler un brouillon (il se supprime) ; annuler une facture déjà entièrement couverte ; motif vide quand le profil l'exige.
  - `@edge` — deux annulations au même instant (un seul avoir passe, l'autre est refusé par le plafond) ; facture avec paiements ; facture d'acompte annulée.
  - `@security` — facture d'un autre inaccessible ; aucun chemin ne permet de marquer une facture « annulée » sans avoir.
- **Fondement** : P13 ; G1, G2.
- **Capacité du Brief rattachée** : §7.9 ; invariant I6. **Écart avec `MVP.md` §7**, qui marquait la facture elle-même « annulée » : G2 et le droit cité par l'ADR-016 l'emportent.

#### FR-054 — Corriger une facture émise par un avoir · `[FABRICABLE]` · stories 6.5, 6.12 (plafond par traitement de taxe et par prélèvement) · *réécrite en 0.3*
- **En tant que** professionnel **je veux** corriger une erreur sur une facture déjà émise en émettant un avoir **afin de** rester en règle sans toucher au document d'origine.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une facture émise `Quand` je prépare un avoir `Alors` il est rattaché à cette facture, il porte **la référence de la facture d'origine**, et je ne peux y mettre que ce que le profil permet (P13 : même client, même objet, tout ou partie des mêmes articles, mêmes traitements de taxe).
  - `Étant donné` un profil qui exige un **motif** (P13) `Quand` je laisse le motif vide `Alors` l'avoir est refusé ; `Quand` je le donne `Alors` il est gardé dans l'instantané de l'avoir.
  - `Étant donné` le **plafond du cumul** que le profil fixe (P13 : aucun ; par total ; ou par total et par traitement de taxe et par prélèvement) `Quand` l'avoir ferait dépasser ce plafond, en tenant compte des avoirs déjà émis sur la même facture `Alors` il est refusé, avec ce qui dépasse et de combien, et rien n'est émis.
  - `Étant donné` un avoir complet `Quand` je l'émets `Alors` il est un document émis comme une facture : référence de sa propre suite (P8, G3), instantané (G4), montants calculés par le service (G6), contrôle des interdictions (G8), avertissement de non-certification sur un profil non raccordé (FR-072) ; la facture d'origine ne change pas (G1).
  - `Étant donné` un avoir émis `Quand` il est rendu `Alors` ses montants suivent le sens d'écriture du profil, ou, à défaut, le choix du socle (montants positifs sur un document dont le type dit qu'il est inverse).
  - `Étant donné` un profil qui exige des pièces selon le type de client (P13) `Quand` le client est un particulier `Alors` aucune pièce d'identité n'est collectée tant que la question R9 n'est pas tranchée (proposition d'attente de l'Architecte : ne rien collecter tant que le profil n'est pas raccordé) ; l'avoir s'émet sans elle.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — avoir partiel sur une ligne ; avoir sur tout un traitement ; sur les deux profils, avec les valeurs attendues et le plafond de chaque profil.
  - `@negative` — avoir qui dépasse le plafond au total ; qui dépasse sur un seul traitement de taxe alors que le total passe ; qui dépasse sur un prélèvement ; motif vide quand il est exigé ; article ou traitement absent de la facture d'origine ; autre client ; avoir sur un brouillon.
  - `@edge` — avoir qui atteint exactement le plafond (permis) ; deux avoirs au même instant près du plafond (un seul passe) ; plusieurs avoirs successifs jusqu'à couvrir toute la facture (elle devient « annulée ») ; avoir sur une facture d'acompte ; avoir après des paiements ; plafond « aucun » (fixture France : non instruit, liste vide).
  - `@security` — avoir sur la facture d'un autre : introuvable ; plafond impossible à contourner en découpant un avoir en plusieurs ; montants de l'avoir jamais repris de l'écran ; aucune pièce d'identité stockée.
- **Fondement** : P8, P12, P13 ; G1, G2, G3, G4, G6, G8.
- **Capacité du Brief rattachée** : §7.9 ; invariant I4 ; mandat ; ADR-016 (point 2, G2 ; point 10, P13).
- **Hors de cette exigence** : la pièce d'identité du client particulier (R9) ; le préalable « facture connue du serveur de l'administration » (sans objet tant que le profil n'est pas raccordé).

#### FR-055 — Enregistrer un paiement reçu · `[FABRICABLE]` · stories 6.6 (paiement), 6.13 (droit sur l'encaissement) · *complétée en 0.3*
- **En tant que** professionnel **je veux** noter chaque somme reçue pour une facture, avec sa date, son moyen et une note **afin de** savoir ce qu'on me doit.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une facture ou une facture d'acompte émise `Quand` j'enregistre un paiement daté, avec sa somme et son **moyen** choisi dans la liste du profil `Alors` il s'ajoute à la liste des paiements de cette facture, et le contenu de la facture ne change pas (G1).
  - `Étant donné` une somme `Quand` je la saisis `Alors` elle suit la même forme qu'un prix (FR-033) : entier d'unités mineures de la monnaie de la facture, dont le nombre de décimales vient du profil.
  - `Étant donné` un **droit sur l'encaissement** actif au profil (P9) dont la condition est remplie par ce paiement (moyen, montant, document) `Quand` le paiement est enregistré `Alors` le droit est calculé par le service avec les valeurs du profil **à la date du paiement**, gardé avec le paiement (valeurs qui ont servi comprises), montré au professionnel, et **la facture et son total ne changent pas**.
  - `Étant donné` un profil qui ne dit pas si un droit naît par paiement ou par document (P9 « non renseigné ») `Quand` une facture reçoit plusieurs paiements qui le déclenchent `Alors` la règle d'attente écrite au profil s'applique, et elle est nommée comme telle à l'écran.
  - `Étant donné` un paiement enregistré par erreur `Quand` je veux le retirer `Alors` je l'annule par un paiement de contre-passation ; rien n'est effacé.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — un paiement ; plusieurs paiements ; paiement par un moyen qui déclenche un droit sur l'encaissement et par un moyen qui n'en déclenche pas, avec les valeurs attendues du profil.
  - `@negative` — paiement sur un brouillon ; date mal formée ; somme négative ou nulle ; moyen inconnu du profil ; somme plus fine que l'unité mineure ; paiement sur une facture entièrement couverte par ses avoirs (refusé : **proposition du PM**).
  - `@edge` — somme supérieure au reste dû (acceptée avec un avertissement : **proposition du PM**) ; date dans le futur (refusée) ; document juste au seuil d'un droit sur l'encaissement ; plusieurs paiements qui déclenchent le même droit ; contre-passation d'un paiement qui avait fait naître un droit ; paiement par un moyen dont le profil ne dit pas s'il déclenche le droit (aucun droit calculé, G7).
  - `@security` — facture d'un autre inaccessible ; un paiement ne se modifie ni ne se supprime (ajout seul) ; le droit sur l'encaissement n'est jamais repris de l'écran.
- **Fondement** : P1, P9, P10 ; G1, G6, G7.
- **Capacité du Brief rattachée** : §7.10.
- **Questions ouvertes qui peuvent changer une valeur, pas l'exigence** : R4 (monnaie électronique au regard du droit sur l'encaissement ; plusieurs paiements en espèces).

#### FR-056 — Voir si une facture est payée · `[FABRICABLE]` · story 6.7 · *complétée en 0.3*
- **En tant que** professionnel **je veux** voir pour chaque facture si elle est non payée, payée en partie ou payée **afin de** relancer les bons clients.
- **Règle** : **défaut de produit**, pas une règle réglementaire (ADR-016, point 2 ; ni le 06 ni le complément n'en ont) : l'état se déduit en comparant la somme des paiements enregistrés au **net à payer attendu** de l'instantané, qui est le total dû quand aucune retenue ne s'applique. Il n'est jamais gardé.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` une facture émise sans paiement `Quand` je la consulte `Alors` elle est « non payée ».
  - `Étant donné` des paiements dont la somme est positive et inférieure au net à payer attendu `Quand` je la consulte `Alors` elle est « payée en partie », avec le reste dû.
  - `Étant donné` des paiements dont la somme atteint le net à payer attendu `Quand` je la consulte `Alors` elle est « payée ».
  - `Étant donné` une facture adressée à un client dont la qualité déclenche une retenue (FR-071) `Quand` le client paie le net à payer attendu `Alors` elle est « payée », pas « payée en partie ».
  - `Étant donné` une facture `Quand` je tente de saisir son état `Alors` aucun moyen ne le permet (invariant I8).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — non payée, payée en partie, payée ; avec et sans retenue.
  - `@negative` — état envoyé par l'écran : refusé ; état demandé pour un brouillon : aucun.
  - `@edge` — paiement exactement égal au net à payer attendu ; trop-perçu ; contre-passation qui fait redescendre l'état ; droit sur l'encaissement enregistré (sans effet sur l'état : il ne touche pas le total facturé) ; facture couverte en partie par un avoir (voir la question N12).
  - `@security` — aucun moyen de forcer l'état de paiement depuis l'écran ; état calculé par le service seul.
- **Fondement** : défaut de produit (ADR-016, point 2) ; P9 (retenues) ; G6.
- **Capacité du Brief rattachée** : §7.10 ; invariant I8.
- **Question ouverte (N12)** : effet d'un avoir partiel sur l'état de paiement et sur le reste dû. **Proposition du PM** : le reste dû est le net à payer attendu de la facture moins celui de ses avoirs émis. Au PO.

#### FR-057 — Émettre une facture d'acompte · `[FABRICABLE]` · story 6.9 · *ajoutée en 0.3*
- **En tant que** professionnel **je veux** demander une part du prix avant d'avoir livré ou fini **afin de** financer le travail en cours.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un profil qui offre la facture d'acompte (P7) `Quand` je prépare une facture `Alors` je peux choisir « facture d'acompte », à partir d'un devis accepté (elle en garde la trace) ou sans devis ; `Quand` le profil ne l'offre pas `Alors` ce type n'est proposé nulle part.
  - `Étant donné` une facture d'acompte `Quand` je la prépare `Alors` elle suit les règles d'un brouillon de facture (FR-051) : lignes, prix, traitements, montants calculés par le service.
  - `Étant donné` une facture d'acompte complète `Quand` je l'émets `Alors` elle est un document émis comme une facture (FR-052) : avertissement de non-certification sur un profil non raccordé (FR-072), référence de la suite que le profil donne à ce type (P8, G3), instantané (G4), interdictions contrôlées (G8).
  - `Étant donné` les **mentions propres** de la facture d'acompte `Quand` le profil ne les renseigne pas (P7 « non renseigné ») `Alors` seules les mentions que le profil donne s'impriment, et aucune n'est inventée (G7).
  - `Étant donné` un devis qui a des factures d'acompte émises `Quand` je prépare ou émets sa facture finale `Alors` les factures d'acompte restent liées au devis et à la facture finale ; **tant que le profil ne dit pas comment la facture finale reprend les acomptes** (P7 « non renseigné »), le service **ne déduit rien par calcul** et me prévient que la reprise n'est pas encore réglée.
  - `Étant donné` une facture d'acompte émise `Quand` je veux la corriger ou l'annuler `Alors` le seul chemin est l'avoir (FR-053, FR-054).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — facture d'acompte émise depuis un devis accepté, sur le profil du Niger ; paiement enregistré dessus (FR-055).
  - `@negative` — type demandé sur la fixture France (non offert : refusé) ; facture d'acompte sur un devis non accepté ; brouillon incomplet.
  - `@edge` — plusieurs factures d'acompte sur un même devis ; facture finale préparée après des acomptes (aucune déduction calculée, avertissement montré) ; avoir sur une facture d'acompte.
  - `@security` — facture d'acompte d'un autre inaccessible ; aucun libellé de mention propre à un pays dans le code (FIS1) ; aucune déduction d'acompte envoyée par l'écran n'est reprise.
- **Fondement** : P7, P8, P12 ; G1, G2, G3, G4, G7, G8.
- **Capacité du Brief rattachée** : aucune capacité du brief ; **née du mandat et de l'ADR-016** (P7, type offert au Niger, compl. 2.1).
- **Question ouverte** : R8 (mentions propres et reprise sur la facture finale). **Risque produit nommé** : tant que R8 est ouverte, une facture finale ne montre pas les acomptes déduits ; offrir ce type à de vrais utilisateurs avant la réponse est déconseillé (pièce à ajouter à l'arbitrage « données réelles »).

#### FR-058 — Tenir le registre des avoirs · `[FABRICABLE]` · story 6.8 · *ajoutée en 0.3*
- **En tant que** professionnel **je veux** consulter et exporter le registre de mes avoirs quand la règle de mon pays l'exige **afin de** le présenter à l'administration sans le tenir à la main.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un profil qui exige un registre des avoirs (P13) `Quand` j'ouvre le registre `Alors` je vois une ligne par avoir émis, avec **les colonnes que le profil exige** et dans l'ordre du profil, tirées des **instantanés** des avoirs et de leurs factures d'origine, et de rien d'autre (G4).
  - `Étant donné` une colonne exigée dont la donnée n'est pas collectée ou est « non renseignée » (par exemple une pièce que R9 suspend) `Quand` le registre s'affiche `Alors` la colonne existe et la case est marquée « non collectée », sans valeur inventée.
  - `Étant donné` le registre `Quand` je choisis une période et que je l'exporte `Alors` j'obtiens un fichier dans un format structuré et un fichier imprimable, identiques au registre affiché.
  - `Étant donné` un profil qui n'exige pas de registre `Quand` j'ouvre le service `Alors` le registre n'est pas proposé ; les avoirs restent visibles dans le suivi (FR-061).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — registre de plusieurs avoirs sur le profil du Niger, comparé aux valeurs attendues ; export.
  - `@negative` — registre demandé sur un profil qui ne l'exige pas ; période mal formée.
  - `@edge` — aucun avoir (registre vide, valide) ; avoir émis puis fiche client modifiée (le registre montre l'instantané, pas la fiche) ; période à cheval sur deux années ; révision du profil qui ajoute une colonne (les avoirs déjà émis montrent la case « non collectée »).
  - `@security` — registre limité aux avoirs du compte ; aucune donnée personnelle hors de ce que le profil exige ; l'export n'est accessible qu'au propriétaire connecté.
- **Fondement** : P13 ; G4, G7.
- **Capacité du Brief rattachée** : aucune capacité du brief ; **née du mandat et de l'ADR-016** (P13 ; registre spécial des avoirs au Niger, compl. 2.1).
- **Note** : c'est une **lecture** des documents émis, pas une donnée de plus (architecture v0.5, table `document_emis`).

### Module : Suivi d'activité

#### FR-060 — Accueil : reprendre là où j'en étais · `[FABRICABLE]` · stories 7.1, 2.2 (guide d'un compte neuf), 7.4 (ce qui attend une action), 6.7 (factures)
- **En tant que** professionnel **je veux** voir en arrivant ce qui attend une action, mes documents récents et le raccourci « nouveau devis » en premier **afin de** reprendre mon travail en un geste.
- **Critères d'acceptation (Gherkin)** (défaut N11) :
  - `Étant donné` des brouillons et des clients `Quand` j'arrive sur l'accueil `Alors` « nouveau devis » est le premier geste proposé, et je vois les plus récents, avec pour chaque brouillon son client (ou « à rattacher ») et sa date.
  - `Étant donné` des devis envoyés sans réponse et des factures non payées ou payées en partie (dès que les stories 7.4 et 6.7 existent) `Quand` j'arrive sur l'accueil `Alors` ils apparaissent comme ce qui attend une action.
  - `Étant donné` un compte neuf `Quand` j'arrive sur l'accueil `Alors` je suis guidé vers mes premières actions : décrire mon entreprise, choisir mon pays et mon régime, ajouter un client.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — accueil avec des brouillons et des clients ; puis avec des documents qui attendent une action.
  - `@negative` — un brouillon supprimé entre-temps n'apparaît plus.
  - `@edge` — compte vide ; un seul élément ; un brouillon en attente d'enregistrement en ligne est signalé comme tel.
  - `@security` — l'accueil ne montre que mes données.
- **Capacité du Brief rattachée** : §7.1 ; défaut N11.
- **Découpe** (backlog v0.4) : 7.1 livre la part « brouillons et clients » ; 2.2, le guide d'un compte neuf ; 7.4, « ce qui attend une action » et les documents récents ; 6.7, la part « factures ».

#### FR-061 — Suivre ses documents émis et leurs états · `[FABRICABLE]` · stories 7.2, 6.7, 6.5 (et 6.4, 6.9 pour leur type)
- **En tant que** professionnel **je veux** voir mes devis envoyés, mes factures, factures d'acompte et avoirs émis avec leur état **afin de** savoir ce qui attend une réponse ou un paiement.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` des documents émis `Quand` j'ouvre le suivi `Alors` je vois chacun avec son type, sa référence, son client tel que l'instantané le porte, son état, et, pour une facture, son état de paiement (FR-056).
  - `Étant donné` une facture couverte par des avoirs `Quand` je la vois dans le suivi `Alors` ses avoirs y sont liés.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — liste des documents émis, filtrée par type.
  - `@negative` — aucun document émis (message clair).
  - `@edge` — nombreux documents ; devis dont la validité vient de passer ; facture « annulée » par avoir total.
  - `@security` — uniquement mes documents.
- **Fondement** : G4 (lecture de l'instantané) ; P8.
- **Capacité du Brief rattachée** : §7.1.

#### FR-062 — Voir les sommes en jeu · `[FABRICABLE]` · story 7.3 · *complétée en 0.3*
- **En tant que** professionnel **je veux** voir ce qui me reste à encaisser **afin de** piloter mon activité.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` des factures émises non payées ou payées en partie `Quand` j'ouvre les sommes en jeu `Alors` je vois le total qui reste à encaisser, calculé par le service sur le **net à payer attendu** de chaque facture moins ses paiements (G6), dans la monnaie du profil.
  - `Étant donné` des devis envoyés sans réponse `Quand` j'ouvre les sommes en jeu `Alors` je vois à part le total dû de ces devis, sans le mêler à ce qui reste à encaisser.
  - `Étant donné` un montant qui dépend d'une valeur « non renseignée » `Quand` les sommes s'affichent `Alors` il n'est pas compté, et l'écran dit combien de documents sont laissés de côté (G7).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — sommes en jeu d'un compte fourni, comparées à un calcul attendu.
  - `@negative` — aucun document : sommes nulles, dites comme telles.
  - `@edge` — facture avec retenue (le net à payer compte, pas le total dû) ; facture couverte en partie par un avoir (N12) ; trop-perçu ; droit sur l'encaissement (non compté : il ne touche pas le total facturé).
  - `@security` — uniquement mes données ; aucune somme reprise de l'écran.
- **Fondement** : P1, P9 ; G6, G7 ; défaut de produit (état de paiement).
- **Capacité du Brief rattachée** : §7.1 ; invariant I10.

#### FR-063 — Exporter les factures d'une période pour son comptable · `[FABRICABLE]` · stories 7.5, 6.9 (facture d'acompte) · *ajoutée en 0.4, complétée en 0.4.1, précisée en 0.5*
- **En tant que** professionnel **je veux** obtenir en une fois les factures d'une période, en un fichier tableur et avec leurs documents **afin de** les remettre à mon comptable sans les recopier.
- **Portée** (défaut Q12, dans sa lettre) : un **export**, pas un accès donné au comptable. Il porte sur les **factures** émises ; **proposition du PM, à valider** : les factures d'acompte et les avoirs émis dans la période y entrent aussi, chacun avec son type, puisqu'un comptable ne peut pas lire une facture sans ses avoirs.
- **Forme** *(0.4.1)* : fixée par l'**ADR-020** : une archive (le conteneur et le manifeste de l'ADR-018) qui porte un tableau CSV, une ligne par document, le fichier présentable de chaque document et un fichier d'accompagnement en français ; ce PRD ne recopie pas les règles de forme. La forme du tableau (séparateur, encodage, montants en entiers d'unités mineures avec la monnaie et le nombre de décimales, sans ventilation par taxe) est un **défaut réversible, à confirmer par un comptable** qui travaille au Niger : **question R21**, § 12.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` des documents émis `Quand` je choisis une période et je demande l'export `Alors` j'obtiens un fichier tableur avec **une ligne par document émis** dans la période (colonnes **proposées par le PM, à valider** : type, référence, date d'émission, client, totaux, net à payer attendu s'il existe, état de paiement à la date de l'export), tiré des **instantanés**, sauf l'état de paiement (critère suivant), et le fichier présentable de chaque document.
  - *(0.4.1)* `Étant donné` un document exporté `Quand` sa colonne « état de paiement » est écrite `Alors` c'est la **seule** qui ne vient pas de l'instantané : elle est **déduite, à la date de l'export**, des paiements enregistrés (en ajout seul) et du net à payer attendu de l'instantané, jamais lue d'une valeur gardée (FR-056) ; le fichier d'accompagnement dit à quelle date elle vaut.
  - `Étant donné` un montant `Quand` il est exporté `Alors` il est celui de l'instantané, au chiffre près, avec sa monnaie ; aucun montant n'est recalculé.
  - `Étant donné` une valeur « non renseignée » `Quand` le document est exporté `Alors` *(0.4.1)* sa cellule est **vide, jamais zéro**, et le fichier d'accompagnement le dit ; un montant nul s'écrit zéro (G7).
  - `Étant donné` une période sans document `Quand` je l'exporte `Alors` j'obtiens un export valide et vide, dit comme tel.
  - *(0.5)* `Étant donné` une période de **plus de 366 jours** `Quand` je demande l'export `Alors` il est refusé avec un message, et rien n'est produit (ADR-020 : choix réversible de l'Architecte, réglable).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — export d'un mois avec factures, facture d'acompte et avoir, sur le profil du Niger ; montants comparés aux instantanés.
  - `@negative` — période mal formée ; fin avant le début ; *(0.5)* période de 367 jours (refusée) ; demande sans session.
  - `@edge` — période à cheval sur deux années ; *(0.5)* période de 366 jours exactement (acceptée) ; document émis le dernier jour de la période (date calendaire dans le fuseau du profil, P14) ; facture « annulée » par avoir total ; très nombreux documents ; facture avec retenue (net à payer distinct).
  - `@security` — l'export ne contient que les documents du compte ; accessible à son seul propriétaire connecté ; aucune donnée hors des instantanés, à **une exception nommée** : l'état de paiement, déduit des paiements enregistrés (*(0.4.1)*, ADR-020, point 3) ; aucune colonne nommée d'après une taxe, un identifiant ou un prélèvement d'un pays (les libellés viennent du profil : FIS1).
- **Fondement** : G4, G7 ; P1, P14.
- **Capacité du Brief rattachée** : §7.1, §7.11 ; **défaut Q12** (question Q12 du brief).
- **Hors de cette exigence** : un accès donné au comptable (défaut Q12) ; le registre des avoirs (FR-058), qui a sa propre forme quand le profil l'exige.

### Module : Conformité au profil du pays *(nouveau en 0.3)*

#### FR-070 — Ce qu'un profil interdit à un régime ne s'émet pas · `[FABRICABLE]` · stories 4.5, 4.6, S0.20 (contrôle), 6.3 (émission) · *ajoutée en 0.3*
- **En tant que** professionnel **je veux** que le service m'empêche d'émettre un document que la loi de mon pays interdit à mon régime **afin de** ne jamais commettre, par le service, une infraction que je ne connais pas.
- **Ce que c'est** : une **exigence de conformité**, pas une préférence d'affichage. Masquer à l'écran ne suffit pas : l'interdiction est contrôlée à l'émission (G8). Chaque régime d'un profil porte une liste d'**interdictions** (P3) : ce que son document ne peut pas porter (une ligne, un taux, un montant, une mention, un libellé).
- **Cas qui fait naître l'exigence** (ADR-016, point 10, P3 ; compl. 1.2 et 3.1) : au Niger, le profil interdit au régime qui ne facture pas la taxe de porter quoi que ce soit de la taxe sur la valeur ajoutée sur son document ; le faire est un délit. La fixture France a une liste vide. L'exigence ne recopie pas ces interdictions : elle les lit du profil.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un régime qui ne facture pas la taxe `Quand` je prépare un document `Alors` aucun champ de taxe n'existe (par le type : FR-034), et aucun montant de taxe n'est calculé (FR-035).
  - `Étant donné` un document prêt à être émis `Quand` je confirme l'émission `Alors` le service contrôle **tout ce qu'il écrit** sur le document (lignes, totaux, libellés, mentions, gabarit) contre les interdictions du régime, **avant de sceller l'instantané**.
  - `Étant donné` un document qui toucherait une interdiction `Quand` le contrôle échoue `Alors` l'émission est refusée avec un message qui nomme l'interdiction, rien n'est émis et aucune référence n'est consommée.
  - `Étant donné` un régime qui porte des interdictions `Quand` je saisis un texte libre (désignation, note, conditions) `Alors` l'écran me prévient que ce texte n'est pas contrôlé et qu'il ne doit pas contenir ce que mon régime interdit (**limite nommée** : le service ne lit pas le texte libre).
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — document d'un régime à interdictions émis sans rien d'interdit ; même document sur la fixture France (liste vide, rien de refusé).
  - `@negative` — traitement de taxe envoyé directement au service pour un régime qui l'interdit : refusé ; mention interdite introduite dans un instantané d'essai : émission refusée, nommée.
  - `@edge` — régime changé entre le brouillon et l'émission (le contrôle porte sur le régime du jour de l'émission) ; révision du profil qui ajoute une interdiction (un brouillon conforme hier est refusé aujourd'hui, avec le nom de l'interdiction) ; avoir et facture d'acompte d'un régime à interdictions.
  - `@security` — **un cas `@security` par interdiction de chaque profil livré**, dans la suite commune (ADR-016, point 8) ; aucun contournement par le contrat (champ inconnu refusé) ; le gabarit n'affiche aucun bloc de taxe que l'instantané ne porte pas.
- **Fondement** : P3 ; G8 ; ADR-016, points 2 et 4 (« Régime qui ne facture pas la taxe »).
- **Capacité du Brief rattachée** : aucune capacité du brief ; **née du mandat et de l'ADR-016** (G8, amendement 1).

#### FR-071 — Prélèvements du profil et net à payer distinct du total dû · `[FABRICABLE]` · stories 4.11 (ajouté au dû, net à payer), 6.13 (droit sur l'encaissement), 6.7 (état sur le net à payer) · *ajoutée en 0.3*
- **En tant que** professionnel **je veux** que mes documents portent les prélèvements que la règle de mon pays impose, et que le service sache ce que mon client me paiera réellement **afin de** facturer juste et de savoir si je suis payé.
- **Trois natures de prélèvements** (P9), lues du profil, jamais écrites dans le code : **ajouté au dû à l'émission** ; **retenu par le client au paiement** ; **droit sur l'encaissement**. Chacun est « actif » ou « déclaré, inactif ».
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un prélèvement actif **ajouté au dû** dont la condition est remplie (déclaration de l'émetteur, P5 ; identifiant ou qualité du client, P6 ; nature de la ligne) `Quand` le document est calculé `Alors` le prélèvement apparaît sur une **ligne distincte**, sous le **libellé du profil**, calculé sur l'assiette et au taux du profil, arrondi une fois, et il entre dans le **total dû**.
  - `Étant donné` une **retenue du client** active dont la condition est remplie à l'émission (qualité du client, P6) `Quand` le document est calculé `Alors` le **net à payer attendu** (total dû moins les retenues) est un champ **distinct** du total dû, gardé dans l'instantané et montré à l'écran ; `Quand` aucune retenue ne s'applique `Alors` ce champ est **absent**, pas égal au total dû.
  - `Étant donné` un net à payer attendu `Quand` le document est rendu `Alors` il ne s'imprime que si le profil le prévoit pour ce type de document (P7) ; « non renseigné » : il n'est pas imprimé (G7 ; question R4).
  - `Étant donné` un **droit sur l'encaissement** `Quand` un document est émis `Alors` il n'apparaît dans aucun total du document ; il ne naît que d'un paiement enregistré (FR-055).
  - `Étant donné` un prélèvement **« déclaré, inactif »** `Quand` un document est calculé `Alors` il n'entre dans aucun calcul et n'apparaît sur aucun document.
  - `Étant donné` une exclusion ou une dispense que le profil permet à l'émetteur de **déclarer** pour un document `Quand` je la déclare `Alors` elle est gardée dans l'instantané avec ce qui l'a motivée, et le service ne la vérifie pas.
  - `Étant donné` un document émis `Quand` on relit son instantané `Alors` on y trouve, pour chaque prélèvement appliqué, les valeurs qui ont servi et ce qui l'a déclenché.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — prélèvement ajouté au dû déclenché par une déclaration de l'émetteur ; retenue du client déclenchée par sa qualité, net à payer attendu distinct ; les deux sur le profil du Niger, comparés aux valeurs attendues du profil.
  - `@negative` — prélèvement inactif : aucun effet ; prélèvement dont la condition n'est pas remplie : aucun effet ; net à payer envoyé par l'écran : ignoré.
  - `@edge` — liste vide (fixture France) : aucune ligne de prélèvement, aucun net à payer ; plusieurs prélèvements sur un même document ; assiette « toutes taxes » et assiette « hors taxe » ; seuil atteint exactement ; taux qui dépend de la présence d'un identifiant du client ; qualité du client retirée après l'émission (le document émis ne change pas).
  - `@security` — aucun libellé, taux, seuil ni nom de prélèvement dans le code, le contrat ou l'écran (FIS1) ; le professionnel ne peut ni ajouter ni retirer un prélèvement actif autrement que par les déclarations que le profil prévoit ; aucun montant de prélèvement repris de l'écran.
- **Fondement** : P5, P6, P7, P9 ; G4, G6, G7 ; chaîne du socle, étapes 6 à 9 (ADR-016, point 4).
- **Capacité du Brief rattachée** : aucune capacité du brief ; **née du mandat et de l'ADR-016** (amendement 1 : trois natures, net à payer).
- **Questions ouvertes qui peuvent activer un prélèvement, pas changer l'exigence** : R4.

#### FR-072 — Avertir et marquer tant que le dispositif d'émission certifiée n'est pas raccordé · `[FABRICABLE]` · stories 6.10 (avertissement), 6.14 (termes interdits), 6.11 (mention sur le document rendu), 6.5 (avoir), 5.7 (page du lien d'une facture), 6.9 (facture d'acompte) · *ajoutée en 0.3*
- **En tant que** professionnel **je veux** savoir, avant chaque émission, que le document que je vais produire n'est pas une facture certifiée **afin de** ne pas croire, ni faire croire à mon client, que je suis en règle avec l'obligation de certification de mon pays.
- **Quand elle s'applique** : quand le profil du pays déclare son dispositif d'émission certifiée **« requis, non raccordé »** (P12). C'est le cas du profil du Niger (ADR-016, points 6 et 10) ; l'obligation y vise tous les régimes. Elle ne s'applique pas à un profil « sans objet ». Un profil « raccordé » est hors de cette version.
- **Ce qui est couvert** : la facture, la facture d'acompte et l'avoir. **Le devis est hors certification** : il ne porte ni avertissement ni mention.
- **Les textes** (avertissement, mention, intitulé du document) **sont des textes du produit rangés dans le profil (P12)**, pas des valeurs réglementaires ; ils sont « à valider » (question R1). Aucun n'est écrit dans un écran ni dans le gabarit.
- **Critères d'acceptation (Gherkin)** :
  - `Étant donné` un profil « requis, non raccordé » `Quand` je demande l'émission d'une facture, d'une facture d'acompte ou d'un avoir `Alors` l'**avertissement du profil** m'est montré **avant** la confirmation, quel que soit mon régime, et l'émission ne se fait qu'après que je l'ai vu.
  - `Étant donné` le même profil `Quand` j'ouvre mes réglages ou la page d'information du service `Alors` l'avertissement et l'état « requis, non raccordé » y figurent.
  - `Étant donné` une facture, une facture d'acompte ou un avoir émis sur ce profil `Quand` il est rendu (FR-040) `Alors` il porte la **mention visible de non-certification du profil** et l'intitulé que le profil donne à ce type.
  - `Étant donné` ce profil `Quand` le service écrit quoi que ce soit (document, écran, courriel) `Alors` il n'écrit jamais qu'un document est certifié, homologué, conforme, accepté par l'administration ou qu'il ouvre droit à déduction, et ne montre **aucun** des éléments que le profil dit apportés par le dispositif (P7, P12 : codes, éléments de sécurité, signature), ni emplacement vide qui les imite (ils sont **absents**, pas vides).
  - `Étant donné` ce profil `Quand` le service parle de l'obligation de certification `Alors` il ne dit jamais qu'elle ne s'applique pas à un régime.
  - `Étant donné` un devis `Quand` il est envoyé ou rendu `Alors` il ne porte ni avertissement ni mention de non-certification.
- **Classes de tests (4×N — obligatoire)** :
  - `@happy` — avertissement vu puis facture émise, mention présente sur le rendu ; même parcours pour une facture d'acompte et un avoir ; pour chaque régime du profil.
  - `@negative` — émission demandée sans passer par l'avertissement (appel direct au service) : refusée ; devis : aucun avertissement.
  - `@edge` — fixture France à une date où son dispositif est « requis, non raccordé » (avertissement présent) et à une date où l'obligation n'a pas commencé (absent) ; révision du profil qui change le texte de l'avertissement (les documents déjà émis gardent la mention de leur instantané).
  - `@security` — contrôle lexical sur tout ce que le service écrit : aucun des termes interdits ci-dessus, aucun emplacement d'élément de sécurité ; aucun texte d'avertissement ou de mention dans les écrans ni le gabarit (FIS1) ; la mention ne peut pas être retirée par l'utilisateur.
- **Fondement** : P7, P12 ; G4, G7 ; ADR-016, point 6 (tableau « Le service s'interdit / Le service affiche »).
- **Capacité du Brief rattachée** : aucune capacité du brief ; **née du mandat et de l'ADR-016** (pièce C1 du registre).
- **Questions ouvertes** : R1 (libellé de la mention et intitulé du document) ; R2 (homologation) ; R10 (positionnement, § 3).
- **À connaître** : cette exigence **réduit un risque, elle ne le lève pas**. Ouvrir le service à de vrais utilisateurs au Niger reste suspendu à la pièce C1 (arbitrage « données réelles »).

## 7. Exigences non-fonctionnelles

Chaque exigence nomme sa mesure. **Les seuils sont des propositions du PM**, à valider par Gilles Maury et par l'Architecte, sauf ceux qui citent une source.

| # | Exigence | Mesure | Seuil | Source |
|---|---|---|---|---|
| NF-01 | **Téléphone d'abord** : tout parcours se fait d'une main sur un petit écran | Chaque écran utilisable sans défilement horizontal ni zoom sur un écran étroit de téléphone | Largeur de référence de l'architecture (360 px) | Registre ; brief §16 |
| NF-02 | **Réseau faible** | Poids et temps d'affichage du premier écran et de « nouveau devis » sur une connexion mobile lente simulée | Seuils proposés par l'architecture (Couche 4), à valider | Registre ; brief R11 |
| NF-03 | **Sans réseau** : un brouillon ou une fiche préparés hors connexion ne sont jamais perdus, ni enregistrés deux fois | Éléments non retrouvés en ligne, ou retrouvés en double | Proposition : zéro | Registre Q4, N1 ; FR-032, FR-024 |
| NF-04 | **Cloisonnement** | Tentatives d'accès croisé qui réussissent, sur tous les points d'échange | Zéro (invariant I11) | Brief §10, §16 |
| NF-05 | **Sécurité** au niveau CyFun® Essential | Conformité au niveau visé | Essential (défaut T8), avec l'écart tracé du second facteur (ADR-014) | Registre |
| NF-06 | **Pas de perte de données en ligne** | Fréquence des sauvegardes et délai de reprise | À fixer avec la cible ; la durée de conservation des documents émis (P11) pèse sur la sauvegarde | Brief §7.11, R12 ; ADR-016 |
| NF-07 | **Disponibilité** | Part du temps où le service répond | À fixer par Gilles Maury avec la cible | — |
| NF-08 | **Sobriété** | Volume de données échangé pour préparer un brouillon | Seuil proposé par l'architecture (Couche 4) | Registre |
| NF-09 | **Lisibilité** | Messages techniques bruts montrés à l'utilisateur | Zéro | Brief §14 |
| NF-10 | **Accessibilité** | Contrôle automatique sur chaque écran | Niveau proposé par l'architecture (WCAG 2.1 AA) | Proposition du PM |
| NF-11 | **Intégrité des documents émis** *(réécrite en 0.3, puis en 0.4)* : un document émis ne change plus ; il ne se supprime pas avant l'échéance de conservation d'un compte fermé | Tentatives qui réussissent, **par le service ou directement en base**, sur un document émis, un instantané, un paiement ou une donnée qui s'y rattache : (a) de modification ; (b) de suppression avant l'échéance de conservation d'un compte fermé, ou pour un compte actif ; (c) de suppression par un autre chemin que la tâche d'effacement | **Zéro modification, toujours ; zéro suppression avant l'échéance de conservation d'un compte fermé ; après, la seule voie est la tâche d'effacement, sous les conditions que la base vérifie** (ADR-017, point 4). Vérifiable dès la première story d'émission (S0.19 pose les refus dans leur forme finale) ; le gate `integration` le prouve dans les deux modes d'isolation | G1 (ADR-016, point 2, amendement 2) ; ADR-017, points 4 et 8 ; architecture v0.6, Couche 3 |
| NF-12 | **Règles sourcées, rangées par pays** *(réécrite en 0.3)* | (a) Valeurs de profil sans section source, sans confiance ou sans date ; (b) valeurs propres à un pays trouvées hors de son profil (gate FIS1 : lexical, structurel, par le comportement) ; (c) valeurs de profil validées par un comptable du pays | (a) **zéro** ; (b) **zéro** : FIS1 vert à chaque poussée ; (c) **toutes, avant le passage à des données réelles** dans ce pays, et **pas avant la fabrication** | Mandat ; ADR-016, points 3, 8, 9 |
| NF-13 | **Protection des données personnelles** *(réécrite en 0.3)* | Obligations de fond de la loi nigérienne sur les données (ADR-016, point 12 ; compl. 4.1, sous réserve des ordonnances non lues) : formalité préalable, autorisation pour un identifiant de portée générale, correspondant, notification des violations (NF-16), transfert vers un autre État sous autorisation, registre des opérations, droits des personnes dont la portabilité (FR-005), durées | (a) La section « Données et flux » de l'architecture, matière du dossier de formalité, **tenue à jour** à chaque story qui ajoute une donnée : écarts zéro ; (b) minimisation : téléphone du client facultatif, aucune pièce d'identité collectée tant que R9 est ouverte ; (c) **formalité accomplie** : impossible à dire aujourd'hui, le guichet est inconnu (**pièce C3**) : condition de l'arbitrage « données réelles », pas de la fabrication | ADR-016, point 12 ; architecture v0.5 ; questions R3, R11 |
| NF-14 | **Rien n'est écrasé à l'insu du professionnel** | Enregistrements qui remplacent une version plus récente sans choix du professionnel | Zéro | Registre N2 ; FR-007 |
| NF-15 | **Le service calcule seul** *(nouvelle en 0.3)* : aucun montant n'est calculé par l'écran ni sur l'appareil, en ligne comme hors réseau | (a) Montants calculés côté appareil (revue outillée du code des écrans) ; (b) montants envoyés par l'écran et repris par le service ; (c) montants montrés hors réseau | Zéro sur les trois | G6 ; architecture v0.5 (« Sans réseau, pas de totaux ») ; FR-032, FR-035 |
| NF-16 | **Prévenir les professionnels touchés par une violation de données** *(nouvelle en 0.3, réécrite en 0.4)* | (a) Capacité à dire **quels comptes** une violation touche, comptes fermés compris ; (b) délai entre la détection d'une violation et l'avertissement de chaque professionnel touché ; (c) procédure et registre des violations | (a) prouvée par un exercice ; (b) **au plus le délai E1 du profil de chaque compte touché** : un délai que fixe la **loi du pays sur les données** (pour le Niger, la source est à l'ADR-016, point 10), tenu dans la **part d'exploitation du profil** (ADR-016, point 3), jamais écrit dans le code ni dans ce PRD ; le cas où E1 est « non renseigné » est traité par la story 8.1 ; exercice compris ; un compte fermé est prévenu à l'adresse gardée (FR-009, R17) ; (c) écrits au plan de gestion des vulnérabilités | ADR-016, points 3, 10 et 12 ; ADR-017, point 3 ; architecture v0.6, Couche 7. **Lecture à valider** : le service est sous-traitant pour les fiches clients (question R11) |

## 8. Frontend UX

### Parcours par persona

**Le professionnel, première utilisation** : donne son adresse → reçoit un message → ouvre le lien et choisit son mot de passe → arrive sur un accueil qui le guide → décrit son entreprise → **choisit son pays et son régime, fait ses déclarations, saisit ses identifiants** → ajoute un premier client → prépare un premier brouillon de devis.

**Le professionnel, au quotidien** : ouvre le service → accueil → « nouveau devis » → choisit un client (ou aucun) → liste ce qu'il propose, avec ses prix → voit les montants calculés → enregistre → y revient plus tard pour compléter.

**Le professionnel, sur le terrain sans réseau** : ouvre le service sans connexion → prépare un devis sans client (lignes et prix, **sans aucun montant calculé**), note un nouveau client → voit qu'ils ne sont pas encore en ligne → retrouve le réseau → ils s'enregistrent seuls, une seule fois, les montants apparaissent → rattache le devis à son client.

**Le professionnel, sur deux appareils** : modifie une fiche alors qu'elle a changé ailleurs → voit les deux versions → garde celle qu'il veut.

**Le professionnel, du devis au paiement** : complète les prix et les traitements → envoie le devis → le remet par l'une des quatre voies → voit ou note l'acceptation → transforme en facture → **voit l'avertissement de non-certification** → émet → remet la facture → enregistre les paiements avec leur moyen → voit la facture payée.

**Le professionnel qui corrige** : ouvre une facture émise → « corriger » ou « annuler » → prépare un avoir, donne le motif → le service refuse s'il dépasse le plafond → voit l'avertissement → émet l'avoir → le retrouve au registre des avoirs.

**Le client du professionnel** : reçoit un lien → l'ouvre sur son téléphone, sans compte → voit le devis → saisit le code reçu par courriel → accepte ou refuse.

### Arborescence des pages (wireframes textuels)

| Page | Contenu |
|---|---|
| Créer un compte ; Message parti ; Choisir mon mot de passe ; Se connecter ; Mot de passe oublié / nouveau mot de passe | Inchangées depuis la v0.2 |
| Accueil | « Nouveau devis » en premier ; ce qui attend une action (devis sans réponse, factures impayées) ; documents récents ; derniers clients ; guide de démarrage si compte neuf |
| Clients — liste, fiche | Nom, type, téléphone ; boutons « modifier », « nouveau devis pour ce client » ; *(0.4)* recherche par le nom (FR-025), « retirer » (FR-027), clients archivés à part |
| Clients — nouveau / modifier | Formulaire de la fiche ; **identifiants et qualités du profil** |
| Devis — liste | Brouillons avec client (ou « à rattacher ») et date ; devis envoyés avec référence et état |
| Devis — nouveau / modifier | Client (facultatif ; sans réseau : aucun) ; lignes (désignation, quantité, unité, prix, remise, traitement, nature si le profil la demande) ; montants **calculés par le service** et dits indicatifs ; hors réseau : aucun montant, « calculé une fois en ligne » ; validité, notes, conditions |
| Devis — fiche | Lecture ; envoyer, remettre, noter la réponse, annuler, transformer en facture ; *(0.4)* « refaire un devis » (FR-080) |
| Mes prestations *(0.4)* | Liste des prestations habituelles ; ajouter, modifier, supprimer (FR-081) ; depuis un brouillon, « ajouter une prestation » ; depuis un brouillon, « nouveau client » (FR-026) |
| Export pour le comptable *(0.4)* | Période, export (FR-063) |
| Factures — liste, fiche, nouvelle | Factures et factures d'acompte, état, état de paiement ; préparer, **avertissement avant émission**, émettre, remettre, corriger, annuler ; paiements |
| Avoir — nouveau | Facture d'origine, lignes reprises, motif, plafond restant ; avertissement avant émission |
| Registre des avoirs | Colonnes du profil, période, export (seulement si le profil l'exige) |
| Paiement — nouveau | Date, somme, moyen (liste du profil), note ; droit sur l'encaissement calculé, montré |
| Sommes en jeu | Reste à encaisser ; devis en attente, à part |
| Mon entreprise | Identité et coordonnées, logo ; **pays et régime, déclarations, identifiants, références bancaires** ; numérotation (lecture, et réglages si le profil en permet) ; avertissement de non-certification si le profil est « requis, non raccordé » |
| Mon compte | Adresse du compte, changer de mot de passe, « mes données » (copie structurée), **fermer mon compte** (ce qui est effacé, ce qui est gardé et combien de temps, ressaisie du mot de passe), se déconnecter |
| Deux versions | Ma version et celle en ligne ; « garder la mienne », « garder celle en ligne » |
| Hors réseau | Bandeau sur toutes les pages ; page « il faut du réseau » à la place des listes et des fiches |
| Information sur le service | État du dispositif d'émission certifiée du profil |
| Page du lien (sans compte) | Le devis, saisie du code, « j'accepte » et « je refuse » ; pour une facture, une facture d'acompte ou un avoir, consulter et télécharger (FR-045, page : ADR-019) |

Les écrans du prototype (`app/`) servent de point de départ visuel ; ils sont rangés à part avant la première story du socle (T9/O8). Sur téléphone, le menu latéral devient une barre basse (NF-01).

**Règle d'affichage pour ce qui n'est pas renseigné** : une zone qui dépend d'une valeur « non renseignée » du profil **n'apparaît pas** (G7). On ne montre ni champ grisé, ni valeur d'exemple, ni mention « à confirmer » à un utilisateur réel. Seule exception : les cases d'une colonne exigée du registre des avoirs, marquées « non collectée » (FR-058).

### i18n

Interface en **français** (défaut Q8). Textes et formats (dates, nombres, **monnaie**) sortis du code, parce qu'ils coulissent avec le pays : la forme d'un montant vient du profil (P1). Aucun libellé propre à un pays dans les écrans (FIS1).

## 9bis. Contrat API (OpenAPI) · *API-first : de premier rang, écrit avant le code*

**Écart assumé avec le gabarit.** Le contrat est renvoyé à l'Architecte (architecture v0.6, « Contrat API ») ; ce PRD fournit la liste des échanges en langage métier.

| Module | Échanges nécessaires |
|---|---|
| Comptes et accès | Demander une inscription ; confirmer son adresse en choisissant son mot de passe ; ouvrir et fermer une session ; demander puis choisir un nouveau mot de passe ; changer son mot de passe ; télécharger sa copie ; fermer son compte |
| Profil | Lire le profil de son pays : monnaie et sa forme, régimes et leurs interdictions, traitements de taxe proposés, types d'identifiants, déclarations, qualités, natures d'opération, moyens de paiement, types de documents offerts, état du dispositif d'émission et ses textes |
| Entreprise | Lire et enregistrer l'identité ; déposer et retirer le logo ; choisir pays, régime, déclarations ; enregistrer les identifiants ; lire et régler la numérotation si le profil le permet |
| Clients | Créer (y compris une fiche notée sans réseau, sans doublon), lister, lire, modifier ; identifiants et qualités ; *(0.4)* chercher par le nom ; retirer (archiver ou supprimer), lister les archivés, rétablir |
| Devis | Créer (avec ou sans client), lister, lire **avec ses montants calculés**, modifier, supprimer un brouillon ; enregistrer en ligne un brouillon préparé hors connexion ; envoyer ; noter une réponse ; annuler ; *(0.4)* refaire un devis à partir d'un ancien ; créer, lister, modifier, supprimer une prestation habituelle, l'ajouter à un brouillon |
| Remise | Obtenir le document présentable ; le fichier ; demander l'envoi par courriel (*(0.4)* fichier joint) ; créer un lien ; lire un devis par son lien, recevoir et saisir un code, accepter ou refuser ; *(0.4)* créer et retirer le lien d'une facture, la lire et télécharger son fichier par ce lien (FR-045) (seuls échanges ouverts sans compte, avec ceux de l'inscription et du mot de passe oublié) |
| Facturation | Convertir ; créer, lire, modifier, supprimer un brouillon de facture ou de facture d'acompte ; émettre (après l'avertissement) ; marquer envoyée ; préparer et émettre un avoir avec son motif ; lire le registre des avoirs et l'exporter ; ajouter et lister des paiements avec leur moyen |
| Suivi | Lire l'accueil ; lire le suivi des documents émis ; lire les sommes en jeu ; *(0.4)* exporter les documents d'une période pour son comptable |

Règles que le contrat devra respecter : toute demande est rattachée au compte connecté et ne touche que ses données (FR-004) ; les échanges du lien, de l'inscription et du mot de passe oublié sont les seuls ouverts sans compte ; toute modification dit de quelle version elle part (N2) ; toute création peut être renvoyée sans doublon ; une erreur dit en français ce qui ne va pas ; *(0.3)* **un montant est un entier d'unités mineures, accompagné du code de sa monnaie et de son nombre de décimales** ; **un total, un net à payer, un prélèvement ou un état de paiement n'est jamais une entrée** ; le contrat ne contient **aucune liste fermée** de monnaies, de taux, de régimes, de traitements, d'identifiants, de codes de dispositif ni de types de documents propres à un pays : ils viennent du profil, lu par un échange.

## 9. Documentation Vivante (Test-Driven Emergence) · *full-stack : E2E cross-stack ; API-first : contract tests*

**Flux critiques à couvrir en E2E**

| # | Flux | Exigences |
|---|---|---|
| FC-1 | Premier usage : donner son adresse, suivre le lien reçu, choisir son mot de passe, décrire son entreprise, ajouter un client, préparer un brouillon de devis, se déconnecter, se reconnecter « sur un autre appareil » et tout retrouver | FR-001, 002, 010, 020, 030, 060 |
| FC-2 | Usage courant : depuis l'accueil, retrouver un client, le chercher par son nom, préparer un brouillon pour un client existant ou créer le client depuis le brouillon, ajouter une prestation habituelle, le reprendre, le modifier, le supprimer ; refaire un devis à partir d'un ancien ; retirer un client (supprimé sans document, archivé s'il est cité, rétabli) *(étendu en 0.5.1 : stories 3.5, 3.6, 4.13, 4.12, 3.7)* | FR-021, 030, 031, 060 ; *(0.5.1)* FR-025, 026, 081, 080, 027 |
| FC-3 | Sans réseau : couper le réseau, ouvrir le service, préparer un devis sans client (aucun montant montré) et noter un nouveau client, rétablir le réseau, les retrouver en ligne une seule fois avec leurs montants, rattacher le devis | FR-039, 032, 024, 031 ; NF-15 |
| FC-4 | Cloisonnement : deux comptes ; l'un tente de lire et de modifier les données de l'autre | FR-004 |
| FC-5 | Accès perdu : mot de passe oublié, nouveau mot de passe, reconnexion ; puis changement depuis « Mon compte » | FR-003, 006 |
| FC-9 | Deux appareils : la même fiche client, puis le même brouillon, modifiés à deux endroits | FR-007, 010, 022, 031 |
| FC-6 | Du devis à la facture payée, **sur le profil du Niger** : choisir pays et régime, chiffrer, envoyer, remettre, accepter, convertir, voir l'avertissement, émettre, remettre la facture (aussi par le lien où le client la consulte et la télécharge), encaisser, voir « payée » *(étendu en 0.5.1 : stories 4.11, 5.7)* | FR-011, 033 à 037, 040 à 042, 050, 052, 055, 056, 072 ; *(0.5.1)* FR-071, 045 |
| FC-7 | Le client ouvre le lien, saisit son code, accepte ; même parcours où il refuse | FR-044, 037 |
| FC-8 | Un document émis ne change plus, même si les fiches, le régime ou le profil changent | FR-036, 052 ; NF-11 |
| FC-10 *(0.3)* | Corriger par un avoir : avoir partiel, avoir refusé au-delà du plafond, annulation par avoir total, registre des avoirs | FR-053, 054, 058 |
| FC-11 *(0.3)* | Un régime à interdictions : préparer et émettre sans aucune taxe ; tentative de forcer une taxe refusée et nommée | FR-034, 035, 070 |
| FC-12 *(0.5.1)* | Exporter le mois pour son comptable : choisir la période, recevoir l'archive, la relire (parcours de référence de la story 7.5) | FR-063 |

**Exigences nouvelles depuis la 0.3 sans flux critique** *(0.5.1)* : **FR-009** (fermer son compte, conservation puis effacement) et **FR-057** (facture d'acompte). Aucune n'est un parcours d'usage courant que le professionnel rejoue : la fermeture est un geste unique, en partie irréversible, et l'effacement à l'échéance une tâche du service ; la facture d'acompte est une variante de l'émission. Leurs critères sont éprouvés par les cas de test de leurs stories (S0.19, 1.6, 1.7, 8.2 ; 6.9), pas par un film de la documentation vivante.

**Alignement BDD ↔ E2E** : chaque flux critique = un scénario en « Étant donné / Quand / Alors » = un test de bout en bout. Les flux qui touchent le calcul se jouent avec les valeurs attendues du profil, jamais avec des valeurs écrites dans le scénario.

## 10. Modèle de données (entités DDD → tables PostgreSQL) · *stateful uniquement* · *réécrit en 0.3*

**Écart assumé avec le gabarit** : les entités sont décrites en langage métier ; leur traduction en tables appartient à l'Architecte (architecture v0.6, Couche 3, qui fait foi ; ADR-017 pour le compte fermé).

**La forme des sommes est posée** (ADR-016, point 4) : **un montant est un entier d'unités mineures et le code de sa monnaie** ; le nombre de décimales est lu du profil, jamais supposé ; aucun nombre à virgule flottante ni décimal, en base, dans les échanges ou à l'écran. Un **taux** est un décimal exact. Une **quantité** est un décimal exact, strictement positif, jamais arrondi.

| Entité | Ce qu'elle porte |
|---|---|
| **Compte** | Adresse électronique, de quoi vérifier le mot de passe, état (en attente, actif, **fermé**), date de création ; *(0.4)* pour un compte fermé : date de fermeture, **adresse de contact** gardée pour les deux usages de R17 ; il n'a plus de quoi vérifier un mot de passe (ADR-017, points 2 et 3) |
| **Prestation habituelle** *(0.4)* | Désignation, unité, prix unitaire facultatif (montant), traitement de taxe et nature facultatifs (clés du profil) ; propre au compte (FR-081) |
| **Entreprise** (une par compte) | Identité et coordonnées, logo ; **pays** (le code d'un profil) et **régime** (une clé du profil) ; **déclarations** (clés du profil) |
| **Identifiant** | Porteur (l'entreprise ou un client), **type** (clé du profil), valeur. Aucun nom d'identifiant d'un pays n'est un nom de champ |
| **Client** | Nom, type, coordonnées (téléphone facultatif), notes ; **qualités** (clés du profil) ; *(0.4)* archivé ou non (FR-027) |
| **Brouillon** (devis, facture, facture d'acompte) | Client facultatif, état, dates, notes, conditions, version ; **code de la monnaie** du profil. **Aucun total gardé** : les montants se calculent à la lecture, à titre indicatif |
| **Ligne** | Rang, désignation, quantité, unité, **prix unitaire** (montant), **remise**, **traitement de taxe** (clé du profil, ou « non renseigné »), **nature de l'opération** (clé du profil, quand il en a besoin) |
| **Document émis** (devis, facture, facture d'acompte, avoir) | Type ; document d'origine (le devis d'une facture, la facture d'un avoir) ; **motif** (avoir) ; date d'émission ; **référence** ; **instantané** complet (profil : code, révision, empreinte ; version et empreinte du cœur ; valeurs résolues ; parties avec déclarations et qualités ; lignes ; montants, dont **total dû** et, s'il existe, **net à payer attendu**). **Ajout seul** : jamais de modification ; aucune suppression avant l'échéance de conservation d'un compte fermé, et alors par la seule tâche d'effacement (G1 amendée ; ADR-017, point 4 ; NF-11) |
| **Compteur de références** | Par compte, type de document et série, quand le service attribue la référence (P8) |
| **Certification** | Réponse d'un dispositif d'émission certifiée. **Vide** tant qu'aucun profil livré n'est raccordé |
| **Paiement** | Facture, date, montant et monnaie, **moyen** (clé du profil), note ; **droits sur l'encaissement** nés du paiement, avec les valeurs du profil qui ont servi. **Ajout seul** (une erreur se contre-passe) |
| **Registre des avoirs** | **Pas une entité** : une lecture des documents émis (FR-058) |
| **État de paiement**, **état « annulée »** d'une facture | **Jamais enregistrés** : déduits (FR-053, FR-056) |
| **Lien d'acceptation** | Devis, de quoi le reconnaître, de quoi vérifier le code, état, réponse et sa trace |
| **Lien d'une facture** *(0.4)* | Document émis, de quoi le reconnaître, état (valable, retiré) ; *(0.4.1)* valable jusqu'au (défaut : 30 jours, R20) ; forme fixée par l'ADR-019 : une table commune avec le lien d'acceptation, distinguée par l'usage « consultation » (FR-045) |
| **Remise** (trace) | Document, voie, date, destinataire |
| **Pièce d'un avoir** | **Place réservée, rien n'est collecté** tant que R9 n'est pas tranchée |
| **Profil d'un pays** | **Pas une donnée de l'utilisateur** : fichier versionné du dépôt, embarqué dans le programme, validé au démarrage ; le professionnel ne le modifie jamais |

Règles de structure : tout appartient à un compte et un seul (I11) ; l'identité, une fiche client et un brouillon portent une version (N2) ; un brouillon et une fiche préparés sans réseau ne s'enregistrent qu'une fois (N1) ; un brouillon n'a ni référence ni instantané ; « non renseigné » est une valeur à part entière, jamais confondue avec zéro ni avec un cas fiscal (G7) ; aucune colonne ne porte le nom d'une taxe, d'un identifiant ou d'un prélèvement d'un pays, ni une valeur par défaut ou une contrainte chiffrée sur un montant, une monnaie ou un taux (FIS1, structurel) ; les documents émis se conservent pendant la durée du profil, même après la fermeture du compte (G5, FR-009). Les données du prototype n'ont pas à être reprises.

## 11. Intégrations externes

| Besoin | Pourquoi | État |
|---|---|---|
| Envoi de messages électroniques | Confirmation de l'adresse (FR-001), mot de passe oublié (FR-003), remise par courriel avec le fichier joint (FR-043 ; le prestataire voit le contenu du document), code du lien (FR-044), avertissement d'une violation (NF-16) | Nécessaire dès le premier compte en ligne : prestataire et domaine d'expédition, question T3 |
| Fabrication d'un fichier à partir d'un document | FR-040 à FR-043, FR-045, FR-058, FR-063 ; FR-005 (archive : ADR-018) | Choix de l'Architecte (ADR-012) ; générateur candidat sous réserve (T13) |
| Partage depuis le téléphone | FR-042 | — |
| **Dispositif d'émission certifiée d'un pays** *(0.3)* | Certifier factures, factures d'acompte et avoirs | **Hors de cette version** : au Niger, « requis, non raccordé » ; le raccordement suppose l'homologation (pièce C1, R2) ; le socle garde le point d'extension (ADR-016, point 6) |
| Outil de saisie de l'administration *(0.3)* | — | **Pas une intégration** : question de positionnement (R10, § 3) |
| Paiement par monnaie électronique, comptabilité | — | Hors première version |

## 12. Contraintes et hypothèses

### Contraintes (tranchées, on ne les rouvre pas)

Du brief et des réponses du PO : service en ligne avec comptes · un compte = une seule personne · adresse électronique et mot de passe · brouillon de devis possible sans connexion · quatre voies de remise · gratuit d'abord · Niger en premier, téléphone d'abord · niveau CyFun® Essential · exécution en conteneur.

**Mandat du 2026-11-18** (registre), qui remplace « on avance sans attendre le comptable, mais seules les stories sans montant entrent en fabrication » et « aucune règle fiscale posée par défaut » : Gilles Maury est seul décideur ; le pilote tranche les standards de l'industrie et le réglementaire sur recherche sourcée ; **le réglementaire se construit en un socle commun et des profils par pays ; aucune valeur propre à un pays hors de son profil** ; les règles ne sont pas validées par un comptable, ce qui conditionne les données réelles, pas la fabrication.

Décisions intégrées (registre, tableau « Tranchés ») :

| Code | Décision | Où elle est intégrée |
|---|---|---|
| N1 | Sans réseau : nouveau brouillon et nouvelle fiche client ; rien de l'existant | FR-032, FR-024, FR-039 |
| N2 | Le professionnel choisit entre deux versions | FR-007 ; NF-14 |
| N3 | Lien et code | FR-044, FR-037 |
| N4 | Courriel au nom de l'entreprise, réponse chez le professionnel | FR-043 |
| O1 | Devis sans client hors réseau, rattaché au retour | FR-032, FR-031, FR-036 |
| O3 | Adresse confirmée avant d'entrer | FR-001 |
| T2 | Pas de second facteur, écart tracé | FR-002, NF-05 |
| Mandat | Socle et profils par pays | Toutes les exigences qui citent P ou G ; FR-070 à FR-072 ; NF-12 |

**Défauts annoncés par le pilote** (registre) intégrés comme critères, **renversables par Gilles Maury d'une phrase** : O9 (FR-002), N9 (FR-003), changer son mot de passe (FR-006), O2 (FR-008), Q14 (FR-009), H6 (FR-010), O10 et « ligne de devis » (FR-030), N8 et O4 (FR-037), Q16 (FR-038), O6 (FR-043), O4 et O5 (FR-044), Q15 (FR-051), N10 (module « Remise des documents » ; *(0.4)* le lien d'une facture : FR-045), N11 (FR-060), Q8 (§ 8), Q9 (FR-005), T8 (NF-05), N5/O7 (sans objet), *(0.4)* N6 (FR-025, FR-026, FR-080, FR-081), N7 (FR-027), Q12 (FR-063). Plus aucun défaut retenu n'est sans exigence.

**Défauts posés par l'ADR-017** *(0.4)*, même statut (réversibles, chacun avec sa question) : adresse d'un compte fermé (R17), qui peut demander les documents d'un compte fermé (R18), point de départ de la conservation et comptes actifs (R19) : FR-009.

**Défauts posés par les ADR-019, ADR-020 et l'architecture v0.7** *(0.4.1)*, même statut : durée du lien d'une facture, 30 jours après sa création, renouvelable (R20) : FR-045 ; forme du tableau de l'export (R21) : FR-063 ; durée de garde d'une fiche archivée, qui suit le compte (R22), le service qui choisit entre supprimer et archiver, et la fiche archivée en lecture seule : FR-027. *(0.5)* Choix réversibles de l'Architecte, réglables : au plus 20 fichiers par lien et par 24 heures (ADR-019) : FR-045 ; au plus 366 jours par export (ADR-020) : FR-063. Garde de l'architecture v0.7 (ADR-016, point 4) : aucune monnaie saisie dans une prestation, celle du profil posée par le service (FR-081), et aucun prix d'une autre monnaie repris (FR-080, FR-081).

### Hypothèses du PM : où elles en sont

| # | Hypothèse | État en 0.3 |
|---|---|---|
| H1 | Archétype « des données gardées et des écrans » | Proposé par l'Architecte (ADR-003), à valider à la signature de l'architecture |
| H2 | Un prix est un « montant » au sens du registre : le brouillon fabricable est sans prix | **Sans objet** depuis le mandat : les montants suivent le profil |
| H3 | Hors connexion, on choisit parmi ses clients | Levée, et fausse (O1) |
| H4 | Un professionnel utilise son compte sur plusieurs appareils | Levée, confirmée (N2) |
| H5 | Les zones en attente n'apparaissent pas à l'écran | **Devenue une garantie** (G7) pour ce qui est « non renseigné » au profil |
| H6 | Forme et activité sont de l'identité | **Défaut annoncé** : identité (FR-010) |

### Questions ouvertes, avec leur code

**Pour Gilles Maury, sur le produit**

| Code | Question | Ce qu'elle peut changer |
|---|---|---|
| **R10** | **Positionnement face à l'outil de saisie de l'administration** : en amont de la facture, à sa place, ou l'un puis l'autre (§ 3) | L'ordre des épopées 5 et 6 ; peut-être une exigence « suivre une facture faite ailleurs » |
| R12 | Écrire un troisième profil (le Sénégal, instruit) ? Quand ? | Un profil livré de plus ; deux options d'affichage nouvelles (montants en lettres, double exemplaire) |
| Q10 | À quoi verra-t-on la réussite à six mois | Cibles des objectifs OBJ-1 à OBJ-7 |
| N12 *(nouvelle)* | Effet d'un avoir partiel sur l'état de paiement et le reste dû. Proposition : reste dû = net à payer attendu de la facture moins celui de ses avoirs | FR-056, FR-062 |
| N13 *(nouvelle)* | Remise de ligne en montant (proposé) ou en pourcentage | FR-033 |
| N6, N7, Q12, N10 | *(0.4)* Écrits en exigences (FR-025 à FR-027, FR-045, FR-063, FR-080, FR-081) ; *(0.5)* lotis par le backlog v0.6 : à confirmer comme exigences | § 3 |
| **R20** *(0.4.1)* | **Durée de validité du lien d'une facture** (ADR-019). Défaut : 30 jours après sa création, renouvelable en redemandant un lien (l'ancien cesse alors de valoir). Plus long (jusqu'au paiement ?), plus court ? | FR-045 |
| **R21** *(0.4.1)* | **Forme du tableau lue par le comptable** (ADR-020). Défaut : CSV séparé par `;`, UTF-8 avec marque d'ordre des octets, montants en entiers d'unités mineures avec la monnaie et le nombre de décimales, une ligne par document, sans ventilation par traitement de taxe. **À faire confirmer par un comptable qui travaille au Niger** : son logiciel l'importe-t-il ? veut-il la ventilation ? | FR-063 (forme seulement : une ventilation viendrait en second tableau, additif) |
| **R22** *(0.4.1)* | **Durée de garde d'une fiche client archivée** (architecture v0.7). Défaut : elle suit le compte, sans purge avant ; effacée à la fermeture. Avec R11 (données des personnes) : faut-il une purge plus tôt ? | FR-027 ; NF-13 |
| — *(0.4.1)* | **Défauts de l'Architecte à confirmer** dans FR-027 : le service choisit seul entre supprimer (client sans document) et archiver (client cité) ; un client archivé est en lecture seule jusqu'à ce qu'on le rétablisse | FR-027 |
| N14 *(nouvelle, 0.4)* | Joindre le **lien d'acceptation** au message de remise d'un devis (FR-043) ? Additif ; en attendant, non | FR-043, FR-044 |
| — | Propositions du PM marquées dans les exigences : réinscription après fermeture (FR-009), paiement refusé sur une facture entièrement couverte, trop-perçu accepté avec un avertissement (FR-055), traitement choisi une fois en ligne (FR-032) ; *(0.4)* recherche insensible aux accents et à la casse (FR-025) ; *(0.5)* au plus 50 résultats par recherche, liste entière pour un texte vide (FR-025) ; « des documents » compte les brouillons, rétablir un client archivé, brouillon d'un client archivé encore envoyable (FR-027) ; client et date de validité non repris en refaisant un devis (FR-080) ; recherche dans les prestations (FR-081) ; avoirs signalés sur le lien d'une facture (FR-045) ; factures d'acompte et avoirs dans l'export, et ses colonnes (FR-063) | Critères de FR-009, FR-025, FR-027, FR-032, FR-045, FR-055, FR-063, FR-080, FR-081 |

**Questions de l'ADR-016 qui pèsent sur ce PRD** (détail dans l'ADR) : R1 (libellé de non-certification : FR-072) · R2 (homologation : FR-072, § 11) · R3 (lieu de conservation et transfert : FR-009, NF-13) · R4 (prélèvements inactifs, impression du net à payer : FR-055, FR-071) · R5 (forme des numéros : FR-012, FR-036) · R6 (changer de pays après un document émis : FR-011) · R7 (mode d'arrondi : FR-035) · R8 (facture d'acompte : FR-057) · R9 (pièce d'identité sur l'avoir : FR-054, FR-058) · R11 (rôle au regard de la loi sur les données, correspondant : NF-13, NF-16). Aucune ne retient la fabrication ; toutes pèsent sur l'ouverture à de vrais utilisateurs.

**Questions de l'ADR-017 qui pèsent sur ce PRD** *(0.4)*, chacune avec un défaut qui s'applique en attendant (FR-009) : **R17** (adresse d'un compte fermé, gardée pour deux usages : proportionnée au regard de la loi sur les données ? au juriste, avec R11) · **R18** (qui peut demander les documents d'un compte fermé, et par quelle procédure : au juriste) · **R19** (point de départ de la conservation ; garder au-delà de l'échéance les documents d'un compte actif : au comptable et au juriste). Aucune ne retient la fabrication ; toutes pèsent sur l'ouverture à de vrais utilisateurs. S'y ajoute un point irréversible : **allumer la tâche d'effacement** sur une instance à données réelles (arbitrage humain).

**Pour Gilles Maury, techniques, citées par ce PRD** : T3 (envoi de courriel) · T4 (cible et lieu de conservation, avec R3) · T5 (chiffrement au repos) · T7 (responsable du plan de vulnérabilités : NF-16) · T9/O8 (rangement du prototype) · T11, T12 (avant des données réelles) · T13 (générateur de fichier) · O11 (licence du projet) · Q13 (enveloppe et temps de présence).

## 13. Critères de succès MVP

### Décompte des exigences (fait foi)

| État | Nombre | Exigences |
|---|---|---|
| `[FABRICABLE]` | **54** | FR-001 à FR-012 (12), FR-020 à FR-027 (8), FR-030 à FR-039 (10), FR-040 à FR-045 (6), FR-050 à FR-058 (9), FR-060 à FR-063 (4), FR-070 à FR-072 (3), FR-080, FR-081 (2) |
| dont **nouvelles en 0.4** | **7** | FR-025, FR-026, FR-027, FR-045, FR-063, FR-080, FR-081 : *(0.5)* loties par le backlog v0.6 |
| dont **précisées en 0.5** | 5 | FR-025 (borne de 50, proposition), FR-045 (20 fichiers par 24 heures), FR-063 (366 jours), FR-080 (monnaie d'un prix repris), FR-081 (monnaie posée par le service) |
| dont **réécrites ou complétées en 0.4** | 3 | FR-005 (format : ADR-018), FR-009 (ADR-017), FR-043 (fichier joint) ; titres de toutes les exigences alignés sur le backlog v0.4 |
| dont **nouvelles en 0.3** | **6** | FR-009, FR-057, FR-058, FR-070, FR-071, FR-072 |
| dont **réécrites ou complétées en 0.3** | 25 | FR-005, 008, 011, 012, 023, 030, 032 à 038, 040, 043, 044, 050 à 056, 060, 062 ; les autres exigences touchées par le mandat (FR-041, 042, 061) reçoivent leur ligne « Fondement » |
| Exigences non fonctionnelles | **16** | NF-01 à NF-16, dont **NF-15 et NF-16 nouvelles en 0.3**, NF-11 à NF-13 réécrites en 0.3 ; **NF-11 et NF-16 réécrites en 0.4** |
### Exigence ↔ story

*(0.5)* Les numéros sont ceux du backlog **v0.6** (`03-epics-stories.md`, commits `036ec1b` et `76aaa4a`), recopiés de sa table « Traçabilité : exigence → story », dans l'ordre de fabrication ; la correspondance a été vérifiée dans les deux sens (chaque ligne de cette table est dans celle du backlog, et réciproquement ; chaque exigence que nomme la colonne « Exigences » d'une story du backlog la cite ici). Les lots se lisent dans le backlog, pas ici, pour que la traçabilité ne vive pas à deux endroits. Les anciens numéros (SP1 à SP3, stories d'avant découpe) se retrouvent par la table « Correspondance des numéros v0.3 → v0.4 » du backlog. *(0.5.1)* Revérifié, dans les deux sens, contre le backlog **v0.6.2** (commit `89937dc`) : égal ligne par ligne ; les deux notes « (et … ) » de FR-061 et NF-12, sans pendant dans le backlog, sont retirées (V6). Là où les deux tables du backlog diffèrent, ce tableau suit la traçabilité, et le titre de l'exigence nomme aussi les autres stories qui en éprouvent un critère : FR-061 (la correspondance ajoute 6.4 et 6.9 ; ils ne sont pas cités ici), FR-023 (4.11, 4.7, S2), FR-038 (5.5, 5.6), FR-053 (paiement refusé sur une facture couverte, éprouvé par 6.4).

| Exigence | Stories (backlog v0.6) |
|---|---|
| FR-001 | 1.1 |
| FR-002 | 1.2 |
| FR-003, FR-006 | 1.3 |
| FR-004 | S0.9, 1.4 |
| FR-005 | 1.5 |
| FR-007 | S1 |
| FR-008 | 4.10 |
| FR-009 | S0.19, 1.6, 1.7, 8.2 |
| FR-010 | 2.1, S4 |
| FR-011 | 2.2, 2.4, 4.7 |
| FR-012 | 2.3 |
| FR-020 | 3.1 |
| FR-021 | 3.2 |
| FR-022 | 3.3 |
| FR-023 | 3.4 |
| FR-024 | S2 |
| FR-025 | 3.5, 3.7 (client archivé), 6.2 (brouillon de facture) |
| FR-026 | 3.6, 6.2 (brouillon de facture) |
| FR-027 | S0.19 (colonne `client`), 3.7, 6.2 (brouillon de facture), 1.6 (fiche archivée effacée à la fermeture) |
| FR-030 | 4.1 |
| FR-031 | 4.2 |
| FR-032 | 4.3 |
| FR-033 | 4.4 |
| FR-034 | 4.5 |
| FR-035 | 4.6, 4.11 |
| FR-036 | S0.19, 4.7 |
| FR-037 | 4.8, 5.6 |
| FR-038 | 4.9 |
| FR-039 | S6 |
| FR-040 | 5.1, 6.11, 6.5, 6.9 |
| FR-041 | 5.2, 6.11 |
| FR-042 | 5.3, 6.11 |
| FR-043 | 5.4, 6.11 |
| FR-044 | 5.5, 5.6 |
| FR-045 | 5.5 (table `lien_document`), 5.7, 1.6 (compte fermé), 6.9 (facture d'acompte) |
| FR-050 | 6.1 |
| FR-051 | 6.2 |
| FR-052 | 6.3 |
| FR-053 | 6.4 |
| FR-054 | 6.5, 6.12 |
| FR-055 | 6.6, 6.13 |
| FR-056 | 6.7 |
| FR-057 | 6.9 |
| FR-058 | 6.8 |
| FR-060 | 7.1, 2.2, 7.4, 6.7 |
| FR-061 | 7.2, 6.7, 6.5 |
| FR-062 | 7.3 |
| FR-063 | 7.5, 6.9 (facture d'acompte) |
| FR-070 | 4.5, 4.6, S0.20, 6.3 |
| FR-071 | 4.11, 6.13, 6.7 |
| FR-072 | 6.10, 6.14, 6.11, 6.5, 5.7, 6.9 |
| FR-080 | 4.12 |
| FR-081 | 4.13, 6.2 (brouillon de facture) |
| NF-01 | S0.7, S0.13 |
| NF-02 | S0.3, S0.7, S6 |
| NF-03 | S0.12, 4.3, S2, 4.10 |
| NF-04 | S0.9, 1.4 |
| NF-05 | S0.2, S0.3, S0.8, S0.14 |
| NF-06, NF-07 | **hors du backlog** : dépendent de la cible (T4) ; préalables de la mise en ligne, portés au registre |
| NF-08 | S0.3, S0.7, S0.13, 4.1 |
| NF-09 | S0.5 |
| NF-10 | S0.13 |
| NF-11 | S0.19, 6.6, 1.7 (le seul chemin de suppression, ADR-017) |
| NF-12 | S0.15, S0.16, S0.18, S0.21 (part d'exploitation, E1) ; mesure c hors du backlog (arbitrage « données réelles ») |
| NF-13 | 3.1, 6.5, 1.5 ; mesure c hors du backlog (pièce C3) |
| NF-14 | S0.12, S1 |
| NF-15 | S0.11, S0.16, 4.6, 4.3 |
| NF-16 | S0.21 (E1), 8.1 (mesures a et b) ; mesure c au plan de gestion des vulnérabilités |
| *(socle)* cœur homologable | S0.4 (frontière), S0.17 (version, empreinte) |

### Ce que la validation par un comptable conditionne

Elle ne conditionne **aucune exigence**. Elle est une **pièce de l'arbitrage « passage à des données réelles »** dans un pays (NF-12), avec, pour le Niger : la pièce C1 (homologation, R2), la pièce C2 (lieu de conservation, R3), la pièce C3 (guichet des données personnelles), et les questions qui peuvent changer une valeur (R1, R4, R5, R7, R8, R9). Ce qu'elle reverra : les deux tableaux de l'ADR-016 (points 10 et 11).

### Succès de la première tranche

1. Les six flux FC-1 à FC-5 et FC-9 passent de bout en bout, sur un écran de téléphone.
2. *(réécrit en 0.3)* **Aucune valeur propre à un pays hors d'un profil** : le gate FIS1 est vert sur ses trois contrôles (lexical, structurel, et par le comportement : la même suite de calcul tourne sans une ligne changée sur le profil du Niger et sur la fixture France, exemple officiel compris), et la fixture France est absente du programme livré.
3. Aucun accès croisé entre deux comptes ne réussit.
4. Aucun brouillon ni aucune fiche préparés hors connexion n'est perdu, ni enregistré deux fois ; aucun montant n'est calculé hors réseau (NF-15).
5. Aucune donnée n'est écrasée à l'insu du professionnel.
6. Le PO a vu la démonstration de FC-1 à FC-3 et la valide sur preuve.

### Succès de la première version complète

1. Les flux FC-6 à FC-8, FC-10 et FC-11 passent de bout en bout, sur le profil du Niger, et la suite commune passe aussi sur la fixture France.
2. Aucun document émis ne change ; aucun ne disparaît, sinon après l'échéance de conservation d'un compte fermé et par la seule tâche d'effacement (NF-11, FR-009).
3. Chaque interdiction de chaque profil livré a son cas `@security`, vert (FR-070).
4. Les mesures OBJ-1 à OBJ-6 sont en place, avec les cibles fixées par le PO (Q10).

### Avant des données réelles (arbitrage, pas un critère de fabrication)

Validation des valeurs du profil par un comptable du pays (NF-12) · pièces C1 à C3 · relecture externe de l'authentification et du cloisonnement (T11) · fermeture de l'état par défaut des connexions (T12) · chiffrement au repos (T5) · responsable du plan de vulnérabilités et procédure de violation (T7, NF-16) · licence du projet (O11) · réponse à R8 avant d'offrir la facture d'acompte · positionnement (R10) · *(0.4)* R17 à R19 (compte fermé) et l'allumage de la tâche d'effacement (point irréversible, FR-009).

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
