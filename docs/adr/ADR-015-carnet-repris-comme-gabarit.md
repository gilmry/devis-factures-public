# ADR-015 — Carnet repris comme gabarit pour ce que le kit n'a pas

- **Statut** : en deux parts
  - **Décision : acceptée.** Gilles Maury, le 2026-11-18 (registre `PROJET.md`, ligne « Kit » et ligne « T1 ») : le socle de Carnet (`../rmm`, dérivé de `kit-actix`) sert de gabarit ; on ne reconstruit pas l'authentification depuis le kit nu. La ligne « Kit » nomme ce qui est repris : authentification par session, Astro et îlots, contrat généré, boîte d'envoi de courriel, `e2e` dans un navigateur, visuel, doc vivante, déploiement.
  - **Licence du code repris : acceptée.** Gilles Maury, le 2026-11-18 (registre, ligne « T10 ») : ce qui vient de lui, Carnet et kit Foyer, entre dans Devis-Factures sous licence MIT.
  - **Tout le reste de cette fiche est proposé** par l'Architecte le 2026-11-18 : la méthode de reprise, le détail pièce par pièce, ce qui n'est pas repris, la transposition de l'isolation, et les pièces reprises au-delà de la liste du registre (isolation par ligne, traitement d'image, dossier de preuves de CI). Les motifs sont la lecture de l'Architecte ; le registre ne les donne pas.
