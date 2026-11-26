# ADR-012 — Documents imprimables : une seule source de rendu

- **Statut** : proposée (principe). La bibliothèque a un candidat de référence (le générateur de Carnet) ; sa reprise attend une **décision humaine**, la question T13, avant la story 5.1.
- **Proposée par** : l'Architecte, le 2026-11-18
- **À valider par** : Gilles Maury
- **Fabrication** : contre le profil du pays (ADR-016), avec la story 5.1, une fois T13 répondue. *(Avant l'amendement 2 : « après le comptable, le contenu dépend de C1 à C4 et C7 à C9 » ; ces points s'appellent désormais M1 à M9 et ne sont plus en attente.)*
- **Amendée le 2026-11-18 (3)**, avec l'ADR-019 et l'ADR-020 : (1) le **lien d'une facture** (FR-045) existe désormais comme seconde surface ouverte sans compte (ADR-019) ; il **n'entre toujours pas dans le message de remise**, qui joint le fichier (FR-043) : le paragraphe « Pourquoi pas un lien » reste juste pour le message, sa phrase « que rien ne spécifie » est périmée ; (2) le même port `RenduDocument` fabrique le fichier téléchargé par ce lien, sous un compteur par lien (ADR-019, point 4), et les fichiers de l'export d'une période (ADR-020).
- **Amendée le 2026-11-18 (2)**, après le rapport de validation (`docs/conception/07-validation.md`, corrections **B3** et **A7**) : (1) la phrase « aucun gabarit n'est dessiné avant le comptable » est retirée : les gabarits se fabriquent contre le profil, et **l'emplacement des mentions sur la page est un choix de produit** (PRD, FR-040 ; 06 § 5.1 : non sourcé) ; (2) le courriel du service **joint le fichier** au message (section « Remise par courriel ») ; (3) les phrases « rien ne sera construit avant C7 » et « stories 5.1 à 5.3 en attente du comptable » sont périmées et réécrites.
- **Amendée le 2026-11-18** : Carnet a un générateur de PDF en service (son ADR-018 : `typst` embarqué dans le programme, gabarits versionnés, polices embarquées, aucun accès réseau au rendu ; vérifié présent dans ses dépendances et dans `adaptateurs/src/pdf.rs`). Il devient **le candidat de référence**. Le choix reste reporté à la story concernée, pour la raison dite ci-dessous.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la fabrication n'attend plus un comptable. Le contenu d'un document vient de son instantané, ses mentions de la liste du profil pour ce type de document et ce régime ; une mention « non renseignée » ne s'imprime pas ; aucun élément de certification n'est imité tant que le dispositif n'est pas raccordé.

## Contexte

Trois des quatre voies de remise passent par un document présentable : papier imprimé, fichier envoyé par le professionnel, courriel du service (FR-040 à FR-043). Le PRD demande que le fichier soit **identique** au document présentable (FR-042).

Le prototype imprime la page par le navigateur (`MVP.md` §1) : sur téléphone, le résultat dépend du navigateur et de l'appareil, et l'obtention d'un fichier à partager n'est pas fiable.

Le kit n'a rien pour fabriquer un document. L'hébergement prouvé pour le kit ne permet pas de faire tourner un navigateur côté service.

## Décision proposée

- **Une seule source de rendu** : le service fabrique un **fichier PDF** à partir de l'**instantané** du document émis, derrière un port `RenduDocument` du domaine.
  - Imprimer = imprimer ce fichier.
  - Envoyer soi-même = partager ce fichier.
  - Le courriel du service **joint** ce fichier (amendement 2, ci-dessous).
- Le fichier est **refabriqué à la demande** à partir de l'instantané (qui ne change plus) ; il n'est pas gardé. Deux demandes donnent le même contenu.
- L'aperçu à l'écran est une vue des mêmes données, sans prétendre être le document.
- **Critères de la bibliothèque** : écrite en Rust sans programme extérieur, licence compatible, maintenance active vérifiée à la date de 5.1, polices embarquées (caractères accentués), plusieurs pages, effet mesuré sur la taille du programme. Candidat : le générateur de Carnet (ci-dessous), sous T13.
- **Gabarits** (amendement 2) : ils se fabriquent **contre le profil**. Le contenu vient de l'instantané et de lui seul ; les mentions sont celles du profil (P7) pour ce type et ce régime, dans leur ordre ; la forme du numéro vient de P8 ; les montants s'affichent d'après P1. **L'emplacement des mentions sur la page est un choix de produit** (FR-040), parce qu'aucune source ne le fixe (06 § 5.1 : non renseigné) : un gabarit par type de document, sans aucun texte propre à un pays (FIS1). Le logo imprimé est celui que l'instantané cite, figé à l'émission (ADR-017, point 2).

