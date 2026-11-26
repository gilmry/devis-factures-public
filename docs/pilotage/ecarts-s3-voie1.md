# Écarts de fabrication — Sprint 3, voie 1 (stories 4.1, 4.2, 7.1, 2.2, 3.5, S1, 3.6)

*Tenu par le rôle `extracteur-couche`, sur `foyer/s3-voie1` (partie de `foyer/fabrication` à
`caee2eb`). Même règle que `ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui
est fabriqué s'écrit ici, daté, avec ce qu'il coûte et qui peut le renverser ; les documents de
conception ne sont pas modifiés. Numérotation propre à la voie (`S3V1-E…`), à reprendre à la suite
d'E83 à la fusion. `PROJET.md` n'est pas touché (consigne du pilote).*

## Préalables (2026-11-19)

- **S3V1-E1 — ordre des stories : celui du pilote, pas celui du backlog.** Le backlog (Sprint 3) dit
  4.1 → 4.2 → S1 → 3.5 → 3.6 → 7.1 → 2.2 ; la consigne de la voie dit 4.1, 4.2, 7.1, 2.2, 3.5, S1,
  3.6. Les dépendances du backlog restent tenues (7.1 après 4.2 et 2.1 ; 2.2 après 7.1 ; 3.5 après
  4.2 ; S1 après 2.1, 3.3 et 4.2 ; 3.6 après S1 et 3.5). Conséquence : jusqu'à S1, 4.2 suit la forme
  provisoire du conflit (architecture v0.9, Couche 4, « Conflit à l'écran avant S1 »).
- **S3V1-E2 — coexistence avec la voie 2** (S0.19, S0.20, S4, S0.21). Fichiers neufs par module
  (`domaine/src/devis.rs`, `application/src/devis.rs`, `adaptateurs/src/devis.rs`, `http/src/devis.rs`
  et leurs tests) ; dans les fichiers communs, ajouts localisés seulement : lignes `mod`, catalogue des
  routes, `paths(...)` et étiquettes du document, scénarios et jeu de `http/tests/contrat.rs`, `--test`
  de `run-integration.sh`. Migrations numérotées **0200 à 0299**. Le document et le client sont
  régénérés, jamais édités.

## 4.1 Préparer un brouillon de devis

- **S3V1-E3 — clé étrangère du brouillon vers le client en `NO ACTION`, pas en `RESTRICT`.**
  L'architecture (Couche 1, invariants ; Couche 3, `client`) écrit « clé étrangère composée, en
  `RESTRICT` ». Les deux refusent la suppression d'un client cité (prouvé par `integration`) ; la
  différence est le moment du contrôle : `RESTRICT` est immédiat, et ferait échouer l'effacement d'un
  compte en cascade (`compte` → `client` et `compte` → `devis`, ordre des cascades non garanti) ;
  `NO ACTION` est vérifié à la fin de l'instruction, cascades faites. Réversible par une migration
  (`ALTER TABLE … DROP CONSTRAINT … ADD …`), à trancher avec 1.6 (fermeture) et 3.7 (retirer un
  client).
- **S3V1-E4 — client choisi absent ou d'un autre compte : 404 `introuvable` à la création**, comme
  l'architecture le dit pour le rattachement (« Clients : chercher, retirer », concurrence) ; rien
  n'est écrit, et la réponse est la même pour un client absent et pour celui d'un autre compte
  (scénario du contrat). Un client supprimé entre la lecture du cas d'usage et l'écriture (aucune
  route ne supprime encore un client) ferait refuser l'écriture par la base : réponse 500, à revoir
  avec 3.7.
- **S3V1-E5 — horodatages du brouillon à la microseconde** (`Utc::now()`, et non la seconde des
  autres tables) : la liste des brouillons (4.2) et l'accueil (7.1) rangent le plus récent d'abord ;
  deux brouillons créés dans la même seconde garderaient sinon un ordre tiré au hasard de leur
  identifiant. La vue rend la seconde (RFC 3339).
- **S3V1-E6 — la quantité voyage en texte** (`"12,5"`, `"12.5"`) et se relit chiffre pour chiffre
  (`QuantiteExacte` du cœur, séparateur « . », zéros de la fraction gardés) ; en base, `NUMERIC` sans
  précision imposée (la base garde l'échelle écrite), `CHECK (quantite > 0)` en second rideau. Un
  nombre JSON aurait été lu en flottant par l'écran comme par le service.
- **S3V1-E7 — rouge d'abord** : domaine, cas d'usage, adaptateur et contrat écrits avec leurs tests,
  verts au premier passage complet (une faute de compilation dans un test de l'application, corrigée) ;
  aucun rouge observé du code.
- **S3V1-E8 — écrans de 4.1 : « nouveau devis » et « devis »**, atteints en 4.1 par leur adresse (le
  lien « Devis » de la barre basse vient avec la liste, 4.2 ; « nouveau devis » en premier geste de
  l'accueil, avec 7.1). Le client se choisit dans une liste déroulante des fiches du compte (la
  recherche vient avec 3.5). Une ligne neuve porte la quantité 1 (valeur par défaut, pas un exemple).
  La date de validité déjà passée est dite par l'écran (comparaison au jour du téléphone), sans refus
  du service ; le fuseau du profil (P14) n'y entre pas, le brouillon n'étant pas émis. Les mois des
  dates sont au catalogue des textes (`textes/devis.ts`) : la langue du navigateur (« fr-FR ») est un
  terme relevé par FIS1, et la langue est une affaire de textes (Q8).
- **S3V1-E9 — le banc accepte des options de contexte en plus** (`ouvrir(plus)`, `banc.mjs`) : le
  parcours des devis ouvre un navigateur en langue française, pour qu'un champ de date s'écrive jour,
  mois, année ; les autres parcours sont inchangés (leurs goldens aussi).
- **S3V1-E10 — goldens neufs, pris par le gate en mode `compare` (golden absent), à relire** :
  `parcours-nouveau-devis-sans-client`, `-vide`, `-rempli` et `parcours-devis`. Aucun golden existant
  n'est réécrit. `public/app/` est reconstruit en entier (les empreintes de tous les îlots changent).

## 4.2 Reprendre, modifier, supprimer un brouillon, lui rattacher un client

- **S3V1-E11 — la suppression dit sa version dans le corps** (`DELETE /api/v1/devis/{id}`, corps
  `{"version": n}`), comme toute écriture (ADR-009, conflits, point 2 : « une modification **ou une
  suppression** dit de quelle version elle part ») : le générateur de 1.4 la nourrit de l'exemple du
  document, sans rien lui apprendre ; un paramètre de requête aurait fait recevoir au cas croisé un
  400 avant le dépôt, vert sans rien prouver. Le contrat compte désormais **5 routes à identifiant et
  2 listes** produites par le générateur. Le scénario 204 consomme un brouillon posé pour lui.
- **S3V1-E12 — rattacher un client est une modification ordinaire** (`devis_modifier`, ADR-009,
  « devis sans client ») ; le client est revérifié à chaque modification (fiche du compte), et pas
  seulement quand il change : aucune fiche ne se retire encore (3.7) ; le cas « client archivé entre-
  temps » de l'architecture (refus seulement quand le client change) viendra avec 3.7.
- **S3V1-E13 — « Devis » dans la barre basse** (architecture v0.9, Couche 4 : la barre porte les
  destinations de tous les jours, « avec leurs stories, clients et documents ») : Accueil, Devis,
  Clients, Mon compte. À 360 px, « Mon compte » passe sur deux lignes (zones tactiles et absence de
  défilement de côté vérifiées par le test du gabarit). La liste finale reste à arrêter avec 7.1.
- **S3V1-E14 — conflit à l'écran du brouillon : forme provisoire jusqu'à S1** (architecture v0.9,
  décision E16) : le 409 garde la saisie, montre le client et les lignes de la version en ligne, et
  propose d'en repartir ; un brouillon supprimé ailleurs (404 sur l'enregistrement, confirmé par une
  relecture) est dit, la saisie n'est pas enregistrée. La suppression demande une confirmation **dans
  la page** (pas une boîte de dialogue du navigateur) ; supprimée depuis une version périmée, elle
  est refusée (409) et l'écran le dit.
- **S3V1-E15 — goldens réécrits, à relire** (retirés par `git rm`, repris par le gate `visuel` en
  mode `compare`, golden absent ; jamais par `DF_VISUAL_MODE=capture`) : tous ceux qui portent la
  barre basse, qui gagne « Devis » : `gabarit-360`, `parcours-accueil`, `-compte`, `-introuvable`,
  `-entreprise-vide`, `-entreprise-erreur`, `-entreprise-remplie`, `-clients-vide`, `-clients`,
  `-nouveau-client`, `-nouveau-client-erreur`, `-fiche-client`, `-modifier-client`,
  `-fiche-d-un-autre`, et les quatre de 4.1 (`-nouveau-devis-sans-client`, `-vide`, `-rempli`,
  `-devis`, ce dernier gagnant aussi « modifier » et « supprimer »). **Neufs, à relire** :
  `parcours-devis-vide`, `parcours-devis-liste` (dates de création masquées d'un aplat : elles
  changent chaque jour), `parcours-modifier-devis`. Les goldens des pages publiques (sans barre) sont
  inchangés.

## 7.1 Accueil : reprendre là où j'en étais

- **S3V1-E16 — l'accueil est une lecture à part** (`domaine::suivi`, port `LecturesAccueil`, cas
  d'usage `LireAccueil`, route `accueil_lire`) : trois requêtes dans **une** transaction du
  propriétaire (vue cohérente). Au plus **cinq** brouillons (les plus récemment créés) et **cinq**
  clients (les plus récemment créés ou modifiés) : nombre non écrit par la conception (**[Choix]**
  réversible, constante `RECENTS`). Le générateur de 1.4 la traite comme une liste (objet qui porte des
  tableaux) : **3 listes** contrôlées. « Compte neuf » (`neuf`) : ni brouillon, ni client, ni
  entreprise ; le guide de l'écran nomme chaque première action qui reste à faire (entreprise non
  décrite, aucun client), et 2.2 y ajoute « choisir mon pays et mon régime ».
- **S3V1-E17 — le test du gabarit (S0.7) simule aussi l'accueil** (`gabarit.mjs`, session simulée) :
  l'accueil lit `/api/v1/accueil` ; sans réponse simulée, le 401 du service renverrait la page à la
  connexion (client unique, 1.2). La réponse simulée est celle d'un compte neuf.
- **S3V1-E18 — goldens de l'accueil réécrits, à relire** : `gabarit-360` (accueil d'un compte neuf
  simulé) et `parcours-accueil` (accueil neuf de FC-1 : « nouveau devis », « nouveau client », guide),
  déjà réécrits par 4.2 dans cette voie ; **neuf** : `parcours-accueil-fourni` (dates masquées). Le
  parcours de FC-1 (`parcours.mjs`) vérifie en plus le premier geste et le guide du compte neuf.

## 2.2 Choisir son pays et son régime, faire ses déclarations

- **S3V1-E19 — pays, régime et déclarations : colonnes de `entreprise`** (migration 0201, additive,
  architecture Couche 3), avec **leur propre version** (`reglage_version`) : l'identité (2.1) et le
  réglage se saisissent dans deux blocs de la même page ; une version commune aurait mis chacun en
  conflit avec l'autre à chaque enregistrement. L'identité s'écrit sans toucher le réglage, et
  inversement (prouvé par `integration`). La conception ne dit pas laquelle ; réversible. Routes
  à part, dans un fichier neuf (`http/src/reglage.rs`, pour ne pas toucher aux fichiers de 2.1, que
  la voie 2 modifie pour le logo) : `profils_lister` (`GET /api/v1/profils`), `reglage_lire` et
  `reglage_choisir` (`/api/v1/entreprise/pays-et-regime`). Le pays se choisit **après** l'identité :
  sans entreprise décrite, 404 (l'écran le dit). Le générateur de 1.4 ne prend plus pour une liste un
  objet qui ne porte qu'un tableau de **clés** (`declarations`) : seule une réponse qui porte des
  données (objets) est contrôlée comme liste ; le cloisonnement du réglage, ressource unique du
  compte comme l'identité, est prouvé par le dépôt (`adaptateurs/tests/reglage.rs`). Le contrat
  compte **4 listes** (clients, devis, accueil, profils).
- **S3V1-E20 — aucun pays dans le code, le contrat ni les tests** (FIS1) : les profils offerts sont
  lus du catalogue livré, embarqué et validé au démarrage (`adaptateurs::reglage::catalogue_livre`,
  lu une fois) ; les exemples du document portent des valeurs fictives (« ZZ », `regime_a`) ; les
  tests de l'application tournent sur le profil livré **et** la fixture en essai sans nommer l'un ni
  l'autre ; ceux du contrat et de l'intégration prennent leurs valeurs au catalogue à l'exécution. Un
  régime ou une déclaration « non renseignés » à la date du jour (temps universel) ne sont pas offerts.
  `application` dépend désormais de `coeur` (port `CatalogueProfils`), comme D1 le permet ; la fixture
  n'est chargée que par ses tests (`coeur-adaptateurs` en dépendance de test).
- **S3V1-E21 — l'accueil dit si le pays est choisi** (`pays_choisi`) : le guide propose « choisir mon
  pays et mon régime » tant qu'il ne l'est pas (FR-060, critère de 2.2).
- **S3V1-E22 — bloc « Mon pays et mon régime » sous l'identité, sur « Mon entreprise »** (îlot neuf
  `PaysEtRegime`, inséré dans la page par une ligne ; `MonEntreprise`, que la voie 2 touche pour le
  logo, n'est pas modifié). Sans entreprise décrite, le bloc le dit et propose de relire après
  l'enregistrement de l'identité. Les ids du bloc sont préfixés `reglage-` (ceux du formulaire de
  2.1 sont `nom`, `enregistrer`…). Parcours `reglage.mjs` : il lit les profils offerts par le service
  et choisit le premier, sans nommer de pays.
- **S3V1-E23 — goldens réécrits, à relire** : `gabarit-360`, `parcours-accueil` et
  `parcours-accueil-fourni` (le guide gagne « choisir mon pays et mon régime »),
  `parcours-entreprise-erreur` et `parcours-entreprise-remplie` (le bloc paraît sous le formulaire) ;
  `parcours-entreprise-vide` est inchangé (0,000 %). **Neufs, à relire** :
  `parcours-pays-et-regime-vide`, `parcours-pays-et-regime-rempli`.

## 3.5 Chercher un client par son nom

- **S3V1-E24 — `unicode-normalization` entre au périmètre du plan de vulnérabilités** (plan § 1 bis :
  « pas encore entrée ») : elle était déjà dans l'arbre, comme dépendance transitive ; elle est
  désormais une dépendance directe de `adaptateurs` (hors du cœur), **figée** à la version du verrou
  (`=0.1.25`). Aucun paquet n'entre au verrou. Le plan est à amender par le pilote (document de
  conception).
- **S3V1-E25 — la recherche passe par la liste des clients** (`clients_lister`, paramètre `texte`,
  réponse `affinez`), comme l'architecture le dit (« le même échange sert à la liste des clients et au
  choix du client d'un brouillon ») : texte vide ou absent, la liste entière (`ListerClients`) ; texte
  au-delà de 100 caractères, compté avant pliage : 400 (la phrase est tirée de la borne). Le
  générateur de 1.4 contrôle toujours la liste (paramètre absent). Un texte qui se plie en rien (une
  marque diacritique seule) ne trouve rien.
- **S3V1-E26 — la tâche de démarrage** (`adaptateurs::clients::completer_cles`, lancée par `main` en
  arrière-plan, paquets de 200) prend un **motif de plateforme neuf, `CleDeRecherche`**
  (`df.plateforme = 'cle_recherche'`), ouvert par deux politiques de `client` : lire (`FOR SELECT`) et
  mettre à jour (`FOR UPDATE`) — ni insérer, ni supprimer. Elle n'écrit que `nom_cle` (ni version ni
  date de modification : prouvé), parcourt les fiches par clé (chacune une fois par passage, même
  celle dont le nom se plie en rien) et supporte un arrêt (paquet validé, reprise au démarrage
  suivant). La liste des accès de plateforme de l'architecture (Couche 3, « Isolation en base ») gagne
  ce motif : à reporter par le pilote.
- **S3V1-E27 — goldens réécrits, à relire** (le champ de recherche paraît dans la liste et dans le
  choix du client d'un brouillon) : `parcours-clients-vide`, `parcours-clients`,
  `parcours-nouveau-devis-vide`, `parcours-nouveau-devis-rempli`, `parcours-modifier-devis`. **Neufs** :
  `parcours-clients-filtres`, `parcours-clients-aucun-resultat`, `parcours-clients-affinez`.

## S1 Choisir entre deux versions

- **S3V1-E28 — composant commun `DeuxVersions`** (« Ma version », « La version en ligne », entières,
  champ par champ, les lignes qui diffèrent marquées ; « Garder ma version », « Garder la version en
  ligne », « Revenir à ma saisie »), branché sur la fiche client (3.3), le brouillon de devis (4.2) et
  « Mon entreprise » (2.1 ; **ajout localisé** dans `MonEntreprise.svelte`, que la voie 2 touche pour
  le logo : risque de conflit à la fusion). Garder ma version la renvoie depuis la version en ligne (un
  nouveau conflit repropose le choix) ; garder celle en ligne abandonne la saisie sans rien écrire ;
  revenir à ma saisie n'enregistre rien et garde l'ancienne version de départ (un nouvel envoi
  repropose le choix). Le brouillon supprimé ailleurs propose « le recréer » (création rejouable sous
  le même identifiant, saisie comprise) ou « abandonner ». Le texte de conflit de « Mon entreprise »
  ne dit plus la forme provisoire. La forme provisoire de l'ADR-009 (amendée le 2026-11-19) cesse
  pour ces trois données : **N2 entier** (décision E16 de l'architecture v0.9).
- **S3V1-E29 — le bloc « Mon pays et mon régime » (2.2) garde la forme provisoire** : S1 nomme trois
  données (identité, fiche client, brouillon) ; le réglage, né après la story, montre la version en
  ligne et propose d'en repartir. À brancher sur `DeuxVersions` (un appel), ou à dire hors de N2.
- **S3V1-E30 — rien côté service** : la version en ligne était déjà renvoyée avec le 409 (S0.12) ;
  S1 n'a que ses couches F1 et F2, comme le backlog le dit. Parcours neuf `versions.mjs`
  (« deux appareils », hors des cinq flux du PRD), film `deux-appareils`. **Golden neuf, à relire** :
  `parcours-deux-versions`.

## 3.6 Créer un client depuis le brouillon de devis

- **S3V1-E31 — aucun mécanisme neuf, comme décidé** : panneau `PanneauClient` dans l'îlot du
  brouillon (le formulaire du brouillon est caché, pas détruit : sa saisie reste) ; `CreerClient` sous
  un identifiant tiré à l'ouverture du panneau (double appui, envoi repris après une coupure : une
  fiche), puis l'écriture du brouillon (création ou modification depuis la version connue) avec ce
  client et toute la saisie ; un 409 ouvre le choix de S1, la fiche reste créée. Le lien « ajouter un
  client » du brouillon (4.1) devient l'ouverture du panneau, et « aucun résultat » (3.5) l'ouvre avec
  le nom tapé. Aucune route ni cas d'usage nouveau.
- **S3V1-E32 — écrans de 3.5, S1 et 3.6 : un seul passage des gates, trois commits** : les trois
  touchent l'îlot du brouillon (recherche du client, deux versions, panneau) et ont été préparés
  pendant une barrière `ci.sh`, puis joués ensemble par `e2e` et `visuel` (verts au premier passage).
  Les commits suivent les stories par fichier : 3.5 (liste des clients, textes, parcours `recherche`,
  goldens des clients), S1 (composant commun, fiche client, « Mon entreprise », parcours `versions`,
  golden des deux versions), 3.6 (panneau, îlot du brouillon qui porte aussi la part de 3.5 et de S1,
  styles, parcours `panneau`, pages construites `public/app/`, goldens du devis). Seule la tête porte
  un état construit cohérent.
- **S3V1-E33 — goldens réécrits par 3.6, à relire** : `parcours-nouveau-devis-sans-client` (« ajouter un
  client » ouvre le panneau, « nouveau client » à côté du choix), avec ceux de 3.5 (E27) qui gagnent
  aussi ce bouton. **Neuf** : `parcours-panneau-nouveau-client`.

## Fin de la voie (2026-11-19)

- **S3V1-E34 — « Données et flux » de l'architecture, dû par la Definition of Done, à reporter par le
  pilote** (document de conception, non modifié ici) : tables `devis` et `ligne_devis` (0200, du
  propriétaire) ; colonnes `pays`, `regime`, `declarations`, `reglage_version` de `entreprise` (0201) ;
  colonne `nom_cle` de `client` et accès de plateforme `cle_recherche` (0202). Aucun flux nouveau.
- **S3V1-E35 — la migration 0201 a été retouchée entre deux commits de la voie** (`e09df23`, puis
  `42c4161` : ajout de `reglage_version`), avant toute application hors des bases que les gates
  remettent à neuf ; aucune instance ne l'a appliquée. Une base d'arbre qui porterait l'ancienne
  forme se remet à neuf (`reset`).
- **S3V1-E36 — rouge d'abord** : les couches ont été écrites avec leurs tests, sans passage rouge
  observé du code, pour 4.2, 7.1, 2.2, 3.5, S1 et 3.6 (comme 4.1, E7). Rouges observés, chacun
  corrigé : `contrat` de 2.2 (le générateur prenait le réglage pour une liste, E19) ; `e2e` de 4.1
  (espace de l'état « à rattacher ») et de 7.1 (enchaînement du parcours) ; `visuel` (goldens à
  reprendre, E15, E18, E23) ; la barrière après 2.2 (document non régénéré après une retouche de
  descriptions, `96fb296`) ; la barrière après 7.1 (un test déplacé hors de l'arbre pendant qu'elle
  tournait : faute de la voie, sans effet sur le code).
- **S3V1-E37 — `PROJET.md` non mis à jour** (consigne) : à reporter par le pilote. Durées, horloge du
  poste, le 2026-11-19 : 4.1 de 09:38 à 10:00 ; 4.2 de 10:00 à 10:15 (film compris) ; 7.1 de 10:15 à
  10:26 ; 2.2 de 10:26 à 11:12 (deux barrières `ci.sh` comprises) ; 3.5, S1 et 3.6 de 11:12 à 11:39
  (préparées pendant la barrière de 2.2, gates joués ensemble, E32) ; puis la doc vivante et la
  barrière finale. Barrières `ci.sh` vertes : `96fb296` (fin de 2.2) et la tête de la voie.
- **S3V1-E38 — fichiers communs touchés, à risque de conflit à la fusion avec la voie 2** : lignes
  `mod` (`domaine`, `application`, `adaptateurs`, `http`), `http/src/catalogue.rs`,
  `http/src/openapi.rs`, `http/tests/contrat.rs` (jeu et scénarios, repérage des listes du
  générateur), `http/src/main.rs` (tâche de la recherche), `adaptateurs/src/proprietaire.rs` (motif
  `CleDeRecherche`), `Cargo.toml`, `Cargo.lock`, `application/Cargo.toml`, `adaptateurs/Cargo.toml`,
  `harness/run-integration.sh`, `harness/parcours-suite.sh`, `harness/parcours/banc.mjs`,
  `harness/parcours/parcours.mjs`, `harness/visual/gabarit.mjs`, `frontend/src/textes/socle.ts`
  (barre basse), `frontend/src/pages/entreprise.astro`, `frontend/src/composants/MonEntreprise.svelte`
  et `frontend/src/textes/entreprise.ts` (S1 ; la voie 2 y met le logo), `openapi/api.json` et
  `frontend/src/genere/api.ts` (à régénérer, jamais fusionner), `public/app/` (à reconstruire en
  entier), les goldens à barre basse (à reprendre par le gate) et les films de la vitrine.
