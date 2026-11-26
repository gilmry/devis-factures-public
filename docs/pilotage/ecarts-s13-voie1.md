# Écarts de fabrication — vague V13, voie 1 (stories 8.1, 8.2)

*Tenu par le rôle `extracteur-couche` de la voie 1 (arbre `devis-factures-w1`, branche
`foyer/s13-voie1`, partie de `7560bb3`). Même règle que `ecarts-fabrication.md` : un écart entre la
conception, le plan et ce qui est fabriqué s'écrit ici, daté (2026-11-23), avec ce qu'il coûte et
qui peut le renverser ; les documents de conception et les ADR ne sont pas modifiés. Numérotation
propre à la voie et à la vague (`S13V1-E…`).*

## À arbitrer par un humain

<!-- arbitrages:debut -->
- **S13V1-E1 — extraction demandée après l'effacement entier du compte (1.7) : refus nommé, sans
  trace du refus.** Quand 1.7 a effacé le dernier document d'un compte fermé, la ligne du compte et
  son adresse de contact partent avec lui ; il ne reste que `journal_effacement` et les traces des
  extractions faites avant. Fabriqué : la commande **refuse** (code 1, « déjà effacé », nombre de
  documents effacés dit, aucune adresse), n'écrit **ni archive ni trace** ; les traces d'avant
  demeurent, inchangées (essais d'intégration, deux modes). Elle ne répond ni « compte inconnu » (ce
  serait faux, et l'exploitant chercherait une erreur de saisie) ni par une archive vide (il n'y a
  plus de date de fermeture à y écrire, et une archive vide tracée ferait croire à une remise).
  **À décider** : garder ce refus muet en base, ou **tracer aussi le refus** (une ligne
  `trace_extraction` à zéro document, sans empreinte d'archive : il faudrait relâcher une contrainte
  de la migration 1301 par une migration de plus). Coût du changement : une migration, une branche
  du cas d'usage. Qui peut renverser : l'éditeur, avec le juriste (R17, R18).