**Remise par courriel : le fichier est joint** (amendement 2, correction B3 ; story 5.4)

- **[Choix]** Le message de remise (FR-043) porte le **fichier PDF en pièce jointe**, et **aucun lien**.
- **Quand il est fabriqué** : la file des courriels (ADR-010) garde, pour un message de remise, **l'identifiant du document émis**, pas le fichier ni son contenu. La tâche d'envoi fabrique le fichier depuis l'instantané **au moment de l'envoi**, le joint, l'envoie, et ne le garde pas. Après l'envoi réussi, le corps du message est effacé comme les autres ; la référence au document reste (elle n'est pas secrète). Un nouvel essai refabrique le même fichier.
- **Ce qui ne part pas** : un document qui n'est pas « émis » (par exemple « en attente de certification » sur un profil raccordé : il n'est pas imprimable, ADR-016, point 7) ; un fichier qui dépasse une **borne de taille**, réglable par l'environnement (**[Choix]** 5 Mo par défaut, très au-dessus d'un document ordinaire : c'est une borne de sûreté), refusé et nommé au professionnel.
- **Nom du fichier joint** : `<type>-<reference>.pdf`, avec la clé générique du type, jamais un libellé de pays.
- **Pourquoi pas un lien** : un lien de téléchargement suppose une **seconde surface ouverte sans compte** (jeton, durée, limites, page), que rien ne spécifie : le « lien d'une facture » (défaut N10) n'a pas d'exigence au PRD. Le fichier joint marche pour tous les types (devis, facture, facture d'acompte, avoir), se garde sur le téléphone du client sans réseau, et est **le même fichier** que celui qu'on imprime (FR-042).
- **Ce que cela coûte** : un message plus lourd pour le client sur réseau lent ; et le **prestataire d'envoi voit le contenu du document** (montants, identité du client), et non plus seulement un lien. Le flux externe « prestataire d'envoi » de l'architecture le dit (`04-architecture.md`, Données et flux).
- **Le lien d'acceptation d'un devis** (ADR-011, story 5.5) reste à part : le professionnel le demande et le transmet. L'ajouter au message de remise d'un devis est une **décision de produit**, additive, au Product Manager.

**Amendement du 2026-11-18 : le générateur de Carnet**

- **Ce qu'il apporte** : il répond aux critères posés plus haut (écrit en Rust, sans programme extérieur, polices embarquées, plusieurs pages, licence Apache-2.0 selon l'ADR-018 de Carnet) et il tient déjà derrière un port de l'application.
- **Ce qui demande une décision humaine avant de le reprendre** : d'après l'ADR-018 de Carnet, `typst` tire une bibliothèque touchée par deux avis de sécurité sans correctif et plusieurs bibliothèques non maintenues ; Carnet les accepte par des **exceptions d'audit**, à condition qu'aucun gabarit ne lise de fichier. Reprendre le générateur, c'est reprendre cette **acceptation de risque** : elle se décide par un humain, pas par un agent, et elle est à relire à la date de la story (question T13).
- **Ce qui pèse** : le programme grossit nettement (moteur et polices). À mesurer face à l'hébergement visé.
- **Ce qui n'est pas repris, quoi qu'il arrive** : les gabarits de documents de Carnet, ses modules de factures et de devis, l'assemblage de PDF reçus, le service d'édition de modèles (ADR-015, point 3). Les gabarits de Devis-Factures sont écrits à neuf, contre le profil (amendement 2).
- **Rien de cela n'entre au Sprint 0.**

## Alternatives écartées

- **Impression de la page par le navigateur** (prototype) : rendu variable d'un téléphone à l'autre ; pas de fichier fiable ; « identique » ne serait pas vrai.
- **Fabrication du PDF dans le navigateur** : alourdit l'écran sur réseau lent, et le document ne viendrait plus du service seul.
- **Navigateur piloté côté service** : trop lourd pour l'hébergement visé.
- **Deux rendus** (une page pour imprimer, un fichier pour envoyer) : deux gabarits à tenir identiques, donc tôt ou tard différents.

## Conséquences

- Le service a une tâche plus coûteuse que les autres (fabriquer un fichier) : à borner (taille, délai) et à mesurer.
- Un document de plusieurs pages et un logo sont à prévoir dès le choix de la bibliothèque. Le logo (FR-010) n'a d'usage qu'ici : il est proposé comme sous-story détachée de 2.1.
- La régression visuelle des documents se fait en comparant le fichier produit à une référence, dans le gate `visuel`.
- Les stories 5.1 à 5.3 se fabriquent contre le profil, après T13 ; rien dans la première tranche ni au Sprint 0. La story 5.4 joint le fichier (amendement 2).
- Le fichier se fabrique aussi pour la copie des données (ADR-018) et pour l'extraction des documents d'un compte fermé (ADR-017) : même port, même gabarit.
