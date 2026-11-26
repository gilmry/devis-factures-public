# Écarts de fabrication — vague V9, voie A (stories 6.10, 6.14, 6.2, 6.1, 6.3)

*Tenu par le rôle `extracteur-couche` de la voie A (arbre `devis-factures-w1`, branche
`foyer/s8-voieA`, partie de `foyer/fabrication` à `f0a9127`, cœur 0.3.0 au départ). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie (`S8VA-E…`), à reprendre à la suite au rapprochement avec
la voie B (5.5, 5.6, 4.12). V9 passe avant V8 : l'acceptation du risque de la bibliothèque de rendu
(T13, PA-3) n'est pas décidée ; aucune bibliothèque de rendu n'est introduite ici.*

## Pilotage

- **S8VA-E0 — `PROJET.md` n'est pas touché.** Consigne du pilote pour cette voie : position, gates,
  mesures et durées sont dans le rapport de la voie, à reporter au registre au rapprochement.
- **S8VA-E1 — cœur 0.3.0 → 0.4.0.** 6.10 ajoute au cœur la règle « avertissement vu » (module
  `coeur/src/emission/avertissement.rs`, `Complements::avertissement_vu`,
  `RefusEmission::AvertissementNonVu`). Version portée dans les deux manifestes et les deux lignes de
  `Cargo.lock`, entrée 0.4.0 au journal du cœur. L'empreinte HOM1 change avec les sources du cœur :
  elle n'est consignée nulle part (calculée par `harness/empreinte-coeur.py`, comparée à la
  compilation par le gate `unit`) ; rien d'autre à reporter. Le profil embarqué (`profils/ne.toml`)
  n'est pas touché : ni révision, ni valeurs attendues, ni empreinte du profil.

## Story 6.10 — Avertir et marquer tant que le dispositif n'est pas raccordé (2026-11-20)

- **S8VA-E2 — la règle est dans le cœur, la trace dans une table neutre.** « L'émission exige la trace
  de l'avertissement » est tenue au scellement : une facture, une facture d'acompte ou un avoir d'un
  profil « requis, non raccordé » ne se scelle que si la demande porte le texte du jour du profil, mot
  pour mot. Tout chemin d'émission qui ne le porte pas (`EmettreDocument::executer`, l'émission pour
  l'entreprise sans trace) est refusé, nommé. La trace « avertissement montré » est la table 0800
  `avertissement_presente`, clé (compte, sujet), sans clé étrangère vers une table de document : elle
  ne dépend pas de 6.2 et nourrira l'émission de la facture (6.3), de l'avoir (6.5) et de la facture
  d'acompte (6.9) sans changement. Le texte vu est figé dans l'instantané du document émis
  (`avertissement_vu`, avec sa provenance) ; un devis, ou un document d'un profil sans dispositif
  requis, garde l'instantané de 0.3.0 octet pour octet.
- **S8VA-E3 — date d'obligation : dès qu'une catégorie est obligée, tous sont prévenus.** La fixture
  date l'obligation par catégorie d'émetteur (P12 `obligation`) ; le service ne connaît pas la
  catégorie de l'émetteur. Choix le plus prudent : l'état « requis, non raccordé » vaut à partir de la
  première date commencée. Réversible par une story qui saisirait la catégorie.
- **S8VA-E4 — fixture France : un texte d'avertissement ajouté.** Sans lui, la fixture (« requis, non
  raccordé » depuis sa première date) refuserait toute facture (refus nommé, aucun texte de repli).
  Texte du produit, `reserve = "à valider (R1)"` ; la fixture n'est jamais livrée. Révision de la
  fixture 2 → 3 (PRF1 : profil publié modifié), valeurs attendues à la même révision.
- **S8VA-E5 — tests existants : ils émettent après avoir montré l'avertissement (le « +1 »).** Rouge
  observé d'abord : douze tests (dix de `application/tests/emission.rs`, deux de `logo.rs`) refusés `AvertissementNonVu` dès la
  règle posée (ils émettent des factures). Ils ne sont pas affaiblis : ils émettent comme le service,
  après l'avertissement (`emettre_vu`, `pour_vu`), et le refus sans avertissement est éprouvé à part
  (`coeur/src/emission/tests/avertissement.rs`, `application/tests/avertissement.rs`,
  `adaptateurs/tests/avertissement.rs`). Même aide pour les tests d'intégration qui émettent des
  factures (`adaptateurs/tests/vu/mod.rs`, employé par `emission`, `numerotation`, `retrait`, `logo`).
