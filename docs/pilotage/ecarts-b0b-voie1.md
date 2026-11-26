# Écarts de fabrication — vague B0b, voie 1 (S0.5 à S0.10, S0.13)

*Tenu par le rôle `extracteur-couche` de la voie 1, à part de `ecarts-fabrication.md` pour que la
fusion avec la voie 2 reste simple. Même règle : un écart entre la conception, le plan et ce qui
est fabriqué, daté, avec ce qu'il coûte et qui peut le renverser. Numérotation à la suite de B0a,
préfixée `V1-`.*

## Vague B0b, voie 1 (2026-11-19)

### S0.5

- **V1-E1 — fichier d'avis : `AVIS-TIERS.md`** (le nom que propose l'ADR-015), une table entre deux
  marques, contrôlée par **AV1** dans `verify` (liste vide, fichier d'arrivée absent, origine
  inconnue, commit mal écrit : rouge). Le kit de S0.1 y a sa ligne. La règle « un commit par pièce,
  qui cite fichier et commit d'origine, ligne d'avis dans le même commit » est jouée sur
  l'historique par `harness/tests/s0-5.sh` (gate `socle`).
- **V1-E2 — « repris tels quels » n'est pas tenable pour `erreurs.rs` et `sante.rs`** : la pièce
  de Carnet porte des cas de son modèle (droits, second facteur, délégations, offres, 410, 422), le
  405 tiré de son catalogue et l'annotation `utoipa` (S0.6) ; sa santé rend la **version**, que le
  `@security` de la story interdit. Les deux pièces sont donc **réduites** (ADR-015 : une pièce
  réduite reste une pièce reprise, elle garde sa ligne). Leur dépendance `etat_plateforme.rs` est
  reprise comme troisième pièce ; la sonde `SondeSqlx` (dix lignes) est écrite à neuf sur son
  modèle.
- **V1-E3 — codes stables de Carnet gardés** (`corps_invalide`, `validation_champ_inconnu`,
  `non_authentifie`, `introuvable`, `conflit`, `erreur_interne`) ; ajoutés : `trop_de_requetes`
  (429), `indisponible` (503), `corps_trop_gros` (413), `type_non_pris_en_charge` (415). La story
  dit « corps trop gros ou type annoncé inattendu : refus avant tout travail » sans code : 413 et
  415 sont les codes du protocole.
- **V1-E4 — corps JSON borné à 64 Kio** (défaut annoncé, réversible ; Carnet : 1 Mio, le kit :
  32 Kio par défaut d'Actix). Aucune saisie du produit n'en approche ; un fichier (logo) passera
  par une route à part.
- **V1-E5 — base injoignable = 503 partout**, pas seulement sur la santé : `RepoError::indisponible`
  (domaine) et `adaptateurs::sonde::erreur_depot` classent connexion refusée, délai dépassé, pool
  fermé et liaison rompue. L'attente d'une connexion est bornée à **10 s** (sqlx : 30 s par
  défaut). Le `@negative` « base arrêtée » est joué contre un port où rien n'écoute (tests de
  `http`), jamais en arrêtant le PostgreSQL du harnais, partagé avec l'autre voie.
