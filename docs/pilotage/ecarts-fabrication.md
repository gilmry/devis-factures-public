# Écarts de fabrication — Devis-Factures

*Tenu par les rôles de fabrication. Un écart entre ce que disent la conception (`docs/conception/`,
`docs/adr/`), le plan (`docs/pilotage/`) et ce qui est fabriqué s'écrit ici, daté, avec ce qu'il
coûte et qui peut le renverser. Les documents de conception ne sont pas modifiés en fabrication.*

## Vague B0a (2026-11-19)

### Rôle `harnais` appliqué à un projet neuf

`foyer/pilote/roles/harnais.md` est rédigé pour le rétrofit (environnement reproductible, plancher,
caractérisation d'un legacy). Ici ne s'appliquent que ses étapes 1 et 2 ; la caractérisation est
sans objet (pas de legacy en service). Les stories S0.1, S0.2 et S0.4 suivent en plus les gestes 2,
3 et 6 de `foyer/skills/bootstrap-nouveau-projet.md`. Déjà annoncé par le plan
(`docs/pilotage/README.md`) ; confirmé ici. S0.3, que le Gantt donne à `extracteur-couche`, a été
faite dans la même passe par le rôle `harnais`, sur demande du pilote.

### S0.1

- **E1 — préfixe des variables : `DF_`** (défaut annoncé, réversible). Aucun préfixe n'est fixé
  par la conception (ADR-015, point 6, dit seulement « un préfixe propre au projet »). Il couvre les
  variables du programme (`DF_DATABASE_URL`, `DF_HTTP_PORT`…) et les réglages du harnais
  (`DF_CARGO_JOBS`, `DF_PG_PORT`, `DF_E2E_BASE_URL`…). Le plan (`docs/pilotage/README.md`, « Règles
  d'exécution ») écrit `KIT_CARGO_JOBS=4` : c'est désormais `DF_CARGO_JOBS=4`. **Exceptions** :
  `IP` et `PORT` (fournies par la plateforme de l'hébergeur) et `ALWAYSDATA_*` (jeton et adresse de
  l'API de l'hébergeur) gardent leur nom.
- **E2 — le domaine d'exemple du kit est gardé, sous un nom français** (« tâche », `Tache`,
  `/api/taches`, table `taches`). Le critère « aucun nom d'exemple » et le geste 4 du bootstrap
  (« le domaine d'exemple est retiré quand le premier domaine métier arrive ») ne se contredisent
  qu'en apparence : le retirer en S0.1 laisserait `e2e`, `visuel`, `doc-vivante` et `deploiement`
  sans parcours à jouer. Il est donc renommé sans changer de comportement ni de texte affiché (les
  goldens sont identiques, seulement renommés), et sera retiré par la première story métier qui
  porte un parcours (1.1). Les identifiants restent en franglais (`CreateTache`, `TacheView`) : c'est
  le code du kit, voué à disparaître.
- **E3 — contrôle « aucun nom d'exemple » (N1, dans `verify`)** : il exclut `prototype/`, `docs/`
  et le registre `PROJET.md` (conception et journal des décisions, qui citent le kit comme
  provenance) ; ailleurs, seule la mention de provenance `foyer/kit-actix` est permise.
- **E4 — licence du kit sous `LICENCE-KIT.txt`**, pas `LICENSE` : un `LICENSE` à la racine se lirait
  comme la licence de Devis-Factures, question O11 encore ouverte pour le porteur du projet.
- **E5 — sea-orm retiré dès S0.1**, comme le demande la table du Sprint 0 de l'architecture
  (ADR-006), alors que le backlog dit « instancié tel quel ». Fait en commits séparés : copie telle
  quelle (provenance), renommage, retrait.
- **E6 — ressources Docker propres au projet** : conteneurs `devis-factures-postgres` (port 15462)
  et `devis-factures-openbao` (port 18210), volumes `devis_factures_cargo` et
  `devis_factures_target`, images `devis-factures-*:local`. Le kit partageait `todo-postgres` avec
  les autres kits ; la répétition de déploiement (qui supprime base et rôle) ne peut plus toucher
  qu'aux objets du projet.
- **E7 — modules du harnais visuel installés dans le conteneur** (`npm ci`, au nom de
  l'utilisateur du poste) : le kit lançait `npm install` sur le poste, contraire à « sans rien
  installer sur le poste ».
- **E8 — mot de passe de base sans valeur par défaut** : le kit retombait sur un mot de passe écrit
  dans le code quand `DB_HOST` était posé sans lui ; ici le serveur refuse de démarrer et nomme
  `DF_DB_PASSWORD`.
- **E9 — gate `socle`** (`harness/run-socle.sh`, dans `ci.sh`) : il exécute les quatre classes de
  tests des stories de harnais (`harness/tests/s0-*.sh`). Les fixtures négatives (secret d'essai,
  dépendance interdite) ne sont écrites que dans une copie temporaire du dépôt.
- **E10 — outil de télémétrie de Carnet non repris en S0.1** : le Gantt (B0a, point 4) le proposait
  comme pièce de Carnet ; la consigne de la vague est « rien de Carnet pour S0.1 à S0.4 ». Le calage
  de B0a est donc mesuré à la main (heures de début et de fin de chaque story, au registre).

### S0.2

- **E11 — outils choisis** (défaut annoncé, d'après `foyer/tools/gates/TOOLS.md`) : gitleaks 8.30.1
  (secrets, hors ligne, image épinglée par empreinte), cargo-cyclonedx 0.5.10 et cargo-audit 0.23.0
  (binaires publiés, vérifiés par empreinte dans `docker/plancher.Dockerfile`), cyclonedx-npm 7.0.1
  (verrou npm `harness/plancher/`), `npm audit`. Le rapport des licences est tiré des deux
  inventaires CycloneDX (aucun outil de plus). Format CycloneDX **1.6**.
- **E12 — portée du détecteur de secrets** : l'arbre de travail est analysé **hors `prototype/`**
  (ADR-004, point 7 : les gates n'analysent pas le prototype), mais **tout l'historique git est
  analysé, prototype compris** : un secret commité est fuité, où qu'il soit. C'est plus strict que
  l'ADR-004 sur ce seul point ; aucun secret n'y est trouvé au 2026-11-19.
- **E13 — « même commit, mêmes rapports »** : la date d'un rapport est **celle du commit**, pas
  celle du passage, et le numéro de série d'un inventaire est tiré du commit ; un rapport signale
  si l'arbre de travail était modifié. L'analyse des dépendances dépend aussi de l'état de la base
  d'avis (RustSec, registre npm), qu'elle nomme.
- **E14 — inventaire npm limité au produit** : l'îlot `frontend-taches/` (ce qui est livré).
  Les outils du harnais (`harness/visual`, `harness/plancher`) n'y sont pas.
- **Constat à trier (revue de jalon de B0a, non bloquant)** : sur le verrou du kit, `cargo-audit`
  relève 22 avis (actix-http, actix-web, actix-files, rustls, h2, zstd, rsa…) et `npm audit` 3
  avis « high » (vite, devalue, source-map-js, outils de construction de l'îlot). Monter des
  versions est une décision à part (ADR-015, « Conséquences ») ; à porter au plan de gestion des
  vulnérabilités.

### S0.4

- **E15 — noms des crates du cœur : `coeur` et `coeur-adaptateurs`** (défaut annoncé : la
  conception dit « un pour son domaine et son application, un pour ses adaptateurs », sans nom).
- **E16 — paquet `df-http` pour le dossier `http/`** : le nom `http` est déjà celui d'une
  bibliothèque qu'Actix tire ; deux paquets du même nom rendraient `cargo -p http` ambigu. Le
  dossier garde le nom de l'ADR-015, point 6.
- **E17 — le domaine ne dépend pas encore du cœur** : rien n'y est encore (S0.11). La règle permet
  `domaine → coeur`, et rien d'autre.
- **E18 — contrôle D1 sur les manifestes**, fermeture comprise à travers les crates du dépôt ; les
  `dev-dependencies` ne comptent pas (elles n'entrent pas dans le programme : `application` garde
  `tokio` pour ses tests). Le verrou `Cargo.lock` est vérifié en plus par le test `@security`.
- **E19 — inventaire Rust de l'espace de travail** : celui du crate `http/` (binaire `server`, qui
  tire toutes les autres crates) ; les inventaires par crate que produit `cargo-cyclonedx` sont
  jetés.

### S0.3

- **E20 — rôle** : S0.3 est donnée à `extracteur-couche` par le Gantt ; faite ici par `harnais`, sur
  demande du pilote, dans la même vague.
- **E21 — `DF_DB_TLS` : `exige` par défaut** (défaut annoncé, réversible), `verifie` sur demande
  (avec `DF_DB_CA`), `desactive` seulement pour une base sur la même machine. `verifie` serait le
  meilleur défaut, mais l'autorité qui signe le certificat du PostgreSQL de l'hébergeur n'est pas
  sondée : à trancher en vague L (A1, sonde), avant d'ouvrir à de vraies données. Si la base de
  l'hébergeur refuse TLS, le premier déploiement refusera de démarrer et le dira (rien ne se
  dégrade en silence).
- **E22 — sqlx compilé avec `tls-rustls-ring-webpki`** (rustls et ring, déjà tirés par reqwest ;
  autorités publiques embarquées, ce qui ne dépend pas de la machine de l'hébergeur).
- **E23 — le PostgreSQL du harnais passe en TLS** pour tous les gates (autorité propre au harnais,
  tirée une fois dans le conteneur), répétition de déploiement comprise : le gate `integration`
  vérifie la liaison chiffrée côté base (`pg_stat_ssl`).
- **E24 — journal par un intergiciel du projet** (`actix_web::middleware::from_fn`), sans
  bibliothèque de journalisation de plus : une ligne par requête sur la sortie d'erreur, motif de
  route seulement. Le journal structuré de la Couche 7 reste à faire avec la cible.

### Fin de vague (relecture avant la barrière)

- **E25 — un dossier de compilation par arbre de travail** : le dépôt principal garde
  `devis_factures_target` ; tout autre arbre (arbre de story de B0b, clone) a son volume, suffixé de
  l'empreinte de son chemin. Deux arbres montés en `/app` sur le même volume feraient juger « à
  jour », sur la foi des dates de fichiers, les binaires de l'autre. Le volume d'un arbre se
  supprime avec lui. Le cache des paquets (`devis_factures_cargo`) reste unique.
- **E26 — plancher dans un arbre `git worktree`** : le passage de gitleaks sur l'historique monte le
  dépôt commun à son chemin réel ; une erreur de git fait échouer le plancher (gitleaks pouvait
  finir en 0 sans avoir rien lu).
- **E27 — `gate-lourd.sh` attend aussi un `cargo`/`rustc` lancé sur le poste** (Carnet joue ses
  gates hors conteneur), pas seulement un conteneur de build.
- **E28 — doc vivante rejouée** : la vidéo du kit portait l'ancien nom à l'écran ; elle est
  refaite. Défaut du kit corrigé ici : le script gardait l'ancienne vidéo (choix de la plus
  « récente » par ordre alphabétique). Les conteneurs du visuel et de la démo tournent au nom de
  l'utilisateur du poste.
- **E29 — `sslmode` écrit dans `DF_DATABASE_URL`** : gardé tel quel quand `DF_DB_TLS` n'est pas
  posée (rien n'abaisse en silence un `verify-full`) ; `DF_DB_TLS` posée l'emporte.
- **E30 — limite connue du contrôle D1** : une dépendance par chemin vers une crate qui n'est pas
  membre de l'espace de travail est comptée comme bibliothèque externe, sans être suivie. Pour le
  cœur, elle est refusée quand même (aucune dépendance permise à `coeur`) ; pour
  `coeur-adaptateurs`, elle passerait. À fermer avec S0.17 (empreinte du cœur), qui lit déjà ses
  dépendances.

## Fin de la vague B0b : fusion des voies (2026-11-19)

*Tenu par le rôle `harnais`, sur `foyer/fabrication`. Les écarts des voies restent dans
`ecarts-b0b-voie1.md` (V1-E…) et `ecarts-b0b-voie2.md` (V2-E…) ; la numérotation reprend ici à la
suite de B0a.*

- **E31 — fusion de la voie 1 dans `foyer/fabrication`** (voie 2 déjà fusionnée en avance rapide) :
  six fichiers en conflit, les deux apports gardés partout (contrôles PRF1 et HOM1 à côté d'AV1, R1,
  X1 et T1 dans `verify`) ; `Cargo.lock` résolu à la main sur la seule liste en conflit (dépendances
  d'`adaptateurs`), aucune version changée : le verrou fusionné passe `cargo metadata --locked`.
- **E32 — refus de démarrer sur les profils, branché (ferme V2-E13)** : le serveur valide le
  catalogue livré, fuseaux P14 compris, **avant** la base et l'écoute, à la date du jour en temps
  universel (`adaptateurs::profils::date_du_jour`, horloge lue hors du cœur) ; un échec passe par
  `refus` (78). Le journal de démarrage nomme les codes des profils validés, aucune valeur. Le
  refus sur un catalogue abîmé n'est pas joué sur le binaire (le catalogue est embarqué à la
  compilation, et aucune variable d'essai n'entre dans le programme livré) : il est prouvé par les
  tests de `adaptateurs/src/profils.rs`, l'ordre et le passage par `refus` par `s0-15.sh`.
- **E33 — une base et un login du harnais par arbre de travail (ferme V2-E31, V1-E32)** : comme le
  volume de compilation (E25), `devis_factures_app` reste au dépôt principal, et tout autre arbre ou
  clone a `devis_factures_app_<empreinte>` (base et login du même nom), pour **tous** les gates, pas
  le seul `integration` : chacun remet sa base à neuf, et deux arbres ne s'y croisent plus. Le rôle
  `devis_factures_proprietaire` reste commun (cluster) : il n'a ni login ni privilège, ses droits
  sont posés base par base par la migration 0003. Nouveau : `harness/oublier-arbre.sh` (volume, base
  et login d'un arbre, avant de le supprimer ; refusé sur le dépôt principal). La remise à neuf
  « après une passe de la voie 1 » (V1-E32) n'a plus lieu d'être.
- **E34 — PRF1 durci : la cellule « État » doit avoir la forme du point 5 (ferme la limite de
  V2-E11)**. Lecture retenue (réversible, à confirmer par le pilote) : une cellule est une suite de
  sous-valeurs séparées par « ; » ; la **première** commence par un fragment de la table de
  correspondance, éventuellement après une étiquette (« groupe : support ») qui ne nomme aucun
  état ; un fragment d'un ou deux mots (« 2026 », « support », « aucun ») est suivi d'une fin ou
  d'une ponctuation, jamais d'un mot ; un fragment de trois mots ou plus peut être suivi d'un
  complément (« aucun texte trouvé : champs libres de l'émetteur »). Une sous-valeur suivante qui ne
  commence pas par un fragment est une explication et ne peut contenir aucun mot d'état (2026,
  établi, recoupé, support, texte antérieur, renseigné, instruit, actif, inactif, [Choix]). La
  tournure « non proposée en première version » entre dans les fragments, comme « en attendant, … ».
  Limite qui demeure : le texte qui suit un fragment, dans la même sous-valeur, n'est pas lu
  (« recoupé. Facture réglée … : non renseigné » passe sur son premier fragment). Toutes les
  cellules actuelles des points 10 et 11 passent, sans retouche de l'ADR ni des profils.

## Sprint 0, stories de fin (2026-11-19)

### S0.18

- **E35 — FIS1 lexical : choix de lecture du lexique** (défauts annoncés, réversibles) : d'un nom
  d'identifiant, de mention ou de prélèvement, la phrase entière si elle a deux mots ou plus, et
  chaque sigle en majuscules qu'elle contient ; un mot seul en minuscules (« Adresse »,
  « Facture ») n'est pas retenu, n'étant pas propre à un pays. Les fuseaux (P14) et les voies du
  dispositif (P12) entrent au lexique. Liste à la main : CFA, FCFA, CGI, DGI, SECeF, e-MCF, MCF,
  OHADA. Les termes de deux caractères (FV, FT, FA, EV, ET, EA, NE, FR) se cherchent **en
  majuscules seulement** (« et », « fa » sont des mots) et pas devant « -chiffre » (« FR-004 » est
  une exigence du PRD) : la story demande « autre casse refusée », ce qui vaut pour les termes de
  trois caractères et plus. Le cœur n'est pas lu par le contrôle lexical (il lit les profils ; il
  est tenu par la suite commune et HOM1) ; les tests des crates lues le sont.
- **E36 — deux occurrences corrigées dans le code, pas dans le lexique** : une adresse d'essai en
  `.NE` (`domaine/src/identite.rs`, test de la voie 1) devient `.INVALID` ; l'assertion du code
  `NE` (`adaptateurs/src/profils.rs`, test du point 2) lit le code dans le catalogue.
- **E37 — FIS1 structurel, portée** : `Monnaie` et `Taux` se construisent dans `coeur/src/profil/`,
  dans leurs propres modules (constructeurs `pub(crate)`) et dans les tests ; une construction
  ailleurs dans le cœur, ou hors du cœur, est refusée. Colonnes « d'argent ou de taux » : nom qui
  contient montant, monnaie, devise, taux, prix, total, taxe, tva, remise ou solde. Liste fermée du
  contrat : un `enum` qui contient un terme du lexique, un code du dispositif (une lettre comprise)
  ou un taux d'un profil. Aucune table d'argent n'existe encore : le contrôle des migrations n'est
  éprouvé que sur des copies.

### S0.12

- **E38 — mécanisme générique, aucune donnée encore** : port `domaine::ecriture::DepotVersionne<T>`
  (insertion sous un identifiant, remplacement conditionnel à une version, l'un et l'autre
  atomiques), cas d'usage `application::ecriture::{creer_rejouable, modifier_depuis_version}`,
  traduction `df_http::erreurs::reponse_ecriture` (409 `ErreurConflit` avec `en_ligne` : version et
  vue de la donnée). Aucune route ne s'en sert : la première donnée modifiable (2.1, 3.1) apporte
  l'adaptateur sqlx, sa route et le scénario vivant de son 409 (le gate `contrat` exige qu'un code
  déclaré soit produit) ; le contrat ne porte encore que les schémas.
- **E39 — clé (compte, identifiant)** (défaut annoncé, réversible) : le port ne voit une donnée que
  par son compte ; un identifiant tiré par l'écran d'un autre compte n'existe pas pour celui-ci : sa
  modification rend le même 404 qu'une donnée absente, et sa création crée la donnée du compte qui
  écrit, sans heurt. Les tables de 2.1 et 3.1 prendront donc la clé primaire `(compte, id)`, à
  reporter dans « Données et flux » de l'architecture (document de conception : non modifié ici).
- **E40 — une création rejouée rend la réponse de la première fois tant que la donnée est en
  version 1** ; rejouée après une modification, elle est un conflit avec la version en ligne
  (l'écran montre les deux). Identifiant de création : UUID à tirets, casse indifférente, normalisé
  en minuscules (`IdentifiantDeCreation`, dans le domaine : même forme que l'`Identifiant` du cœur,
  écrite à part pour que le domaine ne dépende pas du cœur, E17). Une modification qui manque de
  version **et** d'identifiant valide liste les deux règles (400).
- **E41 — tests hors de `src/`** : les tests des cas d'usage sont dans `application/tests/ecriture.rs`
  (le contrôle H1 n'admet pas `tokio` dans `application/src`). Rouge d'abord : vu par sabotage des
  deux branches de conflit (cinq tests rouges), les tests ayant été écrits avec le code.

### S0.14

- **E42 — branches de la forge : le plancher seul** (consigne du pilote : minutes payantes), là où
  le critère de la story dit « seulement le plancher et `verify` ». Se renverse d'une ligne
  (`- run: bash harness/verify.sh` dans le job `plancher`) ; `verify` ne compile rien.
- **E43 — le crochet pre-push joue la suite complète** (Carnet : cinq gates sans navigateur, le
  reste à la forge) : ici la forge ne joue la suite que sur `main`. Il refuse une poussée dont
  l'arbre a des modifications suivies, ou qui ne pousse pas `HEAD` (la suite joue l'arbre de
  travail) ; une poussée de suppressions seules ne joue rien. Il n'est **pas installé** sur ce poste
  (`core.hooksPath` non posé : aucune poussée prévue) ; ses tests l'appellent directement, sur des
  copies, avec un verrou à part. Le crochet pre-commit de Carnet (secrets, format, verify) n'est pas
  repris : le plancher porte les secrets, et rien n'est formaté par un gate.
- **E44 — aucune analyse statique** dans les gates (Carnet : clippy et Opengrep) : le dossier de
  preuves le dit (`analyse_statique` du manifeste) au lieu d'un rapport vide. À décider en revue de
  jalon.
- **E45 — part forge NON prouvée** : rien n'est poussé, le workflow n'a jamais tourné ; sa forme est
  contrôlée par `s0-14.sh` (déclencheurs, actions figées sur les empreintes du workflow de Carnet,
  aucun secret, lecture seule). Non éprouvés : `bash harness/ci.sh` sur un runner `ubuntu-24.04`
  (images construites à froid, durée et minutes inconnues), l'archive des preuves. Restent aux
  humains : protection de la branche principale (T6), responsable et canal de signalement (T7). Les
  tests de S0.14 ont été écrits après les pièces : pas de passage rouge observé, sauf par les
  essais négatifs eux-mêmes (suite rouge, arbre modifié, autre commit que HEAD).

## Sprint 1 (2026-11-19)

*Tenu par le rôle `extracteur-couche` (tranche serveur et écrans de 1.1 et 1.2, sur demande du
pilote), sur `foyer/fabrication`. Numérotation à la suite.*

### Préalables

- **E46 — clé `(compte, identifiant)` des données modifiables : confirmée, tranchée par
  l'architecture pour `client`, appliquée au plus près ailleurs (ferme E39)**. L'architecture
  (Couche 3, « Modèle de données ») écrit pour `client` : « Unicité `(compte, identifiant)` », et fait
  citer un client par une clé étrangère composée `(compte, client)` → `client (compte, identifiant)` ;
  « Concurrence » écrit chaque écriture `… WHERE identifiant = … AND compte = …`. Elle n'écrit nulle
  part « clé primaire », et ni l'ADR-017 ni une autre fiche ne pose d'unicité de l'identifiant seul.
  Décision, **pour 3.1 et 2.1 seulement** : la table `client` (3.1) prend la **clé primaire
  `(compte_id, id)`**, **sans** unicité de `id` seul : c'est ce qui rend vraie la lecture d'E39 (un
  identifiant tiré par l'écran d'un autre compte crée la donnée du compte qui écrit, sans heurt ; une
  unicité de `id` seul ferait d'une création un indice de l'existence d'une donnée d'un autre).
  **`entreprise` (2.1) n'a pas d'identifiant propre** : l'architecture la dit « une par compte »,
  « compte (unique) » ; sa clé est donc `compte_id` seul, et le dépôt versionné de S0.12 y est
  employé avec le compte pour toute clé (la création n'y est pas rejouable par identifiant : elle est
  « enregistrer », avec version). Les autres tables à identifiant tiré par l'écran (`devis`,
  `brouillon_facture`, `prestation`, que rien ne cite selon l'architecture) suivront vraisemblablement
  la même règle : **à confirmer avec leurs stories**, rien n'est tranché ici pour elles. Écart à
  reporter dans « Données et flux » et le modèle de données de l'architecture (document de
  conception : non modifié ici). Se renverse avant 2.1 et 3.1 sans migration à défaire (aucune de ces
  tables n'existe).
- **E47 — branches de la forge : plancher et `verify` (ferme E42)**, comme le dit le critère de
  S0.14 : une ligne `- run: bash harness/verify.sh` dans le job des branches (`verify` ne compile
  rien, aucune minute de compilation de plus) ; test `@happy` de `s0-14.sh` et paragraphe « Sur la
  forge » d'`AGENTS.md` alignés. Rien n'est poussé : la part forge reste non prouvée (E45).

### 1.1 Créer son compte

- **E48 — une demande d'inscription, une transaction, sans changement de rôle** : l'accès de
  plateforme énuméré `Inscription` lit et écrit les tables globales `compte` et `jeton_lien` en tant
  que login, puis pose le compte de l'adresse (`df.compte`) dans la même transaction pour compter ses
  messages et déposer le sien (politique forcée de `courriel_sortant`). En mode `role`, la transaction
  ne prend pas le rôle du propriétaire : celui-ci n'a aucun droit sur les tables de l'identité
  (créées en 0002, avant les droits par défaut de 0003). Prouvé dans les deux modes (`integration`).
- **E49 — `DF_ADRESSE_PUBLIQUE`, nouvelle variable** (défaut annoncé, réversible) : seule base des
  liens écrits dans un courriel, jamais tirée d'une requête (en-tête `Host`). **Absente** : le serveur
  démarre, le journal le dit, et l'inscription répond **503** (refus nommé, pas un succès muet) ;
  **mal formée** : refus de démarrer (78). `https://` exigé, `http://` seulement vers la machine même
  (`127.0.0.1`, `localhost`, `[::1]` : la répétition du déploiement écoute en IPv6). Posée par
  `serve.sh` et `e2e-smoke.sh`, et par `deployer.sh` dans le `.env` de l'instance (ajoutée une fois au
  `.env` d'une instance déjà déployée, qui n'est sinon jamais réécrit). AGENTS.md et `.env.example`
  la décrivent.
- **E50 — garde-fou de l'inscription ouverte, compté en base (ferme V1-E33)** : au plus un message
  par adresse toutes les 15 minutes, cinq par 24 heures (ADR-005), comptés dans la file parmi les
  messages « confirmation » et « compte existant » du compte qui porte l'adresse ; au plafond, la
  réponse est la même et rien ne part (pas de 429). Limite nommée : les messages d'un compte en
  attente effacé à l'échéance ne comptent plus (ils ont tous plus de 24 heures, E52), et ceux d'un
  compte fermé non plus (une réinscription après fermeture, 1.6, repart de zéro).
- **E51 — limite par adresse réseau des routes ouvertes : toujours non construite (V1-E23
  demeure)**. Le critère `@security` « essais répétés freinés » de 1.1 est tenu par le garde-fou par
  adresse, en base ; un second rideau par adresse réseau dépend du frontal de la cible (T4) et
  vivrait en mémoire (ADR-005 : second rideau seulement). À reprendre avec la cible.
- **E52 — compte en attente effacé** (ADR-005 : « à l'échéance de son lien, au premier passage de la
  tâche du serveur ou à la demande d'inscription suivante pour cette adresse ») : une tâche du serveur
  (`lancer_menage`, au démarrage puis toutes les dix minutes, **indépendante de l'envoi SMTP**) efface
  les comptes en attente créés depuis plus de 24 heures sans lien de confirmation valable ; une
  nouvelle demande efface d'abord le compte en attente échu de son adresse. Ses messages partent avec
  lui (clé étrangère en cascade). **Seul le dernier lien de confirmation vaut** (une nouvelle demande
  retire les précédents) : la règle de 1.3 est appliquée ici dès 1.1 ; un compte en attente vit donc
  24 heures après sa dernière demande.
- **E53 — le jeton du lien est lu après « # » et retiré aussitôt de la barre d'adresse**
  (`history.replaceState`) : il ne reste ni dans l'historique ni dans une capture ; une page
  rechargée ne l'a plus et dit « ouvrez le lien reçu ». Un mot de passe refusé (400) ne consomme pas le
  lien ; un lien échu ou utilisé propose d'en demander un nouveau.
- **E54 — adresse électronique bornée à 254 octets** (architecture, « Longueurs maximales des
  textes » : seule exception au compte en caractères) ; le domaine comptait 254 caractères depuis
  S0.8.
- **E55 — parcours de référence** : FC-1 (premier usage) ouvre le parcours du banc, joué par `e2e`,
  `visuel` et `doc-vivante`. Le message de confirmation naît pendant le parcours : un **guetteur** de
  `parcours.sh` lit son lien dans la base d'essai (même accès réservé au harnais, `docker exec … psql`,
  toutes les 0,5 s, deux minutes au plus) et le dépose dans `harness/parcours/sortie/` (ignoré par
  git), où le parcours l'attend. Le film s'appelle `premier-compte` et remplace celui du banc, dont il
  garde toutes les étapes. Le film du domaine d'exemple n'est pas rejoué (inchangé).
- **E56 — goldens neufs, pris par le gate, à relire par un humain** : `parcours-inscription.png`,
  `parcours-message-parti.png`, `parcours-confirmer.png`. Aucun golden existant n'est réécrit :
  `parcours-accueil.png` est désormais pris après la confirmation (accueil vide), à l'identique
  (0,000 %).
- **E57 — rouge d'abord** : observé sur ébauche pour le domaine (4 tests) et l'application
  (4 tests) ; les tests d'intégration, de contrat et le parcours ont été écrits avec leur code, sans
  passage rouge observé.
- **E58 — dû par la Definition of Done, non fait ici** : la section « Données et flux » de
  l'architecture gagne le **compte en attente** (adresse seule, effacé 24 heures après sa dernière
  demande) et le message **« un compte existe déjà »** (sans lien) ; aucun flux nouveau (SMTP déjà
  listé). Document de conception : à reporter par le pilote.

### 1.2 Se connecter, se déconnecter, retrouver ses données

- **E59 — la session lue rend l'adresse du compte** (`SessionVue` : `etat` et `adresse`), pour
  « Mon compte » ; ajout seul, le champ `etat` est gardé (ADR-014). Cas d'usage `AdresseDuCompte`.
- **E60 — `Cache-Control: no-store` sur toute réponse de l'API et sur toute page HTML de `/app/`**
  (« pages protégées non gardées en mémoire par le navigateur ») ; les fichiers des îlots gardent
  leur cache. Et, côté écran, une page protégée rendue depuis le cache de pages du navigateur est
  cachée puis revérifiée (îlot `Garde`), « Mon compte » efface l'adresse quand la page est quittée.
  À revoir avec le service worker (4.3, ADR-009) : il gardera lui-même la coquille, l'en-tête ne
  l'en empêche pas.
- **E61 — « verrou après 5 échecs, visible à l'écran sans dire si le compte existe »** : le service
  garde sa réponse unique (ADR-005 : identique, compte ou non, verrouillé ou non) ; le verrou est un
  **état de l'écran**, dit au cinquième échec de la page, pour toute adresse, existante ou non. Il ne
  survit pas à un rechargement de la page, le verrou en base, lui, demeure.
- **E62 — pages publiques sans barre basse** (inscription, message parti, confirmation, connexion) :
  ses deux écrans demandent une session. **Accueil protégé** (îlot `Garde` : renvoi à la connexion
  sans session). Le test du gabarit (S0.7, `gabarit.mjs`) mesure l'accueil avec une **session
  simulée par le harnais** (la lecture de la session est servie par Playwright ; le reste par le
  programme) : il n'a pas de compte. L'audit d'accessibilité porte sur les pages publiques.
- **E63 — goldens réécrits, à relire** (et pas seulement neufs) : `gabarit-360`, `parcours-accueil`,
  `parcours-introuvable` (la barre basse gagne « Mon compte »), `parcours-inscription`,
  `parcours-message-parti`, `parcours-confirmer` (les pages publiques perdent la barre basse ;
  « J'ai déjà un compte » sur l'inscription) ; supprimés puis repris par le gate en mode
  `compare`, jamais par `DF_VISUAL_MODE=capture`. **Neufs, à relire** : `parcours-compte` (l'adresse,
  tirée au hasard à chaque passage, est masquée d'un aplat), `parcours-connexion`,
  `parcours-connexion-erreur`, `parcours-connexion-verrou`.
- **E64 — le parcours n'évalue plus de fonction dans la page** (`waitForFunction`) : la CSP des pages
  le refuse, et c'est voulu ; les attentes sont lues depuis le parcours. Premier passage `e2e` de 1.2
  rouge pour cette seule cause, vert au second.
- **E65 — « session arrivée à échéance pendant une saisie »** : aucun écran de 1.2 n'a de saisie
  enregistrée ; joué sur « Mon compte » (cookies effacés, puis « se déconnecter » : 401, renvoi à
  `/app/connexion/?fin=session`, message). Le client unique ne renvoie ainsi qu'une page dont la
  session a été vérifiée à l'ouverture. « Champs vides » est dit par l'écran, avant tout envoi.
- **E66 — rouge d'abord** : le cas d'usage `AdresseDuCompte`, l'intergiciel `sans_cache` et le
  parcours ont été écrits avec leurs tests, sans passage rouge observé du code (le rouge vu est celui
  d'E64, une faute du parcours). Aucune donnée nouvelle : « Données et flux » inchangée.

### Fin du Sprint 1 (1.1 et 1.2)

- **E67 — retrait du domaine d'exemple du kit : dû par E2, non fait dans cette passe**. E2, AGENTS.md
  (« retiré quand le premier domaine métier le remplacera ») et `database/tables-globales.txt` le
  donnent à 1.1 ; la consigne du Sprint 1 nomme E39 et E42 pour préalables, pas E2, et le retrait
  n'est pas une étape de couche de 1.1. Inventaire relevé : domaine (`Tache`, port, `TITLE_MAX`),
  application (quatre cas d'usage, leurs tests), adaptateurs (dépôt CQRS, section `cqrs` du binaire
  `integration`), `http` (`taches.rs`, catalogue, document, test de santé), une **migration neuve**
  (0001 ne se modifie pas), `frontend-taches/`, `public/index.html` et `public/ilot-taches/`, le
  contrat (scénarios, client régénéré), le harnais (`e2e-smoke.sh`, `serve.sh`, `run-visual.sh` et
  `visual.mjs` avec **deux goldens existants**, `run-demo.sh` et `record-taches.mjs` avec **un
  film**), `plancher.sh`, `verify.sh` (R1), `fis1.py`, les tests de **cinq stories du socle**
  (`s0-2`, `s0-3` : compression, journal et en-têtes jouent l'îlot et `/api/taches` ; `s0-6`, `s0-7` :
  leurs fixtures R1 et X1 sont dans l'îlot ; `s0-18`), les **vrais scripts de déploiement**
  (`deployer.sh` et `revenir.sh` attendent `/api/taches`) et la répétition (`repeter-deploiement.sh` :
  donnée témoin, panne). **Trois choix qu'aucun document ne fait**, à trancher avant : ce que sert `/`
  sans l'îlot (redirection vers `/app/` ?), ce qui remplace le contrôle « panne de la base → 500
  générique » (la santé rend 503), et ce que le smoke joué contre un hébergeur réel peut laisser
  derrière lui (une inscription laisse un compte en attente 24 heures). Les mentions « retiré par la
  story 1.1 » (`database/tables-globales.txt`, `http/src/catalogue.rs`, `http/src/lib.rs`, étiquette
  `taches` du contrat, `AGENTS.md`) sont désormais fausses ; non retouchées ici.
- **E68 — durées et plafonds de l'identité écrits en constantes**, pas en réglages de
  l'environnement : session de 30 jours glissants (`SESSION_DUREE_S`), lien de confirmation de
  24 heures (`CONFIRMATION_DUREE_S`), garde-fou d'envoi (15 minutes, cinq par 24 heures :
  `ENVOI_ESPACEMENT_S`, `ENVOIS_PAR_JOUR`), verrou (5 échecs, une minute doublée, une heure au plus).
  L'ADR-005 (amendement 2) les dit « chacun un réglage de l'environnement », et 1.2 dit des 30 jours
  « réglage, pas une valeur en dur ». Les valeurs sont celles de l'ADR ; le câblage par
  l'environnement (avec refus de démarrer d'une valeur illisible) est à faire, avant une instance en
  ligne.
- **E69 — `DF_ADRESSE_PUBLIQUE` prouvée sur le site déployé** : la répétition du déploiement vérifie,
  après le premier passage, que l'inscription répond 202 et non 503 (la variable a traversé `.env` et
  `lancer.sh`). Le smoke public (hébergeur réel) ne crée pas de compte.
- **E70 — parcours, retour en arrière** : la déconnexion remplace l'entrée de « Mon compte » dans
  l'historique ; le parcours passe donc par l'accueil puis revient à « Mon compte » avant de se
  déconnecter, et fait deux retours, pour atterrir sur une page qui a montré l'adresse.
- **E71 — `PROJET.md` non mis à jour** (consigne du pilote) : position, gates et mesures de 1.1 et
  1.2 sont à y reporter par le pilote (durées : 1.1 de 05:19 à 05:46, 1.2 de 05:46 à 06:05, le
  2026-11-19, passes `ci.sh` comprises).

### Sprints 1 et 2 — rapprochement des voies, fin du Sprint 2 (2026-11-19)

*Les écarts des voies restent dans leurs fichiers (`ecarts-s12-voie1.md` S12V1-E1 à E18,
`ecarts-s12-voie2.md` S1V2-E1 à E21) ; ceux du rapprochement et de la fin du Sprint 2 suivent ici,
à la suite d'E71.*

- **E72 — fusion de `foyer/s12-voie1` dans `foyer/fabrication`** (`--no-ff`). Conflits réglés :
  lignes `mod` (les deux voies gardées) ; catalogue des routes, `paths(...)` et étiquettes du
  document (2.1 et 1.3, 3.1 à 3.3 gardés, les quatre routes `taches` que la voie 1 portait encore
  retirées, E67) ; `run-integration.sh` (les sept fichiers de test) ; `http/tests/contrat.rs` : les
  deux voies avaient écrit la même preuve vivante « champ inconnu sur une route de compte » ; celle de
  la voie 1 est gardée (compte à part, `session_corps`, jouée après le jeu), celle de la voie 2
  retirée, son contrôle « au moins une route » repris ; scénarios de 2.1 et de la voie 1 réunis, ceux
  de `taches` retirés. Le document et le client sont **régénérés** (`run-contract.sh --regenerer`),
  pas fusionnés ; `public/app/` est **reconstruit** en entier (14 pages). La vitrine garde trois
  films (FC-5, clients, et FC-1 de la voie 2) ; la carte des tâches, que la voie 1 portait encore,
  est retirée (E67). Barre basse et `AVIS-TIERS.md` :
  fusion sans conflit. `parcours-compte.png`, réécrit par les deux voies (lien « Mon entreprise »,
  bloc « changer de mot de passe ») : aucun des deux n'est juste après fusion ; retiré, repris par
  le gate `visuel` en mode `compare` (golden absent), **à relire**. Migrations 0050, 0051 et 0100
  coexistent (`reset` rejoue tout dans l'ordre ; `integration` et `contrat` verts sur la base
  remise à neuf).
- **E73 — 1.3 lit ses durées par les réglages** (S12V1-E1, S1V2-E10) : la validité du lien « mot de
  passe oublié » est `domaine::reglages::identite().lien_mot_de_passe_s`, et non plus la constante
  `NOUVEAU_MOT_DE_PASSE_DUREE_S` (qui reste le défaut, lue par les tests seulement) ; les plafonds
  d'envoi passaient déjà par `envoi_permis`, qui lit les réglages ; le verrou du « mot de passe
  actuel faux » passe par `noter_echec`, idem.
- **E74 — le domaine reprend le cœur** (décision E12 de l'architecture v0.9 ; S1V2-E12, S12V1-E13,
  E17, E40) : `domaine` déclare `coeur`, et lui seul. `entreprise` et `clients` construisent leurs
  textes par `coeur::commun::TexteBorne` (leurs maxima et leurs phrases de refus restent à eux ; les
  copies de la règle sont retirées), `IdentifiantDeCreation` enveloppe `coeur::commun::Identifiant`
  (sa copie de l'analyse est retirée). Le contrôle `@security` de S0.4 devient « aucune dépendance
  hors de `coeur` » (manifeste et verrou résolu), avec un témoin : `domaine → coeur-adaptateurs`
  est rouge ; D1 suit (le domaine ne peut tirer que `coeur`, plus `coeur-adaptateurs`). Le cœur ne
  change pas : version, empreinte et HOM1 inchangés. Les refus restent des phrases (`corps_invalide`,
  S1V2-E13) : le code `texte_trop_long` du cœur est lu, pas transmis.
- **E75 — goldens repris après la fusion** (S12V1-E17, S1V2-E18), chacun retiré puis réécrit par le
  gate `visuel` en mode `compare` (golden absent), jamais par `DF_VISUAL_MODE=capture`, **à relire** :
  les six restés sous la tolérance alors que leur rendu avait changé, `gabarit-360`,
  `parcours-accueil`, `parcours-introuvable` (« Clients » dans la barre basse), `parcours-connexion`,
  `-erreur`, `-verrou` (lien « mot de passe oublié ») ; `parcours-compte` (E72 : lien « Mon
  entreprise » et bloc « changer de mot de passe » réunis) ; et, **en plus de la consigne**, les trois
  de « Mon entreprise » (`parcours-entreprise-vide`, `-erreur`, `-remplie`), écrits par la voie 2
  sans « Clients » dans la barre basse, et qui s'écartaient de 0,2 % après la fusion (sous la
  tolérance). Second passage : les 24 goldens à 0,000 %.
- **E76 — module de mesure du kit retiré du programme livré** (architecture v0.9, « le code doit
  revenir », point 2 ; V1-E10, V1-E31). Partent : `domaine::{chiffrement, personne}`,
  `application::personne`, `adaptateurs::{chiffrement, personne}` et son test, `df_http::mesure`, le
  montage dans `main` et le champ `AppState::mesure`, les variables `DF_CHIFFREMENT` et
  `DF_OPENBAO_*`, les dépendances `aes-gcm`, `base64` et `reqwest` (37 paquets sortent du verrou,
  `hyper`, `quinn`, `tower`… compris), `database/mesure/`, la ligne `personnes` des tables globales,
  OpenBao du harnais (`ensure_openbao`, `reset_schema_mesure`). Partent aussi les restes du kit que
  seul ce module employait (E67 les avait gardés pour lui) : `IdGenerator`, `UuidGenerator`,
  `application::Error` et sa conversion, `df_http::err_response` ; `Clock` et `RealClock` restent
  (la santé). **Migration 0052** (`retirer_personnes`) : `DROP TABLE IF EXISTS personnes` ; sa
  réversion **ne recrée rien** : aucune migration suivie n'avait posé la table (le harnais la
  créait à part), une base livrée ne l'a jamais eue, et la recréer laisserait, après un retour
  complet, une table qu'aucune migration antérieure ne défait. **Gate `chiffrement` retiré** (et
  `harness/e2e-chiffrement.sh`) : le port `Chiffreur` n'avait pas d'autre objet dans le projet
  (architecture, K11 : « rien en première version ») ; dit dans `AGENTS.md`. Le chiffrement au
  repos reste l'écart ouvert de l'ADR-014 (T5). Témoin `@security` dans `e2e` : un serveur lancé
  avec `DF_CHIFFREMENT=clair` répond à `POST /api/personnes`, `GET /api/personnes/{id}` et
  `GET /api/mesure/compteurs` exactement comme à une adresse inconnue de même méthode (405, 404).
- **E77 — plancher : clippy et analyse des injections SQL, en rapport** (plan de vulnérabilités § 2,
  architecture v0.9, « le code doit revenir », point 3 ; E11, E44). **Clippy** : composant de la
  chaîne figée (1.97.0), ajouté à l'image du plancher, reconstruite d'elle-même quand son Dockerfile
  change (empreinte en étiquette) ; toutes les crates, toutes les cibles, lints par défaut **et
  `clippy::pedantic`** (le « mode strict » du plan, lu comme le jeu le plus large, en avertissements
  tant qu'il ne bloque pas) ; `rapports/plancher/clippy.json` : version, commit, date, nombre par
  lint, liste (fichier, ligne, lint, message). Un code qui ne compile pas fait échouer le gate ; un
  avertissement, non. Premier relevé (commit `0607640`) : **367 avertissements, 0 erreur**, dont 132
  `must_use_candidate`, 76 `missing_errors_doc`, 27 `cast_lossless`, 18 `doc_markdown`, 18
  `many_single_char_names`, 16 `cast_possible_truncation` (à trier en revue de jalon ; aucun n'est
  corrigé ici). **Injections SQL** : `harness/plancher/injections-sql.py` (bibliothèque standard),
  rapport `injections-sql.json` : tout appel `sqlx::query*` dont le premier argument n'est pas un
  littéral, et tout `format!`, concaténation ou `concat!` qui porte un mot clé SQL ; classé
  « constante » (seuls des noms en capitales sont interpolés : liste de colonnes, clause commune) ou
  « à relire ». Premier relevé : **programme livré, 8 relevés, tous « constante »** (`COLONNES` dans
  `compte`, `clients`, `entreprise` ; `SANS_LIEN_VIVANT` dans `inscription`), **0 à relire** ; tests :
  11 (`proprietaire.rs` crée ses tables d'essai par nom ; `cloisonnement.rs`, 1.4, lit les tables du
  propriétaire par leur nom tiré du catalogue). Témoin `@negative` dans S0.2 (une valeur interpolée
  est relevée « à relire », le littéral lié ne l'est pas). **Conséquences** : clippy compile, le
  plancher devient un **gate lourd** (`AGENTS.md`) ; `DF_PLANCHER_CLIPPY=0` le saute (le rapport le
  dit) : les copies du dépôt des tests de S0.2, et la forge sur une branche autre que `main` (où
  « rien ne compile » reste vrai ; sur `main`, `ci.sh` le joue). Les deux rapports entrent au dossier
  de preuves. **Défaut trouvé en passant** : la fusion des inventaires npm (`fusion-npm.mjs`) vidait
  la tête avant de la relire ; depuis le retrait de l'îlot d'exemple (un seul paquet, E67),
  l'inventaire npm fusionné était **vide** (« 0 composant »). Corrigé, et un témoin `@happy` de S0.2
  exige des composants.

### Story 1.4 — chacun ne voit que ses données (2026-11-19)

- **E78 — générateur de scénarios croisés** (S12V1-E15 : les contrôles de 1.4 tenus à la main par
  3.1 à 3.3 ; le générateur leur restait dû). Dans `http/tests/contrat.rs` (couche H de la story,
  joué par le gate `contrat`), **produit depuis le document** : pour chaque route de portée
  « Compte » dont le chemin porte `{id}`, un cas par méthode ; la donnée de B est créée par la
  **route sœur** (`POST` sur le chemin sans `{id}`, dont l'exemple porte `id`, identifiant tiré à
  neuf, une donnée par cas) ; A rejoue la route sur elle, avec l'exemple du document pour corps,
  et reçoit **exactement** la réponse d'une donnée absente (même code, mêmes octets du corps), un
  4xx ; la donnée de B, relue par B, est inchangée (mêmes octets). Pour chaque **liste** de compte
  (`GET` sans `{id}` dont la réponse est un tableau, ou un objet qui en porte un, `$ref` suivies),
  aucune donnée de B n'apparaît chez A. Une route à identifiant que le générateur ne sait pas
  nourrir (pas de création sœur) **fait échouer** le gate, en la nommant : jamais un saut muet.
  Aujourd'hui : 2 routes (`client_lire`, `client_modifier`) et 1 liste (`clients_lister`). Les
  scénarios croisés écrits à la main par la voie 1 restent (ce sont aussi des codes déclarés). Aucune
  route `DELETE` à identifiant n'existe encore : le **témoin** (document d'essai, une ressource
  « choses » avec lecture, modification et suppression) prouve qu'une suppression reçoit son cas
  sans être écrite, et qu'une route sans création sœur est refusée (trois manques nommés).
  `run-contract.sh` dit le nombre de cas produits. L'identité de l'entreprise (une par compte, sans
  identifiant dans le chemin) n'entre pas dans le générateur : son cloisonnement est prouvé par le
  dépôt (2.1, `entreprise.rs`) et par le parcours de FC-1 (B n'a pas d'entreprise, 404).
- **E79 — test croisé par dépôt, sur toutes les tables du propriétaire** (couche Ad) :
  `adaptateurs/tests/cloisonnement.rs`, ajouté au gate `integration`, **deux modes**. Quatre classes :
  `@happy` A ne voit que ses fiches et son entreprise (nom de client partagé avec B compris) ;
  `@negative` chaque fiche de B, lue ou modifiée par A, répond `Introuvable`, comme une fiche absente,
  et reste en version 1 ; `@edge` compte vide (liste vide, pas d'entreprise), fiche tout juste créée
  par B cherchée par A dans la foulée, même nom chez A et chez B (deux fiches, chacune chez son
  propriétaire) ; `@security` **chaque table non globale** (liste lue dans le catalogue de la base,
  moins `tables-globales.txt` : une table neuve y entre sans qu'on l'écrive), relue sans clause depuis
  la transaction de B, ne montre aucune ligne d'un autre compte, et au moins deux tables sont
  peuplées pour A (le contrôle ne passe pas à vide). Le nom de table interpolé vient du catalogue :
  relevé par l'analyse des injections SQL, dans les tests (E77).
- **E80 — FC-4 au banc** (`harness/parcours/fc4.mjs`, lancé par `parcours-suite.sh` sur deux comptes
  neufs du jeu d'essai, E et F) : `e2e` (deux navigateurs ; B ne voit dans sa liste que son client du
  même nom ; la fiche de A, ouverte par son adresse puis dans « modifier », répond comme une fiche
  absente, sans rien en montrer ; par le service, modification et lecture de la fiche de A : 404,
  corps identique à une fiche absente ; un champ « propriétaire » : 400 ; la fiche de A intacte, vue
  par A) ; `visuel` : **golden neuf, à relire**, `parcours-fiche-d-un-autre` (la fiche de A vue par
  B) ; le golden de la page « introuvable » du gabarit existe déjà (`parcours-introuvable`) ;
  `doc-vivante` : film neuf `cloisonnement`. Aucun écran nouveau. **Films rejoués** : la doc vivante
  refilme tout ; `premier-compte`, `acces-perdu` et `clients` sont réécrits (barre basse et lien
  « mot de passe oublié » de la fusion compris), la vitrine régénérée (quatre films).
- **E81 — rouge d'abord** : observé pour le générateur (bouchon rendant un plan vide : les trois
  tests du générateur rouges, puis verts une fois écrit) ; non observé pour le test croisé par dépôt
  ni pour FC-4, verts au premier passage (le cloisonnement existait depuis S0.9 et 3.1 : 1.4 le
  prouve, elle ne le construit pas). Le premier passage du générateur sur le vrai document était
  rouge pour une autre raison : la liste des clients est un objet qui porte un tableau
  (`ListeClients`), pas un tableau ; le repérage suit désormais les `$ref`.
- **E82 — `PROJET.md` non mis à jour** (consigne du pilote) : position (fin des Sprints 1 et 2),
  gates (`chiffrement` retiré, `plancher` lourd), mesures et avis de la tête sont à y reporter par le
  pilote. « Données et flux » de l'architecture : 1.4 n'ajoute aucune donnée ; le flux vers OpenBao
  y est à retirer (E76), document de conception non modifié.
- **E83 — après la première barrière verte** (`ci.sh` vert à `12bd2ff`), deux reprises : (1) le
  générateur de 1.4 ne reconnaissait que `{id}` ; une route de compte dont l'identifiant porte un
  autre nom (`{chose_id}`) serait passée pour une route sans identifiant, **sans cas croisé** : tout
  paramètre de chemin autre que `{id}` sur une route de compte est désormais un **manque nommé**
  (le gate échoue), avec son témoin. (2) L'image du plancher n'avait pas `build-essential` ni
  `pkg-config` (l'image Rust du projet les a) : clippy n'avait tourné que sur un volume de
  compilation déjà chaud ; sur un clone neuf, la compilation des crates qui demandent un compilateur
  C aurait échoué. Ajoutés (l'image se reconstruit d'elle-même, E77). Et `AGENTS.md` ne cite plus
  `IdGenerator` parmi les ports du domaine (retiré par E76).

## Fin du Sprint 3 : rapprochement des voies (2026-11-19)

*Tenu par le rôle `harnais`, sur `foyer/fabrication`. Les écarts des voies restent dans
`ecarts-s3-voie1.md` (S3V1-E…) et `ecarts-s3-voie2.md` (S3V2-E…) ; la numérotation reprend ici à la
suite d'E83.*

- **E84 — fusion de `foyer/s3-voie2` (`92200cb`) dans `foyer/fabrication` (`d631e42`)**, les deux
  apports gardés partout : lignes `mod` (`domaine`, `application`, `adaptateurs`, `http`), import du
  catalogue des routes, étiquette « entreprise » du document (identité, pays et régime, logo), jeu et
  champs de `http/tests/contrat.rs` (brouillons et réglage de la voie 1, compte du logo de la voie 2),
  `--test` de `run-integration.sh` (`devis`, `suivi`, `reglage`, `recherche`, `emission`, `logo`),
  commentaires d'`application/Cargo.toml`, et la page « Mon entreprise » : identité, puis pays et
  régime, puis logo. `Cargo.lock` fusionné sans intervention git (union : `unicode-normalization` de
  la voie 1, `image` et `jiff-tzdb` de la voie 2), aucune version changée, aucune régénération du
  verrou. `harness/tests/lib.sh` : le correctif S3V2-E17 (copies `df-socle-<pid>.*`, ménage limité au
  script) est la version fusionnée ; aucun script de la voie 1 n'utilisait l'ancien motif.
  `openapi/api.json` et `frontend/src/genere/api.ts` régénérés (`run-contract.sh --regenerer`),
  `public/app/` reconstruit en entier (`npm run build`, en conteneur).
- **E85 — migrations 0200 à 0202 et 0300 à 0301 : aucune retouche.** Vérifié : `document_emis.client`
  est un `UUID` sans clé étrangère (ADR-017 amendée) ; aucune table en ajout seul (`document_emis`,
  `certification`, `echeance_conservation`, `image_emise`, `image_document`) ne cite `devis`,
  `ligne_devis`, `client`, `entreprise` ni `logo_entreprise` (effaçables) ; le contrôle G2E tire la
  liste des tables en ajout seul des migrations (rien d'écrit à la main) et le gate `integration`
  relit la règle dans le catalogue d'une base qui porte les deux séries : verts. Reste à brancher
  (4.7, pas un défaut de la fusion) : le profil de l'émetteur est encore un paramètre du cas
  d'usage d'émission (S3V2-E3) ; il se lira dans `entreprise.pays` et `entreprise.regime` (0201).
  `document_emis.profil_code` est un `VARCHAR(8)`, `entreprise.pays` un `TEXT` : même domaine de
  clés (codes du catalogue livré), la borne de 8 se vérifiera au branchement.
- **E86 — goldens repris par le gate `visuel` (golden absent, mode `compare`, jamais
  `DF_VISUAL_MODE=capture`), second passage à 0 %, à relire** : `parcours-entreprise-logo` (barre
  basse avec « Devis », bloc « Mon pays et mon régime » au-dessus du logo) ;
  `parcours-pays-et-regime-vide` et `parcours-pays-et-regime-rempli` (le bloc « Logo » paraît sous
  le réglage). Inchangés à 0 % : `parcours-entreprise-erreur` et `parcours-entreprise-remplie`
  (versions de la voie 1 gardées : le logo, poussé par le réglage, est sous la ligne de flottaison ;
  les réécritures de S3V2-E14 n'ont plus lieu d'être) et `parcours-entreprise-vide`.
- **E87 — doc vivante** : le film de FC-1 (`premier-compte`) est refilmé sur l'arbre fusionné (accueil
  de 7.1 et logo de S4 dans le même parcours) ; les autres films, réencodés par le même passage avec
  leurs seuls minutages changés, sont remis à leur version commitée (comme S3V2-E21 : conflits
  binaires évités avec la voie du Sprint 4) ; la vitrine réassemblée (neuf films).

## Sprint 4 : rapprochement de la voie 1 et préalables de 4.7 (2026-11-19)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s4-voie1.md` (S4V1-E…) ; la numérotation reprend ici à la suite d'E87.*

- **E88 — fusion de `foyer/s4-voie1` (`e03f5f1`) dans `foyer/fabrication` (`db2eef3`)**, les deux
  apports gardés partout : lignes `mod` (`domaine`, `application`, `adaptateurs`, `http`), import du
  catalogue des routes (`chiffrage`, `identifiants` et `logo`), étiquettes « entreprise » (identifiants
  et références bancaires, logo) et « clients » du document, `--test` de `run-integration.sh` (`emission`,
  `logo`, puis `identifiants`, `prix`), aides de `http/tests/contrat.rs` (dépôt du logo, puis
  `identifiant_valide` et `devis_chiffre`). Page « Mon entreprise » : identité, pays et régime, puis
  **identifiants** (ils viennent du régime choisi), puis logo ; choix réversible. `Cargo.lock` : la voie
  n'y touchait pas, inchangé. `openapi/api.json` et `frontend/src/genere/api.ts` régénérés
  (`run-contract.sh --regenerer`), `public/app/` reconstruit en entier (`npm run build`, en
  conteneur). Migrations 0400 à 0404 sans retouche (aucune ne cite une table en ajout seul). Gate
  `visuel` sur l'arbre fusionné : **aucun golden repris**, tous à 0 % (les blocs neufs sont sous la
  ligne de flottaison des prises existantes).
- **E89 — mentions et références bancaires par régime (S3V2-E19, S4V1-E7 ; décision du pilote,
  défaut réversible).** Le profil du Niger passe en **révision 3** : champ `regimes` (absent = tous)
  sur `P5 references_bancaires` (« de l'émetteur qui facture la taxe », compl. 1.2, art. 366) et sur
  deux mentions de la liste `P7 mentions arrete_000155`, « total hors TVA » et « taux et montant de
  la taxe » (sous le forfait : « mêmes mentions moins tout ce qui touche la TVA », compl. 3.1 ; délit
  de l'art. 832-c, G8), chacune réservée aux deux régimes du profil qui facturent la taxe
  (`facture_taxe = true` au profil). Une mention d'une liste P7 est un texte, ou une table `{ texte,
  regimes }`. Lecteur du cœur `coeur::emission::mentions_du_document(profil, type, régime, date)` :
  mentions renseignées du type, dans l'ordre du profil, filtrées par le régime, provenance « P7
  mentions <id> » ; un `regimes` qui n'est pas une liste ne vaut pour aucun régime (échoue fermé).
  Le contrôle d'avant le scellement refuse une mention du profil écrite hors de ses régimes
  (interdiction `mention_hors_regime`, nommée). **Limite nommée** : ce contrôle se fie à la
  provenance que porte le texte (« P7 mentions <id> ») et à son texte exact ; une mention recopiée
  sans provenance n'est vue que par les interdictions du régime (`mention_de_la_taxe`). La zone des
  références bancaires absente au forfait est prouvée par un test de l'application sur le profil
  livré, pas à l'écran (le parcours `identifiants` joue le premier régime, qui facture la taxe). Le gabarit (5.1) n'existe pas encore : il prendra
  ses mentions de ce lecteur ; l'écran filtre déjà la zone des références (`references_demandees`,
  inchangé, prouvé sur le profil livré : présente aux deux régimes de taxe, absente au forfait).
  **Restent à trancher** (rien d'inventé) : « le cas échéant « exonéré » » (touche la TVA, non
  nommée par la décision ; **déduit du code, non joué par un test** : écrite sous le forfait, le
  contrôle `mention_de_la_taxe` la refuserait, puisqu'elle reprend le libellé « Exonéré » d'un
  traitement qui facture la taxe ; une facture du forfait bâtie sur le lecteur ne se scellerait
  donc pas : **à trancher avant 4.7**) ; `P7 mentions art_366` (« les sept mentions de l'art. 366 », mentions
  de facture **de TVA** selon le complément, texte qui ne les énumère pas : le lecteur n'en rend
  aucune, il faudra les énumérer avec leurs régimes) ; la fixture (franchise : « total hors taxe et
  taxe par taux » en texte libre, non énuméré).
- **E90 — exclusion déclarée : entrée du cœur (S4V1-E22), cœur 0.2.0.** `coeur::calcul::Parties`
  gagne `exclusions` (prélèvement visé et sorte : `exclusion` ou `dispense`, clés P9 `exclusions`
  et `dispense`). La chaîne **refuse** une exclusion que le profil ne permet pas, pour ce
  prélèvement, à la date (rien n'est retiré sur la seule foi de l'appelant), et retire le
  prélèvement visé **juste après sa condition**, avant l'assiette : un document qui mêle des
  opérations ne rend plus, pour lui, le total dû non calculé. La dispense est traitée comme
  l'exclusion (elle retire le prélèvement ou la retenue visés) ; au Niger, la dispense du précompte
  est « non renseignée » : elle n'est ni offerte ni acceptée. L'instantané d'émission porte les
  exclusions dans `parties` (un montant scellé se redérive) ; sa `forme` reste 1 (aucun document
  n'est encore émis par le service) ; 4.7 devra passer les exclusions du brouillon à la
  `DemandeEmission`. Le chiffrage du brouillon les passe au
  cœur ; une exclusion gardée qui n'est plus permise (pays ou profil changé) rend le calcul
  impossible, dit dans `manquants`. Version du cœur **0.2.0** (deux manifestes, `Cargo.lock`
  corrigé à la main sur ces deux lignes, entrée de `coeur/JOURNAL.md`) ; aucune étiquette posée.
  Cas neuf des valeurs attendues du Niger (précompte exclu, total dû sans lui), joué par la suite
  commune et, à travers l'application, par `montants.rs`. Parcours `chiffrer` : l'exclusion
  déclarée retire le précompte (fiche), puis, l'exclusion retirée, il revient à l'écran (ligne,
  libellé, total dû, contrôlés) avec le net à payer.
- **E91 — rouge d'abord, observé** : les tests du cœur (exclusion : cinq rouges de comportement sur
  le profil d'essai ; mentions : trois rouges dans le cœur, deux dans `coeur-adaptateurs/tests/mentions.rs`)
  ont été joués contre des types et un lecteur vides avant l'implémentation. Un rouge inattendu au
  même passage : `security_instantane_independant_d_une_revision` écrivait la révision du profil
  livré en dur (« 2 » puis « 3 ») ; il la lit désormais du profil et éprouve la suivante.
- **E92 — goldens repris par le gate `visuel` (golden absent, mode `compare`, jamais
  `DF_VISUAL_MODE=capture`), à relire** : `parcours-chiffrer-fiche` (l'exclusion déclarée retire le
  précompte : plus de ligne de prélèvement ni de total dû sur la fiche) et
  `parcours-chiffrer-net-a-payer` (l'exclusion retirée : précompte, total dû, retenue et net à payer).
  Second passage à 0 % : celui de la barrière `ci.sh`. Tous les autres goldens inchangés.
- **E93 — doc vivante** (S4V1-E25 levé) : films neufs `identifiants`, `identifiants-client` et
  `chiffrer` (ce dernier tourné après E90, puis retourné quand le parcours a contrôlé à l'écran le
  précompte revenu : l'exclusion déclarée le retire, puis il revient, l'exclusion retirée, avec sa
  ligne, son libellé et le total dû) ; les neuf autres films, réencodés par le même passage avec leurs
  seuls minutages changés, sont remis à leur version commitée (comme E87) ; la vitrine réassemblée
  (douze films).

## Sprint 5 : rapprochement de la voie 2 (2026-11-19)

*Tenu par le rôle `harnais`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s5-voie2.md` (S5V2-E…) ; la numérotation reprend ici à la suite d'E93.*

- **E94 — fusion de `foyer/s5-voie2` (`bf9a022`) dans `foyer/fabrication` (`0b56585`)**, les deux
  apports gardés partout : lignes `mod` (`domaine`, `application`, `adaptateurs`, `coeur::emission`),
  catalogue des routes et liste `paths` du document (identifiants et règle des lignes, puis
  numérotation), étiquettes « entreprise » (identifiants et références bancaires, logo, forme des
  numéros) et « clients » (identifiants et qualités) du document, scénarios de `http/tests/contrat.rs`
  (2.4, 3.4 et 4.4, puis 2.3 ; même compte du réglage, versions distinctes), `--test` de
  `run-integration.sh` (… `identifiants`, `prix`, puis `numerotation`), parcours de
  `parcours-suite.sh` (`identifiants`, `identifiants-client`, `chiffrer`, puis `hors-reseau` et
  `numerotation`, deux comptes neufs chacun), tests du cœur (mentions par régime, puis le module des
  tests de numérotation). Page « Mon entreprise » : identité, pays et régime, identifiants, logo,
  numérotation. Fusionnés sans intervention : `application/src/emission.rs` et ses tests
  (`EmettrePourLEntreprise` reprend la demande de l'appelant, exclusions comprises, et n'en remplace
  que le régime et les déclarations), `coeur-adaptateurs/tests/emission.rs` (`prefixe` du
  `Scellement`), `Gabarit.astro`, `Garde.svelte`, `socle.css`, `socle.ts`, `astro.config.mjs`.
  `openapi/api.json` et `frontend/src/genere/api.ts` régénérés (`run-contract.sh --regenerer`),
  `public/app/` reconstruit en entier (`npm run build`, en conteneur), `sw.js` compris (sa version
  suit le contenu des pages fusionnées). Migration 0500 sans retouche.
- **E95 — cœur 0.2.1.** La fusion change le cœur (module `numerotation`, champ `prefixe` du
  `Scellement`, instantané inchangé sans préfixe) : version **0.2.1** (deux manifestes, `Cargo.lock`
  corrigé à la main sur ces deux lignes) ; l'entrée « Forme des numéros », écrite par la voie sous
  0.1.0 (elle partait d'avant 0.2.0), est reportée sous 0.2.1 au journal. Aucune étiquette posée.
  Nouvelle empreinte : rapportée par HOM1 (`verify`) à chaque commit, comparée par le gate `unit`.
- **E96 — « exonéré » (E89, reste à trancher ; décision du pilote, défaut réversible).** La mention
  P7 « le cas échéant « exonéré » » de l'arrêté n° 000155 (art. 2) vise une opération exonérée d'un
  **assujetti** (compl. 3.1 : sous le forfait, « mêmes mentions moins tout ce qui touche la TVA ») :
  elle reçoit `regimes = ["reel_normal", "reel_simplifie"]`, comme les deux mentions d'E89. Profil du
  Niger en **révision 4** (source de la valeur complétée : compl. 3.1), valeurs attendues alignées
  sur la révision ; entrée au journal sous 0.2.1. Test qui manquait (suite commune d'émission,
  `coeur-adaptateurs/tests/emission.rs`, sur les deux profils sans une ligne changée) : chaque
  émission attendue, ses mentions prises du lecteur, se scelle, dont la facture du forfait. **Rouge
  d'abord, observé** sur la révision 3 : `mention_de_la_taxe`, régime « forfait », texte « le cas
  échéant « exonéré » » (la déduction d'E89 confirmée) ; vert sur la révision 4. Pour revenir : retirer
  `regimes` de cette mention (révision 5), le test redevient rouge. Restent ouverts, inchangés :
  `P7 mentions art_366` (non énumérées) et la mention en texte libre de la fixture.
- **E97 — goldens et doc vivante sur l'arbre fusionné.** Gate `visuel` (mode `compare`, jamais
  `DF_VISUAL_MODE=capture`) : **aucun golden repris**, tous à 0 %, dont les cinq neufs de la voie
  (`parcours-il-faut-du-reseau`, `parcours-hors-reseau-connexion`, `parcours-page-non-gardee`,
  `parcours-numerotation-lecture`, `parcours-numerotation-reglable`) et les trois que la voie a
  réécrits (`parcours-entreprise-logo`, `parcours-pays-et-regime-vide`,
  `parcours-pays-et-regime-rempli`, S5V2-E21), arrivés par la fusion et **toujours à relire** ; le
  bloc des identifiants, entre le réglage et le logo, ne déplace aucune prise. Films : l'angle `film`
  de `hors-reseau` (FC-3) et de `numerotation`, jamais joué par la voie (S5V2-E8), tourné ici par
  `run-demo.sh`, vert ; deux films neufs. Les douze autres, réencodés par le même passage avec leurs
  seuls minutages changés, sont remis à leur version commitée (comme E87, E93) ; la vitrine
  réassemblée (quatorze films).

## Sprint 6 : rapprochement de la voie B (2026-11-19)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts des voies restent dans
`ecarts-s6-voieA.md` (S6VA-E…) et `ecarts-s6-voieB.md` (S6VB-E…) ; la numérotation reprend ici à la
suite d'E97.*

- **E98 — fusion de `foyer/s6-voieB` (`738603d`) dans `foyer/fabrication` (`d28800a`)**, les deux
  apports gardés partout, A puis B : lignes `mod` (`domaine`, `application`, `adaptateurs`, `http` :
  `envoi`, `reponse`, puis `prestations`), catalogue des routes, son `use` et liste `paths` du
  document (4.7 à 4.9, puis 4.13), scénarios de `http/tests/contrat.rs` (envoi, réponse, annulation,
  puis prestations), `--test envoi --test prestations` de `run-integration.sh`, parcours `envoyer`
  puis `prestations` de `parcours-suite.sh` (deux comptes neufs chacun), imports de `FicheDevis`
  (bloc de l'envoi, ajout d'une prestation, ce dernier dans le seul bloc du brouillon) et de
  `ListeDevis` (états du devis, éléments en attente). Fusionnés sans intervention : `Gabarit.astro`,
  `Garde.svelte`, `MonCompte.svelte`, `socle.css`, la vitrine. `ecarts-s6-voieB.md` n'a pas de liste
  des fichiers à risque : l'intersection des deux voies depuis `f81e527` en a tenu lieu (dix-huit
  fichiers, dont aucun golden). `openapi/api.json` et `frontend/src/genere/api.ts` régénérés,
  `public/app/` reconstruit en entier (`sw.js` compris) ; `Cargo.lock` inchangé ; migrations 0600,
  0601 et 0650 sans retouche ; cœur 0.3.0 inchangé.
- **E99 — un devis émis ne reçoit plus de prestation (interaction des deux voies).** 4.13 écrit la
  ligne copiée par l'écriture du brouillon ; 4.7 a gardé la modification d'un devis émis à la route
  (`envoi::deja_envoye`, 409, le devis en ligne) et dans l'`UPDATE` (`etat = 'brouillon'`). La route
  `POST /api/v1/devis/{id}/prestations` n'avait pas la garde : depuis la version en ligne d'un devis
  émis, elle répondait autre chose qu'un 409. **Rouge d'abord, observé** (scénario de contrat neuf :
  devis envoyé puis annulé, version 3), vert avec la garde de `modifier` ; la description du 409 de
  l'opération le dit (document et client régénérés, pages inchangées). L'écran ne propose l'ajout que
  sur un brouillon.
- **E100 — le verrou du scénario 429 posé au plus près de son usage.** Le compte verrouillé du test
  de contrat (story 1.3) l'était à la préparation du jeu ; le verrou dure une minute, et sur l'arbre
  fusionné les cas croisés (quatorze routes à identifiant) le laissaient expirer avant le scénario
  `mot_de_passe_changer` 429 (rouge observé). Les cinq échecs sont désormais notés juste avant les
  scénarios ; l'assertion est inchangée.
- **E101 — goldens et doc vivante sur l'arbre fusionné.** Gate `visuel` (mode `compare`, jamais
  `DF_VISUAL_MODE=capture`) : **aucun golden recapturé**, aucun golden touché par les deux voies ;
  tous à 0 %, dont les huit de la voie B (`parcours-compte`, recapturé par la voie, S6VB-E11, et
  sept neufs) et `parcours-devis-envoye` de la voie A, **toujours à relire**. Films : `envoyer`
  (4.7 à 4.9), jamais tourné par la voie A, tourné ici par `run-demo.sh`, vert ; film neuf. Les quinze
  autres, `hors-reseau` et `prestations` de la voie B compris, réencodés avec leurs seuls minutages
  changés, sont remis à leur version commitée (comme E97) ; la vitrine réassemblée (seize films).

## Sprint 7 : rapprochement de la voie A (2026-11-20)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s7-voieA.md` (S7VA-E…) ; la numérotation reprend ici à la suite d'E101.*

- **E102 — fusion de `foyer/s7-voieA` (`5911d5c`) dans `foyer/fabrication` (`f8dd88b`)**, la voie
  partie de `d28800a`, donc avant la fusion de la voie B du Sprint 6. Les huit conflits attendus par
  la liste des fichiers à risque de la voie, et eux seuls : les deux apports gardés, celui de la
  voie B du Sprint 6 d'abord — catalogue des routes et liste `paths` du document (prestations, puis
  retrait, rétablissement et suivi), scénarios de `http/tests/contrat.rs` (prestations, puis retrait
  et suivi ; le jeu garde le compte verrouillé d'E100 et reçoit le compte du retrait),
  `--test prestations --test retrait` de `run-integration.sh`, parcours `prestations` puis
  `retirer` et `suivi` de `parcours-suite.sh`. `Accueil.svelte` : les éléments gardés sur ce
  téléphone (4.3, S2 : `EnAttente`, sous les deux gestes) et les blocs de 7.4 (devis qui attendent
  une réponse, documents émis récents). `ListeClients.svelte` : les fiches en attente (S2) dans la
  seule vue des clients courants, la vue des archivés (3.7) sans elles ni « ajouter ».
  `ListeDevis.svelte` : éléments en attente et lien vers le suivi (7.2). Fusionnés sans conflit et
  relus : `BrouillonDevis.svelte` et `FormulaireClient.svelte` (le 422 de 3.7 à l'écran, à côté de
  l'attente de 4.3 et S2). Vérifié : aucune table de la voie B ne cite un client (la prestation est
  copiée dans la ligne, migration 0650), le « cité par un document » de 3.7 reste juste ; l'ajout
  d'une prestation (4.13) ne relit pas le client du brouillon, il ne reçoit donc jamais le 422 de
  3.7 ; le suivi (7.2) et l'accueil (7.4) étaient déjà écrits sur l'envoi (4.7 à 4.9, présents
  dans `d28800a`). `openapi/api.json` et `frontend/src/genere/api.ts` régénérés, `public/app/`
  reconstruit en entier (`sw.js` compris ; la construction vide le dossier : les assets à empreinte
  obsolètes sont supprimés) ; `Cargo.lock` inchangé ; migrations 0650 et 0700 sans retouche ; cœur
  0.3.0 inchangé. Gate `contrat` vert sur l'arbre fusionné (200 scénarios, 16 routes à identifiant
  croisées).
- **E103 — un brouillon gardé sur le téléphone pour un client archivé depuis (interaction de 4.3 et
  3.7).** Une création de brouillon dont l'envoi perd le réseau est gardée sur l'appareil **avec son
  client** (`BrouillonDevis`, 4.3) ; si ce client est archivé avant le retour du réseau, le service
  refuse le rejeu (422 `client_archive`). Le rejeu (`frontend/src/attente.ts`) ne connaissait que
  400, 404 et 409 : le 422 tombait dans « service indisponible », réessayé toutes les trois secondes
  sans fin, et l'attente s'arrêtait sur lui (les éléments suivants ne partaient plus). **Rouge
  d'abord, observé** (pas neuf en fin du parcours `retirer`, e2e seulement : l'élément restait
  « attente »), vert avec le 422 traité comme le 400 : l'élément est refusé, le motif du service
  montré (« Ce client est archivé… »), rien n'est créé. Aucune prise de golden touchée.
