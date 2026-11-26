# ADR-005 — Authentification et cloisonnement par propriétaire

- **Statut** : en deux parts
  - **Cadre : accepté.** Un compte = une seule personne ; adresse électronique et mot de passe (registre, lignes Q2 et Q6) ; **adresse confirmée avant d'entrer** (ligne O3) ; **authentification reprise de Carnet** (ligne T1) ; **pas de second facteur en première version** (ligne T2). Décidé par Gilles Maury le 2026-11-18.
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury.
- **Questions liées** : T11 (relecture externe), T12 (état par défaut des connexions), O9 (durée de session). T1, T2, O3 et T10 sont répondues.
- **Amendée le 2026-11-18** : trois réponses de Gilles Maury changent la proposition. **T1** : l'authentification est portée depuis Carnet, pas construite depuis le kit (ADR-015). **O3** : l'adresse est confirmée avant d'entrer. **T2** : pas de second facteur en première version, écart tracé (ADR-014). La section « Décision proposée » est réécrite ci-dessous ; ce qui est abandonné de la première version est listé à la fin de la section, pour garder la trace.
- **Amendée le 2026-11-18 (2)** : Gilles Maury a tranché T10 (registre, tableau « Tranchés ») : **ce qui vient de lui, Carnet et kit Foyer, entre sous licence MIT**. La réserve sur le portage est levée. Et, à la demande du Scrum Master, les valeurs laissées sans chiffre sont tranchées : durée du lien de confirmation, période et plafond du garde-fou d'inscription, effacement du compte en attente (choix réversibles, réglables par l'environnement).
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la durée de session passe de 12 heures à **30 jours glissants, révocable** (défaut annoncé au registre, question O9) ; partout où cette fiche écrit « 12 heures », lire cette valeur. Une session plus longue pèse sur l'écart « pas de second facteur » (ADR-014).
- **Amendée le 2026-11-18 (ADR-017, compte fermé)**, après le rapport de validation (correction B2). Le compte a **trois états** : en attente, actif, **fermé** (définitif). Fermer demande la ressaisie du mot de passe actuel. À la fermeture, l'empreinte du mot de passe est effacée, les sessions et les liens à usage unique aussi, et l'adresse **quitte la colonne unique `adresse`** pour une colonne `adresse_de_contact` sans contrainte d'unicité (gardée pour prévenir d'une violation et remettre les documents conservés : défaut, question R17). Conséquences ici : la connexion, l'inscription et le mot de passe oublié ne cherchent que dans `adresse`, donc **ignorent les comptes fermés sans filtre** ; une réinscription avec la même adresse crée un compte neuf, avec la réponse toujours identique ; la connexion d'un compte fermé reçoit la réponse d'une adresse inconnue. La liste des tables globales s'allonge de `journal_effacement` (ADR-017, point 6), et celle des accès de plateforme de la fermeture, de la tâche d'effacement et des commandes 8.1 et 8.2.