- **S8VA-E6 — réglages : l'état et l'avertissement sont sur une page neuve, « Le service et votre
  pays » (`/app/information/`), pas encore dans « Mon entreprise » ni liée depuis « Mon compte ».**
  Tout ajout à « Mon entreprise » ou à « Mon compte » déplace des goldens existants
  (`parcours-pays-et-regime-*`, `parcours-numerotation-*`, `parcours-compte`), qui ne se réécrivent
  pas sans l'accord de l'humain. La page est servie, prouvée (parcours `dispositif`, deux goldens
  neufs) ; le lien depuis les réglages attend cet accord. L'avertissement avant la confirmation d'une
  émission arrive avec 6.3 (premier écran d'émission d'une facture).

## Story 6.14 — Ne jamais se dire certifié (2026-11-20)

- **S8VA-E7 — contrôle TI1 de `verify`, liste en `.txt` à côté des profils.** La liste
  (`profils/termes-interdits.txt`) et ses exceptions (`profils/termes-interdits.exceptions.txt`) sont
  tenues avec les textes de P12, mais en `.txt` : PRF1 et FIS1 lisent tout `*.toml` de `profils/`
  comme un profil, et l'empreinte du cœur ne doit pas bouger avec une liste du produit. Chaque ligne
  est un terme plié (minuscules, sans accents) : féminin et pluriel sont des lignes de la liste, pas
  une règle de grammaire du script ; les exceptions sont des **locutions** (« non certifiée », « n'est
  pas une facture certifiée », « doit délivrer une facture certifiée », « ni homologué ») retirées
  avant la recherche : les textes de P12 du profil livré contiennent les mots eux-mêmes.
- **S8VA-E8 — périmètre lu.** Écrans et catalogue des textes (`frontend/src`, hors du client généré),
  chaînes littérales du code du programme (gabarits des courriels, messages ; les commentaires et les
  tests ne sont pas « ce que le service écrit »), contrat, textes de P12 des profils. Aucun gabarit de
  document n'existe encore (le rendu est V8, 6.11) : le test `@negative` « gabarit de document » pose le
  terme dans une chaîne du code d'émission ; le gabarit de rendu, quand il viendra, devra être ajouté
  au périmètre de `harness/termes.py`. « homologue » nom commun (« son homologue ») serait refusé :
  limite acceptée, aucun texte du service ne l'emploie. Un commentaire de documentation du code
  qui passe dans le contrat (`openapi/api.json`) **est** lu : le premier passage de TI1 a refusé « émission
  certifiée » dans la description d'une vue de 6.10, reformulée (« le dispositif que le pays exige »). Tests du harnais `harness/tests/s6-14.sh`,
  joués par le gate `socle` (motif élargi à `s6-*.sh`).

## Story 6.2 — Préparer une facture sans devis (2026-11-20)

- **S8VA-E9 — aucun cas d'usage neuf : le brouillon de facture est le brouillon de devis, sur
  d'autres tables.** `DepotDevisSqlx` est paramétré par ses tables (`Tables` : en-tête, lignes,
  colonne parente, date portée ; `DEVIS` et `FACTURES`), tout son SQL passe par elles ; les cas
  d'usage de 4.1 à 4.13 (créer rejouable, modifier depuis une version, supprimer, ajouter une
  prestation, client archivé) servent tels quels. Seuls les mots changent : la validité devient
  l'**échéance** (`domaine::factures::en_echeance`, `application::factures::pour_une_facture`). Tables
  neuves `brouillon_facture` et `ligne_brouillon_facture` (0801), mêmes contraintes que celles du
  devis, RLS du propriétaire. L'échéance passée est gardée et signalée (`echeance_passee`), jamais
  refusée, comme la validité passée d'un devis.
- **S8VA-E10 — client cité par une facture : `RESTRICT`, comme le backlog l'écrit (v0.6.1).** La
  suppression directe d'un client cité est refusée par la base ; le retrait (3.7) le voit désormais
  cité aussi par un brouillon de facture et l'archive. L'effacement d'un compte fermé (1.6, à venir)
  devra supprimer les brouillons de facture **avant** les clients (ADR-017, table par table) : une
  cascade depuis `compte` échouerait sur ce `RESTRICT` (S3V1-E3 avait choisi `NO ACTION` pour le
  devis pour cette raison). Aucun code actuel n'efface un compte qui a des données (l'inscription
  n'efface que des comptes « en attente », sans données).
