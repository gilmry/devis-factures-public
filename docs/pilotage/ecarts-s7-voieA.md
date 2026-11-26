# Écarts de fabrication — Sprint 7, voie A (stories 3.7, 7.2, 7.4)

*Tenu par le rôle `extracteur-couche` de la voie A (arbre `devis-factures-w1`, branche
`foyer/s7-voieA`, partie de `foyer/fabrication` à `d28800a`, cœur 0.3.0). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie (`S7VA-E…`), à reprendre à la suite au rapprochement avec
la voie B (hors réseau, 4.13).*

## Pilotage

- **S7VA-E0 — `PROJET.md` n'est pas touché.** Consigne du pilote pour cette voie : position, gates,
  mesures et durées sont dans le rapport de la voie, à reporter au registre au rapprochement.
- **S7VA-E1 — cœur inchangé (0.3.0).** Aucune des trois stories ne touche `coeur/` : ni version, ni
  empreinte HOM1, ni journal du cœur à reprendre.

## Story 3.7 — Retirer un client (2026-11-19)

- **S7VA-E2 — un refus métier nommé : 422, variante `Refusee` de l'erreur d'application.** « Client
  archivé » (`client_archive`) n'est ni une saisie invalide (400 : la saisie est juste), ni un conflit
  de version (409 : rien n'a changé entre-temps), ni une donnée absente (404 : la fiche se lit). Il
  prend le 422 déjà servi par l'envoi d'un devis incomplet, sous l'enveloppe unique `Erreur`, avec son
  code stable. La liste unique des erreurs d'application gagne une variante (`Refusee { code,
  message }`), traduite en un seul endroit (`http/src/erreurs.rs`). Il est déclaré et prouvé par un
  scénario de contrat sur `client_modifier`, `client_identifiants_declarer`, `devis_creer` et
  `devis_modifier`.
- **S7VA-E3 — la clé `devis → client` reste en NO ACTION (rappel de S3V1-E3).** L'architecture dit
  « une suppression d'un client cité est refusée par la base ». La clé composée de 0200 le fait déjà :
  NO ACTION se vérifie à la fin de l'instruction et refuse la suppression d'un client cité comme
  RESTRICT (test `cite_jamais_supprime`, suppression directe en base refusée). Elle n'est pas passée en
  RESTRICT, pour que l'effacement d'un compte en cascade passe toujours (S3V1-E3). `document_emis.client`
  n'a pas de clé (ADR-017 : une table en ajout seul ne cite pas une table effaçable) : le cas d'usage
  le lit dans la même transaction, la fiche verrouillée.
- **S7VA-E4 — « cité » = un devis, brouillon compris, ou un document émis.** Un brouillon qui cite le
  client suffit à l'archiver (la clé étrangère l'exige de toute façon). Retirer un client déjà archivé
  rend la même issue, sans rien écrire.
- **S7VA-E5 — le retrait ne dit pas d'avance son issue.** La confirmation explique les deux issues
  possibles (« s'il figure sur un document, il sera archivé… sinon supprimé ») ; c'est le service qui
  choisit, et l'écran dit ensuite ce qu'il a fait. Le dire avant demanderait une lecture de plus, que
  le service pourrait démentir au moment d'écrire.
- **S7VA-E6 — retrait et rattachement au même instant.** Le retrait verrouille la fiche (`FOR UPDATE`) ;
  l'écriture du brouillon prend un verrou partagé sur elle par la clé étrangère. L'un attend l'autre :
  rattaché d'abord, le client est archivé ; supprimé d'abord, l'écriture du brouillon est refusée par la
  base, le cas d'usage relit le client, le trouve absent et répond « introuvable » (404), le brouillon
  inchangé (test `retrait_et_rattachement_simultanes`, huit courses, deux modes d'isolation).
- **S7VA-E7 — la liste des archivés passe par la liste des clients (`?archives=true`).** Une route
  `/clients/archives` serait masquée par `/clients/{id}`. La liste courante ne montre le lien « Clients
  archivés » que s'il en existe (une lecture de plus, à l'ouverture) : les goldens des listes existantes
  ne changent pas.
- **S7VA-E8 — golden réécrit : `parcours-fiche-client.png`.** Le geste « Retirer ce client » prend place
  sous « Tous mes clients », dans la hauteur de l'écran : le golden de la fiche change (ajout du seul
  bouton). Réécrit ici, **à revoir par un humain**. Goldens neufs : `parcours-clients-archives.png` et
  `parcours-fiche-archivee.png`, la date d'archivage masquée (elle change chaque jour).
- **S7VA-E9 — durée de garde d'un archivé non tranchée (R22).** La fiche archivée reste tant que le
  compte vit et s'efface à sa fermeture (ADR-017, point 2), comme le dit l'architecture ; aucune purge.

## Story 7.2 — Suivre ses documents émis (2026-11-19)

- **S7VA-E10 — l'état du suivi est lu, jamais gardé.** Le suivi lit `document_emis` (ajout seul) et,
  pour un devis, son état courant (`devis.etat`, 4.8/4.9) ; « expiré » est déduit à la date du jour
  par la règle déjà posée en 4.8 (`est_expire` : le jour même de la validité, pas expiré). Aucune
  colonne, aucune migration. Un document sans devis (facture, avoir, à venir) est « émis ».
- **S7VA-E11 — un devis expiré n'est plus « envoyé ».** Les deux filtres sont exclusifs : « envoyé »
  veut dire « attend une réponse et peut encore la recevoir ». C'est la lecture qui sert l'accueil
  (7.4, « ce qui attend une action »). Le PO peut la renverser (montrer un expiré sous les deux).
- **S7VA-E12 — client tel que l'instantané le porte.** Le nom affiché est celui figé à l'émission (lu
  dans l'instantané scellé), jamais la fiche d'aujourd'hui : une fiche renommée ou archivée (3.7)
  depuis ne change pas le suivi.
- **S7VA-E13 — pas de pagination.** La liste rend tous les documents du compte, le plus récent
  d'abord (date d'émission, puis série et rang) ; prouvé à 500 (application) et 30 (base réelle). Une
  pagination viendra avec la facturation si le volume l'exige (à arbitrer, aucun seuil dans la
  conception).
- **S7VA-E14 — filtre par paramètres de requête, inconnus refusés.** `GET /api/v1/documents?type=…&etat=…` ;
  une valeur inconnue (ou `brouillon`, qui n'est jamais émis) est refusée en 400 nommé, un paramètre
  inconnu aussi ; un filtre vide est levé. L'écran garde le filtre dans l'adresse ; « Voir tous les
  documents » le lève en un geste. La liste des devis ne propose le lien vers le suivi que si un devis
  y a été émis : les goldens existants de la liste ne changent pas.
- **S7VA-E15 — golden neuf : `parcours-suivi.png`**, les dates masquées (elles changent chaque jour).

## Story 7.4 — Accueil : ce qui attend une action (2026-11-19)

- **S7VA-E16 — défaut de 7.1 corrigé : un devis envoyé n'est plus un brouillon de l'accueil.** La
  requête des brouillons récents (7.1) ne filtrait pas l'état : depuis l'envoi (4.7), un devis envoyé,
  accepté ou annulé y restait « brouillon ». Elle lit désormais `etat = 'brouillon'` (prouvé par
  `r74_accueil_attente_et_recents`, qui échoue sans ce filtre). Aucun golden existant ne change : les parcours qui
  capturent l'accueil n'ont pas de devis émis à ce moment-là.
  Reste du libellé de 7.1 : le bloc « Mes derniers devis » (des brouillons) dit « Aucun devis pour le
  moment » quand tout a été envoyé ; le texte n'est pas changé ici (golden `accueil` de 7.1), à
  reprendre par le PO s'il le juge trompeur.
- **S7VA-E17 — « ce qui attend une action » = les devis du suivi à l'état « envoyé ».** Même lecture
  que le suivi (7.2, S7VA-E11) : ni répondus, ni annulés, ni expirés (le jour même de la validité, il
  attend encore). Ordre : la validité la plus proche d'abord (sans validité : à la fin), cinq au plus ;
  le total est rendu (`en_attente_total`) et l'écran renvoie au suivi filtré (`?type=devis&etat=envoye`)
  quand il y en a d'autres. Les factures non payées n'y sont pas (6.7, hors de la story).
- **S7VA-E18 — l'accueil lit les documents par le cas d'usage du suivi.** `LireAccueil` reçoit la date
  du jour et compose la lecture de 7.1 avec `ListerDocuments` (7.2) : une seule règle d'état. Les
  documents récents sont les cinq derniers émis, quel que soit leur état. Un compte qui a émis n'est
  plus « neuf ».
- **S7VA-E19 — l'accueil de 7.1 inchangé sans document émis ; golden neuf `parcours-accueil-en-attente.png`.**
  Les deux blocs (« Devis qui attendent une réponse », « Mes derniers documents émis ») n'apparaissent
  que s'ils ont quelque chose à montrer, sous les deux gestes : « nouveau devis » reste le premier. Le
  golden `accueil-fourni` de 7.1 ne change pas ; l'accueil avec un devis en attente a son golden neuf,
  dates masquées. Le parcours de référence dit « golden de l'accueil fourni » : c'est ce golden neuf
  qui le porte, l'ancien gardant le cas sans document.

## Fichiers à risque de conflit avec la voie B

Ajouts localisés (fins de liste, fichiers neufs) ; à fusionner à la main s'ils bougent des deux côtés :

- **Générés** (à régénérer après fusion, jamais à fusionner ligne à ligne) : `openapi/api.json`,
  `frontend/src/genere/api.ts`, `public/app/**` (pages reconstruites, `sw.js` compris), `Cargo.lock`.
- **Déclarations en fin de liste** : `http/src/catalogue.rs`, `http/src/openapi.rs`,
  `harness/run-integration.sh` (`--test retrait`), `harness/parcours-suite.sh` (parcours `retirer`,
  comptes RA/RB ; `suivi`, comptes SA/SB), `http/tests/contrat.rs` (jeu et scénarios en fin).
- **Modifiés au milieu** : `domaine/src/clients.rs`, `application/src/clients.rs`,
  `application/src/devis.rs`, `application/src/erreurs.rs`, `http/src/erreurs.rs`,
  `http/src/clients.rs`, `http/src/devis.rs`, `http/src/identifiants.rs`, `adaptateurs/src/clients.rs`,
  `adaptateurs/src/suivi.rs`, `frontend/src/composants/{FicheClient,ListeClients,BrouillonDevis,FormulaireClient,IdentifiantsClient}.svelte`,
  `frontend/src/textes/clients.ts`, `frontend/src/pages/clients/fiche.astro`, tests d'application
  (`clients`, `devis`, `envoi`, `recherche`) et d'adaptateurs (`clients`, `cloisonnement`, `recherche`).
  7.2 et 7.4 : `domaine/src/suivi.rs`, `application/src/suivi.rs`, `adaptateurs/src/suivi.rs`
  (requête des brouillons de l'accueil), `http/src/suivi.rs`, `frontend/src/composants/{ListeDevis,Accueil}.svelte`,
  `frontend/src/textes/accueil.ts`, `application/tests/suivi.rs`, `adaptateurs/tests/suivi.rs`
  (appels de `LireAccueil`), fin de `adaptateurs/tests/envoi.rs`, `harness/visual/gabarit.mjs`
  (réponse simulée de l'accueil mise au contrat de 7.4, golden `gabarit-360` inchangé).
- **Migrations** : 0700 (plage 0700–0749 réservée à la voie A).
