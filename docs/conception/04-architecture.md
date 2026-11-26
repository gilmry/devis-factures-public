---
livrable: Architecture technique
projet: Devis-Factures
persona: Architecte (BMAD, TOGAF phases C-D)
version: 0.9 (à valider ; v0.9 : report de ce que la fabrication a établi, du Sprint 0 à la story 2.1, écarts tranchés ; v0.8.1 : retouches V4 et V8 de la contre-validation, sans changer de sens ; amendée six fois le 2026-11-18, puis une septième le 2026-11-19 : réponses T1, O1, O3, T2 ; puis T10 et alignement sur le socle S0.1 à S0.14 ; puis mandat, socle et profils par pays, ADR-016 ; puis complément de recherche réglementaire, ADR-016 amendée ; puis rapport de validation, ADR-017 et ADR-018, ADR-016 amendée une deuxième fois ; puis PRD v0.4, sept exigences nouvelles, ADR-019 et ADR-020 ; puis, le 2026-11-19, alignement sur le backlog v0.6)
rédigé_le: 2026-11-18
signature_humaine:
  validé_par:
  rôle:
  date:
  version_validée:
---

# Architecture Technique — Devis-Factures

*Livrable de l'Architecte · TOGAF Phases C-D. Organisé par les sept couches. Le registre `PROJET.md` fait foi ; là où le PRD (`02-prd.md`) posait une hypothèse tranchée depuis, ce document suit le registre et le dit.*

**Amendement du 2026-11-18.** Gilles Maury a répondu aux quatre questions qui bloquaient : **T1** (Carnet, `../rmm`, est repris comme gabarit : ADR-015), **O1** (sans réseau, devis sans client, rattaché au retour du réseau), **O3** (adresse confirmée avant d'entrer), **T2** (pas de second facteur en première version, écart tracé). Les sections touchées sont réécrites ; chaque ADR touchée porte une ligne « Amendée le 2026-11-18 » qui dit ce qui a changé. **Amendement 2 du 2026-11-18.** T10 est tranchée (le code de Gilles Maury, Carnet et kit, entre sous licence MIT) : la réserve est levée partout. La table du Sprint 0 est alignée sur les identifiants S0.1 à S0.14 du Scrum Master (`03-epics-stories.md` v0.2). Les valeurs laissées sans chiffre sont tranchées (liens, garde-fou d'inscription, bornes de `QuantiteExacte`). Le rangement du prototype est confirmé comme préalable de S0.1.

**Amendement 3 du 2026-11-18 (v0.4).** Mandat de Gilles Maury (registre `PROJET.md`, bloc « Mandat ») : Devis-Factures est un exemple à dérouler jusqu'au bout ; Gilles Maury est seul décideur ; l'interdit fiscal est levé ; le réglementaire se construit en **un socle commun et des profils par pays**. L'**ADR-016** remplace l'ADR-013. Les valeurs viennent du référentiel `06-referentiel-reglementaire.md` (noté « 06 »), **recherche sourcée, non validée par un comptable** : cette validation est une pièce de l'arbitrage « passage à des données réelles », pas une condition de la fabrication. Sont réécrits : la règle tenue partout, le gate FIS1, les modules et invariants du domaine, le modèle de données, le contrat, la durée de session (30 jours, défaut annoncé), la section « Socle et profils par pays » (ex-« Place réservée »), les constats pour le PRD et le backlog, les questions. **Ce document ne pose aucune valeur réglementaire** : elles sont dans l'ADR-016 (points 10 et 11), chacune avec sa section du 06 ; les rares valeurs citées ici (durée et lieu de conservation, pour la pièce C2) le sont avec leur section.

**Amendement 4 du 2026-11-18 (v0.5).** Le complément de recherche `06-complement-recherche.md` (noté « compl. n.m ») a lu le code général des impôts 2026 du Niger, les arrêtés et circulaires de la facture certifiée et la loi sur les données personnelles, instruit le Sénégal et relu le 06. **Là où il contredit le 06, il prime** (06, limite L5). L'**ADR-016 est amendée** (amendement 1) et fait toujours foi pour les valeurs. Sont réécrits ici : la règle de lecture, les modules et invariants (G8, cœur homologable), le modèle de données, les documents imprimables, la section « Socle et profils par pays », un nouveau bloc « Ce que le complément change pour le PRD et le backlog », les Couches 5 à 7 (lieu de conservation et transfert, deux cadences de livraison, violations de données), « Données et flux », la protection des données, le contrat, le glossaire, les tests, les questions R1 à R12. Les rares valeurs citées ici le sont avec leur source.

**Amendement 5 du 2026-11-18 (v0.6).** Le Validateur a rendu `07-validation.md` : verdict CONCERNS, cinq corrections bloquantes dont quatre pour l'Architecte (B2 à B5), et huit non bloquantes (A1 à A8). Aucun rôle Architecte n'existe en fabrication : chaque choix laissé « à faire avec la story » est tranché ici. **B2** : nouvelle **ADR-017** (compte fermé ; ce qu'on garde de l'adresse ; le seul chemin de suppression sur les tables en ajout seul ; échéance ; tâche d'effacement éteinte par défaut ; qui peut demander les documents d'un compte fermé). **B3** : la remise par courriel **joint le fichier**, sans lien (ADR-012 et ADR-010 amendées). **B4** : nouvelle **ADR-018** (copie structurée : archive ZIP, données en JSON décrites par un schéma produit comme la spec, fichiers présentables, manifeste). **B5** : correspondance entre la colonne « État » et la confiance, et règle de date par valeur (ADR-016, point 5, amendement 2). **A1 à A8** : « pays » retiré de l'identité de l'entreprise ; « point M1 à M9 » comme le PRD v0.3 ; table du Sprint 0 alignée sur S0.15 à S0.20 ; état « annulé » du devis et cas d'usage `AnnulerDevis` (FR-038) et `FermerCompte` (FR-009) ; valeurs du Niger remplacées par des renvois à l'ADR-016 ; délai d'avertissement d'une violation rangé dans la **part d'exploitation** du profil (E1), hors du cœur ; ADR-012 remise d'aplomb ; fuseau posé (P14). Le plan de vulnérabilités passe en v0.2. Les **défauts réversibles** qui relèvent du droit ou du métier sont nommés comme tels, avec les questions **R17 à R19**. Ce que cela demande au PM et au Scrum Master : section « Ce que la validation change pour le PRD et le backlog ».