- **E104 — goldens et doc vivante sur l'arbre fusionné.** Gate `visuel` (mode `compare`, jamais
  `DF_VISUAL_MODE=capture`) : **aucun golden recapturé**, les 59 à 0 %, dont les quatre neufs de la
  voie (`parcours-clients-archives`, `parcours-fiche-archivee`, `parcours-suivi`,
  `parcours-accueil-en-attente`) et
  `parcours-fiche-client` réécrit par elle (S7VA-E8, **toujours à revoir**), arrivés par la fusion
  et **toujours à relire** ; les éléments en attente (S2) sur l'accueil et dans la liste des clients
  ne rendent rien quand l'appareil n'a rien gardé : aucune prise ne bouge. Films : `retirer` (3.7,
  avec le pas d'E103) et `suivi` (7.2), jamais tournés par la voie, tournés ici par `run-demo.sh`,
  verts ; deux films neufs. Les seize autres, réencodés avec leurs seuls minutages changés (même
  narration une fois les temps retirés), sont remis à leur version commitée (comme E101) ; la
  vitrine réassemblée (dix-huit films). Le minutage est jugé sur la narration, temps retirés,
  non sur l'image : un film remis peut montrer un écran d'avant la fusion (la fiche client de 3.7,
  S7VA-E8, n'y est pas encore).

## Sprint 7 : rapprochement de la voie B (2026-11-20)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s7-voieB.md` (S7VB-E…) ; la numérotation reprend ici à la suite d'E104.*

- **E105 — fusion de `foyer/s7-voieB` (`2e970f3`) dans `foyer/fabrication` (`f5fd95c`)**, la voie
  partie de `4def279`, donc avant la fusion de la voie A du Sprint 7. Sept conflits de sources, tous
  dans la liste des fichiers à risque de la voie, les deux apports gardés, celui de la voie A
  d'abord : catalogue des routes et liste `paths` du document (retrait, rétablissement et suivi,
  puis lien, code, réponse et refaire) ; `http/tests/contrat.rs` (champs du jeu, préparation : le
  compte du retrait puis les liens et codes de l'envoi, un seul `Jeu` qui porte les deux ; scénarios
  du retrait et du suivi, puis du lien et de refaire ; jeu vide des deux) ;
  `--test retrait --test lien --test reponse_lien --test refaire` de `run-integration.sh` ; parcours
  `retirer` et `suivi`, puis `lien` (guetteur du code) et `refaire` de `parcours-suite.sh`, les
  comptes de `refaire` renommés `FA`/`FB` (`RA`/`RB` restent ceux de `retirer`). Fusionnés sans
  conflit, la voie A n'y touchant pas depuis `4def279` : lignes `mod` des quatre crates,
  `database/tables-globales.txt` (`lien_document`), `FicheDevis.svelte`, `EnvoiDevis.svelte`,
  `textes/devis.ts` et `textes/envoi.ts`. `openapi/api.json` et `frontend/src/genere/api.ts`
  régénérés, `public/app/` reconstruit en entier (`sw.js` compris ; les assets à empreinte
  obsolètes supprimés : seules suppressions de la fusion) ; `Cargo.lock` inchangé ; migrations
  0700, 0750 et 0751 sans retouche ; cœur 0.3.0 inchangé.
- **E106 — croisements des deux voies, tranchés par la conception et prouvés sur la base.** (1) La
  réponse du client par le lien (5.6) écrit l'état du devis (`accepte`, `refuse`) comme la note du
  professionnel ; le suivi (7.2) et l'accueil (7.4) lisent cet état, jamais gardé : le devis répondu
  se lit au suivi dans son état et quitte « ce qui attend une action ». (2) Un client archivé (3.7)
  après l'envoi : le devis le garde et vit (architecture, « Client archivé » : un brouillon déjà
  rattaché le garde et s'envoie) ; la page du lien (5.5) lit l'instantané, jamais la fiche, et
  s'ouvre toujours ; le code (5.6) part à l'adresse figée par l'instantané (S7VB-E12), pas à celle
  de la fiche archivée ; la réponse compte. (3) Refaire (4.12) le devis d'un client archivé n'est
  **pas** refusé : le client n'est jamais repris (FR-080, S7VB-E18 ; l'origine n'a pas de champ
  client), le brouillon refait est « à rattacher » et ne peut donc pas citer l'archivé ; le 422
  `client_archive` reste au seul rattachement (création et changement de client). Deux tests
  d'intégration neufs (`reponse_lien::fusion_s7_reponse_par_lien_suivi_accueil_client_archive`,
  accepté puis refusé ; `refaire::fusion_s7_refaire_un_devis_dont_le_client_est_archive`), **verts
  dès l'écriture**, dans les deux modes d'isolation : rien n'était à corriger, aucun écran touché.