- **S8VA-E11 — écrans : pages sous `/app/factures/` sans lien depuis la navigation.** Un lien dans
  l'en-tête ou l'accueil déplace des goldens existants, qui ne se réécrivent pas sans l'accord de
  l'humain. Les factures s'ouvrent depuis la liste (`/app/factures/`), depuis une fiche de facture et,
  avec 6.1, depuis la fiche d'un devis accepté. Le formulaire est celui du devis
  (`BrouillonDevis.svelte`, `sorte="facture"`), sans mode hors réseau pour la facture (le magasin hors
  réseau de S6 ne connaît que les devis) ; le panneau de choix du client garde son introduction
  « devis ». `FicheFacture.svelte` reprend le bloc des montants de `FicheDevis.svelte` (copie, à
  factoriser quand la fiche du devis pourra bouger sans golden). Deux goldens neufs
  (`parcours-facture-nouvelle`, `parcours-facture-fiche`), échéance passée fixe (2020-01-31).

## Story 6.1 — Transformer un devis accepté en facture (2026-11-20)

- **S8VA-E12 — une transaction, devis verrouillé ; l'état « converti » ouvert en base (0802).** La
  contrainte d'état du devis gagne `converti` ; la règle « devis figé » (0600) gagne une transition,
  `accepte` → `converti`, mot pour mot le reste. Le brouillon de facture copie client, lignes (prix,
  remises, monnaie, traitements, natures), exclusions, notes et conditions ; il garde la trace
  (`devis_origine`, unique par devis : deux transformations au même instant ne font qu'une facture,
  l'autre rend celle-ci). L'échéance n'est pas reprise de la validité. Rejouée sous le même
  identifiant : la même facture (201). Lève S6VA-E7 (« converti » servi par la liste et la fiche du
  devis). Aucun golden neuf : la fiche du devis porte des dates ; le parcours `transformer` est e2e.

## Story 6.3 — Émettre une facture (2026-11-20)

- **S8VA-E13 — l'émission de la facture lit sa demande comme l'envoi du devis.**
  `EnvoyerDevis::demande_de` (type de document en paramètre) sert les deux : mêmes manques nommés,
  mêmes lectures (entreprise, identifiants, client), montants recalculés à la date d'émission avec le
  profil du jour. L'avertissement de 6.10 est relu de sa trace (sujet : la facture), montré par
  `POST /api/v1/factures/{id}/avertissement` avant la confirmation. Table : la facture émise reste
  dans `brouillon_facture` (état `emise`, puis `envoyee`), figée par la base (0803, `facture_figee`,
  même forme que `devis_fige`) ; elle cite son document émis.
- **S8VA-E14 — l'échéance n'est pas dans l'instantané.** Le cœur n'a pas de champ « échéance » ;
  `Complements.validite` est celle du devis. L'échéance d'une facture émise reste lue de sa ligne
  (figée par la base). L'ajouter à l'instantané touche le cœur (version, empreinte) : à trancher avec
  6.11 (rendu).
- **S8VA-E15 — un cas `@security` par interdiction, sur le chemin du scellement de la facture.** Le
  profil livré interdit, au régime « forfait », taxe (ligne, taux, montant) et mention de la taxe.
  Par le service, aucune n'est atteignable (le traitement est imposé au régime, les mentions viennent
  du profil). Chaque cas est joué sur `sceller_complete` avec une facture qui porterait l'élément
  (`application/tests/factures.rs`) : une ligne au traitement taxé est refusée par le calcul, qui
  nomme le régime (le cœur n'admet au forfait que son traitement) ; au traitement du régime, la
  mention de la taxe est refusée, nommée, et sans elle la facture est scellée sans ligne de taxe.
  En plus des cas de S0.20.
- **S8VA-E16 — la facture née d'un devis ne cite pas son devis dans l'instantané.** La demande
  porte `document_origine: None` : la trace du devis reste la colonne `devis_origine` (6.1), lue par
  la fiche. La citer dans l'instantané (document d'origine du devis émis) se tranche avec 6.11.
- **S8VA-E17 — émise, la facture refuse tout geste de brouillon par le service (409, la facture en
  ligne) et par la base (0803).** Modifier, supprimer, ajouter une prestation : 409 avant toute
  écriture. Deux goldens neufs dans le parcours `transformer` : `parcours-facture-avertissement`
  (avant confirmation) et `parcours-facture-emise` (référence et date masquées : la date est celle
  du jour). Aucun golden existant récrit.
