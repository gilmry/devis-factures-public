# Écarts de fabrication — Sprint 3, voie 2 (S0.19, S0.20, S4, S0.21)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/s3-voie2`, partie de `foyer/fabrication` à `caee2eb`). Même règle que
`ecarts-fabrication.md` : un écart entre la conception et ce qui est fabriqué s'écrit ici, daté, avec
ce qu'il coûte et qui peut le renverser ; les documents de conception ne sont pas modifiés. Les
numéros (S3V2-E…) sont propres à cette voie ; le pilote les reportera au rapprochement. `PROJET.md`
n'est pas touché (consigne du pilote) : position, gates, mesures et avis de la tête sont à y
reporter par lui.*

## S0.19 — l'émission (2026-11-19)

- **S3V2-E1 — étape D, rouge non observé** : les tests du module `coeur::emission` et la suite
  commune d'émission ont été écrits avec le code, verts au premier passage ; le rouge n'a pas été
  vu séparément. La suite commune d'émission lit des sections `[[emissions]]` ajoutées aux valeurs
  attendues des deux profils (`profils/ne.attendus.toml`, `profils/fixtures/fr.attendus.toml`) :
  elles ne sont ni dans le profil, ni dans l'empreinte du cœur (HOM1 les écarte).
- **S3V2-E2 — lectures du profil, formes divergentes gardées** : qui attribue le numéro se lit à
  `P8 attribue_par`, ou à défaut au champ `attribue_par` de `P8 numero_unique` (la fixture l'écrit
  là) ; la durée P11 se lit en `duree_mois` ou `duree_ans` (× 12). Aucun profil publié n'est
  retouché. Une attribution inconnue, une série autre que « une suite par type de document » ou un
  rang nul sont des refus nommés (le socle ne devine pas).
- **S3V2-E3 — étape A : le port `Numeroteur` est la transaction du dépôt.** L'architecture nomme
  un port `Numeroteur` ; il est tenu ici par `DepotDocumentsEmis::emettre`, qui verrouille le
  compteur de la série et appelle le scellement **sous le verrou** (la date calendaire est demandée
  à l'`Horloge` à ce moment-là : deux émissions d'une même série ne s'inversent pas autour de
  minuit). Un port séparé obligerait à faire traverser la transaction d'un port à l'autre. Le profil
  de l'émetteur est un paramètre du cas d'usage : il viendra de l'entreprise (pays et régime, voie 1)
  quand 4.7 branchera l'émission ; aucune route n'émet encore (premier usage : 4.7). Rouge non
  observé (tests verts au premier passage).
- **S3V2-E4 — étape Ad, horloge et identité du cœur.** `adaptateurs::horloge::HorlogeDuFuseau` :
  le fuseau P14 se lit au jour universel, la date se calcule dans ce fuseau, et le cœur vérifie
  que le fuseau est encore celui du profil à la date rendue. Version de la base inscrite :
  `tzdata <version> (jiff-tzdb <version>)`, lue de `jiff_tzdb::VERSION` (dépendance directe ajoutée,
  même version que celle que `jiff` tirait déjà) et du verrou. **Empreinte du cœur à l'exécution** :
  aucune constante n'existait ; `adaptateurs/build.rs` la calcule à la construction par la règle de
  `empreinte-coeur.py` (fichiers du cœur hors tests, profils embarqués, fermeture des dépendances
  du verrou ; parcours des dossiers au lieu de `git ls-files`, absent du conteneur), et le gate
  `unit` compare les deux calculs (`run-tests.sh` passe la valeur du poste ; le test échoue s'il est
  joué hors du gate). Deux calculs d'une même règle : si l'un change sans l'autre, `unit` rougit.
