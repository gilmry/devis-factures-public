# Écarts de fabrication — Sprint 5, voie 2 (stories S6 et 2.3)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/s5-voie2`, partie de `foyer/fabrication` à `db2eef3`). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception ne sont pas
modifiés. Numérotation propre à la voie (`S5V2-E…`), à reprendre à la suite au rapprochement.
`PROJET.md` n'est pas touché (consigne du pilote) : position, gates, mesures et avis de la tête sont
à y reporter par lui.*

## S6 — Ouvrir le service sans réseau (2026-11-19)

- **S5V2-E1 — la coquille est gardée en entier à la première visite, pas page par page.** Le service
  worker (`public/app/sw.js`) garde, à son installation, **toutes** les pages statiques et leurs
  fichiers, listés par la construction ; une page jamais ouverte s'ouvre donc sans réseau dès la
  première visite, comme le demande FC-3 (préparer un devis sur le terrain sans l'avoir ouvert avant).
  Le cas `@negative` « page jamais visitée : message clair » se lit « adresse que la coquille ne
  garde pas » : une page « non gardée sur ce téléphone » (`/app/hors-reseau/`) est servie à la place,
  avec le bandeau. Réversible : une mise en cache à la visite seule se ferait dans le même fichier.
  Poids : une cinquantaine de fichiers, environ 500 Kio, une fois par version.
- **S5V2-E2 — le service worker n'est pas un écran : il vit hors de `frontend/src`.** Son modèle est
  `frontend/coquille/travailleur.js` ; la construction (intégration `coquille()` de
  `frontend/astro.config.mjs`) y pose la liste des fichiers et une **version tirée de leur contenu**
  (et du modèle) : une page qui change change la version, l'appareil remplace ses pages gardées à
  la prochaine ouverture avec du réseau. Même entrée, même sortie (construction rejouée : `sw.js`
  identique). Le contrôle R1 de `verify` (un seul accès réseau **des écrans**) ne le lit pas : le
  service worker appelle `fetch` pour les pages de la coquille et **n'appelle jamais l'API** (toute
  requête hors de `/app/` passe sans lui) ; le parcours le prouve en lisant la réserve de l'appareil
  (`@security`). Un contrôle lexical propre au service worker (« aucune adresse `/api` ») reste à
  écrire si le pilote le veut. `AGENTS.md` (front statique) est à compléter d'une ligne par le
  pilote : `public/app/sw.js` est une sortie de la construction, jamais éditée à la main.
- **S5V2-E3 — une page s'ouvre d'abord par le réseau.** Avec du réseau, la page vient du service
  (version du jour) ; sans réseau, de l'appareil. Les scripts et styles, nommés par leur empreinte,
  viennent de l'appareil d'abord. Coût : sur un réseau très lent, l'ouverture attend le réseau ; un
  délai de bascule vers l'appareil est réversible et n'est pas posé (aucun seuil dans la conception).
- **S5V2-E4 — « après déconnexion, la page de connexion et rien d'autre » : signal lu du cookie
  anti-falsification.** Ce cookie (`df_csrf`, lisible par la page, S0.8) est posé avec la session et
  effacé à la déconnexion : sans réseau, une page protégée ouverte sans lui renvoie à la page de
  connexion (gardée sur l'appareil). Rien de plus n'est stocké sur l'appareil. Limite : une session
  close **ailleurs** (mot de passe changé sur un autre appareil) laisse le cookie ; la page ouverte
  sans réseau ne montre alors que « il faut du réseau », sans aucune donnée.
- **S5V2-E5 — « il faut du réseau » : décidé à l'ouverture, par la garde, pour toute page
  protégée.** Toutes les pages protégées montrent des données en ligne (accueil, clients, devis,
  « Mon entreprise », « Mon compte »). Ouverte sans réseau, une page protégée ne montre que le
  message (son contenu est retiré, rien d'ancien) et se relit d'elle-même au retour du réseau. Une
  page **déjà affichée** quand le réseau tombe reste à l'écran (une saisie n'est jamais retirée) ;
  seul le bandeau paraît. La story 4.3 ouvrira le brouillon sans réseau : le gabarit aura alors une
  page protégée qui sert sans réseau (prop à ajouter). Le bandeau suit `navigator.onLine` (événements
  du navigateur) ; un réseau présent mais un service injoignable n'allume pas le bandeau (la page dit
  « il faut du réseau » si c'est à l'ouverture). La page ne se relit d'elle-même qu'à l'événement
  `online` du navigateur : un réseau présent mais mort la laisse sur « il faut du réseau » (le
  professionnel la rouvre).
- **S5V2-E6 — mémoire pleine : prouvée par un quota forcé du navigateur** (`Storage.overrideQuotaForOrigin`,
  Chromium). L'installation de la coquille échoue, rien n'est gardé ; en ligne, rien ne change ;
  sans réseau, comme sur un appareil neuf. **Aucun message** ne prévient que la coquille n'a pas pu
  être gardée : à proposer au PM si le cas se voit sur le terrain.
- **S5V2-E7 — « une nouvelle version du service » éprouvée par un relais** : le relais local du
  parcours (S5V2-E8) sert, sur demande, un `sw.js` dont seule la version change ; le parcours demande
  la mise à jour et constate que la réserve est remplacée (une seule, la nouvelle) et que la saisie
  en cours reste à l'écran (la page n'est jamais rechargée par la mise à jour). Le fichier suivi
  `public/app/` n'est jamais modifié par un gate.
