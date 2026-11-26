# ADR-019 — Lien de consultation d'un document émis : une seconde surface ouverte sans compte

- **Statut** : en deux parts
  - **Cadre : défaut annoncé** au registre (`PROJET.md`, ligne N10 : « le lien d'une facture sert à la consulter et la télécharger »), écrit en exigence par le PRD v0.4 (**FR-045**). Renversable par Gilles Maury d'une phrase.
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18 (architecture v0.7). À valider par Gilles Maury.
- **Défaut réversible posé ici parce qu'il relève du produit, pas de la technique** : la **durée de validité** du lien (question **R20**).
- **Amendée le 2026-11-19** (architecture v0.8, alignement sur le backlog v0.6), sans changer le mécanisme : la story de FR-045 est **5.7** ; la borne du rendu s'écrit « au plus 20 fichiers par lien et par 24 heures », en **fenêtre fixe** (point 4) ; redemander un lien remet son compteur à zéro (point 2).
- **Touche** : ADR-005 (tables globales, accès de plateforme), ADR-011 (même mécanisme, même table), ADR-012 (rendu du fichier ; « Pourquoi pas un lien »), ADR-017 (point 2 : effacé à la fermeture), `04-architecture.md` v0.7 (Couches 2 à 4, Données et flux, Contrat, Sécurité).

## Contexte

FR-045 demande qu'un client, **sans compte**, ouvre depuis son téléphone une facture, une facture d'acompte ou un avoir émis, et **en télécharge le fichier**. Il n'y a ni code ni réponse : le client n'agit pas sur une facture. Le PRD laisse à l'Architecte la forme du lien, sa durée, ses limites, sa page et sa révocation (FR-045, « Préalable »).

L'ADR-012 (amendement 2) avait écarté le lien du message de remise parce que cette surface n'était pas spécifiée. Elle l'est ici ; **le lien n'entre toujours pas dans le message** (FR-043 : fichier joint, sans lien).

Deux contraintes pèsent :

- **Aucun état de sécurité en mémoire** (K10) : compteurs et liens en base.
- **Le rendu d'un fichier PDF est la tâche la plus coûteuse du service** (ADR-012, Conséquences), et ici n'importe qui peut la déclencher avec un lien valable.

## Décision proposée

### 1. Le même mécanisme que le lien d'acceptation, sans le code

**[Choix]** On reprend l'ADR-011 tel quel pour le jeton, et l'ADR-005 pour sa garde :

- Le lien porte un **jeton de 32 octets** tiré au hasard, **placé après le `#`** de l'adresse : il n'est envoyé au serveur ni avec la page, ni dans un journal, ni à un autre site (`Referrer-Policy: no-referrer`, en-tête du kit). L'îlot de la page le lit et l'envoie **dans le corps** d'une requête.
- Seule son **empreinte SHA-256** est en base (suffisante pour un secret long tiré au hasard, ADR-005). Le service ne peut pas redonner le même lien.
- **Pas de code** : N10 ne demande que consulter et télécharger. Un code exigerait l'adresse du client sur chaque facture, et un client sans adresse ne pourrait plus rien ouvrir. Le risque accepté est nommé au point 4.

### 2. Une seule table pour les deux usages

**[Choix]** La table **`lien_document`** sert au lien d'acceptation d'un devis (stories 5.5, 5.6) **et** au lien de consultation (FR-045) ; sa colonne `usage` vaut `acceptation` ou `consultation`. Elle est **créée par 5.5** avec cette colonne ; la story de FR-045 n'ajoute que l'usage `consultation`. Deux tables auraient deux fois le même jeton, la même empreinte, les mêmes limites : DRY.

| Colonne | Contenu |
|---|---|
| `identifiant`, `compte`, `document` | Le lien, son compte, le document émis (clé étrangère composée vers `document_emis`). **Le sens permis** : une table effaçable cite un document émis, jamais l'inverse (ADR-017, point 2) |
| `usage` | `acceptation` ou `consultation` |
| `empreinte_jeton` | Unique |
| `cree_le`, `valable_jusqu_au` | `valable_jusqu_au` : pour l'acceptation, rien (le lien vaut tant que le devis est `envoye` et sa validité non passée, ADR-011) ; pour la consultation, la date calculée au point 3 |
| `fichiers_compte`, `fichiers_depuis` | Compteur des fichiers fabriqués par ce lien, et début de sa fenêtre (point 4) |
| colonnes du code (5.6) | Empreinte du code, échéance, essais : remplies pour l'acceptation seulement |

- **Un lien par document et par usage** : unicité `(compte, document, usage)`. **Redemander** remplace l'empreinte et les dates sur la même ligne, et remet le compteur des fichiers à zéro (ADR-011, amendement 2 : l'ancien lien cesse de valoir). **Retirer** efface la ligne.
- **Table globale**, comme `session` et `jeton_lien`, et pour la même raison : la route publique la lit **par l'empreinte, avant de connaître le compte**. Elle porte quand même `compte` ; une fois la ligne trouvée, la lecture du document se fait **dans la transaction du propriétaire** (politique par ligne de `document_emis` active). Le gate PRO1 reçoit cette exception, avec sa raison ; la lecture par empreinte rejoint la liste des accès hors propriétaire énumérés par S0.9.
- Chaque lien **de consultation** créé laisse une ligne dans **`trace_remise`** (voie `lien`, destinataire vide) : l'historique des remises survit au remplacement et au retrait. La table `trace_remise` vient avec 5.4 ; le lien d'acceptation de 5.5, fabriqué avant elle, n'y écrit pas (sa trace est `reponse_devis`).