**Amendement 6 du 2026-11-18 (v0.7).** Le PRD passe en **v0.4** (commit `fe00968`) : sept exigences nouvelles écrivent des défauts du registre restés sans exigence. Elles sont portées ici, couche par couche ; chaque choix qu'elles laissaient à l'Architecte est tranché, puisqu'aucun rôle Architecte n'existe en fabrication. **FR-025** (chercher un client par son nom) : clé de recherche pliée par l'adaptateur de persistance, recherche bornée côté service. **FR-026** (créer un client depuis le devis) : aucun mécanisme neuf, deux échanges existants enchaînés par l'îlot. **FR-027** (retirer un client) : le service choisit **supprimer** ou **archiver** dans une transaction ; `document_emis` reçoit l'identifiant du client **sans clé étrangère** (ADR-017 amendée). **FR-080** (refaire un devis) : cas d'usage rejouable, lignes lues de l'instantané à travers l'interface du cœur. **FR-081** (prestations habituelles) : nouveau module et nouvelle table `prestation`, hors du cœur. **FR-045** (lien d'une facture) : nouvelle **ADR-019**, même mécanisme que le lien d'acceptation sans le code, une table commune `lien_document`, durée par défaut (question R20). **FR-063** (export pour le comptable) : nouvelle **ADR-020**, un CSV dans l'archive de l'ADR-018, montants en entiers d'unités mineures (question R21). ADR-005, 011, 012, 017 et 018 reçoivent une ligne d'amendement. Questions nouvelles **R20 à R22**. Ce que cela demande au PM et au Scrum Master : section « Ce que le PRD v0.4 change pour le backlog ».

**Amendement 7 du 2026-11-19 (v0.8).** Passe d'alignement sur le backlog **v0.6** (`03-epics-stories.md`, commits `036ec1b` et `76aaa4a`). Aucune exigence ne change de sens ; **décisions prises dans cette passe**, toutes **[Choix]** réversibles : noms des tables du brouillon de facture ; fenêtre fixe du compteur de l'ADR-019 et sa remise à zéro quand on redemande le lien ; fichier d'exploitation obligatoire (repris du Scrum Master) ; décompte des jours de la période de l'ADR-020 et refus au-delà, sans troncature. **E1** (délai d'avertissement d'une violation, part d'exploitation du profil) est fabriquée par la story **S0.21** (Sprint 13, juste avant 8.1), et non par S0.15 : la table du Sprint 0 et chaque mention sont alignées, ADR-016 amendée (amendement 3 ; le fichier d'exploitation est obligatoire, choix du Scrum Master repris). Les **tailles** de la table des sept stories nouvelles sont retirées : l'estimation du Scrum Master fait foi (3.5 L 8, 4.13 L 8, 5.7 L 9, 7.5 L 9). Les **noms** entre accents graves du backlog v0.6 entier (344) ont été cherchés un à un dans ce document et les ADR ; seuls manquaient `ChercherClients` et, sans nom, les tables du brouillon de facture (les autres absents sont des chemins de Carnet et des marques) ; écarts corrigés ici : cas d'usage **`ChercherClients`** (3.5 ; texte vide : `ListerClients`, la liste entière, sans borne) ; tables du **brouillon de facture** nommées (`brouillon_facture`, `ligne_brouillon_facture`, 6.2 ; c'est l'en-tête qui cite le client), ADR-017 amendée ; **ADR-019** : « au plus 20 fichiers par lien et par 24 heures », fenêtre fixe ; **ADR-020** : « une période de plus de 366 jours est refusée », décompte écrit, date de l'état de paiement au `LISEZMOI.txt`. Les écarts qui restent du côté du backlog sont listés à la section « Ce que le PRD v0.4 change pour le backlog », bloc v0.8.

**Amendement 8 du 2026-11-19 (v0.8.1).** Retouches non bloquantes de la contre-validation (`07-validation.md` v2.0, PASS 100/100) qui reviennent à l'Architecte. **V4** : les longueurs maximales des textes sont écrites une fois, Couche 1, section « Longueurs maximales des textes » (**[Choix]** technique réversible, cohérent avec Carnet là où Carnet en a) ; la Couche 3 et `ChercherClients` y renvoient ; le Scrum Master cite la borne du texte cherché dans 3.5. **V8** : les blocs « Reste dû au PM » (fait par le PRD v0.5) et « Écarts restants du côté du backlog v0.6 » (faits par le backlog v0.6.1) sont marqués faits ; l'ADR-017, point 3, ne dit plus « dix ans » en clair mais renvoie à la durée P11 du profil (ADR-016). Aucune exigence, aucune taille, aucun mécanisme ne change.

**Amendement 9 du 2026-11-19 (v0.9).** Report de ce que le code a établi sur `foyer/fabrication` (tête `e065edd` : Sprint 0, stories 1.1, 1.2, 2.1, retrait du domaine d'exemple, réglages de l'identité), d'après les écarts que les rôles de fabrication n'avaient pas le droit d'écrire ici (`docs/pilotage/ecarts-fabrication.md` E1 à E71, `ecarts-b0b-voie1.md` V1-E1 à E47, `ecarts-b0b-voie2.md` V2-E1 à E31, `ecarts-s12-voie2.md` S1V2-E1 à E21). Sont réécrits : les noms réels des crates et modules (Couche 1), le modèle de données et l'isolation en base (Couche 3), la navigation et le conflit à l'écran (Couche 4), la configuration et le harnais (Couches 5 et 6), « Données et flux », la session et la limite par adresse réseau (« API · Sécurité »). Chaque écart **qui touche la conception** est classé dans la nouvelle section **« Ce que la fabrication a établi (v0.9) »** : aligné, reporté ici, ADR amendée (ADR-004, 005, 009, 015, 016, une ligne datée chacune), ou **le code doit revenir à la décision** (quatre points, listés) ; les écarts propres au harnais, aux tests, aux goldens et au « rouge d'abord » restent au pilotage. Le plan de vulnérabilités passe en v0.4.

Tout ce qui est dit de Carnet a été relevé dans ses sources au commit `0599224c`, en lecture seule, sauf mention « lu dans son ADR ».

## Comment lire ce document

- **Trois sortes d'énoncés**, toujours marqués :
  - **[Décidé]** : décision d'un PO inscrite au tableau « Tranchés » du registre. On ne la rouvre pas.
  - **[Choix]** : choix technique réversible, tranché ici par l'Architecte et justifié en une ligne. Il se change sans perte.
  - **[Question]** : point irréversible ou métier, qui remonte à un humain. Rien n'est décidé ici. La liste complète est à la section « Questions pour un humain ».
- **Les décisions structurantes** ont chacune leur fiche dans `docs/adr/` (ADR-001 à ADR-020). Ce document les résume, il ne les recopie pas.
- **Règle tenue partout** (mandat, ADR-016) : **aucune valeur propre à un pays hors de son profil.** Une règle vaut partout (socle) ou vaut pour un pays (profil). Toute valeur d'un profil vient du 06 ou du complément, avec sa section ; une valeur qu'aucun des deux ne donne entre comme « non renseignée, à valider », ne se calcule pas et ne s'affiche sur aucun document émis. Le profil du Niger est lu sur le code de 2026 (compl. 1) ; les circulaires et arrêtés de 2020 à 2025 y portent « texte antérieur, maintien non confirmé ». **Ce qu'un profil interdit ne s'émet pas** (garantie G8 : au Niger, aucune TVA sur le document d'une entreprise au forfait). La section « Socle et profils par pays » résume ; l'ADR-016 fait foi.
- **Homonymes** : « point M1 à M9 » (les neuf points du PRD v0.3 ; les versions 0.5 et antérieures de ce document écrivaient « point C1 à C9 » : même objet), « pièce C1 à C3 » (les trois constats du 06 § 17.1, pièces de l'arbitrage « données réelles »), « contrôle C1 du kit » (dans son `verify`). Ce document écrit toujours le nom complet. **« File des courriels »** : la table des messages que le service envoie (ADR-010) ; **« attente sur l'appareil »** : les créations faites sans réseau, gardées sur le téléphone jusqu'au retour du réseau (ADR-009). Les versions antérieures appelaient les deux « boîte d'envoi ».

## Archétype engagé et conséquences

**Archétype : stateful full-stack** (ADR-003). Le produit garde des données (comptes, clients, documents) et a des écrans : c'est le défaut de `foyer/pilote/defaults.md`, et c'est l'archétype du kit imposé.

| Conséquence | Ce que cela impose |
|---|---|
| Les sept couches sont en scope | Aucune section du gabarit n'est sautée |
| Persistance, migrations réversibles, concurrence | Point irréversible propre : **toute migration de schéma en production** (arrêt du pilote, `arbitrage.md`) |
| Contrat API matérialisé, pas décrit | Les quatre éléments de `foyer/skills/contrat-api.md`, posés au Sprint 0 (ADR-007) ; point irréversible : rupture de contrat |
| Frontend îlots-first | Pages statiques + îlots Svelte, client généré, aucune adresse d'API écrite à la main (ADR-008) |
| Triple harnais sur les parcours de référence | `e2e` (bloquant) + `visuel` (goldens) + `doc-vivante` (preuve de valeur), sur FC-1 à FC-5 du PRD §9 |
| Gates conditionnels de l'archétype | SAST injection SQL, fichier de retour de migration au plancher, CSP et XSS sur les îlots, en-têtes de sécurité, DAST sur les flux critiques |

**Gates du projet** (noms stables de `foyer/pilote/gates/README.md` ; les commandes exactes iront dans l'`AGENTS.md` du projet en phase B) :

| Gate | Bloquant | Ce que le kit apporte | Ce qui est à ajouter |
|---|---|---|---|
| `plancher` / `verify` | oui | Quatre contrôles du `verify` du kit, nommés chez lui G1 (recherche de mot de passe en dur), G2 (migration réversible, SQL portable), H1 (pureté du domaine et de l'application) et C1 (contrat présent) ; sans rapport avec les points M1 à M9 du PRD ni avec les pièces C1 à C3 du 06 | **SBOM CycloneDX** et **détection de secrets** par un outil (le kit ne fait qu'un `grep`) ; **FIS1, redéfini par l'ADR-016** (nommé F1 avant le premier amendement) : **aucune valeur propre à un pays hors d'un profil** ; ici ses contrôles lexical et structurel, son contrôle par le comportement vit dans `unit` et `integration` (section « Socle et profils par pays ») ; **PRO1** (nommé P1 avant l'amendement) : toute table métier porte le propriétaire et sa politique de sécurité par ligne (test de schéma repris de Carnet) |
| `contrat` | oui | Client `api.ts` à jour par rapport à la spec | Spec **générée depuis le code** et comparée (spec-sync) ; chaque opération documentée répond (endpoints-exist) |
| `unit` + `bdd` | oui | `cargo test` sur domaine et application, faux adaptateurs en mémoire | Les quatre classes par exigence ; scénarios nommés d'après les critères du PRD ; **la même suite de calcul et d'émission jouée sur le profil du Niger et sur la fixture France** (FIS1, contrôle par le comportement) |
| `integration` | oui | PostgreSQL réel, login sans privilège, CQRS et ORM | Cloisonnement prouvé en appelant le port directement et par la politique en base ; conflit de version ; verrouillage sous requêtes simultanées ; table des documents émis en ajout seul (modification toujours refusée par la base ; suppression refusée sauf le seul chemin de l'ADR-017, éprouvé dans les deux modes) ; numérotation sans trou ni doublon sous émissions simultanées. Rejoué dans les deux modes d'isolation tant que la cible n'est pas connue (ADR-015) |
| `e2e` | oui | Smoke HTTP par `curl`, sans navigateur | Parcours FC-1 à FC-5 **dans un navigateur** (le kit a déjà Playwright dans l'image du harnais visuel), dont la coupure de réseau (FC-3) et deux comptes (FC-4) |
| `visuel` | oui dès qu'il y a un rendu | Goldens Chromium d'un îlot | Goldens à la largeur de téléphone de référence (Couche 4) |
| `doc-vivante` | non (preuve) | Parcours filmé + vitrine | Vitrine de FC-1 à FC-3 pour la validation du PO |
| `deploiement` | oui | Répétition locale du déploiement | Variables renommées. Carnet n'a pas ce gate ni de script de retour arrière : ils viennent du kit. v0.5 : **dès qu'un profil livré est raccordé**, refuse un cœur homologable dont l'empreinte n'est pas attestée (HOM1, Couche 6) |
| `verify`, contrôle **HOM1** (v0.5, proposé ; v0.9 : fabriqué par S0.17) | le rapport : non tant qu'aucun profil livré n'est raccordé ; **la règle des dépendances du cœur** (version exacte, aucun chemin hors du cœur) : **oui** dès S0.17 (V2-E23) | Rien | Empreinte du cœur homologable ; rapport de ses changements depuis la dernière étiquette ; règle « le cœur ne dépend de rien » (ADR-016, point 6 bis) |
| jalon (rapports) | non | Rien | SCA (dépendances Rust et npm), SAST, licences, accessibilité, poids des pages : rapports triés en gate review, seuil Essential |

**Ce que Carnet apporte aux gates** (amendement) : ses scripts `harness/{plancher,verify,contrat,unit,bdd,integration,integration-sans-role,e2e,doc-vivante,ci}.sh`, un `e2e` qui lance le vrai serveur et un Chromium (parcours, visuel, accessibilité), les crochets git, une CI avec SBOM et dossier de preuves. **Ce qu'il n'apporte pas** : ses gates tournent directement sur le poste, pas en conteneur (le registre impose le conteneur) ; il n'a pas de gate `deploiement`. Détail au tableau K1 à K13.

## Vue d'ensemble

```
                 Téléphone du professionnel                    Téléphone du client
        ┌──────────────────────────────────────┐          ┌─────────────────────────┐
        │ Pages statiques (Astro) + îlots Svelte│          │ Page du lien (statique) │
        │ Service worker (coquille hors réseau) │          │ + îlot « répondre »     │
        │ Attente sur l'appareil (créations)    │          └───────────┬─────────────┘
        │ Client généré depuis le contrat       │                      │
        └──────────────────┬───────────────────┘                      │
                           │ HTTPS, même origine                       │ HTTPS
        ┌──────────────────▼───────────────────────────────────────────▼─────────────┐
        │ HTTP (Actix) : session, anti-falsification, bornes, erreurs → codes, CSP    │
        │   routes /api/… (compte exigé)     routes /api/public/… (deux liens, sans compte)│
        ├─────────────────────────────────────────────────────────────────────────────┤
        │ Contrat : spec OpenAPI générée depuis les routes annotées                   │
        ├─────────────────────────────────────────────────────────────────────────────┤
        │ Adaptateurs : persistance SQL (sqlx) · hachage · aléa · horloge ·            │
        │   boîte d'envoi (SMTP) · catalogue des profils (fichiers embarqués) ·        │
        │   rendu de document et émission certifiée (plus tard)                        │
        ├─────────────────────────────────────────────────────────────────────────────┤
        │ Application : cas d'usage + ports. Chaque cas d'usage reçoit l'identité.     │
        ├─────────────────────────────────────────────────────────────────────────────┤
        │ Domaine (Rust pur, std) : commun (montants) · profil · identité ·            │
        │   entreprise · clients · devis · émission · numérotation · facturation ·     │
        │   remise.  Garanties du socle ICI ; valeurs d'un pays : dans son profil      │
        │   ┄ cœur de facturation homologable (calcul, profil, émission, facturation,  │
        │     rendu de facture, émission certifiée) : versionné à part (ADR-016 6 bis) │
        └─────────────────────────────────────────────────────────────────────────────┘
                           │                                     │
                    PostgreSQL (géré)                  Service d'envoi de courriels (tiers)
```

Les dépendances vont vers l'intérieur : le domaine ne connaît rien, l'application ne connaît que le domaine, les adaptateurs implémentent les ports. Les profils (`profils/<code du pays>.toml`) sont des données versionnées, embarquées dans le programme et lues par un adaptateur ; le domaine n'en connaît que la structure. v0.9 : la structure **et** le lecteur sont dans le cœur (`coeur::profil`, V2-E8) ; `coeur-adaptateurs` embarque les fichiers, `adaptateurs::profils` les charge au démarrage. Ordre de fabrication de toute story (invariant de `foyer/pilote/parcours.md`) : **Domaine → Application → Adaptateurs → Contrat → Front D1 → D2**.

## Ce que le kit apporte, ce qui manque

Relevé du kit fait le 2026-11-18 en lisant `foyer/kit-actix` (sources, harnais, `AGENTS.md`) et `foyer/KITS.md`. Relevé de Carnet fait le même jour dans ses sources (`../rmm`, commit `0599224c`).

**Trois sources pour le socle** (ADR-015) : le **kit** (point de départ instancié en B0), **Carnet** (gabarit pour ce que le kit n'a pas, porté pièce par pièce), et ce qui reste **à construire**.

**Ce que le kit apporte réellement**

- La loi des couches en Rust : domaine et application purs, adaptateur HTTP Actix, désérialisation stricte, erreurs du domaine traduites en codes HTTP.
- Persistance PostgreSQL par `sqlx`, migrations embarquées, tracées, réversibles ; outil `migrate up|down|status`.
- Configuration par l'environnement, refus de démarrer nommé ; **en-têtes de sécurité posés par le serveur** (HSTS, `nosniff`, `X-Frame-Options`, `Referrer-Policy`).
- **Harnais par Docker** sur images publiques, dont le gate `deploiement` (répétition locale) ; scripts de déploiement **et de retour arrière** pour un hébergement infogéré.
- Licence MIT.

Les quatre points en gras ne sont **pas** dans Carnet : sur eux, c'est le kit qui sert.

**Les manques du kit, refaits face à Carnet**

Lecture des colonnes : « Carnet » dit si Carnet couvre le manque (**couvert**, **en partie**, **non**) et où ; « Reste à construire » dit ce qui n'est ni dans le kit ni dans Carnet.

| # | Manque de `kit-actix` | Carnet | Où dans Carnet | Reste à construire |
|---|---|---|---|---|
| K1 | Aucune authentification, aucun compte, aucun propriétaire | **En partie** | Session par cookie, anti-falsification, mot de passe, liens à usage unique, mot de passe oublié, verrouillage : `http-a/src/auth.rs`, `http-a/src/identite.rs`, `application/src/identite.rs`, `adaptateurs/src/{compte,jetons,crypto}.rs`, migration `0006_identite`. Isolation par ligne : `adaptateurs/src/tenant.rs`, migration `0003_rls`, `adaptateurs/tests/isolation.rs` | **Inscription libre et confirmation de l'adresse** (Carnet n'a que des comptes invités) ; transposition de l'isolation de l'établissement au **propriétaire** ; test d'accès croisé par route, à réécrire ; retrait des rôles, des invitations et du second facteur, puis nouvelle preuve par les tests |
| K2 | Pas d'Astro, une page écrite à la main | **Couvert** | `frontend/` : Astro en sortie statique, îlots Svelte 5, `src/layouts/Gabarit.astro`, pages de connexion, d'activation et de mot de passe | Les pages du PRD ; la navigation de téléphone à 360 px |
| K3 | Contrat écrit à la main, générateur maison limité | **Couvert** | Routes annotées et catalogue : `http-a/src/{catalogue,openapi}.rs`, `http-a/src/bin/openapi.rs` ; client : `frontend/src/client.ts` ; gate : `harness/contrat.sh` ; tests « un scénario par code déclaré » : `http-a/tests/contrat.rs` | Le scénario généré d'accès croisé, pour un cloisonnement par propriétaire |
| K4 | Erreurs 400, 404, 500, 503 seulement | **En partie** | `http-a/src/erreurs.rs` : enveloppe unique, 401, 403, 409, 410, 413, 429. Version optimiste sur **deux** agrégats seulement (`domaine/src/etablissement.rs`, `domaine/src/page.rs`) | La version sur chaque donnée modifiable ; la **version en ligne renvoyée avec le 409** (N2) ; les créations rejouables |
| K5 | Pas de CSP, pas de limite d'essais, pas de contrôle d'origine, pas de compression | **En partie** | CSP par empreintes : `frontend/astro.config.mjs`. Anti-falsification par double soumission (tient lieu du contrôle d'origine) : `http-a/src/auth.rs`. Verrouillage par compte en base : `adaptateurs/src/compte.rs`. Limite de débit des routes ouvertes, en mémoire : `http-a/src/debit.rs` | Monter la **compression** (compilée dans Carnet, pas branchée) ; limites pour l'inscription ouverte (par adresse, en base). **Carnet est en retrait du kit** sur les en-têtes posés par le serveur : on garde ceux du kit |
| K6 | Connexion à la base sans chiffrement | **Non** | Carnet compile aussi `sqlx` sans TLS (`Cargo.toml`) | Tout : TLS vers la base. **v0.9 : fait** (S0.3, `DF_DB_TLS=exige` par défaut) |
| K7 | Plancher incomplet, pas de CI | **En partie** | `harness/plancher.sh` (format, lint, audit des dépendances Rust, détecteur de secrets **s'il est installé**) ; `.github/workflows/ci.yml` (SBOM CycloneDX Rust et npm, analyse statique, dossier de preuves) ; `SECURITY.md` | Détecteur de secrets **obligatoire** ; analyse des dépendances npm et des licences ; gates FIS1 et PRO1 ; le tout en conteneur |
| K8 | `e2e` par `curl`, sans navigateur | **En partie** | `harness/e2e.sh` et `harness/e2e/{parcours,visuel,accessibilite}.cjs` : serveur réel et Chromium ; `harness/doc-vivante.sh` | Coupure et retour du réseau ; deux comptes ; deux onglets ; goldens à 360 px ; mise en conteneur |
| K9 | Rien pour le courriel, le dépôt de fichier, les documents, le hors réseau, les tâches | **En partie** | Courriel : `adaptateurs/src/courriel.rs`. Image et logo : `adaptateurs/src/{image,logo}.rs`. PDF : `adaptateurs/src/pdf.rs`. Tâches périodiques dans le serveur : `http-a/src/bin/serveur.rs` | **Tout le travail sans réseau** (service worker, boîte d'envoi sur l'appareil) : Carnet n'en a aucun. Adresse de réponse des courriels. Le PDF demande d'abord une décision (T13) |
| K10 | L'hébergement prouvé pour le kit arrête un programme inactif | **Contourné, pas couvert** | Carnet a deux tâches dans le serveur et une limite de débit en mémoire ; il règle son hébergeur pour ne pas être arrêté (lu dans son ADR-025) | Garder la règle : **aucun état de sécurité en mémoire** (sessions, verrous, compteurs, liens : en base). Les tâches (reprise des courriels) doivent supporter un arrêt. À revoir avec la cible (T4) |
| K11 | Port `Chiffreur` sans adaptateur utilisable | **En partie, non repris** | Chiffrement de champs par une clé de service et rotation : `adaptateurs/src/{crypto,rotation}.rs` (sert au second facteur de Carnet) | Rien en première version. Disponible comme gabarit si T5 répond « chiffrer des champs » |
| K12 | Deux adaptateurs de persistance | **Couvert** | `adaptateurs/` : `sqlx` seul | Rien |
| K13 | Noms d'exemple partout ; pas de route de santé | **En partie** | Santé : `http-a/src/sante.rs` | Renommage en B0, y compris les noms propres à Carnet dans ce qui est porté |

**Ce que Carnet a et qu'on ne prend pas** : plusieurs établissements, invitations, rôles, superviseur et jeton de service, second facteur, constructeur de pages, thèmes, assistant, composants B et C, tout son métier, et **tous ses modules qui portent des sommes** (liste dans ADR-015, point 3).

## Couche 1 — Domain *(SOLID : SRP, DIP — racine : Ubuntu)*

Rust pur (bibliothèque standard seule), vérifié par le gate H1. Les invariants sont dans les constructeurs : un objet du domaine qui existe est valide.

**[Choix]** Le domaine se nomme **en français, sans accents**, d'après le glossaire du PRD §4 : le mot que dit le PO est le mot du code. **Nommage repris de Carnet** (amendement, ADR-015 point 6) : quatre crates `domaine/`, `application/`, `adaptateurs/`, `http/` (le `http-a` de Carnet, sans sa lettre : il n'y a pas de composants B et C), plus `frontend/`, `harness/`, `openapi/`, `deploiement/` ; l'identité de la requête s'appelle `Contexte` (et non plus `CurrentUser`) ; les tables sont au singulier. Les modules ci-dessous sont des modules du crate `domaine`. **Amendement v0.5 [Choix proposé]** : le **cœur homologable** (ADR-016, point 6 bis) prend ses propres crates à côté des quatre, un pour son domaine et son application, un pour ses adaptateurs (profils embarqués, rendu de la facture, émission certifiée) ; ils ne dépendent de rien du reste. La coupe passe dans `commun` : identifiants, dates, textes bornés, `QuantiteExacte`, `Monnaie`, `Montant`, `Taux` et la chaîne de calcul vont dans le cœur, que `domaine` reprend ; `CompteId`, `Version` et ce qui sert à l'identité restent dans `domaine`.

**Noms réels (v0.9, ce que le code a établi ; ADR-015, point 6, amendée).** Six crates dans l'espace de travail : **`coeur`** et **`coeur-adaptateurs`** (le cœur homologable, E15), `domaine`, `application`, `adaptateurs`, et le dossier `http/` dont le **paquet** s'appelle **`df-http`** (E16 : `http` est déjà le nom d'une bibliothèque que tire Actix ; dans le code, `df_http::…`). Règle de dépendance vérifiée par `verify` (contrôle D1, fermeture comprise) : `domaine` → au plus `coeur`, aucune bibliothèque externe ; `application` → `domaine` (et `coeur`) ; `coeur` → bibliothèque standard seule ; `coeur-adaptateurs` → rien hors du cœur. Ce que la table ci-dessous range dans `commun` et `profil` vit dans **`coeur::commun`** (`Identifiant`, `TexteBorne` et `RegleTexte`, `QuantiteExacte`, `Monnaie`, `Montant`, `Taux`, temps, `sha256_hex`), **`coeur::profil`** (structure, lecture d'un sous-ensemble strict de TOML écrite sans bibliothèque, V2-E8 ; schéma `CLES`) et **`coeur::calcul`** (la chaîne, V2-E16) ; `coeur-adaptateurs` ne fait qu'embarquer les profils livrés ; leur chargement au démarrage est `adaptateurs::profils::catalogue_au_demarrage` (refus de démarrer, E32). Dans `domaine` : `version` (`Version`, V2-E3), `identite`, `inscription`, `courriel`, `entreprise`, **`ecriture`** (port générique `DepotVersionne<T>`, `IdentifiantDeCreation`, S0.12) et **`reglages`** (`ReglagesIdentite`, S1V2-E10) ; plus `personne` et `chiffrement`, du module de mesure du kit (foyer#28 ; voir « Ce que la fabrication a établi »). Le cœur ne tire **aucune bibliothèque externe** : `coeur` n'a aucune dépendance, `coeur-adaptateurs` n'a que `coeur` ; D1 refuse toute dépendance du cœur hors du cœur (E30), et HOM1 bloque une dépendance du cœur sans version exacte ou par un chemin hors du cœur (V2-E23). Les tables et les colonnes sont nommées `id`, `compte_id` (et non « identifiant », « compte », que ce document écrit encore par endroits : lire ces noms).

**Modules (un par domaine de sens du PRD §5)**

| Module | Première tranche | Contenu | Avec le profil (ADR-016) |
|---|---|---|---|
| `commun` | oui | `Identifiant` (UUID validé), `CompteId`, `Version` (entier croissant), `Horodatage` (chaîne ISO 8601), `DateCalendaire`, textes bornés (mécanisme ; maxima : « Longueurs maximales des textes »), `QuantiteExacte` | **`Monnaie`** (code et nombre de décimales, construite depuis un profil seulement), **`Montant`** (entier signé d'unités mineures et sa monnaie), **`Taux`** (décimal exact) ; la chaîne de calcul du socle et son unique arrondi |
| `profil` | **nouveau, au socle** | | Structure `Profil` et ses paramètres P1 à P13, chacun daté, sourcé, avec sa confiance ; « non renseigné » est une valeur du type ; résolution d'une valeur à une date ; révision et empreinte ; port `CatalogueProfils` |
| `identite` | oui | `Compte` (adresse normalisée, empreinte du mot de passe, état « en attente » ou « actif », verrou), `Session`, `LienUsageUnique` (confirmation, nouveau mot de passe), règle de solidité du mot de passe, `Contexte`. **v0.6 (ADR-017, FR-009)** : troisième état **« fermé »**, définitif ; un compte fermé n'a plus d'empreinte de mot de passe, et son adresse devient une adresse de contact | Second facteur : écart accepté, réexamen daté (ADR-014) |
| `entreprise` | oui | `Entreprise` : une par compte ; nom obligatoire ; forme, activité, adresse, ville, téléphone, adresse électronique. **Le pays n'est pas un champ de l'identité** (v0.6, correction A1) : c'est le code du profil, colonne d'à côté | **Pays** (code d'un profil du catalogue, choisi en 2.2) et **régime** (un des régimes du profil) ; identifiants de l'émetteur, dont les types viennent du profil (P5) |
| `clients` | oui | `FicheClient` : nom obligatoire, type (particulier, entreprise), coordonnées, notes ; v0.7 : **courante ou archivée** (FR-027), une fiche archivée n'est plus proposée pour un nouveau document | Identifiants du client, typés par le profil (P6) |
| `prestations` (v0.7) | non | `Prestation` (FR-081) : désignation obligatoire, unité ; ligne type propre au compte, **ni document, ni référence, ni instantané** ; ajoutée à un brouillon, elle y est **copiée** | Prix unitaire facultatif (`Montant`, monnaie du profil posée par le service), traitement de taxe et nature facultatifs (clés du profil, P4) |
| `devis` | oui, à l'état brouillon | `BrouillonDeDevis` : client **facultatif** (décision O1), lignes ordonnées (désignation, quantité, unité), validité facultative, notes, conditions | Prix unitaire, remise et traitement de taxe par ligne ; totaux calculés ; règle « brouillon complet » ; **états du devis** (v0.6, nommés) : `brouillon` → `envoye` (émission, 4.7) → `accepte` ou `refuse` (4.8, 5.6) ou **`annule`** (4.9, FR-038) ; `accepte` → `converti` (6.1) ; **« expiré » n'est pas gardé** : il se déduit d'un devis `envoye` dont la validité est passée (défaut N8) |
| `emission` | non | | `DocumentEmis` (devis, facture, **facture d'acompte**, avoir : types offerts lus du profil, P7), `Instantane` (avec version et empreinte du cœur), **contrôle des interdictions avant de sceller** (G8), états d'émission dont « en attente de certification » et « refusé par le dispositif », port `EmissionCertifiee` (ADR-016, points 5 à 7) |
| `numerotation` | non | | Port `Numeroteur`, employé quand le profil dit que le service attribue le numéro (P8) ; au Niger raccordé, le service numérote **et** le dispositif certifie (ADR-016, point 7) |
| `facturation` | non | | Facture, facture d'acompte, avoir rattaché à sa facture (**motif, plafond du cumul par total et par traitement, registre des avoirs** : P13), paiements, **net à payer attendu** (retenues du client), **droits sur l'encaissement** nés d'un paiement (timbre), état de paiement déduit |
| `remise` | non | | Lien d'acceptation et code ; v0.7 : **lien de consultation** d'une facture, d'une facture d'acompte ou d'un avoir (FR-045, ADR-019), un seul type `LienDocument` à deux usages ; trace des remises, document présentable |

Réponse aux deux questions laissées par le brief §9 et le PRD §5 :

- **La numérotation est isolée** dans son propre module, le jour où elle existe : elle sert aux devis et aux factures, et son invariant (suite, concurrence, échelle) lui est propre.
- **Les encaissements restent dans `facturation`** : un paiement n'a pas de vie hors de sa facture, et l'état de paiement se déduit de la facture et de ses paiements ensemble.
- **`remise` est un module à part**, qui ne connaît un document émis que par son instantané. Quand le client répond par le lien, c'est le cas d'usage du module `devis` qui change l'état : `remise` vérifie le lien et le code, `devis` reste seul maître de ses transitions.
- **Le suivi d'activité n'est pas un domaine** : ce sont des lectures (côté « requêtes » de la persistance), sans règle propre. v0.7 : l'**export pour le comptable** (FR-063) en est une, avec la règle de forme de ses cellules (ADR-020).
- **`prestations` est un module à part** (v0.7), hors du cœur : une prestation n'est pas un brouillon (elle n'a pas de client, pas de quantité, pas d'état) ; `devis` la lit pour en copier une ligne et ne la cite jamais.
- **`profil` et `emission` sont deux modules à part** (v0.4). `profil` ne connaît aucun pays : il décrit ce qu'un pays peut régler. `emission` porte ce qui est commun à tout document émis (figer, numéroter ou faire numéroter, garder), pour que `devis` et `facturation` n'en aient pas chacun leur version.
- **Le cœur de facturation homologable** (v0.5, ADR-016 point 6 bis). Au Niger, **toute nouvelle version du logiciel impose une nouvelle homologation** (texte et source : ADR-016, point 6 bis) ; ce que l'administration appelle « le système » pour un service en ligne n'est pas établi. **[Choix proposé]** Les montants et la chaîne de calcul (`commun`), `profil`, `emission`, `numerotation`, `facturation`, le rendu de la facture et les adaptateurs d'`EmissionCertifiee` forment un **cœur** : crates à part dans l'espace de travail, n'appelant rien du reste, appelés par une interface étroite ; version, journal des changements et empreinte propres ; dépendances minimales et figées (le calcul exact est écrit dans le cœur). Hors du cœur : `identite`, `entreprise`, `clients`, `devis` (brouillons), `remise`, le suivi, le courriel, les écrans. Le découpage ne coûte qu'une frontière de module aujourd'hui ; il ne garantit pas que l'administration acceptera de limiter l'homologation au cœur (question R2).

**Invariants portés dès la première tranche**

| Invariant | Où il est garanti |
|---|---|
| I11 — tout appartient à un compte et un seul | Chaque agrégat porte `CompteId` ; chaque opération d'un port de persistance prend le propriétaire en premier argument ; la base le revérifie par une politique de sécurité par ligne (ADR-005, ADR-015) |
| Un brouillon n'a ni numéro, ni instantané, ni total gardé | Le type `BrouillonDeDevis` n'a pas ces champs. Ses totaux sont calculés par le service à la lecture, avec les valeurs du profil au jour de la lecture, à titre indicatif ; ils se recalculent à l'émission (ADR-016, point 5) |
| Un brouillon ne se rattache qu'à un client du même compte | Cas d'usage (lecture du client par le port, avec le propriétaire) **et** clé étrangère composée en base (Couche 3) |
| v0.7 (FR-027) : un client cité par un document, brouillon compris, ne se supprime pas, il s'archive ; un client archivé ne se rattache à aucun nouveau brouillon ; un brouillon déjà rattaché le garde et s'envoie (défaut, proposition du PM) | Cas d'usage `RetirerClient` (le service choisit, dans une transaction) ; refus de rattacher dans `CreerBrouillon` et `ModifierBrouillon` ; **en base**, la clé étrangère composée de `devis` vers `client` en `RESTRICT` refuse la suppression d'un client cité par un brouillon ou un devis, et `document_emis.client` (sans clé) est lu par le cas d'usage |
| v0.7 (FR-080, FR-081) : une ligne reprise d'un devis ou d'une prestation est une **copie** ; aucun montant calculé n'est repris, aucun traitement de taxe hors de la liste du régime du jour n'est gardé (il redevient « non renseigné », avec un avertissement), aucun prix d'une autre monnaie n'est gardé | Fonctions du domaine `devis` qui construisent la ligne copiée ; contrôle de la monnaie contre celle du profil du jour (ADR-016, point 4 : aucune monnaie supposée) |
| Un brouillon peut ne pas avoir de client (O1) | Le client est facultatif dans le type. « Sans client » est un état visible (« à rattacher »), pas une valeur vide cachée. Permis aussi en ligne (défaut du registre, O10). L'envoi d'un tel brouillon est refusé par la règle « brouillon complet » |
| Rien n'est écrasé à l'insu du professionnel (N2) | Toute écriture part d'une `Version` connue ; sinon erreur `Conflit` (ADR-009) |
| Une quantité n'est jamais arrondie | `QuantiteExacte` : décimal exact (entier + nombre de décimales), refus au-delà des bornes techniques (**[Choix]** au plus 9 chiffres avant la virgule et 6 après). **Strictement positive** : zéro et négatif refusés (défaut du registre « Ligne de devis » ; la v0.3 acceptait zéro). Une seule opération : multiplier un prix unitaire, sur un intermédiaire exact, dans la chaîne de calcul du socle (ADR-016, point 4). Jamais de nombre flottant |
| Aucun montant n'est un nombre flottant ni un décimal ; aucune monnaie n'est supposée | `Montant` : entier d'unités mineures ; le nombre de décimales est lu de la `Monnaie`, qui ne se construit que depuis un profil. Additionner deux monnaies différentes est un refus (ADR-016, point 4) |
| Un compte fermé ne se rouvre pas et ne permet plus rien ; ses documents émis restent, inchangés, jusqu'au lendemain de leur échéance de conservation, puis la tâche d'effacement seule les efface (v0.6, ADR-017, FR-009) | Le type (`EtatDuCompte`), le cas d'usage `FermerCompte` ; en base, les déclencheurs des tables en ajout seul (Couche 3) |
| Un devis `envoye` s'annule une fois, et c'est définitif : contenu et référence inchangés ; un brouillon ne s'annule pas (il se supprime) ; un devis converti ne s'annule pas (v0.6, FR-038) | Transition du type ; écriture conditionnelle `… WHERE etat = 'envoye'`, la même que pour la réponse du client : si les deux arrivent ensemble, une seule gagne |
| Garanties G1 à G8 du socle : un document émis ne change plus (et ne s'efface qu'à l'échéance d'un compte fermé, par un seul chemin : ADR-017) ; correction par avoir ; référence unique, chronologique et continue ; instantané ; conservation ; calcul en entiers par le service seul ; une valeur non renseignée ne s'affiche ni ne se calcule (sauf défaut du socle nommé) ; **ce qu'un profil interdit ne s'émet pas** | ADR-016, point 2. Les garanties G1 à G5 et G8 se fabriquent avec les stories d'émission ; G6 et G7 dès le socle |
| Un régime qui ne facture pas la taxe n'a ni taux, ni ligne, ni montant de taxe (socle) ; ce qu'il peut écrire de la taxe dépend du profil : la fixture France imprime sa mention de franchise, le profil du Niger **interdit** au forfait toute mention de la taxe (G8 ; valeurs et sources : ADR-016, point 10, P3, et point 11) | Le type (aucun champ de taxe), puis le contrôle des interdictions du profil sur l'instantané avant de le sceller (refus nommé), puis un cas `@security` de la suite commune. Limite nommée : le texte libre saisi par le professionnel n'est pas contrôlé |
| Le cumul des avoirs d'une facture ne dépasse pas ce que le profil permet (P13 ; pour le Niger : ADR-016, point 10) | Cas d'usage de l'avoir, dans la transaction qui le scelle, sur les instantanés de la facture et de ses avoirs |
| Un texte saisi ne dépasse pas sa longueur maximale (v0.8.1) | Constructeur du texte borné ; valeurs : section « Longueurs maximales des textes » ci-dessous |

### Longueurs maximales des textes

**[Choix]** technique, **réversible**, posé en v0.8.1 (retouche V4 de `07-validation.md` v2.0). Ce n'est ni une règle métier ni une valeur de pays : aucune ne vient d'un profil, aucune ne change le résultat d'un critère hors de la borne elle-même. Ce tableau est **le seul endroit** où ces nombres sont écrits ; les stories (S0.11, 2.1, 3.1, 3.5, 4.13 et les autres saisies) le citent au lieu de les recopier.

**Règles communes**

- **Unité** : le caractère Unicode (point de code, `chars().count()`), compté **après** retrait des espaces de tête et de fin, comme Carnet. Seule exception : l'adresse électronique, comptée en octets (254), comme Carnet.
- **Au-delà** : refus `Validation` (400), code stable `texte_trop_long`, avec le champ et la longueur permise ; **jamais de troncature**. Un champ obligatoire vide : refus `Validation` (code `texte_obligatoire`). **v0.9 (S1V2-E13)** : l'enveloppe n'a **qu'un code par réponse** ; une saisie refusée répond `corps_invalide` (400) et `details` porte **une phrase par règle non tenue**, toutes listées (« Le téléphone : 30 caractères au plus. ») ; `texte_obligatoire` et `texte_trop_long` deviennent les noms des règles (variantes `TexteObligatoire`, `TexteTropLong`, `TexteSurPlusieursLignes` d'`ErreurCommun`, dans le cœur), pas des codes de l'enveloppe. Si une seconde langue vient (Q8), chaque détail gagnera une clé stable, ajout additif au contrat.
- **« Une ligne »** : le texte ne contient ni `\n` ni `\r` (refus `Validation`). Les autres champs acceptent les retours à la ligne.
- **Où c'est vérifié** : le domaine, et lui seul, par le constructeur du texte borné (`commun`). La taille du corps de la requête reste bornée avant tout travail par l'adaptateur HTTP (Couche 3). Le contrat porte le même nombre en `maxLength`, que l'écran reprend du client généré ; l'écran n'est jamais juge.
- **En base** : colonnes `TEXT`, sans longueur. Carnet mêle `TEXT` et `VARCHAR(n)` ; ici, la borne n'est écrite qu'une fois, dans le domaine. Exception constatée (v0.9) : `compte.adresse` est `VARCHAR(254)` (migration 0002, modèle de Carnet), gardée ; la borne en octets reste celle du domaine (E54).
- **L'écran** ne pose pas de `maxlength` (2.1, S1V2-E13) : il n'est jamais juge ; le contrat porte le même nombre en `maxLength`, éprouvé contre la constante du domaine.
- **Hors du cœur homologable** : le mécanisme du texte borné est dans le cœur (`commun`) ; les **maxima** sont des constantes des modules qui construisent les champs (`entreprise`, `clients`, `devis`, `prestations`), hors du cœur. Changer un maximum ne change donc pas la version du cœur (ADR-016, point 6 bis). Seule exception : le **motif d'un avoir** (`facturation`, P13) est dans le cœur ; le changer est une version du cœur.

| Texte | Modules | Au plus | Une ligne | Origine |
|---|---|---|---|---|
| Nom de l'entreprise ; nom d'un client | `entreprise`, `clients` | 100 | oui | Carnet (libellé, 100) |
| Forme juridique ; activité | `entreprise` | 100 | oui | Carnet (libellé, 100) |
| Adresse (entreprise, client) | `entreprise`, `clients` | 200 | non (deux ou trois lignes) | Choix : Carnet sépare la ligne d'adresse (100) et le code postal (10) ; ici un seul champ |
| Ville | `entreprise`, `clients` | 100 | oui | Carnet (100) |
| Téléphone | `entreprise`, `clients` | 30 | oui | Carnet (30) |
| Adresse électronique (compte, entreprise, client) | `identite`, `entreprise`, `clients` | 254 octets | oui | Carnet (254) ; limite usuelle d'une adresse |
| Mot de passe | `identite` | 12 à 128 | — | ADR-005, inchangé (Carnet) |
| Désignation d'une ligne (devis, brouillon de facture) ; désignation d'une prestation | `devis`, `prestations` | 300 | oui | Choix : au-dessus du libellé de Carnet (200) ; un détail plus long va dans les notes |
| Unité d'une ligne ou d'une prestation | `devis`, `prestations` | 20 | oui | Choix (Carnet : codes et numéros de 16 à 20) |
| Notes d'un client ; notes et conditions d'un brouillon | `clients`, `devis` | 2 000 | non | Carnet (transmission, message : 2 000) |
| Motif d'un avoir | `facturation` (cœur) | 200 | non | Carnet (motif, 200) |
| Valeur d'un identifiant légal (émetteur, client) | `entreprise`, `clients` | 50 | oui | Choix : plafond technique seul ; le **format** reste au profil (P5, P6), qui peut le resserrer, jamais l'élargir |
| Texte cherché d'un client (`ChercherClients`) | `clients` | 100 (= nom) | oui | Borne du nom, appliquée au texte **saisi, avant pliage** ; `nom_cle` n'a pas de borne propre (NFKD peut allonger) |
| Texte cherché d'une prestation (`ListerPrestations`) | `prestations` | 300 (= désignation) | oui | Même règle, sur `designation_cle` |

**Pourquoi réversible.** Relever un maximum ne demande que la constante et la spec : aucune migration (colonnes `TEXT`), aucune donnée touchée. L'abaisser ne vaut que pour les **nouvelles écritures** : la relecture depuis la base ne revalide pas la longueur, et un instantané n'est jamais revalidé (G1) ; une fiche plus longue que la nouvelle borne reste lisible et doit être raccourcie à sa prochaine modification (refus nommé). Le motif d'un avoir fait exception, par sa place dans le cœur.

**Ports du domaine** (implémentés par les adaptateurs) : un dépôt par agrégat (`DepotComptes`, `DepotSessions`, `DepotLiens`, `DepotEntreprises`, `DepotClients`, `DepotDevis`), `Horloge`, `GenerateurIdentifiants`, `HacheurMotDePasse`, `GenerateurAlea`, `BoiteEnvoi` (dépôt d'un courriel dans la transaction en cours)  ; au socle depuis la v0.4 : `CatalogueProfils` ; avec les stories d'émission : `DepotDocumentsEmis`, `Numeroteur`, `EmissionCertifiee` ; plus tard `RenduDocument`. v0.6 : `Horloge` rend aussi la **date calendaire dans un fuseau** (P14 ; adaptateur hors du cœur, ADR-016, point 3) ; `DepotEcheances` et `JournalEffacement` avec 1.6 et 1.7 (ADR-017) ; `ProducteurCopie` avec 1.5 (ADR-018). v0.7 : `DepotPrestations` (FR-081) ; `DepotLiensDocument` (créé par 5.5, deux usages ; lecture par empreinte hors propriétaire, ADR-019) ; `ProducteurArchive` (le conteneur et le manifeste de l'ADR-018, partagés par la copie et l'export, ADR-020) ; `DepotClients` reçoit la recherche par clé pliée, l'archivage et la suppression conditionnelle. v0.9 (S0.12, 2.1) : les dépôts des données modifiables suivent le port générique **`domaine::ecriture::DepotVersionne<T>`** (insertion sous un identifiant, remplacement conditionnel à une version, l'un et l'autre atomiques ; cas d'usage `application::ecriture::{creer_rejouable, modifier_depuis_version}`) ; `DepotEntreprises` en reprend la forme avec le compte pour toute clé (`lire`, `inserer_si_absente`, `remplacer_si_version`). Noms réels des ports de l'identité : `DepotComptes`, `Sessions`, `LiensUniques`, `Hacheur`, `Inscriptions`, `BoiteEnvoi` ; `Clock` et `IdGenerator` du kit tiennent lieu d'`Horloge` et de `GenerateurIdentifiants`.

## Couche 2 — Application *(ISP, OCP, DRY)*

Un cas d'usage par intention du professionnel, générique sur ses ports, sans logique métier propre. **Tout cas d'usage protégé reçoit le `Contexte` en premier argument** ; aucun ne lit l'identité ailleurs.

| Module | Cas d'usage de la première tranche | Exigences |
|---|---|---|
| `identite` | `DemanderInscription` (adresse seule, réponse toujours identique), `ConfirmerAdresse` (lien à usage unique, choix du mot de passe, ouverture de la session), `SeConnecter`, `ContexteDeSession`, `SeDeconnecter`, `MotDePasseOublie`, `ReinitialiserMotDePasse`, `ChangerMotDePasse` | FR-001 à FR-003 ; O3 |
| `entreprise` | `LireEntreprise`, `EnregistrerEntreprise` (`DeposerLogo`, `RetirerLogo` : voir la story proposée S4) | FR-010 |
| `clients` | `CreerClient` (identifiant fourni par l'appelant, rejouable), `ListerClients`, `LireClient`, `ModifierClient` | FR-020 à FR-022 |
| `devis` | `CreerBrouillon` (rejouable, avec ou sans client), `ListerBrouillons`, `LireBrouillon`, `ModifierBrouillon` (dont rattacher un client), `SupprimerBrouillon` | FR-030 à FR-032 ; O1 |
| `suivi` | `LireAccueil` (lecture seule) | FR-060 |

**Cas d'usage des lots suivants qui demandent une décision d'architecture** (v0.6 ; les autres se lisent dans les stories, qui nomment leurs couches)

| Module | Cas d'usage | Exigences | Ce qui est tranché |
|---|---|---|---|
| `devis` | **`AnnulerDevis`** (Contexte, identifiant, version ; confirmation à l'écran) : `envoye` → `annule`, écriture conditionnelle ; refus nommé pour un brouillon, un devis converti, accepté ou refusé ; un devis expiré (déduit) reste `envoye` en base et s'annule | FR-038 (story 4.9) | Couche 1, invariants |
| `remise` | `RemettreParCourriel` : dépose dans la file des courriels un message de gabarit avec l'identifiant du document émis ; le fichier est joint par la tâche d'envoi | FR-043 (story 5.4) | ADR-012, amendement 2 |
| `identite` | **`FermerCompte`** (Contexte, mot de passe actuel) : une transaction, table par table | FR-009 (story 1.6) | ADR-017, points 1 à 3 et 5 |
| `identite` (tâche) | `EffacerAEcheance` : tâche du serveur, éteinte par défaut, accès de plateforme énuméré | FR-009 (story 1.7) | ADR-017, points 4 et 6 |
| `identite` | `CopierSesDonnees` (Contexte) : une lecture cohérente, une archive | FR-005 (story 1.5) | ADR-018 |
| exploitation (commandes sans route) | `ComptesTouches` et `PrevenirComptesTouches` (8.1, délai lu de E1, posé par S0.21) ; `ExtraireDocumentsConserves` (8.2) | NF-16, FR-009 | ADR-016 point 3 (E1) ; ADR-017 point 7 ; ADR-018 |
| `clients` (v0.7 ; nom aligné en v0.8) | **`ChercherClients`** (Contexte, texte, courants ou archivés) : texte plié, au plus 50 résultats ; texte saisi de 100 caractères au plus, comme le nom (v0.8.1 : Couche 1, « Longueurs maximales des textes ») ; un texte vide n'est pas une recherche : c'est `ListerClients`, la liste entière, sans borne (FR-021). Même échange pour la liste et pour le choix du client d'un brouillon | FR-025 | Section « Clients : chercher, retirer » |
| `clients` (v0.7) | **`RetirerClient`** (Contexte, identifiant, version ; confirmation à l'écran) : **le service choisit** et répond `supprime` ou `archive` ; **`RetablirClient`** (Contexte, identifiant, version) | FR-027 | Idem ; ADR-017 amendée (colonne `document_emis.client`) |
| `devis` (v0.7) | **`RefaireDevis`** (Contexte, identifiant d'origine, identifiant du nouveau brouillon tiré par l'écran) : **rejouable** ; renvoie le brouillon et la liste des avertissements | FR-080 | Section « Refaire un devis, prestations habituelles » |
| `prestations` (v0.7) | `CreerPrestation` (rejouable), `ListerPrestations` (texte cherché facultatif), `ModifierPrestation` (version), `SupprimerPrestation` | FR-081 | Idem |
| `devis` (v0.7) | **`AjouterPrestation`** (Contexte, brouillon, version, prestation, quantité) : une ligne copiée, dans la même écriture que le brouillon ; avertissements en retour ; vaut pour le brouillon de facture dès 6.2, qui réutilise les cas d'usage du brouillon | FR-081 | Idem |
| `remise` (v0.7) | `CreerLienConsultation` (Contexte, document ; remplace le précédent), `RetirerLienConsultation`, `LireEtatLien` ; ouverts sans compte : `ConsulterParLien` (jeton), `FichierParLien` (jeton) | FR-045 | **ADR-019** |
| `suivi` (v0.7) | **`ExporterPeriode`** (Contexte, du, au) : une lecture cohérente, une archive | FR-063 | **ADR-020** |
| aucun (v0.7) | FR-026 n'a **pas de cas d'usage propre** : l'îlot du brouillon appelle `CreerClient` (identifiant tiré par l'écran, rejouable), puis `ModifierBrouillon` avec le client et toute sa saisie en cours, en une écriture | FR-026 | Section « Clients : chercher, retirer » |

- **Erreurs d'application** : `Validation(liste)`, `Introuvable`, `NonIdentifie`, `Conflit(version en ligne)`, `TropDEssais`, `Indisponible`, `Depot`. « Introuvable » couvre **à l'identique** ce qui n'existe pas et ce qui appartient à un autre (FR-004).
- **Créations rejouables** : l'identifiant d'une fiche ou d'un brouillon est tiré par l'écran, pas par le service. Rejouer la même création ne crée rien de plus. C'est ce qui rend le travail sans réseau sûr (ADR-009), et c'est le même chemin en ligne : le hors-réseau n'est pas un cas particulier du code.
- **DTO** : distincts des objets du domaine ; le propriétaire n'y figure jamais (il ne vient pas de la requête).
- **v0.9, ce que le code a établi.** Une création rejouée rend la réponse de la première fois tant que la donnée est en version 1 ; après une modification, c'est un conflit avec la version en ligne (E40). L'identité de l'entreprise n'a pas d'identifiant propre : **enregistrer** sans version quand elle existe déjà est un 409 (rien n'est écrasé), enregistrer sans changement n'écrit rien et ne monte pas la version, et la lecture d'un compte neuf rend 404 `introuvable` (S1V2-E15). Les durées et plafonds de l'identité sont des **réglages de l'environnement** (`DF_SESSION_DUREE_S` et sept autres, Couche 5), lus et validés une fois au démarrage par `df_http::reglages`, installés dans `domaine::reglages` (`installer`, puis `identite()` partout ; sans installation, en test : les défauts de l'ADR-005), ce qui garde inchangées les signatures des cas d'usage (S1V2-E9, E10). Limite nommée : les textes d'écran qui disent « 24 heures » ne suivent pas un réglage changé (S1V2-E11).

## Couche 3 — Infrastructure backend *(LSP, DIP)*

**Adaptateur HTTP (Actix)**, seule couche qui connaît Actix :

- Résolution de l'identité avant tout : sur une route protégée, un appelant sans identité reçoit 401 quel que soit son corps.
- **Anti-falsification par double soumission**, reprise de Carnet : toute requête qui écrit recopie dans un en-tête le jeton d'un cookie lisible par la page (ADR-005 amendée). Elle remplace le contrôle de l'en-tête `Origin` de la première version.
- Bornes avant tout travail : taille du corps, type annoncé, longueurs (valeurs : Couche 1, « Longueurs maximales des textes » ; v0.8.1).
- Traduction des erreurs : `Validation` → 400, `NonIdentifie` → 401, `Introuvable` → 404, `Conflit` → 409, `TropDEssais` → 429, `Indisponible` → 503, `Depot` → 500 générique. Chaque erreur porte un **code stable** et un message en français clair (NF-09) ; l'écran peut afficher son propre texte à partir du code.
- Deux portées de routes : `/api/…` (compte exigé) et `/api/public/…` (le lien d'acceptation et, v0.7, le lien de consultation d'une facture : seules routes ouvertes sans compte, avec leurs propres limites ; ADR-011, ADR-019).
- v0.7 : deux réponses **binaires** déclarées au contrat : le fichier PDF par le lien (`application/pdf`) et l'export (`application/zip`), toujours en pièce à enregistrer.
- En-têtes : **ceux du kit** (le serveur de Carnet n'en pose pas), plus l'interdiction d'affichage dans un cadre ; la **CSP** par empreintes vient des pages (Couche 4) ; compression des réponses (montée, v0.9).
- **v0.9, ce que le code a établi** (S0.3, S0.5, S0.8, 1.2, E67) : corps JSON borné à **64 Kio** (V1-E4 ; un fichier passera par une route à part) ; codes ajoutés à la traduction : **403** `anti_falsification` (rendu par l'extracteur, avant le cas d'usage, V1-E22), **413** `corps_trop_gros`, **415** `type_non_pris_en_charge`, **429** `trop_de_requetes`, **503** `indisponible` (V1-E3) ; **base injoignable = 503 partout**, attente d'une connexion bornée à 10 s (V1-E5 ; un login refusé par la base rend 500, S1V2-E5) ; le journal d'une erreur interne ne garde que la catégorie (V1-E6) ; **`Cache-Control: no-store`** sur toute réponse de l'API et toute page HTML de `/app/` (E60) ; compression montée (S0.3) ; route de santé **`/api/v1/sante`** (programme et base ; la santé ne rend pas la version) ; **`/` renvoie (302) à `/app/`**, en GET comme en HEAD (`df_http::pages::racine`, S1V2-E4), l'accueil renvoyant lui-même à la connexion sans session. Le domaine d'exemple du kit (`/api/taches`, table `taches`, îlot `frontend-taches/`) est **retiré** (S1V2-E1 ; migration `0050_retirer_taches`, 0001 inchangée).

**Persistance — [Choix, à valider par Gilles Maury] un seul adaptateur : SQL pur par `sqlx`** (ADR-006). C'est le mécanisme par défaut du kit, le défaut de `defaults.md` (« pas d'ORM sauf besoin réel ») et le choix de Carnet. Le port de dépôt reste le point d'enfichage : un second adaptateur peut revenir sans toucher au métier.

**Modèle de données** (première tranche, puis ce que le profil ajoute, marqué « ADR-016 ») (entités → tables ; SQL portable, identifiants UUID tirés hors de la base, migrations `up` et `down`) :

| Table | Porte | Remarques |
|---|---|---|
| `compte` | adresse normalisée (unique, **vide pour un compte fermé**), empreinte du mot de passe (vide pour un compte fermé), état (en attente, actif, **fermé**), échecs, verrouillé jusqu'à, créé le ; v0.6 : **fermé le**, **adresse de contact** (sans unicité, remplie seulement à la fermeture) | **Globale** : c'est la racine. Aucun compte posé par migration. Fermeture et effacement : ADR-017. **v0.9 (1.1, E52)** : un compte **en attente** ne porte que son adresse ; il est effacé, avec ses messages (cascade), 24 heures (`DF_LIEN_CONFIRMATION_DUREE_S`) après sa **dernière** demande sans lien valable, par la tâche `lancer_menage` (au démarrage puis toutes les dix minutes, indépendante de l'envoi) ou par la demande suivante pour son adresse ; seul le dernier lien de confirmation vaut |
| `session` | empreinte du secret (clé), compte, état, échéance, révoquée le | **Globale** : consultée avant de connaître le compte. La colonne d'état n'a qu'une valeur aujourd'hui ; elle garde la place du second facteur (ADR-014) |
| `jeton_lien` | empreinte, compte, usage (confirmation, nouveau mot de passe), échéance, utilisé le | **Globale**, même raison. Un seul usage, durée limitée |
| `entreprise` | compte (unique), identité, **pays** (code d'un profil) et **régime** (clé du profil), **déclarations** (clés du profil, par exemple « vend comme grossiste » : P5), version, horodatages | Une par compte. ADR-016 : le pays ne se change plus après le premier document émis (question R6). **v0.9, fabriquée par 2.1** (migration `0051_entreprise`) : **clé primaire `compte_id`** seule, sans identifiant propre (E46) ; `nom`, `forme`, `activite`, `adresse`, `ville`, `telephone`, `courriel` en `TEXT`, un champ facultatif vide est une **chaîne vide** ; `version` (≥ 1), `cree_le`, `modifie_le` ; politique forcée. Pays, régime et déclarations arrivent avec 2.2, par migration additive |
| `identifiant_legal` (ADR-016) | compte, porteur (l'entreprise ou un client), **type (clé du profil)**, valeur | Une ligne par identifiant. **Aucune colonne ne porte le nom d'un identifiant d'un pays** : la liste des types vient du profil (P5, P6) |
| `client` | identifiant, compte, nom, type, coordonnées (téléphone **facultatif** : point 12 de l'ADR-016), notes, version, horodatages ; ADR-016 : **qualités** (clés du profil, par exemple « État ou démembrement » : P6) ; v0.7 : **`nom_cle`** (le nom plié pour la recherche, écrit par l'adaptateur à chaque écriture, FR-025) et **`archive_le`** (vide pour un client courant, FR-027) | Unicité `(compte, identifiant)`. Toute table qui cite un client le fait par une clé étrangère **composée, en `RESTRICT`** : c'est la barrière en base contre la suppression d'un client cité. **v0.9 (E39, E46 ; table à fabriquer par 3.1)** : **clé primaire `(compte_id, id)`, sans unicité de `id` seul** : un identifiant tiré par l'écran d'un autre compte crée la donnée du compte qui écrit, sans heurt, et une création ne devient jamais l'indice qu'une donnée d'un autre existe. **[Choix] étendu par l'Architecte** à toute table dont l'identifiant est tiré par l'écran (`devis`, `brouillon_facture`, `prestation`) ; leurs lignes et toute clé étrangère vers elles sont composées avec `compte_id` |
| `prestation` (v0.7, FR-081) | identifiant, compte, désignation, `designation_cle` (pliée), unité, prix unitaire (entier d'unités mineures, facultatif) et **code de la monnaie** (posé par le service depuis le profil quand un prix est saisi, jamais saisi), traitement de taxe et nature (clés du profil, facultatives), version, horodatages | Effaçable ; **rien ne la cite** : une ligne de brouillon reprise d'une prestation en est une copie. Effacée à la fermeture (ADR-017 amendée) |
| `lien_document` (v0.7, créée par 5.5 ; ADR-019) | identifiant, compte, document émis, **usage** (`acceptation`, `consultation`), empreinte du jeton (unique), créé le, valable jusqu'au (consultation), compteur et fenêtre des fichiers fabriqués ; pour l'acceptation, les colonnes du code (5.6) | **Globale** (lue par l'empreinte avant de connaître le compte). Clé étrangère composée vers `document_emis` (une table effaçable cite un document émis, jamais l'inverse). Unicité `(compte, document, usage)` : redemander remplace, retirer efface. Effacée à la fermeture |
| `devis` | identifiant, compte, client **facultatif**, état, validité, notes, conditions, version, horodatages ; ADR-016 : code de la monnaie, posé depuis le profil à la création | Clé étrangère **composée** `(compte, client)` → `client (compte, identifiant)` : la base refuse le client d'un autre ; un brouillon sans client ne cite rien |
| `ligne_devis` | devis, compte, rang, désignation, quantité (décimal exact), unité ; ADR-016 : prix unitaire (entier d'unités mineures), remise de ligne, traitement de taxe (clé du profil ; « non renseigné » est une valeur à part), **nature de l'opération** (clé du profil : livraison de biens ou prestation, quand le profil en a besoin) | Supprimées avec leur brouillon |
| `brouillon_facture` (v0.8, nommée ; créée par 6.2) | identifiant, compte, client **facultatif**, type (facture ou facture d'acompte, clés génériques, P7), devis d'origine facultatif (6.1), échéance (à la place de la validité), notes, conditions, code de la monnaie (posé depuis le profil), version, horodatages | Mêmes règles que `devis` : clé étrangère **composée, en `RESTRICT`**, `(compte, client)` → `client` ; c'est **l'en-tête** qui cite le client, jamais ses lignes. Effacée à la fermeture (ADR-017 amendée) |
| `ligne_brouillon_facture` (v0.8, nommée ; créée par 6.2) | brouillon, compte, rang, et les colonnes de `ligne_devis` | Supprimées avec leur brouillon. Ne cite pas le client |
| `courriel_sortant` | compte, sorte, destinataire, corps (effacé après l'envoi), tentatives, résultat, horodatages | Boîte d'envoi reprise de Carnet (ADR-010). **v0.9** (S0.10, 1.1) : première table du propriétaire ; sortes `confirmation`, `nouveau_mot_de_passe`, **`compte_existant`** (le message « un compte existe déjà », **sans lien**, E58) ; au plus 5 tentatives, reprise différée doublée, puis `echoue` avec sa catégorie ; seuls les messages de moins de 3 jours partent (V1-E36) ; le garde-fou de l'inscription compte ses messages `confirmation` et `compte_existant` (E50) |
| `document_emis` (ADR-016, avec la story 4.7) | identifiant, compte, type (devis, facture, facture d'acompte, avoir), document d'origine (la facture d'un avoir, le devis d'une facture ou d'une facture d'acompte), **motif** (avoir), date d'émission, code, révision et empreinte du profil, **version et empreinte du cœur**, **instantané** (valeurs résolues, parties avec déclarations et qualités, lignes, montants), empreinte du contenu, total dû et, s'il existe, **net à payer attendu** (entiers), code de la monnaie ; numéro et série quand le service numérote ; v0.6 : **émis le** (date dans le fuseau P14) et **durée de conservation en mois** (P11 à l'émission ; vide si « non renseigné ») ; v0.7 : **`client`**, l'identifiant du client au moment de l'émission, **sans clé étrangère** (FR-027 : savoir qu'un client est cité ; ADR-017 amendée) | **Ajout seul** : la base refuse **toujours** la modification, et la suppression **sauf** celle de la tâche d'effacement, sous les conditions qu'elle vérifie elle-même (compte fermé, lendemain de l'échéance passé, document plus cité : ADR-017, point 4). Déclencheurs posés dans leur forme finale par S0.19. **Aucune clé étrangère vers une table effaçable** (seulement vers `compte` et vers le document d'origine). Unicité `(compte, type, série, numéro)`. Le **registre des avoirs** (P13) est une lecture de cette table, pas une table de plus |
| `compteur_numero` (ADR-016) | compte, type de document, série, dernier numéro | Verrouillé dans la transaction de l'émission. N'existe que pour un profil où le service attribue le numéro |
| `certification` (ADR-016) | document émis, demande, réponse du dispositif (numéro, éléments de sécurité), moment | **Ajout seul** (même règle de suppression que `document_emis`). Vide tant qu'aucun profil livré n'a de dispositif raccordé : l'état « émis », « en attente de certification » ou « refusé » **se déduit**, il n'est pas gardé |
| `paiement` (ADR-016, avec les stories 6.x) | identifiant, compte, facture (document émis), date, montant (entier) et monnaie, **moyen** (clé du profil : espèces, scriptural, monnaie électronique…), retenues et **droits sur l'encaissement** nés du paiement (au Niger, le timbre de quittance sur un paiement en espèces) et valeurs du profil qui ont servi | **Ajout seul** (un paiement erroné se contre-passe ; même règle de suppression que `document_emis`). L'état de paiement n'est jamais une colonne (point M5 : défaut de produit, déduit du net à payer attendu) |
| `trace_remise` (v0.6, avec 5.4) | document émis, compte, moment, voie, destinataire tel qu'il était à l'envoi (v0.7 : **vide** pour la voie `lien` d'une consultation, ADR-019) | **Ajout seul**, rattachée à son document : gardée et effacée avec lui (ADR-017) |
| `reponse_devis` (v0.6, avec 4.8 et 5.6) | document émis (le devis), compte, sens (accepté, refusé), voie (lien, noté par le professionnel), moment, adresse à laquelle le code est parti, version du devis | **Ajout seul**, rattachée à son document. L'état du devis (table `devis`) reste la vérité courante ; cette table est la trace qui survit à la fermeture |
| `image_emise` (v0.6, avec S4 et 5.1) | empreinte, compte, octets de l'image | **Ajout seul.** Le logo imprimé sur un document est figé ici à l'émission et cité par son empreinte dans l'instantané, pour que le fichier refabriqué reste identique après la fermeture du compte. S'efface quand plus aucune ligne `image_document` ne la cite (ADR-017, point 4) |
| `image_document` (v0.6, avec S4 et 5.1) | document émis, compte, empreinte de l'image | **Ajout seul**, rattachée à son document ; clé étrangère vers `image_emise` |
| `echeance_conservation` (v0.6, posée vide par S0.19, écrite par 1.6) | document émis (identifiant **sans clé étrangère**), compte, échéance (date), durée et point de départ retenus, code et révision du profil, calculée le | **Ajout seul** ; une échéance ne recule jamais ; refusée pour un compte non fermé ou une durée vide ; s'efface après son document (ADR-017, point 4) |
| `journal_effacement` (v0.6, avec 1.7) | compte et document (identifiants seuls, sans clé étrangère), type, échéance, effacé le | **Globale, ajout seul, jamais effacée** : elle survit au compte ; aucune donnée personnelle |
| `trace_extraction` (v0.6, avec 8.2) | compte (identifiant seul), moment, motif saisi par l'exploitant, destinataire (l'adresse de contact) par son empreinte | **Globale, ajout seul, jamais effacée** |
| `piece_avoir` (ADR-016, **place réservée**, question R9) | avoir (document émis), compte, nature de la pièce, fichier | **Rien n'est créé** tant que le Niger n'est pas raccordé et que R9 n'est pas tranchée : copie de pièce d'identité = donnée personnelle qui porte un identifiant de portée générale |

Toute table non marquée « globale » porte `compte_id` et une **politique de sécurité par ligne forcée** ; le gate PRO1 le vérifie (ADR-015, point 4). Tables globales, avec leur raison : `compte`, `session`, `jeton_lien` (consultées avant de connaître le compte) ; v0.6 : `journal_effacement` et `trace_extraction` (elles survivent au compte qu'elles citent ; seules les tâches et commandes d'exploitation y écrivent, en accès de plateforme énuméré) ; v0.7 : `lien_document` (consultée par empreinte avant de connaître le compte, comme `session` ; elle porte quand même `compte`, et le document se lit ensuite dans la transaction du propriétaire : ADR-019). La table des essais de la première version disparaît : le verrou est sur le compte, comme dans Carnet ; le compteur des messages d'inscription se lit dans la boîte d'envoi. v0.9 : la liste tenue par le code est `database/tables-globales.txt` (lue par PRO1) ; elle porte aussi `_sqlx_migrations` (suivi des migrations) et **`personnes`**, table du module de mesure du kit (foyer#28, migrations à part sous `database/mesure/`, données fictives), qui doit sortir du programme livré (section « Ce que la fabrication a établi »).

**Ce que ces tables ne contiennent jamais** : un décimal ou un flottant pour un montant ; une valeur par défaut ou une contrainte chiffrée sur une colonne de montant, de monnaie ou de taux ; une colonne au nom d'une taxe, d'un identifiant ou d'un prélèvement d'un pays ; un total gardé sur un brouillon ; un état de paiement. Le contrôle structurel de FIS1 le vérifie. Les tables marquées « ADR-016 » arrivent par des migrations **additives**, avec leurs stories ; la première tranche n'a rien à défaire.

**Concurrence** : une écriture est `UPDATE … WHERE id = … AND compte_id = … AND version = …` (pour `entreprise` : `WHERE compte_id = … AND version = …`) dans la transaction du propriétaire ; zéro ligne touchée signifie conflit ou absence, distingués par une relecture. Un brouillon et ses lignes s'enregistrent dans une seule transaction. v0.7 : « retirer un client » contre « rattacher » ou « émettre », au même instant : voir « Clients : chercher, retirer ».

**Isolation en base** : chaque accès métier passe par une transaction qui pose le compte ; deux modes selon la cible, par rôle ou « sans rôle » (ADR-015, point 5). La cible n'est toujours pas présumée ; le code a établi ceci (S0.9, 1.1 ; ADR-015 amendée) :

- **Fermée par défaut, dans les deux modes** (V1-E28) : une connexion sans transaction ne voit **aucune** ligne d'une table du propriétaire. `transaction_proprietaire(compte)` pose le compte (`df.compte`) ; l'accès hors propriétaire n'existe que dans une **`transaction_plateforme`**, ouverte pour un **motif énuméré** (`AccesPlateforme` : `Identite` pour connexion, session et nouveau mot de passe ; `Inscription` ; `EnvoiCourriels`, la tâche d'envoi), et une politique ne le laisse passer que si elle le nomme. Les motifs annoncés par l'ADR-005 et l'ADR-017 (fermeture, effacement, commandes 8.1 et 8.2) s'ajouteront un par un, chacun nommé dans les politiques qu'il ouvre.
- **Mode par défaut : `sans_role`** (`DF_ISOLATION`, V1-E29) : il marche partout ; le login y est propriétaire des tables, une injection pourrait retirer la politique ; le mode `role` le lui interdit. À trancher avec la cible (T4). Les deux modes sont joués par le gate `integration`.
- **Le rôle `devis_factures_proprietaire` n'est pas créé par une migration** (le login n'en a pas le droit) : il doit exister avant la migration 0003, qui ne pose ses droits par défaut que s'il existe (V1-E30) ; en mode `role`, c'est une condition du premier déploiement. En mode `role`, l'inscription ne prend pas ce rôle : il n'a aucun droit sur les tables globales de l'identité (E48).
- **Garde au démarrage** : un login superutilisateur ou `BYPASSRLS`, ou un mode inconnu, fait refuser le démarrage (78).
- **Ce qui reste de T12** : l'oubli de la transaction est fermé ; une injection SQL dans une transaction pourrait encore reposer le réglage (à soumettre à la relecture externe, T11).

**Autres adaptateurs** : hachage Argon2id, aléa du système, horloge, boîte d'envoi et envoi SMTP (section « Envoi de courriel »).

## Couche 4 — Frontend *(hexagonale light)*

**[Choix]** Pages **statiques** construites par Astro, **îlots Svelte 5** pour l'interactivité, servies par l'application depuis la même origine que l'API (ADR-008). Pas de rendu côté serveur. **C'est le montage de Carnet** (`frontend/`), repris comme gabarit : configuration, gabarit commun, fichier unique d'accès réseau, CSP par empreintes. Le rendu îlots-first (D2) est engagé dès la première page : projet neuf, il n'y a pas de dérive à mesurer.

- **D1** : les îlots n'appellent l'API que par le client généré depuis le contrat (`openapi-typescript` et `openapi-fetch`, derrière un seul fichier). Aucune adresse d'API écrite à la main (vérifié par `verify`, contrôle repris de Carnet).
- **Pages** : celles du PRD §8. Une page par écran, statique ; l'identifiant d'une fiche ou d'un brouillon passe dans l'adresse en paramètre (`…/fiche?id=…`), ce qui évite tout routage côté serveur et permet la mise en cache hors réseau.
- **Composants par domaine** : `identite`, `entreprise`, `clients`, `devis`, `accueil`, plus un socle commun (formulaires, messages, état du réseau, attente sur l'appareil). v0.7 : `prestations` (page « Mes prestations », ajout depuis un brouillon), `export` (page « Export pour le comptable »), recherche et « retirer » dans `clients`, « refaire un devis » et le panneau « nouveau client » dans `devis`, « obtenir le lien » et « retirer le lien » sur la fiche d'un document émis, îlot « consulter » sur la page du lien. **Fichiers reçus** (PDF par le lien, archive de l'export et de la copie) : lus par le client généré comme un contenu binaire, remis au navigateur comme un fichier à enregistrer ; aucune adresse écrite à la main.
- **Téléphone d'abord (NF-01)** : **[Choix]** largeur de référence **360 px** ; aucun défilement horizontal ; zones tactiles d'au moins 44 px ; la navigation latérale du prototype devient une barre basse. Les goldens du gate `visuel` sont pris à cette largeur.
- **Réseau lent (NF-02, NF-08)** — propositions de seuils, à valider par Gilles Maury : premier affichage ≤ 200 Ko transférés, compressés ; écran « nouveau devis » ≤ 100 Ko de plus ; visites suivantes servies par le cache de l'appareil ; enregistrer un brouillon ≤ 10 Ko échangés. Mesurés dans le harnais avec un réseau lent simulé, d'abord en rapport de jalon.
- **Accessibilité (NF-10)** : **[Choix]** WCAG 2.1 niveau AA, contrôle automatique par écran, en rapport de jalon.
- **Textes** : en français, rangés dans un catalogue par domaine et non dans le balisage, pour qu'une langue s'ajoute sans tout reprendre (Q8 ouverte). Dates à la française. **Un montant s'affiche d'après le profil** : nombre de décimales, sigle, place du sigle et séparateurs arrivent par le contrat avec le code de la monnaie ; aucun format ni sigle n'est écrit dans un écran (FIS1). **L'écran ne calcule rien** : il affiche les montants renvoyés par le service (FR-035).
- **Ce qui attend n'apparaît pas** (hypothèse H5 du PRD) : ni champ grisé, ni valeur d'exemple.
- **v0.9, ce que le code a établi** : pages construites par Astro dans `public/app/`, **suivies** et servies sous `/app/` (V1-E15 ; le déploiement copie `public/` sans étape Node) ; textes au catalogue `frontend/src/textes/`, contrôle T1 de `verify` (V1-E19) ; aucun HTML brut (X1) ; pages publiques (inscription, message parti, confirmation, connexion) **sans barre basse**, accueil protégé par l'îlot `Garde` (E62).
- **Barre basse (v0.9, décision sur S1V2-E14) [Choix]** : elle porte **les destinations de tous les jours**, cinq au plus à 360 px (zones de 44 px) : aujourd'hui « Accueil » et « Mon compte », puis, avec leurs stories, clients et documents. **Les pages de réglage du compte s'ouvrent depuis « Mon compte »** : « Mon entreprise » (2.1) en est la première ; les prestations habituelles, l'export, la copie des données et la fermeture du compte peuvent suivre le même chemin. La liste finale est arrêtée avec l'accueil (7.1). Ce n'est pas un écart : le PRD (§ 8) et l'ADR-008 ne demandent qu'une barre basse ; « un lien par écran livré » (V1-E17) était une convention du socle.
- **Conflit à l'écran avant S1 (v0.9, décision sur S1V2-E16 ; ADR-009 amendée)** : en attendant l'écran des deux versions (story **S1**, Sprint 3), un 409 dit que la donnée a changé ailleurs, **garde la saisie**, prend la version en ligne pour départ, et nomme les deux issues : enregistrer de nouveau remplace la version faite ailleurs, recharger montre la version en ligne. Rien n'est écrasé à l'insu du professionnel ; le choix existe, la comparaison côte à côte manque. **Provisoire** : la même forme vaut pour la fiche client (3.3) et le brouillon (4.2), fabriqués avant S1 (S1 dépend d'eux au backlog) ; S1 la remplace sur les trois données, et reste due avant l'arbitrage « données réelles ».
- **Référence visuelle** : les écrans du prototype (ADR-004), repris à la main dans les styles du produit, à partir de ceux du gabarit de Carnet. **Tailwind n'est plus conservé** (amendement, ADR-008).

## Travail sans réseau et conflits

**[Décidé]** N1 : sans réseau, on prépare un **nouveau** brouillon de devis et on crée une **fiche client** ; pas de consultation de l'existant hors réseau en première version ; les données se déposent en ligne au retour du réseau. N2 : une même donnée modifiée sur deux appareils, **le professionnel choisit**, rien n'est écrasé à son insu. **O1** (Gilles Maury, 2026-11-18) : **sans réseau, le devis se prépare sans client ; il est rattaché à un client au retour du réseau.**

**[Choix]** Mécanisme (ADR-009). **Carnet n'apporte rien ici** : ni service worker, ni stockage sur l'appareil. Tout est à construire, sauf le motif de la version, qu'il a sur deux agrégats (paramètres d'établissement, pages de son site).

1. **La coquille s'ouvre sans réseau** : un service worker garde en cache les pages statiques et les îlots après la première visite connectée. Il ne met en cache **aucune réponse de l'API**.
2. **Une attente sur l'appareil** (IndexedDB ; « boîte d'envoi sur l'appareil » dans les versions antérieures) reçoit les créations faites sans réseau : fiches client et brouillons. Chaque élément porte l'identifiant du compte, son propre identifiant et son état (« pas encore en ligne », « refusé »).
3. **Un brouillon préparé sans réseau n'a pas de client** (O1). L'écran n'en propose aucun : aucune liste de clients n'est gardée sur l'appareil. Une fiche client créée sans réseau est un élément à part, sans lien avec le brouillon.
4. **Au retour du réseau**, la boîte d'envoi rejoue chaque création. **Il n'y a plus d'ordre à tenir** : rien ne cite rien. Comme l'identifiant est tiré par l'appareil et que la création est rejouable, une coupure pendant l'envoi ne produit **jamais de doublon**. Un refus du service laisse l'élément sur l'appareil, avec son motif.
5. **Rattacher** : une fois en ligne, le brouillon est marqué « à rattacher ». Le professionnel lui choisit un client ; c'est une modification ordinaire, avec sa version.
6. **C'est l'appareil qui rejoue**, quand l'application est ouverte et que le réseau est là ; le service n'a rien à faire de son côté.
7. **Conflits** : chaque fiche, chaque brouillon et l'identité de l'entreprise portent une version. Une modification dit de quelle version elle part. Si la version en ligne a changé entre-temps, le service **refuse** (409) et renvoie la version en ligne ; l'écran montre les deux, le professionnel garde l'une ou l'autre. Si la donnée a été supprimée ailleurs, il le voit et choisit de la recréer ou d'abandonner. Le choix porte sur la version entière, pas champ par champ. v0.9 : forme provisoire (2.1, puis 3.3 et 4.2) jusqu'à S1 (Couche 4, « Conflit à l'écran avant S1 » ; ADR-009 amendée).

Dans la première version, on ne modifie pas l'existant hors réseau : les conflits ne naissent donc qu'en ligne, entre deux appareils ou deux onglets. Le même mécanisme servira tel quel si la modification hors réseau est ouverte plus tard.

**Ce que O1 change dans le PRD, à reprendre par le Scrum Master** (l'Architecte ne modifie pas les livrables 01 à 03)

- Story 4.3 : son premier critère et son périmètre (« pour un client déjà enregistré ») sont dépassés ; le premier critère de FR-032 aussi.
- **En ligne aussi, un brouillon peut ne pas avoir de client** (défaut du registre, O10) ; il ne s'envoie pas sans client. FR-030 est à reprendre sur ce point par le Product Manager.
- **Sans réseau, pas de totaux** (v0.4) : le calcul appartient au service seul (G6). Un brouillon préparé sans réseau garde ses lignes et ses prix ; les montants calculés apparaissent une fois en ligne. À faire confirmer par le Product Manager dans la story 4.3.

**Limites nommées**

- **Déconnexion avec un élément pas encore en ligne (O2, défaut du registre)** : le service prévient et propose d'attendre l'envoi ; si le professionnel confirme, l'élément est effacé de l'appareil.
- **Ce que la boîte d'envoi ne protège pas** : ses éléments ne s'affichent que pour le compte qui les a créés et ne s'envoient que sur ce compte ; mais une personne qui fouille le navigateur d'un téléphone déverrouillé peut les lire. La protection réelle est le verrouillage du téléphone. Risque résiduel à accepter ou non (ADR-009). O1 ne l'agrandit pas : aucune donnée existante n'est gardée sur l'appareil.
- **Le navigateur peut vider son stockage** (mémoire pleine, nettoyage) : l'écran demande le stockage persistant et prévient si l'enregistrement local échoue. L'objectif « zéro brouillon perdu » (NF-03) se tient côté service ; côté appareil il dépend du navigateur.

## Envoi de courriel

**[Décidé]** N4 : le courriel part du service **au nom de l'entreprise du professionnel** ; la réponse du client **arrive chez le professionnel**. O3 : l'adresse du compte est confirmée avant d'entrer.

**[Choix]** (ADR-010 amendée) **La boîte d'envoi de Carnet**, reprise : un cas d'usage dépose son message dans une table, dans la même transaction que son écriture ; une tâche du serveur l'envoie par **SMTP** (protocole ouvert, n'importe quel prestataire), avec des tentatives bornées. Sans SMTP configuré, les messages restent en base : c'est ce que lisent les tests. Aucun envoi réel dans un gate.

- **Dès la première tranche** : confirmation de l'adresse à l'inscription (O3), mot de passe oublié (FR-003).
- **Plus tard** : remise d'un document (FR-043), code du lien (FR-044).
- **Texte fixé par gabarit**, sans contenu libre : c'est ce que demande FR-043 (« ne pas rédiger moi-même le message », et son critère de sécurité).
- **À construire en la portant** : les garde-fous de l'inscription ouverte (au plus un message par adresse toutes les 15 minutes et cinq par 24 heures, comptés en base ; lien de confirmation valable 24 heures (ADR-005) ; le garde-fou de Carnet suppose des adresses saisies par une personne habilitée) ; une tentative d'envoi juste après le dépôt, pour les messages attendus devant l'écran ; l'**effacement du corps après l'envoi** (il contient le lien à usage unique) ; l'adresse de réponse. **v0.9 : construits** (S0.10, 1.1 ; garde-fous comptés dans la file, réponse identique et rien ne part au plafond, pas de 429 ; tentative signalée à la tâche aussitôt après le dépôt), sauf l'adresse de réponse, qui vient avec la remise (5.4).
- **Forme du message de remise** : expéditeur affiché « *Nom de l'entreprise* via Devis-Factures », adresse d'expédition **sur le domaine du service** (jamais l'adresse du professionnel, que le service n'a pas le droit d'usurper et que les messageries rejetteraient), en-tête de réponse vers une adresse **confirmée** du professionnel (défaut du registre, O6 : l'adresse confirmée du compte).
- **Pas de courrier indésirable par le service** : texte fixé par gabarit, destinataire pris dans la fiche du client et nulle part ailleurs, envois comptés par compte en base.
- **La tâche d'envoi vit dans le programme** : si la cible arrête un programme inactif, les reprises attendent la requête suivante. À confirmer avec la cible (T4).
- **Ce qui manque et que l'architecture ne peut pas choisir** : un prestataire d'envoi et un **nom de domaine d'expédition** correctement déclaré. **Question T3, montée d'un cran depuis O3 : sans envoi configuré, personne ne peut s'inscrire sur une instance en ligne.** Elle ne bloque pas la fabrication ; elle bloque toute démonstration en ligne où l'on crée un compte.

## Lien d'acceptation

**[Décidé]** N3 : un lien **et** un code reçu par courriel ; le client accepte **ou refuse**.

**[Choix]** (ADR-011) Fabricable dès que l'émission d'un devis l'est (le lien porte sur un devis émis ; ADR-016). Défauts du registre (O5) : le client voit le devis par le lien, le code sert à accepter ou refuser ; le lien vaut jusqu'à la date de validité du devis.

- Le lien porte un jeton de 32 octets tiré au hasard, **placé après le `#`** de l'adresse : il n'est ni envoyé au serveur avec la page, ni écrit dans un journal, ni transmis à un autre site. Seule son empreinte est en base.
- Le code (6 chiffres) est envoyé à l'adresse électronique du client telle que le devis l'a figée à l'envoi ; il vaut quelques minutes, pour un petit nombre d'essais, comptés en base. Son empreinte ne peut pas être celle des secrets longs (ADR-011 amendée).
- La réponse est une transition du devis, faite une seule fois : `envoyé → accepté` ou `envoyé → refusé`, par une écriture conditionnelle. Deux réponses au même instant, ou une réponse du client pendant que le professionnel note la sienne : une seule gagne, l'autre voit l'état.
- Le client ne voit que l'instantané de **ce** devis. Les routes du lien sont, avec celles du lien de consultation (v0.7, ADR-019), les seules ouvertes sans compte ; elles ne renvoient aucun identifiant d'autre chose. v0.7 : la table de ce lien est **`lien_document`**, usage `acceptation`, créée par 5.5 (ADR-011, amendement 3).
- Trace gardée (défaut O5) : date, heure, voie (lien), adresse à laquelle le code a été envoyé, version du devis ; v0.6 : dans la table `reponse_devis`, en ajout seul (Couche 3).
- **Redemander le lien** (v0.6, point S9 du rapport) : un **nouveau** lien est tiré, l'ancien cesse de valoir. Seule l'empreinte du jeton est gardée : le service ne peut pas redonner le même.
- La page du lien est la seule page ouverte à un tiers sans compte : sa ligne est dans « Données et flux » (v0.6). v0.7 : elle porte aussi l'îlot « consulter » du lien d'une facture (ADR-019) ; c'est toujours une seule page.
- **N14** (question de produit, PRD § 12) : si le message de remise d'un devis devait porter ce lien, il ne pourrait porter qu'un lien **tiré à l'envoi**, qui remplacerait celui que le professionnel aurait déjà transmis (seule l'empreinte est gardée). Additif et sans obstacle d'architecture ; rien n'est fait tant que N14 n'est pas tranchée.
- **Conséquence métier à connaître (défaut du registre, O4)** : un client **sans adresse électronique** ne peut pas répondre par le lien. Le professionnel note alors lui-même la réponse (FR-037).

## Documents imprimables

**[Choix]** (ADR-012) Fabricable contre le profil (ADR-016). **Une seule source de rendu** : le service fabrique un **fichier PDF** à partir de l'instantané du document émis, par un port `RenduDocument`. Imprimer, c'est imprimer ce fichier ; envoyer soi-même, c'est partager ce fichier ; **le courriel du service le joint** (v0.6, correction B3 : fichier joint, aucun lien ; fabriqué par la tâche d'envoi au moment de l'envoi, jamais gardé ; ADR-012, amendement 2). « Identique au document présentable » (FR-042) est alors vrai par construction.

- Écartés : l'impression de la page par le navigateur, comme dans le prototype (le résultat dépend du téléphone, et ne donne pas un fichier partageable de façon fiable) ; un navigateur piloté côté service (trop lourd pour l'hébergement prouvé du kit).
- La bibliothèque de fabrication n'est **pas choisie maintenant** : elle se choisit avec la première story de document. **Candidat de référence depuis l'amendement : le générateur de Carnet** (`typst` embarqué, `adaptateurs/src/pdf.rs`). Il demande une **décision humaine** avant d'être repris : d'après l'ADR-018 de Carnet, il tire des bibliothèques sous avis de sécurité, acceptées par exception (question T13). Hors Sprint 0.
- **Le contenu du document vient de l'instantané et de lui seul** : les mentions du profil (P7), dans leur ordre ; une mention « non renseignée » ne s'imprime pas (G7). Le gabarit ne contient aucun texte propre à un pays (FIS1). L'emplacement des mentions sur la page n'est pas sourcé (06 § 5.1) : c'est un choix de produit.
- **Sur le profil du Niger**, tant que le dispositif est « requis, non raccordé » : aucune mention de certification, aucun code, aucune signature, aucun emplacement vide qui les imite ; une mention visible de non-certification sur la facture, la facture d'acompte et l'avoir (ADR-016, point 6 ; libellé : question R1). Les mentions et leurs sources sont au profil (ADR-016, point 10, P7). Sur le document d'une entreprise **au forfait**, aucun bloc de taxe n'existe : le gabarit ne l'affiche que si l'instantané en porte un (G8).
- **Le rendu de la facture est dans le cœur homologable** (ADR-016, point 6 bis) : au Niger raccordé, l'imprimé doit être identique aux données envoyées au module, et la voie en ligne impose des formats de rendu (ADR-016, point 10, P12). Le rendu du devis, hors certification, peut rester hors du cœur.
- **L'emplacement des mentions sur la page est un choix de produit** (FR-040 ; aucune source ne le fixe) : les gabarits se dessinent contre le profil, sans attendre un comptable (ADR-012, amendement 2, correction A7).

### Décision T13 (Gilles Maury, 2026-11-20)

- **Le générateur de Carnet est repris** : `typst` embarqué (`domaine/src/pdf.rs`, `adaptateurs/src/pdf.rs`, ses lignes de `Cargo.toml`), dans `adaptateurs/src/rendu.rs` derrière le port `RenduDocument` (provenance : AVIS-TIERS.md). La fusion de PDF de Carnet n'est pas reprise (le document ne s'assemble pas).
- **Ses avis de sécurité deviennent des exceptions d'audit à échéance**, chacune datée et motivée, dans la configuration du plancher (`harness/plancher/exceptions-audit.toml`) ; une exception échue fait échouer le plancher.
- **Aucun gabarit ne lit de fichier** : les données sont injectées (`sys.inputs` : le texte des données, les octets de l'image figée) ; le moteur n'a ni résolveur de fichiers, ni police du système, ni horloge.

## Lien de consultation d'une facture (v0.7)

**[Décidé]** Défaut N10 du registre, écrit par FR-045 : le lien d'une facture sert à **la consulter et la télécharger**, rien d'autre ; il vaut pour la facture, la facture d'acompte et l'avoir émis ; ni code ni réponse.

**[Choix]** (ADR-019, qui fait foi) **Le mécanisme du lien d'acceptation, sans le code.**

- Jeton de 32 octets **après le `#`**, empreinte SHA-256 seule en base (ADR-005, ADR-011). Pas de code : il exigerait une adresse sur chaque facture, et le lien n'expose pas plus que le fichier remis par une autre voie.
- **Une table pour les deux liens**, `lien_document`, colonne `usage` ; créée par 5.5 ; **globale** comme `session` (lue par empreinte), le document se lisant ensuite dans la transaction du propriétaire. Un lien par document et par usage : redemander remplace (l'ancien cesse de valoir), retirer efface. Chaque lien de consultation créé laisse une ligne `trace_remise` (voie `lien`, destinataire vide ; le lien d'acceptation de 5.5, fabriqué avant cette table, n'y écrit pas). À la fermeture, la table s'efface par l'accès de plateforme, comme `session`.
- **Pour quoi** : un document émis de type facture, facture d'acompte ou avoir. Refusé : brouillon, devis (il a son lien d'acceptation), document non imprimable sur un profil raccordé.
- **Durée** : **30 jours après la création** (défaut réversible, réglable par l'environnement, **question R20**) ; le lien cesse aussi au retrait, au remplacement, à la fermeture du compte (ADR-017, point 2). Une facture couverte ou annulée par avoir reste consultable ; la page dit **combien** d'avoirs existent, sans référence ni contenu.
- **Bornes de la surface** : même 404 (`lien_invalide`) pour un lien inconnu, retiré, remplacé, périmé ou d'un compte fermé ; **au plus 20 fichiers fabriqués par lien et par 24 heures**, compté en base (**[Choix]**, réglable ; puis 429) ; borne de taille de l'ADR-012 ; `Cache-Control: no-store`, `noindex`, `Referrer-Policy: no-referrer` (kit) ; aucune donnée ni aucun identifiant hors de la vue de l'instantané ; aucune écriture hors du compteur.
- **Téléchargement** : l'îlot envoie le jeton **dans le corps** d'un `POST` et reçoit le PDF en pièce à enregistrer : un `GET` mettrait le jeton dans l'adresse.
- **Le lien n'entre jamais dans le message de remise** (FR-043, ADR-012 amendée).
- **Risque accepté, nommé** : qui a le lien voit ce document. Bornes : durée, retrait, remplacement.

## Clients : chercher, retirer (v0.7)

**[Décidé]** Défauts N6 et N7 du registre, écrits par FR-025, FR-026 et FR-027.

**Chercher (FR-025)** — **[Choix]**

- **Où vit le pliage des accents et de la casse** : ni dans le domaine (bibliothèque standard seule, contrôle H1) ni dans la base (`unaccent` est une extension, pas du SQL portable, contrôle G2 du kit). L'**adaptateur de persistance** écrit, à chaque création ou modification, une colonne **`nom_cle`** : le nom décomposé (forme Unicode NFKD), ses marques diacritiques retirées, en minuscules, espaces de tête et de fin retirés, espaces intérieurs réduits à un. Le texte cherché est plié par la même fonction. Bibliothèque `unicode-normalization` dans `adaptateurs`, hors du cœur, version figée à la story, entrée au plan de gestion des vulnérabilités (dépendance neuve si elle n'est pas déjà dans l'arbre).
- **Requête** : `nom_cle LIKE '%' || $1 || '%' ESCAPE '\'`, avec `%`, `_` et `\` échappés dans le texte cherché, borné à la longueur du nom **avant** pliage (v0.8.1 : Couche 1, « Longueurs maximales des textes » ; au-delà, refus `texte_trop_long`, sans troncature) ; dans la transaction du propriétaire ; triée par `nom_cle` ; **au plus 50 résultats** par recherche (**[Choix]**, l'écran dit « affinez » au-delà). Cas d'usage **`ChercherClients`** (v0.8 : nom du backlog). **Un texte vide n'est pas une recherche** : c'est `ListerClients`, la liste entière, sans borne (FR-021, « je les vois tous » ; choix du Scrum Master, 3.5, repris). Aucun index en première version (quelques centaines de fiches par compte, YAGNI) ; il s'ajoute par une migration si la mesure le demande.
- **Écran** : la recherche part du service (rien de l'existant n'est gardé sur l'appareil, N1), après une pause de frappe de 300 ms. Le même échange sert à la liste des clients et au choix du client d'un brouillon ; ce dernier ne propose que les clients **courants**.
- **Les fiches qui existent déjà** (créées par 3.1, avant cette story) : une migration SQL ne peut pas appeler un pliage écrit en Rust. La migration ajoute `nom_cle` **vide** ; une **tâche du serveur**, au démarrage, complète les clés vides par paquets, chaque paquet dans sa transaction, en accès de plateforme énuméré (S0.9) ; elle est idempotente et supporte un arrêt (K10). Une fiche dont la clé est encore vide n'est pas trouvée par la recherche, et reste dans la liste. La table `prestation` naît après cette tâche (4.13, après 3.5), avec `designation_cle` écrite dès la première écriture : aucune reprise ; la tâche ne la touchera que si la fonction de pliage change (limite nommée ci-dessous).
- **Limite nommée** : une lettre qui ne se décompose pas (lettres à crochet, par exemple) reste distincte de sa voisine sans crochet. « Insensible aux accents et à la casse » est une proposition du PM, à valider : la changer ne touche que la fonction de pliage, plus une migration qui **vide** `nom_cle`, que la tâche de démarrage recalcule.

**Brouillon de devis ou de facture.** FR-025, FR-026 et FR-081 valent pour les deux. Le brouillon de facture (6.2) **réutilise les cas d'usage et les écrans du brouillon de devis** (backlog, étapes de 6.2) : choix du client avec recherche, panneau « nouveau client » et ajout d'une prestation lui viennent avec eux. Ce qui est décrit ici pour le devis vaut donc pour la facture **à partir de 6.2** ; l'en-tête **`brouillon_facture`** (v0.8 ; jamais ses lignes, `ligne_brouillon_facture`) cite le client par la même clé composée en `RESTRICT`, et « cité par un document » se lit aussi sur lui.

**Créer un client depuis le brouillon (FR-026)** — aucun mécanisme neuf. La fiche se remplit dans un panneau **du même îlot** que le brouillon (pas de changement de page) : la saisie du brouillon reste en mémoire. À l'enregistrement : `CreerClient` avec un identifiant tiré par l'écran (rejouable : un double appui ne crée qu'une fiche), puis `ModifierBrouillon` avec ce client **et** toute la saisie en cours, en une écriture, depuis la version connue. Un 409 sur cette écriture ouvre le choix entre deux versions (S1) ; la fiche, elle, reste créée. En ligne seulement (N1, O1).

**Retirer un client (FR-027)** — **[Choix]** pour le mécanisme ; la règle est le défaut N7.

- **« Cité par un document »** (proposition du PM : brouillons compris) se lit sur deux sources : une ligne de `devis` (brouillon ou devis émis) ou de `brouillon_facture` (v0.8) ; une ligne de `document_emis` dont la colonne **`client`** porte son identifiant. Cette colonne est **neuve** (posée par S0.19, figée à l'émission comme le reste) et **sans clé étrangère** : une table en ajout seul ne cite pas une table effaçable (ADR-017, point 2, amendé). Sans elle, il faudrait fouiller les instantanés, dont l'identité du client n'est pas une clé.
- **`RetirerClient`, une transaction du propriétaire** : lire la fiche en la verrouillant (`FOR UPDATE`) et vérifier sa version ; si elle est citée, poser `archive_le` (version suivante) et répondre `archive` ; sinon effacer ses lignes `identifiant_legal` (porteur : ce client) puis la fiche, et répondre `supprime`. **Le service choisit**, l'appelant ne choisit pas : un appel qui voudrait supprimer un client cité n'a pas de route.
- **Barrière en base** : la clé étrangère composée de `devis` et de `brouillon_facture` (v0.8) vers `client` est en `RESTRICT` : même un code fautif ne supprime pas un client qu'un brouillon cite.
- **Concurrence** : « retirer » contre « rattacher » : le verrou de la fiche et la vérification de la clé étrangère les ordonnent. Si le rattachement passe d'abord, le retrait voit la citation et archive ; si le retrait supprime d'abord, le rattachement échoue (404, fiche introuvable) et le brouillon reste tel qu'il était. « Retirer » contre « émettre » : l'émission part d'un brouillon qui cite déjà le client, qui ne peut donc qu'être archivé. Un brouillon rattaché pendant qu'on archive garde un client archivé, ce que le défaut permet.
- **Client archivé** : absent de la liste courante et du choix d'un brouillon (refus `client_archive` à `CreerBrouillon`, et à `ModifierBrouillon` **seulement quand le client change** : modifier les lignes d'un brouillon dont le client a été archivé entre-temps reste permis), lisible dans la liste des archivés, **en lecture seule tant qu'il est archivé** (défaut réversible : on le rétablit pour le modifier) ; `RetablirClient` vide `archive_le`. Un brouillon qui l'avait déjà le garde et s'envoie (proposition du PM).
- **Ce qu'une suppression laisse** : rien de personnel hors des instantanés. Un client sans aucun document n'a jamais reçu de message du service (la remise et le code du lien ne portent que sur des documents émis), donc la file des courriels ne le cite pas.
- **Durée de garde d'une fiche archivée (défaut réversible, question R22)** : elle suit le compte ; elle est effacée à la fermeture (ADR-017, point 2), aucune purge avant. Les données de tiers qu'elle porte sont celles d'une fiche courante.
- **Sans réseau** : une fiche pas encore en ligne n'est pas concernée (elle n'existe pas au service).

## Refaire un devis, prestations habituelles (v0.7)

**[Décidé]** Défaut N6 du registre, écrit par FR-080 et FR-081.

**Refaire un devis (FR-080)** — **[Choix]**

- **`RefaireDevis`** : l'écran tire l'identifiant du nouveau brouillon ; rejouer avec le même identifiant ne crée rien de plus (double appui).
- **Source des lignes** : pour un devis émis, **son instantané**, lu à travers l'interface étroite du cœur (lecture seule ; `devis` reste hors du cœur) ; pour un brouillon, ses lignes. Tout état d'origine est permis (annulé, refusé, expiré compris).
- **Copié** : désignations, quantités, unités, prix unitaires, remises, traitements, natures, notes, conditions. **Non copiés** (défauts, propositions du PM) : le client (le brouillon est « à rattacher ») et la date de validité. **Jamais copiés** : référence, instantané, montant calculé ; les totaux du nouveau brouillon sont calculés à la lecture avec le profil du jour (G6 ; ADR-016, point 5).
- **Contrôles à la copie** : un traitement absent de la liste du régime du jour devient « non renseigné » ; un prix ou une remise dont la monnaie n'est pas celle du profil du jour devient « non renseigné » (aucune monnaie supposée). Chacun produit un **avertissement** renvoyé avec le brouillon.
- En ligne seulement (N1).

**Prestations habituelles (FR-081)** — **[Choix]**

- Module **`prestations`**, table **`prestation`**, hors du cœur ; propriétaire et politique par ligne comme toute table métier (PRO1).
- **Monnaie** : le PRD veut « aucune monnaie dans une prestation » (FR-081, `@security`) ; l'architecture veut « aucune monnaie supposée ». Les deux tiennent ainsi : le professionnel ne saisit **jamais** de monnaie ; quand il saisit un prix, le service **pose** le code de la monnaie du profil à côté de l'entier, comme sur `devis`. C'est une garde, pas un choix. Au moment d'ajouter la prestation, un prix d'une autre monnaie n'est pas repris (« non renseigné », avertissement).
- **`AjouterPrestation`** : une ligne **copiée** en fin de brouillon, avec la quantité saisie, dans l'écriture du brouillon (version) ; même contrôle du traitement que FR-080. Modifier ou supprimer une prestation ne touche aucune ligne (rien ne la cite).
- **Recherche** dans les prestations (proposition du PM) : même pliage que les clients (`designation_cle`), même borne.
- En ligne seulement : la liste n'est pas gardée sur l'appareil (N1).

## Export pour le comptable (v0.7)

**[Décidé]** Défaut Q12 du registre, écrit par FR-063 : un **export**, pas un accès donné au comptable.

**[Choix]** (ADR-020, qui fait foi)

- **Une archive ZIP** produite par le code de la copie (ADR-018 : conteneur, manifeste écrit en dernier, complétude) : `LISEZMOI.txt`, `documents.csv`, le fichier présentable de chaque document, `manifeste.json` (`format` `"devis-factures.export-comptable"`, `version_format` 1, période, liste des colonnes).
- **CSV** (défaut réversible, **question R21**) : RFC 4180, séparateur `;`, UTF-8 avec BOM, première ligne les clés des colonnes ; **montants en entiers d'unités mineures** tels que l'instantané les porte, avec `monnaie` et `decimales` sur chaque ligne : aucun séparateur décimal, donc aucune lecture qui dépende du tableur ; dates ISO 8601 ; types par clé générique ; **cellule vide** pour une valeur absente, `0` pour un montant nul (G7) ; un texte saisi qui commence par `=`, `+`, `-`, `@`, une tabulation ou un retour chariot est précédé d'une apostrophe (injection de formule).
- **Colonnes** (version 1) : `type`, `reference`, `date_emission`, `document_origine`, `client`, `monnaie`, `decimales`, `total_hors_taxe`, `total_taxe`, `total_du`, `net_a_payer_attendu`, `etat_paiement`, `fichier`, `motif_absence_fichier`. Leur liste a **une seule source**, produite avec la spec et comparée par `contrat`. Pas de ventilation par traitement de taxe en version 1 (elle ne peut pas être une colonne par taxe, FIS1) ; si un comptable la demande, un second tableau en format long, additif.
- **Période** comprise, comparée à `emis_le` (P14), au plus 366 jours (**[Choix]**) : **une période de plus de 366 jours est refusée** (erreur de validation nommée), jamais tronquée ; bornes comprises, la période compte (fin − début + 1) jours (ADR-020, point 3, amendée en v0.8) ; factures, factures d'acompte et avoirs (proposition du PM).
- **Exception nommée** : `etat_paiement` est déduit **à la date de l'export** des paiements et du net à payer attendu ; c'est la seule colonne qui ne vient pas de l'instantané ; écrite dans FR-063 par le PRD v0.4.1 (commit `0c0d953`) ; le `LISEZMOI.txt` dit à quelle date elle vaut (ADR-020 amendée, v0.8).
- Une lecture (`GET`, sous session), une transaction de lecture, en flux ; jamais gardée.

## Socle et profils par pays

*Remplace la section « Place réservée aux règles fiscales et comptables » de la v0.3. Résumé de l'ADR-016, qui fait foi ; les valeurs des profils y sont, pas ici.*

**La frontière.** Une règle est de l'une de trois sortes, jamais mélangées :

| Sorte | Où elle vit | Qui la change |
|---|---|---|
| **Garantie du socle** (G1 à G7) : commune à tous les pays instruits | Le code du domaine | Une révision de l'ADR-016 |
| **Garantie du socle** G8 (v0.5) : ce qu'un profil interdit ne s'émet pas | Le code du domaine (le contrôle) ; la liste des interdictions est au profil | Idem |
| **Valeur de profil** : propre à un pays, datée, sourcée dans le 06 ou le complément, avec sa confiance ; **une interdiction** en est une | `profils/<code du pays>.toml` | Une révision du profil, relue comme du code (et, pour un profil raccordé, une nouvelle version du cœur homologable) |
| **Défaut du socle** : un standard de l'industrie (06 § 16), là où le droit du pays se tait ou ne départage pas | Le code du domaine, nommé comme défaut ; un profil peut le remplacer, élément par élément | Le profil, s'il porte une règle |

Les défauts de **produit** (registre, « Défauts annoncés ») ne sont ni l'un ni l'autre : ils ne sont pas dans les profils.

**Où va chacun des neuf points du PRD**

| Point du PRD | Avant (ADR-013) | Maintenant (ADR-016) |
|---|---|---|
| Point M1 monnaie, point M2 arrondi et unités | Aucun type de somme | `Monnaie`, `Montant`, `Taux` dans `commun` ; décimales, sigle et éléments de la règle d'arrondi (niveau, unité, base de la taxe, mode) lus du profil (P1, P2) ; un élément absent prend le défaut du socle, nommé. Niger : niveau, unité et base au profil, mode au défaut du socle (ADR-016, point 10, P2 ; question R7) |
| Point M3 totaux | Aucun total | La chaîne de calcul du socle, en **neuf** étapes (v0.5 : le **net à payer attendu**, distinct du total dû, quand une retenue du client s'applique), exécutée par le service seul ; les droits sur l'encaissement naissent du paiement, hors de la chaîne |
| Point M4 taxe sur la valeur ajoutée | Aucun taux | Régimes et traitements de taxe du profil (P3, P4), chaque traitement avec le **code attendu par le dispositif** (pour le Niger : ADR-016, point 10, P4) ; un régime qui ne facture pas la taxe n'a ni taux ni ligne de taxe, **et c'est contrôlé** (G8) |
| Point M5 état de paiement | Aucun paiement | Défaut de **produit** : état déduit des paiements et du **net à payer attendu** de l'instantané (le total dû s'il n'y a pas de retenue), jamais gardé. Ni le 06 ni le complément n'ont de section sur ce point |
| Point M6 correction d'une facture émise | Non codé | Garanties G1 et G2 : un document émis ne change plus ; correction par un avoir ; motif, plafond, pièces et registre de l'avoir au profil (P13) |
| Point M7 mentions, forme du numéro | Aucune mention | Identifiants et mentions du profil (P5 à P7), par type de document et par régime ; contenu de l'instantané |
| Point M8 suite des numéros, point M9 échelle | Aucun compteur | Garantie G3 ; qui attribue le numéro, l'échelle et les séries sont au profil (P8) |

**Ce que l'architecture tient**

- **Type monétaire** : un entier d'unités mineures et sa monnaie ; **le nombre de décimales est lu du profil, jamais supposé** ; aucun flottant, en base comme dans le contrat et à l'écran ; un seul arrondi par étape.
- **Dates d'effet** : chaque valeur d'un profil est datée ; la date d'émission choisit les valeurs ; un profil publié ne se réécrit pas, il reçoit une révision.
- **Instantané** : un document émis porte le code, la révision et l'empreinte de son profil, les valeurs résolues qui ont servi, les parties, les lignes et tous les montants. **Il ne se recalcule jamais** ; l'affichage, le fichier et l'export ne lisent que lui.
- **Valeur non renseignée** : le profil la porte comme telle ; elle ne se calcule pas et ne s'affiche sur aucun document émis. Ce n'est ni zéro ni vide.
- **Émission certifiée** : un port `EmissionCertifiee`, quatre modes, trois états de raccordement. **Le Niger est « requis, non raccordé »** (pièce C1 du 06) : le service ne présente aucune facture comme certifiée, ne montre aucun code ni emplacement qui l'imite, et prévient le professionnel avant chaque émission ; l'obligation vise **tous les régimes, forfait compris** (ADR-016, point 10, P12). Deux voies de raccordement existent au Niger (ADR-016, point 6) : un module en ligne, ouvert à un logiciel **homologué**, **sans aucune tolérance hors connexion** ; ou une **machine** chez le contribuable, qui demanderait un programme chez l'utilisateur (non retenue en première version). **Devis et pro forma sont hors certification** : le brouillon hors réseau n'est pas touché. Le socle porte dès maintenant l'émission en deux temps, pour un dispositif qui certifie (Niger) ou qui numérote (Côte d'Ivoire, 06 § 14), même si aucun profil livré ne l'emploie.
- **Cœur homologable** (ADR-016, point 6 bis) : frontière de crates, version et empreinte propres, inscrites dans chaque instantané ; contrôle HOM1 (Couche 6).
- **Prélèvements à trois natures** (P9) : ajouté au dû à l'émission ; retenu par le client au paiement (net à payer) ; droit sur l'encaissement. Au Niger, **trois** prélèvements sont actifs, un de chaque nature (un prélèvement ajouté au dû sur déclaration de l'émetteur, une retenue de la taxe par une qualité de client, un droit sur l'encaissement d'un paiement en espèces) ; le reste est **déclaré, inactif**. Valeurs, déclencheurs et sources : ADR-016, point 10, P9 (question R4).
- **Facture d'acompte** : un quatrième type de document, offert au Niger (ADR-016, point 10, P7), pas dans la fixture France.
- **Deux profils dès le socle** : le Niger, livré ; la **France, en fixture** (`profils/fixtures/`), chargée par les seuls tests, absente du programme livré. Elle diffère sur les décimales, le nombre de taux et le mode d'émission : elle prouve que le socle coulisse.
- **Ajouter un pays** : l'instruire dans le référentiel, écrire son profil, écrire ses valeurs attendues, faire passer la suite commune ; s'il faut toucher le code hors du profil et de son adaptateur d'émission, il manque un paramètre au socle.

**Le gate FIS1** : aucune valeur propre à un pays hors d'un profil. Un nom, trois contrôles, un code de sortie.

| Contrôle | Où | Ce qui le fait échouer |
|---|---|---|
| Lexical | `verify` | Un terme du lexique (tiré des profils : codes et sigles de monnaie, noms d'identifiants, libellés de mentions et de prélèvements, codes du dispositif de plus d'une lettre, noms de dispositifs et de pays) trouvé dans le domaine, l'application, les adaptateurs, la couche HTTP, les migrations, la spec ou les écrans |
| Structurel | `verify` | Une `Monnaie` ou un `Taux` construits hors du chargement d'un profil et des tests ; une valeur par défaut ou une contrainte chiffrée sur une colonne de montant, de monnaie ou de taux ; une liste fermée de monnaies, de taux, de codes du dispositif ou de types de documents d'un pays dans la spec ou le code ; une fixture dans le catalogue livré |
| Par le comportement | `unit`, `integration` | La suite de calcul et d'émission, **inchangée**, ne passe pas à la fois sur le profil du Niger et sur la fixture France ; l'exemple officiel retenu pour le Niger (valeurs attendues du profil ; ADR-016, point 10, P2) échoue ; une interdiction d'un profil n'a pas son cas `@security` |

Le gate lit aussi le code porté de Carnet ; il ignore `prototype/` (ADR-004). C'est la nouvelle preuve outillée du critère de succès n°2 du PRD, à reformuler par le Product Manager.

**Dette nommée.** La dette « code 2026 non lu » (06, limite L1) est **levée** par le complément (table de correspondance, compl. 1.1). Restent : la rectificative d'août 2026, que l'édition lue n'intègre pas (la taxe sur les paiements en numéraire reste inactive) ; le maintien des circulaires et arrêtés de 2020 à 2025 sous le code 2026 (compl. 2, réserve générale). Y répondre est une révision du profil, aucune ligne de code, mais une nouvelle version du cœur homologable. Aucune valeur n'est validée par un comptable.

## Ce que le mandat change pour le PRD et le backlog

*Constats pour le Product Manager et le Scrum Master ; l'Architecte ne modifie pas les livrables 01 à 03.*

**PRD (`02-prd.md` v0.2)**

- **L'étiquette `[ATTEND COMPTABLE]` tombe** sur toutes les exigences qui la portent : FR-011, FR-012, FR-023, FR-033 à FR-037, FR-040 à FR-044, FR-050 à FR-056, FR-061, FR-062. Elles deviennent fabricables contre le profil. FR-051 perd aussi son attente de Q15 (défaut du registre : oui).
- **À réécrire** : la règle de lecture des étiquettes ; le §10 (« la forme des sommes n'est pas posée ») ; le critère de succès n°2 (« aucune règle fiscale présumée » devient « aucune valeur propre à un pays hors d'un profil », prouvé par FIS1) ; **NF-11** (vérifiable maintenant : la base refuse de modifier un document émis) ; **NF-12** (« neuf points confirmés avant toute fabrication » devient « chaque valeur sourcée dans le 06 ; validation par un comptable avant des données réelles ») ; **NF-13** (pièce C3) ; FR-030 (brouillon sans client aussi en ligne, quantité strictement positive).
- **À resserrer** : FR-011 (le professionnel **choisit son pays et son régime** et saisit ses identifiants, dont les types viennent du profil ; il ne saisit aucun taux) ; FR-012 (le réglage de la forme des numéros se limite à ce que le profil permet : question R5) ; FR-034 (les traitements proposés sont ceux du profil pour le régime de l'émetteur ; aucun pour un régime qui ne facture pas la taxe).
- **Exigences qui manquent, à écrire** : l'avertissement de non-certification avant l'émission d'une facture sur le profil du Niger, et la mention sur le document (question R1) ; l'avoir comme seule correction d'une facture émise (garantie G2), si aucune exigence ne le porte ; les prélèvements additionnels du profil (au Niger, trois actifs depuis le complément, les autres déclarés et inactifs tant que la question R4 est ouverte : voir le bloc suivant) ; la conservation des documents émis pendant la durée du profil, y compris après la fermeture du compte (G5, Q14) ; les totaux absents d'un brouillon tant qu'il n'est pas en ligne.

**Backlog (`03-epics-stories.md` v0.2)**

- **Sortent du lot « en attente du comptable »** : les 21 stories 2.2, 2.3, 3.4, 4.4 à 4.8, 5.1 à 5.5, 6.1, 6.3 à 6.7, 7.2, 7.3, et 6.2. Sortent aussi de l'attente d'un PO, par les défauts annoncés : 1.5 (Q9), 4.9 (Q16), 4.10 (O2). **Plus aucune story n'attend une réponse humaine pour être dimensionnée.**
- **À réécrire** : la « règle tenue partout » du backlog ; la story S0.2 (FIS1 redéfini) ; S0.11 (types monétaires) ; le tableau « Ce que chaque réponse du comptable débloque », périmé ; les critères des stories ci-dessus, qui ne décrivaient que « la structure prévue ».
- **À ajouter** : le travail de socle des profils et, au choix du Scrum Master, celui de l'émission (table du Sprint 0) ; une story d'avoir si aucune ne le porte ; l'avertissement de non-certification.
- **Ordre imposé par les dépendances** : types monétaires et profils (socle) → 2.2 (pays, régime, identifiants) → 4.4 à 4.6 (prix, taxe, totaux) → 4.7 (émission, numéro, instantané) → 5.x (document, remise) → 6.x (facture, avoir, paiements).
- **Ce qui reste hors de la fabrication** : l'adaptateur de raccordement au dispositif du Niger (pièce C1, question R2) ; l'ouverture à de vrais utilisateurs au Niger, qui est un arbitrage (pièces C1 à C3, validation par un comptable), pas une story.

## Ce que le complément change pour le PRD et le backlog

*Constats v0.5 pour le Product Manager et le Scrum Master ; l'Architecte ne modifie pas les livrables 01 à 03. Les valeurs sont dans l'ADR-016, point 10.*

**PRD : exigences touchées**

- **FR-011** (story 2.2) : le régime se choisit parmi ceux du profil (pour le Niger : ADR-016, point 10, P3) ; le professionnel fait ses **déclarations** (P5) ; identifiants de l'émetteur selon le profil (P5).
- **FR-023** (story 3.4) : identifiants et **qualités** du client selon le profil (P6) ; l'absence d'un identifiant peut changer un prélèvement (P9).
- **FR-033, FR-034** (stories 4.4, 4.5) : le traitement d'une ligne est un traitement du profil (P4) ; un régime à traitement imposé n'a aucun choix ; chaque ligne dit sa **nature d'opération** quand le profil en a besoin (P9).
- **FR-035** (story 4.6) : totaux en neuf étapes : prélèvements ajoutés au dû quand ils s'appliquent, total dû, **net à payer** quand une retenue du client s'applique ; **aucune taxe** sur le document d'un régime qui l'interdit (G8, critère `@security`).
- **FR-036, FR-040** (stories 4.7, 5.1) : identifiants de l'émetteur sur le devis et mentions par type de document, selon le profil (P5, P7) ; le devis est hors certification (P12).
- **FR-050, FR-052** (stories 6.1, 6.3) : avertissement de non-certification **pour tous les régimes** ; contrôle G8 à l'émission.
- **FR-053, FR-054** (stories 6.4, 6.5) : motif, référence de la facture d'origine et **plafond du cumul** selon le profil (P13) ; la pièce d'identité d'un particulier attend R9.
- **FR-055, FR-056** (stories 6.6, 6.7) : le paiement porte son **moyen** ; un **droit sur l'encaissement** peut naître du paiement, selon son moyen et son montant (P9), sans toucher la facture (question R4) ; l'état « payée » se juge sur le **net à payer attendu**.
- **FR-061, FR-062** (stories 7.2, 7.3) : les sommes en jeu se lisent sur le net à payer.
- **FR-005** (story 1.5) : la copie des données est **structurée** (portabilité, compl. 4.1, art. 76) ; format : ADR-018 (v0.6).
- **NF-13** : à réécrire. Les obligations de fond sont établies (formalité préalable, correspondant, notification de violation, transfert sous autorisation : ADR-016, point 12) ; le guichet reste inconnu (pièce C3).

**PRD : exigences à créer**

- **Facture d'acompte** : aucune exigence ne la porte ; ses mentions propres et sa reprise sur la facture finale attendent R8.
- **Registre des avoirs** (P13 ; ADR-016, point 10) : une lecture exportable des avoirs, avec motifs et identité du client.
- **Interdiction du forfait** (G8) : à écrire comme exigence de conformité, pas comme préférence d'affichage.
- **Prévenir les professionnels touchés par une violation de données**, dans le délai que fixe la part d'exploitation du profil (E1 ; ADR-016, points 3 et 10) : exigence non fonctionnelle.
- **Positionnement face à l'outil de l'administration** (ADR-016, section « Positionnement ») : question de produit (R10), qui peut changer l'ordre des épopées 5 et 6 ; au PO de la poser dans le PRD, pas à l'Architecte de la trancher.

**Backlog**

- **Story de socle « cœur homologable »** : la frontière des crates du cœur se pose avec S0.4 (découpage en crates) ; version et empreinte du cœur avec la story des profils ; le contrôle HOM1 en simple rapport avec S0.14. À numéroter et dimensionner par le Scrum Master.
- **Stories qui grossissent** : 2.2 (déclarations), 3.4 (qualités), 4.5 (groupes, nature de la ligne), 4.6 (précompte, net à payer, interdiction), 6.5 (plafond par groupe, motif), 6.6 (moyen de paiement, timbre), 6.7 (net à payer).
- **Stories à ajouter** : facture d'acompte ; registre des avoirs.
- **Ce qui ne change pas** : l'ordre imposé par les dépendances ; aucune story n'attend de réponse humaine pour être dimensionnée ; tant que le Niger n'est pas raccordé, la phase L livre comme avant (une seule cadence).

## Ce que la validation change pour le PRD et le backlog

*Constats v0.6 pour le Product Manager et le Scrum Master, après `07-validation.md` ; l'Architecte ne modifie pas les livrables 02 et 03. Plus aucun choix n'est laissé « à l'Architecte, avec la story ».*

**Product Manager (`02-prd.md` v0.3)**

- **NF-11** (part PM de B2) : elle contredit encore FR-009. Proposition de rédaction : « zéro modification d'un document émis, toujours ; zéro suppression avant l'échéance de conservation d'un compte fermé ; après, la seule voie est la tâche d'effacement, sous les conditions que la base vérifie » (ADR-017, point 4).
- **FR-009** : citer l'ADR-017 ; y porter les trois défauts réversibles (adresse gardée pour deux usages, R17 ; remise des documents au seul titulaire, à l'adresse gardée, R18 ; point de départ conservateur et comptes actifs, R19) ; la confirmation de la fermeture se fait par le mot de passe actuel.
- **FR-005** : « le format exact est un choix de l'Architecte » devient un renvoi à l'ADR-018.
- **FR-043** : le message **joint le fichier**, sans lien (ADR-012, amendement 2) ; le prestataire d'envoi voit le contenu du document : à dire dans les textes d'information. Ajouter le lien d'acceptation au message de remise d'un devis serait une décision de produit, additive.
- **NF-16** (avec P3 du rapport) : le délai est la valeur E1 de la part d'exploitation du profil (ADR-016, points 3 et 10) ; NF-16 et ses critères y renvoient au lieu d'écrire le nombre d'heures.

**Scrum Master (`03-epics-stories.md` v0.4)**

- **Critères que ces décisions contredisent, à réécrire** : S0.15, premier critère (« une valeur sans section source, ni confiance, ni date : refus ») devient « une valeur `source` sans source, confiance, nature ou date, ou une valeur `choix`, `defaut_du_socle` ou `produit` sans `decide_par` : refus » ; S0.19, premier critère (« modifier ou supprimer… directement en base : refusé ») devient « modifier : toujours refusé ; supprimer : refusé hors du seul chemin de l'ADR-017 » ; 8.2, critère « même forme que 1.5 » devient « format de l'ADR-018, `perimetre` documents conservés », plus la règle de remise.
- **S0.15** : écrire les fichiers de profil d'après la **correspondance du point 5** de l'ADR-016 (champs `origine`, `confiance`, `nature_source`, `reserve`, dates, `texte_du`, `decide_par`, `etat`, `propose`), vérifier que chaque cellule « État » a sa ligne ; ajouter **P14** (fuseau, refus de démarrer sur un nom inconnu). Taille à recompter. *v0.8 : la **part d'exploitation** (`profils/<code>.exploitation.toml`, E1, hors du cœur, son empreinte propre) n'est pas dans S0.15 : le Scrum Master en a fait la story **S0.21** (backlog v0.5), Sprint 13, juste avant 8.1, son premier usage.*
- **S0.19** : pose les déclencheurs des tables en ajout seul **dans leur forme finale** (ADR-017, point 4), la table `echeance_conservation` vide, les colonnes `emis_le` et `conservation_mois`, la règle « aucune clé étrangère vers une table effaçable », la date d'émission reçue de l'`Horloge` dans le fuseau P14 ; tests : refus pour un compte actif, dans les deux modes. Taille à recompter.
- **1.5** : format de l'ADR-018 (archive, `donnees.json`, schéma produit et comparé par `contrat`, manifeste) ; dépendance neuve `zip` ; retirer la note « choix de l'Architecte ».
- **1.6** : état « fermé », ressaisie du mot de passe, effacement table par table (ADR-017, point 2), déplacement de l'adresse vers l'adresse de contact, écriture des échéances.
- **1.7** : tâche `EffacerAEcheance`, **éteinte par défaut**, `journal_effacement`, preuve dans les deux modes ; retirer la note « choix de l'Architecte » ; **point irréversible (S6)** : l'allumer sur une instance à données réelles, arbitrage humain.
- **8.1** : lit E1 (le plus court des comptes touchés gouverne ; « non renseigné » est un cas, éprouvé sur la fixture) ; compte fermé prévenu à son adresse de contact ; dépend de 1.6 et, v0.8, de **S0.21**, qui pose E1. **8.2** : format de l'ADR-018, `perimetre` `"documents-conserves"` ; la commande **écrit l'archive pour l'exploitant** (critère « l'exploitant obtient » tenu) et **n'envoie aucun courriel** ; remise par défaut à la seule adresse de contact, que la commande affiche (ADR-017, point 7) ; `trace_extraction`.
- **5.4** : fichier joint, fabriqué par la tâche d'envoi depuis l'identifiant du document ; borne de taille ; `trace_remise` ; preuve par un transport de capture dans `integration` (ADR-010, amendement 3) ; retirer la note « choix de l'Architecte ». **5.5** `@edge` (S9) : « un nouveau lien, l'ancien cesse de valoir ».
- **4.8, 5.6** : la trace de réponse va dans `reponse_devis` (ajout seul). **4.9** : cas d'usage `AnnulerDevis`, transition `envoye` → `annule` (déjà conforme). **S4, 5.1** : le logo imprimé est figé dans `image_emise` à l'émission, cité par `image_document`.
- **Table de correspondance du Sprint 0** : la table « Sprint 0 » de ce document est alignée sur S0.15 à S0.21 (v0.6, puis v0.8 pour S0.21).

## Ce que le PRD v0.4 change pour le backlog

*Constats v0.7 pour le Product Manager et le Scrum Master ; l'Architecte ne modifie pas les livrables 02 et 03. Les sept exigences nouvelles n'ont plus aucun choix « à l'Architecte » en suspens.*

**Product Manager (`02-prd.md` v0.4)** — *v0.8, lu au PRD v0.4.1 (commit `0c0d953`) : écrits, les renvois de FR-045 et FR-063 aux ADR-019 et ADR-020, les deux phrases de FR-063 (exception `etat_paiement`, cellule vide), la lecture seule d'un client archivé (FR-027), les échanges du § 9bis. **Reste dû au PM** : FR-081, `@security`, « aucune monnaie **saisie** dans une prestation ; le service pose la monnaie du profil à côté d'un prix » (le texte du commit dit encore « aucune monnaie dans une prestation » ; le backlog v0.6, « En v0.6 », point 1, suit déjà l'architecture).* *v0.8.1 : **fait** par le PRD v0.5 (commit `abe68f1`, FR-081 `@security` : « aucune monnaie **saisie** … le service **pose** le code de la monnaie du profil à côté ») ; plus rien n'est dû au PM ici.*

- **FR-045** : « forme du lien, durée de validité, limites, page, révocation : à l'Architecte » devient un renvoi à l'**ADR-019** ; la durée est un défaut (30 jours après la création, renouvelable : **R20**) ; § 10, ligne « Lien d'une facture » : forme fixée (table `lien_document`, usage `consultation`).
- **FR-063** : « forme du fichier tableur : à l'Architecte » devient un renvoi à l'**ADR-020** (défaut **R21**). **Deux phrases à ajuster** : (1) la colonne `etat_paiement` (proposée par le PM) est déduite des paiements à la date de l'export, alors que `@security` dit « aucune donnée hors des instantanés » : écrire l'exception, ou retirer la colonne ; (2) le critère « ni zéro ni vide inventé » : dans un CSV, une valeur absente **est** une cellule vide ; écrire « une cellule vide, jamais zéro, et le `LISEZMOI.txt` le dit ».
- **FR-027** : un défaut de plus, à écrire comme proposition : **un client archivé est en lecture seule** jusqu'à ce qu'on le rétablisse. « À connaître » : la durée de garde d'une fiche archivée est un défaut (elle suit le compte), question **R22**.
- **FR-081** : préciser `@security` : « aucune monnaie **saisie** dans une prestation ; le service pose la monnaie du profil à côté d'un prix, comme sur un brouillon ». *Fait (PRD v0.5).*
- **§ 9bis** : les échanges des sept exigences sont nommés au « Contrat API » de ce document.

**Scrum Master (`03-epics-stories.md` v0.5)** — *fait par le backlog v0.6* (commits `036ec1b`, `76aaa4a`) : les sept stories existent, l'ADR-019 est suivie. **v0.8 : les tailles que proposait cette table sont retirées** ; l'estimation du Scrum Master fait foi (tailles, tours, sprints et dépendances : backlog v0.6). Ne restent ici que les couches, qui disent où vit chaque mécanisme.

| Exigence | Story (backlog v0.6) | Couches et mécanismes (cette architecture) |
|---|---|---|
| FR-025 chercher un client | **3.5** | A (`ChercherClients` : texte plié, au plus 50 ; texte vide : `ListerClients`), Ad (`nom_cle`, pliage, migration, tâche du serveur qui complète les clés existantes, échappement), C, F1, F2 (liste et choix du client d'un brouillon) |
| FR-026 créer un client depuis le brouillon | **3.6** | F1, F2 (panneau dans l'îlot du brouillon) ; aucun cas d'usage ni échange neuf |
| FR-081 prestations habituelles | **4.13** | D (`Prestation`), A (quatre cas d'usage, `AjouterPrestation`), Ad (table `prestation`, politique, PRO1, `designation_cle`), C, F1, F2 (« Mes prestations », ajout depuis un brouillon) |
| FR-027 retirer un client | **3.7** | D (fiche archivée, refus de rattacher), A (`RetirerClient`, `RetablirClient`), Ad (`archive_le`, suppression conditionnelle, lecture de `document_emis.client`, `RESTRICT`), C, F1, F2 (bouton, liste des archivés) |
| FR-080 refaire un devis | **4.12** | D (copie des lignes, contrôles, `AvertissementDeCopie`), A (`RefaireDevis` rejouable), Ad (lecture de l'instantané par l'interface du cœur), C, F1, F2 |
| FR-045 lien d'une facture | **5.7** | D (usage `consultation`, validité), A (`CreerLienConsultation`, `RetirerLienConsultation`, `LireEtatLien`, `ConsulterParLien`, `FichierParLien`), Ad (`lien_document` usage `consultation`, `fichiers_compte`, `fichiers_depuis`, `trace_remise`, routes publiques), C (réponse binaire), F1, F2 (îlot « consulter », boutons sur la fiche) |
| FR-063 export pour le comptable | **7.5** | D (période, `LigneDExport`, règle des cellules), A (`ExporterPeriode`), Ad (lecture en flux, CSV, archive de 1.5), C (`openapi/export-comptable.colonnes.json` comparé par `contrat`, réponse binaire), F1, F2 (page « Export pour le comptable ») |

**Écarts restants du côté du backlog v0.6** (v0.8 ; à reprendre par le Scrum Master, aucun ne change une taille) — *v0.8.1 : **tous faits** par le backlog v0.6.1 (commit `106bc8e`, « En v0.6.1 »), sans tour de plus ; gardés ici pour la trace.*

- **6.2** (critère v0.6 et étape Ad) **et 3.7** (« Hors de la story ») : « la clé étrangère **des lignes de facture** vers `client` » se lit « la clé étrangère de **l'en-tête `brouillon_facture`** vers `client` » ; les lignes (`ligne_brouillon_facture`) ne citent pas le client. 6.2 peut nommer ses deux tables.
- **1.6** : la liste des tables effacées dit « les lignes de facture de 6.2 » ; elle doit dire **`brouillon_facture` et `ligne_brouillon_facture`** (ADR-017 amendée, v0.8).
- **5.7**, critère v0.6 : « vingt fichiers déjà fabriqués par ce lien **dans les dernières 24 heures** » suppose une fenêtre glissante ; l'ADR-019 (amendée, v0.8) tient une **fenêtre fixe** de 24 heures ouverte au premier fichier (`fichiers_depuis`) : lire « dans la fenêtre de 24 heures en cours ». Ajouter en `@edge` : redemander le lien remet son compteur à zéro.
- **7.5**, `@edge` : ajouter « période de 366 jours, bornes comprises, sur une année bissextile : acceptée » (ADR-020, point 3, amendée en v0.8), en face du « 367 jours : refusée » de `@negative`.
- **S0.21** : rien ; son choix « fichier d'exploitation obligatoire » est repris par l'ADR-016 (amendement 3) et cesse d'être un choix sans source.

**Stories existantes touchées, sans changer de sens**

- **S0.19** : poser la colonne **`document_emis.client`** (identifiant du client à l'émission, sans clé étrangère), dans la forme finale ; un critère. *Fait (backlog v0.6 : L 8, inchangée).*
- **6.2** (Sprint 9) : la part « brouillon de facture » de FR-025, FR-026 et FR-081 (chercher le client, le créer depuis le brouillon, ajouter une prestation) ; critères à ajouter ; aucun tour de plus si 6.2 réutilise les cas d'usage et les écrans du brouillon de devis, comme ses étapes le disent. *Fait (backlog v0.6 : L 8, inchangée ; l'écart sur la clé du brouillon de facture, ci-dessus, est levé par le backlog v0.6.1).*
- **6.11** *(fait, backlog v0.6)* : « Hors de la story » disait encore que le lien d'une facture « n'a pas d'exigence au PRD v0.3 » ; il en a une (FR-045), sa story est 5.7. Même remarque pour la note « Défauts N6, N7, Q12 … sans exigence » et pour l'écart sur N10 que le Scrum Master a lui-même relevé dans la v0.5 (son point 6 sur l'ADR-019).
- **5.5** : nommer la table **`lien_document`**, avec la colonne `usage` (`acceptation` seulement à ce stade), **globale**, exception PRO1 avec sa raison, lecture par empreinte ajoutée aux accès énumérés de S0.9 ; aucun tour de plus. *Fait (backlog v0.6 : L 8, inchangée).*
- **1.6** : la fermeture efface aussi **`prestation`**, les liens des deux usages (`lien_document`) et les clients **archivés** (ADR-017 amendée) ; un critère. *Fait (backlog v0.6 : L 9, inchangée ; l'écart sur les tables du brouillon de facture, ci-dessus, est levé par le backlog v0.6.1).*
- **1.5** : `donnees.json` porte la section `prestations` et `archive_le` sur chaque client (ADR-018 amendée) ; un critère. *Fait (backlog v0.6 : M 7, inchangée).*
- **4.1, 4.2** : rien à faire maintenant ; le refus de rattacher un client archivé est porté par la story de FR-027.

## Couche 5 — IaC

- **Substrat** **[Décidé]** : conteneur (Docker) pour tous les gates ; le PO n'installe rien. Docker sert aux gates, pas à la production (loi des kits).
- **Cible de déploiement** : « pas encore demandée » au registre. Elle sera demandée une fois, avant la phase L. Ce document ne suppose aucun hébergeur ; il tient seulement compte des contraintes de l'hébergement **prouvé pour le kit** (K10), pour que ce chemin reste ouvert. Si la cible est un PostgreSQL mutualisé, le mode d'isolation change et les droits par table se perdent ; l'état par défaut des connexions est **fermé depuis S0.9** (V1-E28 ; Couche 3), reste l'injection (ADR-015, point 5, amendée ; question T12).
- **Contraintes ouvertes sur la cible : pièces C2 et C3** (06 § 9, § 11, § 17.1 ; compl. 4.1 à 4.3 ; non tranchées ici). Deux règles distinctes se superposent pour un hébergement hors du Niger (compl. 4.3) :
  - **conservation fiscale** : les documents comptables se conservent dix ans « en République du Niger » (code 2026, art. 801-1) et les sources du logiciel restent à la disposition de l'administration. Aucun texte lu ne dit si un serveur étranger accessible depuis le Niger y satisfait ;
  - **transfert de données personnelles** : vers un autre État, seulement si celui-ci assure un niveau de protection « suffisant », **avec l'autorisation préalable** de l'autorité et des mesures de chiffrement, disponibilité, confidentialité et intégrité (loi n° 2022-59, art. 62). L'autorité a été supprimée, le guichet n'est pas connu : l'autorisation ne peut pas être obtenue aujourd'hui. La règle ne vise que les personnes physiques (clients particuliers, entrepreneurs individuels, interlocuteurs).

  Ce que cela commande, sans choisir : (1) la question se pose au juriste **avant** de désigner une cible pour de vrais utilisateurs au Niger (T4, question R3), et peut aussi se poser par écrit à l'administration fiscale avec le dossier d'homologation (compl. 4.3, c ; question R2) ; (2) une cible de démonstration, à données fictives, n'est pas concernée ; (3) l'architecture garde les deux issues ouvertes : un programme, une base, aucune dépendance à un hébergeur ; les documents émis sont exportables en entier (instantanés et fichiers), ce qui permet la mesure qui satisfait la lecture la plus stricte, **une copie complète tenue au Niger** (export périodique remis à l'entreprise, ou hébergement local : compl. 4.3, b) ; (4) les sources sont dans un dépôt git, remises sur demande, ce qui ne demande rien à l'architecture ; (5) la durée de dix ans pèse sur la sauvegarde et sur la fermeture d'un compte (G5), quelle que soit la cible ; (6) si la cible est hors du Niger, le **chiffrement au repos** (T5) cesse d'être une option : l'art. 62 l'exige avant tout transfert ; (7) le Sénégal écrit la même exigence de lieu, plus précise (compl. 5) : la question n'est pas propre au Niger et la réponse d'architecture doit servir à plusieurs profils.
- **Ce que le projet porte** : les scripts de déploiement et de retour arrière du kit, la répétition locale (gate `deploiement`), la configuration par l'environnement, les migrations embarquées.
- **Configuration (v0.9, ce que le code a établi ; ADR-015, point 6, amendée)** : toute variable du programme et du harnais porte le **préfixe `DF_`** (E1) ; seules gardent leur nom `IP` et `PORT` (fournies par la plateforme de l'hébergeur) et `ALWAYSDATA_*` (scripts de déploiement). Variables du programme (`AGENTS.md` en tient la table, qui fait foi) : base `DF_DATABASE_URL` (ou `DF_DB_HOST`, `DF_DB_PORT`, `DF_DB_NAME`, `DF_DB_USER`, `DF_DB_PASSWORD`, **sans mot de passe par défaut**, E8), `DF_DB_TLS` (`exige` par défaut, `verifie` avec `DF_DB_CA`, `desactive` pour une base sur la même machine ; un `sslmode` écrit dans l'adresse est gardé quand `DF_DB_TLS` n'est pas posée, E21, E29), `DF_HTTP_HOST`, `DF_HTTP_PORT`, `DF_PUBLIC_DIR`, `DF_MIGRER`, **`DF_ADRESSE_PUBLIQUE`** (seule base des liens d'un courriel, jamais tirée d'une requête ; absente : l'inscription répond 503 ; mal formée : refus de démarrer, E49), `DF_ISOLATION` (`sans_role` par défaut, Couche 3), `DF_SMTP_HOTE` avec `DF_SMTP_PORT`, `DF_SMTP_TLS` (`starttls` par défaut ou `tls` ; `aucun` vers la machine même seulement, V1-E34), `DF_SMTP_UTILISATEUR`, `DF_SMTP_MOT_DE_PASSE`, `DF_SMTP_EXPEDITEUR`, `DF_COOKIE_SECURE` (`0` pour le harnais en clair seulement), les huit réglages de l'identité (`DF_SESSION_DUREE_S`, `DF_LIEN_CONFIRMATION_DUREE_S`, `DF_LIEN_MOT_DE_PASSE_DUREE_S`, `DF_INSCRIPTION_ESPACEMENT_S`, `DF_INSCRIPTION_ENVOIS_PAR_JOUR`, `DF_VERROU_ECHECS`, `DF_VERROU_INITIAL_S`, `DF_VERROU_MAX_S` ; S1V2-E9), et `DF_CHIFFREMENT` avec `DF_OPENBAO_*` (module de mesure, absent par défaut). Une valeur illisible fait refuser le démarrage (78) en nommant la variable, **jamais la valeur reçue**. Le catalogue des profils est validé avant la base et l'écoute (E32).
- **Déploiement (v0.9, E67)** : `deployer.sh`, `revenir.sh` et la répétition attendent que `/api/v1/sante` réponde « ok » (programme **et** base, S1V2-E7) ; le **smoke n'écrit rien** (aucun compte, aucune donnée, S1V2-E6) ; la répétition prend pour donnée témoin le compte en attente que laisse son inscription (E69).
- **Harnais (v0.9)** : conteneurs, volumes et images propres au projet (`devis-factures-postgres`, E6) ; **une base, un login et un volume de compilation par arbre de travail** (`devis_factures_app` au dépôt principal, `devis_factures_app_<empreinte du chemin>` ailleurs ; `harness/oublier-arbre.sh` les retire avec l'arbre ; E25, E33) ; le rôle `devis_factures_proprietaire` reste commun au cluster, sans login ni privilège, posé avant les migrations par le harnais. PostgreSQL du harnais en TLS pour tous les gates (E23).
- **Progression YAGNI** : pas de file de messages, pas de cache, pas de stockage d'objets, pas de second service. Un programme, une base. Chaque brique s'ajoute quand un besoin réel le demande.
- **Points irréversibles de cette couche**, qui remontent à un humain le moment venu : mapping branche → environnement (question T6), toute migration de schéma en production, passage à des données réelles ; ouverture à de vrais utilisateurs au Niger (pièces C1 à C3 du 06) ; une fois un profil raccordé, **livrer une nouvelle version du cœur homologable** (Couche 6) ; v0.6 : **allumer la tâche d'effacement à l'échéance** sur une instance qui porte de vraies données (ADR-017, point 6) ; appliquer un **raccourcissement** de la durée de conservation à des documents déjà conservés (ADR-017, point 5).

**Mapping ISO 27001 → mise en œuvre**

| Contrôle ISO 27001:2022 | Mise en œuvre dans le projet | Porté par |
|---|---|---|
| A.5.9 Inventaire des actifs | SBOM CycloneDX à chaque build ; section « Données et flux » | Application |
| A.5.15, A.8.3 Contrôle d'accès | Cloisonnement par propriétaire dans les ports et par politique en base ; **le login sans privilège du kit ne s'hérite pas de Carnet**, dans aucun de ses deux modes (ADR-015, point 5) ; aucune route d'administration | Application |
| A.5.17, A.8.5 Authentification | Argon2id, secrets de session gardés par empreinte, sessions révocables (30 jours glissants, défaut O9), verrouillage après échecs, adresse confirmée ; second facteur : écart accepté, réexamen au plus tard le 2027-05-18 (ADR-014) | Application |
| A.8.24 Cryptographie | TLS en transit partout, y compris vers la base ; empreintes des secrets ; chiffrement au repos : question T5 | Application + plateforme |
| A.8.9 Gestion de la configuration | Tout par l'environnement ; refus de démarrer sans configuration ; secrets hors du dépôt (gate secrets) | Application |
| A.8.8 Vulnérabilités techniques | Plan de gestion des vulnérabilités (`05-plan-vulnerabilites.md`) | Application |
| A.8.25 à A.8.29 Développement sûr | Cycle rouge/vert/bleu, quatre classes de tests, gates identiques en local et en CI | Application |
| A.8.32 Gestion des changements | Migrations tracées et réversibles ; arrêt du pilote avant toute migration en production ; retour arrière | Application + pilote |
| A.8.13 Sauvegardes, A.8.15 Journaux | Sauvegardes restaurables, journaux hors hôte | **Plateforme** (hébergeur à désigner) ; à référencer ici quand la cible sera connue |
| A.5.19 à A.5.22 Fournisseurs | Attestations de l'hébergeur et du prestataire d'envoi relues en gate review | Organisation |

## Couche 6 — CI/CD

- **Une seule suite de commandes**, la même en local et en CI : `bash harness/ci.sh` (DRY). Un gate = une commande, un code de sortie.
- **[Choix]** La suite complète tourne **en local avant chaque poussée** (crochet `pre-push`) ; le workflow complet en CI ne tourne que sur la branche principale, et un workflow court (plancher et `verify`) sur les autres. Raison : les minutes de CI sont comptées, la preuve locale est la même.
- **Jobs par couche** : plancher et `verify` → `contrat` → tests du domaine et de l'application → `integration` → `e2e` → `visuel` → `deploiement` ; rapports de jalon à part, non bloquants.
- **Preuves** : les rapports (SBOM, analyse des dépendances, secrets, SAST) nomment le commit, la date et la version de l'outil, et sont archivés à chaque gate review (`conformite.md` §2ter).
- **Protection de la branche principale** et mapping branche → environnement : question T6.
- **v0.9, ce que le code a établi** (S0.2, S0.14) : sur la forge, plancher **et** `verify` sur toute branche, suite complète sur la branche principale (E47) ; le crochet `pre-push` existe et joue la suite, **non installé** sur le poste (E43) ; **la part forge n'est pas prouvée** : rien n'est poussé, le workflow n'a jamais tourné (E45). Le détecteur de secrets (gitleaks) lit l'arbre hors `prototype/` **et tout l'historique, prototype compris** (E12 de B0a ; ADR-004, point 7, amendée). Un rapport porte la date et le numéro de son **commit** (E13). **Aucune analyse statique** (clippy, injections SQL) n'est encore dans les gates (E44) : le code doit revenir au plan (section « Ce que la fabrication a établi »).
- **Deux cadences, une fois un profil raccordé** (ADR-016, point 6 bis). Au Niger, toute nouvelle version du système homologué impose une nouvelle homologation (compl. 2.1). Le reste du service continue d'être livré dès que tout est vert ; le **cœur** n'est livré qu'avec une attestation, par lots (étude réglementaire : trois mois par version). **[Choix proposé] Contrôle HOM1** dans `verify` : il calcule l'empreinte du cœur (sources, profils embarqués, dépendances figées). Tant qu'aucun profil livré n'est raccordé, il **rapporte** les changements du cœur depuis la dernière étiquette (non bloquant : il mesure la cadence réelle du cœur). Dès qu'un profil livré est raccordé, le gate `deploiement` **refuse** un cœur dont l'empreinte n'est pas dans la liste des versions attestées, tenue au dépôt ; livrer un nouveau cœur devient un point d'arbitrage humain, comme une migration de schéma. Une seule version du cœur en production.
- **Correctifs de sécurité dans le cœur** : chacun coûte une homologation une fois raccordé. Le plan de gestion des vulnérabilités (`05-plan-vulnerabilites.md` v0.2, § 4) prévoit un délai propre au cœur et une atténuation hors du cœur en attendant ; d'où des dépendances du cœur minimales.

## Couche 7 — Monitoring & Sécurité

- **Observabilité, au plus simple** : une route de santé (programme et base) ; un journal structuré sur la sortie d'erreur, **sans donnée personnelle** (ni adresse électronique, ni corps de requête, ni jeton) ; le journal du site chez l'hébergeur. Prometheus, Loki et AlertManager supposent une plateforme que le projet n'a pas : ils ne sont pas posés (YAGNI) et seront reconsidérés avec la cible. v0.9 : santé `/api/v1/sante` ; journal par un intergiciel du projet, **une ligne par requête, motif de route seulement** (E24), sans bibliothèque de journalisation ; le journal structuré reste à faire avec la cible ; le démarrage nomme les profils validés, aucune valeur (E32).
- **Détection** : échecs de connexion et essais de code comptés en base ; refus 401, 403, 429 journalisés sans le sujet en clair.
- **Sauvegarde et disponibilité (NF-06, NF-07)** : dépendent de la cible. Proposition à valider avec elle : sauvegarde quotidienne restaurable, **restauration essayée avant d'ouvrir à de vrais utilisateurs**.
- **Violation de données** (compl. 4.1, loi n° 2022-59, art. 83 et 86) : pour les fiches clients, le service est sous-traitant du professionnel (lecture, question R11) et doit le prévenir **dans le délai E1** de la part d'exploitation du profil du compte (valeur et source : ADR-016, point 10 ; aucun délai n'est écrit dans le code). Ce que l'architecture tient pour cela : savoir **quels comptes** une violation touche (le cloisonnement par propriétaire et les journaux, sans donnée personnelle, le permettent) ; **prévenir chacun** par la file des courriels (un compte fermé à son adresse de contact, ADR-017) ; une procédure et un registre des violations, écrits au plan de gestion des vulnérabilités (§ 5, v0.2). Pour les comptes, dont il est responsable, la notification à l'autorité se fait « sans délai », vers un guichet inconnu (pièce C3).

**Plan de gestion des vulnérabilités** : livrable séparé, `docs/conception/05-plan-vulnerabilites.md` (le niveau Essential le demande).

## Contrat API (OpenAPI)

Matérialisé, pas décrit (ADR-007). Les quatre éléments de `foyer/skills/contrat-api.md` :

| Élément | Mécanisme retenu |
|---|---|
| 1. Annotation exhaustive à la source | Chaque route Actix et chaque DTO annotés avec **`utoipa`** (version figée par Carnet) ; un **catalogue de routes** refuse à la compilation une route sans annotation ; la spec `openapi/api.json` est **produite par un programme du dépôt**, jamais écrite à la main. Repris de Carnet |
| 2. Client généré | Types par `openapi-typescript`, appels par `openapi-fetch`, derrière un seul fichier d'accès réseau. Repris de Carnet ; le générateur maison du kit n'est pas repris |
| 3. Désérialisation stricte | `deny_unknown_fields` sur tout DTO d'entrée ; un champ inconnu est un refus, y compris un champ « propriétaire » |
| 4. Tests de contrat en CI | gate `contrat` repris de Carnet : spec et client régénérés et comparés ; **chaque code de réponse déclaré a un scénario joué** ; exemples conformes aux schémas. À réécrire : le scénario généré d'accès croisé (par propriétaire) |

**Échanges de la première tranche** (noms indicatifs ; la spec générée fera foi) :

| Domaine | Opérations |
|---|---|
| Identité | demander l'inscription · confirmer l'adresse et choisir son mot de passe · ouvrir, lire et fermer la session · demander puis choisir un nouveau mot de passe · changer son mot de passe |
| Entreprise | lire · enregistrer (avec version) |
| Clients | créer (identifiant fourni, rejouable) · lister · lire · modifier (avec version) |
| Devis | créer un brouillon (rejouable, avec ou sans client) · lister · lire · modifier (avec version ; dont rattacher un client) · supprimer |
| Suivi | lire l'accueil |
| Santé | état du service |

**Échanges qui arrivent avec le profil** (ADR-016 ; noms indicatifs) : lire le profil de son pays (monnaie et décimales, régimes et leurs interdictions, traitements de taxe, types d'identifiants, déclarations et qualités, types de documents offerts, natures d'opération, moyens de paiement, état du dispositif d'émission) · choisir son pays, son régime et ses déclarations · lire un brouillon avec ses montants calculés · émettre un devis ; puis facture, facture d'acompte, avoir (avec son motif), paiements (avec leur moyen) et registre des avoirs, avec leurs stories. Un document émis expose total dû et, s'il existe, net à payer attendu.

**Échanges du PRD v0.4** (v0.7 ; noms indicatifs, la spec générée fera foi)

| Domaine | Opérations | Exigence |
|---|---|---|
| Clients | lister, avec le choix courants ou archivés et un texte cherché facultatif (avec un texte : `ChercherClients`, au plus 50 résultats ; sans texte : `ListerClients`, la liste entière) · retirer (avec version ; réponse `supprime` ou `archive`) · rétablir (avec version) ; refus `client_archive` au rattachement d'un brouillon | FR-025, FR-027 |
| Devis | refaire un devis (identifiant du nouveau brouillon fourni, rejouable ; réponse : le brouillon et ses avertissements) · ajouter une prestation à un brouillon (avec version et quantité ; avertissements) | FR-080, FR-081 |
| Prestations | créer (identifiant fourni, rejouable) · lister (texte cherché facultatif) · modifier (avec version) · supprimer | FR-081 |
| Remise | créer ou remplacer le lien de consultation d'un document émis (la réponse porte l'adresse complète, **une seule fois**) · lire son état (existe, valable jusqu'au ; jamais le jeton) · le retirer ; **sans compte** : consulter par le lien (jeton dans le corps) · obtenir le fichier par le lien (jeton dans le corps ; réponse `application/pdf`) | FR-045 |
| Suivi | exporter une période (réponse `application/zip`, en pièce à enregistrer) ; la liste des colonnes est produite avec la spec (`openapi/export-comptable.colonnes.json`) et comparée par `contrat` | FR-063 |

FR-026 n'ajoute aucun échange (créer un client, puis modifier le brouillon).

**v0.9, fabriqué** : identité (inscription, confirmation, session ouverte, lue avec l'adresse du compte, fermée ; E59), santé, et `entreprise_lire` (200, 404) et `entreprise_enregistrer` (200, 400, 403, 404, **409 avec la version en ligne**, premier scénario vivant du 409), joués sur la base par le gate `contrat` (S1V2-E17). Le module de mesure du kit (`/api/personnes`) est **hors du contrat** (V1-E10) : voir « Ce que la fabrication a établi ».

Règles du contrat : toute route hors identité et santé exige une session ; le propriétaire ne figure dans aucune entrée ; une erreur porte un code stable et un message en français ; **un montant est un entier d'unités mineures, accompagné du code de sa monnaie et de son nombre de décimales** ; la spec ne contient aucune liste fermée de monnaies, de taux, de régimes ni de types d'identifiants (ils viennent du profil, lu par une opération du contrat) ; un total n'est jamais une entrée ; les ajouts sont additifs. La réponse de connexion porte un **champ d'état** à une seule valeur aujourd'hui : il garde la place du second facteur sans rupture future (ADR-014). **Version** : `/api/v1` ; retirer ou renommer un champ est une rupture, donc un point irréversible soumis à un humain.

## Glossaire DDD → mapping code

| Terme du PRD | Dans le code | Module |
|---|---|---|
| Professionnel connecté | `Contexte` | `identite` |
| Compte | `Compte`, `CompteId` | `identite`, `commun` |
| Compte fermé, adresse de contact, échéance de conservation, effacement (v0.6) | `EtatDuCompte::Ferme`, `AdresseDeContact`, `EcheanceDeConservation`, cas d'usage `FermerCompte`, tâche `EffacerAEcheance` | `identite` |
| Copie de ses données (v0.6) | `CopieDesDonnees` (ADR-018) | `identite` (lecture de tous les modules) |
| Devis envoyé, accepté, refusé, annulé, converti ; expiré (déduit) (v0.6) | `EtatDuDevis` (`Envoye`, `Accepte`, `Refuse`, `Annule`, `Converti`), cas d'usage `AnnulerDevis` ; « expiré » est une lecture | `devis` |
| Entreprise | `Entreprise` | `entreprise` |
| Client, fiche client | `FicheClient`, `TypeDeClient` | `clients` |
| Client archivé, retirer, rétablir (v0.7) | `FicheClient` dont `archive_le` est posé ; cas d'usage `RetirerClient` (issue `Supprime` ou `Archive`), `RetablirClient` | `clients` |
| Chercher un client (v0.7 ; nom aligné en v0.8) | cas d'usage `ChercherClients`, colonne `nom_cle` | `clients` |
| Brouillon de facture (v0.8, tables nommées) | tables `brouillon_facture`, `ligne_brouillon_facture` ; cas d'usage du brouillon de devis réutilisés (6.2) ; hors du cœur homologable, comme tout brouillon | `devis` |
| Prestation habituelle (v0.7) | `Prestation` | `prestations` |
| Refaire un devis (v0.7) | cas d'usage `RefaireDevis`, `AvertissementDeCopie` | `devis` |
| Lien d'une facture (v0.7) | `LienDocument` d'usage `Consultation` | `remise` |
| Export pour le comptable (v0.7) | cas d'usage `ExporterPeriode`, `LigneDExport` | `suivi` |
| Devis à l'état brouillon | `BrouillonDeDevis` | `devis` |
| Brouillon à rattacher (O1) | `BrouillonDeDevis` dont le client est absent | `devis` |
| Ligne | `LigneDeDevis`, `QuantiteExacte` | `devis`, `commun` |
| Brouillon hors connexion | Élément de la boîte d'envoi (front) ; côté service, un brouillon comme un autre | front |
| Version d'une donnée | `Version` | `commun` |
| Montant, monnaie, taux | `Montant`, `Monnaie`, `Taux` | `commun` |
| Profil d'un pays, régime, traitement de taxe, mention, prélèvement, interdiction, déclaration, qualité | `Profil`, `Regime`, `TraitementDeTaxe`, `Mention`, `Prelevement` (et sa `NatureDePrelevement`), `Interdiction`, `Declaration`, `Qualite` | `profil` |
| Émission, document émis, instantané, cœur homologable | `DocumentEmis`, `Instantane`, `EtatDEmission`, `VersionDuCoeur` | `emission` |
| Numéro | `Numero`, port `Numeroteur` | `numerotation` |
| Facture, facture d'acompte, avoir, registre des avoirs, paiement, net à payer, droit sur l'encaissement, état de paiement (déduit) | `Facture`, `FactureDAcompte`, `Avoir`, `RegistreDesAvoirs` (lecture), `Paiement`, `NetAPayer`, `DroitSurEncaissement`, `EtatDePaiement` | `facturation` |
| Lien d'acceptation, remise | `LienDocument` d'usage `Acceptation` (v0.7, table `lien_document`) ; autres types à créer avec les stories 5.x | `remise` |

## Stratégie de tests

Pyramide : beaucoup de tests du domaine (rapides, sans base), des tests d'application sur de faux adaptateurs en mémoire, des tests d'intégration sur PostgreSQL réel, peu de parcours de bout en bout. **Test-Driven Emergence** : chaque flux critique du PRD §9 est un scénario écrit en « Étant donné / Quand / Alors », rejoué par `e2e` et filmé par `doc-vivante` ; une seule source, deux harnais.

| Couche | Outil | Cible |
|---|---|---|
| Domaine | `cargo test`, y compris des tests par propriétés sur `QuantiteExacte`, `Montant`, la chaîne de calcul (jouée sur les deux profils, avec l'exemple officiel retenu pour le Niger, ADR-016, point 10, P2), le plafond des avoirs et les textes bornés | Tout invariant de constructeur a ses quatre classes ; chaque interdiction d'un profil a son cas `@security` (G8) |
| Application | `cargo test` + faux adaptateurs | Chaque cas d'usage, chaque erreur |
| Adaptateurs | gate `integration` (PostgreSQL réel) | Cloisonnement par appel direct du port et par la politique en base ; test de schéma PRO1 ; conflit de version ; créations rejouées ; verrouillage sous requêtes simultanées ; les deux modes d'isolation |
| Contrat | gate `contrat` | Les trois vérifications de l'élément 4 |
| Front | Playwright à 360 px | FC-1 à FC-5 ; réseau coupé puis rétabli ; deux comptes ; deux onglets pour le conflit |

## Classes de tests (4×N — hérité de `skills/cycle-dev.md`)

| Classe | BDD (Gherkin) | TDD (unitaire) | Ce que l'archétype stateful full-stack ajoute |
|---|---|---|---|
| `@happy` | Chemin nominal de chaque exigence | Constructeurs valides, cas d'usage nominal | Parcours E2E du flux critique |
| `@negative` | Entrées invalides, erreurs attendues | `Err` attendu, DTO refusés, champ inconnu refusé | Codes HTTP exacts ; message en français |
| `@edge` | Bornes : vide, très long, double appui, coupure pendant l'envoi | Concurrence, version périmée, création rejouée, propriétés | Base réelle ; réseau coupé ; deux appareils |
| `@security` | Accès croisé, texte piégé, essais répétés | Propriétaire jamais lu dans la requête ; même réponse pour « inconnu » et « à un autre » | CSP et XSS sur les îlots ; anti-falsification ; cookie ; boîte d'envoi d'un autre compte |

La story 1.4 (cloisonnement) est rejouée à **chaque nouvelle table** : le gate PRO1 refuse une table métier sans propriétaire ni politique, le gate `integration` porte un test d'accès croisé par dépôt, et un scénario d'accès croisé est généré pour chaque route qui porte un identifiant.

## Données et flux

*Répond à CyFun® 2025 ID.AM-07.1, ID.AM-03.2, ID.AM-03.3 et PR.DS-02.2 (identifiants seuls, `foyer/skills/conformite.md` §2bis).*

**Données stockées** (première tranche, puis ce qui viendra)

| Donnée | Classification | Personnelle | Où elle vit | Chiffrée au repos |
|---|---|---|---|---|
| Comptes : adresse électronique, empreinte du mot de passe (v0.9 : tables `compte`, `session`, `jeton_lien`, fabriquées par S0.8) | confidentiel | oui | base | Mot de passe : haché (Argon2id), jamais en clair. Adresse : non au niveau de l'application ; disque : dépend de l'hébergeur (T5) |
| **Compte en attente** (v0.9, 1.1, E52, E58) : l'adresse seule, aucun mot de passe | confidentiel | oui | base | Comme les comptes. **Durée** : effacé, avec ses messages, 24 heures après sa **dernière** demande sans confirmation (`DF_LIEN_CONFIRMATION_DUREE_S`). **Usage** : confirmer l'adresse, rien d'autre |
| **Compte fermé** (v0.6, ADR-017) : adresse de contact, date de fermeture ; plus d'empreinte de mot de passe | confidentiel | oui | base | Comme les comptes. **Durée** : jusqu'à l'effacement du dernier document conservé du compte ; compte sans document : effacé à la fermeture (défaut, question R17). **Usages** : prévenir d'une violation, remettre les documents conservés au titulaire, rien d'autre |
| Échéances de conservation, journal des effacements, traces d'extraction (v0.6) | interne | non (identifiants seuls) | base | Non. Échéances : effacées avec leur document ; journal et traces : **jamais effacés** (preuve) |
| Sessions, liens à usage unique, verrous | confidentiel | oui (liés à un compte) | base | Empreintes seules ; le secret clair n'est jamais gardé en base, **sauf dans le corps d'un courriel en attente d'envoi** |
| Identité de l'entreprise (v0.9 : table `entreprise`, fabriquée par 2.1 ; clé `compte_id`, une par compte ; nom, forme, activité, adresse, ville, téléphone, adresse électronique, version) | interne | oui si le professionnel exerce en son nom | base | Non au niveau de l'application (T5). Effacée avec le compte (cascade) |
| Fiches clients : nom, adresse, téléphone, adresse électronique, notes | **confidentiel** | **oui, de tiers qui n'ont pas de compte** | base | Non au niveau de l'application (T5) |
| Brouillons de devis : désignations, quantités, notes | confidentiel | possible (notes libres) | base ; **et l'appareil** tant qu'ils ne sont pas en ligne | Base : T5. Appareil : non (limite nommée plus haut) |
| **Fiches clients archivées** (v0.7, FR-027) | **confidentiel** | **oui, de tiers** | base | Comme les fiches courantes (T5). **Durée** : jusqu'à la fermeture du compte, ou jusqu'à ce qu'elles soient rétablies puis supprimées (défaut, question R22). Une fiche supprimée ne laisse rien hors des instantanés |
| **Prestations habituelles** (v0.7, FR-081) | interne | possible (désignation libre) | base | T5. Effacées à la fermeture |
| **Liens de consultation** (v0.7, ADR-019) | confidentiel | non (empreinte, compteur) | base | Empreinte seule ; le jeton clair n'est jamais gardé. Effacés au retrait, au remplacement et à la fermeture |
| **Export pour le comptable** (v0.7, ADR-020) | confidentiel | oui (noms des clients, montants) | **jamais gardé** : produit à la demande, servi, oublié | Sans objet ; HTTPS |
| Boîte d'envoi des courriels : destinataire, corps jusqu'à l'envoi, moment, résultat (v0.9 : table `courriel_sortant`, S0.10 ; sortes `confirmation` et `nouveau_mot_de_passe`, avec un lien ; **`compte_existant`**, « un compte existe déjà », **sans lien**, 1.1) | confidentiel tant que le corps y est | oui | base | Non ; le corps est effacé après l'envoi réussi (ADR-010) ; un message de plus de 3 jours ne part plus, il garde destinataire, moment et résultat |
| **Module de mesure du kit** (v0.9, foyer#28 ; table globale `personnes` : nom, adresse électronique, téléphone) | interne | **fictives seulement** | base, **seulement si `DF_CHIFFREMENT` est posée** (absente par défaut ; migrations à part, `database/mesure/`) | Selon la variante mesurée (clair, clé locale, OpenBao). **Non autorisé sur une instance en ligne** : doit sortir du programme livré |
| Journaux de l'application | interne | non (aucune donnée personnelle écrite) | sortie du programme, puis hébergeur | Plateforme |
| Documents émis, instantanés, paiements, liens et codes (avec leurs stories) ; v0.6 : traces de remise et de réponse, logo figé | confidentiel, financier | oui | base | À décider avec T5 (obligatoire si la cible est hors du Niger : art. 62). **Durée et lieu de conservation : profil du pays (P11) ; pièce C2 ouverte**. Compte actif : gardés tant qu'il est actif (défaut, R19). Compte fermé : effacés le lendemain de leur échéance, par la seule tâche d'effacement, si elle est allumée (ADR-017) ; les sauvegardes les gardent jusqu'à leur rotation (NF-07). Liens et codes : effacés à la fermeture |
| Copie des données (v0.6, ADR-018) | confidentiel | oui | **jamais gardée** par le service : produite à la demande, servie, oubliée | Sans objet ; le téléchargement passe par HTTPS |
| Déclarations de l'entreprise, qualités des clients (avec leurs stories) | interne | non | base | T5 |
| Copie de pièce d'identité d'un client particulier, exigée sur un avoir certifié au Niger (P13) | **confidentiel, personnelle, identifiant de portée générale** (compl. 4.1, art. 31) | oui | **non collectée** tant que le Niger n'est pas raccordé (question R9) | Si elle l'est un jour : chiffrée au niveau de l'application, durée propre (R9) |
| Jeton e-MCF du professionnel (quand un raccordement existera) | **secret** | non | base, jamais en clair dans un journal | Chiffré au niveau de l'application (le gabarit de Carnet existe, K11) |

**Flux internes**

| De → vers | Protocole | Données | Chiffré en transit | Autorisé par |
|---|---|---|---|---|
| Navigateur → application (pages et API) | HTTPS 443, même origine | Toutes les catégories | Oui ; HSTS (en-tête du kit) | ADR-005, ADR-008 |
| **Navigateur du client d'un professionnel, sans compte → page du lien et routes `/api/public/…`** (v0.6) | HTTPS 443, même origine | Le jeton du lien (dans le corps, jamais dans l'adresse), le code, la réponse ; en retour, l'instantané de **ce** devis | Oui | ADR-011 |
| **Navigateur du client d'un professionnel, sans compte → îlot « consulter » de la page du lien et routes `/api/public/…`** (v0.7) | HTTPS 443, même origine | Le jeton du lien (dans le corps) ; en retour, la vue de l'instantané de **cette** facture, facture d'acompte ou de cet avoir, le nombre d'avoirs, et son fichier PDF | Oui | ADR-019 |
| Application → PostgreSQL | Protocole PostgreSQL | Toutes | **Oui, exigé par défaut** (v0.9, S0.3 : `DF_DB_TLS=exige`, rustls ; `desactive` pour une base sur la même machine seulement). **Vérification du certificat** (`verifie`) : à trancher en vague L, après la sonde de l'autorité de l'hébergeur, avant de vraies données (E21) | ADR-006 |
| Application → OpenBao (moteur transit) | HTTP ou HTTPS selon `DF_OPENBAO_ADDR` (en clair vers l'OpenBao de développement du harnais, sur 127.0.0.1) | Champs de la table `personnes`, fictifs | Non garanti | **Aucun** : module de mesure du kit, monté seulement si `DF_CHIFFREMENT=openbao…` ; n'existe que dans le harnais ; doit sortir du programme livré (section « Ce que la fabrication a établi ») |
| Service worker ↔ boîte d'envoi (dans l'appareil) | Stockage du navigateur | Créations pas encore en ligne | Sans objet | ADR-009 |

**Flux externes**

| Tiers · juridiction | Sens | Protocole | Données | Chiffré | Autorisé par |
|---|---|---|---|---|---|
| Hébergeur de l'application et de la base · **à désigner** (Q11 ; contrainte ouverte : pièce C2, Couche 5) | entrant et sortant | HTTPS, SSH pour le déploiement | Toutes | Oui | Cible de déploiement du registre, quand elle sera donnée |
| Prestataire d'envoi de courriels · **à désigner** (T3) | sortant | SMTP avec TLS exigé (v0.9 : `DF_SMTP_TLS` `starttls` ou `tls`, sinon refus de démarrer ; poignée de main avec un vrai serveur jouée par aucun gate, V1-E34) | Adresse du destinataire, nom de l'entreprise, texte du message ; le code du lien ; v0.6 : **le fichier du document remis, en pièce jointe** (montants, identité du client : 5.4, ADR-012) ; les avertissements de violation (8.1) | Oui | ADR-010, ADR-012, ADR-017 |
| Forge du code (GitHub, dépôt privé) | sortant | HTTPS, SSH | Code, rapports de gates. **Aucune donnée d'utilisateur** | Oui | Registre |

Aucun autre flux : pas de mesure d'audience, pas de police ni de script chargés depuis un autre site (la CSP l'interdit), pas d'API d'IA dans le produit. **Aucun flux vers un dispositif d'émission certifiée** : le profil du Niger est « requis, non raccordé ». Un raccordement par la voie en ligne ajoutera ici la ligne « module de contrôle en ligne e-MCF de l'administration fiscale du Niger · sortant · HTTPS · contenu de chaque facture, facture d'acompte et avoir, jeton du professionnel », après homologation (compl. 2.1 ; interface non lue). **Un flux absent de ces tables est un flux non autorisé** ; en ajouter un modifie cette section dans la même proposition de changement.

Lecture attendue : si le prestataire d'envoi est compromis, sortent les adresses des destinataires, le texte des messages **et les documents remis par courriel** (v0.6 : fichiers joints), pas la base. Si l'hébergeur est compromis, tout sort, sauf les mots de passe (hachés) et les jetons (empreintes). v0.7 : si **un lien de consultation fuit**, sort **ce seul document** (sa vue et son fichier), jusqu'au retrait, au remplacement ou à l'échéance du lien ; rien d'autre du compte (ADR-019, point 4).

## API · Sécurité & protection des données

**Identité** (ADR-005 amendée : mécanisme de Carnet, réduit, plus l'inscription libre) :

- Session par **cookie** `HttpOnly`, `Secure`, `SameSite=Strict` ; **anti-falsification par double soumission** sur toute écriture ; aucune écriture par GET. Pas de jeton gardé par l'écran dans un stockage lisible par un script.
- Secrets de session et de lien : 32 octets tirés au hasard ; seule leur empreinte SHA-256 est en base ; révocation immédiate. Pas de JWT.
- Mots de passe : **Argon2id** (bibliothèque `argon2`, version et paramètres de Carnet), 12 à 128 caractères (règle de Carnet), vérification factice quand le compte n'existe pas.
- Toute réponse d'échec est identique. **Verrouillage du compte** après 5 échecs, de plus en plus long, **en base**.
- **Inscription libre, adresse confirmée avant d'entrer** (O3) : adresse, puis lien à usage unique, puis choix du mot de passe. Neuf : Carnet n'a que des comptes invités.
- **Durée de session** : **30 jours glissants, révocable** (défaut annoncé au registre, O9 : le professionnel travaille sur le terrain et hors réseau ; la v0.3 tenait les 12 heures de Carnet). **[Choix]** l'échéance est repoussée à l'usage, y compris par une lecture, **au plus une fois par heure** et par session (v0.9 : ce que le code fait, V1-E24 ; ou le 720ᵉ de la durée si elle est réglée courte, S1V2-E11 ; la v0.8.1 écrivait « une fois par jour ») ; c'est une écriture de la ligne de session, pas d'une donnée. **Conséquence nommée** : sans second facteur, une session longue sur un téléphone prêté ou perdu expose davantage ; la mesure « sessions courtes » de l'ADR-014 s'affaiblit. Restent la révocation immédiate, la fermeture des autres sessions au changement de mot de passe (défaut du registre) et le verrouillage du compte.
- **Second facteur** : absent en première version, **écart accepté** par Gilles Maury ; réexamen proposé au passage à des données réelles et au plus tard le 2027-05-18 ; la place est gardée (ADR-014).

**Deux conditions avant des données réelles** (ADR-015)

- **Relecture externe** de l'authentification et du cloisonnement : Carnet n'en a pas eu, et la variante portée est réduite et étendue (question T11).
- **État par défaut des connexions à la base** : chez Carnet, une requête qui oublie la transaction du propriétaire voit tout, **dans ses deux modes d'isolation** (lu dans son ADR-023). À fermer avant des données réelles, quelle que soit la cible ; la cible décide seulement si les droits par table reviennent (question T12). **v0.9 : fermé** par S0.9 dans les deux modes (accès de plateforme à motifs énumérés, Couche 3) ; reste l'injection SQL dans une transaction, à soumettre à T11.
- **Limite par adresse réseau des routes ouvertes (v0.9)** : **non construite** (V1-E23, E51) ; le premier rideau, en base, est en place (verrou par compte, garde-fou d'envoi par adresse). Elle dépend du frontal de la cible et vivrait en mémoire : **reportée à la cible (T4), avant la première instance en ligne où l'on s'inscrit** (ADR-005 amendée).

**Cloisonnement** : deux barrières. Dans le code : le propriétaire en premier argument de chaque opération d'un port, jamais lu dans la requête. Dans la base, **reprise de Carnet** : politique de sécurité par ligne forcée sur chaque table métier, transaction qui pose le compte. Clé étrangère composée ; même 404 pour « n'existe pas » et « à un autre ». La première version de ce document écartait la sécurité par ligne parce qu'elle était à construire ; elle vient avec le gabarit.

**Navigateur** : CSP par empreintes, posée dans chaque page par Astro, **telle que Carnet la fait** (le « point à prouver au Sprint 0 » de la première version est levé) ; aucun script ni style venu d'un autre site ; Svelte échappe les textes par défaut, et l'insertion de HTML brut est interdite par `verify`. L'interdiction d'affichage dans un cadre et les autres en-têtes sont posés par le serveur (repris du kit).

**Surfaces ouvertes sans compte (v0.7)** : deux, et deux seulement : le lien d'acceptation d'un devis (ADR-011) et le lien de consultation d'une facture, d'une facture d'acompte ou d'un avoir (ADR-019). Mêmes règles pour les deux : jeton après le `#`, empreinte seule, réponse identique pour tout lien qui ne vaut pas, aucun identifiant interne renvoyé, `no-store`, `noindex`, limite d'adresse réseau en second rideau. En plus pour la consultation : un compteur de fichiers fabriqués par lien, en base, contre l'épuisement du service par le rendu. Une troisième surface serait une décision d'architecture, pas une story. v0.9 : les routes du module de mesure du kit (`/api/personnes`, `/api/mesure/compteurs`, sans session, montées si `DF_CHIFFREMENT` est posée) **ne sont pas** une surface autorisée : elles sortent du programme livré.

**Fichiers produits pour un autre logiciel (v0.7)** : l'export pour le comptable neutralise l'**injection de formule** (tout texte saisi qui commence par `=`, `+`, `-`, `@`, une tabulation ou un retour chariot est précédé d'une apostrophe ; ADR-020). La recherche échappe `%`, `_` et `\` dans le texte cherché, et le passe en paramètre de requête, jamais concaténé.

**Logo (FR-010)** : seul dépôt de fichier de la première tranche. Types d'image fermés, image ré-encodée et métadonnées retirées (repris de `adaptateurs/src/{image,logo}.rs` de Carnet), taille bornée, gardé en base, resservi par une route authentifiée avec un type fixe. Proposé comme sous-story à part (S4).

**Protection des données personnelles (NF-13)** : le 06 (§ 11 ; pièce C3, § 17.1) établit que l'autorité nigérienne de protection des données a été supprimée en juin 2026 et que le guichet actuel n'est pas connu : **aucune formalité ne peut être dite accomplie**, et ce document n'en affirme aucune. Le complément (compl. 4.1) établit désormais les obligations de fond de la loi n° 2022-59, sous réserve des ordonnances de 2024 et 2026 non lues : formalité préalable (art. 29 à 36), autorisation pour un identifiant de portée générale dont le numéro de téléphone (art. 31), correspondant à la protection des données (art. 79-80), notification des violations (sous-traitant vers responsable, art. 86 ; délai : E1, ADR-016, point 10), transfert vers un autre État sous autorisation et protection « suffisante » (art. 62), registre des opérations (art. 64), droits des personnes dont la portabilité (art. 68 à 76). Elles atteignent un éditeur étranger qui vise des personnes établies au Niger (art. 4). Ce qu'elles imposent à l'architecture est à l'ADR-016, point 12, et dans les Couches 5 et 7 ; la section « Données et flux » ci-dessus est la matière du dossier de formalité (art. 30). Le lieu de conservation reste ouvert (Q11, pièce C2). Ce que l'architecture tient déjà, quelle que soit la réponse : minimisation (on ne garde que ce que les écrans demandent ; téléphone du client facultatif ; ni adresse IP ni empreinte d'appareil en base), aucun tiers hors de la table des flux, mots de passe et jetons jamais en clair, journaux sans donnée personnelle. Défauts du registre : fermeture d'un compte (Q14 : les documents émis sont gardés pendant la durée de conservation du profil, puis effacés ; c'est la garantie G5 ; mécanisme : **ADR-017**), copie de ses données (Q9 : téléchargement, **dans un format structuré** pour la portabilité ; format : **ADR-018**). Ce qui attend : chiffrement au repos (T5), mentions d'information, désignation du correspondant et rôle du service (R11).

**Décision automatisée** : aucune. Le service ne décide rien à la place du professionnel ni du client.

## Écarts entre le PRD et ce que le kit sait faire

| Ce que le PRD demande | Kit | Carnet | Réponse de l'architecture |
|---|---|---|---|
| Comptes, sessions, mot de passe oublié (FR-001 à FR-003) | Absent (K1) | Sessions et mot de passe oublié ; **pas d'inscription libre** | ADR-005 ; portage, plus l'inscription confirmée |
| Chacun ne voit que ses données (FR-004, NF-04) | Absent (K1) | Isolation par établissement | ADR-015 point 4 ; transposée au propriétaire ; gates PRO1 et `integration` |
| Contrat renvoyé à l'Architecte (PRD §9bis) | Partiel (K3) | Couvert | ADR-007 ; portage |
| Une quinzaine d'écrans sur téléphone (PRD §8) | Une page, un îlot (K2) | Gabarit pour poste de travail | ADR-008 ; navigation de téléphone à construire |
| Brouillon et fiche client sans réseau (FR-032, N1, O1) | Absent (K9) | Absent | ADR-009 ; à construire |
| Choix entre deux versions (N2) | Absent ; pas de 409 (K4) | 409 et version sur deux agrégats | ADR-009 ; à généraliser |
| Messages électroniques (FR-003, puis FR-043) | Absent (K9) | Boîte d'envoi | ADR-010 ; portage adapté |
| Lien avec code (FR-044, N3) | Absent | Liens à usage unique (pas de code court) | ADR-011 ; avec l'émission d'un devis |
| Document présentable, fichier, impression (FR-040 à FR-042) | Absent (K9) | Générateur PDF, sous exceptions d'audit | ADR-012 ; contre le profil ; T13 |
| Logo (FR-010) | Pas de dépôt de fichier (K9) | Traitement d'image | Sous-story S4 |
| Niveau Essential (NF-05) | En-têtes seulement (K5, K6, K7) | CSP, verrouillage, SBOM en CI ; ni TLS vers la base ni en-têtes du serveur | En-têtes du kit, TLS vers la base à construire, plan de vulnérabilités |
| Réseau lent, sobriété (NF-02, NF-08) | Pas de compression, pas de cache d'appareil | Compression compilée, non branchée | Compression, service worker, seuils proposés |
| Sauvegarde, disponibilité (NF-06, NF-07) | Dépend de l'hébergeur | Dépend de l'hébergeur | À fixer avec la cible |
| Quantité à virgule (FR-030) | Sans objet | Sans objet (ses quantités et ses sommes ne sont pas reprises) | `QuantiteExacte`, jamais de flottant |
| Montants, taxe, totaux, numéros, mentions, factures, paiements (FR-011, FR-012, FR-023, FR-033 à FR-037, FR-050 à FR-056) | Absent | Des modules à sommes, **non repris** (ADR-015, point 3) | ADR-016 : socle et profils ; **neuf** |

## Ce que cela change pour les stories

*Constats pour le Scrum Master ; l'Architecte ne modifie pas `03-epics-stories.md`. Section refaite le 2026-11-18 après les réponses T1, O1, O3 et T2 ; elle décrit la première tranche et le socle. Ce que le mandat y ajoute est à la section « Ce que le mandat change pour le PRD et le backlog ».*

**Étiquettes**

- **Périmé par le mandat** : les étiquettes `[ATTEND COMPTABLE]` et `[ATTEND PO]` tombent, et le décompte « 12 fabricables, 21 en attente du comptable » ne vaut plus. Les 12 stories ci-dessous restent la première tranche ; les autres deviennent fabricables contre le profil.

**Les stories de la première tranche**

| Story | Ce qui change depuis les réponses | D'où vient le socle |
|---|---|---|
| 1.1 Créer son compte | **Critères à réécrire** (O3) : adresse, lien reçu, choix du mot de passe, accueil. La réponse ne dit jamais si l'adresse a déjà un compte. Absorbe l'ancienne S3 | Neuf, sur le modèle de l'activation d'un compte invité de Carnet |
| 1.2 Se connecter, se déconnecter | Verrouillage après 5 échecs ; session de 30 jours glissants (défaut O9) | Porté de Carnet |
| 1.3 Mot de passe oublié | Lien d'une heure ; lève le verrou | Porté de Carnet |
| 1.4 Cloisonnement | Part du socle, puis rejouée à chaque table (PRO1, test croisé) | Transposé de Carnet ; test croisé neuf |
| 2.1 Identité de l'entreprise | Porte une version (N2). Logo à part (S4) | Motif de version de Carnet |
| 3.1 Ajouter un client | En ligne ; création rejouable | Neuf |
| 3.2 Retrouver un client | Inchangée | Neuf |
| 3.3 Modifier un client | Cas « modifié à deux endroits » (N2) | Neuf |
| 4.1 Préparer un brouillon | En ligne, avec ou sans client (défaut O10) | Neuf |
| 4.2 Reprendre un brouillon | Cas « modifié à deux endroits » ; **rattacher un client** si S5 n'est pas retenue comme story | Neuf |
| 4.3 Brouillon sans connexion | **Critères à réécrire** (O1) : sans client ; premier critère et périmètre dépassés | Neuf (Carnet n'a rien) |
| 7.1 Accueil | Montre les brouillons « à rattacher » | Neuf |

**Stories proposées**

- **S1 — Choisir entre deux versions** (N2) : l'écran qui montre les deux versions d'une fiche, d'un brouillon ou de l'identité, et applique le choix. Transversale à 2.1, 3.3, 4.2. Inchangée.
- **S2 — Créer une fiche client sans connexion** (N1) : même boîte d'envoi que 4.3. **Plus simple qu'avant** : plus de lien avec un brouillon, plus d'ordre de rejeu.
- **S3 — Confirmer son adresse** : **retirée**, elle est dans 1.1 depuis O3.
- **S4 — Logo de l'entreprise** : détaché de 2.1, peut attendre le premier document présentable. **Moins coûteuse** : le traitement d'image vient de Carnet.
- **S5 — Rattacher un client à un brouillon qui n'en a pas** (O1, nouvelle) : liste des brouillons « à rattacher », choix du client, enregistrement. Peut aussi n'être qu'un critère de 4.2 : au Scrum Master de choisir.

**Sprint 0 (socle), redimensionné**

Avant : un grand poste **à concevoir et à construire** (identité et cloisonnement, estimé de taille L par foyer#32). Après : **aucun poste de taille L** dans le socle. Le Scrum Master l'a découpé en stories S0.1 à S0.21, dans l'ordre de fabrication (`03-epics-stories.md` v0.4, puis v0.5 pour S0.21 ; S0.19 et S0.20 se fabriquent au Sprint 6, juste avant 4.7 ; S0.21 au Sprint 13, juste avant 8.1) ; **ses identifiants et son estimation font foi**, cette table ne fait que dire d'où vient chaque pièce (v0.6 : alignée sur S0.15 à S0.20, correction A3 ; v0.8 : S0.21 ajoutée, E1 retirée de S0.15).

**Préalable de S0.1 : le rangement du prototype** (ADR-004 : étiquette git, déplacement dans `prototype/`, kit à la racine). Le mandat le permet **en local**, puisqu'il est réversible ; l'accord du porteur du projet devient la condition de la **poussée** vers son dépôt, plus celle du travail. Plus aucune décision humaine ne retient le socle.

| Story du socle | Contenu d'architecture | D'où vient la pièce |
|---|---|---|
| S0.1 | Kit instancié, renommé, vert à froid ; second adaptateur de persistance retiré (ADR-006) | Kit |
| S0.2 | Plancher : SBOM, détection de secrets obligatoire (le gate FIS1 redéfini est sorti en S0.18, backlog v0.4) | Kit, Carnet (CI) |
| S0.3 | TLS vers la base, compression, journal sans donnée personnelle ; en-têtes du kit gardés | **Neuf** (ni le kit ni Carnet n'ont le TLS) |
| S0.4 | Découpage en crates `domaine/`, `application/`, `adaptateurs/`, `http/` ; v0.5 : plus les crates du cœur homologable, vides au départ, et la règle de dépendance (le cœur ne dépend de rien) vérifiée par `verify` ; v0.9 : noms réels `coeur`, `coeur-adaptateurs`, paquet `df-http` (Couche 1) | Motif de Carnet, sans code repris ; frontière du cœur **neuve** |
| S0.5 | Enveloppe d'erreur unique, route de santé ; **fichier d'avis** posé ici (ADR-015) | Portage |
| S0.6 | Contrat généré, client généré, gate `contrat` (ADR-007) | Portage |
| S0.7 | Pages Astro, gabarit, CSP ; navigation de téléphone à 360 px (ADR-008) | Portage, navigation **neuve** |
| S0.8 | Identité réduite : session, anti-falsification, mot de passe, liens, verrou (ADR-005) | Portage et réduction |
| S0.9 | Isolation par propriétaire : politique en base, transaction, gate PRO1, deux modes ; test croisé par route (ADR-015) | Transposition, test **neuf** |
| S0.10 | Boîte d'envoi des courriels (ADR-010) | Portage adapté |
| S0.11 | Briques du domaine : identifiants, version, textes bornés, `QuantiteExacte` ; **à étendre** : `Monnaie`, `Montant`, `Taux` (ADR-016) | **Neuf** |
| S0.12 | Versions sur chaque donnée, 409 avec la version en ligne, créations rejouables (ADR-009) | **Neuf** |
| S0.13 | Harnais : `e2e` dans un navigateur, deux comptes, coupure du réseau, goldens à 360 px, doc vivante ; en conteneur | Adaptation, part **neuve** |
| S0.14 | Mêmes gates en local et en CI, dossier de preuves ; gate `deploiement` du kit | Kit et Carnet |
| S0.15 (Sprint 0) | Module `profil` dans le cœur, port `CatalogueProfils`, lecture et validation de `profils/<code>.toml` au démarrage et dans `verify` ; profil du Niger ; fixture France ; v0.6 : forme d'une valeur et correspondance « État » → confiance (ADR-016, point 5, amendement 2), **P14 fuseau**. La part d'exploitation (E1) n'y est pas : S0.21 | **Neuf** |
| S0.16 (Sprint 0) | Chaîne de calcul du socle en neuf étapes, défaut d'arrondi tracé, suite commune jouée sur les deux profils (FIS1 par le comportement) | **Neuf** |
| S0.17 (Sprint 0) | Version, journal et empreinte du **cœur homologable**, contrôle HOM1 en simple rapport (ADR-016, point 6 bis) ; la frontière des crates du cœur est dans S0.4 | **Neuf** |
| S0.18 (Sprint 0) | Garde FIS1, contrôles lexical et structurel (sortie de S0.2) | **Neuf** |
| S0.19 (Sprint 6, juste avant 4.7) | Module `emission` : table des documents émis en ajout seul, instantané, `Numeroteur`, états d'émission dont les deux temps ; v0.6 : **déclencheurs dans leur forme finale** (modification toujours refusée, suppression par le seul chemin de l'ADR-017), `echeance_conservation` vide, colonnes `emis_le` et `conservation_mois`, aucune clé étrangère vers une table effaçable | **Neuf** |
| S0.20 (Sprint 6) | Contrôle des interdictions avant de sceller (G8) | **Neuf** |
| S0.21 (Sprint 13, juste avant 8.1) | **Part d'exploitation du profil** (v0.8 dans cette table) : `profils/<code>.exploitation.toml`, **obligatoire**, hors du cœur, son empreinte propre, port de lecture et adaptateur hors du cœur ; un paramètre, **E1** (délai d'avertissement d'une violation) ; même forme de valeur et même validation que le profil ; lexique FIS1 étendu au fichier (ADR-016, points 3 et 5, amendements 2 et 3) | **Neuf** |
| 1.1 (hors socle) | Inscription libre confirmée et ses garde-fous : le poste « neuf » que la version 0.2 de ce document comptait dans le socle | **Neuf** |

**Sur l'écart d'estimation** (le Scrum Master compte 9,75 jours, la lecture de l'Architecte était d'environ 7) : l'écart paraît fondé. Il vient de pièces que la table précédente regroupait ou ne comptait pas à part (erreurs et santé, briques du domaine, liaison chiffrée et journal, CI) et de la preuve par les quatre classes de tests, portée par chaque story ; l'Architecte ne réécrit pas cette estimation. **Le mandat a ajouté au socle** S0.15 à S0.20 (anciennes lignes « proposées »), puis la validation S0.21 ; l'Architecte ne les estime pas. v0.6 : S0.15 et S0.19 grossissent (section « Ce que la validation change pour le PRD et le backlog ») ; le Scrum Master a sorti E1 de S0.15 en S0.21 pour que S0.15 reste M au Sprint 0 (v0.8 : alignée).

Hors Sprint 0 : le service worker et la boîte d'envoi sur l'appareil (avec 4.3), le second facteur (ADR-014), le PDF (ADR-012), le logo (S4).

**Ce que le portage ne dispense pas** : chaque pièce portée arrive avec ses tests, et une pièce réduite se reprouve par ses quatre classes. Le gain est sur la conception et sur les erreurs déjà faites ailleurs, pas sur la preuve.

## Ce que la fabrication a établi (v0.9)

*Les rôles de fabrication ne modifient pas la conception : ils écrivent leurs écarts dans `docs/pilotage/` (préfixes E, V1-E, V2-E, S1V2-E). Cette section reprend ceux qui touchent la conception, à la tête `e065edd` de `foyer/fabrication` ; ceux qui ne touchent que le harnais, les tests, les goldens ou le « rouge d'abord » restent au pilotage. Classement : **aligné** (le code tient ce que dit la conception) ; **reporté** (le code a tranché ce que la conception laissait ouvert ; c'est écrit à la place indiquée) ; **ADR amendée** (une ligne datée du 2026-11-19 dans la fiche) ; **le code doit revenir** (la décision tient, le code s'en écarte).*

| Écarts | Ce que le code a établi | Classement | Écrit où |
|---|---|---|---|
| E1 | Préfixe `DF_` (sauf `IP`, `PORT`, `ALWAYSDATA_*`) | ADR-015 amendée (point 6) | Couche 5, « Configuration » |
| E15, E16, V2-E3, V2-E8 | Crates `coeur`, `coeur-adaptateurs` ; paquet `df-http` (dossier `http/`) ; `Version` dans `domaine` ; cœur sans aucune dépendance | ADR-015 amendée (point 6) ; reporté | Couche 1, « Noms réels » |
| E17, E40, **S1V2-E12** | `domaine` sans aucune dépendance ; `IdentifiantDeCreation` et le texte borné de l'entreprise réécrits dans `domaine` | **Le code doit revenir** (ADR-016, point 6 bis, inchangée) | Décision E12 ci-dessous |
| V1-E28, V1-E29, V1-E30, E48 | Isolation **fermée par défaut**, accès de plateforme à trois motifs énumérés ; `sans_role` par défaut ; rôle du propriétaire hors migration | ADR-015 amendée (point 5) ; T12 avance | Couche 3, « Isolation en base » |
| E39, E46 | `client` : clé `(compte_id, id)` ; `entreprise` : clé `compte_id` | Reporté ; étendu par l'Architecte à `devis`, `brouillon_facture`, `prestation` | Couche 3, modèle de données |
| V1-E46, E58, S1V2-E21 | Tables de l'identité, compte en attente, message « compte existant », table `entreprise` | Reporté | « Données et flux » |
| E2, E67, S1V2-E1 à E8 | Domaine d'exemple retiré (migration 0050) ; `/` → 302 `/app/` ; smoke sans écriture ; la santé fait foi au déploiement | Reporté | Couche 3, Couche 5 |
| E25, E33, V1-E32, V2-E31 | Une base, un login et un volume de compilation par arbre de travail | Reporté | Couche 5, « Harnais » |
| E68, S1V2-E9 à E11 | Durées et plafonds de l'identité : d'abord en constantes (E68), puis huit réglages `DF_…` | **Code revenu** à l'ADR-005 (amendement 2), sans amendement ; limite : textes d'écran fixes | Couche 2 |
| V1-E24, S1V2-E11 | Session repoussée au plus une fois par heure | ADR-005 amendée ; corrigé ici (« une fois par jour ») | « API · Sécurité » |
| V1-E23, E51 | Limite par adresse réseau des routes ouvertes non construite | ADR-005 amendée : reportée à la cible (T4) | « API · Sécurité » |
| E12 (B0a) | gitleaks lit tout l'historique, prototype compris | ADR-004 amendée (point 7) | Couche 6 |
| V2-E14 | `jiff-tzdb` 0.1.10 embarque la tzdata **2026f** (l'ADR-016 citait 2026e) | ADR-016 amendée | Plan de vulnérabilités § 1 bis |
| S1V2-E13 | Refus de saisie : `corps_invalide` et une phrase par règle | Reporté (un code par réponse) | Couche 1, « Longueurs maximales » |
| V1-E3 à E6, V1-E22, E60 | 403, 413, 415, 429, 503 ; corps de 64 Kio ; base injoignable 503 ; `no-store` | Reporté | Couche 3 |
| E21 à E23, E29, V1-E34 | TLS exigé vers la base et vers le serveur d'envoi | Reporté (K6 fait) | « Données et flux », Couche 5 |
| E49, E52, E50 | `DF_ADRESSE_PUBLIQUE` ; ménage des comptes en attente ; garde-fou compté dans la file | Aligné sur l'ADR-005 ; reporté | Couche 3, Couche 5 |
| V1-E15, V1-E19, E62 | Pages dans `public/app/`, suivies ; pages publiques sans barre basse | Reporté | Couche 4 |
| **S1V2-E14** | « Mon entreprise » s'ouvre depuis « Mon compte » | Accepté, règle de la barre basse posée | Couche 4 ; décision E14 ci-dessous |
| **S1V2-E16** | Conflit : saisie gardée, version en ligne pour départ, sans S1 | Forme provisoire notée à l'ADR-009 (mécanisme) ; **le code doit revenir** à N2 entier par S1 (Sprint 3) | Couche 4 ; décision E16 ci-dessous |
| E11, E44 | Ni clippy, ni analyse des injections SQL, ni `cargo deny`, ni `trivy` | `cargo deny` : remplacé (licences tirées des inventaires), plan amendé ; **clippy et analyse des injections : le code doit revenir** au plan § 2 ; `trivy` et balayage hebdomadaire : avec la forge (E45) | Plan de vulnérabilités § 2 |
| V1-E10, V1-E31 | Module de mesure du kit (foyer#28) : routes `/api/personnes` sans session (aucun extracteur d'identité), hors contrat ; table globale `personnes` ; flux vers OpenBao ; monté si `DF_CHIFFREMENT` | **Le code doit revenir** (« une troisième surface serait une décision d'architecture » ; « un flux absent de ces tables est un flux non autorisé ») | « Données et flux », « API · Sécurité » |
| E5, E9, E13, E14, E43, E45, E47 | sea-orm retiré (ADR-006) ; gate `socle` ; rapports datés du commit ; forge : plancher et `verify` sur les branches, crochet `pre-push` non installé, part forge non prouvée | Aligné ou reporté | Couche 6 |

**Décision sur E12 (S1V2-E12) : le code revient à la décision.** L'ADR-016 (point 6 bis) range les textes bornés et les identifiants dans le cœur, et dit que « le reste du domaine les reprend du cœur, jamais l'inverse » ; le `Cargo.toml` et le contrôle D1 permettent `domaine → coeur` et rien d'autre (E17) ; le critère `@security` de S0.4 est « le domaine ne tire aucune **bibliothèque externe** ». Le cœur n'en est pas une : il est du dépôt, bibliothèque standard seule. C'est le test de `harness/tests/s0-4.sh` (« aucune dépendance déclarée ») qui est plus strict que la story. Donc : `domaine` dépend de `coeur` ; `entreprise` construit ses champs par `coeur::commun::TexteBorne` (même règle, déjà écrite) avec ses maxima à lui ; `IdentifiantDeCreation` se fonde sur `coeur::commun::Identifiant` ; le test `@security` devient « aucune dépendance hors de `coeur` » ; **au rapprochement des voies, avant que 3.1 n'écrive une troisième copie**. Coût : nul pour le cœur (la dépendance va vers lui, sa version et son empreinte ne bougent pas). Raison : deux règles du texte borné, l'une dans le cœur (motif d'un avoir), l'autre hors du cœur, finiraient par diverger ; une règle s'écrit une fois (DRY).

**Décision sur E14 (S1V2-E14) : acceptée.** « Mon entreprise » est une page de réglage, ouverte rarement ; la barre basse, à 360 px et à zones de 44 px, ne peut porter que cinq destinations, et doit garder celles de tous les jours. Règle posée en Couche 4 : les réglages du compte s'ouvrent depuis « Mon compte ». Rien à corriger dans le code ; la liste finale de la barre se fixe avec 7.1.

**Décision sur E16 (S1V2-E16) : acceptée comme forme provisoire, jusqu'à S1.** N2 est décidé en trois termes : le professionnel choisit, rien n'est écrasé à son insu, **le service montre les deux versions**. Les deux premiers sont tenus : le 409 garde la saisie, rien n'est écrit, l'écran nomme les deux issues (texte du catalogue `frontend/src/textes/entreprise.ts`). Le troisième **manque** : c'est la story S1 (Sprint 3, après 2.1, 3.3 et 4.2), qui fait revenir le code à N2 entier, pour les trois données. La forme provisoire est notée d'une ligne à l'ADR-009 (mécanisme, pas le cadre décidé).

**Le code doit revenir à la décision** (à porter au registre par le pilote ; aucun ne bloque la story en cours) :

1. **Texte borné et identifiant de création repris du cœur** (décision E12 ci-dessus) : `domaine → coeur`, copies de `domaine/src/entreprise.rs` et de `domaine/src/ecriture.rs` retirées, test `@security` de `s0-4.sh` ramené au critère de S0.4 ; au rapprochement, avant 3.1.
2. **Module de mesure du kit hors du programme livré** : routes `/api/personnes` et `/api/mesure/compteurs` sans session, hors contrat, table globale de fiches personnelles, flux vers OpenBao : ni surface ni flux autorisés. Il sort du binaire `server` (retrait, ou binaire du harnais à part), avec les variables `DF_CHIFFREMENT` et `DF_OPENBAO_*` et leurs dépendances (`aes-gcm`, `base64`, et `reqwest` s'il ne sert plus) ; **avant la première instance en ligne**. En attendant, aucun script de déploiement ne pose `DF_CHIFFREMENT` (vrai à `e065edd`).
3. **Analyse statique dans les gates** (plan § 2 ; E44) : `cargo clippy` en mode strict et une analyse des injections SQL sur les requêtes écrites à la main, d'abord **en rapport** dans le plancher, avant la revue de jalon qui suit le Sprint 1.
4. **N2 entier** (décision E16) : la vue des deux versions côte à côte, par la story S1 déjà planifiée (Sprint 3), sur l'entreprise, la fiche client et le brouillon.

## Questions pour un humain

Aucune de ces questions n'est tranchée dans ce document.

**Répondues le 2026-11-18 par Gilles Maury** (registre `PROJET.md`) : **T10** (licence MIT pour le code repris), **T1** (Carnet repris comme gabarit, ADR-015), **O1** (sans réseau, devis sans client), **O3** (adresse confirmée avant d'entrer), **T2** (pas de second facteur en première version, écart tracé). Elles ne figurent plus ci-dessous.

### Ce qui bloque le Scrum Master

**Rien.** Le rangement du prototype (T9/O8) se fait en local sous le mandat ; l'accord du porteur du projet conditionne la poussée vers son dépôt. Les étiquettes « en attente du comptable » tombent (ADR-016).

### Fermées par le mandat et les défauts annoncés (registre `PROJET.md`)

Gilles Maury est seul décideur : les questions « pour le porteur du projet » lui reviennent, et il peut renverser chaque défaut d'une phrase. Sont fermées par un défaut annoncé : **O9** (session de 30 jours glissants), **O10** (brouillon sans client aussi en ligne), **O2** (déconnexion : prévenir, puis effacer de l'appareil si confirmé), **O4**, **O5**, **O6**, **O7/N5** (sans objet : les montants suivent le profil), **N6 à N11**, **Q8**, **Q9**, **Q12**, **Q14 à Q16**, **T8** (Essential). Restent : **O8** (accord du porteur du projet, pour la poussée seulement), **O11** (licence du projet, pièce de l'arbitrage « données réelles »), **Q10** (à quoi verra-t-on la réussite à six mois : absente des défauts).

### Nouvelles, issues de l'ADR-016 et du référentiel

Aucune ne bloque la fabrication. Toutes pèsent sur l'ouverture à de vrais utilisateurs au Niger.

Le détail de chaque question est à l'ADR-016 (« Questions pour un humain »). R1 à R6 sont reprises, R7 est remplacée, R8 à R12 sont nouvelles (v0.5).

- **R1 — Intitulé et mention de non-certification** de la facture, de la facture d'acompte et de l'avoir au Niger, tant que le service n'est pas raccordé ; l'avertissement vaut pour tous les régimes, forfait compris. Au juriste ou au comptable. Proposition d'attente : « Facture » suivi de « non certifiée », et un avertissement avant l'émission.
- **R2 — Homologation (pièce C1)** : les deux voies sont connues (compl. 2.1). Engage-t-on la démarche, par la voie en ligne ? À poser par écrit à l'administration : le périmètre homologué peut-il se limiter au cœur ? une révision du profil est-elle une nouvelle version ? un service hébergé hors du Niger est-il homologable ? quel coût ? un service gratuit qui produit des factures non certifiées tombe-t-il sous les amendes d'éditeur (art. 828) ?
- **R3 — Lieu de conservation et transfert (pièces C2, C3)** : dix ans « en République du Niger » (art. 801) et transfert hors du Niger sous autorisation (art. 62). Un hébergement à l'étranger y satisfait-il, avec ou sans copie complète tenue au Niger ? Au juriste, **avant** de désigner la cible pour de vrais utilisateurs (Couche 5 ; T4).
- **R4 — Prélèvements restés inactifs et net à payer** : précompte sur les prestations et précompte retenu par le client (champ 2026), taxe sur les paiements en numéraire (assiette), timbre sur la monnaie électronique et sur une facture réglée en plusieurs fois en espèces, liste des entreprises qui retiennent la TVA, impression du net à payer sur une facture à l'État. Au comptable. **Levés** par le complément : le sens du précompte collecté par le vendeur, le redevable du timbre.
- **R5 — Numérotation** : une suite par type de document sans remise à zéro (proposé), ou une suite par exercice avec le millésime ?
- **R6 — Changer le pays d'une entreprise** après un premier document émis : refusé (proposé).
- **R7 (remplacée) — Mode d'arrondi au Niger** : le niveau est établi (au franc, par ligne) et la base recoupée sur un exemple (taxe sur le total hors taxe du groupe), circulaire n° 0001 de 2022 ; le mode (au plus proche ou troncature) n'est pas départagé ; le défaut du socle s'applique, nommé. Au comptable, ou sur les cas de test de l'homologation.
- **R8 — Facture d'acompte** : mentions propres, reprise des acomptes sur la facture finale. Au comptable.
- **R9 — Pièce d'identité du client particulier sur un avoir** : la collecter avant le raccordement ? pour quelle durée ? Proposition d'attente : ne rien collecter tant que le Niger n'est pas raccordé.
- **R10 — Positionnement face à l'outil de saisie de l'administration** (ADR-016, « Positionnement ») : question de produit, au PO.
- **R11 — Rôle du service au regard de la loi sur les données** (sous-traitant pour les fiches clients, responsable pour les comptes) et désignation du correspondant. Au juriste et à l'éditeur.
- **R12 — Troisième profil** : écrit-on le Sénégal (compl. 5) ? Décision de produit.
- **Pièce C3 — données personnelles** : quel guichet depuis la suppression de l'autorité (06 § 11) ? Que retirent les ordonnances n° 2024-16, 2024-29 et 2026-30, non obtenues (compl. 4.2) ?
- **Limite L1 du 06 : levée** par le complément (code 2026 lu). Reste à lire la rectificative d'août 2026 en entier et à confirmer le maintien des circulaires de 2020 à 2025.
- **Validation par un comptable** des deux tableaux de l'ADR-016 (points 10 et 11) : pièce de l'arbitrage « données réelles ».

### Nouvelles, issues de la validation (v0.6, ADR-017)

Aucune ne bloque la fabrication ; chacune a un **défaut réversible** qui s'applique en attendant.

- **R17 — Adresse d'un compte fermé.** Défaut : gardée jusqu'à l'effacement du dernier document conservé, pour prévenir d'une violation et remettre les documents au titulaire, rien d'autre. Proportionné au regard de la loi sur les données ? Au juriste, avec R11.
- **R18 — Qui peut demander les documents d'un compte fermé** (8.2). Défaut : le titulaire seul, remise à l'adresse gardée. Administration fiscale, autorité judiciaire, ayant droit, liquidateur : par quelle procédure ? Au juriste.
- **R19 — Point de départ de la conservation et comptes actifs.** Défaut : la plus tardive des dates (émission, dernier paiement, dernier document qui le cite) ; un compte actif garde ses documents au-delà de l'échéance. Au comptable et au juriste.
- **Allumer l'effacement à l'échéance** sur une instance à données réelles : arbitrage humain, le moment venu (point irréversible, Couche 5).

### Nouvelles, issues du PRD v0.4 (v0.7, ADR-019 et ADR-020)

Aucune ne bloque la fabrication ; chacune a un **défaut réversible** qui s'applique en attendant.

- **R20 — Durée du lien d'une facture** (ADR-019). Défaut : 30 jours après sa création, renouvelable en redemandant un lien (l'ancien cesse alors de valoir). Au PO.
- **R21 — Forme lue par le comptable** (ADR-020). Défaut : CSV séparé par `;`, UTF-8 avec BOM, montants en entiers d'unités mineures avec la monnaie et le nombre de décimales, sans ventilation par traitement de taxe. À faire confirmer par un comptable qui travaille au Niger : son logiciel l'importe-t-il, veut-il la ventilation ?
- **R22 — Durée de garde d'une fiche client archivée** (FR-027). Défaut : elle suit le compte, effacée à la fermeture. Garder des données de tiers sans usage courant pendant toute la vie du compte est-il proportionné (loi sur les données, art. 84 ; compl. 4.1) ? Au juriste, avec R11 et R19.
- **Propositions du PM à confirmer** (PRD § 12), que l'architecture suit telles quelles en attendant : recherche insensible aux accents et à la casse ; « des documents » compte les brouillons ; client archivé rétablissable, brouillon d'un client archivé encore envoyable ; client et validité non repris en refaisant un devis ; recherche dans les prestations ; avoirs signalés sur le lien d'une facture ; factures d'acompte et avoirs dans l'export, et ses colonnes. S'y ajoute un défaut de l'Architecte : **un client archivé est en lecture seule** jusqu'à ce qu'on le rétablisse.
- **N14** (question de produit du PRD) : sans obstacle d'architecture (section « Lien d'acceptation »).

### Pour Gilles Maury (méthode et technique), peuvent attendre

**Avant la première instance en ligne où l'on s'inscrit**

- **T3 — Envoi de courriels (montée d'un cran).** Quel prestataire, et quel nom de domaine d'expédition (à déclarer correctement pour que les messages ne finissent pas en indésirables) ? Depuis O3, sans envoi configuré, **personne ne peut créer de compte** sur une instance en ligne, même de démonstration.
- **T4 — Hébergement et lieu de conservation (Q11).** Cible de déploiement, pays où vivent les données, règle nigérienne de protection des données à respecter. **La pièce C2 (question R3) se pose avant ce choix** dès qu'il s'agit de vrais utilisateurs au Niger.
- **T6 — Branches et environnements.** Quelle branche alimente quel environnement, qui approuve, y a-t-il une instance de recette ?

**Avant des données réelles**

- **T11 — Relecture externe (nouvelle).** L'authentification de Carnet n'a pas été relue par un tiers, et celle de Devis-Factures en est une variante réduite et étendue. Proposition : faire relire l'authentification et le cloisonnement par quelqu'un d'extérieur avant d'accueillir de vraies données. Qui, et quand ?
- **T12 — Fermer l'état par défaut des connexions à la base (nouvelle, liée à T4).** Le mécanisme d'isolation repris de Carnet protège une requête faite dans la transaction du propriétaire ; une requête qui l'oublierait verrait tous les comptes. C'est vrai dans les deux modes de Carnet (par rôle, et « sans rôle » pour une base mutualisée), et Carnet réserve le second aux données fictives dès que plusieurs propriétaires partagent une base, ce qui est le cas ici. Proposition : fermer cet état par défaut (chaque accès hors propriétaire devient explicite) **avant des données réelles, quelle que soit la cible** ; c'est un chantier, à inscrire. La cible décide en plus si l'on garde les droits par table (mode par rôle) ou non (base mutualisée). D'accord pour ce chantier, et quand ? **v0.9 : fait par S0.9** (V1-E28) : fermé par défaut, accès de plateforme à motifs énumérés, dans les deux modes. Restent à l'humain : le mode (`sans_role` par défaut) avec la cible, et l'injection SQL dans une transaction, à soumettre à T11.
- **T5 — Chiffrement au repos.** Chiffre-t-on certains champs (coordonnées et notes des clients) avec une clé de service, au prix de la recherche et du tri sur ces champs, ou s'en remet-on au chiffrement de l'hébergeur, écart nommé ? Carnet a un chiffrement de champs par clé de service, disponible comme gabarit.
- **T7 — Plan de gestion des vulnérabilités.** Qui en est le responsable et le suppléant ; quel canal de signalement ; le produit est-il dans le champ du CRA ?
- **Date de réexamen du second facteur** : proposée au passage à des données réelles et au plus tard le 2027-05-18 (ADR-014). À confirmer ou à changer.

**Plus tard**

- **T13 — Générateur de PDF de Carnet (nouvelle).** Il tire des bibliothèques sous avis de sécurité, que Carnet accepte par exception. Reprend-on cette acceptation de risque pour Devis-Factures ? À décider avant la première story de document, pas avant.
- **T8 — Niveau Essential** : confirmé comme défaut au registre (2026-11-18).
- **T9 — Sort du prototype** (ADR-004) : étiquette git, déplacement dans `prototype/`, kit à la racine. Préalable de S0.1, fait en local sous le mandat ; rien n'est poussé vers le dépôt du porteur du projet sans son accord (O8).
- **À valider à la signature de l'architecture** : archétype (ADR-003), persistance par SQL seul (ADR-006), matérialisation du contrat (ADR-007), frontend Astro statique et îlots dès la première page (ADR-008), mécanismes des ADR-005, ADR-009 à ADR-012, **ADR-016**, **ADR-017** (compte fermé, effacement, et ses trois défauts R17 à R19) et **ADR-018** (copie structurée), **ADR-019** (lien de consultation, défaut R20) et **ADR-020** (export pour le comptable, défaut R21) (frontière du socle, paramètres d'un profil, type monétaire, instantané, point d'extension, FIS1, emplacement des profils ; depuis l'amendement : garantie G8, trois natures de prélèvements, **cœur homologable et contrôle HOM1**), **parts proposées d'ADR-015** (méthode de reprise, liste de ce qui est repris ou non, transposition de l'isolation) ; seuils de poids et d'accessibilité (Couche 4) ; sauvegarde et disponibilité, avec la cible.

## ADR (Architecture Decision Records)

Une fiche par décision, dans `docs/adr/`.

| ADR | Décision | Statut |
|---|---|---|
| ADR-001 | Périmètre : service en ligne avec comptes ; `MVP.md` §1 écarté | Acceptée (Gilles Maury, 2026-11-18) |
| ADR-002 | Kit Rust `kit-actix` ; destination hexagonale, contrat matérialisé, îlots d'abord | Acceptée (Gilles Maury, 2026-11-18) ; amendée |
| ADR-003 | Archétype stateful full-stack | Proposée (défaut annoncé) |
| ADR-004 | Sort du prototype Next.js | Proposée (pour la phase B0) ; amendée le 2026-11-18 ; touchée par l'ADR-016 ; amendée le 2026-11-19 (v0.9 : historique git lu par le détecteur de secrets, prototype compris) |
| ADR-005 | Authentification et cloisonnement par propriétaire | Cadre accepté (Gilles Maury, 2026-11-18) ; mécanisme proposé ; amendée le 2026-11-18 ; touchée par l'ADR-016 et l'ADR-017 (compte fermé) ; amendée (v0.7 : `lien_document` globale, ADR-019) ; amendée le 2026-11-19 (v0.9 : session repoussée au plus une fois par heure, limite par adresse réseau reportée à la cible) |
| ADR-006 | Persistance : SQL pur par `sqlx`, un seul adaptateur | Proposée, à valider par Gilles Maury ; amendée le 2026-11-18 ; touchée par l'ADR-016 et l'ADR-017 (seul chemin de suppression) |
| ADR-007 | Matérialisation du contrat API | Proposée ; amendée le 2026-11-18 ; touchée par l'ADR-016 |
| ADR-008 | Frontend : pages statiques Astro, îlots Svelte, D2 dès le départ | Proposée ; amendée le 2026-11-18 ; touchée par l'ADR-016 |
| ADR-009 | Travail sans réseau et résolution des conflits | Cadre accepté (Gilles Maury, 2026-11-18) ; mécanisme proposé ; amendée le 2026-11-18 ; amendée le 2026-11-19 (v0.9 : forme provisoire du conflit à l'écran jusqu'à S1) |
| ADR-010 | Courriel du service | Cadre accepté (Gilles Maury, 2026-11-18) ; mécanisme proposé ; amendée le 2026-11-18, puis après la validation (fichier joint) |
| ADR-011 | Lien d'acceptation avec code | Cadre accepté (Gilles Maury, 2026-11-18) ; mécanisme proposé ; amendée le 2026-11-18 ; touchée par l'ADR-016 ; amendée après la validation (lien redemandé) ; amendée (v0.7 : table commune `lien_document`, N14) |
| ADR-012 | Documents imprimables : une seule source de rendu | Proposée ; amendée le 2026-11-18 ; touchée par l'ADR-016 ; amendée après la validation (gabarits contre le profil, fichier joint au courriel) ; amendée (v0.7 : lien d'une facture, export) |
| ADR-013 | Place réservée aux règles fiscales et comptables | **Remplacée par l'ADR-016** (2026-11-18) |
| ADR-014 | Niveau CyFun® Essential et écarts nommés | Défaut du registre (2026-11-18) ; écart « second facteur » accepté (Gilles Maury, 2026-11-18) ; autres écarts proposés ; amendée le 2026-11-18 ; touchée par l'ADR-016 |
| ADR-015 | Carnet repris comme gabarit pour ce que le kit n'a pas | Décision acceptée (Gilles Maury, 2026-11-18) ; méthode, détail et transposition proposés ; touchée par l'ADR-016 ; amendée le 2026-11-19 (v0.9 : isolation fermée par défaut, `sans_role` par défaut, noms réels et préfixe `DF_`) |
| ADR-016 | Socle commun et profils par pays ; profil du Niger, fixture France ; cœur homologable | Cadre accepté (mandat de Gilles Maury, 2026-11-18) ; mécanisme proposé ; amendée le 2026-11-18 (complément de recherche), puis une deuxième fois (validation : correspondance des confiances, P14, part d'exploitation E1, G1), puis une troisième (v0.8 : E1 fabriquée par S0.21, fichier d'exploitation obligatoire) ; amendée le 2026-11-19 (v0.9 : `domaine → coeur` confirmé, noms des crates, tzdata 2026f) |
| ADR-017 | Compte fermé : ce qu'on garde, le seul chemin de suppression, l'échéance, la tâche d'effacement, qui demande les documents | Cadre : défaut Q14 ; mécanisme proposé (2026-11-18) ; défauts R17 à R19 à valider ; amendée (v0.7 : `document_emis.client`, prestations, liens et clients archivés à la fermeture) ; amendée (v0.8 : `brouillon_facture` et `ligne_brouillon_facture` effacées à la fermeture) ; amendée (v0.8.1 : point 3, la durée de garde de l'adresse renvoie à P11) |
| ADR-018 | Copie structurée des données : archive ZIP, JSON décrit par un schéma produit, fichiers présentables, manifeste | Proposée (2026-11-18) ; amendée (v0.7 : prestations, clients archivés, CSV retenu pour l'export) |
| ADR-019 | Lien de consultation d'un document émis : mécanisme du lien d'acceptation sans code, table commune `lien_document`, durée, bornes de la seconde surface ouverte sans compte | Cadre : défaut N10 ; mécanisme proposé (2026-11-18) ; défaut R20 à valider ; amendée (v0.8 : story 5.7, au plus 20 fichiers par lien et par 24 heures en fenêtre fixe) |
| ADR-020 | Export d'une période pour son comptable : CSV dans l'archive de l'ADR-018, montants en entiers d'unités mineures, neutralisation des formules | Cadre : défaut Q12 ; mécanisme proposé (2026-11-18) ; défaut R21 à valider ; amendée (v0.8 : story 7.5, période de plus de 366 jours refusée, date de l'état de paiement au `LISEZMOI.txt`) |

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