- **S3V2-E5 — étapes Ad, migration 0300 (`emission`).** Tables `document_emis`, `compteur_numero`
  (effaçable), `certification` et `echeance_conservation` (vides), sous politique du propriétaire
  (PRO1). **Une fonction commune, `ajout_seul(variante)`, dans sa forme finale** : variantes
  `document`, `rattachee` (colonne `document_id`), `image_emise`, `echeance` ; deux déclencheurs
  par table, `ajout_seul_ligne` (ligne : insertion, modification, suppression) et
  `ajout_seul_table` (**vidage** : `TRUNCATE` ne déclenche aucun déclencheur de ligne). Une table en
  ajout seul créée plus tard (S4, 4.8, 5.4, 6.6) ne fait que ces deux `CREATE TRIGGER`. Choix :
  `SECURITY DEFINER` et `search_path` fixé (le rôle du propriétaire, en mode par rôle, n'a aucun
  droit sur `compte`, créée avant les privilèges par défaut de 0003) ; fuseau `UTC` fixé sur la
  fonction (`CURRENT_DATE` suit sinon le réglage de la session) ; durée lue de la ligne par
  `make_interval(months => conservation_mois)`, aucune durée écrite. En mode par rôle, le rôle du
  propriétaire perd `UPDATE`, `DELETE` et `TRUNCATE` sur ces tables (ADR-017, point 4) : le refus y
  est d'abord celui du droit ; les tests prouvent en plus le déclencheur seul par une transaction
  sans changement de rôle, dans les deux modes. **La réversion 0300 retire les tables** (elle est
  la seule où G2 étendu admet le retrait) : sur une base à vrais documents, c'est une migration de
  schéma en production, donc un arbitrage humain. Compteur : ligne posée si elle manque, puis
  `SELECT … FOR UPDATE` ; la date de la dernière émission de la série est gardée sur la ligne et
  une émission antérieure est refusée par le dépôt.
