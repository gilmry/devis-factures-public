# ADR-010 — Courriel envoyé par le service

- **Statut** : en deux parts
  - **Cadre : accepté.** Décidé par Gilles Maury le 2026-11-18 (registre, lignes Q5 et N4).
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury.
- **Questions liées** : T3 (prestataire et domaine d'envoi, **montée d'un cran**), O6. O3 est répondue.
- **Amendée le 2026-11-18** : on reprend la **boîte d'envoi** de Carnet (table des courriels sortants, envoi par SMTP en tâche du serveur) au lieu d'un envoi pendant la demande. O3 est répondue : l'adresse du compte est toujours confirmée. Le mécanisme est réécrit ci-dessous ; l'alternative « file d'attente et tâche de fond » n'est plus écartée.
- **Amendée le 2026-11-18 (2)** : Gilles Maury a tranché T10 (registre, tableau « Tranchés ») : **ce qui vient de lui, Carnet et kit Foyer, entre sous licence MIT**. La réserve « sous réserve de T10 » est levée ; le portage suit la méthode de l'ADR-015 (fichier d'avis, un commit par pièce).
- **Amendée le 2026-11-18 (3)**, après le rapport de validation (corrections B2 et B3). (1) **Remise d'un document (story 5.4) : fichier joint, sans lien** (ADR-012, amendement 2). La ligne de la file garde l'identifiant du document émis ; la tâche d'envoi fabrique le PDF depuis l'instantané au moment de l'envoi, le joint par `lettre` (message en plusieurs parties : texte du gabarit, puis le fichier), ne le garde pas ; le corps est effacé après l'envoi comme les autres. Carnet n'envoie que du texte : la pièce jointe est **neuve**. Le prestataire d'envoi voit désormais le contenu des documents remis. **Preuve sans envoi** : le gate `integration` joue la tâche d'envoi avec un transport de capture (`lettre` en offre qui n'envoient rien, en mémoire ou dans un fichier) et vérifie le message en plusieurs parties, le nom du fichier joint, et que l'empreinte du fichier joint est celle du rendu de l'instantané ; aucun gate n'envoie de vrai courriel. (2) **Une sorte de message s'ajoute** : l'avertissement d'une violation (story 8.1), déposé par une commande d'exploitation, en accès de plateforme énuméré ; un compte fermé le reçoit à son adresse de contact (ADR-017). L'extraction des documents d'un compte fermé (8.2) **ne passe pas par la file** : la commande écrit l'archive pour l'exploitant (ADR-017, point 7). (3) À la **fermeture d'un compte**, ses messages encore en attente sont effacés (ADR-017, point 2). (4) Vocabulaire : cette fiche appelle « boîte d'envoi » la **file des courriels** du service ; l'attente des créations sur le téléphone (ADR-009) s'appelle « attente sur l'appareil ».

## Contexte

**Ce que le PO a décidé** : parmi les quatre voies de remise, le service envoie un courriel **au nom de l'entreprise du professionnel**, et la réponse du client **arrive chez le professionnel**.

Le courriel est aussi nécessaire **dès la première tranche** : mot de passe oublié (FR-003), et confirmation de l'adresse si elle est retenue.

Le kit n'a rien pour envoyer un message ; Carnet a une boîte d'envoi (ADR-015). Aucun prestataire ni nom de domaine d'envoi n'existe pour le projet.

## Décision proposée (mécanisme)

**Repris de Carnet** (`adaptateurs/src/courriel.rs`, table `courriel_sortant`, tâche dans `http-a/src/bin/serveur.rs`)

- Un cas d'usage **ne fait que déposer** son message dans une table, **dans la même transaction** que l'écriture métier. Rien n'est envoyé si l'écriture échoue ; rien n'est perdu si l'envoi échoue.
- Une tâche du serveur vide la boîte par lots, par **SMTP** (bibliothèque `lettre`, TLS), avec un nombre de tentatives borné ; seule une **catégorie** d'erreur est gardée, pas la réponse du serveur distant (elle cite souvent l'adresse).
- Sans SMTP configuré, les messages restent en base : c'est ce que lisent les tests. **Aucun gate n'envoie de vrai courriel.** Il n'y a donc pas besoin d'un faux adaptateur à part.
- Les **domaines d'exemple** ne sont jamais servis ; seuls les messages récents partent.

**À changer en la portant**