- **S5V2-E8 — rouge d'abord, et un levier de test corrigé.** Le parcours `hors-reseau.mjs` a été
  joué d'abord contre les pages de la tête de départ (sans coquille) : rouge sur toutes les étapes
  sans réseau. Premier passage contre la coquille : la coupure du harnais (`setOffline`) ne coupe
  **pas** les requêtes du service worker (une page « non gardée » arrivait du service) ; le parcours
  passe depuis par un **relais local** vers le service (autre port, même machine) qu'il coupe en
  même temps que l'état du réseau de la page. La mise à jour ne se voyait pas non plus tant que le
  relais laissait passer la requête conditionnelle du service worker (304). Vert ensuite (e2e et
  visuel). Le parcours d'origine du banc (S0.13, « réseau coupé ») ne lit que l'API : il reste juste.
  Goldens **neufs**, pris par le parcours en mode `visuel` (golden absent, jamais
  `DF_VISUAL_MODE=capture`) : `parcours-il-faut-du-reseau`, `parcours-hors-reseau-connexion`,
  `parcours-page-non-gardee`. Aucun golden existant réécrit (le bandeau ne prend aucune place avec du
  réseau). **Film de FC-3 non tourné** dans cette voie (gate `doc-vivante`, non bloquant) : le
  parcours a un angle `film`, **jamais joué** (comme celui de 2.3) ; il est à éprouver au prochain
  passage de la vitrine.

## 2.3 — Voir, et régler si le profil le permet, la forme de ses numéros (2026-11-19)

- **S5V2-E9 — ce que « le profil permet » : la seule mention P8 qui existe.** Aucun profil ne dit de
  masque ni de préfixe autorisé ; la fixture dit `series_distinctes_permises = true`, le profil
  livré ne dit rien. Règle du cœur (`coeur::emission::numerotation`) : un profil permet le réglage
  **s'il le dit expressément** (cette mention) ; sinon rien ne se règle et la forme du socle
  s'applique (« une suite par type de document, sans remise à zéro », R5). Aucun profil n'est
  révisé (PRF1, HOM1).
- **S5V2-E10 — le réglage est un préfixe par type, qui nomme la série.** Série d'un type réglé :
  « type:préfixe » (compteur à part, table `compteur_numero` de 0300, sans retouche). Changer de
  préfixe **ouvre une nouvelle suite à 1** et clôt l'autre sans trou : c'est « casser la suite »,
  admis seulement parce que le profil permet expressément des séries distinctes ; sous un profil
  qui ne le dit pas, tout réglage est refusé (« ne permet aucun réglage »). Revenir à un préfixe
  déjà employé reprend sa suite (A-1, B-1, A-2). Le cas `@edge` « réglage changé entre deux
  émissions (suite continue) » se lit : chaque série reste continue, les documents émis gardent
  leur numéro. Réversible tant qu'aucun document réel n'est émis.