- **S3V2-E6 — au-delà de la story : le seul chemin éprouvé une fois** (`p11_non_renseigne_et_seul_chemin`) :
  sur des données antidatées et un compte mis « fermé » directement en base (1.6 n'existe pas), la
  suppression refusée avant toute échéance, l'échéance refusée si elle précède la durée ou recule,
  puis acceptée, le document effacé, puis son échéance ; **dans une transaction abandonnée**. Ce
  n'est pas la tâche de 1.7 : la preuve que la forme finale n'aura pas à être réécrite. Rouge du
  premier passage : deux défauts du test lui-même (vidage refusé d'abord par la clé étrangère, une
  échéance écrite sous le mauvais compte), pas du code.
- **S3V2-E7 — étape H, G2 étendu (`G2E`) et règle de structure dans `verify`** :
  `harness/ajout-seul.py`, sur les migrations et le code du programme (sources des crates,
  scripts de `deploiement/` et de `harness/`, hors tests). Une table est en ajout seul quand une
  migration lui pose `ajout_seul_ligne` : la liste se tire des migrations, elle ne s'écrit pas.
  Refusés : `DISABLE TRIGGER`, retrait ou modification d'un déclencheur `ajout_seul_*`, retrait,
  remplacement ou modification de la fonction, `session_replication_role`, `DROP TABLE` d'une table
  en ajout seul ; admis seulement dans la réversion de la migration créatrice, et, pour
  `CREATE OR REPLACE FUNCTION ajout_seul` au texte identique (espaces normalisés), dans une
  migration nommée `…recreer_ajout_seul…`. Les deux déclencheurs sont exigés dans leur forme ;
  aucune clé étrangère d'une table en ajout seul vers une table effaçable, aucune sur
  `document_emis.client`. La même règle est aussi lue **dans le catalogue de la base** par le gate
  `integration` (témoin : une table d'essai qui cite `client`). **FIS1 structurel étendu** : ni
  défaut ni contrainte chiffrée sur une colonne de durée ou d'échéance, ni intervalle chiffré, dans
  une migration. Rouge observé : `harness/tests/s0-19.sh` (17 cas) rouge avant le contrôle, puis
  vert. Limite : un contrôle lexical ; un `EXECUTE` construit pièce à pièce dans une fonction le
  contournerait (même famille que la limite nommée de l'ADR-017 ; relecture T11).
- **S3V2-E8 — S0.19 n'ajoute aucune route** (premier usage : 4.7) : le contrat, le client et le
  générateur de scénarios croisés ne changent pas. « Données et flux » de l'architecture : les
  tables `document_emis`, `compteur_numero`, `certification` et `echeance_conservation` sont à y
  porter (document de conception non modifié).

## S0.20 — ce qu'un profil interdit ne s'émet pas (2026-11-19)

- **S3V2-E9 — quatre codes contrôlés, le contrôle échoue fermé.** Le socle contrôle `ligne_de_taxe`,
  `taux_de_taxe`, `montant_de_taxe` et `mention_de_la_taxe` (les quatre du profil livré) sur le
  contenu que le service écrirait (lignes de taxe et textes), avant de sceller. « Mention de la
  taxe » se lit sans aucun mot écrit dans le code : un texte dont la provenance est P4, ou qui
  reprend le libellé d'un traitement qui facture la taxe (lu du profil à la date). Un code inconnu
  du socle, ou une liste « non renseignée », est un refus nommé. Forme gardée : la fixture écrit
  sa liste vide sans identifiant (`liste`), le profil livré par régime (`interdit`) : les deux sont
  lues. **Limite** : un sigle de la taxe écrit dans un texte du gabarit sans provenance et sans le
  libellé d'un traitement ne serait pas vu ; le gabarit (5.1) n'écrira que des textes du catalogue
  et du profil, à provenance posée. Le texte libre saisi (désignations) n'est pas lu (limite nommée
  de l'ADR-016, point 4).
- **S3V2-E10 — « aucun contournement par le contrat »** : aucune route d'émission n'existe ; la
  demande d'émission est un type Rust sans champ de référence ni de « forcer ». Le cas « champ
  inconnu refusé » se prouvera avec la route de 4.7 (désérialisation stricte, comme toute route).
  Rouge observé : les cinq tests du cœur rouges avant le contrôle, puis verts ; le cas `@security`
  par interdiction est produit du profil (il échoue si une interdiction n'a pas de cas).

## S4 — le logo de l'entreprise, figé sur chaque document émis (2026-11-19)

- **S3V2-E11 — étape A, bornes techniques posées** (`domaine::logo`) : poids au plus **1 Mio**
  (413 au-delà) ; image gardée au plus **600 px** de côté (réduite, jamais agrandie) ; au-delà de
  **4 000 px** de côté, refus sans décodage (image piégée qui gonflerait en mémoire). PNG, JPEG et
  WebP ; SVG exclu (script), comme Carnet. Le type réel se lit **aux octets** (signature) : un
  fichier annoncé image mais d'un autre type est refusé, nommé. Choix réversibles, à écrire dans
  la doc d'utilisation. L'émission lit le logo du jour et le passe au dépôt, qui le fige dans la
  même transaction ; l'instantané le cite par l'empreinte des octets ré-encodés. Rouge non observé
  (tests verts au premier passage).
- **S3V2-E12 — étapes Ad, migration 0301 (`logo`)** : `logo_entreprise` (effaçable, une ligne par
  compte, remplacée), `image_emise` (variante `image_emise`, clé `(compte, empreinte)`, ne cite que
  `compte`) et `image_document` (variante `rattachee`, clés vers `document_emis` et `image_emise`,
  deux tables en ajout seul) : aucune fonction réécrite, deux `CREATE TRIGGER` par table. Le dépôt
  des documents fige le logo **dans la transaction de l'émission** (`ON CONFLICT DO NOTHING` sur
  l'image : une ligne par image distincte) et refuse un document qui ne cite pas l'image reçue.
  **À reporter à 1.6** (ADR-017, point 2) : `logo_entreprise` s'efface à la fermeture, comme
  `entreprise` ; `image_emise` et `image_document` restent. Pièce de Carnet `adaptateurs/src/logo.rs`
  transposée (AVIS-TIERS.md).
- **S3V2-E13 — étape C, trois routes sans identifiant** : `PUT`, `GET` et `DELETE
  /api/v1/entreprise/logo` (portée « Compte »). Le corps du dépôt est **le fichier** (`image/png`,
  `image/jpeg`, `image/webp`), lu par la route sous sa borne (1 Mio, `to_bytes_limited`, et
  `Content-Length` lu d'abord) au lieu des 64 Kio d'un corps JSON : 413 et 415 avec l'enveloppe
  d'erreur unique. Relecture avec un type fixe (celui du ré-encodage, PNG ou JPEG) et
  `Content-Disposition: inline`. **Aucune route à identifiant** : le générateur de scénarios
  croisés n'a rien à nourrir (et ne se tait pas : il n'y a pas de `{id}`) ; le logo d'un autre se
  prouve par deux scénarios écrits (`logo_lire` et `logo_retirer` par un autre compte : 404) et par
  le test croisé par dépôt de 1.4 (la table `logo_entreprise` y entre d'elle-même). **Le contrat ne
  porte pas l'empreinte de l'image** : le contrôle `@security` du gate refuse le mot dans tout le
  document (empreinte d'un secret) ; la vue rend type et dimensions. Le client généré type le
  corps binaire en `string` : l'îlot passe le fichier tel quel (`bodySerializer`).
- **S3V2-E14 — étapes F1, F2 et P.** Îlot neuf `LogoEntreprise.svelte`, sous le formulaire de
  « Mon entreprise » : l'image se relit par le client unique et se montre par une adresse `data:`
  (la CSP des pages admet `img-src 'self' data:` ; une adresse `blob:` y serait bloquée), le champ
  de fichier est caché derrière une étiquette à l'allure d'un bouton (44 px) ; textes au catalogue
  (`textes/entreprise.ts`, `logo`). `public/app/` **reconstruit en entier** (empreintes des
  fichiers changées par le style et le client régénéré). Parcours de FC-1 étendu (même parcours,
  trois angles) : refus d'un faux fichier, dépôt, relecture du service (type fixe), rechargement,
  remplacement, retrait (le service ne le sert plus). **Goldens** : un neuf,
  `parcours-entreprise-logo` (avec logo) ; **deux existants réécrits**, `parcours-entreprise-erreur`
  et `parcours-entreprise-remplie` (sans logo : le bloc « Logo » apparaît sous le formulaire,
  15 à 20 % de pixels changés), retirés puis réécrits par le gate `visuel` en mode `compare`
  (golden absent), jamais par `DF_VISUAL_MODE=capture`, **à relire** ; second passage à 0 %.
  `parcours-entreprise-vide` inchangé (le bloc est sous la ligne de flottaison). **Non fait** : le
  « dépôt interrompu par une coupure » est prouvé au traitement (fichier tronqué : refusé) et non
  dans le navigateur ; l'antivirus manque, comme dans Carnet (écart à faire accepter, ADR-015).

## S0.21 — la part d'exploitation du profil, hors du cœur (2026-11-19)

- **S3V2-E15 — même validation, sans recopie** : le lecteur de valeurs du cœur devient
  paramétrable par schéma (`coeur::profil::lire_part`, et `resoudre_valeurs` pour la résolution à
  une date) ; `Profil::depuis_texte` l'emploie avec P1 à P14. **Le schéma E1 et la lecture des
  fichiers sont hors du cœur** (`adaptateurs::exploitation`) : le cœur prête sa règle, il ne lit pas
  la part ; la part n'entre pas dans l'empreinte du cœur (HOM1 ne lit que `PROFILS_LIVRES`). Coût :
  l'empreinte du cœur change une fois (fonction ajoutée), comme pour S0.19 ; version 0.1.0 non
  livrée, journal complété. Fichiers : `profils/ne.exploitation.toml` (E1 : 72 heures, source,
  réserve, `texte_du` 2022-12-16, `constatee_au` 2026-11-18, d'après l'ADR-016, points 5 et 10) et
  `profils/fixtures/fr.exploitation.toml` (E1 « non renseigné (non instruit) »), en-tête
  `[exploitation]`. Refus de démarrer (78) si une part manque ou est mal formée.
- **S3V2-E16 — PRF1 et FIS1 étendus** : PRF1 lit le schéma E1 dans l'adaptateur, valide la forme,
  exige une part par profil, contrôle les cellules « État » des **lignes E1** des points 10 et 11
  (S0.15 les écartait) et la révision d'une part publiée. **Retouche du contrôle de forme** : une
  sous-valeur étiquetée « réserve : » est une explication, jamais un état (la cellule E1 du Niger
  cite des ordonnances de 2026 dans sa réserve). FIS1 : « N heures » et « N h » entrent au lexique
  (N lu de E1) ; une ligne du champ qui parle de délai, d'avertissement ou de violation et porte N
  (ou N × 3 600) est un défaut. Rouge observé : `s0-21.sh` avant les contrôles.
- **S3V2-E17 — défaut du harnais trouvé en passant** : `nettoyer_copies` (`harness/tests/lib.sh`)
  efface **toutes** les copies `df-socle.*` du poste, celles d'un autre script ou d'un autre arbre
  qui joue ses tests au même moment (vu : une copie de la voie 2 vidée pendant son test, par le
  `run-socle.sh` de la voie 1 joué hors de ce verrou). Ici, les copies se nomment
  `df-socle-<pid>.*` (hors du motif de l'ancien ménage) et le ménage ne touche que celles du script
  (`lib.sh`, `s0-2.sh`, `s0-14.sh`). **La voie 1 garde l'ancien `lib.sh`** jusqu'au rapprochement :
  ses copies restent exposées au ménage d'un autre script ; joués sous `gate-lourd.sh`, un seul à la
  fois, les gates ne se croisent pas.
- **S3V2-E18 — après une première répétition de `ci.sh` (rouge au `socle`, S0.21)** : le contrôle
  « la part n'est pas dans l'empreinte » cherchait le mot dans tout le rapport HOM1, qui cite les
  sujets des commits du cœur (dont « part d'exploitation ») ; il lit désormais la seule ligne des
  fichiers. Reprises du même lot : G2E refuse aussi `ENABLE REPLICA|ALWAYS TRIGGER` (un déclencheur
  rendu muet sans `DISABLE`), avec son cas ; S0.19 prouve en base la colonne `client` sur une vraie
  fiche (modifiée puis supprimée sans refus venu du document, colonne inchangée) et la relecture
  identique d'un document après une révision du profil ; le test du cœur sur la révision devient
  réfutable ; S0.21 prouve le branchement au démarrage (avant la base et l'écoute, refus 78, et le
  journal du vrai serveur). Un fichier livré absent est une **erreur de compilation**
  (`include_str!`) : « profil sans fichier » se lit « profil au catalogue sans part livrée », refusé
  au démarrage et par PRF1.
- **S3V2-E21 — doc vivante** : le film de FC-1 (`premier-compte`) est refilmé avec le logo (refus,
  dépôt, remplacement, retrait) ; les trois autres films, réencodés par le même passage sans
  changement de parcours, sont **remis à leur version commitée** (conflits binaires évités avec la
  voie 1), la vitrine réassemblée.

## À trancher (remonté au pilote)

- **S3V2-E19 — G8, mention de la taxe écrite par une liste du profil.** La liste P7 `arrete_000155`
  du profil livré porte « total hors TVA » et « taux et montant de la taxe » ; le premier gabarit
  (5.1) qui écrirait ces mentions sous le forfait passerait le contrôle de S0.20 (provenance P7,
  aucun libellé de traitement P4). Fermer le trou demande que **le profil nomme la taxe** (une clé de
  plus, une révision des deux profils) ou que le gabarit filtre les mentions par régime (P7
  `mentions forfait` : « mêmes mentions moins tout ce qui touche la TVA ») : décision de produit et
  de profil, pas un mot écrit dans le code (FIS1). À trancher avant 5.1.
- **S3V2-E20 — antivirus du logo** : absent, comme dans Carnet (ADR-015) ; le fichier est décodé
  puis ré-encodé depuis ses pixels, jamais resservi tel quel. Écart à faire accepter.