- **E107 — goldens et doc vivante sur l'arbre fusionné.** Gate `visuel` (mode `compare`, jamais
  `DF_VISUAL_MODE=capture`) : **aucun golden recapturé**, les 64 à 0 %, dont les quatre neufs de la
  voie (`parcours-lien-envoye`, `parcours-lien-annule`, `parcours-lien-code`,
  `parcours-refaire-avertissement`), arrivés par la fusion et **toujours à relire**, comme ceux de
  la voie A (E104). Films : `lien` (5.5, 5.6) et `refaire` (4.12), jamais tournés par la voie,
  tournés ici par `run-demo.sh`, verts ; deux films neufs. Les dix-huit autres, réencodés avec leurs
  seuls minutages changés (même narration une fois les temps retirés), sont remis à leur version
  commitée (comme E104) ; la vitrine réassemblée (vingt films).

## Sprint 8 : rapprochement de la voie A (2026-11-20)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s8-voieA.md` (S8VA-E…) ; ceux de V8 dans `ecarts-s8-voieB.md` (S8VB-E…) ; la numérotation
reprend ici à la suite d'E107.*

- **E108 — le rouge passager de S0.13 à la fusion du Sprint 7, expliqué depuis.** La barrière `ci.sh`
  sur `ed57150` (registre, 2026-11-20) est tombée une fois au socle S0.13 (@edge « parcours rejoué
  deux fois »), verte au second passage ; le test ne gardait pas sa sortie, l'instabilité était dite
  « sous charge, présumée » (S7VB-E8). La voie A du Sprint 8 en a trouvé deux causes : la course de
  la coquille hors réseau (S8VA-E19 : le service worker finit de s'installer pendant la navigation
  vers l'accueil, la page n'est pas tenue, l'attente du parcours ne pouvait pas réussir ; corrigé
  dans le parcours seul, `f637cbe`, et joué à coup sûr par une étape `@edge`) et, plus rarement, un
  arrêt de Chromium lui-même (S8VA-E20 : `trap invalid opcode`, guetté par `guetterArret`, `1fbbb97`,
  sans rejeu automatique). Les deux arrivent dans fabrication par cette fusion. Pour le rouge du
  Sprint 7, la cause reste **déduite** (S8VA-E19), pas vue : sa sortie n'existe plus.
