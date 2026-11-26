# Écarts de fabrication — Sprint 4, voie 1 (corrections S3V1-E19 et S1 ; stories 2.4, 3.4, 4.4, 4.5, 4.6, 4.11)

*Tenu par le rôle `extracteur-couche`, sur `foyer/s4-voie1` (partie de `foyer/fabrication` à
`d631e42`). Même règle que `ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui
est fabriqué s'écrit ici, daté, avec ce qu'il coûte et qui peut le renverser ; les documents de
conception ne sont pas modifiés. Numérotation propre à la voie (`S4V1-E…`), à reprendre à la suite
à la fusion. `PROJET.md` n'est pas touché (consigne du pilote).*

## À trancher d'abord (le comportement livré y contredit un critère, sur le profil livré)

- **S4V1-E7** — références bancaires : la zone paraît pour **tous** les régimes du profil livré
  (critère de 2.4 : « sinon aucune zone ») ; il faut `regimes` au profil.
- **S4V1-E22** — une exclusion déclarée est gardée, mais le prélèvement qu'elle vise **reste
  calculé** (visible sur le parcours `chiffrer` : exclusion et précompte paraissent ensemble) ; il
  faut une entrée du cœur, avant 4.7.
- Puis **S4V1-E5** (obligatoire sur quels documents), **S4V1-E15** (régime sans taxe ni traitement
  imposé de la fixture), **S4V1-E16** (natures et leurs libellés).

## Préalables (2026-11-19)

- **S4V1-E0 — consignes de la voie et rôle.** Le rôle `extracteur-couche` dit « un commit par étape,
  `retrofit(<périmètre>)` » et AGENTS.md « mettre à jour `PROJET.md` » ; la consigne de la voie dit
  « `nouveau(x.y)` » et « ne pas toucher `PROJET.md` » : la consigne prime. Coexistence avec la voie 2
  (émission S0.19, S0.20, logo S4, S0.21) : fichiers neufs par module, ajouts localisés dans les
  fichiers communs, migrations **0400 à 0499**, document et client régénérés, jamais édités.

## Correction de S3V1-E19 (sécurité) : le réglage nommé dans le contrôle croisé

- **S4V1-E1 — la règle du générateur de 1.4 est rétablie, et le réglage y est nommé.** En 2.2, le
  générateur avait cessé de tenir pour une liste un objet qui ne porte qu'un tableau de **clés** : le
  réglage « pays et régime » (`reglage_lire`) sortait du contrôle croisé sans être nommé nulle part.
  Correction : `est_une_liste` revient à la règle de 1.4 (un tableau, ou un objet qui porte un
  tableau, quel qu'il soit) ; une liste qui déclare un 404 (ressource unique du compte : un compte
  vide ne la lit pas) n'en sort plus : elle est **nommée** dans `PREPAREES`, avec sa préparation et ses
  assertions propres, ou elle fait échouer le gate (manque nommé, test `@negative`
  `generateur_refuse_une_liste_a_preparer_inconnue`). Contrôle du réglage, joué sur la base réelle :
  B décrit son entreprise et choisit un réglage (lu du catalogue) ; A sans entreprise lit exactement
  la réponse d'une donnée absente ; A, entreprise décrite, lit son réglage vide en version 1 ; A qui
  écrit depuis la version de B reçoit un 409 dont la version en ligne est la sienne ; ni le réglage
  de A ni celui de B ne changent. Le contrôle « aucun identifiant de B » des listes ne prouvait rien
  ici (pas d'identifiant, des clés communes à tous les comptes) : d'où des assertions propres. Le
  gate affiche les listes préparées par leur nom. Le cloisonnement par le dépôt
  (`adaptateurs/tests/reglage.rs`) reste. Rouge d'abord : non observé séparément (la correction et
  son test `@negative` ont été écrits ensemble) ; le test `@negative` prouve que l'absence de
  préparation rougit.

## Correction de S1 : les deux choix manquants

- **S4V1-E2 — « garder ma version » sur l'entreprise et « garder celle en ligne » sur le
  brouillon** sont joués par le parcours « deux appareils » (`versions.mjs`), en mode `e2e`
  seulement (le golden `parcours-deux-versions` et le film sont inchangés) : le brouillon modifié
  ailleurs, je garde celle en ligne, la fiche du brouillon montre la version en ligne et rien n'est
  écrit (version 4) ; l'identité changée une troisième fois ailleurs, je garde la mienne, elle est
  enregistrée depuis la version en ligne (version 4). Le code des deux choix existait (S1) ; le
  parcours les éprouve à présent : verts au premier passage, ou corrigés (voir la fin de la voie).

## 2.4 Déclarer ses identifiants et ses références bancaires

- **S4V1-E3 — table `identifiant_legal` (migration 0400), porteur l'entreprise ou un client** :
  `client_id` vide pour l'entreprise, posé pour une fiche (clé étrangère composée vers `client`, NO
  ACTION : 3.7 effacera d'abord les identifiants, comme l'architecture le dit) ; unicité d'un type
  par porteur par deux index partiels ; `rang` garde l'ordre de la saisie. Aucune colonne ne porte le
  nom d'un identifiant d'un pays (type : clé du profil).
- **S4V1-E4 — les identifiants ont leur propre version** (`entreprise.identifiants_version`,
  `client.identifiants_version`), comme le réglage (S3V1-E19) : identité, réglage et identifiants de
  l'entreprise, fiche et identifiants d'un client, se saisissent dans des blocs distincts de la même
  page sans se mettre en conflit l'un l'autre. Réversible.
- **S4V1-E5 — « obligatoire sur quels documents » : aucun profil livré ne le dit sous une forme
  structurée** (ADR-016, P5 : « nom, obligatoire ou non, sur quels documents, format si connu ») ;
  le profil du Niger le dit en texte libre (« sur les factures et sur tout document professionnel
  remis à des tiers, devis compris »), que le service ne lit pas. Le service lit un champ structuré
  `obligatoire_sur` (liste de clés génériques de documents) dans la valeur d'un identifiant ; absent,
  l'identifiant est facultatif partout, et rien ne manque pour émettre. La branche « obligatoire »
  est prouvée sur un profil d'essai écrit dans le test (code `ZZ`). **À trancher** : une révision des
  profils (Niger, fixture) qui pose `obligatoire_sur` (PRF1, sourcée), sans quoi 4.7 n'aura rien à
  refuser.
- **S4V1-E6 — forme d'un identifiant** : contrôlée quand `format_identifiant` du type est renseigné
  et porte `caracteres` (`chiffres`, `lettres_et_chiffres`), `longueur_min` ou `longueur_max` (espaces
  ignorés) ; sinon aucun contrôle. Aucun profil livré ne donne de forme (non renseignée). Ce
  vocabulaire est une **proposition** lue par l'application, hors du cœur (pour ne pas changer sa
  version) ; à ranger dans le schéma du cœur avec PRF1 s'il est retenu.
- **S4V1-E7 — références bancaires demandées « au régime qui facture la taxe »** : le profil du
  Niger le dit en texte libre. Le service les demande quand `P5 references_bancaires` est renseignée,
  et, si elle porte la liste structurée `regimes`, au seul régime qui y figure. Conséquence aujourd'hui :
  sur le profil du Niger, la zone paraît pour **tous** les régimes, forfait compris ; la fixture n'en
  porte pas (aucune zone). **À trancher** : révision du profil du Niger (`regimes`).
- **S4V1-E8 — conflit des blocs « identifiants » : forme provisoire**, comme le réglage (S3V1-E29) :
  la saisie est gardée, la version en ligne montrée, « repartir de la version en ligne ». À brancher
  sur `DeuxVersions` ou à dire hors de N2.
- **S4V1-E9 — le bloc ne paraît qu'une fois le pays choisi** (les types en viennent ; avant, rien
  n'est proposé) ; il se relit quand le réglage est enregistré (événement `df:reglage`, une ligne
  dans `PaysEtRegime`). Conséquence : les goldens existants de « Mon entreprise » (aucun pays choisi
  à leur prise) sont inchangés. Le contrôle croisé du générateur nomme `identifiants_lire` dans
  `PREPAREES` (B déclare une valeur à lui ; A ne la voit ni vide, ni dans un conflit).

## 3.4 Renseigner les identifiants et les qualités d'un client

- **S4V1-E10 — particulier ou entreprise : aucun profil ne le distingue sous une forme
  structurée** (P6 « client particulier » non renseigné au Niger) : un type d'identifiant d'un client
  porte la liste `pour` (`particulier`, `entreprise`) quand le profil le distingue, sinon il est
  proposé aux deux. Prouvé sur le profil d'essai. Qualités : valeurs renseignées de `P6 qualite`, sous
  leur libellé ; colonne `client.qualites` (clés, migration 0401).
- **S4V1-E11 — sous-ressource de la fiche** (`/api/v1/clients/{id}/identifiants`, lire et
  renseigner) plutôt que des champs de plus dans la fiche : la fiche (3.3) et ses cas d'usage ne
  changent pas. Le générateur de 1.4 nourrit désormais une sous-ressource par la création de sa
  ressource (chemin qui précède `{id}`) ; la fiche est cherchée **avant** toute validation, si bien
  qu'un autre compte reçoit la réponse d'une fiche absente, au corps près. Le bloc paraît sous le
  formulaire de modification de la fiche, le pays choisi seulement (goldens existants inchangés).

## 4.4 Saisir les prix et les remises des lignes

- **S4V1-E12 — un montant saisi voyage en texte, avec le code de sa monnaie** (`{"montant": "12,50",
  "monnaie": "…"}`), comme la quantité (S3V1-E6) : le service le lit au nombre de décimales du profil
  du compte, **refuse** une décimale de trop (jamais d'arrondi), un signe, un pourcentage (N13, aucune
  remise en pourcentage), une autre monnaie que celle du profil, et ce qui dépasse la borne du cœur
  (`MONTANT_MAX`, sous 2^53 : sûr en JSON). Un nombre JSON est refusé (400). En base : `BIGINT`
  d'unités mineures et code de la monnaie, sans défaut ni contrainte chiffrée (FIS1) ; seules la
  cohérence prix/monnaie et « une remise suppose un prix » sont des contraintes (migration 0402). Le
  service rend chaque montant en entier, avec son code, ses décimales, **écrit selon le profil**
  (`affiche` : P1 `affichage`, sigle et place ; à défaut le code de la monnaie, virgule décimale et
  espace fine entre les milliers, défaut du produit nommé) et sous sa forme de ressaisie (`saisie`) :
  l'écran ne met en forme ni ne calcule aucun montant.
- **S4V1-E13 — la règle des lignes est une route** (`regle_lignes_lire`,
  `/api/v1/entreprise/regle-des-lignes`) : monnaie, puis (4.5) traitements, imposé, natures,
  interdictions. Les cas d'usage du brouillon reçoivent cette règle (`RegleDeSaisie`) de l'appelant,
  lue par `chiffrage::regle_des_lignes` : leurs signatures gagnent un champ (`regle`), les tests de
  4.1 et 4.2 passent `None` (pays non choisi : un prix est refusé, nommé).
- **S4V1-E14 — les champs de prix ne paraissent que le pays choisi** (la monnaie en vient) :
  les goldens existants des brouillons (comptes sans pays) sont inchangés. Parcours neuf `chiffrer`
  (FC-6, étape « chiffrer ») ; goldens neufs `parcours-chiffrer-saisie`, `parcours-chiffrer-fiche`
  (réécrits par 4.5 et 4.6 dans cette voie, avant toute relecture : ils sont neufs).

## 4.5 Indiquer le traitement de taxe d'une ligne

- **S4V1-E15 — ce qu'un régime offre** (`chiffrage::traitements_du_regime`) : un traitement imposé
  au régime (P3 `traitement_impose`) : aucun choix, la ligne le reçoit, un traitement envoyé est
  refusé (G8) ; sinon, pour un régime qui facture la taxe, les traitements renseignés **proposés**
  (`propose = oui`) **qui facturent la taxe** (un traitement sans taxe n'est offert qu'imposé : choix
  du produit, nommé, réversible) ; « déclaré, non proposé » n'est jamais offert ni accepté.
  **À trancher** : la fixture a un régime sans taxe **sans** traitement imposé (franchise) : aucun
  traitement n'y est offert ni imposé, si bien que ses lignes ne se chiffrent pas (4.6 le dit). Une
  révision de la fixture (traitement imposé) ou un traitement « sans taxe » du socle le lèverait.
- **S4V1-E16 — natures d'opération : celles que nomment les prélèvements du profil** (P9
  `operations`, actifs ou non) : le profil n'a pas de liste des natures ni de libellés ; l'écran
  montre la clé écrite en mots. Rien n'est demandé quand le profil n'en nomme aucune (fixture).
  **À trancher** : une clé de profil pour les natures et leurs libellés (schéma du cœur).
- **S4V1-E17 — régime changé** : un traitement gardé qui n'est plus offert au régime est rendu
  `traitement_impossible`, compte comme « non renseigné » et l'écran l'avertit ; l'enregistrer de
  nouveau sans le changer ne le renvoie pas. Migration 0403 (`traitement`, `operation`, clés).
- **S4V1-E18 — avertissement du texte libre** : un régime dont le profil porte des interdictions
  (P3 `interdiction`, liste `interdit` non vide) fait dire à l'écran, au-dessus des notes et des
  conditions, que le texte libre n'est pas contrôlé (FR-070, limite nommée).

## 4.6 Voir les montants et les totaux d'un devis

- **S4V1-E19 — le brouillon est chiffré à la lecture** (`chiffrage::chiffrer`, appelé par la
  création, la lecture et la modification), par la chaîne du cœur, sur le profil du compte résolu au
  jour : montants **indicatifs** (`indicatif`, rien n'est gardé). Parties : régime et déclarations
  (2.2), qualités et types d'identifiants présents du client (3.4). Une ligne sans prix, sans
  traitement, au traitement devenu impossible ou d'une autre monnaie : rien n'est calculé, et
  `manquants` le dit ligne par ligne ; un refus de la chaîne est dit de même. Les libellés et les
  taux viennent du profil ; chaque montant est écrit par le service (`affiche`). Pays non choisi : ni
  montants ni manquants (les goldens existants des brouillons sont inchangés).
- **S4V1-E20 — la même suite, à travers l'application** : `application/tests/montants.rs` rejoue les
  valeurs attendues des deux profils (exemple officiel compris, précompte et retenue compris) par
  `chiffrer`, et non plus seulement par le cœur (S0.16). Contrôle **NF15** de `verify` (couche H) :
  aucun `unites_mineures`, `parseFloat`, `toFixed`, `toPrecision`, `Intl.NumberFormat`,
  `toLocaleString` dans les écrans, hors du client généré ; ses quatre classes dans
  `harness/tests/s0-nf15.sh` (gate `socle`). Limite nommée : contrôle lexical, il ne voit pas une
  addition de deux montants affichés (ce sont des textes).

## 4.11 Voir les prélèvements, le total dû et le net à payer d'un devis

- **S4V1-E21 — prélèvements, total dû et net à payer : ceux de la chaîne du cœur** (étapes 6 à 8),
  rendus par le chiffrage de 4.6 (`ajoutes_au_du`, `total_du`, `retenues`, `net_a_payer` absent sans
  retenue) ; conditions du document : déclarations de l'émetteur, qualités et identifiants présents
  du client, nature des lignes. Prouvés contre les valeurs attendues des deux profils (précompte
  ajouté au dû, deux tranches du barème selon l'identifiant du client, prestation non visée, retenue
  du client et net à payer distinct ; fixture : aucune ligne de prélèvement). L'écran affiche chaque
  prélèvement sur une ligne distincte, sous le libellé du profil, puis le total dû et, s'il existe, le
  net à payer attendu.
- **S4V1-E22 — exclusions et dispenses déclarées pour un document** : offertes quand le profil
  renseigne `P9 exclusions` ou `P9 dispense` pour un prélèvement (sous son libellé) ; déclarées avec
  leur motif (300 caractères au plus), gardées avec le brouillon (migration 0404, trois tableaux
  alignés), **non vérifiées**. **À trancher : leur effet sur le calcul.** La chaîne du cœur n'a pas
  d'entrée « exclusion déclarée » (`coeur::calcul::Parties`) : une exclusion déclarée est gardée et
  montrée, mais le prélèvement qu'elle vise **reste calculé** sur le devis indicatif. La lever demande
  une version du cœur (HOM1), que cette voie ne touche pas (la voie 2 y pose l'émission) ; à décider
  avant 4.7 (l'instantané).

## Compléments après la première barrière

- **S4V1-E28 — pays changé : un prix gardé dans l'ancienne monnaie** est rendu en unités mineures
  sous son code (le service ne connaît plus ses décimales) ; l'écran ne le reprend plus dans le champ
  (il redevient « non renseigné ») au lieu de le renvoyer, relu dans la nouvelle monnaie, à une autre
  échelle ; le chiffrage le dit « pas dans la monnaie de votre pays ».
- **S4V1-E29 — goldens « sur les deux profils » (4.6) : un seul profil servi.** La fixture n'est
  jamais dans le catalogue du programme (S0.15) : les goldens des totaux sont pris sur le profil
  livré ; la même suite sur les deux profils est prouvée par `application/tests/montants.rs`.
- **S4V1-E30 — critère de 3.4 « un document émis ne porte ni l'identifiant vide ni un emplacement »**
  : reporté à 4.7 (aucun document n'est émis dans cette voie), son sens inchangé.
- **S4V1-E31 — le contrat confronte un brouillon chiffré** : un scénario `devis_creer` sur le compte
  dont le pays est choisi (prix, traitement, nature et exclusion lus du catalogue) ; la réponse porte
  ses montants, validés contre leurs schémas. Le parcours `chiffrer` fait les déclarations du profil :
  le prélèvement ajouté au dû et le total dû sont joués à l'écran ; les goldens `chiffrer-fiche` et
  `chiffrer-net-a-payer` défilent jusqu'aux montants (repris : neufs, jamais relus).

## Fin de la voie (2026-11-19)

- **S4V1-E23 — un commit par story, seule la tête porte un état construit cohérent** (comme
  S3V1-E32) : les stories ont été écrites à la suite et jouées ensemble par les gates (barrières :
  `run-tests`, `contrat`, `integration`, `e2e`, `visuel`, puis `ci.sh`) ; les fichiers communs à
  plusieurs stories (`http/tests/contrat.rs`, `application/src/identifiants.rs` et `chiffrage.rs`,
  `domaine/src/devis.rs`, `http/src/devis.rs`, les îlots du brouillon, le contrat et le client
  générés, `public/app/`) sont dans le commit de la première story qui les touche, ou de la dernière
  pour le contrat, le client et les pages construites.
- **S4V1-E24 — rouge d'abord** : les couches ont été écrites avec leurs tests ; rouges observés,
  chacun corrigé : compilation (champs neufs des saisies dans les tests de 4.1 et de l'accueil ; une
  valeur temporaire dans un test de concurrence ; l'initialiseur complet d'une saisie, 4.11) ; T1
  (texte d'aide dans le balisage du bloc des identifiants) ; `e2e` du parcours `chiffrer` (sélecteur
  ambigu). Le parcours « deux appareils » complété (S1) et ceux de 2.4 et 3.4 étaient verts au
  premier passage ; la suite des montants à travers l'application (4.6, 4.11) aussi.
- **S4V1-E25 — goldens** : **aucun golden existant n'est réécrit** (tous à 0,000 %). **Neufs, à
  relire** : `parcours-identifiants`, `parcours-identifiants-client`, `parcours-chiffrer-saisie`,
  `parcours-chiffrer-fiche`, `parcours-chiffrer-net-a-payer` (les trois derniers repris dans la voie,
  avant toute relecture, à mesure que 4.5, 4.6 et 4.11 changeaient l'écran). Doc vivante (non
  bloquante) **non rejouée** : la Definition of Done n'est pas tenue sur ce point ; les films des
  parcours neufs (`identifiants`, `identifiants-client`, `chiffrer`) sont à produire par
  `run-demo.sh`.
- **S4V1-E26 — `PROJET.md` non mis à jour** (consigne) : à reporter par le pilote, avec « Données et
  flux » de l'architecture (table `identifiant_legal` ; colonnes `references_bancaires`,
  `identifiants_version` de `entreprise` ; `qualites`, `identifiants_version` de `client` ; `prix_unitaire`,
  `remise`, `monnaie`, `traitement`, `operation` de `ligne_devis` ; `exclusions_*` de `devis` ; aucun
  flux nouveau). Durées, horloge du poste, le 2026-11-19 : corrections et 2.4 de 12:10 à 12:30 ; 3.4
  de 12:30 à 12:36 ; 4.4 de 12:36 à 12:45 ; 4.5 de 12:45 à 12:50 ; 4.6 de 12:50 à 13:10 ; 4.11 de 13:10
  à 13:30 ; gates joués en barrières communes (attente du verrou partagé comprise, environ 40 min) ;
  barrière finale `ci.sh` ensuite. Ces heures sont **estimées** (stories entrelacées avec les attentes
  du verrou partagé) ; durée globale de la voie : 12:10 à 14:50 environ.
- **S4V1-E27 — fichiers communs touchés, à risque de conflit avec l'émission (voie 2)** : lignes
  `mod` des quatre crates, `http/src/catalogue.rs`, `http/src/openapi.rs`, `http/tests/contrat.rs`
  (générateur, `PREPAREES`, scénarios), `harness/run-contract.sh`, `harness/run-integration.sh`,
  `harness/parcours-suite.sh`, `harness/verify.sh` (NF15), `domaine/src/devis.rs`,
  `application/src/devis.rs`, `adaptateurs/src/devis.rs`, `http/src/devis.rs` (le brouillon chiffré :
  4.7 l'émettra), `frontend/src/composants/BrouillonDevis.svelte`, `FicheDevis.svelte`,
  `frontend/src/textes/devis.ts`, `frontend/src/pages/entreprise.astro` (la voie 2 y met le logo),
  `openapi/api.json` et `frontend/src/genere/api.ts` (à régénérer, jamais fusionner), `public/app/`
  (à reconstruire). Le cœur (`coeur/`, `coeur-adaptateurs/`) et les profils ne sont pas touchés.
