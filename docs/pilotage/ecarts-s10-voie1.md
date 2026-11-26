# Écarts de fabrication — vague V10, voie 1 (stories 6.6, 6.7, 7.3, 6.11, 6.13)

*Tenu par le rôle `extracteur-couche` de la voie 1 (arbre `devis-factures-w1`, branche
`foyer/s10-voie1`, partie de `foyer/fabrication` à `8a165f5`, cœur 0.4.0 au départ). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie (`S10V1-E…`). Toutes les stories de la vague portent
`[RÉEL : ATTEND R10]` : elles sont fabriquées pour la démonstration ; ce qui attend R10 est dit à
chaque story.*

## Pilotage

- **S10V1-E0 — `PROJET.md` n'est pas touché.** Consigne du pilote pour cette voie : position, gates,
  mesures et durées sont dans le rapport de la voie, à reporter au registre au rapprochement.
- **S10V1-E1 — cœur 0.4.0 → 0.5.0, une seule montée pour la vague.** 6.6 ajoute au cœur la clé du
  socle `P10 moyens_de_paiement` (schéma, contrôle au chargement) et la lecture
  `coeur::paiement::moyens_de_paiement` ; les stories suivantes de la vague qui touchent le cœur
  complètent l'entrée 0.5.0 du journal au lieu d'en ouvrir une autre (version non livrée, non
  attestée). Version portée dans les deux manifestes et les deux lignes de `Cargo.lock`. L'empreinte
  HOM1 change avec les sources du cœur et le profil embarqué : elle n'est consignée nulle part
  (calculée par `harness/empreinte-coeur.py`, comparée à la compilation par le gate `unit`).

## Story 6.6 — Enregistrer un paiement reçu (2026-11-20)

- **S10V1-E2 — la liste des moyens de paiement entre au profil, révision 5 du Niger.** La story
  demande un moyen « pris dans la liste du profil » ; le profil n'en portait aucune (P10 n'avait que
  `delais_et_penalites` et `interet_legal` ; les seuls moyens nommés étaient dans les conditions de
  prélèvements P9). FIS1 interdit d'écrire un moyen dans le code, le contrat, les migrations ou les
  tests : la liste ne pouvait venir que du profil. Clé nouvelle du socle `P10 moyens_de_paiement`
  (`{ liste = [{ cle, libelle }, …] }`), valeur `produit` « à valider (R1) », `decide_par` « défaut de
  produit, story 6.6 », fragment `—` (comme `P12 mention_non_certification`). Niger révision 4 → 5
  (espèces, virement, chèque, carte bancaire, monnaie électronique : la clé `especes` est celle que
  cite déjà la condition du timbre de quittance, P9) ; fixture France révision 3 → 4 ; les deux
  fichiers de valeurs attendues suivent leur révision. Aucune source fiscale ne fonde cette liste :
  c'est un choix du produit, que R1 (relecture du profil) peut changer sans toucher au code.
- **S10V1-E3 — l'identifiant d'un paiement est tiré par l'écran.** Comme la création d'un client,
  d'un brouillon ou d'une facture, la demande est rejouable : rejouée sous le même identifiant (double
  appui, réponse perdue), le même paiement, rien de plus ; le même identifiant pour un autre paiement
  est refusé (400). La contre-passation porte aussi l'identifiant qu'elle prendra, et celui du
  paiement qu'elle contre-passe **dans le corps** (`POST /api/v1/factures/{id}/contre-passation`) :
  le générateur d'accès croisé de 1.4 ne nourrit qu'un paramètre de chemin `{id}`.