- **Le garde-fou de Carnet ne tient plus.** Il repose sur une idée : les adresses des comptes ont été saisies par une personne habilitée, donc on peut leur écrire sans liste blanche. Avec une **inscription ouverte**, n'importe qui saisit n'importe quelle adresse. À construire : au plus un message de confirmation par adresse toutes les 15 minutes et cinq par 24 heures, comptés en base (valeurs de l'ADR-005) ; texte fixe ; rien de saisi par le demandeur dans le message (ADR-005).
- **Envoi sans attendre le prochain passage de la tâche** pour les messages qu'un utilisateur attend devant son écran (confirmation, mot de passe oublié) : une tentative juste après le dépôt, la tâche gardant les reprises.
- **Dépendance à un programme qui reste en marche** : la tâche ne tourne que si le programme tourne. Carnet règle son hébergeur pour ne pas l'arrêter (son ADR-025, lu, non vérifié ici). Si la cible arrête un programme inactif, les reprises n'ont lieu qu'à la requête suivante : acceptable avec la tentative immédiate ci-dessus. À confirmer avec la cible (T4).
- **Le corps du message est gardé en base, lien compris**, chez Carnet. Un lien de confirmation ou de mot de passe y reste donc lisible en clair jusqu'à son usage ou son échéance. Ici : **le corps est effacé dès l'envoi réussi**, et la boîte est purgée après quelques jours. Hors production, le corps reste (les tests le lisent).
- **Adresse de réponse** : Carnet n'en pose pas. À ajouter pour la remise d'un document (N4), au moment de la story 5.4.

**Ce qui ne change pas de la première version**

- **« Au nom de l'entreprise »** : nom affiché « *Nom de l'entreprise* via Devis-Factures » ; adresse d'expédition **sur le domaine du service** ; en-tête de réponse vers une adresse **confirmée** du professionnel. Le service **n'envoie jamais avec l'adresse du professionnel comme expéditeur**.
- **Adresse de réponse** : celle du compte, toujours confirmée depuis O3. L'adresse de l'entreprise, si elle est différente, ne sert que si elle est confirmée à son tour (question O6).
- **Remise d'un document** : texte fixé par gabarit, sans contenu libre (critère de sécurité de FR-043) ; destinataire pris dans la fiche du client ; envois comptés par compte, en base.
- Messages en français, en texte simple d'abord.

## Alternatives écartées

- **Envoyer avec l'adresse du professionnel comme expéditeur** : usurpation aux yeux des messageries ; rejet ou classement en indésirable.
- **Faire envoyer par la messagerie du professionnel** (lien `mailto:`) : c'est déjà la voie « fichier envoyé par le professionnel » ; ce n'est pas un courriel du service.
- **API propre à un prestataire** : enferme chez lui ; SMTP suffit et se remplace.
- **Envoi pendant la demande, sans boîte d'envoi** (proposition de la première version) : abandonnée ; un envoi qui échoue après l'écriture métier laisserait un compte sans son message, et Carnet a déjà la boîte d'envoi.
- **Un port `Messagerie` avec un faux adaptateur** (première version) : inutile, la boîte en base joue ce rôle dans les tests.
- **Brancher le compte de messagerie du professionnel** (accès délégué) : des secrets de tiers à garder, bien au-delà du besoin.

## Conséquences

- **Question T3, montée d'un cran** : depuis O3, **personne ne peut créer de compte sur une instance en ligne sans envoi de courriel configuré**. Il faut un prestataire et un **nom de domaine d'expédition déclaré correctement**. Non bloquant pour la fabrication (les tests lisent la boîte en base) ; **bloquant pour toute démonstration en ligne où l'on s'inscrit**, pas seulement pour la mise en production.
- Un flux externe de plus, inscrit dans « Données et flux » de l'architecture. Le prestataire voit l'adresse du destinataire, le nom de l'entreprise et le texte. Sa juridiction compte pour Q11.
- La boîte d'envoi est une **table du propriétaire** (elle porte le compte), lue par la tâche d'envoi en accès de plateforme (ADR-015, point 4).
- Un message qui n'arrive pas (adresse fausse, boîte pleine) n'est pas toujours connu au moment de l'envoi. La première version ne lit pas les retours du prestataire : le professionnel voit « envoyé », pas « reçu ». À dire dans l'écran.
- La boîte d'envoi est à porter au socle, avant les stories 1.1 et 1.3. T10 est tranchée (licence MIT) : méthode de l'ADR-015.