### 3. Qui le demande, pour quoi, et jusqu'à quand

- **Qui** : le professionnel connecté, propriétaire du document. **Pour quoi** : une facture, une facture d'acompte ou un avoir **émis** (types génériques, P7). **Refusé** : un brouillon (pas un document émis) ; un document « en attente de certification » ou « refusé par le dispositif » sur un profil raccordé (non imprimable, ADR-016, point 7, comme pour le courriel, ADR-012) ; un devis (il a son lien d'acceptation).
- **Durée (défaut réversible, question R20)** : le lien vaut **30 jours à compter de sa création**, réglable par l'environnement. Raison : une facture n'a pas de date de validité ; le lien n'est qu'un moyen de remise, le client garde le fichier qu'il a téléchargé ; un lien transféré ou oublié ne doit pas ouvrir la facture indéfiniment. Le professionnel peut en redemander un, ce qui remet la durée à zéro. Durée et point de départ se changent sans migration (colonne `valable_jusqu_au` calculée par le service).
- **Le lien cesse de valoir** : à son échéance (la date `valable_jusqu_au` est passée dans le fuseau du profil, P14) ; quand le professionnel le **retire** ; quand il en **redemande** un ; à la **fermeture du compte** (ADR-017, point 2 : `lien_document` est effacée, les deux usages) ; jamais par l'effacement du document, qui ne peut pas arriver avant la fermeture.
- **Une facture couverte par un avoir**, ou « annulée » par un avoir total, reste consultable par son lien : elle ne change pas (G1). La page dit **que des avoirs existent**, par un **nombre**, sans référence, ni montant, ni identifiant (proposition du PM, FR-045) ; chaque avoir a son propre lien, si le professionnel en demande un.

### 4. Ce que la surface expose, et ce qui la borne

