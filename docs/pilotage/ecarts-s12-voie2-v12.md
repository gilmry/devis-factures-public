# Écarts de fabrication — vague V12, voie 2 (story 7.5, reprise S11V1-E17)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/s12-voie2`, partie de `fa3526c`, cœur 0.6.0 inchangé). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie et à la vague (`S12V2-E…`).*

## À arbitrer par un humain

<!-- arbitrages:debut -->
- **S12V2-E1 — R21 : la forme de l'export est le défaut de l'ADR-020, non confirmée par un
  comptable.** Fabriqué tel que l'ADR l'écrit : `documents.csv`, RFC 4180, séparateur `;`, UTF-8
  avec marque d'ordre des octets, fins de ligne CRLF, première ligne les clés des colonnes,
  montants en entiers d'unités mineures avec `monnaie` et `decimales` sur chaque ligne, cellule vide
  pour une valeur absente, `0` pour un montant nul, apostrophe devant un texte saisi qui commence
  par `=`, `+`, `-`, `@`, une tabulation ou un retour chariot. Quatorze colonnes, dans cet ordre :
  `type`, `reference`, `date_emission`, `document_origine`, `client`, `monnaie`, `decimales`,
  `total_hors_taxe`, `total_taxe`, `total_du`, `net_a_payer_attendu`, `etat_paiement`, `fichier`,
  `motif_absence_fichier` (`openapi/export-comptable.colonnes.json`). **À confirmer** par un
  comptable qui travaille dans le pays du premier profil : le fichier s'ouvre-t-il dans son
  logiciel, les montants en unités mineures lui conviennent-ils, lui faut-il une ventilation par
  traitement de taxe (second tableau, additif, hors de la story). Renverser : une colonne ajoutée
  à la fin garde `version_format` 1 ; tout le reste est une rupture (version 2).
- **S12V2-E2 — `total_taxe` est la somme des taxes figées, ou une cellule vide.** L'instantané ne
  porte pas un « total de taxe » : il porte `montants.taxes[]`, une ligne par traitement, dont le
  montant `taxe` peut ne pas être calculé. L'export écrit la somme des `taxes[].taxe` quand
  **toutes** sont calculées (`0` si la liste est vide), et une cellule **vide** dès que l'une ne
  l'est pas : jamais une somme partielle. C'est une addition de valeurs figées, pas un recalcul de
  taxe ; mais c'est la seule cellule de montant qui n'est pas recopiée telle quelle. À décider :
  garder cette somme, ou retirer la colonne (rupture) et renvoyer au PDF.
- **S12V2-E3 — ce que l'export dit d'une facture annulée et d'un avoir.** L'ADR nomme la colonne
  `etat_paiement` sans dire ses valeurs. Fabriqué, avec la déduction de `domaine/src/suivi.rs`
  (6.7, 6.4), à la date de l'export : `non_payee`, `payee_en_partie`, `payee` pour une facture ;
  **`annule`** pour une facture dont les avoirs couvrent tout le total dû (quel que soit ce qu'elle
  a reçu) ; **cellule vide** pour un avoir (il ne s'encaisse pas) et pour un document sans montants
  figés. L'attendu d'une facture corrigée en partie est son net à payer moins celui de ses avoirs.
  Les montants d'un avoir sont écrits **tels que son instantané les porte, positifs** : c'est la
  colonne `type` qui dit qu'ils viennent en déduction, et `document_origine` qui nomme la facture.
  Un comptable peut préférer des montants négatifs pour un avoir : à décider avec R21.
- **S12V2-E4 — la borne de 366 jours est une constante du code, pas un réglage.** L'ADR-020
  (point 3) la dit « réglable par l'environnement ». Fabriqué : `domaine::export_comptable::JOURS_MAX`,
  sans variable d'environnement (le message de refus, le contrat et le texte de la page disent
  « 366 »). Coût de la rendre réglable : un réglage lu au démarrage, passé au cas d'usage, et des
  textes qui ne nomment plus le nombre. À décider : la laisser en constante (et le dire dans
  l'ADR), ou ouvrir le réglage.
- **S12V2-E5 — un compte fermé (1.6) ne peut plus exporter ses documents gardés.** L'export est
  une lecture sous session ; la fermeture ferme toutes les sessions et interdit la connexion : la
  session d'un compte fermé reçoit 401 (prouvé dans `http/tests/contrat.rs`, contrôle écrit de
  7.5). Les documents émis d'un compte fermé restent en base jusqu'à leur échéance, mais plus
  personne ne peut en demander l'export par le service. Qui peut les demander relève de R18
  (story 8.2) ; la page « fermer mon compte » propose la copie (1.5), pas l'export. À décider :
  proposer aussi l'export avant la fermeture, ou s'en tenir à la copie (qui porte tout).
