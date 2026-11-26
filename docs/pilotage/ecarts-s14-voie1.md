# Écarts de fabrication — vague V14, voie 1 (story 6.9)

*Tenu par le rôle `extracteur-couche` de la voie 1 (arbre `devis-factures-w1`, branche
`foyer/s14-voie1`, partie de `c9e1687`). Même règle que `ecarts-fabrication.md` : un écart entre la
conception, le plan et ce qui est fabriqué s'écrit ici, daté (2026-11-23), avec ce qu'il coûte et
qui peut le renverser ; les documents de conception et les ADR ne sont pas modifiés. Numérotation
propre à la voie et à la vague (`S14V1-E…`).*

## À arbitrer par un humain

<!-- arbitrages:debut -->
- **S14V1-E1 — `[RÉEL : ATTEND R8]` : la facture d'acompte est fabriquée, pas à montrer à de vrais
  utilisateurs.** La story le dit : tant que R8 (réponse du comptable) est ouverte, la facture du
  devis ne montre pas les acomptes déduits. Fabriqué : rien n'est déduit, l'écran prévient. **Rien
  dans le code ne retient la story derrière un drapeau** : le type est proposé dès que le profil
  l'offre (P7 `types_offerts`), et le profil livré l'offre. La retenir en ligne se fait donc soit en
  ne livrant pas cette branche avant R8, soit en retirant `facture_acompte` de `types_offerts` du
  profil livré (une ligne ; le type n'est alors proposé nulle part et la création est refusée).
  **À décider** par le PO avant toute livraison. Réversible : la story est seule dans son lot.
- **S14V1-E2 — un brouillon de facture d'acompte naît sans ligne.** La story dit « rien n'est déduit
  par calcul » pour la facture finale ; elle ne dit pas ce que porte l'acompte à sa naissance.
  Fabriqué : depuis un devis accepté, le brouillon reprend le **client**, les notes et les
  conditions du devis, **aucune ligne** ; le professionnel écrit lui-même ce qu'il demande (libellé,
  somme). Aucun pourcentage, aucune part du devis n'est calculée par le service. Raison : aucun
  taux d'acompte n'est au profil, et en proposer un serait une valeur de pays ou d'usage dans le
  code. Renversable (reprendre les lignes du devis, ou proposer un pourcentage saisi) : un champ et
  un calcul de plus, à décider avec le comptable.
- **S14V1-E3 — l'avertissement de la facture du devis ne compte que les acomptes émis.** Un acompte
  resté en brouillon est nommé parmi « les factures du même devis », mais ne déclenche pas
  l'avertissement « rien n'est déduit » (il ne demande encore rien au client). Un acompte émis puis
  **annulé par un avoir total** le déclenche toujours : le service ne calcule pas ce qui reste d'un
  acompte. Le texte de l'avertissement est un texte du produit (`domaine/src/acompte.rs`), sans
  valeur de pays ; il est montré tant que le profil ne renseigne pas la mention propre à la facture
  d'acompte (P7 `mentions`, id `facture_acompte`, aujourd'hui « non renseigné »). Renversable.
- **S14V1-E4 — plus d'acompte une fois le devis transformé en facture.** La story n'ordonne pas les
  deux gestes. Fabriqué : un acompte se demande sur un devis **accepté** ; après sa transformation
  (état « transformé »), la demande est refusée (`acompte_refuse`, 422). Un acompte de plus se
  prépare alors « sans devis ». Raison : un acompte né après la facture finale n'a plus de sens de
  « part demandée avant ». Renversable (une condition en base et dans le domaine).
- **S14V1-E5 — le titre imprimé reste « Facture d'acompte », même là où le profil donne un intitulé
  de non-certification.** P12 `mention_non_certification` du profil livré porte un intitulé
  (« Facture ») que la facture prend. L'appliquer à l'acompte effacerait son type du document.
  Fabriqué : la **mention** de non-certification est imprimée comme sur une facture (impossible à
  retirer : essai du rendu, parcours), l'**intitulé** reste celui du type. **À décider** (comptable,
  R10) : garder, ou imprimer l'intitulé du profil et dire le type ailleurs.