- **V1-E6 — journal d'une erreur interne : la catégorie seule** (« panne de la persistance »).
  Carnet y recopie le message de la base, qui peut citer une valeur saisie (une adresse dans une
  violation d'unicité) : contraire au journal sans donnée personnelle de S0.3.
- **V1-E7 — route de santé sous `/api/v1`** (préfixe de l'architecture, « Contrat API ») ; le
  domaine d'exemple garde `/api/taches` jusqu'à son retrait (E2 de B0a). Le domaine d'exemple passe
  par l'enveloppe ; l'îlot lit `message` et `details`, il est reconstruit dans le conteneur (rendu
  inchangé, goldens non touchés).
- **V1-E8 — poste partagé : un script de travail du dossier temporaire de session a été écrasé par
  l'autre voie** (même nom, même dossier) : deux passes de tests lancées par la voie 1 ont compilé
  et joué **l'arbre de la voie 2** (son dossier, son volume de compilation), sans rien y écrire.
  Rien n'a été committé sur cette foi ; les scripts de la voie 1 vivent désormais sous un nom à elle. Les volumes de compilation par arbre (E25) ne
  protègent pas d'un script qui vise le mauvais arbre.

### S0.6

- **V1-E9 — six pièces de Carnet, six commits** : catalogue, document, programme d'export, fin des
  tests de contrat, client unique, gate. La suppression du générateur maison du kit est entrée par
  erreur dans le commit du catalogue (`acf8283`) au lieu de celui du client ; le message du commit
  du client le dit. La règle de provenance de `s0-5.sh` suit désormais **le commit qui fait entrer
  la ligne d'avis** (il doit toucher le fichier d'arrivée et citer fichier et commit d'origine) :
  `run-contract.sh` existait déjà dans le kit, son premier commit n'est pas celui de la pièce.
- **V1-E10 — chemins absolus au catalogue**, portée `Public` ou `Compte` au lieu du droit nommé de
  Carnet (pas de rôles, ADR-015 point 3). Le domaine d'exemple reste sous `/api/taches` et entre au
  contrat (il porte encore les parcours `e2e`, `visuel`, `doc-vivante`, `deploiement`) ; le module
  de mesure du chiffrement (foyer#28) **reste hors du contrat**, comme il l'était dans le kit.
- **V1-E11 — les scénarios vivants sont joués par le gate `contrat`**, sur la vraie base remise à
  neuf (Carnet les joue dans son gate d'intégration) : le gate devient **lourd** (cargo), ligne du
  tableau d'AGENTS.md mise à jour. Une route sans annotation est prouvée non compilable par un
  doctest `compile_fail` du catalogue, doublé de la même route annotée qui compile.
- **V1-E12 — paquet `frontend/` posé dès S0.6** (nom de Carnet, ADR-015 point 6) pour le client
  unique (`frontend/src/client.ts`) et le client généré (`frontend/src/genere/api.ts`) ; l'îlot
  d'exemple `frontend-taches/` l'importe. Contrôle **R1** de `verify` (le F1 de Carnet, renommé :
  F1 est une couche du backlog) : `fetch(`, `XMLHttpRequest`, `EventSource`, `WebSocket` ou une
  adresse `http(s)://` dans un écran, hors du client unique : rouge.
- **V1-E13 — inventaire npm du plancher encore limité à `frontend-taches/`** (E14 de B0a) :
  `openapi-fetch` entre dans l'îlot livré par `frontend/`, que l'inventaire ne lit pas encore. Le
  plancher sera étendu à `frontend/` avec S0.7, quand ce paquet porte les pages livrées.
- **V1-E14 — la passe complète de fin de S0.5 a été faussée par des modifications faites pendant
  qu'elle tournait** (gate `deploiement`, dernier de la suite, compilé sur un arbre en cours
  d'écriture). Tous les autres gates y étaient verts. Règle tenue ensuite : aucune écriture dans
  l'arbre pendant une passe de `ci.sh`.

### S0.7

- **V1-E15 — pages construites dans `public/app/` et suivies**, servies sous `/app` (base d'Astro) :
  la page de l'îlot d'exemple reste `public/index.html` (goldens du kit inchangés) ; le déploiement
  copie `public/` entier, sans étape Node chez l'hébergeur. Construction : `npm run build` dans
  `frontend/`, en conteneur ; comme l'îlot, la sortie est un fichier suivi, reconstruit à la main
  quand une page change (aucun gate ne la reconstruit encore).
- **V1-E16 — CSP d'Astro complétée** : `default-src 'self'`, `base-uri`, `form-action`,
  `object-src 'none'` (ADR-008), en plus des empreintes de scripts et de styles ; la balise ne
  peut pas porter l'interdiction d'affichage dans un cadre, posée par le serveur (`X-Frame-Options`).
- **V1-E17 — la barre basse n'a qu'un lien (« Accueil »)** : ce qui attend n'apparaît pas (PRD,
  H5) ; chaque story d'écran ajoute le sien au catalogue. Styles du socle écrits à neuf, sobres :
  la reprise à la main des écrans du prototype viendra avec les écrans eux-mêmes.
- **V1-E18 — nouveau golden `gabarit-360.png`, pris par le gate lui-même** (aucun golden existant
  n'a été réécrit) : **à relire par un humain** avant d'en faire une référence. Le banc des
  parcours (S0.13) reprendra cette page.
- **V1-E19 — contrôles du front dans `verify`** : **X1** (aucune insertion de HTML brut : `{@html`,
  `set:html`, `innerHTML`…) et **T1** (aucun texte entre deux balises d'une page ou d'un gabarit de
  `frontend/src` : il vient du catalogue `frontend/src/textes/`). T1 ne lit pas les attributs
  (`aria-label`, `title`) : ils passent eux aussi par le catalogue dans ce qui est écrit, sans contrôle.
- **V1-E20 — inventaire npm du plancher étendu à `frontend/`** (ferme V1-E13) : un inventaire et
  une analyse par paquet livré, fusionnés (`harness/plancher/fusion-npm.mjs`). Les dépendances
  d'Astro entrent au plan de gestion des vulnérabilités (revue de jalon).

### S0.8

- **V1-E21 — aucun compte ne se crée encore par une route** : l'inscription libre est la story
  1.1. Les tests posent un compte actif par `DepotComptesSqlx::creer_actif_pour_essai`, qu'aucune
  route n'appelle ; aucune migration ne pose de compte.
- **V1-E22 — refus de la double soumission : 403 `anti_falsification`** (Carnet : 403 `csrf`). Le
  code 403 n'est pas dans la liste des erreurs d'application de l'architecture : ce n'est pas une
  erreur de cas d'usage, il est rendu par l'extracteur, avant le cas d'usage.
- **V1-E23 — limite par adresse réseau des routes ouvertes, non construite** : l'ADR-005 la
  laisse à S0.8 « en second rideau » ; elle dépend du frontal de la cible (T4) et vit en mémoire
  chez Carnet. Le premier rideau, en base, est là (verrou par compte). À reprendre avec 1.1, qui
  ouvre l'inscription (garde-fous d'envoi comptés en base).
- **V1-E24 — session glissante : l'échéance est repoussée à l'usage, y compris par une lecture**,
  au plus une fois par heure. C'est une écriture de la ligne de session, pas d'une donnée ; aucune
  route GET n'écrit de donnée (contrôle de `s0-8.sh` sur le catalogue).
- **V1-E25 — identifiants liés en texte et convertis par la base (`$1::uuid`)** : sqlx est compilé
  sans le type UUID, et ajouter la fonctionnalité changerait la ligne `sqlx` partagée de
  `Cargo.toml` (coexistence avec la voie 2). À regrouper plus tard.
- **V1-E26 — attribut `Secure` réglable (`DF_COOKIE_SECURE=0`)** pour un harnais en clair sur
  127.0.0.1 ; posé par défaut. Bornes du verrou de Carnet gardées : une minute au 5e échec, doublée
  à chaque échec, plafonnée à une heure.
- **V1-E27 — quatre commits de pièces réécrits avant toute poussée** : leurs lignes d'avis
  manquaient (erreur de script) ; ils ont été refaits à l'identique, la ligne en plus, sur la
  branche locale non poussée. La règle de provenance de `s0-5.sh` passe sur l'historique refait.

### S0.9

- **V1-E28 — fermé par défaut, dans les deux modes** : Carnet pose l'accès de plateforme à
  l'ouverture de chaque connexion (mode sans rôle) ; ici, il n'existe que dans une
  `transaction_plateforme`, ouverte pour un motif énuméré (`AccesPlateforme` : identité,
  inscription, envoi des courriels), et une politique ne le laisse passer que si elle le nomme. Une
  requête qui oublie la transaction du propriétaire ne voit rien. C'est plus strict que l'ADR-015
  (point 5) et que le critère « limite connue » de la story : la question T12 n'est pas fermée pour
  autant (une injection SQL dans une transaction pourrait reposer le réglage ; à soumettre à T11).
- **V1-E29 — mode par défaut : `sans_role`** (défaut annoncé, réversible) : la cible n'est pas
  décidée, et ce mode marche partout, rôle ou non. En mode `sans_role`, le login est propriétaire
  des tables : une injection pourrait aussi retirer la politique ; le mode `role` le lui interdit.
  À trancher avec la cible (T4).
- **V1-E30 — le rôle `devis_factures_proprietaire` n'est pas créé par une migration** : le login de
  l'application n'a pas le droit de créer un rôle. La migration 0003 n'ouvre les tables au rôle
  (droits par défaut) **que s'il existe au moment où elle passe** : créé après, il faudrait rejouer
  les droits. Le harnais le pose avant les migrations (`ensure_role_proprietaire`).
- **V1-E31 — aucune table métier encore** : PRO1 et l'isolation sont prouvés sur des tables d'essai
  créées et retirées par les tests eux-mêmes, et sur le schéma réel (vert). La table du domaine
  d'exemple `taches` et celle du module de mesure `personnes` sont déclarées globales, avec leur
  raison. La première table du propriétaire est `courriel_sortant` (S0.10). Le test croisé **généré
  par route** de l'architecture (ADR-015, point 4) attend la première route à identifiant d'une
  donnée du propriétaire (2.1, 3.1).
- **V1-E32 — base partagée entre les deux voies** : le gate `integration` remet désormais la base à
  neuf avant et après lui. Les autres gates la remettent à neuf avant eux seulement ; une passe de
  la voie 1 peut laisser la base à un niveau de migration que l'arbre de la voie 2 ne connaît pas
  (ses migrations s'arrêtent à 0001) : chaque passe complète de la voie 1 est suivie d'une remise à
  neuf (`reset_schema`), sous le verrou.

### S0.10

- **V1-E33 — la liste blanche de Carnet n'est pas reprise** : elle suppose des adresses saisies par
  un compte habilité ; avec l'inscription ouverte, les garde-fous de l'ADR-005 (au plus un message
  par adresse toutes les 15 minutes, cinq par 24 heures, comptés en base) viennent avec la story
  1.1, qui ouvre l'inscription. Gardés : domaines fictifs jamais servis, catégorie d'erreur seule.
- **V1-E34 — liaison d'envoi chiffrée exigée** : `DF_SMTP_TLS` vaut `starttls` (défaut, port 587)
  ou `tls` (465) ; `aucun` n'est accepté que vers la machine même (serveur d'essai) ; sinon le
  serveur refuse de démarrer (78) et nomme la cause. Aucun prestataire n'existe (T3) : la poignée de
  main TLS avec un vrai serveur n'est jouée par aucun gate.
- **V1-E35 — « serveur d'essai »** : un serveur SMTP minimal, écrit dans les tests, sur 127.0.0.1
  (il reçoit, ou refuse en citant l'adresse) ; et un facteur d'essai pour la panne, la concurrence et
  le redémarrage. Aucun gate n'envoie de vrai courriel ; `DF_SMTP_HOTE` n'est posée par aucun
  script du harnais ni du déploiement.
- **V1-E36 — tentatives bornées à 5**, reprise différée de 30 s doublée à chaque échec, puis état
  `echoue` gardé avec sa catégorie ; seuls les messages de moins de 3 jours partent ; un message
  envoyé perd son corps (lien compris), il garde destinataire, moment et résultat.
- **V1-E37 — la tentative « aussitôt après le dépôt »** est un signal à la tâche du serveur
  (`Postier::signaler`) ; aucun cas d'usage ne dépose encore de message (1.1 et 1.3 le feront et
  signaleront). Prouvée par le gate `integration` : dépôt, signal, envoi en quelques secondes.
- **V1-E38 — lettre 0.11.23, version du verrou de Carnet**, avec rustls et ring (déjà tirés par
  sqlx) : aucune seconde bibliothèque de chiffrement n'entre.

### S0.13

- **V1-E39 — un seul parcours, trois angles** : `harness/parcours/parcours.mjs`, écrit en « Étant
  donné, Quand, Alors », joué par `harness/parcours.sh e2e|visuel|film` dans le conteneur du
  harnais visuel (Chromium de Playwright 1.49, celui du kit), à 360 px. Les fichiers de Carnet
  (`parcours.cjs`, `outils.cjs`, `visuel.cjs`, `accessibilite.cjs`, `doc-vivante.sh`, `demo/`) ont
  servi de **modèle** : le parcours de Carnet joue son métier et ses écrans, celui-ci le socle,
  autour des gates du kit, qui portaient déjà le visuel et la doc vivante ; le principe de la
  lecture du lien dans la base vient de `outils.cjs`. **Une pièce** : la fonction `accessibilite`
  de `parcours.mjs`, reprise et réduite de `accessibilite.cjs` (sa ligne au fichier d'avis, son
  commit ; la première version de S0.13 la disait à tort écrite à neuf).
- **V1-E40 — pas encore d'écran d'identité** (1.1, 1.2, 1.3) : le parcours ouvre la page du
  gabarit, et ouvre, lit et ferme les sessions par l'API depuis le navigateur (cookies du contexte,
  double soumission) ; deux contextes isolés, deux onglets d'un contexte, réseau coupé puis rétabli
  (`setOffline`), lien lu dans la file des courriels puis consommé.
- **V1-E41 — jeu d'essai du harnais** : un binaire `jeu-essai` (adaptateurs), que n'appelle aucune
  route et que le déploiement ne livre pas, pose deux comptes fictifs (`@parcours.invalid`) et
  dépose le message de A. Le harnais lit le lien **dans la base d'essai** par
  `docker exec … psql` (superutilisateur du harnais), jamais par une route du service.
- **V1-E42 — le parcours ne se joue pas contre une adresse en service** (`DF_E2E_BASE_URL`) : il a
  besoin du jeu d'essai et de la base ; le gate `deploiement` garde son parcours HTTP.
- **V1-E43 — nouveaux goldens `parcours-accueil.png` et `parcours-introuvable.png`**, pris par le gate
  lui-même : **à relire par un humain**. Le film `socle-parcours-du-banc.webm` et sa vitrine sont
  produits par `doc-vivante` (non bloquant, hors de `ci.sh`), joué une fois et commité.
- **V1-E44 — accessibilité automatique** (axe-core 4.10.3, version de Carnet, dans les modules du
  paquet `frontend/`) : rapport de jalon, non bloquant (`harness/parcours/sortie/accessibilite.json`,
  ignoré par git).
- **V1-E45 — serveurs du harnais avec `DF_COOKIE_SECURE=0`** (`serve.sh`, `e2e-smoke.sh`) : le
  parcours joue sur `http://127.0.0.1` ; le défaut du programme reste `Secure`.

### Fin de voie

- **V1-E46 — dû par la Definition of Done, non fait par consigne** : `PROJET.md` (gates, position,
  mesures de tours et de durée) est tenu par le pilote ; la section « Données et flux » de
  l'architecture (quatre tables : `compte`, `session`, `jeton_lien`, `courriel_sortant` ; flux SMTP
  vers un prestataire encore à choisir, T3) et le plan de gestion des vulnérabilités (argon2, sha2,
  rand, lettre, utoipa, jsonschema ; Astro et ses dépendances ; axe-core) ne se modifient pas en
  fabrication. À reporter par le pilote et à la revue de jalon.
- **V1-E47 — laissé sur le poste** : le rôle `devis_factures_proprietaire` dans le PostgreSQL du
  harnais (partagé par les arbres, sans privilège) ; le volume de compilation de cet arbre, à
  supprimer avec lui. Fusion : résoudre `Cargo.lock` par une résolution minimale (`cargo metadata`,
  puis `cargo update -p … --precise`), jamais par `generate-lockfile`, qui monte toutes les versions.