- **E109 — fusion de `foyer/s8-voieA` (`1fbbb97`) dans `foyer/fabrication` (`2fc420b`)**, la voie
  partie de `f0a9127`, donc avant la voie B du Sprint 7 (5.5, 5.6, 4.12 ; 0750, 0751) et avant V8
  (rendu typst ; 0850). Neuf conflits de sources, tous dans les listes des fichiers à risque des deux
  voies, les deux apports gardés, celui de fabrication d'abord : lignes `mod` de `domaine`,
  `application` et `adaptateurs` (lien, refaire, rendu, remise, puis avertissement et factures) ;
  catalogue des routes et liste `paths` du document ; scénarios de `http/tests/contrat.rs` (lien,
  refaire, fichier et remise, puis 6.10 à 6.3 ; un seul conflit, en fin de liste, le jeu et les
  constantes `FACTURE_*` fusionnés sans conflit) ; tests de `run-integration.sh` ; parcours de
  `parcours-suite.sh` (lien, refaire, documents, puis dispositif, factures, transformer ; les
  comptes des factures renommés `FCA`/`FCB`, `FA`/`FB` restant ceux de `refaire`) ;
  `FicheDevis.svelte` (« transformer » pour un devis accepté ou converti, puis « refaire » tout en
  bas, comme le dit son commentaire). Fusionnés sans conflit et relus : `http/src/envoi.rs` (l'état
  `converti` servi, dernier bouchon de S6VA-E7 ; aucun autre dans le code de V8 ni de S7-B),
  `application/src/envoi.rs` (`demande_de`), `textes/envoi.ts`, `adaptateurs/tests/logo.rs`,
  `Cargo.lock` (cœur 0.4.0 et typst côte à côte). `openapi/api.json` et `frontend/src/genere/api.ts`
  régénérés (45 adresses : 37 de chaque côté, 29 communes), `public/app/` reconstruit en entier
  (`sw.js` compris : ses conflits, ceux de quatre pages et des assets à empreinte renommés
  des deux côtés disparaissent avec la reconstruction, jamais résolus à la main). Migrations sans retouche. **HOM1** recalculé sur le cœur fusionné : V8 ne touche
  pas au cœur, l'empreinte est celle de la voie A, `5b7bac9742def0399de560c08933fd617d7917c1c35ef3f200ae4dfd0cfe8049`
  (cœur et `coeur-adaptateurs` 0.4.0, 29 fichiers, aucune dépendance) ; celle de fabrication avant la
  fusion était `176dd6bb…` (0.3.0). Gate `contrat` vert sur l'arbre fusionné (315 scénarios,
  29 routes à identifiant croisées).