- **S14V1-E6 — défaire la migration 1400 est refusé tant qu'il existe une facture d'acompte.** La
  réversion retire la colonne du type ; avec des acomptes en base, ils deviendraient des factures
  ordinaires et un devis pourrait porter deux « factures finales ». Fabriqué : la réversion
  **échoue** (message nommé) s'il existe une ligne de type `facture_acompte` ; jouée réellement
  (refus, code 1, sur une base avec acomptes ; réversion puis remontée, code 0, sur une base
  neuve). Sur de vraies données, retirer la story demande donc d'abord une décision sur ces
  documents (point irréversible : arbitrage humain).
- **S14V1-E7 — le lien de la facture d'acompte vers son devis part à la fermeture du compte**, comme
  celui de toute facture (1.6, 1.7 : le brouillon-source est effacé, le document émis reste). Le
  document émis garde son type. Aucune table neuve : rien à ajouter au registre de
  `domaine/src/violation.rs`, à `EFFACEES`/`GARDEES`, ni aux tables globales ; la copie (1.5) porte
  le type de chaque brouillon (`openapi/copie.schema.json` régénéré), l'export (7.5) nomme
  `facture-acompte`, l'extraction (8.2) et l'effacement (1.7) prennent le document sans changement
  (essai d'intégration `acompte`, quatrième essai, deux modes).
<!-- arbitrages:fin -->

## Fabrication

- **S14V1-E10 — le gabarit de la facture d'acompte n'est pas « dans le cœur ».** La story écrit
  « gabarit de la facture d'acompte dans le cœur ». Les gabarits des documents vivent dans
  `adaptateurs/gabarits/` depuis 5.1 (le cœur n'en porte aucun). Fabriqué : la facture d'acompte
  **réutilise le gabarit de la facture** (`adaptateurs/src/rendu.rs`, table `GABARITS`) ; son titre
  vient du type, ses mentions du profil. Aucun fichier de gabarit neuf, aucune mention de pays.
  **Le cœur ne change pas** (`coeur/`, `coeur-adaptateurs/` intouchés, empreinte inchangée).
- **S14V1-E11 — un essai existant du rendu a été mis à jour.** `negative_instantane_ou_type`
  (`adaptateurs/src/rendu/tests.rs`) attendait qu'un document `facture_acompte` n'ait pas de
  gabarit, « sa story (6.9) » ; c'est cette story. Il vérifie désormais deux types que le service
  ne connaît pas (`inconnu`, `facture_de_solde`).
- **S14V1-E12 — adresse des routes.** `POST /api/v1/acomptes` (demander) et
  `GET /api/v1/acomptes/offre` (le type est-il proposé), plutôt que sous `/api/v1/factures/…`, où
  `acompte` aurait été pris pour un identifiant. Une fois née, la facture d'acompte se lit, s'écrit,
  s'émet, s'encaisse, se corrige et se consulte par les routes des factures, inchangées. Les vues
  d'une facture gagnent `type_document`, `acomptes`, `finale`, `avertissement_acomptes` ; la liste
  gagne `type_document`. Contrat et client **régénérés** par le gate, jamais édités.
  L'opération de lecture s'appelle `acomptes_offre_lire` : nommée d'abord `acomptes_offre`, elle a
  été refusée à la barrière par le gate `socle` (S0.8 : toute route GET du catalogue se nomme
  lire, lister ou obtenir) ; renommée, contrat régénéré.
- **S14V1-E13 — le type et le devis d'origine d'une facture sont immuables en base** (déclencheur de
  la migration 1400) : aucune route ne les écrit après la création, et un champ `type_document`
  envoyé par l'écran est refusé (400, parcours). Le refus « type non offert » est rendu dès la
  création (`acompte_non_offert`, 422), pas seulement à l'émission.
- **S14V1-E14 — la suite de numérotation est celle du type** : l'émission lit le type en base (plus
  une constante « facture »), puis le préfixe et la suite de ce type au profil et au réglage (P8).
  Les factures ordinaires passent par le même chemin, type `facture` : comportement inchangé
  (gates `tests`, `integration`, `contrat`).
- **S14V1-E15 — « type demandé sur la fixture France » : prouvé sous l'écran, pas à l'écran.** Le
  catalogue servi ne porte que le profil livré ; la fixture France n'est lue que par les essais.
  Le refus sur un profil qui n'offre pas le type est prouvé à l'étage de l'application
  (`application/src/acompte.rs`, `application/tests/acompte.rs`, sur la fixture France) et de
  l'adaptateur. À l'écran, le parcours prouve le cas voisin : un compte **sans pays choisi** ne se
  voit rien proposer et sa demande est refusée (`acompte_non_offert`).
- **S14V1-E16 — rouge avant vert : une exception dite.** Vus rouges puis verts : domaine (101),
  application (101), essai d'intégration de l'adaptateur (101, deux modes), rendu (101), copie
  (101), contrat (1), parcours à l'écran (1, joué sur les écrans non reconstruits).
  `application/tests/acompte.rs` (quatre essais sur le profil livré et la fixture France) a été
  écrit **après** le code de l'application : il n'a été vu rouge que pour deux fautes de l'essai
  lui-même (syntaxe, code de pays fictif), pas pour l'absence du code. Le contrôle FIS1 de `verify` a
  refusé un essai du domaine qui nommait un terme fiscal pour vérifier son absence : l'essai ne le
  nomme plus (FIS1 fait ce contrôle). Aucun essai de harnais
  `harness/tests/s6-9.sh` : la story n'ajoute aucun contrôle au harnais (FIS1 et TI1 existent et
  lisent les fichiers neufs).