| Attaque | Réponse |
|---|---|
| Deviner un lien | 32 octets tirés au hasard : impossible en pratique. Les essais au hasard sont freinés par la limite d'adresse réseau des routes ouvertes (second rideau, ADR-005) |
| Le lien fuit (transféré, téléphone prêté, capture d'écran) | **Risque accepté, nommé** : qui a le lien voit ce document, et rien d'autre. C'est ce que donne déjà le fichier transmis par une autre voie (FR-042, FR-043). Bornes : durée (point 3), retrait, remplacement |
| Fuite par l'adresse, les journaux, le site suivant | Jeton après le `#`, jamais dans le chemin ni les paramètres ; `Referrer-Policy: no-referrer` ; journal sans corps de requête (Couche 7) |
| Énumération : savoir qu'un lien a existé | **Même réponse** (404, code stable `lien_invalide`) pour un lien inconnu, faux, retiré, remplacé, périmé, ou d'un compte fermé |
| Épuiser le service par le rendu | **Compteur en base, par lien** : au plus **20 fichiers par lien et par 24 heures** (**[Choix]** réversible, réglable par l'environnement), puis 429. **Fenêtre fixe** : elle s'ouvre au premier fichier fabriqué (`fichiers_depuis`) et dure 24 heures ; une demande qui arrive après sa fin ouvre une nouvelle fenêtre et remet `fichiers_compte` à zéro ; le compteur s'incrémente dans la transaction qui le vérifie (deux demandes simultanées ne passent pas toutes deux la borne) ; borne de taille de l'ADR-012 ; même port de rendu, aucun fichier gardé. La consultation de la page ne fabrique rien : elle lit l'instantané |
| Lire autre chose que ce document | La réponse ne porte **aucun identifiant interne** (ni du document, ni du compte, ni du client) : seulement la vue de l'instantané, sa référence, le nombre d'avoirs ; aucune donnée du compte hors de l'instantané (ni adresse de contact, ni autre document) |
| Texte piégé dans l'instantané (désignations, notes) | Svelte échappe ; HTML brut interdit par `verify` ; CSP par empreintes, la même que les autres pages |
| Indexation, cache partagé | Page et réponses `Cache-Control: no-store` ; la page porte `noindex` ; le jeton n'étant pas dans l'adresse, rien d'indexable ne le contient |
| Écrire | Aucune écriture par le lien, hormis le compteur. Les routes publiques ne reçoivent pas de session et n'en tiennent pas compte |

### 5. La page et le téléchargement

- **Page** : la page statique du lien (ADR-011), avec un second îlot « consulter » ; même gabarit léger, même CSP. Elle montre la vue de l'instantané (comme l'aperçu du professionnel, ADR-012), la mention de non-certification du profil tant que le dispositif est « requis, non raccordé » (FR-072), et rien qui imite un élément de certification.
- **Téléchargement** : l'îlot **envoie le jeton dans le corps** d'une requête `POST` et reçoit le fichier PDF (`application/pdf`, `Content-Disposition: attachment`, nom `<type>-<reference>.pdf` de l'ADR-012) ; il le remet au navigateur comme un fichier à enregistrer. **Raison** : un simple lien `GET` vers le fichier mettrait le jeton dans l'adresse (ADR-011, « Alternatives écartées »). Le fichier est **le même** que celui qu'on imprime (FR-042).

## Alternatives écartées

- **Le lien dans le message de remise** : contraire à FR-043 (fichier joint, sans lien) ; et le service ne garde pas le jeton en clair, il devrait en tirer un nouveau à chaque envoi.
- **Un code, comme pour l'acceptation** : écarté ci-dessus (point 1).
- **Un lien sans fin de validité** : un lien oublié ouvrirait la facture pendant toute la durée de conservation du document (P11 ; valeur au profil, ADR-016, point 10).
- **Une table à part pour la consultation** : deux fois le même mécanisme.
- **Un jeton de téléchargement court, à usage unique, dans l'adresse du fichier** : un mécanisme de plus pour ce que le `POST` fait déjà.
- **Une table non globale lue par un accès de plateforme** : la route publique ne connaît pas le compte avant d'avoir trouvé le lien ; c'est le cas de `session` et `jeton_lien`, traité de la même façon.

## Conséquences

- **5.5** crée `lien_document` avec sa colonne `usage`, globale, exception PRO1 avec sa raison ; aucun tour de plus.
- **La story de FR-045** (**5.7**, backlog v0.6, Sprint 11) : usage `consultation`, routes publiques « consulter » et « fichier », compteur, page, boutons « obtenir le lien » et « retirer le lien » sur la fiche d'un document émis. Elle dépend de 5.5 (la table), de 5.4 (`trace_remise`), de 6.11 (rendu de la facture) et donc de T13.
- **1.6** efface `lien_document` (les deux usages) à la fermeture : la ligne « Lien d'acceptation et code » du point 2 de l'ADR-017 se lit ainsi. La table étant globale, elle s'efface par l'**accès de plateforme** de la transaction de fermeture, comme `session` et `jeton_lien` (ADR-017, point 2, introduction).
- Les routes `/api/public/…` ne sont plus « les seules du lien d'acceptation » : ce sont celles des **deux** liens. Les phrases qui le disaient (ADR-011, architecture Couche 3) sont mises à jour.
- La section « Données et flux » porte la ligne du client qui consulte sans compte, et la lecture « si le lien fuit ».
- **Question R20** (durée) : au PO. Aucune ne bloque la fabrication.

## Questions pour un humain

- **R20 — Durée de validité du lien d'une facture.** Défaut : 30 jours après sa création, renouvelable en redemandant un lien (l'ancien cesse alors de valoir). Plus long (jusqu'au paiement ?), plus court ? Au PO.
