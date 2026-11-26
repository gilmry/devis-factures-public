# ADR-009 — Travail sans réseau et résolution des conflits

- **Statut** : en deux parts
  - **Cadre : accepté.** Décidé par Gilles Maury le 2026-11-18 (registre, lignes Q4, N1, N2, et **O1 : sans réseau, devis sans client, rattaché au retour du réseau**).
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury.
- **Questions liées** : O2, O10. O1 est répondue.
- **Amendée le 2026-11-18** : Gilles Maury a répondu à O1 : **devis sans client**. Sans réseau, on prépare le devis sans client ; on le rattache à un client au retour du réseau (registre, ligne O1). Le point 4 du mécanisme et la conséquence sur O1 sont réécrits. Carnet n'apporte rien sur le travail sans réseau ; il apporte le motif de la version optimiste sur un seul agrégat.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : sans réseau, un brouillon garde ses lignes et ses prix mais **n'affiche aucun total** (le calcul appartient au service seul). Défauts du registre : un brouillon peut rester sans client en ligne aussi (O10) ; à la déconnexion, le service prévient puis efface de l'appareil l'élément pas encore en ligne si le professionnel confirme (O2).
- **Amendée le 2026-11-19 (architecture v0.9, écart S1V2-E16)** : conflits, point 3, **forme provisoire jusqu'à la story S1** (Sprint 3), pour l'identité de l'entreprise puis la fiche et le brouillon : le 409 garde la saisie à l'écran, rien n'est écrit, la version en ligne devient le départ, et l'écran nomme les deux issues (enregistrer de nouveau remplace la version faite ailleurs ; recharger montre la version en ligne). Deux termes de N2 sont tenus (le professionnel choisit, rien n'est écrasé à son insu) ; le troisième, « le service montre les deux versions », **manque** : la story S1 l'apporte et fait revenir le code au cadre décidé.

## Contexte

Le produit vise d'abord le Niger, sur téléphone, avec un réseau lent ou intermittent.

**Ce que le PO a décidé**

- N1 : sans réseau, on peut **préparer un nouveau brouillon de devis** et **créer une fiche client**. **Pas de consultation de l'existant hors réseau** dans la première version. Les données se déposent en ligne au retour du réseau.
- N2 : une même donnée modifiée sur deux appareils, **le professionnel choisit** ; le service montre les deux versions, **rien n'est écrasé à son insu**.

Contraintes : le rejeu ne doit pas dépendre d'une tâche côté service (l'hébergement prouvé pour le kit arrête un programme inactif) ; rien dans le kit pour ce sujet, **et rien dans Carnet** (ni service worker, ni stockage sur l'appareil).

## Décision proposée (mécanisme)

**Sans réseau**

1. Un **service worker** garde en cache les pages statiques et les îlots après la première visite connectée. Il ne met en cache **aucune réponse de l'API**.
2. Une **boîte d'envoi sur l'appareil** (IndexedDB) reçoit les créations faites sans réseau. Chaque élément porte l'identifiant du compte, son propre identifiant (UUID tiré par l'appareil) et son état : « pas encore en ligne » ou « refusé, avec le motif ».
3. Côté service, **créer est rejouable** : la création porte son identifiant ; la rejouer à l'identique ne crée rien de plus et répond comme la première fois. Le même identifiant avec un autre contenu est un conflit, pas un écrasement.
4. Au retour du réseau, **l'appareil rejoue** la boîte d'envoi quand l'application est ouverte. Un élément refusé reste sur l'appareil, visible, avec son motif. **Il n'y a plus d'ordre à tenir entre fiche client et brouillon** (amendement) : un brouillon préparé sans réseau n'a pas de client, donc ne cite rien.
5. Le chemin est **le même en ligne** : une création en ligne passe par la même opération rejouable. Le hors-réseau n'ajoute pas de route au service.
6. La boîte d'envoi n'affiche et n'envoie ses éléments que pour le compte qui les a créés.

**Devis sans client (décision O1, amendement du 2026-11-18)**

