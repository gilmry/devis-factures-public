# Product Brief — Devis-Factures

> **État au 2026-11-19** : ce brief est l'entrée de la conception, il n'est pas réécrit. Ce qui fait foi depuis : le PRD v0.5 (`02-prd.md`), les réponses du PO au registre (`PROJET.md`) et le référentiel réglementaire (`06-*`). En particulier, le § 12 (post-MVP) est dépassé : l'avoir, l'export pour le comptable et les profils par pays sont dans le périmètre du PRD v0.5.

*Livrable de l'Analyste · TOGAF Phase A (Vision) · rédigé le 2026-11-18 · **à valider par le PO** (le porteur du projet pour le produit et le métier, Gilles Maury pour la méthode et la technique).*

## Comment lire ce document

Chaque affirmation porte une étiquette qui dit d'où elle vient :

| Étiquette | Sens |
|---|---|
| **[Doc]** | Établi par les documents du dépôt (`README.md`, `MVP.md`, `lib/types.ts`, écrans du prototype). La source est citée. |
| **[PO]** | Tranché par le PO le 2026-11-18 (registre `PROJET.md`). On ne le rouvre pas. |
| **[Hyp]** | Hypothèse à vérifier. Personne ne l'a encore confirmée ; elle ne vaut pas décision. |
| **[Question Qn]** | Les documents sont muets. La question est posée au PO en fin de document (§ Questions au PO). |

Quelques mots de méthode reviennent : une **story** est une petite tranche de travail livrable et vérifiable ; un **ADR** est la trace écrite d'une décision importante et de ses raisons ; le **CSI** est le suivi qui recale les estimations à mesure que le projet avance ; un **endpoint** est un point d'échange entre les écrans et le service (il sert ici à mesurer la taille du projet).

Deux règles tiennent tout le document :

1. **Aucune règle fiscale ou comptable n'est décidée ni posée par défaut.** Les huit points de `MVP.md` §12 restent « à confirmer par un comptable local ». Ce brief ne propose aucune valeur (ni devise, ni taux, ni arrondi, ni format).
2. **Aucune pile technique n'est choisie ici.** Les technologies du prototype et la mention de Supabase dans le `README.md` sont des idées du prototype, pas des contraintes.

Rappel sur le prototype **[Doc — README §3, écrans]** : il n'est pas en production et garde ses données dans le navigateur. Ce qui fonctionne réellement : créer, consulter et modifier des fiches clients ; créer et modifier des brouillons de devis. Les écrans Factures, Paramètres, Sauvegarde et Tableau de bord sont des maquettes avec des données d'exemple et des boutons inactifs. Il sert d'entrée à la conception, rien de plus.

---

## 1. Vision

Permettre aux indépendants, artisans, TPE et PME du Niger de gérer leurs clients, d'établir leurs devis et leurs factures et de suivre leur activité, depuis leur téléphone, avec un service en ligne où chacun a son compte et retrouve ses données.

- Public et objet : **[Doc — README, objectif]**.
- Niger d'abord, téléphone d'abord : **[PO]** (et README).
- Service en ligne avec comptes : **[PO]**.

## 2. Stakeholders

| Qui | Rôle | Source |
|---|---|---|
| Le professionnel (indépendant, artisan, TPE, PME) | Utilise le service ; c'est pour lui qu'on construit. Dans une TPE ou une PME, qui précisément (le dirigeant, un employé, plusieurs personnes) : non renseigné [Hyp] — Q2 | [Doc — README] pour les catégories |
| Le client du professionnel | Reçoit les devis et les factures. Rien ne dit qu'il utilise le service lui-même | [Hyp] — Question Q5 |
| Le porteur du projet | PO produit et métier : décide du périmètre et des règles métier, valide sur preuve | [PO] |
| Gilles Maury | PO méthode et technique : arbitre les modalités techniques, conduit la session | [PO] |
| Le comptable local | Doit confirmer les huit points fiscaux et comptables. **Pas encore identifié** dans les documents | [Doc — MVP §12] · Question Q1 |
| L'administration fiscale du Niger (DGI) | Fixe les règles que les factures devront respecter ; n'est pas un interlocuteur du projet à ce stade | [Doc — MVP §2] |
| Qui finance le projet et son exploitation | **Non renseigné par les documents** | Question Q7 |

## 3. Drivers business

Ce que les documents établissent :

- Le projet vise « une solution simple et accessible », avec une interface adaptée aux appareils mobiles **[Doc — README §1]** ; l'usage d'abord sur téléphone est confirmé **[PO]**.
- Les factures devront respecter les règles applicables au Niger, à valider avant le lancement **[Doc — README §1 et §5]**.