- **S13V1-E2 — la trace garde l'empreinte SHA-256 nue de l'adresse de remise.** C'est la lettre de
  la story (« empreinte de l'adresse de remise ») et de l'ADR-017, point 7. Une adresse de courriel
  se retrouve par essais à partir d'une empreinte sans sel : l'empreinte nue **n'est pas un
  anonymat**, c'est une pseudonymisation faible, dans une table qui ne s'efface jamais. Fabriqué à
  la lettre. **À décider** (juriste, R17) : la garder, la saler d'un secret de l'instance (elle ne
  serait plus vérifiable hors de l'instance), ou ne rien garder de l'adresse.
- **S13V1-E3 — le motif de la trace est un texte libre de l'exploitant (300 caractères), jamais
  effacé.** La story le demande (« motif saisi par l'exploitant »). Rien n'empêche d'y écrire un
  nom. La commande ne peut pas le savoir ; la procédure d'exploitation doit le dire (« un numéro de
  dossier, jamais un nom »). **À décider** : laisser libre avec consigne, ou réduire à une liste
  fermée de motifs plus une référence de dossier.
- **S13V1-E4 — qui peut demander, et comment remettre (R18) : non décidé, défaut appliqué.** La
  commande est la capacité. Elle affiche l'adresse de contact et rappelle le défaut (« au titulaire
  seul, à cette adresse seule, hors du service »). Pour un compte fermé **sans** adresse de contact
  gardée, elle écrit l'archive, le dit, et demande de ne la remettre à personne sans décision
  écrite. Toute autre demande : `--motif` porte la décision ; rien ne vérifie qu'elle existe.
- **S13V1-E5 — texte de l'avertissement de violation (8.1) : gabarit provisoire.** Le texte déposé
  dans la file est fixé par gabarit (`domaine/src/courriel.rs`, `message_violation`) : il dit qu'une
  violation a pu toucher les données du compte, donne la référence du signalement, et ne porte ni
  lien ni détail. Le texte définitif attend R11 (qui notifie l'autorité, rôle du service). **Ne pas
  lancer `prevenir` sur de vraies données avant cette validation.**
- **S13V1-E6 — ce qui ne se prouve qu'en ligne (T3) n'est pas prouvé.** Aucun envoi réel, aucun
  appel à un service extérieur : les avertissements de 8.1 sont **déposés dans la file** de la base
  d'essai (c'est ce que la story fabrique) ; leur envoi par le prestataire, leur délivrance et le
  temps réel de bout en bout ne sont pas mesurés. Le temps mesuré par l'exercice va de la détection
  au dernier **dépôt**, pas à la dernière réception. Les deux commandes n'ont jamais été lancées sur
  l'instance en ligne.
- **S13V1-E7 — un compte qui se ferme entre deux passages de `prevenir` pour le même signalement
  n'est prévenu qu'une fois, à l'adresse du premier passage.** « Une seule fois par signalement »
  est tenu par la base (contrainte unique, migration 1300). Conséquence : l'avertissement déjà
  déposé à l'adresse du compte actif n'est pas redéposé à son adresse de contact. Lecture retenue :
  c'est la même personne, déjà prévenue. Renversable (un second dépôt par adresse distincte).
- **S13V1-E8 — défaire la migration 1301 efface la preuve des extractions.** Sa réversion retire la
  table entière (comme celle de 1202 retire le journal). Point irréversible sur de vraies données :
  arbitrage humain avant toute réversion en production.
<!-- arbitrages:fin -->

## Pilotage

- **S13V1-E10 — `PROJET.md` n'est pas touché**, rien n'est poussé, la vitrine n'est pas refilmée.
- **S13V1-E11 — le cœur ne change pas** (`coeur/`, `coeur-adaptateurs/` intouchés). `df-http` ne
  dépend toujours pas du cœur, pas même en essai : l'exercice du binaire pose ses documents par
  écriture directe (révision de profil d'essai) ; la facture réellement émise et rendue en PDF est
  éprouvée à l'étage de l'adaptateur (`adaptateurs/tests/fermeture.rs`).
- **S13V1-E12 — aucun écran, pour les deux stories.** Les stories le disent : « la commande n'a
  aucune route HTTP : c'est une commande du programme, comme `migrate` ». Ce sont des gestes de
  l'exploitant sur la machine du service, pas du professionnel. `openapi/api.json`,
  `frontend/src/genere/api.ts` et `public/app/` sont inchangés (gate `contrat` vert) ; les gates
  `e2e` et `visuel` n'ont rien de neuf à jouer.
- **S13V1-E13 — forme des commandes : sous-commandes du binaire du serveur**, pas un binaire à part
  (`server exploitation violation lister|prevenir`, `server exploitation extraire`). Raison : la
  cible ne reçoit qu'un binaire ; mêmes configuration et gardes que le serveur. `http/src/main.rs`
  gagne trois lignes en tête : avec des arguments, le programme exécute la commande et sort, avant
  toute migration, toute tâche, toute écoute. Codes : 0 fait, 1 refus, 2 usage, 78 configuration.

## Story 8.1

- **S13V1-E20 — migration 1300** (`1300_avertissement_violation`) : la file des courriels gagne la
  sorte `avertissement_violation`, une colonne `signalement` et la contrainte unique
  `(compte_id, signalement)`. Aucune table neuve : l'avertissement s'efface avec le compte, comme
  le reste de la file.
- **S13V1-E21 — registre des tables** (`domaine/src/violation.rs`) : chaque table du schéma y dit
  comment elle se traduit en comptes (colonne du propriétaire, lignes propres, aucune) et quelle
  colonne date une écriture. Un essai d'intégration le compare au schéma réel : **une table neuve
  oubliée est un rouge** (vu rouge sur `trace_extraction` avant son ajout).
- **S13V1-E22 — `journal_effacement` ne touche aucun compte** au registre (lettre de la story).
  `trace_extraction` (8.2), elle, se traduit en comptes par sa colonne `compte` : elle porte
  l'empreinte d'une adresse (voir E2).
- **S13V1-E23 — le rapport ne porte aucune adresse** ; l'écran, si (l'exploitant doit savoir qui
  est prévenu). Le rapport ne s'écrit que dans un fichier neuf.
- **S13V1-E24 — « profil du Niger » de la story** : l'exercice prend le premier profil livré et lit
  son délai dans sa part d'exploitation ; aucun nom de pays ni délai dans le code (FIS1, éprouvé
  par `s8-1.sh`). Le cas « E1 non renseigné » et « deux profils » sont éprouvés avec des parts
  d'essai à l'étage du cas d'usage, pas avec une fixture France en base.

## Story 8.2

- **S13V1-E30 — migration 1301** (`1301_trace_extraction`) : table **globale** `trace_extraction`
  (déclarée dans `database/tables-globales.txt`, hors de `EFFACEES` et de `GARDEES`), en ajout seul
  par les déclencheurs de 1.7, sous politique forcée, sans droit pour le rôle propriétaire. Elle
  n'a pas de clé étrangère vers `compte` : elle doit survivre à la ligne du compte. Elle ouvre
  aussi **en lecture seule** `journal_effacement` à l'accès `extraction` (pour compter ce qui est
  déjà effacé), sans toucher à la politique de 1202, et se laisse lire par l'accès `violation`
  (registre de 8.1).
- **S13V1-E31 — le schéma de l'archive est un fichier de plus** :
  `openapi/documents-conserves.schema.json`, sortie générée (`openapi --documents-conserves`),
  comparée par `contrat`, lue par FIS1 et TI1. Le format, sa version et le conteneur sont ceux de
  1.5 ; le type de `donnees.json` est propre au périmètre, fermé, pour qu'aucune section effacée ne
  puisse y figurer, même vide. `compte_ferme_le` est aussi au manifeste.
