# Écarts de fabrication — Sprint 1, voie 2 (E67, E68, story 2.1)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/s12-voie2`, partie de `foyer/fabrication` à `7fc1418`). Même règle que
`ecarts-fabrication.md` : un écart entre la conception et ce qui est fabriqué s'écrit ici, daté, avec
ce qu'il coûte et qui peut le renverser ; les documents de conception ne sont pas modifiés. Les
numéros (S1V2-E…) sont propres à cette voie, pour ne pas croiser ceux de la voie 1 ; le pilote les
reportera au rapprochement. `PROJET.md` n'est pas touché (consigne du pilote).*

## E67 — retrait du domaine d'exemple du kit (2026-11-19)

Fait selon l'inventaire d'E67 ; ferme E67 et le reste dû d'E2.

- **S1V2-E1 — ce qui part** : domaine (`Tache`, `TacheError`, `TacheRepository`, `TITLE_MAX` et
  leurs tests), application (quatre cas d'usage, `application/tests/application.rs`), adaptateurs
  (dépôt CQRS ; la section `[cqrs]` du binaire `integration` devient `[migrations]` : toutes les
  migrations défaites puis rejouées, ce qu'elle prouvait déjà en passant), `http/src/taches.rs`, ses
  quatre routes du catalogue, ses schémas et son étiquette du contrat (document et client
  régénérés), `frontend-taches/`, `public/index.html`, `public/ilot-taches/`, le harnais visuel de
  l'îlot (`harness/visual/visual.mjs`) et le film (`harness/demo/record-taches.mjs`, avec
  `scene.mjs`, dont il était le seul lecteur). Restent, parce que d'autres s'en servent : `RepoError`,
  `Clock`, `IdGenerator`, `application::Error` (module de mesure foyer#28), `RealClock`,
  `UuidGenerator`.
- **S1V2-E2 — migration 0050** (`0050_retirer_taches`) : `DROP TABLE taches` ; sa réversion recrée la
  table à l'identique de 0001, vide. 0001 n'est pas modifiée (appliquée partout). La ligne `taches`
  de `database/tables-globales.txt` part. Les fichiers 0001 restent : le smoke vérifie toujours
  qu'un fichier de migration n'est pas servi.
- **S1V2-E3 — goldens et film retirés** : `harness/visual/goldens/page-taches.png`,
  `harness/visual/goldens/ilot-taches.png` ; `harness/demo/vitrine/videos/taches-parcours-de-reference.webm`
  et `.json`. Aucun golden du parcours n'est réécrit par E67. La vitrine (`index.html`) est
  régénérée par `doc-vivante` ; son titre ne nomme plus « Tache ».
- **S1V2-E4 — `/` renvoie à l'accueil de l'application** (choix du pilote, défaut réversible) :
  renvoi temporaire (302) vers `/app/`, en GET comme en HEAD (`df_http::pages::racine`, monté avant
  les fichiers). L'accueil est protégé : sans session, il renvoie lui-même à la connexion. Les
  en-têtes de sécurité sont vérifiés sur ce renvoi (smoke, S0.3).
- **S1V2-E5 — panne de la base** (choix du pilote) : le contrôle « `GET /api/taches` → 500
  générique » devient « la santé répond 503 (`indisponible`) et une route protégée répond une erreur
  générique, sans détail ». Le cookie envoyé à la route protégée doit avoir **la forme** d'un secret
  (64 caractères hexadécimaux) : un secret mal formé est refusé en 401 sans lire la base, ce qui ne
  prouverait rien. Base arrêtée (test de `sante.rs`, connexion refusée) : 503 `indisponible`. Login
  interdit pendant la répétition du déploiement (`NOLOGIN`) : la répétition accepte 500
  (`erreur_interne`) ou 503 (`indisponible`), corps exact de l'enveloppe, et affiche le code obtenu :
  **500** observé (un login refusé n'est pas classé « base injoignable » par `erreur_depot`).
- **S1V2-E6 — le smoke n'écrit plus rien** (choix du pilote) : santé, pages publiques
  (`/app/connexion/`, `/app/inscription/`), page du gabarit et page introuvable, fichiers non servis,
  renvoi de la racine, en-têtes (sur le renvoi, une page, un refus de l'API), refus d'une route
  protégée sans session (401, enveloppe unique). Aucun compte, aucune donnée, en profil public comme
  en complet.
- **S1V2-E7 — déploiement : la santé fait foi** : `deployer.sh` et `revenir.sh` attendent que
  `/api/v1/sante` réponde « ok » (programme **et** base), là où `/api/taches` ne prouvait que le
  programme et sa table. La répétition (`repeter-deploiement.sh`) fait de même ; sa **donnée
  témoin** est le compte en attente que laisse l'inscription qu'elle fait déjà (E69), relu en base,
  et non plus une tâche.
- **S1V2-E8 — tests du socle réécrits sur ce qui reste** : S0.3 (compression d'un script d'îlot des
  pages construites, le plus gros de `public/app/assets/` ; réponse très petite : le refus sans
  session ; journal : plus aucune route à paramètre de chemin, la preuve du motif passe par
  `POST|DELETE /api/v1/session`, avec adresse, mot de passe et jeton dans le corps, la chaîne de
  requête et les en-têtes) ; S0.6 et S0.7 (fixtures R1 et X1 posées dans `frontend/src`) ; S0.2
  (plus qu'un paquet npm) ; S0.18, `fis1.py`, `verify.sh` (R1), `plancher.sh` sans `frontend-taches`.
  Mentions « retiré par la story 1.1 » corrigées (`tables-globales.txt`, catalogue, `http/src/lib.rs`,
  contrat, `AGENTS.md`).

## E68 — durées et plafonds de l'identité en réglages (2026-11-19)

- **S1V2-E9 — huit variables `DF_`** (AGENTS.md, `.env.example`) : `DF_SESSION_DUREE_S`,
  `DF_LIEN_CONFIRMATION_DUREE_S`, `DF_LIEN_MOT_DE_PASSE_DUREE_S`, `DF_INSCRIPTION_ESPACEMENT_S`,
  `DF_INSCRIPTION_ENVOIS_PAR_JOUR`, `DF_VERROU_ECHECS`, `DF_VERROU_INITIAL_S`, `DF_VERROU_MAX_S`.
  Défauts : ceux de l'ADR-005 (amendement 2) et d'O9. Absente ou vide : le défaut. Pas un entier
  positif écrit en chiffres, plus de dix ans (durée) ou de 1 000 (nombre), ou premier verrou plus
  long que le dernier : refus de démarrer (78), la variable nommée, **jamais la valeur reçue**
  (prouvé sur le binaire par `e2e`). La fenêtre « par 24 heures » du garde-fou reste fixe : c'est
  la période du plafond, pas un réglage.
- **S1V2-E10 — installés une fois au démarrage, lus partout** (défaut réversible) : la structure pure
  `domaine::reglages::ReglagesIdentite` (valeurs, défauts, cohérence) ; la lecture de
  l'environnement est dans `df_http::reglages` ; `main` les installe (`OnceLock`) avant toute
  requête, et les règles les lisent par `domaine::reglages::identite()` (sans installation, en test :
  les défauts). Choisi plutôt qu'un passage par `AppState` jusqu'aux cas d'usage : le verrou et le
  garde-fou sont des règles du domaine (`Compte::echec`, `envoi_permis`), et les signatures des cas
  d'usage de l'identité ne changent pas (la voie 1 y travaille, 1.3). Les constantes
  (`SESSION_DUREE_S`, `NOUVEAU_MOT_DE_PASSE_DUREE_S`…) gardent leur nom, comme **défauts** seulement :
  un code qui les lit encore pour une durée en vigueur (1.3, à son rapprochement) doit passer par
  `reglages::identite()`.
- **S1V2-E11 — conséquences nommées** : la session glisse au plus une fois par pas, une heure, ou le
  720e de sa durée si elle est courte (une session d'une heure ne glisserait sinon jamais) ; le
  verrou doublé est calculé sans débordement ; le ménage des comptes en attente suit la validité du
  lien de confirmation ; le cookie de session prend la durée en vigueur. Les textes des écrans qui
  disent « 24 heures » restent écrits au catalogue : ils ne suivent pas un réglage changé (à
  reprendre si une instance s'écarte des défauts).

## Story 2.1 — décrire l'identité de son entreprise (2026-11-19)

- **S1V2-E12 — texte borné écrit dans le domaine, pas repris du cœur** : l'architecture (« Longueurs
  maximales des textes ») place le mécanisme dans `coeur::commun::TexteBorne` ; le domaine ne dépend
  pas du cœur (E17, et le test `@security` de S0.4 exige un domaine sans dépendance déclarée). La
  même règle (après retrait des espaces, en caractères ; une seule ligne ; jamais de troncature) est
  écrite dans `domaine/src/entreprise.rs`, comme l'identifiant de création l'a été (E40). La voie 1
  (3.1, fiche client) en aura besoin aussi : à mettre en commun au rapprochement, ou à trancher
  (`domaine → coeur`, avec le test de S0.4).
- **S1V2-E13 — refus de saisie dits en phrases** : code `corps_invalide` (400) et, dans `details`, une
  phrase par règle non tenue (« Le nom de l'entreprise est obligatoire. », « Le téléphone : 30
  caractères au plus. », « … tient sur une seule ligne. »), toutes listées. L'architecture nomme les
  codes `texte_obligatoire` et `texte_trop_long` : ils ne sont pas portés par l'enveloppe, qui n'a
  qu'un code par réponse. Les bornes du contrat (`maxLength`) sont celles du domaine (test).
  L'écran ne pose pas de `maxlength` : il n'est jamais juge, le refus vient du service.
- **S1V2-E14 — « Mon entreprise » s'ouvre depuis « Mon compte »**, pas depuis la barre basse (défaut
  réversible) : la convention du socle (« un lien par écran livré ») aurait réécrit quatre goldens
  (`gabarit-360`, `parcours-accueil`, `parcours-compte`, `parcours-introuvable`) et croisé la voie 1,
  qui ajoute ses écrans ; le lien dans « Mon compte » n'en réécrit qu'un. À revoir avec la barre
  basse complète (7.1).
- **S1V2-E15 — lecture d'un compte neuf : 404 `introuvable`** ; l'écran le lit comme « rien encore »
  (formulaire vide, sans version). **Enregistrer sans version** quand une identité existe déjà (saisie
  sur un autre appareil entre-temps) : conflit 409 avec la version en ligne, rien n'est écrasé ; la
  même première saisie rejouée rend la même réponse. **Enregistrer sans changement**, depuis la
  version en ligne : rien n'est écrit, la version ne monte pas (un autre appareil ouvert sur elle
  n'est pas mis en conflit pour rien).
- **S1V2-E16 — conflit à l'écran, sans S1** : l'écran dit que l'entreprise a changé ailleurs, garde
  la saisie, et prend la version en ligne pour départ : enregistrer de nouveau garde sa saisie,
  recharger montre la version en ligne. La vue des deux versions côte à côte est la story S1. La
  réponse (enregistré, refus, conflit) est amenée à l'écran, au-dessus de la barre basse.
- **S1V2-E17 — contrat : le contrôle « champ inconnu » des routes de compte est joué sur la base**
  (session ouverte, double soumission posée), dans la partie vivante : sans session, une route de
  compte répond 401 avant de lire le corps, ce qui ne prouverait rien. Scénarios vivants de
  `entreprise_lire` (200, 404) et `entreprise_enregistrer` (200, 400, 403, 404 et le premier 409
  vivant du dépôt).
- **S1V2-E18 — goldens** : **neufs**, pris par le gate en mode `compare` (golden absent), à relire :
  `parcours-entreprise-vide`, `parcours-entreprise-erreur`, `parcours-entreprise-remplie`.
  **Réécrit**, à relire : `parcours-compte` (le lien « Mon entreprise » ; supprimé puis repris par le
  gate, jamais par `DF_VISUAL_MODE=capture`). Aucun autre golden ne change. Le film de FC-1
  (`premier-compte`) gagne l'étape « décrire son entreprise ».
- **S1V2-E19 — parcours** : l'étape entre après la première arrivée sur l'accueil (depuis « Mon
  compte ») ; `e2e` joue en plus : enregistrer sans changement, relecture sur un autre appareil après
  déconnexion et reconnexion, refus à deux onglets (saisie gardée, rien d'écrasé), texte piégé sans
  effet, et B qui n'a pas d'entreprise (404). Premier passage `e2e` vert.
- **S1V2-E20 — rouge d'abord** : non observé ; domaine, cas d'usage, adaptateur, contrat et écran
  ont été écrits avec leurs tests, puis joués (premier passage de chaque gate vert, hors fautes de
  compilation des tests).
- **S1V2-E21 — dû par la Definition of Done, non fait ici** : « Données et flux » de l'architecture
  gagne la table `entreprise` (clé `compte_id` seul, E46 ; textes `TEXT`, champs facultatifs en
  chaîne vide ; version) ; document de conception, à reporter par le pilote.