Ce que les documents **ne disent pas** : pourquoi maintenant, quelle taille de marché, quelle concurrence, quel modèle économique. Rien n'est supposé ici : voir Questions Q3 et Q7.

## 4. Problème

**Les documents décrivent une solution, pas le problème vécu.** On ne sait pas, à partir du dépôt, comment ces professionnels font aujourd'hui leurs devis et leurs factures, ni ce que cela leur coûte (temps, erreurs, impayés, image, difficulté avec l'administration).

Formulation provisoire, à corriger par le PO **[Hyp]** : *un professionnel nigérien n'a pas, sur son téléphone, un moyen simple de produire des devis et des factures propres, de les retrouver, et de savoir où en sont ses clients et ses encaissements.*

Tant que le PO n'a pas confirmé ou reformulé ce problème, la proposition de valeur (§5) et les mesures de succès (§17) restent des hypothèses. Voir Question Q3.

## 5. Proposition de valeur

| Ce que le service apporte | Source |
|---|---|
| Un seul endroit pour ses clients, ses devis et ses factures | [Doc — README] |
| Utilisable d'abord sur téléphone | [PO] |
| Des données gardées en ligne, attachées à un compte : on ne perd pas tout en changeant ou en perdant son téléphone | [PO] pour le compte en ligne ; le bénéfice est une déduction de l'Analyste [Hyp] |
| Un devis accepté devient une facture sans ressaisie | [Doc — README §4, MVP §3] |
| Un document envoyé ne change plus : ce que le client a reçu reste ce qui est conservé | [Doc — MVP §6 et §7] |
| Un suivi des encaissements facture par facture | [Doc — MVP §3 et §4] |
| Des documents conformes aux règles du Niger | **Objectif, pas un acquis** : dépend entièrement des huit points à confirmer par le comptable [Doc — MVP §12] |

Ce que le service apporte **de plus que l'existant** ne peut pas être affirmé tant que l'existant n'est pas décrit (Question Q3).

## 6. Personas

Les documents nomment des catégories, sans décrire de personnes. Les fiches ci-dessous sont donc incomplètes par honnêteté.

**Le professionnel qui travaille seul (indépendant, artisan)**
- Rôle : fait lui-même ses devis, ses factures et son suivi **[Doc — README]**.
- Objectifs : produire vite un devis ou une facture depuis son téléphone, retrouver ses documents, savoir qui lui doit quoi **[Hyp]**.
- Frustrations actuelles : **non renseignées** (Question Q3).

**La personne qui établit les documents dans une TPE/PME**
- Rôle : le README cite les TPE et PME comme public **[Doc]** ; qui y tient ce rôle (dirigeant, employé, plusieurs personnes) n'est pas dit **[Hyp]**.
- Objectifs et frustrations : **non renseignés**.
- Point ouvert : dans une entreprise, plusieurs personnes peuvent avoir besoin d'accéder aux mêmes clients et documents. Les documents ne le prévoient pas (Question Q2).

**Le client du professionnel (particulier ou entreprise)**
- Rôle : reçoit un devis, l'accepte ou le refuse, reçoit une facture, paie **[Doc — MVP §4 pour les statuts ; `lib/types.ts` pour particulier/entreprise]**.
- Rien n'indique qu'il se connecte au service : son acceptation serait notée par le professionnel **[Hyp]** (Question Q5).

