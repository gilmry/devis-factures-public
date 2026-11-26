# AGENTS.md — Devis-Factures

Contrat agent du projet. Le lire avant d'agir ; ne pas y recopier ce qui vit ailleurs (conception :
`docs/conception/`, décisions : `docs/adr/`, plan : `docs/pilotage/`, état : `PROJET.md`).

- **Produit** : devis et factures pour indépendants et petites entreprises, d'abord au Niger,
  d'abord sur téléphone (`docs/conception/02-prd.md`).
- **Archétype** : **stateful full-stack** (ADR-003). Niveau CyFun visé : Essential.
- **Provenance** : dérivé du kit Rust du cadre Foyer (`foyer/kit-actix`, licence MIT, texte dans
  `LICENCE-KIT.txt`), instancié en S0.1 ; Carnet (`../rmm`) sert de **gabarit** pour ce que le kit
  n'a pas, pièce par pièce, à partir de S0.5 (ADR-015). Le dépôt est publié sous licence
  MIT (`LICENSE`, O11 tranchée le 2026-11-26).
- **Substrat** : tout passe par Docker, sur images publiques. Le poste n'installe rien d'autre que
  Docker, bash, git, curl, ssh et python3 (gate `deploiement`).

## Architecture et sa loi

```
Domaine (pur)  →  Application (cas d'usage + ports)  →  Adaptateurs (persistance sqlx)  →  HTTP (Actix)  →  Frontend (îlot)
```

Les dépendances vont vers l'intérieur : le domaine ne connaît rien, l'application ne connaît que le
domaine, les adaptateurs implémentent les ports, le HTTP est la seule couche qui connaît Actix.
Ordre de fabrication de toute story : **Domaine → Application → Adaptateurs → Contrat → Front**.

Espace de travail Cargo, quatre crates de l'hexagone (nommage de Carnet, ADR-015 point 6) et deux
crates du **cœur homologable** (ADR-016, point 6 bis), à côté :

- `domaine/` — entités et invariants (dans les constructeurs), **ports** (un dépôt par agrégat,
  `Clock`), erreurs. **Bibliothèque standard seule**, et le cœur : sa seule dépendance
  est `coeur` (textes bornés, identifiants : décision E12 de l'architecture v0.9).
- `application/` — cas d'usage, génériques sur les ports. Ne dépend **que** de `domaine` (et du cœur).
- `adaptateurs/` — persistance sqlx (SQL écrit à la main), horloge, migrations embarquées, envoi
  des courriels, profils au démarrage ; binaires `migrate` et `integration` (gate).
- `http/` (paquet `df-http`) — adaptateur HTTP Actix : routes → cas d'usage, erreurs → codes HTTP,
  désérialisation stricte (`deny_unknown_fields`), en-têtes de sécurité ; binaire `server`.
- `coeur/` et `coeur-adaptateurs/` — cœur de facturation homologable, **vides au départ** : calcul,
  profil, émission, facturation y viendront (S0.11 et suivantes). Ils ne dépendent de **rien du
  dépôt hors du cœur** ; `coeur` n'a aucune dépendance. C'est le reste qui reprend le cœur.

La règle est vérifiée par `verify`, sur le graphe résolu des manifestes, chemins indirects
compris : **D1** (dépendances entre crates et vers les bibliothèques : `domaine` → `coeur` seul ; les
`dev-dependencies` ne comptent pas) et **H1** (aucun usage d'infrastructure dans le code de `domaine`, `application`,
`coeur`).
- `frontend/` — écrans : **un seul fichier d'accès réseau**, `frontend/src/client.ts` (openapi-fetch,
  repris de Carnet), sur le client typé `frontend/src/genere/api.ts` (openapi-typescript), généré
  depuis `openapi/api.json`, lui-même produit par le code (`cargo run -p df-http --bin openapi`) ;
  ni l'un ni l'autre ne s'édite à la main (S0.6). Contrôle R1 de `verify` : aucun appel réseau ni
  adresse écrite à la main dans les écrans.
  Pages **statiques** construites par Astro (`cd frontend && npm run build`, en conteneur), déposées
  dans `public/app/` (suivi) et servies sous `/app` par le programme ; CSP par empreintes dans chaque
  page ; textes dans `frontend/src/textes/` (S0.7). Une page inconnue reçoit la page « introuvable ».
  Le service sans réseau `public/app/sw.js` est lui aussi une **sortie de la construction** (S6) :
  ne pas l'éditer, le reconstruire.
- `prototype/` — prototype Next.js d'origine (ADR-004) : **absent de ce dépôt public** (il
  appartient à son auteur). Les gates continuent d'ignorer ce dossier s'il existe ; aucun code n'en est repris.

**Domaine d'exemple** : « tâche » (`Tache`, `/api/taches`), partenaire d'entraînement du kit, est
**retiré** (E67, Sprint 1) : code, îlot, goldens et film ; sa table est défaite par la migration
0050 (0001 reste, appliquée). La racine `/` renvoie à l'accueil de l'application (`/app/`).

