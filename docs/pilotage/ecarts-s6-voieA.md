# Écarts de fabrication — Sprint 6, voie A (stories 4.7, 4.8, 4.9)

*Tenu par le rôle `extracteur-couche` de la voie A (arbre `devis-factures-w1`, branche
`foyer/s6-voieA`, partie de `foyer/fabrication` à `f81e527`, cœur 0.2.1, profil livré révision 4).
Même règle que `ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué
s'écrit ici, daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les
ADR ne sont pas modifiés. Numérotation propre à la voie (`S6VA-E…`), à reprendre à la suite au
rapprochement avec la voie B (hors réseau : 4.3, S2, 4.10, 4.13).*

## Pilotage

- **S6VA-E0 — `PROJET.md` n'est pas touché.** La consigne de `PROJET.md` (tenir le registre à jour à
  chaque story) est écartée par celle du pilote pour cette voie : position, gates, mesures et durées
  sont dans le rapport de la voie, à reporter au registre par le pilote au rapprochement.
- **S6VA-E0 bis — incident : quatre commandes cargo jouées sur l'arbre principal.** Au début de la
  voie, le lanceur cargo du bloc-notes partagé avec la voie B (`cargo.sh`) visait encore
  `/home/user/devis-factures` ; quatre commandes en **lecture et compilation seulement** (tests de
  `coeur` et `domaine` en bibliothèque, une liste de tests, un `ls`) y ont tourné, dans son volume de
  compilation. Aucun fichier de cet arbre n'a été écrit ni lu au-delà, aucune base touchée. Corrigé
  par un lanceur propre à la voie (`voieA/cargo-w1.sh`, racine `devis-factures-w1` écrite en dur).
  À signaler à la voie B : son volume de compilation a pu recevoir des artefacts de ces quatre
  commandes (sans effet sur ses sources).

## Story 4.7 — Envoyer un devis (2026-11-19)

- **S6VA-E1 — cœur 0.3.0 (non livré, non attesté) : les compléments de l'instantané.** L'envoi garde
  dans l'instantané ce que le professionnel a écrit lui-même et que la demande d'émission de 0.2.1 ne
  portait pas : l'unité de chaque ligne, la validité, les notes, les conditions, le motif de chaque
  exclusion (E89, S4V1-E22). Ajout **non cassant** : `sceller` est inchangé (il appelle
  `sceller_complete` avec des compléments vides) et l'instantané d'une demande sans compléments est
  le même octet pour octet (test `complements_edge_absents_rien_ne_change`). Version 0.3.0 dans les
  deux manifestes et `Cargo.lock`, entrée au `coeur/JOURNAL.md`, empreinte HOM1 recalculée
  (`176dd6bb…186b`, rapportée seulement : l'attestation est au pilote). Limite nommée : les textes
  libres des compléments ne passent pas par le contrôle des interdictions (S0.20), qui ne lit que la
  demande ; ils sont échappés (test `complements_security_texte_libre_echappe`).
- **S6VA-E2 — `obligatoire_sur` n'est porté par aucune valeur du profil livré (rappel de S4V1-E5).**
  La règle « identifiant que le profil exige sur un devis » est écrite (lecture de `obligatoire_sur`
  sur P5 de l'entreprise et du type de client) et prouvée sur un profil d'essai tiré de la fixture
  (`negative_identifiant_exige_nomme`, une valeur P5 ajoutée au texte de la fixture, dans le test).
  Au Niger aujourd'hui, rien n'est exigé : la branche ne se déclenche pas. Non tranché ici : c'est au
  profil (décision du PO, revue d'un fiscaliste) de dire quels identifiants un devis exige.
- **S6VA-E3 — régime sans taxe ni traitement imposé : rien ne s'envoie.** La story dit « chaque ligne
  avec prix et traitement (sauf régime sans taxe) ». Le cœur ne calcule pas une ligne sans traitement
  (`LigneSaisie.traitement` est exigé ; S4V1-E13 : un tel régime n'offre aucun traitement). Sous un
  tel régime, l'envoi est refusé avec le manque nommé (« la règle de votre pays ne donne aucun
  traitement de taxe à votre régime ») plutôt que de sceller un traitement inventé. Le cas existe dans
  la fixture (régime « franchise ») ; les tests ne jouent l'envoi que sous les régimes qui portent un
  traitement (`regimes_envoyables`). À trancher par le PO avec S4V1-E13 (un traitement « hors champ »
  imposé au régime, au profil, suffirait sans toucher au code).
- **S6VA-E4 — le service seul tire l'identifiant du document émis.** L'identifiant du devis vient de
  l'écran (création rejouable) ; celui du document émis est tiré par le service à l'envoi (UUID). Un
  double appui est un conflit (409, « déjà envoyé »), pas un rejeu : aucune seconde référence.
- **S6VA-E5 — R6 vérifié avant l'écriture, hors du verrou d'une émission.** Le refus de changer de
  pays après un premier document lit « le compte a-t-il émis ? » puis écrit le réglage ; un envoi qui
  se termine entre les deux laisserait passer un changement de pays. Fenêtre de quelques
  millisecondes, même compte, deux appareils. Fermeture possible : un déclencheur sur `entreprise`
  (pays figé dès qu'un `document_emis` du compte existe). Non fait : le pilote juge si la fenêtre
  mérite une migration.
- **S6VA-E6 — ce que montre un devis envoyé.** Ses montants, son client et sa référence sont lus de
  l'instantané et du document émis (rien n'est recalculé) ; ses lignes, sa validité, ses notes sont
  celles du brouillon, figé en base au même instant (déclencheur `devis_fige`, migration 0600). Le
  libellé d'un traitement est celui de la règle du compte aujourd'hui, sa clé s'il n'y est plus (le
  régime a changé depuis) ; la mise en forme des montants suit la monnaie du compte (inchangeable
  après l'envoi : R6). Un rendu entièrement tiré de l'instantané (libellés compris) viendra avec le
  document imprimable (6.x).
- **S6VA-E7 — `converti` n'est pas servi.** Le domaine connaît l'état (4.8 le nomme dans ses cas
  négatifs) ; la base ne l'accepte pas encore (contrainte de 0600) et la route ne le rend jamais : il
  vient avec 6.1.
- **S6VA-E8 — « Mon entreprise » ne dit pas d'avance que le pays est figé.** Le refus R6 vient du
  service (400, message nommé) et l'écran le montre tel quel, comme tout refus du choix du pays ; il
  ne grise pas le choix du pays avant l'essai. Le profil livré est seul : le parcours ne peut pas
  éprouver un changement de pays réel ; la preuve est aux tests d'application et d'intégration.
- **S6VA-E9 — l'envoi est en bas de la fiche.** Pour que les goldens existants des brouillons ne
  changent pas (aucune réécriture sans revue humaine), le bloc « Envoyer le devis » et, une fois
  envoyé, la référence, viennent après les liens de la fiche. À remonter près de « Modifier » au
  prochain passage visuel revu par un humain.
- **S6VA-E10 — le générateur de cas croisés relit la donnée de B par sa ressource.** Pour une action
  sans lecture propre (`POST /api/v1/devis/{id}/envoi`), relire « avant, après » par un `GET` du même
  chemin comparait deux 404 et ne prouvait rien : la lecture est désormais le `GET` du chemin s'il
  existe, sinon celui de la ressource (`/api/v1/devis/{id}`), sinon un manque nommé (test
  `generateur_relit_une_action_par_sa_ressource`). Le brouillon de B, créé par l'exemple de
  `devis_creer`, est incomplet : les cas écrits ajoutent un devis **envoyé** d'un autre compte (404
  sur l'envoi, la lecture, la modification, la suppression).

- **S6VA-E11 — « expiré » se lit à la date du jour du profil, côté service.** La règle
  (`domaine::envoi::est_expire`) : envoyé, validité strictement passée ; le jour même de la validité,
  il ne l'est pas ; sans validité, jamais. Elle est évaluée au fuseau du profil (P14), à la lecture
  comme au moment de noter une réponse : un devis expiré ne reçoit **aucune** réponse (ni acceptée, ni
  refusée — la story ne nomme que « expiré accepté » ; refuser aussi « expiré refusé » garde une seule
  règle). Il s'annule encore (4.9).
- **S6VA-E12 — l'annulation ne laisse pas de trace à part.** La réponse du client a sa table en ajout
  seul (`reponse_devis`, migration 0601, variante « rattachée » d'ADR-017, une ligne par document émis,
  seule clé étrangère vers `document_emis` et `compte`, toutes deux en RESTRICT). L'annulation n'est
  qu'un état du devis (`annule`, version suivante) : le déclencheur `devis_fige` (0600) la rend
  définitive (aucune transition ne sort de `annule`), le document émis et sa référence restent. Une
  trace datée de l'annulation (qui, quand) viendra si une story la demande.
- **S6VA-E13 — refus d'état en 409.** Noter la réponse d'un brouillon, d'un devis expiré, déjà répondu,
  annulé ou converti, annuler un brouillon (« il se supprime »), un devis répondu ou converti : 409, le
  message nomme la raison et porte le devis en ligne, comme un conflit de version. L'annulation non
  confirmée et un sens inconnu sont des corps invalides (400).
- **S6VA-E14 — réponse et annulation sous l'envoi, sans golden neuf.** Les gestes « Le client accepte /
  refuse » et « Annuler ce devis » (avec sa confirmation) prennent place dans le bloc de l'envoi, en bas
  de la fiche (S6VA-E9) : le golden `parcours-devis-envoye` (haut de la fiche) ne change pas. Ces états
  sont éprouvés par le parcours `envoyer` (e2e) ; aucun golden n'est capturé pour eux.

## Fichiers à risque de conflit avec la voie B

Ajouts localisés (fins de liste, fichiers neufs) ; à fusionner à la main s'ils bougent des deux côtés :

- **Générés** (à régénérer après fusion, jamais à fusionner ligne à ligne) : `openapi/api.json`,
  `frontend/src/genere/api.ts`, `public/app/**` (pages reconstruites, `sw.js` compris), `Cargo.lock`.
- **Cœur** (0.3.0) : `coeur/Cargo.toml`, `coeur-adaptateurs/Cargo.toml`, `coeur/JOURNAL.md`,
  `coeur/src/emission/mod.rs`, `coeur/src/emission/tests.rs` — empreinte HOM1 à recalculer.
- **Déclarations en fin de liste** : `domaine/src/lib.rs`, `application/src/lib.rs`,
  `adaptateurs/src/lib.rs`, `http/src/lib.rs`, `http/src/catalogue.rs`, `http/src/openapi.rs`,
  `harness/run-integration.sh` (`--test envoi`), `harness/parcours-suite.sh` (parcours `envoyer`,
  comptes EA/EB).
- **Modifiés au milieu** : `http/src/devis.rs` (états, vue d'un devis émis, gardes 409),
  `http/tests/contrat.rs` (générateur croisé, jeu, scénarios en fin), `http/src/reglage.rs`,
  `application/src/reglage.rs` (R6), `adaptateurs/src/devis.rs` (`etat = 'brouillon'`),
  `adaptateurs/src/emission.rs` (`emettre_dans`, `DocumentsDuCompte`), `adaptateurs/tests/reglage.rs`,
  `adaptateurs/tests/identifiants.rs`, `application/tests/reglage.rs`,
  `frontend/src/composants/FicheDevis.svelte`, `frontend/src/composants/ListeDevis.svelte`.
- **Migrations** : 0600 et 0601 (plage 0600–0649 réservée à la voie A).