**Le comptable**
- Rôle dans le projet : confirmer les règles **[Doc — MVP §12]**.
- Rôle éventuel dans le produit (consulter ou récupérer les factures d'un professionnel) : **non prévu par les documents** (Question Q12).

## 7. Capacités métier requises

Ordonnées de la plus facile à corriger après coup à la plus engageante.

| # | Capacité | Source | Réversibilité |
|---|---|---|---|
| 1 | Suivre son activité (documents récents, états) | [Doc — MVP §3.6] | Facile : simple lecture des données |
| 2 | Tenir son fichier clients | [Doc — README, MVP §3.2 ; fonctionne dans le prototype] | Facile |
| 3 | Décrire son entreprise (identité, coordonnées, mentions, réglages) | [Doc — MVP §3.1] | Facile tant qu'aucun document n'est émis ; ensuite l'identité est figée dans chaque document émis |
| 4 | Préparer un devis en brouillon | [Doc — MVP §3.3 ; fonctionne dans le prototype] | Facile : un brouillon se modifie et se supprime |
| 5 | Avoir un compte, s'identifier, retrouver ses données | [PO] | Moyenne : la façon de s'identifier engage les utilisateurs |
| 6 | Remettre un document à son client (document imprimable ou transmissible) | [Doc — README §4, MVP §3.7] ; le moyen de remise est ouvert (Question Q5) | Moyenne |
| 7 | Envoyer un devis et suivre sa réponse (accepté, refusé, expiré) | [Doc — MVP §4] | **Engageante** : l'envoi attribue un numéro et fige le devis |
| 8 | Transformer un devis accepté en facture | [Doc — README §4, MVP §3.4] | Engageante |
| 9 | Émettre une facture et suivre son cycle (émise, envoyée, annulée) | [Doc — MVP §3.5 et §4] | **La plus engageante** : numéro attribué, contenu figé, portée fiscale |
| 10 | Enregistrer les encaissements d'une facture, datés | [Doc — MVP §3.5] | Engageante ; la règle « payée / partiellement payée » est un point ouvert |
| 11 | Garder ses données en sécurité et pouvoir les récupérer | [Doc — MVP §11] à **réinterpréter** : avec des comptes en ligne, la forme change (Question Q9) | À définir |

Les capacités 7 à 10 touchent aux montants, à la numérotation ou à la correction des documents : elles dépendent des huit points ouverts (§ Hypothèses ouvertes).

## 8. Glossaire métier

Vocabulaire proposé pour faire loi dans tout le projet. Les définitions viennent de `MVP.md` et de `lib/types.ts`, sauf mention contraire.

| Terme | Définition |
|---|---|
| **Professionnel** | La personne ou l'entreprise qui utilise le service pour ses propres devis et factures. |
| **Compte** | Ce qui permet au professionnel de s'identifier et de retrouver ses données en ligne **[PO]**. Ce qu'un compte représente exactement (une personne ? une entreprise ?) est ouvert (Q2). |
| **Entreprise** | L'identité du professionnel telle qu'elle figure sur ses documents : nom, forme, adresse, coordonnées, identifiants, mentions. |
| **Client** | La personne ou l'entreprise à qui le professionnel adresse un devis ou une facture. De type *particulier* ou *entreprise*. |
| **Devis** | Proposition chiffrée faite à un client, avec une date de validité éventuelle. |
| **Facture** | Document qui demande le paiement d'une vente ou d'une prestation. |
| **Ligne** | Un élément d'un devis ou d'une facture : désignation, quantité, unité, prix unitaire, remise éventuelle. |
| **Brouillon** | Document en préparation : pas de numéro, modifiable, supprimable. |
| **Émission** | Le moment où un document devient officiel : *envoi* pour un devis, *émission* pour une facture. Il reçoit alors son numéro et son contenu est figé. |
| **Numéro** | Référence attribuée à l'émission, jamais avant. Le format et les obligations légales sont un point ouvert (points 7 et 8). |
| **Instantané** | Copie de l'identité du client et de l'entreprise, prise à l'émission. C'est elle qui fait foi sur le document, même si la fiche change ensuite. |
| **États d'un devis** | Brouillon, envoyé, accepté, refusé, expiré, converti (en facture). |
| **États d'une facture** | Brouillon, émise, envoyée, annulée. |
| **Paiement** (ou encaissement) | Somme reçue pour une facture, à une date donnée, avec un mode et une note éventuels. Une facture peut en recevoir plusieurs. |
| **État de paiement** | Non payée, partiellement payée, payée. Il n'est **jamais saisi à la main** : il se déduit des paiements enregistrés. La règle de déduction est un point ouvert (point 5). |
| **Conversion** | Création d'une facture à partir d'un devis accepté, en reprenant ses lignes. |
| **Annulation** | Seule façon de retirer un document émis : il est conservé, marqué annulé. Établi pour la facture ; pour le devis, les documents se contredisent (Q16). |
| **Traitement de TVA** | Indication portée par chaque ligne. Les documents prévoient plusieurs cas distincts et un cas « non renseigné » qui ne doit être confondu avec aucun autre. Leur sens exact et les taux sont un point ouvert (point 4). |
| **HT / TTC** | Termes utilisés par le prototype pour les prix et les totaux. Leur calcul est un point ouvert (points 3 et 4). |
| **NIF** | Identifiant fiscal, du professionnel et éventuellement du client. Caractère obligatoire et emplacement sur le document : point ouvert (point 7). |
| **RCCM** | Référence au registre du commerce. Même réserve (point 7). |
| **Mentions** | Textes qui doivent ou peuvent figurer sur un document. La liste obligatoire est un point ouvert (point 7). |

## 9. Bounded contexts pressentis

Les « bounded contexts » sont les grands domaines de sens du produit : à l'intérieur de chacun, les mots ont une seule définition. Découpage **provisoire**, à affiner par l'Architecte.

| Domaine | Ce qu'il couvre | Source |
|---|---|---|
| **Comptes et accès** | Créer un compte, s'identifier, garantir que chacun ne voit que ses données | [PO] — domaine nouveau, absent du prototype |
| **Entreprise** | Identité, coordonnées, mentions, réglages du professionnel | [Doc — MVP §3.1] |
| **Clients** | Le fichier clients | [Doc] |
| **Devis** | Brouillon, envoi, réponse du client, conversion | [Doc] |
| **Facturation et encaissements** | Factures, numérotation, paiements, état de paiement | [Doc] |

Le suivi d'activité (tableau de bord) est une lecture de ces domaines, pas un domaine en soi **[Hyp]**. Faut-il séparer la numérotation, ou les encaissements, dans un domaine propre : à voir par l'Architecte.

## 10. Invariants métier critiques

Règles qui ne doivent jamais être violées.

**Établies par les documents**

| # | Règle | Source | Dépend d'un point ouvert ? |
|---|---|---|---|
| I1 | Un brouillon n'a pas de numéro et n'en consomme pas ; le supprimer ne laisse aucun trou | MVP §5 | Point 8 |
| I2 | Le numéro est attribué à l'émission (envoi du devis, émission de la facture), jamais avant | MVP §5 | Point 8 |
| I3 | Devis et factures ont des numérotations séparées ; deux documents du même type n'ont jamais le même numéro la même année | MVP §5 | Points 7 et 8 |
| I4 | Un document émis ne change plus : lignes, totaux, numéro, dates, identité du client et de l'entreprise. Seuls son état et, pour une facture, ses paiements évoluent | MVP §7 | Point 6 (comment corriger) |
| I5 | Un document émis ne revient jamais à l'état de brouillon | MVP §7 | — |
| I6 | Un document émis ne se supprime pas ; il se conserve et peut seulement être annulé. **Contradiction dans les documents** : MVP §7 le dit de tout document émis, mais MVP §4 ne prévoit l'état « annulé » que pour la facture (Q16) | MVP §7, MVP §4 | Point 6 |
| I7 | Sur un document émis, c'est l'instantané qui fait foi, pas la fiche du client ni celle de l'entreprise | MVP §6 | — |
| I8 | L'état de paiement n'est jamais saisi : il se déduit des paiements enregistrés | MVP §4 | Point 5 (la règle elle-même) |
| I9 | Un traitement de TVA « non renseigné » n'est jamais interprété comme exonéré, non assujetti ou à taux zéro | MVP §8 | Point 4 |
| I10 | Aucun calcul, aucun arrondi, aucune valeur fiscale n'est appliqué tant que le comptable ne l'a pas confirmé | MVP en-tête, §9, §12 ; registre | Points 1 à 8 |

Attention : I1 à I3 décrivent ce que les documents prévoient. Ils **empêchent les doublons mais ne garantissent pas l'absence de trous** dans la numérotation (MVP §5). Si la loi exige une suite sans saut, ces règles devront être renforcées (point 8).

**Induites par la décision « comptes en ligne »** — I11 à confirmer par le PO **[Hyp]**, I12 à soumettre au comptable

| # | Règle ou question | Pourquoi elle se pose |
|---|---|---|
| I11 | Un professionnel ne voit et ne modifie que ses propres clients, devis et factures | Conséquence directe de « chaque professionnel a son compte et ses données » [PO] |
| I12 | **Question ouverte, pas une règle** : à quelle échelle la numérotation se tient-elle (chaque professionnel, chaque entreprise) ? Aucune réponse n'est proposée ici | Les documents raisonnaient pour un seul utilisateur ; avec plusieurs comptes la question apparaît. À poser au comptable avec le point 8 |

## 10bis. Flux multi-acteurs

D'après les documents, **seul le professionnel agit dans le service**. Les flux ci-dessous sont donc des hypothèses de travail.

| Capacité | Initiateur | Validateur | Consommateur | Workflow |
|---|---|---|---|---|
| Devis | Professionnel | Client, **hors du service** [Hyp] | Client | Le professionnel prépare puis envoie ; le client répond par le moyen de son choix ; le professionnel note « accepté » ou « refusé » [Doc — MVP §4 pour les états ; le reste Hyp, Q5] |
| Facture | Professionnel | Aucun dans le service | Client | Le professionnel émet (depuis un devis accepté ou directement [Doc — MVP §3, `lib/types.ts`]) puis remet la facture au client (moyen de remise : Q5) |
| Encaissement | Professionnel | Aucun | Professionnel | Le client paie hors du service ; le professionnel enregistre la somme et la date [Doc — MVP §3.5] |
| Règles fiscales | Équipe projet | **Comptable local** | Équipe projet | Chaque point ouvert est soumis au comptable ; rien n'est construit dessus avant sa réponse [Doc — MVP §12 ; registre] |

Si plusieurs personnes d'une même entreprise partagent un compte ou des données (Q2), d'autres flux apparaîtront (qui prépare, qui émet).

## 11. Fonctionnalités MVP

Le strict nécessaire pour vérifier la proposition de valeur. Liste issue de `MVP.md` §3, réinterprétée dans le cadre tranché par le PO. **C'est une proposition : le périmètre se valide par le PO.**

| # | Fonctionnalité | Source | Dépend du comptable ? |
|---|---|---|---|
| F1 | Créer son compte, s'identifier, retrouver ses données | [PO] ; « y compris depuis un autre appareil » est une déduction [Hyp] | Non |
| F2 | Renseigner l'identité de son entreprise et ses réglages | [Doc — MVP §3.1] | Oui pour les champs fiscaux et les mentions (points 4 et 7) |
| F3 | Créer, consulter, modifier ses clients | [Doc — MVP §3.2] | Non (sauf caractère obligatoire de l'identifiant fiscal du client, point 7) |
| F4 | Préparer un devis en brouillon : client, lignes, validité, notes | [Doc — MVP §3.3] | Non pour la saisie ; **oui pour tout total affiché** (points 1 à 4) |
| F5 | Envoyer un devis (numéro, contenu figé) et suivre sa réponse | [Doc — MVP §3.3, §4 à §7] | Oui (points 7 et 8) |
| F6 | Convertir un devis accepté en facture | [Doc — MVP §3.4] | Oui, par ricochet |
| F7 | Préparer et émettre une facture, suivre son cycle, l'annuler | [Doc — MVP §3.5] | **Oui, fortement** (points 1 à 4, 6, 7, 8) |
| F8 | Enregistrer les paiements d'une facture et voir son état de paiement | [Doc — MVP §3.5, §4] | Oui (points 2 et 5) |
| F9 | Obtenir un document à remettre au client (à imprimer ou à transmettre) | [Doc — MVP §3.7, README §4] | Oui pour les mentions (point 7) |
| F10 | Tableau de bord simple : documents récents et leurs états | [Doc — MVP §3.6] | Oui dès qu'il affiche un montant |
| F11 | Récupérer ses données | [Doc — MVP §3.8], **à réinterpréter** (Q9) | Non |

Conséquence à regarder en face : **sans réponse du comptable, seuls le compte (F1), les clients (F3), la récupération des données (F11), la partie non fiscale de l'identité de l'entreprise (F2) et la saisie d'un brouillon de devis sans total (F4) peuvent être construits entièrement.** Tout le reste touche à un montant, à un numéro ou à une mention. Voir Question Q1.

## 12. Fonctionnalités post-MVP

Reste hors du premier périmètre selon `MVP.md` §3 **[Doc]** :

- Facturation électronique auprès de l'administration fiscale.
- Avoirs et notes de crédit (lié au point 6 : si le comptable répond que la correction d'une facture passe par un avoir, ce sujet remonte dans le MVP).
- Paiement par mobile money intégré au service.
- Plusieurs devises.
- Comptabilité (SYSCOHADA).
- Plusieurs utilisateurs : rangé hors périmètre par `MVP.md` **sous l'ancien cadrage à utilisateur unique**. Avec des comptes en ligne, la question « plusieurs personnes pour une même entreprise » doit être reposée (Q2).

Sorti de cette liste par la décision du PO : « backend/cloud ». Le service en ligne **est** désormais le MVP **[PO]**.

Autres pays après le Niger : le PO parle de « premier marché », ce qui en suppose d'autres ; rien n'est décidé **[Hyp]**.

## 13. Dimensionnement projet

Ordres de grandeur de l'Analyste, pour situer l'effort. **Estimation**, à resserrer par l'Architecte.

| Dimension | Valeur estimée |
|---|---|
| Bounded Contexts | 5 (voir §9) |
| Entités domain estimées | 10 à 14 (compte, entreprise, client, devis, ligne de devis, facture, ligne de facture, paiement, numérotations, instantanés…) |
| Endpoints API estimés | 40 à 70 (ratio du gabarit, non compté un à un) |
| Catégorie projet | **Petit** (3 à 5 domaines) |

En clair pour le PO : un produit de petite taille par le nombre de sujets, mais dont une part importante (facture, numérotation, paiements) porte un enjeu légal.

## 14. Contraintes

| Contrainte | Contenu | Source |
|---|---|---|
| Marché | Niger en premier | [PO] |
| Usage | D'abord sur téléphone | [PO] |
| Nature du produit | Service en ligne avec comptes ; les données sont gardées en ligne | [PO] |
| Réglementation fiscale et comptable | Les règles du Niger s'appliquent ; **aucune n'est confirmée** | [Doc — MVP §2 et §12] |
| Protection des données | Le service gardera des données de personnes (clients des professionnels) et des données financières. Le cadre légal applicable au Niger **n'est pas identifié dans les documents** et n'est pas affirmé ici | [Hyp] — Q11 |
| Niveau de sécurité visé | CyFun® **Essential**, défaut de la méthode Foyer pour un produit qui garde des comptes et des données financières | [Doc — registre `PROJET.md`] |
| Exécution | Conteneur (Docker) ; le PO n'installe rien | [Doc — registre] |
| Hébergement, lieu de conservation des données | **Non renseigné** ; cible de déploiement pas encore demandée | [Doc — registre] — Q11 |
| Langue | L'interface du prototype est en français. Besoin d'autres langues : **non renseigné** | [Doc — écrans] — Q8 |
| Connexion | Un service en ligne suppose du réseau. Le comportement attendu avec un réseau faible ou absent n'est **pas renseigné** | Q4 |
| Pile technique | **Aucune imposée.** Résolue plus tard dans le parcours (phase B0) | [PO — consigne de session] |
| Archétype pressenti | *Stateful full-stack* (des données gardées + des écrans). C'est une **déduction de l'Analyste**, selon la règle par défaut de la méthode (`foyer/pilote/defaults.md`) ; le registre dit seulement « à engager par l'Architecte » | [Hyp] |

## 15. Risques

Probabilité et impact sont l'appréciation de l'Analyste. Les huit premiers risques correspondent un à un aux huit points de `MVP.md` §12 ; leur probabilité n'est pas évaluée, car l'évaluer reviendrait à préjuger de la réponse du comptable.

| Risque | Probabilité | Impact | Mitigation |
|---|---|---|---|
| R1 — La devise visée par les documents n'est pas confirmée, et la façon de la représenter non plus | Non évaluable avant l'avis du comptable | Fort | Confirmation du comptable avant toute story qui touche un montant |
| R2 — Arrondi et unités monétaires non définis (paiements compris) : des montants faux ou incohérents | Non évaluable avant l'avis du comptable | Fort | Idem ; aucun calcul avant confirmation |
| R3 — Calcul des totaux non défini (par ligne, par document, remises) | Non évaluable avant l'avis du comptable | Fort | Idem |
| R4 — Règles de TVA non définies (cas, taux, exonérations, exigibilité, assujettissement) : factures non conformes | Non évaluable avant l'avis du comptable | Fort | Idem ; aucun taux ni cas par défaut |
| R5 — Règle « payée / partiellement payée » non définie : un suivi d'encaissement trompeur | Non évaluable avant l'avis du comptable | Moyen | Idem |
| R6 — Façon de corriger une facture émise non définie : un professionnel bloqué devant une erreur, ou une correction illégale | Non évaluable avant l'avis du comptable | Fort | Réponse du comptable ; peut faire entrer les avoirs dans le MVP |
| R7 — Mentions obligatoires et format de numéro non définis : documents refusés par un client ou par l'administration | Non évaluable avant l'avis du comptable | Fort | Réponse du comptable avant de produire un document remis à un client |
| R8 — Obligation de numérotation sans saut ni doublon non confirmée : les règles actuelles n'empêchent pas les trous | Non évaluable avant l'avis du comptable | Fort | Réponse du comptable ; renforcer I1 à I3 si nécessaire |
| R9 — **Le comptable n'est pas identifié** : les huit points restent ouverts et la plus grande part du MVP ne peut pas être prête à construire | Élevée | **Bloquant** | Le PO désigne le comptable et une date (Q1) ; construire d'abord ce qui n'en dépend pas |
| R10 — Le problème réel des professionnels n'est pas documenté : on construit ce que montre le prototype, pas ce dont ils ont besoin | Moyenne | Fort | Le PO décrit la situation actuelle (Q3) ; vérifier auprès de quelques professionnels |
| R11 — Réseau faible ou coupé sur le terrain : un service en ligne inutilisable au moment de faire un devis | Moyenne [Hyp] | Fort | Le PO précise l'attente (Q4) ; l'Architecte en tire les conséquences |
| R12 — Le service garde les données financières et les clients de tiers : fuite, perte, ou un professionnel qui voit les données d'un autre | Faible à moyenne | Très fort | Invariant I11 ; niveau Essential ; sauvegardes côté service ; cadre légal à identifier (Q11) |
| R13 — Le prototype est pris pour un produit avancé alors que la facturation n'y est que maquettée | Moyenne | Moyen | Ce brief distingue ce qui fonctionne de ce qui est maquette ; sort du code décidé en phase B0 |
| R14 — Le moyen de s'identifier ne convient pas aux utilisateurs visés | Moyenne [Hyp] | Fort | Le PO précise (Q6) |
| R15 — Deux PO : une décision qui tombe entre les deux, ou deux avis contraires | Faible | Moyen | Répartition écrite au registre ; toute question nomme son destinataire |
| R16 — Modèle économique inconnu : un service en ligne a un coût récurrent que personne ne porte encore | Moyenne | Fort | Le PO précise (Q7) |

## 16. Principes d'architecture

Non-négociables **de méthode**, à confirmer par le PO méthode et technique. Aucun ne désigne une technologie.

- **Aucune règle fiscale ou comptable codée ni posée par défaut** ; une story qui en dépend n'est pas prête tant que le point n'est pas confirmé **[Doc — MVP, registre]**.
- **Les règles métier au centre**, indépendantes des écrans et du stockage ; les invariants du §10 sont garantis à cet endroit **[méthode Foyer — à confirmer]**.
- **Chacun ses données** : le cloisonnement entre professionnels est une propriété de fond, vérifiée par des tests **[Hyp, découle de PO]**.
- **Un document émis ne se réécrit pas** **[Doc — MVP §6 et §7]**.
- **Téléphone d'abord** : chaque parcours se conçoit et se vérifie sur petit écran avant le grand **[PO]**.
- **Chaque décision structurante est tracée** (ADR) et chaque résultat est vérifié par un outil, pas sur parole **[méthode Foyer]**.
- **Pile technique non choisie à ce stade** **[PO]**.

## 17. Métriques de succès

**Les documents ne fixent aucune mesure de succès.** Propositions de l'Analyste, sans valeur cible, à valider ou remplacer par le PO **[Hyp]** (Q10) :

- Nombre de professionnels qui créent un compte **et** émettent au moins un document réel.
- Nombre de professionnels encore actifs un mois après leur premier document.
- Temps nécessaire pour faire un devis complet sur un téléphone, du premier écran à l'envoi.
- Part des devis acceptés qui sont convertis en facture dans le service.
- Nombre de documents refusés ou contestés pour un défaut de forme (mention, numéro, montant).

Condition de lancement, qui n'est pas une mesure mais un préalable **[Doc — README §1]** : les huit points sont confirmés par un comptable local.

## 18. Estimation budgétaire préliminaire (point 0)

- **Échelle visée** : Scrum (une seule petite équipe) **[Hyp]**.
- **Coût superviseur** : **non chiffrable aujourd'hui.** C'est le poste dominant selon la méthode (`foyer/skills/abaque-cout-capacite.md`), mais ni le taux journalier ni le temps disponible des deux PO ne sont renseignés (Q13).
- **Coût modèle** : non chiffré ; il dépend du nombre de stories, connu après le découpage du Scrum Master. La méthode le tient pour négligeable devant le coût humain.
- **Seed** : **à froid.** La pile technique n'est pas résolue, donc aucun projet passé « à pile égale » ne peut servir de référence.
- **Target de challenge** : non fixée par le PO (Q13).

Ce que l'on peut dire sans inventer de chiffre : projet de catégorie **Petit** (§13), archétype pressenti le plus lourd de la méthode (données gardées + écrans), et une part du calendrier qui **ne dépend pas de l'équipe** mais du délai de réponse du comptable.

> Estimation = prior incertain, resserré story après story par le CSI.

---

## Hypothèses ouvertes : les huit points à confirmer par un comptable local

Repris tels quels de `MVP.md` §12 et du registre. **Aucune valeur n'est proposée.** Une story qui dépend d'un de ces points n'est pas prête à construire tant qu'il n'est pas confirmé.

| # | Point | Ce qui en dépend dans ce brief |
|---|---|---|
| 1 | Devise | Tout montant affiché ou conservé |
| 2 | Arrondi et unités monétaires, paiements compris | F4 (totaux), F7, F8, F10 |
| 3 | Calcul des totaux, par ligne et par document | F4 (totaux), F7, F10 |
| 4 | Règles de TVA : traitements, taux, exonérations, exigibilité, assujettissement | F2, F4, F7, F9 ; invariant I9 |
| 5 | Règle qui déduit l'état de paiement d'une facture | F8 ; invariant I8 |
| 6 | Correction d'une facture émise : avoir, rectification ou nouveau document | F7 ; invariants I4 et I6 ; périmètre (avoirs) |
| 7 | Mentions obligatoires et format de numéro | F2, F5, F7, F9 ; invariant I3 |
| 8 | Obligation de numérotation sans saut ni doublon | F5, F7 ; invariants I1 à I3 et I12 |

## Questions au PO

**Bloquantes : le périmètre de la suite (PRD) ne peut pas s'écrire sans la réponse.**

- **Q1 — Le comptable.** Qui est le comptable local qui confirmera les huit points, et pour quand ? En attendant sa réponse, voulez-vous que l'on prépare d'abord ce qui n'en dépend pas (compte, clients, saisie des devis), ou que l'on attende pour tout faire d'un bloc ? *(le porteur du projet)*
- **Q2 — Un compte, c'est qui ?** Un compte correspond-il à une seule personne, ou à une entreprise dans laquelle plusieurs personnes travaillent sur les mêmes clients et les mêmes documents ? *(le porteur du projet)*
- **Q3 — Le problème d'aujourd'hui.** Comment les professionnels visés font-ils leurs devis et leurs factures aujourd'hui (carnet, tableur, modèle sur téléphone, rien) ? Qu'est-ce qui leur coûte le plus : le temps, les erreurs, les impayés, l'image auprès des clients, les exigences de l'administration ? *(le porteur du projet)*
- **Q4 — Sans réseau.** Un professionnel doit-il pouvoir préparer un devis quand il n'a pas de connexion, ou accepte-t-on que le service ne fonctionne que connecté ? *(le porteur du projet)*
- **Q5 — La remise au client.** Comment un devis ou une facture arrive-t-il chez le client : papier imprimé, fichier envoyé par messagerie, courriel, lien à ouvrir ? Le client répond-il au professionnel par ses propres moyens, ou attend-on qu'il puisse accepter un devis depuis le service ? *(le porteur du projet)*
- **Q6 — S'identifier.** Avec quoi le professionnel crée-t-il son compte et s'identifie-t-il : un numéro de téléphone, une adresse électronique, autre chose ? Tous les professionnels visés ont-ils une adresse électronique qu'ils consultent ? *(le porteur du projet, puis Gilles Maury pour la modalité)*
- **Q7 — Gratuit ou payant.** Le service est-il gratuit ou payant pour le professionnel dans sa première version ? Qui finance sa construction et son fonctionnement ? *(le porteur du projet et Gilles Maury)*

**Peuvent attendre : utiles, mais la suite peut commencer sans elles.**

- **Q8 — Langues.** Le français suffit-il pour la première version ? *(le porteur du projet)*
- **Q9 — Récupérer ses données.** Maintenant que les données sont gardées en ligne, le professionnel doit-il encore pouvoir en télécharger une copie complète et la recharger lui-même, ou suffit-il que le service les protège ? *(le porteur du projet)*
- **Q10 — Réussite.** À quoi verrez-vous, six mois après le lancement, que le produit a réussi ? Les mesures du §17 vous conviennent-elles, avec quels objectifs ? *(le porteur du projet)*
- **Q11 — Données et hébergement.** Y a-t-il une exigence sur le lieu où sont gardées les données, ou une règle nigérienne de protection des données personnelles à respecter, que vous connaissez déjà ? *(Gilles Maury, avec le porteur du projet)*
- **Q12 — Le comptable du professionnel.** Un professionnel doit-il pouvoir transmettre ses factures à son propre comptable depuis le service ? *(le porteur du projet)*
- **Q13 — Budget.** Quelle enveloppe et quel temps de présence des deux PO faut-il prendre comme référence ? *(Gilles Maury)*
- **Q14 — Fermeture d'un compte.** Que deviennent les factures d'un professionnel qui quitte le service ? (À poser aussi au comptable.) *(le porteur du projet)*
- **Q15 — Facture sans devis.** Les documents prévoient qu'une facture puisse être faite directement, sans devis préalable. Simple confirmation attendue. *(le porteur du projet)*
- **Q16 — Retirer un devis envoyé.** Les documents se contredisent : l'un dit que tout document émis peut être annulé, l'autre ne prévoit l'état « annulé » que pour la facture. Un professionnel doit-il pouvoir annuler un devis déjà envoyé ? *(le porteur du projet)*

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