- **S10V1-E4 — contre-passation : une ligne de somme opposée, même moyen, datée du jour.** La story
  dit « un paiement erroné se contre-passe ; rien n'est effacé » sans fixer la forme. Choix : une ligne
  de plus dans `paiement` (en ajout seul), somme opposée, même moyen, date du jour au fuseau du
  profil, colonne `contre_passe` qui cite le paiement ; un paiement ne se contre-passe qu'une fois
  (contrainte d'unicité en base), une contre-passation ne se contre-passe pas (refus nommé, 422).
- **S10V1-E5 — table `paiement` (migration 1000) : rattachée au document émis, jamais au brouillon.**
  Variante `rattachee` d'ajout seul, deux déclencheurs, RLS du propriétaire, `REVOKE` en mode par
  rôle, comme `trace_remise` (0850). Elle cite `document_emis` (en ajout seul), pas `brouillon_facture`
  (effaçable, G2E). Ni défaut ni contrainte chiffrée sur la somme (FIS1) ; la monnaie gardée est celle
  de l'instantané de la facture. La réversion retire la table entière (comme 0850) : défaire 1000 sur
  des données réelles efface les paiements notés ; à trancher avant toute réversion en production.
- **S10V1-E6 — le profil des moyens est celui qui a scellé la facture, lu au jour du paiement.** Le
  code du profil vient de l'instantané (`profil.code`) ; sa liste de moyens est lue dans le catalogue
  du jour à la date du paiement (pas la révision figée à l'émission) ; un moyen retiré du profil
  depuis reste montré par sa clé. Les décimales de la somme sont celles de la monnaie de l'instantané.
- **S10V1-E7 — la liste des paiements est sous la fiche de la facture.** Les goldens des parcours sont
  des captures de la fenêtre (360 × 740) ; `parcours-facture-emise` est prise au bas de la fiche. Le
  bloc « Paiements reçus » est donc placé après les liens de bas de fiche (« Toutes mes factures »,
  « Préparer une autre facture ») pour ne pas déplacer ce que ce golden montre. Une place plus
  naturelle (sous l'émission) demande de recapturer ce golden, après relecture humaine.
- **S10V1-E8 — R10.** Fabriqué pour la démonstration : si R10 change la place de la facture (en
  amont ou en aval), la forme du paiement ne change pas ; la liste des moyens attend R1.
- **S10V1-E31 — ordre des paiements.** L'instant d'écriture est à la seconde : deux paiements notés dans la même seconde se relisaient dans un ordre tiré de leur identifiant. La table `paiement` porte un rang d'écriture tiré par la base (`GENERATED ALWAYS AS IDENTITY`, migration 1002, à part : la 1000 est déjà jouée sur les bases du harnais, elle ne se réécrit pas) ; la liste se lit par date du paiement puis par rang. Choix réversible par le PO : un instant d'écriture plus fin que la seconde ferait le même office.

## Story 6.7 — Voir si une facture est payée (2026-11-20)

- **S10V1-E9 — l'état se déduit à chaque lecture, jamais gardé.** `EtatDePaiement::de(attendu, reçu)`
  (domaine) : reçu ≥ attendu → payée (l'excédent est le trop-perçu) ; reçu ≤ 0 → non payée ; sinon
  payée en partie, avec le reste dû. Attendu = net à payer de l'instantané, total dû sans retenue
  (S10V1-E6). Attendu non calculé (valeur « non renseignée », G7) : **aucun état** ; la facture reste
  « émise » au suivi (jamais « payée » par défaut). Une facture à zéro est payée. Le reçu est sommé en
  SQL à la lecture du suivi (une sous-requête sur `paiement`), rien n'est ajouté à `document_emis`.
- **S10V1-E10 — au suivi, l'état de paiement remplace « émis » pour une facture.** Le filtre d'état
  gagne `non_payee`, `payee_en_partie`, `payee` ; une facture sans attendu calculé reste « émise »
  (le test 7.2 qui l'attend est inchangé). La vue du suivi gagne `reste_du` (montant mis en forme par
  la règle du compte).
- **S10V1-E11 — à l'accueil, les factures à encaisser sont une section à part.** La story dit
  « parmi ce qui attend une action » ; la liste existante s'intitule « Devis qui attendent une
  réponse » (golden `parcours-accueil-en-attente`) et ses lignes ouvrent la fiche d'un devis. Les
  factures non payées ou payées en partie viennent donc dans une section voisine, « Factures à
  encaisser » (`a_encaisser`, la plus ancienne d'abord, cinq au plus, avec le reste dû), montrée
  seulement quand il y en a : aucun golden existant ne bouge. Une ligne ouvre la fiche de la facture
  (le suivi lit l'identifiant de la facture dont le document est l'émission, `facture_id` ; au suivi
  aussi, une facture s'ouvre désormais comme un devis). À trancher par le PO : fondre les
  deux sections en une seule liste « Ce qui attend une action » (demande de recapturer le golden).
- **S10V1-E12 — « état envoyé par l'écran : refusé »** est tenu par le contrat : aucun champ d'état
  dans l'entrée d'un paiement, un champ inconnu est refusé (400) ; le parcours l'éprouve.
- **S10V1-E13 — R10 et N12.** L'effet d'un avoir partiel sur l'état (N12) reste à 6.5 ; la règle
  posée ici est celle que la réponse du PO à N12 peut changer.
- **S10V1-E32 — la réponse simulée de l'accueil suit le contrat.** Le golden du gabarit (`gabarit.mjs`, S0.7) photographie l'accueil avec une réponse simulée ; elle gagne `a_encaisser` et `a_encaisser_total` (vides), comme 7.1 et 7.4 l'avaient fait. Sans eux, l'accueil restait sur « Chargement… » et le golden existant passait au rouge : le golden n'est pas repris, la simulation est corrigée.
- **S10V1-E33 — À RELIRE PAR UN HUMAIN : le golden existant `parcours-facture-emise.png` change.**
  La fiche d'une facture émise gagne, sous ses gestes, la section des paiements reçus (6.7) et, pour
  une facture émise, celles du document et de la remise (6.11) : la vue photographiée par le
  parcours `transformer` (fin de la fiche) se décale et montre « Paiements reçus » ; 17,2 % de pixels
  changés (différence : `harness/parcours/sortie/parcours-facture-emise.diff.png`). Le golden n'est
  **pas** repris (jamais sans relecture humaine) : `ci.sh` reste rouge au gate `visuel` sur ce seul
  golden, tous les autres gates et parcours verts. À faire après relecture : reprendre ce golden
  (`DF_VISUAL_MODE=capture`, par l'humain), puis rejouer `ci.sh`.

## Story 7.3 — Voir les sommes en jeu (2026-11-20)

- **S10V1-E14 — page `/app/suivi/sommes/`, route `GET /api/v1/sommes-en-jeu`.** Calcul au domaine
  (`SommesEnJeu::de`) sur les documents du suivi : reste à encaisser = somme des restes dus des
  factures non payées ou payées en partie (un trop-perçu ne retranche rien) ; à part, total dû des
  devis envoyés sans réponse et non expirés (lu dans `montants.total_du` de l'instantané). La monnaie
  est celle du profil du compte, lue par le service dans le réglage gardé (jamais reçue de l'écran) ;
  un document dans une autre monnaie (pays changé depuis) n'est **pas converti** : il est laissé de
  côté, comme un document dont la somme n'est pas calculée (G7), et l'écran dit combien. Sans profil
  choisi : les sommes ne s'affichent pas (`null`), l'écran le dit.
- **S10V1-E15 — accès à la page.** Un lien « Voir les sommes en jeu » est dans la section « Factures
  à encaisser » de l'accueil (montrée seulement s'il y en a) ; ailleurs, la page s'ouvre par son
  adresse. Le placer dans la navigation ou sur le suivi déplacerait des goldens existants (à
  recapturer après relecture humaine).
- **S10V1-E16 — « droit sur l'encaissement (non compté) »** (classe @edge de 7.3) : le droit de 6.13
  est gardé à part du paiement et n'entre dans aucune somme ; éprouvé avec 6.13.

## Story 6.11 — Rendre une facture présentable, et la remettre par les mêmes voies qu'un devis (2026-11-20)

- **S10V1-E17 — À ARBITRER : le rendu de la facture n'est pas « dans le cœur homologable ».** La
  story le demande (« par le rendu du cœur homologable », identité stricte imprimé-instantané).
  Le faire mettrait le moteur de rendu (typst et ses polices) dans le cœur et dans son empreinte
  HOM1 : décision d'architecture irréversible (périmètre de l'homologation, taille du cœur), qui
  n'est pas celle de l'extracteur. Fabriqué : le rendu de la facture passe par le **même port**
  `RenduDocument` que le devis (adaptateurs, gabarit `facture.typ`), depuis l'instantané scellé par
  le cœur et lui seul, au bit près (testé). L'identité imprimé-instantané est tenue par les tests
  (montants de l'exemple officiel lus dans l'instantané et dans le PDF), pas par le cœur. Options
  pour l'arbitrage : (a) garder ainsi et amender la story ; (b) porter `donnees()` (le passage
  instantané vers données du gabarit, sans typst) dans le cœur, le moteur restant dehors ; (c) tout
  le rendu dans le cœur. Le cœur n'est pas touché par 6.11.
- **S10V1-E18 — mention de non-certification.** Imprimée seulement si l'instantané garde
  `avertissement_vu` (la facture a été émise « requis, non raccordé ») : l'intitulé et la mention
  sont ceux de P12 `mention_non_certification`, lus au profil **à la date d'émission** (une
  révision du profil après l'émission ne change donc le rendu que si elle porte une valeur datée
  d'avant : à revoir quand `valeurs_resolues` gardera les valeurs, pas seulement leurs métadonnées).
  Profil absent : la mention générique du produit, jamais rien. Elle vient du profil seul : un
  texte de ligne ne peut ni la retirer ni l'imiter (testé). Un devis n'en porte jamais.
- **S10V1-E19 — routes.** `GET /api/v1/factures/{id}/fichier`, `POST …/remise`, `GET …/remises`,
  par l'identifiant de la facture (pas celui du document émis) ; mêmes codes que pour le devis
  (409 avec la facture en ligne pour un brouillon). Les routes du devis répondent toujours 404 pour
  une facture (croisement S8 conservé). Le message de courriel reste le gabarit générique de 5.4
  (le type du document y est nommé).
- **S10V1-E20 — écran.** Les composants du devis (`DocumentDevis`, `RemiseDevis`) sont réutilisés
  sur la fiche d'une facture émise, sous les paiements, pour ne déplacer aucun golden existant. Le
  partage (5.3) vient avec eux.
- **S10V1-E21 — golden « par profil ».** Le golden est celui de la section du document sur la fiche
  (`facture-document`), sur le premier profil offert, comme 5.1 ; le PDF lui-même n'a pas de golden
  d'image (aucun moteur de comparaison de PDF dans le harnais) : il est tenu par les tests du rendu
  (montants, mention, au bit près). Un golden par profil attend un second profil livré.
- **S10V1-E22 — `[RÉEL : ATTEND R10]`.** Fabriqué pour la démonstration ; ce qui attend R10 : les
  textes de l'intitulé et de la mention (« à valider (R1) » au profil), et l'impression du net à
  payer (P7 non renseigné : non imprimé).
- **S10V1-E30 — la marque du service non raccordé, sans le mot du pays.** La mention imprimée est
  celle du profil (P12 `mention_non_certification`, lue à la date d'émission) ; le service n'écrit
  jamais lui-même le mot du pays (FIS1, TI1). Quand un profil ne la nomme pas, le texte du produit
  est « Service non raccordé au dispositif du pays » (aucun terme de pays). La clé du gabarit se
  nomme `non_raccorde`.

## Story 6.13 — Le droit sur l'encaissement né d'un paiement (2026-11-20)

- **S10V1-E23 — calcul au cœur, gardé par l'adaptateur.** `coeur::paiement::droits_sur_encaissement`
  (cœur 0.5.0, JOURNAL complété) ; le droit est calculé à l'enregistrement du paiement, avec les
  valeurs du profil **à la date du paiement**, et gardé avec lui (table `droit_encaissement`,
  migration 1001, ajout seul, valeurs qui ont servi en texte canonique). Il n'entre dans aucun total
  (ni la facture, ni le reçu, ni l'état de paiement, ni les sommes en jeu de 7.3 : E16 tenu).
- **S10V1-E24 — ce que le cœur sait lire.** Un droit naît seulement si le profil écrit : le moyen
  qui le déclenche (`condition.moyen_de_paiement`), un montant fixe (`montant_fixe`, en unités de la
  monnaie) et, s'il y en a une, la dispense sous un total toutes taxes. Un droit en taux ou à
  assiette (le profil d'essai du calcul en porte un) n'est pas calculé : aucun droit (G7), à
  étendre quand un profil réel en portera un. Le seuil se compare au total toutes taxes de
  l'instantané ; total inconnu : aucun droit.
- **S10V1-E25 — À ARBITRER (R4) : plusieurs paiements.** La règle appliquée est celle du profil :
  un droit `par = "facture"` ne naît qu'une fois sur la facture ; la règle d'attente
  (`P9 plusieurs_paiements`, défaut du socle « un seul … par facture », ADR-016 point 10) est
  gardée et **nommée à l'écran** avec le droit (sa clé lue comme un texte, le profil ne portant pas
  de libellé). Deux paiements notés au même instant peuvent chacun faire naître le droit (aucun
  verrou sur la facture) : à trancher si la règle devient « par facture » en production.
- **S10V1-E26 — contre-passation.** Le droit d'un paiement contre-passé est **annulé avec lui** :
  rien n'est effacé, l'écran le dit (« annulé avec le paiement ») ; il ne compte plus parmi les
  droits nés, un paiement suivant peut donc le faire renaître.
- **S10V1-E27 — rejeu.** Un paiement rejoué (même identifiant) rend le paiement déjà écrit sans
  relire ses droits dans la réponse de l'ajout ; la lecture qui suit (réponse 201 complète) les
  porte.
- **S10V1-E28 — `[RÉEL : ATTEND R10]`.** Fabriqué pour la démonstration ; ce qui attend R10 : la
  règle définitive pour plusieurs paiements (compl. 3.2, non renseignée), la monnaie électronique
  (P9 `monnaie_electronique`, non renseignée : aucun droit calculé, aucun moyen ne la nomme).
- **S10V1-E29 — « droit envoyé par l'écran : ignoré » (classe @negative).** Plus strict que la
  story : la saisie d'un paiement refuse tout champ inconnu, un droit envoyé par l'écran est donc
  **refusé (400)**, pas ignoré ; rien n'est noté. Éprouvé par le contrat et le parcours.

- **S10V1-E34 — le socle relu après la vague.** Deux tests de harnais tombaient : S0.8 (toute route
  GET se nomme `…_lire`, `…_lister` ou `…_obtenir`) : les opérations `sommes_en_jeu` et
  `factures_paiements` deviennent `sommes_en_jeu_lire` et `factures_paiements_lister` (contrat et
  client régénérés ; chemins inchangés) ; S0.19 cherchait trois tables en ajout seul **contiguës**
  dans la liste triée, que `droit_encaissement` sépare désormais : il vérifie maintenant chacune des
  trois, quel que soit l'ordre (même intention, plus de dépendance au tri).

## Risques de conflit avec `foyer/charge` (à lire au rapprochement)

Fichiers que cette voie modifie et que la voie de charge touche aussi, ou peut toucher :

- **`http/src/*`** — `catalogue.rs` (trois routes `factures_*` du document et de la remise, routes
  des paiements et des sommes en jeu), `openapi.rs` (chemins), `remise.rs` (champ `remises` rendu
  `pub(crate)`), `suivi.rs` (sommes en jeu), `devis/factures.rs` et `devis/factures/emission.rs`
  (`conflit_facture` rendu `pub(super)`), nouveaux `devis/factures/paiements.rs` et
  `devis/factures/remise.rs`. Ajouts en fin de listes : conflit textuel probable, sémantique non.
- **adaptateurs d'identité** — non touchés par cette voie ; `adaptateurs/src/lib.rs` gagne le
  module `paiements` (ligne de déclaration seule).
- **configuration** — aucune clé nouvelle ; aucun fichier de configuration modifié.
- **`AGENTS.md`** — liste G2E (`paiement`, `droit_encaissement`) et phrase du gate `integration`
  (6.6, 6.7, 7.3, 6.11, 6.13) : à fusionner ligne à ligne.
- **`docs/pilotage/README.md`** — non modifié par cette voie (l'index des écarts gagnera la ligne de
  ce fichier au rapprochement).
- Généré : `openapi/api.json`, `frontend/src/genere/api.ts` — ne jamais fusionner à la main :
  régénérer (`run-contract.sh --regenerer`) après la fusion. Migrations 1000, 1001 et 1002 : plage propre à
  la voie, aucun conflit de numéro attendu.