- **S13V1-E32 — « effacés par 1.7 : absents, et c'est dit » : dit à l'écran**, pas dans l'archive
  (le format de l'ADR-018 n'a pas de champ pour cela, et je n'en ajoute pas).
- **S13V1-E33 — la trace est écrite avant que l'archive ne reçoive son nom.** L'archive est faite et
  relue **en mémoire**, écrite sous `<sortie>.partiel` (le fichier n'est pas relu depuis le disque ;
  formulation corrigée en V14), tracée, puis nommée par lien dur (qui échoue si le nom est pris).
  Conséquence acceptée : si le nommage échoue après la trace, une trace existe pour une archive non
  remise (la commande le dit et demande de relancer : une trace de plus). L'inverse (archive sans
  trace) n'est jamais possible.
- **S13V1-E34 — deux extractions dans la même seconde** produisent la même archive, octet pour
  octet, et deux traces au même instant (précision à la seconde, comme la copie de 1.5).
- **S13V1-E35 — `harness/relire-copie.py` fait lui-même les contrôles du périmètre** (sections
  absentes, échéances, date de fermeture, aucun fichier sans document), sans se fier au schéma que
  l'archive apporte. L'image des essais n'a pas de python : `run-integration.sh` monte un dossier
  témoin, l'exercice y copie l'archive réelle, et le gate la relit sur l'hôte, dans chaque mode.
- **S13V1-E36 — `http/src/copie.rs`** : deux fonctions passent de privées à `pub(crate)`
  (`rebaser`, `document`), rien d'autre ne change dans 1.5.

## Rouge observé avant le vert

Chaque couche : essais écrits, joués sur un bouchon ou sur la couche absente (code noté), puis le
code. Tous les rouges sont sortis en **101** (`cargo test`), les verts en **0**.

| Story | Couche | Rouge vu | Vert |
|---|---|---|---|
| 8.1 | domaine | 5 essais rouges, 101 | 0 |
| 8.1 | application | 4 rouges, 101 | 0 |
| 8.1 | adaptateur (base réelle) | 4 rouges, 101 | 0, deux modes |
| 8.1 | commande (bibliothèque http) | 4 rouges, 101 | 0 |
| 8.1 | exercice sur le binaire | 4 rouges, 101 (la commande rendait 70 au lieu de 0, 1, 78) | 0, deux modes |
| 8.2 | domaine | 4 rouges, 101 | 0 |
| 8.2 | application | 4 rouges, 101 | 0 |
| 8.2 | adaptateur (base réelle) | 4 rouges, 101 ; registre de 8.1 rouge sur la table neuve | 0, deux modes |
| 8.2 | commande et archive (bibliothèque http) | 7 rouges sur 12, 101 | 0 |
| 8.2 | exercice sur le binaire | 4 rouges, 101 (70 au lieu de 0 ou 1) | 0, deux modes |
| 8.2 | socle `s8-2.sh` | 4 vérifications rouges au premier passage, code 1 | 0 |

Essais corrigés en route (l'essai avait tort, pas le code) : `#[tokio::test]` dans `application`
(H1 rouge à `verify`, remplacé par un exécuteur de la bibliothèque standard) ; un cas « sans fichier
présentable » posé sur un document qui se rend bel et bien (remplacé par un document en attente de
certification) ; l'ordre de deux traces de la même seconde ; un mot attendu dans un message de
refus. Un défaut réel trouvé par `s8-2.sh` : le programme de relecture laissait passer un fichier
sans document dans une archive de documents conservés (corrigé).

## Risques de conflit pour la voie de 6.9

- **`domaine/src/violation.rs`** : toute table neuve de 6.9 doit entrer au registre (`TABLES`),
  sinon `violation_acces_enumere_registre_et_cloisonnement` rougit au gate `integration`. C'est le
  point le plus probable.
- **`adaptateurs/tests/fermeture.rs`** : deux sections ajoutées en fin de fichier (8.1, 8.2).
- **`adaptateurs/src/proprietaire.rs`** : `AccesPlateforme` gagne `Violation` et `Extraction`
  (énumération, raisons, valeurs) ; tout `match` exhaustif ajouté ailleurs devra les porter.
- **`database/tables-globales.txt`** : une ligne ajoutée (`trace_extraction`).
- **Migrations** : 1300 et 1301 prises ; la plage 1302 à 1349 reste libre pour cette voie.
- **`harness/run-integration.sh`** (bloc `df-http --test exploitation`, dossier témoin, `trap`),
  **`harness/run-socle.sh`** (`s8-*.sh`), **`harness/run-contract.sh`** (schéma de plus, message de
  `--regenerer`), **`harness/fis1.py`** et **`harness/termes.py`** (liste des sorties lues),
  **`harness/relire-copie.py`**.
- **`AGENTS.md`** : deux paragraphes ajoutés après « Effacement à l'échéance », une incise dans
  celui de 1.7.
- **`http/src/lib.rs`**, **`http/src/main.rs`** (tête de `main`), **`http/src/bin/openapi.rs`**,
  **`http/src/copie.rs`** (deux visibilités), **`adaptateurs/src/lib.rs`**,
  **`application/src/lib.rs`**, **`domaine/src/lib.rs`** (lignes `pub mod`),
  **`adaptateurs/src/temps.rs`** (`lire_instant`, `ecrire_instant`).
- `openapi/api.json`, `frontend/src/genere/api.ts` et `public/app/` ne sont **pas** touchés.