<!-- arbitrages:fin -->

## Écarts constatés, sans arbitrage demandé

- **S12V2-E6 — l'archive est produite d'un bloc, pas « en flux ».** L'ADR-020 (point 5) et la
  story disent « lecture en flux ». Comme la copie (1.5, dont le code est repris), l'export lit les
  documents de la période dans une transaction de lecture seule, rend chaque PDF, écrit l'archive
  en mémoire et la renvoie d'un bloc. Garde-fous : la période est bornée (366 jours), chaque
  fichier est borné par `octets_max` (au-delà : ligne sans fichier, motif `fichier_trop_lourd`).
  Essai à 2 000 documents en doublure (`application/tests/export_comptable.rs`). Un compte qui
  émet des milliers de factures par an demandera le flux : à reprendre avec la copie, ensemble.
- **S12V2-E7 — la règle du tableau (cellules, guillemets, neutralisation) est écrite au domaine.**
  La story place « l'écriture du CSV » aux adaptateurs. Fabriqué : `domaine::export_comptable::tableau`
  (octets du tableau, sans dépendance), les adaptateurs ne faisant que l'archive. Raison : la règle
  des cellules est une règle du format, testée sans base ; une seule source pour les colonnes
  (`LigneExport::cellules`).
- **S12V2-E8 — `reference` et `document_origine` viennent des colonnes `serie` et `rang` du
  document émis, pas du texte de l'instantané.** Ce sont les valeurs figées à l'émission (ajout
  seul), celles que la copie (1.5) écrit aussi ; `document_origine` est la référence du document
  cité (jointure sur `document_origine`, dans le même compte). Sans préfixe réglé, une facture et un
  avoir peuvent porter la **même référence** (même rang dans deux séries) : la colonne `type` les
  distingue, comme le nom du fichier (`documents/<type>-<reference>.pdf`).
- **S12V2-E9 — le profil de la fixture n'est exercé qu'en couche application.** Le `@happy` « sur
  le profil livré et sur la fixture, nombres de décimales différents » est joué en doublure
  (`application/tests/export_comptable.rs`, `profils/fixtures/fr.toml`). Sur la base réelle
  (`adaptateurs/tests/export_comptable.rs`), au contrat et au parcours : le profil livré seul (le
  catalogue livré ne contient pas de fixture, FIS1).
- **S12V2-E10 — « émis le dernier jour, tard le soir » n'a pas d'essai propre.** `emis_le` est
  déjà une date calendaire, écrite à l'émission dans le fuseau du profil (P14) : l'export compare
  des dates, sans heure. Les bornes comprises sont prouvées sur la base réelle (un document du
  lendemain n'entre que si la fin l'atteint) ; le passage de l'instant à la date est prouvé par les
  essais de l'émission, pas rejoué ici.
- **S12V2-E11 — rouge puis vert : pas au domaine.** Les essais et le code du domaine ont été écrits
  ensemble (vus verts, jamais rouges). Application : rouge vu (code 101), puis vert. Adaptateurs :
  rouge vu (code 101, deux essais qui cherchaient une ligne par sa seule référence : E8), puis vert
  dans les deux modes.
- **S12V2-E12 — l'entrée de la page est un lien au bas de « Mes factures ».** La story ne dit pas
  d'où l'on arrive. Fabriqué : `#vers-export-comptable` dans `ListeFactures.svelte`, au-dessus de
  « Mes devis ». Aucun golden existant ne montre cette liste : aucun n'est repris.
- **S12V2-E13 — le programme de test de la copie relit aussi l'export.** `harness/relire-copie.py`
  reconnaît le format `devis-factures.export-comptable` (même manifeste ; tableau relu selon la RFC
  4180, colonnes du manifeste, une ligne par document annoncé, montants entiers ou vides, un PDF
  par ligne ou un motif, aucun fichier sans ligne). Ses quatre classes : `harness/tests/s7-5.sh`,
  joué par `run-socle.sh` (`s7-*.sh`). `s1-5.sh` n'est pas modifié.