- **S5V2-E11 — bornes du préfixe, choix du socle** (aucun profil ne les dit) : 1 à 8 caractères,
  lettres capitales sans accent, chiffres, tiret, barre oblique, point ; commence par une lettre ou
  un chiffre, **ne finit pas par un chiffre** (sinon « 900 » + 12 et « 9001 » + 2 donneraient la même
  référence) ; deux types sous un même préfixe : refusé. Le contrôle ne regarde que le réglage
  demandé : un préfixe qu'un **autre** type a porté avant (série close) peut être repris par un
  nouveau type ; leurs références se confondraient (A-1 d'un devis d'hier, A-1 d'une facture
  d'aujourd'hui), distinguées seulement par le type. À trancher avec la question ci-dessous. Le **masque** n'est pas offert (aucun
  profil n'en permet) : un champ inconnu de la demande est refusé par le contrat.
- **S5V2-E12 — instantané inchangé sans réglage.** Sans préfixe, l'instantané reste celui de S0.19
  octet pour octet (valeurs attendues des deux profils non retouchées) ; avec un préfixe, l'objet
  `numero` porte en plus `prefixe` et `reference`. Le cœur change (fonctions ajoutées, champ
  `prefixe` du `Scellement`) : son empreinte change une fois, journal complété (version 0.1.0 non
  livrée). Les tests du cœur sont dans `coeur/src/emission/tests/` (hors de l'empreinte).
- **S5V2-E13 — réglage lu sous le verrou.** L'émission calcule sa série avec le réglage du jour,
  puis le dépôt, **après avoir verrouillé le compteur**, relit le réglage sous un verrou partagé de
  sa ligne (`FOR SHARE`) : si le préfixe n'est plus celui de la série demandée, refus nommé, rien
  n'est consommé (pas de nouvelle tentative automatique). Le port `DepotDocumentsEmis` ne change pas.
  Limite : tant que le compte n'a aucune ligne de réglage, `FOR SHARE` ne verrouille rien ; un
  **premier** réglage peut s'enregistrer pendant qu'un document se scelle (le document porte alors
  la forme du socle, sans trou ni doublon : seule la frontière « avant / après le réglage » est
  floue d'une émission).
- **S5V2-E14 — écart E85 branché : l'émission lit le pays et le régime de l'entreprise.** Nouveau
  cas d'usage `EmettrePourLEntreprise` : profil du pays (0201), régime et déclarations de
  l'entreprise (l'appelant ne les choisit pas), préfixe du réglage ; sans pays ni régime, refus
  nommé, aucune référence consommée. `EmettreDocument::executer(ctx, profil, …)` reste (tests de
  S0.19 et S4 inchangés) ; 4.7 appellera le nouveau cas d'usage. **Borne `VARCHAR(8)`** de
  `document_emis.profil_code` face à `entreprise.pays TEXT` : vérifiée, aucune migration ; le pays
  ne s'écrit que par `ReglageFiscal`, qui n'admet que deux lettres capitales et un code du
  catalogue ; un test (gate `unit`) lit la borne dans 0300 et la confronte aux codes du catalogue
  d'essai et au refus de la saisie (`adaptateurs/tests/numerotation.rs`).
- **S5V2-E15 — migration 0500 (`numerotation`)** : une ligne par compte, créée au premier réglage
  (sans ligne : réglage vide sous la version 1 ; la première écriture part de 1 et pose 2), deux
  tableaux par paires, politique du propriétaire (PRO1), effaçable (**à reporter à 1.6** avec
  `entreprise` et `logo_entreprise`). Le test croisé par dépôt de 1.4 l'a prise de lui-même.
- **S5V2-E16 — deux routes sans identifiant** (`GET` et `PUT /api/v1/entreprise/numerotation`) :
  le générateur de scénarios croisés n'a pas de `{id}` à nourrir ; la lecture rend un tableau
  d'objets (`series`) et entre donc dans ses listes (A ne voit rien de B). Sans pays choisi, la
  lecture répond 200 avec `pays_choisi` faux et aucune série (et non 404 : la liste d'un compte neuf
  doit se lire) ; l'écriture répond 404.
- **S5V2-E17 — la zone réglable ne s'atteint pas contre le service livré** : le catalogue livré n'a
  qu'un profil sans réglage, la fixture n'y entre jamais. La zone « numérotation » est éprouvée en
  lecture contre le vrai service ; sa forme réglable, sur une **réponse simulée** de lecture
  (`page.route`), l'enregistrement partant vers le vrai service, qui refuse. Le réglage permis est
  prouvé par le cœur, l'application et l'intégration, sur la fixture.
- **S5V2-E18 bis — un préfixe réglé sous un profil qui ne le permet plus** (pays changé avant le
  premier document, ou profil révisé) : l'émission le refuse, nommé, sans rien consommer ; mais la
  zone en lecture seule n'offre aucun moyen de l'effacer (seule la route, avec une demande vide).
  Injoignable aujourd'hui (un seul profil livré, sans réglage) ; **à reprendre par 4.7** (changer de
  pays efface le réglage, ou la zone propose de revenir à la forme du socle).