- **S14V1-E17 — goldens.** Trois neufs, tous du parcours `acompte` : `parcours-acompte-emis.png`
  (haut de la fiche de l'acompte émis : type, trace du devis, ligne, montants),
  `parcours-acompte-document.png` (le bloc « Document à remettre » après l'obtention du fichier
  `facture-acompte-<référence>.pdf` : l'équivalent du golden `facture-document` de 6.11),
  `parcours-acompte-finale.png` (facture du devis : factures du même devis et avertissement ;
  références masquées). Le fichier PDF lui-même n'a pas d'image de référence, comme en 6.11 : il
  est comparé au bit près à celui du service (parcours) et rendu deux fois aux mêmes octets (essai
  du rendu). **Aucun golden existant n'est recapturé** : le gate `visuel` entier, joué en
  comparaison, les rend tous identiques.
- **S14V1-E18 — un essai d'intégration de 8.2 était instable ; corrigé, hors de la story.** À la
  barrière, `integration` a été vu rouge (101) sur
  `extraction_deux_traces_document_echu_reinscrit_et_apres_effacement`
  (`adaptateurs/tests/fermeture.rs`) : deux traces écrites dans la même seconde étaient attendues
  dans l'ordre de leur écriture, alors que la lecture les range par instant (à la seconde) puis par
  identifiant tiré au hasard. L'essai compare désormais l'ensemble. Seul l'essai change ; le code
  de 8.2 est intact. À savoir : si l'ordre d'écriture de deux traces de la même seconde compte un
  jour, l'instant de `trace_extraction` devra être plus fin (une migration).
- **S14V1-E19 — ce qui ne se prouve qu'en ligne n'est pas prouvé** : rien n'a été déployé ni poussé ;
  aucun vrai client n'a ouvert un lien ; `repeter-deploiement.sh` est la seule preuve de la
  migration 1400 sur une cible (répétition locale).

## Pilotage

- **S14V1-E20 — `PROJET.md` n'est pas touché**, rien n'est poussé, la vitrine n'est pas refilmée :
  seul le film du parcours `acompte` est ajouté (`harness/demo/vitrine/videos/acompte.webm`, son
  récit, et son entrée dans `harness/demo/vitrine/index.html`).
