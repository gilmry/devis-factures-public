# Écarts de fabrication — vague V11, voie 2 (stories 1.5, S0.21)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/s11-voie2`, partie de `foyer/fabrication` à `f11d89c`, cœur 0.5.0 au départ). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie (`S11V2-E…`).*

## Pilotage

- **S11V2-E0 — `PROJET.md` n'est pas touché.** Consigne du pilote : position, gates, mesures et
  durées sont dans le rapport de la voie, à reporter au registre au rapprochement.
- **S11V2-E1 — le cœur ne change pas : 0.5.0, HOM1 inchangée.** Ni 1.5 ni le complément de S0.21 ne
  touchent `coeur/` ni `coeur-adaptateurs/` ; la dépendance `zip` entre dans `adaptateurs` seul
  (règle D1 tenue). Pas de montée de version, pas d'entrée au journal.

## Story S0.21 — Part d'exploitation du profil (2026-11-21)

- **S11V2-E2 — S0.21 était déjà fabriquée (Sprint 3, voie 2).** Commits `ec924d4`, `2e967d8`,
  `584b356` et écarts S3V2-E15 à E18 : part `profils/<code>.exploitation.toml` hors de l'empreinte,
  PRF1, refus de démarrer (78), délai d'avertissement lu de la part, FIS1 contre un délai écrit dans
  le code. La voie n'a ajouté que le cas qui manquait à la classe `@edge` : une révision de la part
  change son empreinte propre et le délai relu, **sans** changer l'empreinte du profil ni celle du
  cœur (`adaptateurs/src/exploitation.rs`, `edge_revision_change_l_empreinte_propre_seule`). Pas
  d'écran : la part d'exploitation n'en a pas dans la conception. À confirmer par le pilote : la
  story peut être marquée faite sans autre fabrication.

## Story 1.5 — Copie structurée de ses données (2026-11-21)

- **S11V2-E3 — `zip` entre dans l'arbre ; le plan de vulnérabilités n'est pas amendé.** `zip` 9
  (sans les options par défaut, `deflate-flate2` seul), dans `adaptateurs` ; il amène au verrou
  `nix`, `typed-path`, `constant_time_eq`, `zeroize_derive`, `cfg_aliases`. La validation
  (`07-validation.md`, § 160) veut qu'elle soit « inscrite au plan de vulnérabilités par sa story » ;
  le plan (`05-plan-vulnerabilites.md`, § 50) dit encore « `zip` n'est pas encore entré (1.5) ». Un
  document de conception ne se modifie pas en fabrication : **à faire par un humain** à la revue de
  jalon (ligne du § 50, et tri des avis `cargo-audit` sur les six crates).
- **S11V2-E4 — noms des ports.** L'architecture nomme `ProducteurCopie`, `ProducteurArchive` et le cas
  d'usage `CopierSesDonnees`. Fabriqué : le port de lecture `domaine::copie::DonneesCopie` (une
  lecture cohérente du compte), le cas d'usage `application::copie::CopierDonnees`, et le conteneur
  dans `adaptateurs::archive` (écriture et relecture vérifiée, `ecrire`, `relire`), appelé par
  `http::copie`. Le conteneur n'est pas un port : la mise en archive est un détail de transport, le
  cas d'usage rend des données et des fichiers. 7.5 et 8.2 reprendront `adaptateurs::archive` tel
  quel ; si l'export doit le choisir dans l'application, il deviendra un port à ce moment-là.
- **S11V2-E5 — date du nom de l'archive sans pays.** `copie-donnees-AAAA-MM-JJ.zip` prend la date
  dans le fuseau P14 du profil de l'entreprise ; une entreprise qui n'a pas encore choisi de pays
  n'a pas de fuseau : la date est celle d'UTC. `produite_le` est toujours en UTC (`…Z`).
- **S11V2-E6 — hors de la version 1 du format.** Ne sont pas copiés : les octets du logo (seule sa
  référence figée, `logo` du document : empreinte, type, taille), l'état de la numérotation, les
  certifications, les échéances de conservation. Tous restent dans la base ; le format porte
  `version_format: 1`, une version suivante peut les ajouter. À trancher par le PO si l'un d'eux est
  attendu dès FR-005.