## Reprise S11V1-E17

- **S12V2-E14 — S11V1-E17 est reprise : la couche application des avoirs et du registre a sa suite.**
  `application/tests/avoirs.rs`, neuf essais sur un dépôt en mémoire, à l'image de
  `tests/paiements.rs`, sur le profil livré et la fixture : `EmettreAvoir` (avoir partiel puis
  avoir du reste, rejeu vu à la lecture et sous le verrou, identifiant pris, horloge en faute avant
  et sous le verrou, profil absent, facture changée entre la lecture et le verrou, avertissement
  non montré, préfixe réglé selon que le profil permet des séries distinctes), `LireAvoirs`,
  `ObtenirFichierAvoir`, `LireRegistreAvoirs`, `exportable`, `imprimable`, et le cloisonnement.
  **Tests seulement : aucun fichier de `application/src/` n'est touché**, aucun comportement
  changé. Rouge vu une fois (code 101) : l'essai supposait qu'un préfixe réglé est toujours porté,
  alors que le profil livré ne permet pas de série distincte (le cœur refuse) ; l'essai lit
  désormais la règle du profil. Limite : les colonnes du registre et la règle des avoirs sont
  comparées à ce que le cœur lit du profil, pas à des valeurs écrites dans l'essai.

## Risques de conflit à la fusion

La voie part de `fa3526c` (voie 1 de V12 déjà fusionnée) : aucune autre voie n'écrit en même temps.
Ce que cette voie touche dans des fichiers partagés, pour une fusion ou une vague suivante :

1. `http/src/catalogue.rs` (une route ajoutée **en fin** de `ROUTES`), `http/src/openapi.rs` (un
   chemin ajouté), `http/src/lib.rs` (un module), `http/src/bin/openapi.rs` (option
   `--colonnes-export`).
2. `http/tests/contrat.rs` : deux scénarios après ceux du registre, `FICHIERS_DU_COMPTE_CONTROLES`
   (une entrée), une fonction `export_autour_d_aujourd_hui`, un bloc de contrôle écrit après celui
   de 6.8.
3. Sorties régénérées : `openapi/api.json`, `frontend/src/genere/api.ts`, `public/app/` (rebâti) ;
   fichier neuf `openapi/export-comptable.colonnes.json`. En cas de conflit : régénérer, ne pas
   fusionner à la main.
4. `harness/run-contract.sh` (étape « 1 ter » et `--regenerer`), `harness/run-socle.sh` (`s7-*.sh`),
   `harness/run-integration.sh` (`--test export_comptable`), `harness/parcours-suite.sh` (un
   parcours ajouté **en fin de fichier**), `harness/relire-copie.py`, `harness/fis1.py`,
   `harness/termes.py` (un fichier de plus dans leurs listes).
5. `domaine/src/calendrier.rs` : deux fonctions ajoutées (`jours_compris`, `moins_jours`).
6. `frontend/src/textes/factures.ts` (un bloc en fin), `frontend/src/composants/ListeFactures.svelte`
   (un lien, un import).
7. `AGENTS.md` : un paragraphe ajouté après celui de 1.5.
8. Vitrine : `harness/demo/vitrine/index.html` (une carte) et `videos/export-comptable.*` ; seul ce
   film a été tourné. Golden neuf : `parcours-export-comptable.png` ; aucun golden existant repris.
9. Aucune migration (plage 1250 à 1299 intacte), aucune table nouvelle (rien à ranger dans
   `EFFACEES` ou `GARDEES`), cœur 0.6.0 inchangé.

## Correction portée à la fusion (pilote, 2026-11-23, d'après le rapport de fin de voie)

- **S12V2-E11, précision** : le rouge a été vu avant le vert en application, aux adaptateurs et pour la reprise S11V1-E17 (code 101 chaque fois). Il n'a été vu **ni** au domaine (tests et code écrits ensemble), **ni** au contrat, **ni** pour `s7-5.sh`, **ni** pour l'écran et le parcours, verts dès leur premier passage.
- **S12V2-E6** (archive produite d'un bloc en mémoire, et non en flux comme l'écrit l'ADR-020, point 5) est **à arbitrer** lui aussi : c'est un écart à un point normatif de l'ADR.