- **S5V2-E18 — rouge d'abord : non observé pour 2.3.** Cœur, cas d'usage, adaptateur, contrat et
  parcours ont été écrits avec leurs tests et sont passés verts au premier passage (gates `unit`,
  `contrat`, `integration`, parcours e2e), comme 4.1 à 3.6 au Sprint 3 (S3V1-E36). Les quatre
  classes sont présentes à chaque couche (cœur, application, intégration dans les deux modes,
  parcours). Goldens **neufs** pris par le parcours en mode `visuel` (golden absent) :
  `parcours-numerotation-lecture`, `parcours-numerotation-reglable` ; trois goldens existants de
  « Mon entreprise » réécrits (S5V2-E21).

## Fin de la voie (2026-11-19)

- **S5V2-E19 — durées** (horloge du poste) : S6 de 13:46 à 15:00, dont environ 45 minutes d'attente
  du verrou commun (CI de la voie 1) ; 2.3 écrite pendant ces attentes, de 14:10 à 15:05 ; puis la
  barrière `ci.sh` : premier passage rouge au `visuel` (goldens existants décalés, S5V2-E21), repris.
- **S5V2-E21 — trois goldens existants réécrits, à relire** : `parcours-entreprise-logo` (18 % de
  pixels changés), `parcours-pays-et-regime-vide` (24 %) et `parcours-pays-et-regime-rempli` (9 %) ;
  la page « Mon entreprise » s'allonge de la zone « numérotation », et le défilement du parcours vers
  le bloc visé s'arrête plus bas (la zone paraît en bas de l'écran). Retirés (`git rm`), repris par le
  gate `visuel` en mode `compare` (golden absent, jamais `DF_VISUAL_MODE=capture`), second passage à
  0 %. Tous les autres goldens existants : 0 %. Les deux nouveaux de S6 et les deux de 2.3 : 0 % à leur
  passage de comparaison.
- **S5V2-E22 — à reporter par le pilote** : « Données et flux » de l'architecture (table
  `numerotation`, 0500 ; service worker et réserve de la coquille sur l'appareil) ; dans `AGENTS.md`,
  `--test numerotation` sur la ligne du gate `integration`, et la ligne du front statique
  (`public/app/sw.js`, sortie de la construction).
- **S5V2-E20 — fichiers communs touchés, à risque de conflit avec la voie 1** : lignes `mod` de
  `domaine`, `application`, `adaptateurs`, `http` ; `http/src/catalogue.rs`, `http/src/openapi.rs`,
  `http/tests/contrat.rs` (scénarios de 2.3 à la suite de ceux de 2.2) ; `application/src/emission.rs`
  et `application/tests/emission.rs` (lisent `Parties`, que le calcul de la voie 1 peut toucher) ;
  `adaptateurs/src/emission.rs` ; `coeur/src/emission/mod.rs`, `coeur/src/emission/tests.rs`,
  `coeur/JOURNAL.md` (et l'empreinte du cœur, que la voie 1 change aussi) ;
  `coeur-adaptateurs/tests/emission.rs` (champ `prefixe` du `Scellement`) ;
  `harness/run-integration.sh`, `harness/parcours-suite.sh` ; `frontend/src/layouts/Gabarit.astro`,
  `frontend/src/composants/Garde.svelte`, `frontend/src/styles/socle.css`,
  `frontend/src/textes/socle.ts`, `frontend/src/pages/entreprise.astro`, `frontend/astro.config.mjs` ;
  `openapi/api.json` et `frontend/src/genere/api.ts` (à régénérer, jamais fusionner) ;
  `public/app/` (à reconstruire en entier : `sw.js` en sort avec sa version).