- **S11V2-E7 — ni avoir ni facture d'acompte.** La copie prend ce que la base porte : brouillons de
  devis et de facture, documents émis (`type_document` devis ou facture), leurs paiements, droits
  sur l'encaissement, remises et réponses. Les **avoirs** (épic 6, voie 1 de cette vague) et les
  **factures d'acompte** n'existent pas sur cette branche : rien n'est inventé. **À ajouter** au
  rapprochement ou par la story qui les crée : la section des avoirs (lien vers la facture
  d'origine, montants), leur PDF dans `documents/`, le cas au contrat (`copie_relue!`) et au parcours
  `copie.mjs`. **7.5** (export pour le comptable) reprend le conteneur (`adaptateurs::archive`) et le
  manifeste, avec `perimetre` propre, et ajoute ses colonnes (`openapi/export-comptable.colonnes.json`).
- **S11V2-E8 — l'archive est faite en mémoire, d'un bloc.** Pas de flux : elle est rendue entière
  (la marque `complet` du manifeste n'a de sens qu'ainsi). Un document plus lourd que la borne
  (`octets_max`) entre sans fichier, motif `fichier_trop_lourd` ; un rendu en échec, motif
  `rendu_en_echec` ; un document en attente de certification, `document_non_emis`. La mémoire d'une
  copie croît avec le nombre de documents : à mesurer avant la production (R10).
- **S11V2-E9 — `instantane` reste une chaîne.** L'instantané figé est copié tel qu'il est stocké
  (texte JSON), pour que `empreinte_contenu` s'y recalcule au bit près ; le programme de test le
  vérifie. Il n'est pas redéployé en objet dans `donnees.json`.
- **S11V2-E10 — le générateur d'accès croisé ne voit pas la route.** Il ne nourrit que les routes
  JSON à identifiant ; `GET /api/v1/compte/copie` n'a pas d'identifiant et rend un ZIP. Elle est
  couverte par une liste nommée (`FICHIERS_DU_COMPTE_CONTROLES`, qu'un test fait échouer si une
  route de fichier du compte n'y est pas) et par un contrôle écrit du contrat (A et B relus, la copie
  de B ne porte aucun identifiant de A, aucun secret).
- **S11V2-E11 — l'écran ne lit pas la taille annoncée.** Le serveur compresse ses réponses : la
  longueur annoncée n'est pas celle du corps. L'écran dit « prête » seulement sur un corps non vide
  reçu en entier ; toute erreur ou coupure donne « pas complète ». La complétude réelle est celle du
  manifeste, relue par `harness/relire-copie.py`.

- **S11V2-E12 — goldens et films.** Un golden neuf, `parcours-copie-prete.png` ; le message
  « copie prête » porte la date du jour (nom de l'archive) et y est **masqué** (sa présence est
  vérifiée par le parcours). Aucun golden existant n'est repris : la section « Mes données » est sous
  la ligne de flottaison de « Mon compte » à 360 px. Films : `run-demo` rejoué en entier ; sont
  gardés le film neuf `copie` et ceux des parcours qui passent par « Mon compte » ; les autres,
  d'écrans inchangés, sont remis à leur version commitée (seule la cadence variait), la vitrine
  réassemblée sur eux. Deux fichiers vidéo orphelins (onglets d'impression des parcours existants,
  sans nom) produits par le tournage ne sont pas commités.

## Fichiers à risque de conflit avec la voie 1 (avoirs, épic 6)

- **Facture et avoirs** : `adaptateurs/src/copie.rs` lit `document_emis`, `paiement`,
  `droit_encaissement`, `trace_remise`, `reponse_devis` ; si la voie 1 ajoute un `type_document`
  « avoir » ou des colonnes à ces tables, la copie les **ignore** sans erreur, mais ne les porte pas
  (S11V2-E7) : à compléter au rapprochement.
- **`AGENTS.md`** : lignes du gate `contrat` (tableau) et paragraphe « S11, voie 2 » après celui de
  S10 ; la voie 1 écrit très probablement au même endroit.
- **Contrat** : `openapi/api.json` et `frontend/src/genere/api.ts` (route `compte_copie_obtenir`,
  texte du tag `identite`) ; **ne pas fusionner à la main** : régénérer après fusion
  (`run-contract.sh --regenerer`). `http/src/catalogue.rs`, `http/src/openapi.rs`, `http/src/lib.rs`,
  `http/tests/contrat.rs` (scénario, macro `copie_relue!`, contrôle écrit), `harness/run-contract.sh`
  (étape « 1 bis »).
- **`public/app`** : toute la sortie change (empreintes des morceaux, CSP des pages, `sw.js`) ;
  **reconstruire** après fusion (`cd frontend && npm run build`, en conteneur), jamais fusionner.
- **Goldens** : `parcours-copie-prete.png` neuf ; la page « Mon compte » gagne une section en bas
  (voir le rapport pour les goldens repris).
- **Vitrine** : `harness/demo/vitrine/` (film `copie` neuf, liste des films) et
  `harness/parcours-suite.sh` (bloc `copie.mjs` en fin de suite) ; la voie 1 ajoute sans doute ses
  blocs au même endroit.
- **Cœur** : aucun changement ici (S11V2-E1) ; si la voie 1 monte le cœur, rien à reprendre de ce
  côté.
- Autres fichiers partagés : `Cargo.toml`, `Cargo.lock` (zip), `adaptateurs/src/lib.rs`,
  `adaptateurs/src/proprietaire.rs` (`transaction_proprietaire_lecture`, `poser_le_compte`),
  `domaine/src/lib.rs`, `application/src/lib.rs`, `harness/run-integration.sh`,
  `harness/run-socle.sh`, `harness/fis1.py`, `harness/termes.py`.