- **Amende** : ADR-002 (le kit reste le point de départ, Carnet le complète) ; ADR-004 à ADR-014 et le plan de gestion des vulnérabilités (voir leurs lignes « amendée le » ; pour ADR-004, 011 et 013, de simples précisions).
- **Questions liées** : T11 (relecture externe de l'authentification), T12 (état par défaut des connexions à la base)
- **Amendée le 2026-11-18 (2)** : Gilles Maury a tranché T10 (registre, tableau « Tranchés ») : **ce qui vient de lui, Carnet et kit Foyer, entre sous licence MIT**. Le point de vigilance (b) est réécrit : la réserve est levée, le fichier d'avis et la règle « un commit par pièce » sont précisés ; reste ouverte, pour le porteur du projet, la licence de Devis-Factures lui-même.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : les modules de Carnet qui portent des sommes restent **non repris** : le type monétaire et les calculs sont écrits neufs, d'après l'ADR-016 (décimales lues du profil). Le gate FIS1, redéfini, continue de lire le code porté. « Après le comptable » se lit « avec les stories de documents ».
- **Amendée le 2026-11-19 (architecture v0.9, ce que la fabrication a établi)** : **point 5** : l'état par défaut est **fermé dans les deux modes** dès S0.9 (V1-E28) : hors transaction du propriétaire, une connexion ne voit aucune ligne d'une table du propriétaire (les tables globales, `compte` compris, restent lisibles) ; l'accès hors propriétaire n'existe que dans une `transaction_plateforme` ouverte pour un motif énuméré (`Identite`, `Inscription`, `EnvoiCourriels` aujourd'hui), que la politique nomme ; **mode par défaut `sans_role`** (`DF_ISOLATION`, V1-E29), à trancher avec la cible ; le rôle `devis_factures_proprietaire` n'est pas créé par une migration et doit exister avant la migration 0003 (V1-E30) ; T12 avance (l'oubli est fermé), l'injection reste pour T11. **Point 6** : crates du cœur `coeur` et `coeur-adaptateurs` ; le dossier `http/` garde son nom, son paquet s'appelle `df-http` (le nom `http` est pris par une bibliothèque d'Actix) ; le préfixe propre au projet est **`DF_`**, sauf `IP`, `PORT` (plateforme de l'hébergeur) et `ALWAYSDATA_*` (E1, E15, E16).

## Contexte

`kit-actix` n'a ni comptes, ni pages Astro, ni contrat généré depuis le code, ni courriel (tableau K1 à K13 de l'architecture). Carnet est parti du même kit et a construit ces pièces. Relevé fait le 2026-11-18 dans les sources de Carnet, au commit `0599224c`, en lecture seule.

Carnet est aussi beaucoup plus gros que ce dont Devis-Factures a besoin : 77 fichiers de modules HTTP, 101 migrations, un test de contrat d'environ 21 000 lignes, un second composant (assistant), un constructeur de sites. Et il est fait pour un autre modèle : **plusieurs établissements**, des comptes **invités** par une direction, des **rôles**, un **second facteur obligatoire**. Devis-Factures a **un compte = une personne**, une **inscription libre** avec adresse confirmée, **pas de rôle**, pas de second facteur en première version.

Deux faits pèsent sur la reprise :

- **Carnet contient des modules qui portent des sommes** (dans son domaine : `facture`, `devis`, `paiement`, `panier`, `ticket`, `sejour`, `reservation`, `referentiel`, entre autres). Leur nom ressemble au métier de Devis-Factures ; leur contenu répond à d'autres règles, dans un autre pays. Les reprendre ferait entrer un type de somme par la porte de côté (ADR-013).
- **Carnet déclare `UNLICENSED`** (aucune licence accordée) et vit dans un dépôt privé de son auteur. Devis-Factures vit dans le dépôt d'une autre personne. `kit-actix`, lui, est sous licence MIT.

## Décision proposée

### 1. Méthode de reprise : le kit d'abord, Carnet pièce par pièce

1. En B0, **instancier `kit-actix`** et le vérifier vert à froid (c'est ce que dit le registre).
2. **Porter les pièces de Carnet une par une**, chacune dans son commit, qui nomme le fichier d'origine et le commit de Carnet d'où elle vient.
3. **Ne jamais copier Carnet en entier pour le vider ensuite.** Lecture de l'Architecte : vider des dizaines de modules laisse des restes (types de sommes, exceptions d'audit, variables, tables) que personne ne voit ; porter pièce par pièce oblige à lire ce qu'on prend.
4. **Les migrations sont écrites neuves.** Celles de Carnet portent l'établissement dans chaque table ; elles servent de modèle, pas de source.
5. **Chaque pièce portée arrive avec ses tests**, adaptés ; une pièce réduite (l'authentification sans second facteur ni rôle) n'est plus le code qui a tourné dans Carnet : elle est à reprouver par ses quatre classes de tests.

### 2. Ce qu'on reprend, pièce par pièce

| Pièce | Où dans Carnet | Reprise | Ce qui change en la portant |
|---|---|---|---|
| Découpage en crates, loi des couches vérifiée par les dépendances | `Cargo.toml`, `domaine/`, `application/`, `adaptateurs/`, `http-a/`, `harness/verify.sh` (H1) | Telle quelle | `http-a` devient `http` (pas de composants B et C) |
| Session par cookie, protection par double soumission, extracteur d'identité | `http-a/src/auth.rs`, `adaptateurs/src/compte.rs` (sessions), `adaptateurs/src/jetons.rs` | Réduite | Sans jeton de service du superviseur, sans états de session liés au second facteur, sans relecture des rôles ; le contexte porte un compte, pas un établissement |
| Mot de passe (Argon2id, vérification factice), liens à usage unique, mot de passe oublié, verrouillage après échecs, réponse identique en cas d'échec | `application/src/identite.rs`, `adaptateurs/src/crypto.rs`, migration `0006_identite` (modèle) | Réduite et étendue | Retirés : invitation, rôles, second facteur, codes de récupération. **Ajoutés (neufs)** : inscription libre, lien de confirmation de l'adresse |
| Enveloppe d'erreur unique et traduction en un seul endroit | `http-a/src/erreurs.rs` | Telle quelle | Le 409 doit en plus porter la version en ligne (ADR-009) |
| Contrat généré : routes annotées, catalogue de routes, programme d'export, gate | `http-a/src/catalogue.rs`, `http-a/src/openapi.rs`, `http-a/src/bin/openapi.rs`, `harness/contrat.sh`, fin de `http-a/tests/contrat.rs` (tests sur le document) | Telle quelle, sans les scénarios métier | Pas de client Rust généré (il sert aux composants B et C) |
| Client TypeScript généré, seul point d'accès réseau | `frontend/src/client.ts`, `frontend/package.json` | Telle quelle | Sans le jeton en mémoire de page |
| Astro statique, CSP par empreintes, gabarit commun, pages de connexion, d'activation et de mot de passe | `frontend/astro.config.mjs`, `frontend/src/layouts/Gabarit.astro`, `frontend/src/pages/{connexion,activer,mot-de-passe}.astro` | Adaptée | Navigation de téléphone à 360 px ; pas de thèmes ; pages par écran du PRD |
| Boîte d'envoi des courriels et envoi par SMTP, domaines fictifs jamais servis | `adaptateurs/src/courriel.rs`, table `courriel_sortant`, tâche dans `http-a/src/bin/serveur.rs` | Adaptée | Garde-fous à refaire pour l'inscription libre ; adresse de réponse à ajouter ; corps à effacer après envoi (ADR-010) |
| Isolation par ligne en base, transaction qui pose l'identité, test de schéma, mode « sans rôle » | `adaptateurs/src/tenant.rs`, `adaptateurs/src/persistance.rs`, migration `0003_rls` (modèle), `adaptateurs/tests/isolation.rs`, `harness/integration-sans-role.sh` | **Transposée** (point 4) | La clé devient le compte ; le test généré par route est à réécrire |
| Version optimiste d'un agrégat | `domaine/src/etablissement.rs`, `domaine/src/page.rs` (erreur « version périmée ») | Le motif | À généraliser à l'entreprise, aux fiches, aux brouillons |
| Route de santé | `http-a/src/sante.rs` | Telle quelle | |
| Dépôt et traitement d'image (ré-encodage, retrait des métadonnées) | `adaptateurs/src/image.rs`, `adaptateurs/src/logo.rs` | Plus tard (logo, story S4) | Sans antivirus dans un premier temps, comme Carnet chez son hébergeur |
| Parcours dans un navigateur, régression visuelle, accessibilité, doc vivante | `harness/e2e.sh`, `harness/e2e/{parcours,visuel,accessibilite}.cjs`, `harness/doc-vivante.sh`, `harness/demo/` | Adaptée | À faire tourner **dans un conteneur** ; coupure de réseau et deux comptes à ajouter |
| Plancher, crochets git, CI, dossier de preuves, politique de signalement | `harness/plancher.sh`, `harness/hooks/`, `.github/workflows/ci.yml`, `SECURITY.md` (modèle) | Adaptée | Noms de jobs propres à Carnet retirés ; CI complète sur la branche principale seulement |
| Déploiement sur hébergement infogéré | `deploiement/` de Carnet **et** `deploiement/` de `kit-actix` | Du kit d'abord | Le kit a le gate `deploiement` et le script de retour arrière ; Carnet n'a ni l'un ni l'autre |
| Fabrication de PDF | `adaptateurs/src/pdf.rs`, ADR-018 de Carnet | **Pas au socle** (ADR-012) | Après le comptable ; ses exceptions d'audit demandent une décision humaine |

### 3. Ce qu'on ne reprend pas

- **Plusieurs établissements** : la table des établissements, leurs paramètres, le préfixe d'adresse `/etablissements/{…}`, la garde des modules activables.
- **Invitations, rôles, droits, délégations**, désactivation d'un compte par un autre, « dernier compte de direction ».
- **Superviseur de plateforme et jeton de service** (`Authorization: Bearer`), routes de plateforme.
- **Second facteur** : clé TOTP, enrôlement, codes de récupération, « second facteur récent », clé de chiffrement de service et son programme de rotation. Voir ADR-014 pour ce que cela change au réexamen.
- **Site public** : constructeur de pages, build publié, thèmes, gabarit `Site.astro`, gabarits nginx, purge de cache.
- **Assistant** (`mcp-c`), voix, lecture de feuilles ; **client Rust généré** (`client-a`) ; composants B et C ; dépôt chiffré dans le navigateur.
- **Tout le métier de Carnet** : résidents, séjours, menus, agenda, registres, conformité, recrutement, et le reste.
- **Tout module de Carnet qui porte une somme ou une facture**, quel que soit son nom : `facture`, `devis`, `paiement`, `panier`, `ticket`, `sejour`, `reservation`, `referentiel`, et tout autre module où figure un montant, un prix ou un tarif. **Aucun type, aucune colonne, aucun gabarit de document n'en est repris**, même comme point de départ. Le gate FIS1 (ADR-013) lit le code porté comme le reste.
- **Journal d'audit** en ajout seul : non repris au socle (pas de pluralité d'acteurs par compte) ; à reconsidérer avec les documents émis.
- **Limite de débit des routes publiques telle quelle** : elle vit en mémoire du programme et suppose des proxys de confiance déclarés ; reprise comme second rideau seulement (ADR-005).
- **Substrat sans Docker** : les gates de Carnet tournent directement sur le poste ; ici ils tournent en conteneur (registre).

### 4. Transposition de l'isolation : de l'établissement au propriétaire

**Ce que fait Carnet** (vérifié dans `tenant.rs`, `0003_rls`, `0006_identite`, `isolation.rs`) : trois barrières.

1. Le contexte de la requête vérifie que l'acteur appartient à l'établissement de l'adresse, **avant toute lecture** ; sinon 404.
2. Chaque accès ouvre une transaction qui pose l'établissement dans un réglage de session ; chaque table porte l'établissement et une politique de sécurité par ligne, **forcée** (elle s'applique aussi au propriétaire des tables) ; sans réglage posé, la politique ne laisse passer aucune ligne.
3. Un test de schéma refuse toute table qui n'a pas la colonne, la clé étrangère et la politique ; les tables globales sont listées, avec leur raison. Un test généré joue, pour chaque route, l'accès croisé.

**Ce qui se transpose tel quel**

- La barrière 2 : la colonne devient `compte_id`, le réglage devient le compte, la transaction devient « transaction du propriétaire ». Toute table métier (entreprise, clients, brouillons, lignes, courriels sortants) la porte.
- La barrière 3, côté schéma : c'est le gate que l'architecture appelait P1, désormais **PRO1** ; il vient tout fait.
- La fermeture par défaut **à l'intérieur** d'une transaction du propriétaire.

**Ce qui ne se transpose pas**

- **La barrière 1 n'a pas d'équivalent** : chez Carnet l'établissement est dans l'adresse et se compare à la session. Ici le propriétaire **n'est jamais dans la requête** (ADR-005) : il vient de la session seule. Il n'y a rien à comparer ; il y a à ne jamais le lire ailleurs.
- **Le test croisé généré est à réécrire** : celui de Carnet se déclenche sur le préfixe d'adresse de l'établissement. Ici : pour toute route qui porte un identifiant, le compte B demande la ressource du compte A et reçoit le même 404 que pour une ressource qui n'existe pas ; et tout corps qui porte un champ de propriétaire est refusé.
- **La table des comptes change de nature** : chez Carnet c'est une table d'établissement, sous politique. Ici le compte **est** la racine ; il devient une table globale, comme les sessions et les liens à usage unique (consultés avant de connaître le compte, par empreinte). La liste des tables globales et de leurs raisons est à écrire.
- **Les accès hors propriétaire** (connexion, inscription, confirmation, envoi de la boîte d'envoi) sont des « accès de plateforme » au sens de Carnet. Ils existent ici aussi et sont le point faible du mécanisme (voir plus bas).

**Ce que l'Architecte garde de sa proposition d'origine, en plus** : le propriétaire en premier argument de chaque opération d'un port de persistance, et les clés étrangères composées avec le propriétaire. La sécurité par ligne, écartée dans la première version d'ADR-005 parce qu'elle était à construire, devient la seconde barrière puisqu'elle vient avec le gabarit.

### 5. Le mode « sans rôle », si la cible est un PostgreSQL mutualisé

**La cible n'est pas décidée ; rien n'est présumé ici.** Ce paragraphe dit ce que chaque cas implique.

Carnet a deux modes (ses ADR-005 et ADR-023) :

- **Mode par rôle** : chaque transaction du tenant prend un rôle de base sans privilège, qui n'est pas propriétaire des tables. Il suppose de pouvoir créer un rôle et d'en changer. **Hors de cette transaction, la connexion voit tout** : d'après l'ADR-023 de Carnet, son login y est superutilisateur (lu dans l'ADR, non vérifié sur une instance).
- **Mode « sans rôle »**, pour une base mutualisée où cela est refusé : le login de l'application est propriétaire des tables ; la politique forcée le soumet quand même ; chaque connexion s'ouvre avec un réglage « accès de plateforme », que la transaction du propriétaire coupe.

Ce que le mode « sans rôle » implique, d'après l'ADR-023 de Carnet et ses sources :

| Sujet | Effet |
|---|---|
| Un compte ne voit et n'écrit que ses lignes dans sa transaction | Tenu, par la même politique |
| Droits par table | **Perdus** : le login est propriétaire, il a tous les droits, y compris sur le schéma |
| « Login sans privilège » du kit | **Ne s'hérite pas, dans aucun des deux modes de Carnet** : en mode par rôle son login est superutilisateur hors transaction du tenant ; en mode « sans rôle » il est propriétaire des tables. Ce que le kit prouvait (un login qui ne peut pas toucher au schéma) est à reconstruire |
| État par défaut d'une connexion | **Ouvert** : une requête qui oublie la transaction du propriétaire voit tous les comptes. Vrai dans les deux modes selon Carnet, qui en fait « un chantier distinct, à ouvrir avant toute donnée réelle » |
| Injection SQL dans une transaction | Elle pourrait reposer le réglage. La politique protège d'un oubli, pas d'une injection |
| Retour arrière d'une migration | Refusé dans ce mode chez Carnet ; il passe par la restauration d'une sauvegarde. Ici, les migrations étant neuves, ce point est à réévaluer |
| Garde au démarrage | Refus de démarrer si le login est superutilisateur ou contourne la sécurité par ligne |
| Connexion | Directe à la base, pas par un répartiteur de connexions en mode transaction (le réglage n'y survit pas) |

**Le point qui compte pour Devis-Factures.** L'ADR-023 de Carnet limite lui-même ce mode : « démonstration et données fictives seulement, tant que plusieurs établissements partagent une base ». Carnet s'en sort par une base par résidence (son ADR-024) : chaque base n'a qu'un établissement, il n'y a rien d'autre à voir. **Devis-Factures ne peut pas faire une base par compte.** Tous les comptes partagent une base ; c'est exactement le cas que Carnet réserve aux données fictives.

Donc, sans présumer de la cible :

- **Si la cible permet le mode par rôle** : on le prend ; les droits par table existent. **L'état par défaut reste ouvert**, et le login de Carnet y est superutilisateur : ce mode ne dispense pas du chantier ci-dessous.
- **Si la cible est un PostgreSQL mutualisé sans changement de rôle** : le mode « sans rôle » tient pour la fabrication et la démonstration. **Avant des données réelles**, il faut fermer l'état par défaut (accès de plateforme explicite, appel par appel) ; changer de cible rendrait les droits par table, pas la fermeture. C'est un chantier, pas un réglage.
- **Dans les deux cas, donc, la condition proposée est la même : fermer l'état par défaut avant des données réelles.** Elle est tenable : les accès de plateforme de Devis-Factures sont peu nombreux (comptes, sessions, liens, boîte d'envoi) et se laissent énumérer.

C'est la **question T12**, liée à T4 (cible) : la cible ne décide que du mode et des droits par table.

Les deux modes sont gardés au socle, avec le gate d'intégration du mode « sans rôle », tant que la cible n'est pas connue. Coût : un gate de plus à chaque passe.

### 6. Nommage

- **Gardé de Carnet** : `domaine/`, `application/`, `adaptateurs/`, `frontend/`, `harness/`, `openapi/`, `deploiement/` ; les noms français sans accents ; les noms de tables au singulier (`compte`, `session`, `jeton_lien`, `courriel_sortant`) ; `Contexte` pour l'identité de la requête ; l'enveloppe `Erreur{code, message, details}` ; le préfixe `/api/v1`.
- **Changé** : `http-a` devient `http` ; le fichier de contrat devient `openapi/api.json` ; les variables d'environnement prennent un préfixe propre au projet ; les noms de cookies aussi.
- **Abandonné de la proposition d'origine de l'Architecte** : le nom `CurrentUser` (remplacé par `Contexte`), les modules dans un seul crate (remplacés par des crates), les noms de gates F1 et P1 (déjà pris chez Carnet : ils deviennent **FIS1** et **PRO1**).

## Points de vigilance

**(a) L'authentification de Carnet n'a pas eu de relecture externe.** Aucune trace d'une telle relecture n'a été trouvée dans son dépôt. Elle est testée (quatre classes, tests vivants), pas relue par un tiers. Et la variante portée ici est **réduite et étendue** : sans second facteur, avec une inscription ouverte à tous. Ce n'est plus le code qui a tourné. **Condition proposée : une relecture externe de l'authentification et du cloisonnement de Devis-Factures avant tout passage à des données réelles** (question T11). Points à lui soumettre en priorité : l'inscription libre et sa confirmation ; le verrouillage par compte, qu'un tiers peut déclencher contre une adresse connue ; l'état par défaut ouvert des connexions ; les liens à usage unique gardés en clair dans la boîte d'envoi jusqu'à l'envoi.

**(b) Reprise de code entre deux dépôts qui n'ont pas le même propriétaire : tranchée pour le code repris, ouverte pour le dépôt.** Carnet est déclaré `UNLICENSED` dans un dépôt privé de son auteur ; Devis-Factures est dans le dépôt d'une autre personne. **Décision T10** (Gilles Maury, 2026-11-18) : ce qui vient de lui entre ici **sous licence MIT**. La déclaration `UNLICENSED` de Carnet n'est pas changée par cette fiche ; c'est l'auteur qui accorde la licence pour les pièces reprises. Ce que cela demande, à poser avec la première pièce portée (S0.5) :

- **Un fichier d'avis à la racine du dépôt** (par exemple `AVIS-TIERS.md`) : le texte de la licence MIT, la mention « © Gilles Maury », et **la liste des pièces reprises**. Une ligne par pièce : fichier d'arrivée, origine (Carnet ou kit Foyer), fichier d'origine, commit d'origine. Le kit instancié en S0.1 y figure aussi (il est déjà sous licence MIT).
- **Un commit par pièce**, dont le message cite le fichier et le commit source de Carnet (point 1 de la décision). La ligne du fichier d'avis entre dans le même commit que la pièce.
- **Une pièce modifiée reste une pièce reprise** : elle garde sa ligne, même réduite ou étendue.
- **Rien n'est repris de Carnet hors de cette liste** ; le gate FIS1 continue de lire le code porté.

**Reste ouvert, pour le porteur du projet (question O11), sans que l'Architecte tranche** : la licence de Devis-Factures lui-même. Le dépôt n'en déclare pas. La licence MIT du code repris laisse ce choix libre (elle demande seulement de garder l'avis) ; mais tant qu'aucune licence n'est déclarée, personne d'autre que son propriétaire n'a de droit sur le reste du code. Reste aussi à dire, plus tard, si ce qui est amélioré ici retourne au kit.

## Alternatives écartées

- **Reconstruire depuis le kit nu** (proposition d'origine, question T1) : écartée par la décision.
- **Partir d'une copie de Carnet et retirer ce qui ne sert pas** : lecture de l'Architecte au point 1.3. Plus rapide le premier jour, plus risquée ensuite ; et elle rendrait la liste des pièces reprises impossible à tenir.
- **Dépendre de Carnet comme d'une bibliothèque** : Carnet n'est pas découpé pour cela ; chaque évolution de l'un casserait l'autre.
- **Reverser d'abord à `kit-actix`, puis instancier le kit enrichi** : utile aux projets suivants, mais plus nécessaire pour la licence depuis T10. Reste possible plus tard ; relève de Gilles Maury.

## Conséquences

- Le Sprint 0 passe d'une **construction** à un **portage avec réduction**, plus quatre constructions neuves : inscription libre confirmée ; test croisé par propriétaire ; versions, créations rejouables et travail sans réseau ; harnais en conteneur.
- Les versions des bibliothèques sont **celles de Carnet** (figées par son fichier de verrouillage), non celles relevées dans la première version des ADR-005 et ADR-007. Les monter est une décision à part.
- Carnet est en retard sur le kit sur quatre points, repris du kit : en-têtes de sécurité posés par le serveur, gate `deploiement`, script de retour arrière, harnais en conteneur.
- Le tableau des manques est refait face à Carnet dans `docs/conception/04-architecture.md`.
- T10 est tranchée : plus rien ne retient le portage. Le fichier d'avis est posé par la première story qui porte une pièce de Carnet (S0.5).
