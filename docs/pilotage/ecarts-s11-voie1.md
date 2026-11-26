# Écarts de fabrication — vague V11, voie 1 (stories 6.5, 6.4, 6.12, 6.8 ; 5.7 non faite)

*Tenu par le rôle `extracteur-couche` de la voie 1 (arbre `devis-factures-w1`, branche
`foyer/s11-voie1`, partie de `foyer/fabrication` à `f11d89c`, cœur 0.5.0 au départ). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie (`S11V1-E…`). Les stories de la vague portent
`[RÉEL : ATTEND R10]` ou `[RÉEL : ATTEND R20]` : elles sont fabriquées **pour la démonstration** ;
ce qui attend la décision réelle est dit à chaque écart.*

## À arbitrer par un humain (en tête, par ordre d'importance)

1. **S11V1-E3 — l'avoir ne porte pas l'intitulé P12 du profil** (« Facture non certifiée… ») : il
   est titré « Avoir », la mention de non-certification, elle, s'imprime comme sur la facture.
   Lecture de la voie : l'intitulé P12 nomme la facture ; un avoir titré « Facture… » serait faux.
   À trancher par le PO (et la règle du pays, R10) : intitulé propre à l'avoir dans P12, ou titre
   « Avoir » gardé.
2. **S11V1-E4 — plafond par défaut `total` (R10).** Un profil qui ne dit rien sur l'avoir reçoit
   le défaut du socle (motif facultatif, plafond au total de la facture). Le Niger livré porte la
   clé `avoir` (motif obligatoire, plafond total, par traitement et par prélèvement) : le défaut ne
   joue que pour un profil qui se tait ; la forme `pieces` reste lue en repli (S11V1-E5). À confirmer
   par la règle réelle.
3. **S11V1-E9 — registre des avoirs (R9, R20).** Les colonnes du profil sont classées par
   mots-clés français dans le cœur (S11V1-E14) ; les pièces ne sont jamais collectées, la colonne
   dit « non collectée ». La liste réelle des colonnes exigées attend R20.
4. **S11V1-E12 — un paiement sur une facture annulée est refusé (422 `facture_annulee`)**, y
   compris un paiement rejoué après l'annulation : changement de comportement de 6.6, à valider.
5. **S11V1-E16 — 5.7 n'est pas faite** (voir sa section).

## Pilotage

- **S11V1-E0 — `PROJET.md` n'est pas touché.** Position, gates, mesures et durées sont dans le
  rapport de la voie, à reporter au registre au rapprochement.
- **S11V1-E1 — cœur 0.5.0 → 0.6.0, une seule montée pour la vague** (6.5, 6.12, 6.8 touchent le
  cœur ; une seule entrée de journal, non livrée, non attestée). Version portée dans les deux
  manifestes et les deux lignes de `Cargo.lock`. L'empreinte HOM1 change ; elle est donnée au
  rapport, non consignée (le gate `unit` la compare à la compilation).
- **S11V1-E2b — reprise après un redémarrage de la machine.** Le brouillon de cette voie (commits
  non encore faits) a survécu au redémarrage ; les journaux de gates du bloc-notes, non. Les deux
  parcours `annulation.mjs` et `registre-avoirs.mjs` ont été retrouvés dans l'arbre, cohérents avec
  `parcours-suite.sh` ; ils sont commités et éprouvés par le gate visuel et la barrière.
- **S11V1-E2 — tests écrits avec le code.** Le rouge de chaque test n'a pas été observé
  séparément avant le vert pour toutes les classes ; les quatre classes sont présentes au cœur, au
  domaine, aux adaptateurs (intégration), au contrat et à l'écran (parcours).
- **S11V1-E17 — la couche application des avoirs et du registre n'a pas ses propres tests**
  (`application/src/avoirs.rs`, `application/src/registre_avoirs.rs` : ni tests unitaires ni
  `application/tests/avoirs*.rs`, à la différence de `application/tests/paiements.rs`). Ses chemins
  sont prouvés par la base réelle (`adaptateurs/tests/avoirs.rs`), le contrat (`http/tests/contrat.rs`)
  et les parcours du banc, pas par un dépôt en mémoire. Coût : un refus propre au cas d'usage
  (rejeu, identifiant pris, horloge en faute) ne se lit qu'à l'intégration. À reprendre : une suite
  `application/tests/avoirs.rs` aux quatre classes ; décidable par le lead-developer.

## Story 6.5 — Avoir correctif (2026-11-21)

- **S11V1-E3** — titre « Avoir », voir les arbitrages.
- **S11V1-E5 — la règle des avoirs se lit dans la forme `pieces` du profil** quand la clé `avoir`
  manque (motif exigé si la forme le dit) ; une forme inconnue refuse le profil.
- **S11V1-E6 — règle des quantités cumulative** : le cumul des quantités créditées d'une ligne
  (avoirs antérieurs compris) ne dépasse jamais celle de la facture.
- **S11V1-E7 — une ligne remisée se crédite en entier** (la remise ne se répartit pas sur une
  quantité partielle). Coût : pas d'avoir partiel sur une ligne remisée.
- **S11V1-E8 — l'avertissement (6.10) suit le profil actuel de l'entreprise, l'émission le profil
  figé dans la facture.** Écart possible si le pays change entre facture et avoir.
- **S11V1-E10 — l'identifiant de l'avoir est tiré par l'écran** (demande rejouable, comme les
  paiements) ; un identifiant déjà pris pour autre chose est refusé.
- Migration `1100_avoir_origine` : index de l'origine sur `document_emis` (plage 1100-1149).