- Dans le domaine, le client d'un brouillon devient **facultatif**. Un brouillon sans client est un brouillon valide, marqué « à rattacher ».
- Sans réseau, l'écran ne propose **aucun** client : ni liste gardée sur l'appareil, ni client créé sur place rattaché d'office. La création d'une fiche client sans réseau reste possible (N1), comme un geste séparé.
- Au retour du réseau, le brouillon s'enregistre en ligne sans client. Le professionnel le **rattache** ensuite, en ligne, à un de ses clients (y compris une fiche créée sans réseau, une fois celle-ci en ligne) : c'est une modification ordinaire du brouillon, avec sa version.
- **En ligne, la règle du PRD ne change pas** (FR-030 : on choisit un client ; « pas de client choisi » est un refus). C'est l'écran en ligne qui l'exige ; le service, lui, accepte un brouillon sans client, puisque c'est le même chemin. Faut-il aussi permettre en ligne d'enregistrer un brouillon sans client ? Question O10, non tranchée ici.
- **Un brouillon sans client ne pourra pas être envoyé** : cette règle appartient à « brouillon complet », qui attend le comptable (story 4.7).
- Aucune donnée existante n'est gardée sur l'appareil : la limite de la boîte d'envoi ne s'agrandit pas.

**Conflits**

1. L'identité de l'entreprise, chaque fiche client et chaque brouillon portent une **version** (entier qui monte à chaque enregistrement).
2. Une modification ou une suppression dit **de quelle version elle part**. Le service l'applique seulement si c'est encore la version en ligne ; sinon il **refuse** (409) et renvoie la version en ligne.
3. L'écran montre **les deux versions**, la sienne et celle en ligne ; le professionnel garde l'une ou l'autre. Garder la sienne la renvoie en partant de la nouvelle version.
4. Si la donnée a été supprimée ailleurs, il le voit et choisit de la recréer ou d'abandonner.
5. Le choix porte sur **la version entière**. Pas de fusion champ par champ dans la première version.

Comme on ne modifie pas l'existant hors réseau en première version, les conflits ne naissent qu'en ligne (deux appareils, deux onglets). Le mécanisme servira tel quel si la modification hors réseau est ouverte plus tard.

## Alternatives écartées

- **Le dernier qui enregistre gagne** : contraire à N2.
- **Fusion automatique (structures de type CRDT)** : lourde, et elle décide à la place du professionnel, ce que N2 refuse.
- **Synchronisation en arrière-plan par le navigateur** (Background Sync) : absente de plusieurs navigateurs de téléphone ; le rejeu à l'ouverture de l'application marche partout. Peut s'ajouter plus tard, sans rien défaire.
- **Copie locale complète des données** : contraire à N1 ; exposerait toutes les données sur un téléphone perdu.
- **Identifiants tirés par le service** : une création dont la réponse se perd serait rejouée en double.
- **Verrou sur la donnée pendant qu'on la modifie** : un téléphone qui perd le réseau garderait le verrou.

## Conséquences

- **O1 est répondue (devis sans client)** : la story 4.3 n'est plus bloquée. Son premier critère et son périmètre (« pour un client déjà enregistré »), ainsi que le premier critère de FR-032, **sont dépassés** : à réécrire par le Scrum Master. Un critère s'ajoute : rattacher un client à un brouillon qui n'en a pas (story proposée S5, ou critère de 4.2).
- **Question O2** : se déconnecter avec un élément pas encore en ligne (l'empêcher, prévenir, ou garder pour la prochaine connexion du même compte).
- **Limite à accepter ou non** : les éléments de la boîte d'envoi sont lisibles par quelqu'un qui fouille le navigateur d'un téléphone déverrouillé. Les chiffrer sur l'appareil ne protège pas vraiment (la clé y serait aussi). La protection est le verrouillage du téléphone. Risque résiduel à faire accepter par le PO avant l'ouverture à de vrais utilisateurs.
- **Limite du navigateur** : il peut vider son stockage. L'écran demande le stockage persistant et prévient si l'enregistrement local échoue. « Zéro brouillon perdu » (NF-03) se garantit côté service, pas côté appareil.
- Stories touchées : 3.1 (création sans réseau), 3.3, 4.2 et 2.1 (conflit), 4.3 ; deux stories nouvelles proposées (choisir entre deux versions ; créer une fiche client sans connexion).
- Le harnais `e2e` doit savoir couper et rétablir le réseau, et ouvrir deux sessions du même compte : travail du socle.
- Le 409 vient de l'enveloppe d'erreur de Carnet, qui a aussi le motif de la version optimiste sur deux agrégats (ses paramètres d'établissement, les pages de son site). Restent à construire : la version sur chaque donnée modifiable, la **version en ligne renvoyée dans le 409**, les créations rejouables, le service worker et la boîte d'envoi sur l'appareil. Rien de cela n'existe dans Carnet.
