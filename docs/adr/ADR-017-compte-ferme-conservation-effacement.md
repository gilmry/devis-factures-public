# ADR-017 — Compte fermé : ce qu'on garde, puis l'effacement à l'échéance

- **Statut** : en deux parts
  - **Cadre : défaut annoncé** au registre (`PROJET.md`, ligne Q14 : « les documents émis sont gardés pendant la durée légale de conservation du profil du pays, puis effacés ; le professionnel en reçoit une copie »), repris par FR-009. Renversable par Gilles Maury d'une phrase.
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18, en réponse à la correction bloquante **B2** du rapport de validation (`docs/conception/07-validation.md`). À valider par Gilles Maury.
- **Défauts réversibles posés ici parce qu'ils relèvent du droit ou du métier, pas de la technique** (chacun nommé « défaut » là où il apparaît, chacun avec sa question) : ce qu'on garde de l'adresse et combien de temps (**question R17**) ; qui peut demander les documents d'un compte fermé (**question R18**) ; le point de départ de la conservation, et le sort des documents d'un compte resté actif au-delà de l'échéance (**question R19**).
- **Amendée le 2026-11-18**, avec l'architecture v0.7 (exigences FR-027, FR-045, FR-081 du PRD v0.4), sans changer le mécanisme. Point 2 : la ligne « Lien d'acceptation et code » se lit **`lien_document`, les deux usages** (acceptation et consultation, ADR-019) : effacée, par l'accès de plateforme de la transaction puisque la table est globale (comme `session` et `jeton_lien`) ; la ligne `client` vaut pour les clients **courants et archivés** (FR-027) ; une ligne s'ajoute, **`prestation`** (FR-081) : effacée (aucun document ne la cite, une ligne de document en est une copie). Règle de structure : `document_emis` reçoit une colonne **`client`**, l'identifiant du client au moment de l'émission, **sans clé étrangère** (comme `echeance_conservation` nomme son document) : elle permet de savoir qu'un client est cité par un document émis sans faire citer une table effaçable par une table en ajout seul. Après la fermeture, elle ne désigne plus rien et ne porte aucune donnée personnelle.
- **Amendée le 2026-11-19** (architecture v0.8, alignement sur le backlog v0.6), sans changer le mécanisme. Point 2 : les tables du **brouillon de facture** (story 6.2), **`brouillon_facture`** et **`ligne_brouillon_facture`**, sont effacées à la fermeture, comme `devis` et `ligne_devis` ; c'est l'en-tête `brouillon_facture` qui cite le client (clé composée en `RESTRICT`), pas ses lignes.
- **Amendée le 2026-11-19** (architecture v0.8.1, retouche V8 de la contre-validation), sans changer le mécanisme. Point 3 : la durée de garde de l'adresse n'est plus écrite en clair ; elle renvoie au paramètre **P11** du profil (ADR-016), seul porteur de la durée de conservation.
- **Amendée le 2026-11-23, arbitrage S12V1-E20 tranché par Gilles Maury : modalité (a), effacer à l'échéance.** La table `droit_encaissement` (story 6.13), en ajout seul et sans lien vers son document, retenait son paiement et donc son document pour toujours (constat prouvé, `docs/pilotage/ecarts-s12-voie1-v12.md`). Décision : **le droit sur l'encaissement s'efface avec son paiement et son document**, aux conditions du point 4 et à aucune autre (compte fermé ; échéance la plus tardive du document strictement antérieure à `CURRENT_DATE` ; conditions vérifiées par la base sur ses propres données ; modification toujours refusée). La table rejoint la liste du point 4 et l'ordre du point 6 (**avant** `paiement`). La règle d'ajout seul est amendée **par une migration nommée**, que le contrôle G2E reconnaît et relit ; rien d'autre ne l'assouplit. Écartées : (b) rattacher le droit au document sans toucher à la règle (les lignes déjà écrites restaient ineffaçables) ; (c) ne jamais effacer (aucune base légale trouvée) ; (d) garder en rendant anonyme (aucun texte ne le demande). **Base légale**, non validée par un juriste : `docs/conception/06-complement-effacement.md` (dix ans et pas moins, code général des impôts 2026, art. 801-1 ; pas de donnée identifiable au-delà, loi n° 2022-59, art. 38, 73, 84, 103). Inchangé : la tâche reste **éteinte par défaut**, et l'allumer sur de vraies données reste un arbitrage humain (point 6).
- **Touche** : ADR-005 (états du compte, unicité de l'adresse), ADR-006 (tables en ajout seul), ADR-016 (garanties G1 et G5, instantané, paramètre P11), `04-architecture.md` v0.6 (Couches 1 à 3, 5 et 7, Données et flux), `05-plan-vulnerabilites.md` v0.2. Le format de la copie est l'ADR-018.

## Contexte

FR-009 demande trois choses : fermer son compte ; garder les documents émis jusqu'à l'échéance que fixe le profil du pays (P11) ; puis les effacer. Le défaut Q14 les a posées sans mécanisme. Le rapport de validation relève quatre manques :

1. **Aucun état « fermé »** sur `compte` (architecture v0.5, Couche 3 : « en attente, actif »).
2. **Un conflit d'invariants** : G1 et NF-11 disent qu'un document émis « ne se supprime pas, ni par le service ni directement en base » ; G5 et FR-009 disent qu'il est « effacé par le service » à l'échéance. La table `document_emis` est en ajout seul : la base refuse toute suppression (S0.19). Sans chemin écrit, 1.7 devrait contourner ce que S0.19 aura posé.
3. **L'adresse électronique** est unique sur `compte` ; 1.6 permet une réinscription avec la même adresse ; 8.1 prévient un compte fermé « à son adresse ». Les trois ne tiennent pas ensemble sans dire ce qu'on garde.
4. **Qui lit** les documents d'un compte fermé (8.2) n'est décidé par personne.

Deux contraintes techniques pèsent sur la réponse :

- **Les deux modes d'isolation** (ADR-015, point 5) : en mode « sans rôle », le login de l'application est propriétaire des tables et il n'y a plus de droits par table. Une barrière qui ne reposerait que sur un droit `DELETE` accordé à un rôle tomberait dans ce mode. La condition d'effacement doit donc être **portée par les données** et vérifiée par la base elle-même.
- **Aucune valeur d'un pays dans le SQL** (FIS1) : la durée de conservation vient du profil ; la base ne la connaît que comme une donnée posée sur chaque ligne, jamais comme un chiffre dans une migration. Et le contrôle G2 du kit refuse `NOW()` dans une migration : la base compare à `CURRENT_DATE`.

## Décision proposée

### 1. Trois états du compte, « fermé » est définitif

| État | Comment on y entre | Ce qu'il permet |
|---|---|---|
| en attente | Demande d'inscription (ADR-005) | Rien ; effacé à l'échéance de son lien |
| actif | Adresse confirmée, mot de passe choisi | Tout le service |
| **fermé** (nouveau) | `FermerCompte`, depuis « Mon compte », par le titulaire connecté, **après ressaisie de son mot de passe actuel** (**[Choix]** : c'est la « confirmation explicite » de FR-009 ; une session dure 30 jours, un téléphone se prête) | Rien : aucune connexion, aucune lecture, aucune écriture par le titulaire |

**[Choix]** Un compte fermé **ne se rouvre pas**. Rouvrir supposerait de prouver que le demandeur est le titulaire d'hier, ce que le service ne sait pas faire sans second facteur ; la réinscription donne un compte neuf (point 3).

### 2. Ce que la fermeture fait, table par table

La fermeture est **une seule transaction** : celle du propriétaire pour les tables métier, plus l'accès de plateforme énuméré par S0.9 pour les tables globales (`compte`, `session`, `jeton_lien`). Elle réussit en entier ou ne change rien.

| Table (`04-architecture.md`, Couche 3) | À la fermeture | Raison |
|---|---|---|
| `compte` | **Gardée**, état « fermé », `ferme_le` posé ; **empreinte du mot de passe effacée** ; échecs et verrou remis à zéro ; l'adresse **quitte la colonne unique** pour la colonne `adresse_de_contact` (point 3) | La ligne porte les documents conservés ; elle ne doit plus permettre de se connecter |
| `session` | Effacées | FR-009 : toutes les sessions sont fermées |
| `jeton_lien` | Effacés | Aucun lien de confirmation ni de mot de passe ne doit plus valoir |
| `entreprise`, `identifiant_legal` | Effacées | Identité modifiable ; l'identité de l'émetteur à la date de chaque document est dans son instantané (G4) |
| `client` | Effacées | Données de tiers ; leur état à la date de chaque document est dans son instantané |
| `devis`, `ligne_devis` | Effacées (brouillons, et états des devis émis) | Un devis émis reste lisible par son instantané ; sa réponse par `reponse_devis` |
| `brouillon_facture`, `ligne_brouillon_facture` (6.2 ; amendement de l'architecture v0.8) | Effacées | Brouillons de facture et de facture d'acompte : rien d'émis ; une facture émise reste lisible par son instantané |
| `courriel_sortant` | Effacés | Les corps sont déjà effacés après envoi ; ce qui reste en attente ne doit plus partir |
| Lien d'acceptation et code (stories 5.5, 5.6) | Effacés | Le lien cesse de valoir |
| `compteur_numero` | Effacé | Plus aucune émission n'est possible |
| `document_emis`, `certification`, `paiement` | **Gardées, inchangées** | G1, G5 |
| `trace_remise` (5.4), `reponse_devis` (4.8, 5.6), `image_document` (S4) | **Gardées, inchangées** | Elles se rattachent à un document émis et le suivent (point 6) |
| `image_emise` (S4) | **Gardée, inchangée** | Une image figée sert plusieurs documents ; elle reste tant qu'un document la cite (point 4) |
| `echeance_conservation` (nouvelle) | **Écrite** : une ligne par document émis (point 5) | Rend l'échéance lisible par la base |

**Règle de structure qui rend cela possible** (**[Choix]**, à tenir dès S0.19) : **aucune table en ajout seul ne cite une table effaçable**. `document_emis` ne porte de clé étrangère que vers `compte` et vers un autre `document_emis` (le document d'origine) ; l'identité de l'émetteur, celle du client et les lignes sont dans l'instantané, pas dans des clés vers `entreprise`, `client` ou `devis`. Les tables effaçables peuvent citer un document émis (le `devis` porte l'identifiant de son document émis), jamais l'inverse. Le logo, s'il est imprimé (S4), est **figé à l'émission** dans `image_emise` (empreinte, compte, octets ; ajout seul, une ligne par image distincte), cité par son empreinte dans l'instantané, et **chaque document qui l'imprime** a une ligne `image_document` (document, empreinte ; ajout seul, rattachée au document, clé étrangère vers `image_emise`) : sans cela, le fichier refabriqué d'un document conservé perdrait le logo effacé avec `entreprise`, et ne serait plus « identique » (FR-042).

Un compte qui n'a **aucun document émis** n'a rien à conserver : sa ligne `compte` est effacée **dans la transaction de fermeture**.

### 3. L'adresse électronique d'un compte fermé (défaut réversible, question R17)

**Défaut proposé** : l'adresse est **gardée** sur la ligne du compte fermé, **pour deux usages seulement** :

1. prévenir le titulaire d'une violation de données qui toucherait ses documents conservés (8.1) ;
2. lui remettre les documents conservés qu'il demande (8.2, point 7).

Elle ne sert à rien d'autre (ni message d'information, ni relance). Elle est gardée **jusqu'à l'effacement du dernier document conservé du compte** ; la ligne `compte` est alors effacée par la même tâche (point 6).

**Mécanisme** (**[Choix]**) :

- À la fermeture, l'adresse passe de la colonne `adresse` (unique) à la colonne `adresse_de_contact` (sans contrainte d'unicité) ; `adresse` devient vide (`NULL`). Une contrainte d'unicité standard admet plusieurs valeurs vides : c'est du SQL portable, et **toute recherche par `adresse`** (connexion, inscription, mot de passe oublié) **ignore les comptes fermés sans filtre à écrire**, donc sans filtre à oublier.
- **Réinscription avec la même adresse** : elle crée un compte neuf, vide ; les documents conservés ne lui sont pas rendus (proposition du PM dans FR-009, gardée). La réponse de l'inscription reste **identique** à toute autre (ADR-005) : rien ne dit qu'un compte fermé a existé.
- **Connexion avec l'adresse d'un compte fermé** : même réponse qu'une adresse inconnue (FR-009 `@negative`), sans travail à faire : la colonne `adresse` ne la contient plus.
- **8.1** : un compte fermé dans le périmètre touché est prévenu à son `adresse_de_contact`. Si la même adresse a été réinscrite, deux comptes sont touchés et reçoivent chacun leur avertissement : un par compte, jamais fusionnés.

**Alternatives écartées pour l'adresse** : n'en garder qu'une **empreinte** (reconnaîtrait une demande, mais ne permet pas de prévenir : contraire à 8.1) ; l'**effacer** à la fermeture (personne à prévenir d'une violation, aucune remise possible des documents au titulaire) ; la **garder dans la colonne unique** (bloque la réinscription, ou oblige chaque recherche à filtrer l'état).

**Ce qui reste au droit** : garder une adresse pendant la durée de conservation **P11** du profil du pays (ADR-016, points 3 et 10) pour ces deux usages est-il proportionné au regard de la loi sur les données (durée, art. 84 ; compl. 4.1) ? C'est la **question R17**, au juriste, avec R11.

### 4. Le seul chemin de suppression sur les tables en ajout seul

Tables concernées : `document_emis`, `certification`, `paiement`, `trace_remise`, `reponse_devis`, `image_document`, `image_emise`, et `echeance_conservation` elle-même. Deux tables en ajout seul **ne s'effacent jamais** : `journal_effacement` (point 6) et `trace_extraction` (8.2).

**Dans la base, par déclencheurs** (fonctions PostgreSQL ; ni `NOW()` ni compteur automatique, conformément au contrôle G2 du kit) :

- **Modification** (`UPDATE`) : **toujours refusée**, sans exception, sur toutes ces tables. Rien ne rouvre la modification, pas même l'effacement.
- **Suppression** (`DELETE`) : refusée, **sauf si toutes ces conditions sont vraies, vérifiées par la base sur ses propres données** :
  1. le compte de la ligne est à l'état « fermé » (lu dans `compte`) ;
  2. le document émis concerné (la ligne elle-même, ou le document auquel la ligne se rattache) a au moins une ligne dans `echeance_conservation`, et **la plus tardive** de ses échéances est **strictement antérieure à `CURRENT_DATE`** (**[Choix]** : on efface le lendemain de l'échéance ; l'horloge de la base peut ne pas être dans le fuseau du profil, P14, et un jour de marge ne fait jamais effacer trop tôt) ;
  3. plus rien ne cite la ligne : les clés étrangères en `RESTRICT` l'imposent (un paiement, une certification, une trace, une ligne `image_document`, un avoir ou une facture qui cite le document) ; on efface donc les lignes rattachées d'abord, puis les documents qui citent, puis le document cité.
- **Deux tables ont leur propre condition**, parce qu'elles ne se rattachent pas à un seul document :
  - **`image_emise`** : suppression permise si le compte est fermé **et** qu'aucune ligne `image_document` ne la cite (clé étrangère en `RESTRICT`) ; elle s'efface donc après le dernier document qui l'imprime.
  - **`echeance_conservation`** : elle nomme son document **par son identifiant, sans clé étrangère** (sinon le document et son échéance se bloqueraient l'un l'autre). Suppression permise si le compte est fermé **et** que le document qu'elle nomme **n'existe plus**. Dans la transaction, le document s'efface d'abord (son échéance est encore là pour le permettre), puis ses lignes d'échéance.
- **Insertion dans `echeance_conservation`** : refusée si le compte n'est pas fermé ; si la durée de conservation figée sur le document (`conservation_mois`, ci-dessous) est vide ; si l'échéance est antérieure à la date d'émission augmentée de cette durée ; ou si elle est antérieure à une échéance déjà écrite pour le même document. **Une échéance ne recule jamais.**

**Ce que `document_emis` porte en plus** (colonnes posées par S0.19, valeurs figées à l'émission comme le reste de l'instantané) : `emis_le` (date calendaire dans le fuseau du profil, P14) et `conservation_mois` (durée P11 du profil à la date d'émission, en mois ; **vide si P11 est « non renseigné »**). Ce sont des **données**, pas des contraintes chiffrées : aucune migration ne contient de durée (FIS1, contrôle structurel). Une durée vide rend toute échéance impossible : le document ne s'efface jamais (G7, FR-009 dernier critère).

**Par les droits, quand le mode le permet** : en **mode par rôle**, le droit `DELETE` sur ces tables n'est accordé qu'au rôle de la tâche d'effacement ; le rôle des transactions du propriétaire ne l'a pas. En **mode « sans rôle »**, il n'y a pas de droits par table (ADR-015, point 5) : les déclencheurs sont la seule barrière.

**Limite nommée** : en mode « sans rôle », le login propriétaire des tables peut désactiver un déclencheur (`ALTER TABLE … DISABLE TRIGGER`). C'est la même famille de faiblesse que l'état par défaut ouvert (T12). **[Choix]** Le contrôle G2 étendu de `verify` refuse toute migration et tout code qui désactive, supprime ou remplace ces déclencheurs, hors d'une migration nommée qui les recrée à l'identique ; la relecture externe (T11) les relit.

**Preuve** (gate `integration`, dans les deux modes). La base compare à `CURRENT_DATE` : **les gates simulent une échéance passée par des données antidatées** (date d'émission et échéance dans le passé), **jamais par une horloge injectée dans un déclencheur** ; aucun déclencheur ne lit un réglage de date. Cas éprouvés : modification refusée toujours ; suppression refusée pour un compte actif ; refusée pour un compte fermé avant le lendemain de l'échéance ; refusée pour un document encore cité ; refusée pour une échéance qui recule ou qui précède la durée figée ; refusée pour une durée vide ; acceptée pour un compte fermé, après l'échéance, dans l'ordre (rattachées, puis citants, puis cités).

### 5. L'échéance d'un document

Elle est calculée **par le service**, à la fermeture, et écrite dans `echeance_conservation` (document, compte, échéance, durée et point de départ retenus, code et révision du profil, calculée le).

- **Durée** : la durée P11 figée à l'émission (`conservation_mois`) et la durée P11 du profil à la date du calcul ; **on retient la plus longue**. Une durée « non renseignée », dans l'un ou l'autre : pas d'échéance, pas d'effacement.
- **Point de départ (défaut réversible, question R19)** : P11 dit « à compter de la dernière opération ou de l'établissement du document » (ADR-016, point 10). **Défaut conservateur** : la plus tardive de ces dates : l'émission du document ; le dernier paiement enregistré sur lui ; l'émission du dernier document qui le cite (avoir, facture issue d'un devis, facture finale après une facture d'acompte). Conséquence voulue : **un document n'est jamais effacé avant ceux qui le citent**.
- **Révision du profil après la fermeture** : avant d'effacer, la tâche relit P11 à la date du jour. Si la durée s'est **allongée**, elle écrit une échéance plus tardive et n'efface pas. Si elle s'est **raccourcie**, elle garde l'échéance écrite (elle ne recule jamais) ; appliquer un raccourcissement est une décision humaine (conserver au-delà de la durée légale est lui aussi puni, compl. 4.1 : c'est un arbitrage, pas un calcul).

### 6. La tâche d'effacement

- **Où** : une tâche du serveur, comme la reprise des courriels et l'effacement des comptes en attente (ADR-005) ; elle passe au démarrage puis chaque jour, et **supporte un arrêt** (K10) : rien n'est en mémoire, tout se relit en base, chaque compte s'efface dans sa propre transaction ; relancée, elle ne refait rien.
- **Ordre, dans la transaction d'un compte** : lignes rattachées (`paiement`, `certification`, `trace_remise`, `reponse_devis`, `image_document`), puis documents qui citent, puis documents cités, puis leurs lignes d'`echeance_conservation`, puis les `image_emise` qui ne sont plus citées. Chaque document effacé laisse une ligne dans **`journal_effacement`** (ajout seul, **jamais effacé**) : identifiant du compte et du document, type, échéance, effacé le. **Aucun contenu, aucune donnée personnelle** : c'est la preuve qu'on a effacé à la bonne date, et seulement alors. Quand le dernier document d'un compte fermé est effacé, la ligne `compte` (et son adresse de contact) est effacée dans la même transaction.
- **Table globale** : `journal_effacement` survit au compte ; il ne peut pas porter de clé étrangère vers lui ni de politique par compte. Il rejoint la liste des tables globales, avec cette raison ; seul l'accès de plateforme de la tâche y écrit.
- **Accès hors propriétaire** : la tâche est ajoutée à la liste énumérée par S0.9 (1.7, `@security`).
- **Activation** (**[Choix]**, réponse au point S6 du rapport) : la tâche est **éteinte par défaut** (réglage d'environnement absent = éteinte). Les gates l'allument sur leurs bases d'essai, avec une échéance simulée. Éteinte, elle n'efface rien ; les échéances sont quand même écrites à chaque fermeture. **L'allumer sur une instance qui porte de vraies données est un point irréversible** : arbitrage humain (`foyer/pilote/arbitrage.md`), comme une migration de schéma en production.
- **Sauvegardes** : un document effacé survit dans les sauvegardes jusqu'à leur rotation. La durée de rétention des sauvegardes se fixe avec la cible (NF-07) et se dit dans les textes d'information.

### 7. Qui peut demander les documents d'un compte fermé (défaut réversible, question R18)

La story 8.2 livre la capacité ; ce point en règle l'emploi **en attendant une décision humaine**.

- **Ce que livre la commande de 8.2** (**[Choix]**) : elle **écrit l'archive** (format de l'ADR-018, `perimetre` `"documents-conserves"`) **dans un fichier remis à l'exploitant**, sur la machine où il la lance, et affiche l'`adresse_de_contact` du compte. **Elle n'envoie aucun courriel** : une archive de documents conservés peut dépasser la borne de taille d'un message (ADR-012), et l'exploitant doit pouvoir la relire (programme d'essai de 1.5) avant de la remettre.
- **Défaut proposé : le titulaire seul, et la remise se fait à l'adresse gardée, nulle part ailleurs.** La demande peut arriver par n'importe quel canal ; l'exploitant lance l'extraction et ne remet l'archive **qu'à l'`adresse_de_contact` du compte**, que la commande lui affiche (par le moyen de transmission que la procédure d'exploitation retient, hors du service). Une demande usurpée ne fait donc rien recevoir à l'usurpateur. Le motif saisi dit « demande du titulaire » et sa date ; la trace d'extraction garde l'empreinte de l'adresse de remise.
- **Toute autre demande** (administration fiscale, autorité judiciaire, ayant droit, liquidateur) : **pas de défaut**. L'éditeur décide au cas par cas, par écrit ; l'extraction se fait alors avec ce motif, tracé en ajout seul (8.2). Au juriste : **question R18**.
- **Un compte actif** n'a pas besoin de 8.2 : il a sa copie (1.5) ; 8.2 le refuse.

### 8. Les documents d'un compte actif

**Défaut** : un compte actif garde ses documents émis **tant qu'il est actif**, même au-delà de l'échéance P11 ; le service ne les efface pas et le titulaire ne peut pas les effacer (G1). Le service tient les registres du professionnel ; c'est lui qui en répond. Que ce soit conforme à la règle de durée de la loi sur les données (art. 84) pour les données de tiers qu'ils contiennent fait partie de la **question R19**.

## Ce que cela change aux garanties, et à NF-11

- **G1** devient : « Un document émis ne change plus ; il ne se supprime pas **avant l'échéance de conservation d'un compte fermé**, et alors par un seul chemin, vérifié par la base » (ADR-016, amendement 2).
- **G5** est inchangée sur le fond ; son mécanisme est cette fiche.
- **NF-11** (PRD) contredit encore FR-009 (« ne se supprime pas… directement en base : zéro ») : **au Product Manager** de la réécrire, par exemple « zéro modification, toujours ; zéro suppression avant l'échéance d'un compte fermé ; après, la seule voie est la tâche d'effacement, sous les conditions que la base vérifie ».

## Alternatives écartées

- **Une table « corbeille »** où l'on déplacerait les documents à effacer : un déplacement est une suppression plus une insertion ; il faudrait ouvrir la suppression quand même.
- **Un réglage de session** (« mode effacement ») qui lèverait le refus : n'importe quelle requête peut poser un réglage, une injection aussi ; la condition doit tenir sur les données.
- **Rouvrir la modification pour « marquer effacé »** (effacement logique) : contraire à G1, et le contenu resterait en base au-delà de la durée.
- **Effacer à la fermeture, sans conservation** : contraire à G5 et au droit cité (P11).
- **Calculer l'échéance dans la base** depuis une durée écrite dans une migration : une valeur de pays dans le SQL (FIS1).
- **Une base par compte** pour effacer d'un bloc : écartée par l'ADR-015 (tous les comptes partagent une base).

## Conséquences

- **S0.19 pose les déclencheurs dans leur forme finale** (condition d'effacement comprise, jamais vraie tant que l'état « fermé » n'existe pas), la table `echeance_conservation` vide et les colonnes `emis_le` et `conservation_mois` ; ses tests prouvent le refus pour un compte actif. Pas de second déclencheur à réécrire en 1.7, donc pas de migration qui affaiblit une garantie. **Au Scrum Master** : redimensionner S0.19.
- **1.6** porte l'état « fermé », le déplacement de l'adresse, l'effacement table par table et l'écriture des échéances ; **1.7** porte la tâche, son activation éteinte par défaut, `journal_effacement` et la preuve dans les deux modes ; **le point irréversible S6** est l'allumage de la tâche sur une instance à données réelles.
- **8.1** lit `adresse_de_contact` pour un compte fermé ; **8.2** écrit l'archive pour l'exploitant, qui ne la remet par défaut qu'à cette adresse (point 7) ; tous deux dépendent de 1.6.
- **S4** et **5.1** : le logo imprimé est figé dans `image_emise` à l'émission, et chaque document qui l'imprime a sa ligne `image_document`.
- **4.8, 5.6** : la réponse du client va dans `reponse_devis` (ajout seul) ; **5.4** : la trace de remise dans `trace_remise` (ajout seul).
- La section « Données et flux » de l'architecture porte la ligne « compte fermé » et la durée de chaque donnée gardée.
- Questions nouvelles **R17, R18, R19** au registre ; aucune ne bloque la fabrication, toutes pèsent sur l'ouverture à de vrais utilisateurs.

## Questions pour un humain

- **R17 — Adresse d'un compte fermé.** Défaut : gardée jusqu'à l'effacement du dernier document conservé, pour prévenir d'une violation et remettre les documents au titulaire, rien d'autre. Proportionné au regard de la loi sur les données (art. 84) ? Au juriste, avec R11.
- **R18 — Qui peut demander les documents d'un compte fermé.** Défaut : le titulaire seul, remise à l'adresse gardée. Que faire d'une demande de l'administration fiscale, d'une autorité judiciaire, d'un ayant droit ou d'un liquidateur, et par quelle procédure ? Au juriste.
- **R19 — Point de départ et comptes actifs.** Défaut : la plus tardive des dates (émission, dernier paiement, dernier document qui le cite) ; un compte actif garde ses documents. Le point de départ de P11 se lit-il ainsi ? Garder au-delà de l'échéance les documents d'un compte actif est-il permis ? Au comptable et au juriste.