## Story 6.4 — Annuler une facture par un avoir total (2026-11-21)

- **S11V1-E11 — l'annulation est l'avoir de tout le reste** (`POST /api/v1/factures/{id}/annulation`,
  « solde », scellé par différence) ; « annulée » est déduit (somme des avoirs = facture), jamais
  stocké. Le suivi l'affiche « Annulé » (clé générique existante).
- **S11V1-E12** — paiement refusé sur une facture couverte, voir les arbitrages. Les paiements
  reçus restent tels quels ; l'écran prévient avant l'annulation.
- **S11V1-E13 — le suivi ne lie pas la facture à ses avoirs (FR-061, non fait)** : il ajuste
  l'attendu et l'état, sans lien vers les avoirs.
- Parcours du banc `annulation` (`harness/parcours/annulation.mjs`, comptes neufs du jeu d'essai) :
  avertissement des paiements reçus, motif, facture annulée, refus suivants, suivi, cloisonnement ;
  goldens `parcours-facture-annulation` et `parcours-facture-annulee`.

## Story 6.12 — Plafond par traitement et par prélèvement (2026-11-21)

- Plafond fin du cœur (base et taxe par traitement, montant par prélèvement, cumulés) ; le message
  du refus dit le cumul, la facture et l'excédent. Test d'intégration : impossible à contourner en
  découpant en plusieurs avoirs.
- **S11V1-E17 — découpe des commits** : le code de 6.12 entre avec 6.5, dont il partage les
  fichiers (fichiers entiers) ; le commit de 6.12 porte l'entrée du journal du cœur.

## Story 6.8 — Registre des avoirs (2026-11-21)

- **S11V1-E14 — `sorte_de` classe les colonnes du profil par mots-clés français** (« date »,
  « référence », « motif », « identité », « contact », « pièce ») dans le cœur homologable : un
  libellé reformulé change la sorte. À remplacer par une sorte explicite dans P13 au besoin.
- **S11V1-E15 — le registre lit le profil actuel de l'entreprise**, pas celui figé dans chaque
  avoir. Un profil qui n'exige pas de registre (ou aucun pays choisi) : `GET /api/v1/avoirs/registre`
  rend 200 avec `exige: false` et rien d'autre ; l'export (CSV ou PDF) rend 422
  `registre_non_exige`. Période absente : tout le registre ; l'écran propose l'année en cours.
- Rendu imprimable par un port `RenduRegistre` à côté de `RenduDocument` (moteur Typst de 5.1).
- Parcours du banc `registre-avoirs` (`harness/parcours/registre-avoirs.mjs`) : colonnes et cases
  égales à l'API, export CSV relu case à case, PDF, période vide ou renversée, compte sans pays
  (registre non exigé) ; goldens `parcours-registre-avoirs` et `parcours-registre-non-exige`.
- Schéma renommé `AnnulationFactureEntree` (collision avec `AnnulationEntree` du devis, relevée
  par le contrat).

## Story 5.7 — Lien de consultation de la facture : non faite

- **S11V1-E16 — non fabriquée dans cette vague.** Elle demande une migration (`lien_document` :
  contrainte `usage IN ('acceptation')` à élargir, `trace_remise` à voie courriel seule), une route
  publique (inscription à `PUBLIQUES_CONTROLEES`, `controle_public!`, scénarios dégradés), un écran
  et `.env.example`. Elle n'a pas pu finir verte dans le temps de la voie : gardée hors de l'arbre
  pour ne pas livrer un gate rouge. Film du lien : non tourné.

## Goldens

- Nouveaux (écrits par le gate visuel, absents jusque-là) : `parcours-avoir-nouveau`,
  `parcours-facture-avoirs`, `parcours-facture-annulation`, `parcours-facture-annulee`,
  `parcours-registre-avoirs`, `parcours-registre-non-exige`.
- Repris : aucun. Tous les goldens existants passent tels quels.
- **S11V1-E18 — le tableau du registre est serré à 360 px** (cinq colonnes, libellés longs du
  profil, mots coupés) : lisible mais peu confortable ; une présentation en fiches par avoir serait
  meilleure au téléphone. À relire par un humain avec le golden `parcours-registre-avoirs`.

## Risques de conflit avec la voie 2 (à lire au rapprochement)

- **Comptes et export** — `adaptateurs/src/suivi.rs` (trois sous-requêtes, tuple à 14 éléments),
  `domaine/src/suivi.rs` (`annulee`), `adaptateurs/src/paiements.rs` (`couverte_sous_verrou`) :
  toute modification de l'export ou des sommes par la voie 2 se fusionne à la main.
- **`AGENTS.md`** — phrase du gate `integration` (S11 voie 1 : `avoirs`) : à fusionner ligne à ligne.
- **Contrat** — `http/src/catalogue.rs`, `http/src/openapi.rs`, `http/tests/contrat.rs` (ajouts en
  fin de listes) ; `openapi/api.json`, `frontend/src/genere/api.ts` : ne jamais fusionner à la main,
  régénérer (`run-contract.sh --regenerer`) après la fusion.
- **`public/app`** — sortie de build (noms hachés, `sw.js`) : reconstruire après la fusion.
- **Goldens** — `harness/visual/goldens/` : la fiche de la facture change (section « Avoirs ») ;
  recapturer après la fusion si la voie 2 touche aussi la fiche.
- **Vitrine** — films de `run-demo` : refilmer après la fusion.
- Cœur 0.6.0 : si la voie 2 monte aussi le cœur, une seule entrée de journal à fusionner, HOM1 à
  recalculer. Migration 1100 : plage propre à la voie.