- **E110 — croisements de V8 et V9, prouvés sur la base et dans le parcours.** (1) **Une facture
  émise (6.3) n'est couverte ni par le rendu (5.1) ni par la remise (5.4)** : la facture
  présentable est la story 6.11, non fabriquée ici. Les routes du devis la refusent proprement :
  sous l'identifiant de la facture comme sous celui de son document, `fichier`, `remise`,
  `remises`, `lien` et `refaire` répondent comme pour un devis absent (404), rien n'est déposé dans
  la file ; et le rendu d'un document de facture, s'il arrivait à la tâche d'envoi, est refusé et
  nommé (« aucun gabarit pour le type « facture » », catégorie `rendu-echoue`), jamais fait avec le
  gabarit du devis. (2) **Le marquage « dispositif non raccordé » (6.10) ne concerne pas les textes
  de V8** : il vaut pour la facture, la facture d'acompte et l'avoir ; un devis n'en porte aucun par
  construction (`avertissement_vu: None`, instantané de 0.3.0 octet pour octet, S8VA-E2), son rendu
  et son courriel de remise n'ont rien à marquer. **6.11 devra** ajouter le gabarit de la facture et
  y rendre `avertissement_vu` de l'instantané (mention visible de non-certification, architecture,
  « Sur le profil du Niger »). (3) Termes interdits (6.14) : défaut trouvé, E111. (4) **Transformer
  un devis accepté par le lien** (5.6 puis 6.1) : comme un devis accepté par le professionnel ; le
  lien déjà remis s'ouvre toujours et le montre « accepté » (l'état `converti` n'est jamais dit
  au client), aucun code n'est plus délivré ; un lien neuf ne se demande plus (409, comme pour un
  devis accepté : « n'attend plus de réponse »). **Refaire un devis transformé** (4.12) : un brouillon de devis à
  rattacher, lignes de l'instantané, l'origine converti et sa facture inchangés, le refait non
  transformable ; le devis converti garde son document et sa version présentable. (5) **Ordre des
  migrations sur une base vide et retour arrière** : 0700, 0750, 0751, 0800 à 0803, 0850 appliquées
  dans cet ordre ; annulées une à une (0850, 0803, 0802, 0801, 0800, 0751, 0750), rejouées dans le
  même ordre ; puis toutes annulées jusqu'à zéro (31, plus rien que `_sqlx_migrations`) et
  rejouées. Les sortes de courriel de 0850 partent bien de la liste de 0751 (`code_reponse`
  compris) ; aucune migration de la voie A ne touche `courriel_sortant`. Une base qui aurait déjà
  0850 recevrait 0800 à 0803 après elle : tables indépendantes, sans effet. Preuves : trois tests
  d'intégration neufs, dans les deux modes d'isolation, **verts dès l'écriture**
  (`reponse_lien::fusion_s8_transformer_un_devis_accepte_par_le_lien`,
  `transformation::fusion_s8_refaire_et_rendre_un_devis_converti`,
  `emission_facture::fusion_s8_facture_emise_ni_rendue_ni_remise_comme_un_devis`) ; trois pas du
  parcours `transformer` (le devis transformé : fichier, lien, refaire ; la facture émise :
  introuvable par les adresses d'un devis) ; le retour arrière, par le gate `integration` (E112).
- **E111 — défaut de croisement : TI1 (6.14) ne lisait pas les gabarits typst de V8.** `harness/termes.py`
  ne lisait du code que les chaînes littérales des sources Rust ; les gabarits du rendu
  (`adaptateurs/gabarits/*.typ`, embarqués par `include_str!`) lui échappaient, alors que S8VA-E8
  demandait de les ajouter au périmètre quand ils viendraient. **Rouge d'abord, observé** : un
  `@negative` qui pose « certifié » dans `devis.typ` passait. Corrigé : TI1 lit les `*.typ` des
  crates, tout leur texte, commentaires retirés (même syntaxe que TypeScript), comme FIS1 le fait
  déjà. Le courriel de remise (`domaine/src/remise.rs`) était déjà lu : un `@negative` le fixe. Les
  gabarits et le courriel actuels n'emploient aucun terme interdit.
- **E112 — le gate `integration` ne jouait aucun `.down.sql`.** `run-integration.sh` remet la base à
  neuf (vide) avant de lancer le binaire `integration`, dont le pas « migrations » annule tout puis
  rejoue tout : sur une base vide, l'annulation n'a rien à défaire, et le message « toutes les
  migrations défaites (down) puis rejouées » ne disait pas vrai depuis S0.9. Une migration non
  réversible ne faisait donc échouer aucun gate (G2 ne lit que la présence et la forme des
  fichiers). Vu en cherchant la preuve du retour arrière (E110, point 5), prouvé une fois à la main
  sur une base vide (`migrate up`, `down` un à un, `up`). Corrigé dans le binaire : tout appliquer,
  puis tout annuler et tout rejouer, le nombre de migrations vérifié ; le gate le dit.
- **E113 — reprises de V8 après la fusion, et doc vivante.** (1) `RemiseDevis.svelte` donnait l'heure
  d'un horodatage du service (temps universel) comme si elle était locale ; il n'en dit plus que le
  jour (`jourDe`), fixé par un pas `@edge` du parcours `documents` (remise servie par le banc à
  23 h 30 en temps universel : « le 20 novembre 2026 », sans heure), **rouge observé d'abord** sur
  le `public/app` d'avant (« le 20 novembre 2026 23:30 ») ; `e7e7b71`. (2) `AVIS-TIERS.md` : ligne de
  provenance des dépendances typst et `lopdf` de `Cargo.toml`, reprises de Carnet à `0599224…`
  (décision T13) ; AV1 vert ; `bea1094`. (3) Le premier pas « fusion » du parcours `transformer`
  attendait à tort qu'un devis converti tire encore un lien neuf : `lien_permis` le refuse (409,
  « n'attend plus de réponse »), comme pour un devis accepté, ce qui est le comportement voulu ;
  l'attente du parcours est corrigée, pas le service. (4) Films : quatre neufs (`dispositif`,
  `factures`, `transformer`, et `documents`, que V8 n'avait pas tourné) ; les vingt autres ne
  changeaient que de minutage, rendus à leur version commitée ; vitrine réassemblée (24 vidéos).
  Aucun golden recapturé.
- **E114 — premier passage de la barrière rouge, au socle S0.5, par la reprise d'AVIS-TIERS.** Sur
  `208223b`, tous les gates verts jusqu'au socle (intégration avec le retour arrière joué, e2e,
  visuel sans recapture, S0.13 vert, son `@edge` « rejoué deux fois » compris) ; S0.5 rouge, seul :
  sa règle de provenance veut que chaque pièce de Carnet entre par un commit qui touche le fichier,
  cite fichier et commit d'origine et porte la ligne d'avis ; la ligne de `bea1094` nommait
  « `Cargo.toml` (lignes …) » et le commit ne touchait que l'avis. Corrigé par `0ad27a8` : la ligne
  nomme `Cargo.toml`, et le commit touche son commentaire du rendu, qui dit désormais la reprise
  (aucune dépendance changée). Cause unique et comprise, pas un rouge passager.