**Module de mesure du kit** (foyer#28 : fiches `personnes` chiffrées, routes `/api/personnes` et
`/api/mesure/compteurs` sans session, flux vers OpenBao, variables `DF_CHIFFREMENT` et
`DF_OPENBAO_*`) : **retiré du programme livré** (architecture v0.9, E76), avec ses dépendances
(`aes-gcm`, `base64`, `reqwest`) ; sa table est défaite par la migration 0052. Le **gate
`chiffrement` est retiré** avec lui : le port `Chiffreur` n'avait pas d'autre objet dans le projet
(architecture, K11 : « rien en première version »). Le smoke vérifie que ces routes répondent comme
une adresse inconnue.

## Gates — une commande, un code de sortie

Code de sortie : **0 = 🟢**, **1 = 🔴** (un contrôle a échoué) ; **2** = mauvais usage de la
commande. Le serveur qui refuse de démarrer sort en **78** (configuration). Chaque commande tourne
**dans un conteneur** (images `devis-factures-rust:local`, `devis-factures-visual:local`, construites
à la demande par `harness/ensure-images.sh`, ou d'avance par `bash docker/build.sh` ; le plancher a la sienne, `devis-factures-plancher:local`, outils figés par version et empreinte). PostgreSQL
(`devis-factures-postgres`, port hôte 15462) est lancé à la demande ; il est propre au projet.

**Gate lourd** = toute commande qui compile (cargo) ou lance Chromium ; elle passe par
`bash harness/gate-lourd.sh <commande>` (verrou, attente, bridage : « Règles de l'agent »).

| Gate | Commande (depuis la racine) | Lourd | Bloquant | Ce qu'il prouve |
|---|---|---|---|---|
| `plancher` | `bash harness/gate-lourd.sh bash harness/plancher.sh` | oui (clippy) | oui | **secrets** (gitleaks, arbre de travail hors `prototype/` et tout l'historique ; bloquant, valeurs masquées) ; un outil absent ou un rapport manquant échoue. Rapports dans `rapports/plancher/` (ignoré), signés du commit, de sa date et de la version de l'outil : inventaires CycloneDX 1.6 Rust (`cargo-cyclonedx`) et npm (`cyclonedx-npm`), dépendances (`cargo-audit`, `npm audit`), licences, **clippy** (`clippy.json` : avertissements par lint et listés, lints par défaut et `pedantic` ; un code qui ne compile pas échoue) et **injections SQL** (`injections-sql.json`, `harness/plancher/injections-sql.py` : requête non littérale, SQL construit par `format!` ou concaténation ; classé « constante » ou « à relire »). `DF_PLANCHER_CLIPPY=0` saute clippy (le rapport le dit). Un avis de sécurité ou un avertissement ne bloque pas : il se trie en revue de jalon (`docs/conception/05-plan-vulnerabilites.md`) |
| `verify` (structurel) | `bash harness/verify.sh` | non | oui | G1 pas de mot de passe en dur · G2 migrations réversibles, SQL portable · H1 domaine, application et cœur sans infra · D1 règle de dépendance des crates (métier pur, cœur fermé, chemins indirects compris) · C1 contrat présent · N1 aucun nom d'exemple du kit · AV1 fichier d'avis des pièces reprises (S0.5) · R1 aucun appel réseau hors du client unique (S0.6) · X1 aucun HTML brut dans un écran · T1 textes des pages au catalogue (S0.7) |
| `contrat` | `bash harness/gate-lourd.sh bash harness/run-contract.sh` | oui | oui | `openapi/api.json` = document produit par le code ; `frontend/src/genere/api.ts` = client produit par le document, sans `any`, et le client unique compile ; une route sans annotation ne compile pas ; chaque code déclaré est produit par un scénario joué sur la vraie base ; champ inconnu refusé (S0.6) ; **scénarios d'accès croisé produits par un générateur** (story 1.4) : pour chaque route de compte à identifiant, A tente la donnée de B (créée par la route sœur) et reçoit exactement la réponse d'une donnée absente, la donnée de B inchangée ; les listes de A ne montrent rien de B ; une route à identifiant que le générateur ne sait pas nourrir fait échouer le gate ; **schéma de la copie des données** (story 1.5) : `openapi/copie.schema.json` = schéma JSON 2020-12 produit par le code (`cargo run -p df-http --bin openapi -- --copie`), la copie servie relue et validée contre lui, et contrôle écrit d'accès croisé (la copie de B ne porte rien de A ; route listée dans `FICHIERS_DU_COMPTE_CONTROLES`). `--regenerer` réécrit les trois fichiers |
| `unit` + `bdd` | `bash harness/gate-lourd.sh bash harness/run-tests.sh` | oui | oui | domaine et cas d'usage, et tests unitaires de toutes les crates, sans base (`cargo test --workspace`) |
| `integration` | `bash harness/gate-lourd.sh bash harness/run-integration.sh` | oui | oui | persistance contre PostgreSQL réel, login **sans privilège** (échoue sinon) ; base remise à neuf avant et après ; tests des adaptateurs (identité, isolation et PRO1, file des courriels, et le test croisé par dépôt de 1.4 sur **toutes** les tables du propriétaire) **dans les deux modes d'isolation** (S0.8 à S0.10, 1.4) |
| `e2e` | `bash harness/gate-lourd.sh bash harness/e2e-smoke.sh` | oui | oui | serveur réel : parcours de référence, fichiers non servis, en-têtes de sécurité ; en local, le **banc des parcours** (S0.13, `harness/parcours.sh e2e`) : parcours du socle dans Chromium à 360 px, deux sessions, deux onglets, réseau coupé, lien lu dans la file des courriels. `DF_E2E_BASE_URL=https://…` pour viser une adresse en service ; contre un hébergeur réel, `DF_E2E_PROFIL=public` et **un seul passage** |
| `visuel` | `bash harness/gate-lourd.sh bash harness/run-visual.sh` | oui | oui | goldens Chromium (`harness/visual/goldens/`) ; page du gabarit à 360 px, CSP, page « introuvable » (`gabarit.mjs`, S0.7) ; goldens du parcours du banc (`parcours-*.png`, S0.13) ; `DF_VISUAL_MODE=capture` régénère, **jamais sans relecture humaine** d'un golden existant |
| `deploiement` | `bash harness/gate-lourd.sh bash harness/repeter-deploiement.sh` | oui | oui | répétition locale du vrai script de déploiement, deux fois, sur une cible jetable (Debian 12, sans compilateur) ; retour arrière ; aucun appel à l'hébergeur réel |
| `socle` | `bash harness/gate-lourd.sh bash harness/run-socle.sh` | oui | oui | les quatre classes de tests des stories de harnais (`harness/tests/`) |
| `doc-vivante` | `bash harness/gate-lourd.sh bash harness/run-demo.sh` | oui | **non** | preuve de valeur : vidéos des parcours (dont celui du banc, S0.13, à 360 px, une action par seconde) → `harness/demo/vitrine/` |
| `charge` | `bash harness/gate-lourd.sh bash harness/charge/charge.sh` | oui | **non**, hors `ci.sh` | montée en charge **en local** (jamais chez l'hébergeur) : base et service dans un conteneur limité au gabarit d'un serveur à 5 € (1 vCPU, 1 Go ; disque de 50 Go en hypothèse), k6 épinglé, paliers d'utilisateurs simultanés, critère écrit d'avance ; sorties dans `rapports/charge/`, rapport `docs/pilotage/montee-en-charge.md` ; moins de 20 min |
| **tous** | `bash harness/gate-lourd.sh bash harness/ci.sh` | oui | oui | tous les gates bloquants, dans l'ordre ci-dessus ; s'arrête au premier rouge |

`verify` porte aussi, depuis la voie 2 de B0b : **PRF1** (profils `profils/<code>.toml` : forme de
chaque valeur, correspondance de chaque cellule « État » de l'ADR-016, fixture absente du catalogue
livré, révision d'un profil publié ; second lecteur `harness/verify-profils.py`) et **HOM1** (cœur
homologable : dépendances du cœur figées à une version exacte, bloquant ; empreinte, version et
changements depuis la dernière étiquette `coeur-v*`, en rapport non bloquant,
`rapports/hom1/rapport.txt` ; `harness/empreinte-coeur.py`). La suite commune de calcul (FIS1 par le
comportement) est dans `unit` : `coeur-adaptateurs/tests/suite_commune.rs`.

`verify` porte enfin **FIS1** (S0.18, ADR-016 point 8), lexical et structurel
(`harness/fis1.py`) : aucun terme tiré des profils (monnaies et sigles, identifiants, mentions et
prélèvements, codes du dispositif de deux caractères ou plus, dispositifs, pays, fuseaux, plus la
courte liste `A_LA_MAIN`) dans `domaine`, `application`, `adaptateurs`, `http`, les migrations, la
spec du contrat et les sources des écrans, tests compris, sans casse et sur des mots entiers ; aucune
construction de `Monnaie` ou de `Taux` hors du chargement d'un profil ; ni défaut ni contrainte
chiffrée sur une colonne d'argent ou de taux ; aucune liste fermée d'un pays dans le contrat ; aucune
fixture livrée. `python3 -I harness/fis1.py . --lexique` affiche le lexique. Un nom de pays, une
monnaie ou un code du dispositif s'écrit **dans un profil**, jamais dans le code (adresses d'essai :
`.invalid`).

Sprint 3, voie 2 (S0.19 à S0.21, S4) : `verify` porte **G2E** (G2 étendu, `harness/ajout-seul.py`) :
aucune migration ni aucun code ne désactive, ne supprime ni ne remplace les déclencheurs des tables
**en ajout seul** (celles qui portent `ajout_seul_ligne` : `document_emis`, `certification`,
`echeance_conservation`, `image_emise`, `image_document` ; S10 : `paiement`, `droit_encaissement`), hors de la réversion de leur migration
créatrice et d'une migration nommée `…recreer_ajout_seul…` à l'identique ; deux déclencheurs par
table ; aucune ne cite une table effaçable. FIS1 refuse une durée écrite dans une migration et un
délai d'avertissement écrit dans le code ; PRF1 contrôle la **part d'exploitation** de chaque profil
(`profils/<code>.exploitation.toml`, obligatoire, hors du cœur ; le serveur refuse de démarrer, 78,
si elle manque). Le gate `unit` compare l'empreinte du cœur compilée (`adaptateurs/build.rs`) à
celle de HOM1. `integration` joue aussi `emission`, `logo`, `identifiants`, `prix` et `numerotation` (deux modes). S10, voie 1 : `integration` joue aussi `paiements` (6.6 : chaque moyen du profil noté et relu,
contre-passation une seule fois, ajout seul et cloisonnement de la table `paiement` ; 6.7 et 7.3 : état de paiement et sommes en jeu ; 6.13 : droit sur l'encaissement gardé avec le paiement, ajout seul et cloisonnement de `droit_encaissement`) et `emission_facture` porte la remise d'une facture (6.11 : fichier, remise, refus du brouillon, autre compte). S11, voie 1 : `integration` joue aussi `avoirs` (6.5 : avoir partiel rattaché à la facture, qui ne change pas, refus nommés, rejouée, identifiant pris, deux avoirs concurrents dont un seul passe, cloisonnement ; 6.4 : annulation par l'avoir du reste, attendu après avoirs aux paiements et au suivi, paiement refusé sur une facture couverte, « annulée » au suivi ; 6.12 : plafond impossible à contourner en découpant).

S11, voie 2 (1.5) : **copie structurée de ses données**, `GET /api/v1/compte/copie` (« Mon compte »,
section « Mes données ») : une archive ZIP (`LISEZMOI.txt`, `donnees.json`,
`schema/donnees.schema.json`, `documents/*.pdf`, `manifeste.json` en dernier, taille et SHA-256 de
chaque fichier, marque `complet`), lue dans une transaction du propriétaire en lecture seule et
répétable. Le programme de test hors du service : `python3 -I harness/relire-copie.py <archive.zip>
[--resume]` (bibliothèque standard seule ; 0 complète et relisible, 1 incomplète ou invalide, 2
usage). `integration` joue aussi `copie` (deux modes) ; `socle` joue aussi `harness/tests/s1-*.sh`
(`s1-5.sh`) ; le banc des parcours joue `copie.mjs` (golden `parcours-copie-prete.png`, film
`copie`) ; FIS1 et TI1 lisent aussi `openapi/copie.schema.json`.

V12, voie 2 (7.5) : **export d'une période pour son comptable**, `GET
/api/v1/export-comptable?du=&au=` (« Mes factures », page « Export pour le comptable ») : une archive
ZIP `export-comptable-<du>-<au>.zip` (`LISEZMOI.txt`, `documents.csv`, `documents/*.pdf`,
`manifeste.json` en dernier : conteneur et manifeste de la copie), lue dans une transaction du
propriétaire en lecture seule ; bornes comprises, au plus 366 jours. La liste des colonnes du tableau
est une **sortie** : `openapi/export-comptable.colonnes.json`, produite par `cargo run -p df-http
--bin openapi -- --colonnes-export`, comparée par `contrat` et réécrite par `bash harness/gate-lourd.sh
bash harness/run-contract.sh --regenerer` (jamais à la main). `harness/relire-copie.py` relit aussi
cette archive (format `devis-factures.export-comptable`). `integration` joue aussi `export_comptable`
(deux modes) ; `socle` joue aussi `harness/tests/s7-*.sh` (`s7-5.sh`) ; le banc des parcours joue
`export-comptable.mjs` (golden `parcours-export-comptable.png`, film `export-comptable`) ; FIS1 et TI1
lisent aussi la liste des colonnes.

**Effacement à l'échéance (story 1.7, ADR-017, points 4 à 6, amendée le 2026-11-23).** Une tâche du
serveur, **éteinte par défaut** (`DF_EFFACEMENT_A_ECHEANCE`, tableau des réglages ci-dessous ;
**l'allumer sur de vraies données est un arbitrage humain**) : aucune route, aucun écran, contrat
inchangé. Allumée, elle relit les comptes fermés et efface, un compte par transaction, les documents
émis dont la plus tardive des échéances est passée (la base en décide : déclencheurs d'ajout seul),
dans l'ordre des clés, en laissant une ligne par document dans `journal_effacement` (table globale,
jamais effacée, sans contenu ; la commande d'extraction de 8.2 la lit, sans y écrire). La règle d'ajout seul n'est amendée que par **la** migration nommée
`1201_amender_ajout_seul_droit_encaissement`, que `verify` (G2E, `harness/ajout-seul.py`) reconnaît
par son nom exact et relit par une empreinte épinglée : **changer cette migration, ou en écrire une
autre qui remplace `ajout_seul()`, rend `verify` rouge** ; amender de nouveau demande une décision
et un changement du contrôle. `integration` joue l'effacement dans `fermeture` (deux modes, données
antidatées, jamais une horloge injectée) ; `socle` joue aussi `harness/tests/s1-7.sh`.

**Commandes d'exploitation (lot 8).** Elles n'ont **aucune route et aucun écran** : elles se lancent
sur la machine du service, par le binaire du serveur lui-même, qui n'écoute alors sur aucun port, ne
joue aucune migration et ne lance aucune tâche (`http/src/exploitation.rs`). Même configuration et
mêmes gardes que le serveur (base, profils, login sans privilège : 78 sinon) ; 0 fait, 1 refus, 2
usage. **Violation de données (story 8.1, NF-16 a et b)** : `server exploitation violation lister
<périmètre.json> [--rapport <fichier>]` rend les comptes touchés (à l'écran, avec l'adresse de
chacun) et le délai E1 qui gouverne, sans rien écrire ; `server exploitation violation prevenir
<périmètre.json> --confirmer [--rapport <fichier>]` dépose un avertissement par compte dans la file
des courriels (sorte `avertissement_violation`, une seule fois par signalement : contrainte unique
de la migration 1300 ; la tâche d'envoi du serveur l'envoie) et mesure le temps de la détection au
dernier dépôt. Le périmètre est un fichier JSON (`signalement`, `detecte_le`, `elements` : une
`table` du registre `domaine/src/violation.rs` et `lignes`, `periode` ou `toute_la_table`) ; le
rapport (fichier neuf, jamais écrasé) ne porte que des identifiants de comptes, le délai, des
instants et des états, **aucune adresse**. **Aucun délai n'est écrit dans le code** (FIS1) : il se
lit de E1, part d'exploitation du profil de chaque compte. Accès hors propriétaire énuméré
(`AccesPlateforme::Violation`, liste de S0.9) : la table des comptes, puis chaque compte posé un à
un, sans politique transversale. **Toute table nouvelle s'ajoute au registre de
`domaine/src/violation.rs`** (un essai d'intégration le compare au schéma réel et rougit sinon).
`integration` joue l'exercice sur le binaire (`-p df-http --test exploitation`, deux modes, aucun
envoi configuré) et le relevé en base dans `fermeture` ; `socle` joue aussi `harness/tests/s8-*.sh`
(`s8-1.sh`, `s8-2.sh`). **Lancer `prevenir` sur de vraies données envoie de vrais courriels : c'est
un geste de l'exploitant, jamais d'un script ni d'un agent.**

**Documents conservés d'un compte fermé (story 8.2, FR-009 ; ADR-017, point 7).** `server
exploitation extraire <compte> --sortie <archive.zip> [--motif <texte>] [--demande-du <AAAA-MM-JJ>]`
écrit, dans un **fichier neuf** de la machine de l'exploitant (jamais écrasé, lisible de lui seul),
l'archive des documents émis qu'un compte **fermé** garde encore : format de la copie de 1.5,
`perimetre` `documents-conserves`, avec `compte_ferme_le`, `documents_emis` et `echeances` (une par
document, `null` si aucune échéance n'est écrite) ; les sections effacées à la fermeture **n'y
figurent pas, pas même vides**. Son schéma est une **sortie** (`openapi/documents-conserves.schema.json`,
générée par `bash harness/run-contract.sh --regenerer`, comparée par `contrat`, embarquée dans chaque
archive) ; `python3 -I harness/relire-copie.py <archive.zip>` la relit hors du service. La commande
**affiche l'adresse de contact** du compte et **n'envoie aucun courriel** : la remise se fait hors
du service (défaut en attendant R18 : au titulaire seul, à cette adresse seule). Chaque extraction
laisse une ligne dans `trace_extraction` (migration 1301 : table globale déclarée, **en ajout seul,
jamais effacée**, ni par la fermeture ni par l'effacement de 1.7 ; motif, date de la demande,
nombre de documents, empreintes SHA-256 de l'adresse de remise et de l'archive, jamais l'adresse) ;
**la trace est écrite avant que l'archive ne reçoive son nom**. Motif par défaut « demande du
titulaire », date de la demande par défaut ce jour. Refus (1, ni archive ni trace) : compte ouvert
(il a sa copie), compte inconnu, motif vide, date illisible ou à venir, fichier de sortie déjà là,
et **compte déjà effacé entier par 1.7** (il ne reste rien à extraire ; ses traces d'avant
demeurent). Accès énuméré `AccesPlateforme::Extraction` (liste de S0.9) : la ligne du compte, le
journal des effacements en lecture, la trace en ajout ; les documents se lisent dans la transaction
du compte, en lecture seule. `integration` joue l'extraction sur le binaire et fait relire son
archive par `relire-copie.py`. **Extraire les documents d'un vrai compte et les remettre est une
décision de l'exploitant, jamais d'un script ni d'un agent.**

**Facture d'acompte (story 6.9, FR-057 ; `[RÉEL : ATTEND R8]`).** Le type n'est proposé que si le
profil du pays de l'entreprise l'offre (P7 `types_offerts`) : `GET /api/v1/acomptes/offre` le dit à
l'écran, `POST /api/v1/acomptes` crée le brouillon (depuis un devis **accepté**, ou sans devis) et
refuse sinon (`acompte_non_offert`, `acompte_refuse`). Le brouillon naît **sans ligne** : le service
ne calcule aucune part, et **rien n'est déduit** sur la facture du devis, qui nomme ses acomptes et
prévient. Ensuite c'est une facture : mêmes routes, même émission (suite de numérotation de son
type), même rendu (gabarit de la facture, titre du type), mêmes avoirs, liens, export
(`facture-acompte`), copie, fermeture, extraction et effacement. Le type et le devis d'origine sont
gardés en base et **immuables** (migration 1400, dont la réversion est **refusée** tant qu'il existe
une facture d'acompte). Aucune valeur de pays dans le code : tout vient du profil. `integration`
joue `--test acompte` (deux modes) ; le banc des parcours joue `acompte.mjs`. **Pas à de vrais
utilisateurs avant la réponse à R8** (`docs/pilotage/ecarts-s14-voie1.md`, S14V1-E1).

Un clone neuf n'a besoin de rien d'autre : `git clone …`, puis `bash harness/gate-lourd.sh bash
harness/ci.sh`. La première fois, les images se construisent et les dépendances se téléchargent
(volume `devis_factures_cargo`, partagé ; dossier de compilation `devis_factures_target` pour le dépôt
principal, et un volume à part pour tout autre arbre de travail ou clone, suffixé de l'empreinte de son
chemin : deux arbres montés en `/app` ne partagent jamais leurs binaires). De même, **une base et un
login par arbre** dans le PostgreSQL du harnais : `devis_factures_app` pour le dépôt principal,
`devis_factures_app_<empreinte>` pour tout autre arbre ou clone, la même empreinte (12 caractères du
SHA-256 du chemin) : un arbre ne trouve jamais dans la base les migrations d'un autre. Le rôle
`devis_factures_proprietaire` (sans login, sans privilège) reste commun. Avant de supprimer un arbre
ou un clone : `bash harness/oublier-arbre.sh`, depuis lui (volume, base et login ; refusé, code 2,
sur le dépôt principal).

## Poste et forge : les mêmes contrôles (S0.14)

- **Avant chaque poussée**, sur le poste : le crochet `.githooks/pre-push` joue la suite complète
  (`bash harness/gate-lourd.sh bash harness/ci.sh`) et arrête la poussée au premier rouge ; il
  refuse aussi une poussée dont l'arbre a des modifications suivies, ou qui ne pousse pas `HEAD`.
  Installation, une fois par clone : `git config core.hooksPath .githooks`.
- **Sur la forge** (`.github/workflows/ci.yml`, minutes payantes) : toute branche autre que `main`,
  le **plancher (sans clippy : `DF_PLANCHER_CLIPPY=0`) et `verify`** (rien ne compile) ; `main`, la suite complète puis le dossier de preuves, archivé sous le nom
  `preuves-<commit>`. Actions figées par empreinte, jeton en lecture seule, aucun secret lu.
- **Dossier de preuves** : `bash harness/preuves.sh <dossier>`, après `ci.sh` (rapports du
  plancher, HOM1, FIS1, manifeste signé du commit et de sa date ; même commit, même dossier).
- Politique de signalement : `SECURITY.md` (responsable et canal : à désigner, T7).

## Configuration du serveur (tout par l'environnement, préfixe `DF_`)

| Variable | Rôle | Défaut |
|---|---|---|
| `DF_DATABASE_URL` (ou `DF_DB_HOST` avec `DF_DB_PASSWORD`, et `DF_DB_PORT`, `DF_DB_NAME`, `DF_DB_USER`) | base PostgreSQL | **aucun** : sans elle, le serveur refuse de démarrer (code 78) et nomme la variable |
| `DF_DB_TLS` | liaison avec la base : `exige` (TLS obligatoire), `verifie` (TLS et certificat vérifié, nom d'hôte compris), `desactive` (en clair : base sur la même machine seulement) ; une base qui refuse la liaison exigée, ou un certificat non reconnu, fait refuser le démarrage (78) | `exige` |
| `DF_DB_CA` | autorité (fichier PEM) qui signe le certificat de la base, en mode `verifie` ; à défaut, les autorités publiques embarquées | absent |
| `DF_HTTP_HOST`, `DF_HTTP_PORT` | adresse d'écoute, IPv4 ou IPv6 | `127.0.0.1`, `8080` |
| `DF_HTTP_KEEP_ALIVE_S` | durée, en secondes, pendant laquelle une connexion HTTP/1.1 reste ouverte sans requête ; plus longue que le délai d'inactivité des clients et du relais de l'hébergeur, pour que ce soit le client qui ferme (sinon un `POST` part sur une connexion fermée : banc de charge, `docs/pilotage/montee-en-charge.md`) ; `0` désactive ; vide : le défaut ; illisible ou plus d'une heure, refus de démarrer (78) | `120` |
| `DF_PUBLIC_DIR` | dossier du front statique, le seul servi | `./public` |
| `DF_MIGRER` | `1` : appliquer les migrations manquantes avant d'écouter | absent |
| `DF_ADRESSE_PUBLIQUE` | adresse publique du service (`https://…` ; `http://` vers la machine même seulement), seule base des liens écrits dans un courriel, jamais tirée d'une requête (story 1.1) ; posée par `deployer.sh` dans le `.env` de l'instance ; mal formée, refus de démarrer (78) | absent : l'inscription répond 503 |
| `DF_EFFACEMENT_A_ECHEANCE` | tâche d'effacement à l'échéance (story 1.7, ADR-017, point 6) : **absent ou vide, elle est éteinte** et n'efface rien (les échéances s'écrivent quand même à chaque fermeture) ; `allumee`, à la lettre près, l'allume : au démarrage puis chaque jour, les documents émis des comptes fermés dont l'échéance est passée sont effacés **pour de bon** ; toute autre valeur : refus de démarrer (78). **L'allumer sur une instance qui porte de vraies données est un point irréversible : arbitrage humain** (`foyer/pilote/arbitrage.md`) ; aucun script de `harness/` ni de `deploiement/` ne pose ce réglage, les gates allument la tâche par son cas d'usage, sur leurs bases d'essai | absent (éteinte) |
| `DF_ISOLATION` | isolation par propriétaire (S0.9) : `sans_role` (le login est propriétaire des tables, la politique forcée le soumet) ou `role` (la transaction prend `devis_factures_proprietaire`, posé par l'administrateur de la base) ; un login superutilisateur ou `BYPASSRLS`, ou une valeur inconnue, fait refuser le démarrage (78) | `sans_role` |
| `DF_SMTP_HOTE` (+ `DF_SMTP_PORT`, `DF_SMTP_TLS`, `DF_SMTP_UTILISATEUR`, `DF_SMTP_MOT_DE_PASSE`, `DF_SMTP_EXPEDITEUR`) | envoi des courriels de la file (S0.10) ; absente : rien ne part, les messages restent dans la file ; `DF_SMTP_TLS` : `starttls` (défaut) ou `tls`, `aucun` seulement vers la machine même, sinon refus de démarrer (78) | absent |
| `DF_COOKIE_SECURE` | `0` retire l'attribut `Secure` des cookies de session (harnais en clair sur 127.0.0.1 seulement) | posé |
| `DF_LIEN_CONSULTATION_DUREE_J` | durée de validité, en jours, d'un lien de consultation d'une facture ou d'un avoir (story 5.7, ADR-019, question R20) : entier de 1 à 3660 ; absente ou illisible : le défaut | 30 |
| `DF_LIEN_CONSULTATION_FICHIERS_PAR_JOUR` | fichiers fabriqués au plus par lien de consultation et par fenêtre de 24 heures, puis 429 (story 5.7, ADR-019, point 4) : entier de 1 à 1000 ; absente ou illisible : le défaut | 20 |
| `DF_SESSION_DUREE_S` | durée d'une session, glissante, en secondes (E68 ; ADR-005, défaut O9) | `2592000` (30 jours) |
| `DF_LIEN_CONFIRMATION_DUREE_S` | validité du lien de confirmation de l'adresse, en secondes ; un compte en attente est effacé après elle | `86400` (24 heures) |
| `DF_LIEN_MOT_DE_PASSE_DUREE_S` | validité du lien de nouveau mot de passe, en secondes | `3600` (une heure) |
| `DF_INSCRIPTION_ESPACEMENT_S`, `DF_INSCRIPTION_ENVOIS_PAR_JOUR` | garde-fou de l'inscription : espacement de deux messages pour une adresse (secondes), et nombre au plus sur 24 heures | `900` (15 minutes), `5` |
| `DF_VERROU_ECHECS`, `DF_VERROU_INITIAL_S`, `DF_VERROU_MAX_S` | verrou de connexion : échecs avant le verrou, premier verrou (doublé à chaque échec de plus) et verrou le plus long, en secondes | `5`, `60`, `3600` |

Durées et plafonds de l'identité (E68) : chacun facultatif, absent ou vide vaut le défaut de
l'ADR-005 (amendement 2) ; une valeur qui n'est pas un entier positif (zéro, signe, virgule, plus de
dix ans pour une durée, plus de 1 000 pour un nombre), ou un premier verrou plus long que le dernier,
fait refuser le démarrage (78) en nommant la variable, jamais la valeur reçue.

Le serveur compresse ses réponses (gzip, brotli, zstd, selon `Accept-Encoding`), pose lui-même
les en-têtes de sécurité (HSTS, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`) et
tient un journal des requêtes sur la sortie d'erreur **sans donnée personnelle** : méthode, motif de
la route (`/api/v1/…/{id}`), code et durée ; jamais l'adresse réelle, la chaîne de requête, un
corps, un en-tête, un jeton ou une adresse électronique.

Le PostgreSQL du harnais accepte TLS, avec un certificat signé par une autorité propre au harnais
(copiée dans `~/.cache/devis-factures/tls/autorite.crt`) : tous les gates se jouent sur une liaison
chiffrée (le gate `integration` le vérifie côté base).

Exemple sans valeur réelle : `.env.example`. Seules exceptions au préfixe, parce qu'elles sont
nommées par l'hébergeur : `IP` et `PORT` (fournies par la plateforme au lancement) et
`ALWAYSDATA_TOKEN`, `ALWAYSDATA_API`, `ALWAYSDATA_SITE` (scripts de déploiement).

## Persistance et migrations

- PostgreSQL, **un seul adaptateur** : sqlx, SQL écrit à la main, requêtes paramétrées (ADR-006 ;
  l'adaptateur sea-orm du kit est retiré).
- Migrations `database/migrations/pending/NNNN_nom.up.sql` et `.down.sql`, **embarquées** dans les
  binaires (`sqlx::migrate!`) et tracées (`_sqlx_migrations`) : `migrate up|down|status`, ou au
  démarrage du serveur si `DF_MIGRER=1`. **Une migration appliquée ne se modifie plus.**
- Tous les gates se connectent avec `devis_factures_app` (suffixé hors du dépôt principal, voir plus haut), **ni superutilisateur, ni `BYPASSRLS`, ni
  créateur de rôles**, comme sur un PostgreSQL géré par un hébergeur.

## Déploiement

Scripts et guide : `deploiement/alwaysdata/` (`construire.sh`, `deployer.sh`, `revenir.sh`,
`lancer.sh`). Le serveur de l'hébergeur ne compile rien : le binaire sort de l'image du projet. Le
gate `deploiement` répète tout en local avant d'y aller. La cible réelle (bloc « Cible de
déploiement » de `PROJET.md`) n'est touchée qu'en vague L, par le rôle `deployeur-heberge`.

## Règles de l'agent

- **Rien n'est poussé** vers un dépôt distant sans un **oui explicite de Gilles Maury** (et, pour le
  dépôt du porteur du projet, son accord). Aucune CI distante n'est déclenchée : toute la CI tourne en local.
- **Gates lourds bridés, un à la fois**, tous projets du poste confondus : avant, regarder `uptime`
  et `docker ps` (si une compilation de Carnet ou d'un autre projet tourne, attendre) ; toujours par
  `bash harness/gate-lourd.sh …`, qui prend le verrou `~/.cache/devis-factures/gate-lourd.lock`,
  lance sous `nice -n 19` et transmet `DF_CARGO_JOBS=4` aux conteneurs (`CARGO_BUILD_JOBS`).
  `nice` n'atteint pas les `rustc` d'un conteneur : la limite y passe aussi par un
  `.cargo/config.toml` local (`[build]` / `jobs = 4`), exclu par `.git/info/exclude`, à recréer dans
  tout clone de travail.
- **Carnet (`../rmm`) en lecture seule** : on le lit, on ne le modifie jamais. Une pièce reprise a
  son commit, qui cite le fichier et le commit d'origine, et sa ligne au fichier d'avis (ADR-015).
- **Ne jamais lire un `.env`** (ni du projet, ni d'un autre) ; seul `.env.example`, sans valeur
  réelle, est suivi. Aucun secret dans le dépôt ni dans un registre.
- Respecter l'ordre des couches ; jamais d'infra dans le domaine ou l'application.
- Migrations réversibles, SQL portable (pas de `SERIAL`, pas de `NOW()`) ; ne jamais modifier une
  migration appliquée.
- Régénérer le document et le client après toute modification du contrat (`bash harness/gate-lourd.sh
  bash harness/run-contract.sh --regenerer`, en conteneur) ; ne jamais les éditer à la main.
- Les documents de conception (`docs/conception/`, `docs/adr/`) ne se modifient pas en fabrication :
  un écart s'écrit dans `docs/pilotage/ecarts-fabrication.md`.
- Chaque story porte ses **quatre classes de tests** (`@happy`, `@negative`, `@edge`, `@security`),
  exécutées par un gate. Un commit par étape conclusive, `nouveau(<story>): …` ; mettre à jour
  `PROJET.md` (gates, position, mesures).