- **S8VA-E18 — `ci.sh` non vert sur HEAD : rouges intermittents du parcours `hors-reseau` (FC-3), cause
  non trouvée.** Sur la vague, le parcours `hors-reseau` (service worker) rougit par intermittence, avec
  des symptômes qui changent d'une passe à l'autre : « la coquille n'est pas gardée sur l'appareil »
  (visuel, passes 6.3 et `ci.sh` n° 1), « la politique de sécurité du contenu tient hors réseau :
  politique absente ou différente » suivi de « Failed to update a ServiceWorker » (e2e, `ci.sh` n° 3),
  déjà vus aux passes de 6.10 et 6.2 ; la passe suivante sur le même code est verte. Écarté : la réserve
  (72 adresses, toutes présentes, inchangée depuis 6.2), la charge (moyenne 0,85 à 1,5). Une attente
  allongée (15 → 30 s) n'a rien changé : retirée, le parcours est rendu tel quel. `ci.sh` n° 2 :
  S0.13 @edge (« parcours rejoué deux fois ») rouge, sortie non gardée par le test ; rejoué deux fois à
  part, vert. À instruire : jouer `hors-reseau` seul plusieurs fois en gardant `harness/parcours/sortie/`.
- **S8VA-E19 — cause de S8VA-E18 : l'attente de la coquille du parcours `hors-reseau` exigeait une page
  qui ne peut pas être tenue.** Joué seul huit fois (serveur neuf, comptes neufs) avec un état de la
  coquille dans le message d'échec : quatre rouges, tous au même endroit (`connecter` puis
  `coquillePrete`, à la première étape ou sur « un autre téléphone »), tous avec le même état :
  `{"reserves":["df-coquille-…"],"active":"activated","tenue":false}`, aucune erreur au relais.
  Le service worker est actif et sa réserve complète (`addAll`, tout ou rien) : la coquille **est**
  gardée ; seule la page n'est pas tenue. C'est le comportement des navigateurs, pas un défaut du
  service : la connexion réussie ouvre l'accueil (`location.replace('/app/')`) ; quand l'installation
  finit pendant que cette navigation est en cours, elle est partie sans service worker et
  `clients.claim()` (à l'activation) ne prend que les pages déjà là. L'accueil reste non tenu
  jusqu'à la navigation suivante : attendre 15 ou 30 s n'y change rien (ce qu'avait vu E18). Les
  deux autres symptômes en découlent : la politique n'est jamais relevée en ligne (`csp` reste nul :
  « politique absente »), et l'étape de la politique échouait avant de rétablir le réseau, d'où
  « Failed to update a ServiceWorker » à l'étape suivante, relais encore coupé. S0.13 @edge rejoue
  `parcours.sh e2e`, qui joue ce parcours : cette cause y est **déduite**, pas vue (aucun autre
  parcours n'attend le service worker ; le test ne gardait pas sa sortie) ; une seconde cause y a été
  vue depuis, l'arrêt de Chromium (E20). Écartés : réserve, charge (E18), connexions
  réutilisées entre le relais et le service (aucune erreur amont journalisée).
  Correction, dans le parcours seul (ni `sw.js`, ni le serveur, ni un golden) : `coquillePrete`
  attend le service worker actif et sa seule réserve, puis, si la page n'est pas tenue, la rouvre
  **une fois** (la navigation suivante de l'utilisateur) et exige alors qu'elle le soit ; chaque
  échec dit lequel. L'étape de la politique rétablit le réseau en `finally` et dit si la politique
  manque ou diffère. Le relais journalise ses erreurs amont. Diagnostic : `deux` (S0.13 @edge) garde
  ses sorties (`harness/parcours/sortie/rejoue-<n>.log`) et montre ses lignes en échec.
  Preuve : une étape `@edge` e2e du parcours joue la course **à coup sûr** (« la coquille s'installe
  pendant qu'une page se charge ») : le relais retient le script du service worker puis une page
  suivante (`/app/clients/?course` : la requête évite que l'adresse demandée par la réserve attende
  derrière elle, le cache du navigateur ne servant une même adresse qu'à une requête à la fois), et
  la libère une fois le service worker actif. L'étape exige que la page ne soit pas tenue (sinon la
  course n'est pas jouée), que la coquille s'ouvre déjà sans réseau depuis une seconde page, puis
  que `coquillePrete` la rende tenue. Avec l'ancienne attente : rouge deux fois sur deux, avec
  l'état exact des rouges naturels ; avec la correction : vert. Rejeu de `hors-reseau` seul après
  correction : dix-huit passages e2e sans un rouge de la course (dont six entièrement verts avec
  l'étape finale) et trois en visuel, verts (aucun golden récrit).
- **S8VA-E20 — Chromium s'arrête de lui-même, rarement : seconde cause des rouges de S0.13 @edge,
  non expliquée.** Vu une fois, au second `ci.sh` après E19 (tête `f637cbe`, 20 novembre, 14 h 37),
  grâce à la sortie désormais gardée par `deux` : `parcours.mjs` (FC-1, inchangé) échoue à « cinq
  essais échouent de suite » sur `browserContext.newPage: Target page, context or browser has been
  closed`. Le journal du noyau (`journalctl -k`) montre, à 14:37:38 puis 14:37:48, deux navigateurs
  tombés sur un `trap invalid opcode` (signal 4) au **même endroit** du binaire (`headless_shell`,
  décalage `0xdd6460`), dans le fil d'entrée-sortie du navigateur et dans celui de son enfant en même
  temps : l'arrêt voulu d'un contrôle interne de Chromium, pas une page du service. Le second est
  probablement le passage du contrôle d'accessibilité, qui jetait sa sortie. C'est le seul arrêt de
  ce genre au journal depuis son début (18 novembre), malgré des centaines de lancements ce jour :
  il n'explique pas les rouges plus anciens. Écartés : disque (34 % sur `/`, 52 % sur `C:`), saut
  d'horloge (`Clock change detected` toutes les 33 s depuis le 18, sans arrêt), plafonds du noyau
  (fils, fichiers). Non tranché : la mémoire et la charge du poste à cet instant (aucun relevé).
  D'où, en diagnostic seul : `guetterArret` (`harness/parcours/banc.mjs`, repris par `parcours.mjs`)
  écrit, quand le navigateur s'arrête sans `close()`, l'heure, la mémoire disponible, l'échange libre
  et la charge ; le contrôle d'accessibilité de S0.13 garde sa sortie (`rejoue-3.log`). **Aucun rejeu
  automatique** : il cacherait aussi une page qui ferait tomber le navigateur ; à trancher par le
  pilote si l'arrêt revient.

## Fichiers à risque de conflit

Partagés avec la voie B ou avec la suite de la vague ; à relire à la fusion :

- migrations `database/migrations/pending/0800` à `0803` (0802 retouche `devis_fige` et la contrainte
  d'état du devis ; 0803 la table `brouillon_facture`) ;
- `http/src/catalogue.rs`, `http/src/openapi.rs`, `http/tests/contrat.rs` (scénarios ajoutés en fin
  de liste, constantes `FACTURE_*`) ; `openapi/api.json`, `frontend/src/genere/api.ts` (régénérés) ;
- `harness/run-integration.sh`, `harness/parcours-suite.sh`, `harness/verify.sh`, `harness/run-socle.sh`,
  `harness/parcours/transformer.mjs`, `harness/parcours/hors-reseau.mjs` (`coquillePrete`, relais
  qui retient une adresse, étape de la course : E19), `harness/tests/s0-13.sh` (`deux` et le contrôle d'accessibilité gardent leur sortie : E19, E20),
  `harness/parcours/banc.mjs` et `harness/parcours/parcours.mjs` (`guetterArret`, E20) ;
- `adaptateurs/src/devis.rs` (tables paramétrées), `adaptateurs/src/clients.rs`, `adaptateurs/src/lib.rs`,
  `http/src/devis.rs` (état `converti`), `http/src/envoi.rs` (lectures scellées partagées),
  `application/src/envoi.rs` (`demande_de`), `application/src/emission.rs`, `application/src/lib.rs`,
  `domaine/src/lib.rs`, `coeur/src/emission/mod.rs` (6.10, version du cœur) ;
- `frontend/src/composants/BrouillonDevis.svelte`, `AjouterPrestation.svelte`, `FicheDevis.svelte`,
  `frontend/src/textes/envoi.ts` ;
- `Cargo.lock`, `application/Cargo.toml`, la fixture `profils/fixtures/fr.toml` (révision 3) et les tests
  des adaptateurs qui la lisent ;
- `public/app/` (sortie de construction : à reconstruire après fusion, jamais à fusionner à la main).