## Sprint 10 : rapprochement de la voie 1 (2026-11-21)

*Tenu par le rôle `extracteur-couche`, sur `foyer/fabrication`. Les écarts de la voie restent dans
`ecarts-s10-voie1.md` (S10V1-E…) ; ceux du banc de charge dans `ecarts-charge.md` (CH-E…) ; la
numérotation reprend ici à la suite d'E114.*

- **E115 — fusion de `foyer/s10-voie1` (`0d285f9`) dans `foyer/fabrication` (`86394ec`)**, la voie
  partie de `8a165f5`, donc avant le banc de charge (`ee74e40` : `Hacheur` asynchrone sur un
  exécuteur privé, `keep_alive` à 120 s, `harness/charge/`, tests `fil_de_travail` et
  `keep_alive`). **Aucun conflit textuel.** Fusionnés automatiquement et relus : `AGENTS.md` (liste
  G2E et phrase du gate `integration` de la voie ; ligne `DF_HTTP_KEEP_ALIVE_S` du banc) et
  `http/tests/contrat.rs` (les deux `hacher(MDP).await` du banc, les scénarios de la voie). La voie
  n'ajoute **aucun** appel à `hacher` ni à `verifier`, ni aucune mise en œuvre de `Hacheur` : rien à
  rendre asynchrone. `openapi/api.json` et `frontend/src/genere/api.ts` régénérés
  (`run-contract.sh --regenerer`), `public/app/` reconstruit en entier (`npm run build`, en
  conteneur, `sw.js` compris) : tous **identiques** à ceux de la voie (le banc ne touche ni au
  contrat ni aux écrans). Migrations 1000 à 1002 sans retouche. **HOM1** recalculé sur l'arbre
  fusionné : le banc ne touche ni au cœur, ni aux profils, ni à `Cargo.lock` ; l'empreinte est
  celle de la voie, `5a36acbf09add6dee1ab1205fcb80df4960cad3ba4d27c9bfc0f231b2a911a8b` (cœur et
  `coeur-adaptateurs` 0.5.0). Les deux films `.webm` non suivis de l'arbre de la voie sont laissés
  de côté.