- **Amendée le 2026-11-18 (ADR-019, lien de consultation)** : la liste des tables globales s'allonge de **`lien_document`** (liens d'acceptation et de consultation), lue par l'empreinte d'un secret de 32 octets avant de connaître le compte, comme `session` et `jeton_lien` ; une fois la ligne trouvée, la lecture du document se fait dans la transaction du propriétaire. Cette lecture par empreinte rejoint les accès hors propriétaire énumérés par S0.9.
- **Amendée le 2026-11-19 (architecture v0.9, ce que la fabrication a établi)** : (1) la **limite par adresse réseau** des routes ouvertes n'est construite ni par S0.8 ni par 1.1 (V1-E23, E51) : le premier rideau, en base, est là ; le second dépend du frontal de la cible et vivrait en mémoire : **reporté à la cible (T4), avant la première instance en ligne où l'on s'inscrit** ; (2) la session est repoussée à l'usage, lecture comprise, **au plus une fois par heure** (ou le 720ᵉ d'une durée réglée courte : V1-E24, S1V2-E11) ; (3) les valeurs de l'amendement 2 sont bien des réglages de l'environnement depuis S1V2-E9 (`DF_SESSION_DUREE_S`, `DF_LIEN_CONFIRMATION_DUREE_S`, `DF_LIEN_MOT_DE_PASSE_DUREE_S`, `DF_INSCRIPTION_ESPACEMENT_S`, `DF_INSCRIPTION_ENVOIS_PAR_JOUR`, `DF_VERROU_ECHECS`, `DF_VERROU_INITIAL_S`, `DF_VERROU_MAX_S`), refus de démarrer sur une valeur illisible ; (4) seul le dernier lien de confirmation vaut, et un compte en attente est effacé 24 heures après sa **dernière** demande (E52).

## Contexte

`kit-actix` n'a **ni compte, ni session, ni propriétaire** (`foyer/KITS.md` : « aucune (foyer#32) » ; issue ouverte, taille L). Carnet, dérivé du même kit, les a (ADR-015). Tout ce que le produit garde appartient à un professionnel et ne doit être vu que par lui (invariant I11, FR-004, NF-04).

`kit-fastapi` et `kit-php` ont déjà tranché le sujet (leur ADR-001, statut « proposé »). Reprendre leurs décisions garde la famille de kits cohérente et permet de reverser le travail à `kit-actix`.

Contrainte de l'hébergement prouvé pour le kit : le programme est arrêté après 30 minutes sans requête. Rien ne peut vivre en mémoire.

## Décision proposée

**Principe** : on prend le mécanisme de Carnet tel qu'il est (`http-a/src/auth.rs`, `application/src/identite.rs`, `adaptateurs/src/{compte,jetons,crypto}.rs` de Carnet), on en retire ce qui est propre à Carnet, on y ajoute l'inscription libre. Un écart par rapport à Carnet n'est gardé que si une exigence du projet le demande.

**Identité, reprise de Carnet**

- Session par **cookie** `HttpOnly`, `Secure`, `SameSite=Strict`, chemin `/`. Un second cookie, lisible par la page, porte un jeton anti-falsification ; toute requête qui écrit le recopie dans un en-tête (**double soumission**, comparée en temps constant). Aucune écriture par GET.
- Secrets de session et de lien : **32 octets** tirés au hasard ; seule leur **empreinte SHA-256** est en base. Révocation par marquage de la ligne.
- Mot de passe : **Argon2id** avec les paramètres par défaut de la bibliothèque `argon2` (version figée par Carnet) ; 12 à 128 caractères ; vérification factice quand le compte n'existe pas.
- Toute réponse d'échec de connexion est **identique**, compte existant ou non, verrouillé ou non.
- **Verrouillage du compte** après 5 échecs, de plus en plus long, **gardé en base**. Un nouveau mot de passe choisi par le lien lève le verrou et ferme les sessions.
- **Mot de passe oublié** : lien à usage unique d'une heure, déposé dans la boîte d'envoi (ADR-010) ; même réponse que l'adresse ait un compte ou non.
- L'identité de la requête est un `Contexte` construit depuis la session, **jamais depuis le corps ni l'adresse**.
- **Aucun compte n'est créé par une migration.** Aucun compte d'administration, aucune route d'administration.

**Identité, retiré de Carnet** : établissements, invitations, rôles et droits, jeton de service du superviseur, second facteur et tout ce qui le sert (ADR-015, point 3).

**Identité, ajouté (neuf, absent de Carnet)**

- **Inscription libre en deux temps** (décision O3) :
  1. Le professionnel donne son adresse. La réponse est **toujours la même** : « si cette adresse peut recevoir un compte, un message vient de partir ».
  2. Le message porte un **lien de confirmation à usage unique** (même mécanisme que le lien d'invitation de Carnet). Si l'adresse a déjà un compte, le message le dit et propose le mot de passe oublié ; aucun second compte n'est créé.
  3. Le lien ouvre la page où le professionnel **choisit son mot de passe** ; le compte devient actif, la session s'ouvre, il arrive sur l'accueil.
- Ce déroulé reprend presque à l'identique l'activation d'un compte invité de Carnet. **Il change les critères de la story 1.1** (le mot de passe se choisit après le lien, pas avant) : à réécrire par le Scrum Master. Variante possible, plus proche du texte du PRD et un peu plus coûteuse : mot de passe saisi dès la première étape, compte en attente jusqu'au clic.
- **Garde-fous de l'inscription ouverte** (Carnet n'en a pas besoin : ses adresses sont saisies par un compte habilité) : texte fixe, sans rien de saisi par le demandeur ; messages de confirmation **comptés en base** ; limite par adresse réseau en second rideau (voir plus bas).
- **Valeurs tranchées** (amendement 2 ; **[Choix]** réversibles, chacune un réglage de l'environnement) :
  - **Lien de confirmation valable 24 heures.** Raison : assez long pour un réseau intermittent et une boîte relevée le soir ; plus court que les 72 heures de l'invitation de Carnet, parce qu'ici n'importe qui peut déclencher l'envoi.
  - **Au plus un message de confirmation par adresse toutes les 15 minutes, et cinq par 24 heures.** Raison : un message perdu se redemande vite ; une adresse tierce ne peut pas être inondée. Au-delà, la réponse reste la même et rien ne part.
  - **Lien de mot de passe oublié : une heure, mêmes plafonds d'envoi.** Raison : la durée est celle de Carnet ; le plafond manque chez lui pour la même raison que ci-dessus.
  - **Limite par adresse réseau sur les routes ouvertes : laissée à la fabrication de S0.8**, sur le modèle de Carnet. Raison : elle dépend du frontal de la cible (T4), et elle n'est qu'un second rideau.
- Un compte **en attente** n'a accès à rien et ne garde rien d'autre que son adresse ; il est **effacé à l'échéance de son lien (24 heures)** s'il n'a pas été confirmé, au premier passage de la tâche du serveur ou à la demande d'inscription suivante pour cette adresse. Raison : ne garder aucune adresse que personne n'a confirmée.

**Écarts par rapport à Carnet, chacun avec sa raison**

| Sujet | Carnet | Ici | Raison |
|---|---|---|---|
| Durée de session | 12 heures | **12 heures, comme Carnet, tant que O9 n'a pas de réponse** | Se reconnecter chaque jour sur un réseau lent a un coût pour l'utilisateur ; allonger a un coût de sécurité, sans second facteur. C'est un choix qu'un non-développeur comprend : question O9 au porteur du projet |
| États de session | « second facteur à saisir », « enrôlement », « complète » | Un seul état aujourd'hui ; **la colonne d'état et le champ d'état dans la réponse de connexion sont gardés** | Rajouter le second facteur plus tard sans rupture de contrat (ADR-014) |
| Verrouillage par compte | Acceptable : les adresses ne sont pas publiques | **Repris tel quel, risque nommé** | Avec une inscription ouverte, un tiers qui connaît une adresse peut verrouiller ce compte. Le lien de mot de passe oublié lève le verrou. À soumettre à la relecture externe (T11) |
| Limite de débit des routes ouvertes | En mémoire du programme, par adresse réseau, avec proxys de confiance déclarés | **Reprise en second rideau seulement** | Elle se vide à chaque arrêt du programme et demande de connaître le frontal de l'hébergeur. Le premier rideau est en base (verrou, compteur de messages) |
| Nom des cookies | Propre à Carnet | Propre au projet | Le préfixe `__Host-` est un durcissement possible, non demandé par une exigence : noté pour la relecture externe, pas ajouté d'office |

**Cloisonnement** (détail de la transposition : ADR-015, point 4)

- **Le propriétaire n'est jamais lu dans la requête** : ni dans le corps, ni dans l'adresse. Un champ « propriétaire » envoyé est un champ inconnu, donc refusé.
- **Première barrière, dans le code** : chaque opération d'un port de persistance prend le propriétaire en premier argument. Il n'existe pas d'opération sans propriétaire sur une table métier.
- **Seconde barrière, dans la base, reprise de Carnet** : chaque table métier porte `compte_id` et une politique de sécurité par ligne **forcée** ; chaque accès ouvre une transaction qui pose le compte ; sans compte posé, aucune ligne ne passe.
- Liens entre tables : clés étrangères **composées** avec le propriétaire.
- Tables globales (sans politique), avec leur raison : `compte` (la racine), `session` et `jeton_lien` (consultées par empreinte avant de connaître le compte).
- Une ressource d'un autre répond **comme une ressource qui n'existe pas** : même 404, même corps.
- **Gate PRO1** (nommé P1 dans la première version) : le test de schéma de Carnet, transposé ; il refuse toute table non globale sans colonne de propriétaire, clé étrangère et politique forcée. **Test croisé généré par route**, à réécrire (celui de Carnet se déclenche sur le préfixe d'adresse de l'établissement).
- Deux modes d'isolation en base, selon la cible (ADR-015, point 5) ; **le « login sans privilège » du kit ne s'hérite d'aucun des deux**, et l'état par défaut d'une connexion y est ouvert : à fermer avant des données réelles (T12).

**Abandonné de la première version de cette fiche (2026-11-18, avant les réponses)**

- Préfixe `__Host-` d'office, contrôle de l'en-tête `Origin` : remplacés par le mécanisme de Carnet (double soumission).
- Empreinte HMAC-SHA-256 à clé d'instance : remplacée par SHA-256 simple, suffisante pour des secrets de 32 octets tirés au hasard. Elle ne suffira pas pour un code court (ADR-011).
- Bibliothèque `argon2` en version 0.6.0 et paramètres réglés à la main : on prend la version figée par Carnet et ses paramètres par défaut. La règle de longueur (12 à 128 caractères) est la même chez Carnet.
- Session de 30 jours glissants : devenue la question O9.
- Essais « réservés avant vérification » par adresse : remplacés par le verrouillage par compte de Carnet.
- Nom `CurrentUser` : remplacé par `Contexte`.
- « Sécurité par ligne écartée » : elle est reprise, puisqu'elle vient avec le gabarit.

## Alternatives écartées

- **JWT** : révocation difficile, secret de signature à faire tourner, aucun besoin de vérifier un jeton sans base ici.
- **Jeton gardé par l'écran dans le stockage du navigateur** : lisible par tout script de la page.
- **Fournisseur d'identité externe ou connexion par un tiers** : un flux externe et une dépendance de plus ; contraire au choix du PO (adresse et mot de passe).
- **Cloisonnement dans la seule couche HTTP** : un oubli sur une route suffit à ouvrir les données d'un autre.
- **Sécurité par ligne de PostgreSQL seule, sans le propriétaire dans les ports** : une requête qui oublie la transaction du propriétaire verrait tout (état par défaut ouvert, ADR-015). Les deux barrières ensemble.
- **Entrer avant d'avoir confirmé son adresse** : écartée par la décision O3.
- **Second facteur dès la première version** : écarté par la décision T2 (ADR-014).
- **Limite d'essais en mémoire seule** : perdue à chaque arrêt du programme ; gardée en second rideau.

## Conséquences

- L'authentification passe d'une construction à un **portage avec réduction** (ADR-015), plus une pièce neuve : l'inscription libre confirmée.
- **La story 1.1 n'est plus bloquée** ; ses critères sont à réécrire (confirmation avant d'entrer). La story proposée S3 (confirmer son adresse) disparaît : elle est dans 1.1.
- La story 1.4 (cloisonnement) devient une part du socle et se rejoue à chaque nouvelle table, par le gate PRO1.
- **Personne ne peut créer de compte sur une instance en ligne sans envoi de courriel configuré** : la question T3 (prestataire et domaine d'envoi) monte d'un cran. Dans les gates, les tests lisent le lien dans la boîte d'envoi en base, comme le fait Carnet.
- **Condition avant des données réelles** : relecture externe de l'authentification et du cloisonnement (T11). Carnet n'en a pas eu, et la variante portée n'est plus le code qui a tourné.
- **T10 est tranchée** : le code de Carnet entre sous licence MIT ; le portage suit la méthode et le fichier d'avis de l'ADR-015.
- Écart au niveau CyFun® visé : pas de second facteur (ADR-014).
- Coût sur réseau lent : une vérification Argon2id par connexion, côté service ; rien de plus pour l'utilisateur.
- Un professionnel qui perd l'accès à son adresse électronique perd l'accès à son compte : il n'y a pas d'autre moyen de récupération dans la première version. À dire dans l'écran.