- **E116 — golden `parcours-facture-emise.png` repris (S10V1-E33), À RELIRE PAR UN HUMAIN.** Le
  pilote a vu la différence : un décalage vertical, dû aux nouvelles sections de la fiche d'une
  facture émise (« Paiements reçus », 6.7 ; document et remise, 6.11), sans autre changement. Repris
  par `DF_VISUAL_MODE=capture` sur l'arbre fusionné, **lui seul** : les sept autres fichiers que la
  capture avait réécrits (pixels identiques, à 0 %) sont rendus à leur version commitée. Relu ici
  avant de le garder : même fiche, remontée d'environ 40 px, « Paiements reçus » et « Aucun
  paiement noté pour cette facture. » en bas de vue ; aucun autre changement. Restent **à relire
  par un humain**, avec lui, les quatre goldens neufs de la voie : `parcours-facture-document.png`,
  `parcours-facture-paiements.png`, `parcours-paiement-nouveau.png`, `parcours-sommes-en-jeu.png`.
- **E117 — barrière verte sur l'arbre fusionné, au premier passage.** `bash harness/gate-lourd.sh
  bash harness/ci.sh` sur `5703570` : code 0, tous les gates bloquants verts (plancher, verify,
  contrat, unit et bdd, intégration dans les deux modes, e2e, visuel, déploiement, socle). Visuel en
  mode `compare` : les 74 goldens du parcours à 0,000 %, `parcours-facture-emise.png` repris
  compris ; aucun autre golden recapturé. Le registre (`PROJET.md`) n'est pas touché par cette
  fusion : il reste à mettre à jour par le pilote.
