# Écarts de fabrication — vague V12, voie 1 (stories 5.7, 1.6, 1.7)

*Tenu par le rôle `extracteur-couche` de la voie 1 (arbre `devis-factures-w1`, branche
`foyer/s12-voie1`, partie de `f7477a0`, cœur 0.6.0 au départ). Même règle que
`ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui est fabriqué s'écrit ici,
daté, avec ce qu'il coûte et qui peut le renverser ; les documents de conception et les ADR ne sont
pas modifiés. Numérotation propre à la voie et à la vague (`S12V1-E…` ; le fichier
`ecarts-s12-voie1.md` est celui d'une vague précédente, il n'est pas touché).*

## À arbitrer par un humain

<!-- arbitrages:debut -->
- **S12V1-E31 (plus bas) — allumer la tâche d'effacement sur une instance qui porte de vraies
  données** reste un arbitrage humain (point irréversible) : la story 1.7 la livre **éteinte**.
- **S12V1-E32 (plus bas) — durée du profil allongée : l'échéance plus tardive est écrite, et le
  document attend le passage suivant, même si la nouvelle échéance est déjà passée.** Lecture à la
  lettre de l'ADR-017, point 5 ; renversable d'une ligne.
- **S12V1-E19 (plus bas) — règle des échéances : la question R19 reste au comptable et au juriste**
  (point de départ, durée la plus longue, aucun effacement sans durée renseignée).
- **S12V1-E3 — code du 404 d'un lien de consultation : `introuvable`, pas `lien_invalide`.**
  L'ADR-019 (point 4) et la story 5.7 écrivent « même 404 (code stable `lien_invalide`) ». Le lien
  d'acceptation livré par 5.5 répond `introuvable` (l'enveloppe commune des ressources absentes), et
  la page du lien est la même pour les deux usages. Fabriqué : **le comportement de 5.5 est gardé**,
  les routes de 5.7 répondent `{"code":"introuvable", …}`, octet pour octet la réponse d'une
  ressource absente (prouvé par le gate `contrat`). Ce qui compte pour la garantie (une seule
  réponse pour un lien inconnu, faux, retiré, remplacé, périmé) est tenu. À décider : garder
  `introuvable` (et corriger l'ADR), ou passer **les deux** usages à `lien_invalide` (un changement
  du contrat de 5.5, une ligne par route).
- **S12V1-E4 — durée du lien (R20) : 30 jours, défaut appliqué.** Réglable par
  `DF_LIEN_CONSULTATION_DUREE_J` (1 à 3660). La question R20 reste au PO.
<!-- arbitrages:fin -->

## Pilotage

- **S12V1-E0 — `PROJET.md` n'est pas touché.** Consigne du pilote : position, gates, mesures et
  durées sont dans le rapport de la voie.
- **S12V1-E1 — le cœur ne change pas : 0.6.0, HOM1
  `4189fb02b3123cc1d03cd8c0cf6a5cb65e4a1ec866921cfdf967e620fb39950c`.** Aucune des stories de la
  voie ne touche `coeur/` ni `coeur-adaptateurs/` ; l'arithmétique des dates (ajouter des jours, des
  mois) vit dans `domaine/src/calendrier.rs`, en bibliothèque standard seule.
- **S12V1-E2 — le rouge n'a pas été observé à part.** Tests et code de chaque couche ont été écrits
  dans le même tour, puis joués ensemble : le premier passage du gate a tenu lieu de rouge là où il
  a échoué (un interblocage dans un faux monde de test, deux termes refusés par TI1), pas ailleurs.

## Story 5.7 — Le client consulte et télécharge sa facture par un lien (2026-11-23)

- **S12V1-E5 — routes et formes, choisies ici (l'ADR ne les nomme pas).** Côté professionnel, sous
  la facture : `POST /api/v1/factures/{id}/lien` (corps `{avoir}` facultatif : le lien de l'un de
  ses avoirs), `DELETE /api/v1/factures/{id}/lien` (`?avoir=`), `GET /api/v1/factures/{id}/liens`
  (les liens en cours de la facture et de ses avoirs : date de création, dernier jour, périmé ou
  non ; jamais le jeton, que le service ne garde pas). Sans compte :
  `POST /api/v1/public/document/consulter` et `POST /api/v1/public/document/fichier`, le jeton dans
  le corps. L'avoir n'a pas de fiche à lui : ses liens se demandent depuis la fiche de sa facture.
- **S12V1-E6 — le fragment porte une marque : `/app/lien/#document-<jeton>`.** La page du lien est
  la même que celle du devis (5.5, `#<jeton>`) ; la marque `document-` dit à la page quel îlot
  monter, sans appel d'essai aux deux routes (qui dirait à un observateur lequel des deux usages
  existe). Un jeton de devis ouvert avec la marque, ou l'inverse, répond « introuvable ».
- **S12V1-E7 — `trace_remise` et `lien_document` : contraintes élargies, par la migration 1200.**
  `lien_document` : l'usage admet `consultation` ; colonnes `valable_jusqu_au` (obligatoire pour une
  consultation, interdite pour une acceptation), `fichiers_compte`, `fichiers_depuis`.
  `trace_remise` (en ajout seul) : la voie admet `lien` ; `courriel_id` devient facultatif (présent
  si et seulement si la voie est `courriel`) ; le destinataire est vide si et seulement si la voie
  est `lien`. **Aucun déclencheur d'ajout seul n'est touché** (G2E vert) et aucune ligne existante
  n'est modifiée. Le retour (`down`) efface les liens de consultation (table effaçable) et laisse
  les lignes de voie `lien` de `trace_remise` (ajout seul) : les contraintes d'origine y sont
  rétablies `NOT VALID`, elles valent pour toute ligne nouvelle.
- **S12V1-E8 — la copie des données (1.5) dit la voie `lien`.** La description de `CopieRemise`
  change (voie `courriel` ou `lien`, destinataire vide pour un lien) : `openapi/copie.schema.json`
  est régénéré. Le format de la copie ne change pas (aucun champ ajouté ni retiré) ; sa version
  n'est pas montée.
- **S12V1-E9 — la vue du client est tirée des données du gabarit du fichier.** La route
  « consulter » ne rend pas l'instantané (il porte des identifiants) : elle rend une liste fermée de
  champs, pris des données que le rendu de 5.1 et 6.11 donne à son gabarit
  (`adaptateurs::rendu::donnees`) : textes déjà mis en forme, montants avec leur monnaie, dates à la
  française. Une seule source pour la page et pour le fichier ; le profil est résolu à la date
  d'émission que l'instantané porte : une révision du profil ne change donc pas la page, comme elle
  ne change pas le fichier. Le cas `@edge` « lien ouvert après une révision du profil » **n'a pas de
  test propre à 5.7** : il tient par construction, et par la relecture d'un document après révision
  que S0.19 prouve déjà (`adaptateurs/tests/emission.rs`, `colonne_client_et_relecture_apres_revision`).
- **S12V1-E10 — un fichier est compté avant d'être fabriqué.** Le compteur s'incrémente dans la
  transaction qui le vérifie (ligne verrouillée), **avant** le rendu : un fichier refusé pour sa
  taille (422) ou un rendu en panne (503) compte quand même. Raison : c'est le rendu qu'on borne, et
  compter après ouvrirait la borne à des demandes simultanées.
- **S12V1-E11 — états non imprimables : prouvés sans profil raccordé.** Aucun profil livré n'est
  raccordé (les états « en attente de certification » et « refusé par le dispositif » ne sont
  produits par aucun parcours). Le refus est prouvé au domaine et à l'application (faux monde), et à
  l'adaptateur par des documents posés directement dans la base d'essai ; pas par les écrans.
- **S12V1-E12 — limite par adresse réseau des routes ouvertes : toujours non construite.** L'ADR-019
  (point 4) y renvoie « en second rideau ». Écart hérité (V1-E23, E51 : elle dépend du frontal de la
  cible). Les routes de 5.7 ont le même frein que celles de 5.5 (réponse retardée sur un 404) et
  rien de plus ; un jeton de 32 octets ne se devine pas.
- **S12V1-E13 — le lien d'une facture d'acompte n'est pas éprouvé** (le type n'existe pas avant 6.9 :
  « Hors de la story »). Le domaine l'admet déjà.
- **S12V1-E14 — deux réglages d'environnement de plus**, documentés dans `AGENTS.md` et
  `.env.example` : `DF_LIEN_CONSULTATION_DUREE_J` (30) et `DF_LIEN_CONSULTATION_FICHIERS_PAR_JOUR`
  (20). Une valeur illisible garde le défaut (elle ne fait pas refuser le démarrage, à la différence
  des réglages de l'identité, E68) : choix de simplicité, renversable.
- **S12V1-E15 — la date du jour des liens est en temps universel, pas au fuseau du profil (P14).**
  `valable_jusqu_au` et « le lien vaut-il encore » comparent à `adaptateurs::profils::date_du_jour()`,
  comme le fait déjà l'échéance d'un devis : au plus l'écart du fuseau (un lien peut valoir quelques
  heures de plus ou de moins autour de minuit). Renversable en lisant le fuseau du profil du document.

## Story 1.6 — Fermer son compte (2026-11-23)

- **S12V1-E16 — routes, choisies ici.** `GET /api/v1/compte/fermeture` (ce que la fermeture ferait :
  nombre de documents émis, durée de conservation du pays aujourd'hui ; rien n'est écrit) et
  `POST /api/v1/compte/fermeture` (corps `{mot_de_passe}` ; 204, cookies effacés). Un mot de passe
  faux compte comme un échec de connexion (même verrou que 1.3) et ne change rien.
- **S12V1-E17 — une seule transaction, en accès de plateforme énuméré, le compte posé.** La
  fermeture touche des tables globales (`compte`, `session`, `jeton_lien`, `lien_document`) et les
  tables du compte : elle s'ouvre par `AccesPlateforme::FermetureCompte` (motif neuf, sa raison
  écrite), puis pose `df.compte` — les politiques forcées ne montrent que les lignes de ce compte —
  **sans prendre le rôle du propriétaire** (il n'a pas le droit d'effacer). Aucune politique, aucun
  déclencheur n'est modifié ; aucune migration n'est ajoutée par 1.6. Tout ou rien : une panne au
  milieu défait tout (prouvé à l'adaptateur par un document au fuseau illisible).
- **S12V1-E18 — les tables, tirées du catalogue de la base, pas de la liste de l'ADR-017.** L'ADR
  (point 3) énumère l'ordre d'effacement d'après le schéma de son jour. Fabriqué : deux listes
  fermées dans `adaptateurs/src/fermeture.rs` — `EFFACEES` (lignes de brouillons, brouillons,
  lignes de devis, devis, identifiants légaux, clients, prestations, logo, numérotation,
  avertissements présentés, entreprise, courriels sortants, compteurs de numéros, liens de
  documents, sessions, jetons de lien) et `GARDEES` (documents émis, certifications, paiements,
  droits d'encaissement, traces de remise, réponses aux devis, images des documents, images émises,
  échéances) — et un test d'intégration qui lit `information_schema` : **toute table qui porte
  `compte_id` doit être dans l'une des deux**, sinon le gate est rouge. Hors de la liste de l'ADR, parce que le schéma a grandi depuis :
  `logo_entreprise`, `numerotation`, `avertissement_presente`, `prestation`, `lien_document`
  (effacées) et `droit_encaissement` (gardée : en ajout seul, elle suit son paiement).
- **S12V1-E19 — échéances : ce qui a été retenu.** Durée = la plus longue de la durée figée à
  l'émission et de celle du profil au jour de la fermeture (jour lu au fuseau du document) ; si
  l'une des deux est « non renseignée », **aucune échéance** : le document ne s'effacera jamais.
  Point de départ = la plus tardive de la date d'émission, de la date du dernier paiement
  (`date_paiement`, R19) et de la date d'émission du dernier document qui le cite ; **non propagé**
  au-delà d'un rang (un devis cité par une facture citée par un avoir : le devis part de la
  facture, pas de l'avoir). Un profil qui ne serait plus au catalogue : pas d'échéance. Un fuseau de
  document illisible : la fermeture est annulée. Un compte sans document émis : sa ligne `compte`
  est effacée aussi ; sinon elle reste, à l'état « fermé », l'adresse déplacée dans
  `adresse_de_contact` (jamais servie par une route ; champ ajouté aux champs interdits du gate
  `contrat`), mot de passe effacé.
- **S12V1-E21 — l'écran.** « Fermer mon compte » est la dernière section de « Mon compte », après
  « Mes données » (à laquelle elle renvoie par une ancre : la copie ne se déclenche pas d'ici).
  Fermé, l'écran efface ce que le téléphone gardait du compte (4.10) et rend à la connexion, qui dit
  « Votre compte est fermé » (fragment `#compte-ferme` : la page de connexion ne demande rien au
  service pour le dire). Le golden de l'annonce montre la durée du profil livré (« 10 ans ») : elle
  vient du profil, pas du code ; une révision de P11 fera reprendre ce golden.
- **S12V1-E25 — « Fermer mon compte » se voit aussi sans réseau.** « Mon compte » sert hors réseau
  (4.10) ; la section y est montrée (son texte d'introduction ne vient pas du service). Sans réseau,
  le geste répond « réseau indisponible » et rien d'autre : fermer un compte demande le service.
  Choix de simplicité ; la masquer hors réseau est une ligne.
- **S12V1-E26 — golden repris : `parcours-copie-prete.png`.** « Mes données » n'est plus la dernière
  section de « Mon compte » : la capture, prise en bas de page, montre désormais « Fermer mon
  compte » sous la copie. Diff relu : même contenu de « Mes données », décalé ; rien d'autre.
- **S12V1-E22 — la barre du bas couvre la fin d'une page longue à 360 px (constat, non corrigé).**
  Quand « Mon compte » passe sur deux lignes, la barre fixe est plus haute que la marge basse du
  socle (`--barre`) : le dernier élément d'une page peut passer dessous. Contourné dans la seule
  section de 1.6 (refus affiché sous le champ, marge basse de la section) ; le socle n'est pas
  touché (il ferait reprendre tous les goldens).
- **S12V1-E23 — correctif de 5.7 après le premier passage du socle.** S0.13 refuse qu'un schéma du
  contrat porte un champ `destinataire` : la vue du document par lien nommait ainsi l'identité du
  client ; renommé `client_identite` (commit `99128fa`).
- **S12V1-E27 — « mot de passe oublié » d'un compte fermé : prouvé par le parcours et par
  construction.** Le parcours compare la réponse du service pour l'adresse du compte fermé et pour
  une adresse inconnue (identiques) ; qu'aucun message ne parte tient à ce que l'adresse a quitté
  la colonne lue par la recherche (`par_adresse` ne rend rien : prouvé à l'adaptateur). Pas de test
  qui regarde la file des courriels après cette demande.
- **S12V1-E28 — correctif de 1.6 après un premier passage de la chaîne.** S0.8 veut que
  l'identifiant d'opération de toute route GET finisse par `lire`, `lister` ou `obtenir` : l'aperçu
  s'appelait `compte_fermeture_apercevoir`, renommé `compte_fermeture_lire` (la route ne change pas).
- **S12V1-E24 — réinscription de la même adresse : prouvée à l'adaptateur, pas par les écrans.** Le
  compte neuf est vide et ne voit rien des documents conservés (`adaptateurs/tests/fermeture.rs`) ;
  le parcours du banc s'arrête à la connexion refusée.

## Story 1.7 — Les documents d'un compte fermé s'effacent à leur échéance (2026-11-23)

Fabriquée après l'arbitrage **S12V1-E20, tranché par Gilles Maury le 2026-11-23 : modalité (a),
effacer à l'échéance** (ADR-017, amendement du 2026-11-23 ; `docs/conception/06-complement-effacement.md`,
§ 5). Le constat d'origine, gardé pour mémoire :

<details><summary>S12V1-E20, tel qu'il était posé avant l'arbitrage</summary>

- **S12V1-E20 — la story 1.7 (effacement à l'échéance) n'est pas fabriquée : la base, telle qu'elle
  est, ne laisse pas effacer un document dont un paiement porte un droit d'encaissement.** La table
  `droit_encaissement` (migration 1001, story 6.13) porte le déclencheur d'ajout seul en variante
  « rattachée », mais **n'a pas de colonne `document_id`** : le déclencheur n'y trouve aucune
  échéance et refuse toute suppression, pour toujours ; la ligne tient son paiement (clé étrangère
  en `RESTRICT`), qui tient son document. **Prouvé** sur PostgreSQL, dans les deux modes
  (`adaptateurs/tests/fermeture.rs`, `apres_l_echeance_ce_que_la_base_laisse_effacer`) : compte
  fermé, échéance passée par des données antidatées, un document sans droit s'efface dans l'ordre
  de l'ADR-017 (paiement, document, échéance) ; le droit d'encaissement, son paiement et son
  document ne s'effacent pas. L'ordre d'effacement de l'ADR-017 (point 6) et de la story ne nomme
  pas cette table, et la story dit « 1.7 n'écrit aucun déclencheur » ; le contrôle G2E interdit de
  remplacer `ajout_seul()`. Aucune tâche d'effacement, aucun réglage, aucune table
  `journal_effacement` n'existe dans la branche : **rien ne peut effacer un document émis**
  (`git grep -n "EffacerAEcheance\|journal_effacement" -- '*.rs' '*.sql' '*.sh'` ne rend rien). À
  décider, avant de fabriquer 1.7 : (a) une migration nommée qui donne à `droit_encaissement` une
  variante de déclencheur suivant son paiement (elle touche `ajout_seul()` : G2E à amender en
  connaissance de cause) ; (b) une colonne `document_id` ajoutée à `droit_encaissement`, écrite
  par l'enregistrement des paiements (6.13 ; les lignes déjà écrites, sans valeur, ne s'effaceraient
  jamais : sans conséquence tant qu'aucune instance ne porte de vraies données) ; (c) admettre
  qu'un document payé avec droit d'encaissement ne s'efface jamais. Les échéances, elles, sont
  écrites à chaque fermeture (1.6) : rien n'est perdu à attendre.
  **Pourquoi (b) n'a pas été fabriquée ici**, alors qu'elle ne touche aucun déclencheur : elle
  change le schéma et l'adaptateur des paiements (story 6.13, hors des stories de cette voie),
  elle laisse à jamais ineffaçables les lignes déjà écrites, et choisir entre (a), (b) et (c) est
  une décision de conception sur un point irréversible, pas un choix de fabrication.

</details>

- **S12V1-E29 — la règle d'ajout seul est amendée, par une migration nommée ; ce qui a changé dans
  le contrôle G2E.** La story dit « 1.7 n'écrit aucun déclencheur » ; l'amendement de l'ADR
  prévaut. **Aucun déclencheur n'est retiré, désactivé ni reposé** : la migration
  `1201_amender_ajout_seul_droit_encaissement` remplace la fonction commune `ajout_seul()` par le
  même texte, à **deux ajouts** près, écrits en trois endroits (la différence entre sa montée et sa
  réversion tient en sept lignes) : la variante `'journal'` (points 1 et 2 ci-après) et le document
  d'un droit lu par son paiement (point 3). Dans l'ordre du texte : (1) la liste des variantes reçoit `'journal'` ; (2) pour cette variante, toute
  suppression est refusée, **avant** la lecture de `compte` (le journal survit au compte) ;
  (3) dans la branche « rattachée », si la table est `droit_encaissement`, le document se lit par
  le paiement de la ligne (`paiement.id = paiement_id`, même compte) au lieu de `document_id`.
  Paiement introuvable ou invisible : aucun document, donc aucune échéance, donc refus. Les
  conditions de suppression elles-mêmes (compte « fermé », plus tardive des échéances strictement
  antérieure à `CURRENT_DATE`) **ne sont pas touchées** ; modification et vidage restent refusés
  toujours. **Les lignes déjà écrites deviennent effaçables sans être réécrites** (c'est ce qui
  distingue (a) de (b)) : prouvé, les droits des essais sont écrits **avant** la fermeture, par le
  chemin d'avant. La réversion (`.down.sql`) rend le texte de 0300 à l'identique.
  **Le contrôle (`harness/ajout-seul.py`) admettait une seule forme, `…recreer_ajout_seul…` à
  l'identique : elle ne permet pas d'amender. Ce qui y est ajouté, et rien d'autre** :
  1. une constante `AMENDEMENT` (le **nom exact** du fichier, `1201_amender_ajout_seul_droit_encaissement`)
     et une constante `EMPREINTE_AMENDEMENT` (SHA-256 du texte de la fonction qu'il pose,
     commentaires retirés, espaces normalisés) ;
  2. dans `AMENDEMENT.up.sql`, **un seul** `CREATE OR REPLACE FUNCTION ajout_seul` est admis, et
     seulement si son empreinte est celle épinglée ; tout le reste du fichier passe par les
     interdits ordinaires (un `DROP TRIGGER` ajouté y est rouge) ;
  3. dans `AMENDEMENT.down.sql`, **un seul** remplacement est admis, et seulement si son texte est
     celui de la migration créatrice (0300), à l'identique ;
  4. une migration `…recreer_ajout_seul…` doit désormais recréer **le texte en vigueur à sa
     place** : celui de 0300 avant 1201, celui de l'amendement après (une recréation tardive au
     texte d'avant déferait l'amendement en silence : rouge).
  **Rien n'est affaibli pour le reste** : la liste des interdits, les deux déclencheurs par table,
  la règle des clés étrangères sont inchangés ; un second fichier d'amendement, ce fichier changé
  d'une lettre, l'empreinte retirée du contrôle sont rouges (`harness/tests/s1-7.sh`, neuf cas
  négatifs et limites ; `s0-19.sh` n'est pas modifié et reste vert). Amender de nouveau demande de
  changer le contrôle lui-même : une décision relue. **Qui peut renverser** : le PO (revenir à (b)
  ou (c) = réversion de 1201 et 1202).
- **S12V1-E30 — `journal_effacement` : table globale, hors des deux listes de la fermeture.**
  Migration `1202_journal_effacement`. Cinq colonnes : `compte`, `document` (identifiants, **sans
  clé étrangère**, comme `echeance_conservation` nomme son document), `type_document`, `echeance`,
  `efface_le` ; une contrainte (`efface_le > echeance` : jamais le jour de l'échéance). **Elle ne
  porte pas de colonne `compte_id`** : elle n'appartient à aucun compte et survit au sien. Rangement :
  déclarée dans `database/tables-globales.txt` avec sa raison (PRO1 vert) ; **ni dans `EFFACEES`
  ni dans `GARDEES`** (`adaptateurs/src/fermeture.rs`), qui classent les tables portant `compte_id` ;
  nommée à part, `adaptateurs::effacement::JAMAIS_EFFACEE`, et un test vérifie qu'elle n'est dans
  aucune liste. En ajout seul par la variante `'journal'` (insertion seule, jamais modifiée,
  effacée ni vidée). Politique forcée : seul l'accès de plateforme `effacement` l'écrit **et la
  lit** ; le rôle du propriétaire n'y a aucun droit (les droits par défaut de 0003 lui en donnaient
  sur toute table neuve : retirés). Sa réversion la retire entière, preuve des effacements
  comprise : à ne pas jouer sur des données réelles sans arbitrage. Personne ne la lit encore dans
  le service (l'exploitant le fera, lot 8).
- **S12V1-E31 — la tâche est éteinte par défaut ; l'interrupteur est strict.** Réglage
  `DF_EFFACEMENT_A_ECHEANCE` (documenté dans `AGENTS.md` et `.env.example`, laissé vide) : absent
  ou vide, la tâche n'est pas lancée et ne lit rien ; **`allumee`, à la lettre près**, l'allume
  (au démarrage, puis toutes les 24 heures) ; toute autre valeur (`Allumee`, `1`, `oui`, un espace
  de trop) fait **refuser le démarrage** (code 78), pour qu'une faute de frappe n'allume jamais et
  ne laisse pas croire non plus qu'on a allumé. **Elle n'a été allumée nulle part ailleurs que dans
  les essais**, et jamais par ce réglage : les gates appellent le cas d'usage avec l'interrupteur
  allumé, sur leurs bases d'essai ; aucun script de `harness/`, de `deploiement/` ni de la CI ne
  nomme le réglage (`s1-7.sh` le vérifie). **L'allumer sur une instance qui porte de vraies données
  est un arbitrage humain.**
- **S12V1-E32 — durée allongée : écrite, puis attendue.** Quand la durée du profil au jour du
  passage dépasse celle de l'échéance écrite, la tâche écrit l'échéance plus tardive (même départ)
  et **n'efface pas ce document à ce passage**, même si la nouvelle échéance est déjà passée ; il
  part au passage suivant (prouvé). L'allongement n'est écrit que pour un document échu (« avant
  d'effacer »), jamais pour un document qui ne l'est pas. Durée raccourcie : rien n'est écrit,
  l'échéance écrite vaut. Durée du jour « non renseignée » : rien ne s'efface.
- **S12V1-E33 — un document cité reste tant que son citant reste, même échu.** L'ADR (point 5) dit
  qu'« un document n'est jamais effacé avant ceux qui le citent » comme conséquence du point de
  départ ; ce n'est pas toujours vrai des échéances écrites (un devis a une échéance plus proche
  que la facture qui le cite, si celle-ci est payée plus tard : vu dans l'essai). La règle est donc
  portée par le plan d'effacement lui-même (`domaine::effacement::plan`), le long de la chaîne des
  citations ; les clés en `RESTRICT` la garantissent de toute façon.
- **S12V1-E34 — « le rôle de la tâche », en mode par rôle : le login, en accès de plateforme.** Il
  n'existe qu'un rôle de base, `devis_factures_proprietaire`, que prennent les transactions du
  titulaire ; il a `DELETE`, `UPDATE` et `TRUNCATE` retirés sur chaque table gardée (migrations
  d'origine) et aucun droit sur le journal. La tâche tourne sous le login, dans une transaction
  d'accès de plateforme énuméré (`AccesPlateforme::EffacementAEcheance`), le compte posé. **Aucun
  rôle de base n'est créé** par 1.7. Limite connue, celle de l'ADR-017 (point 4) : en mode « sans
  rôle », une transaction quelconque du login, le compte posé, peut emprunter le même chemin de
  suppression ; les déclencheurs y sont la seule barrière, et ils ne laissent partir que des lignes
  échues d'un compte fermé.
- **S12V1-E35 — la date comparée est celle de la base, en temps universel.** Le programme demande à
  la base si une échéance est passée (`(CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date`, la date que la
  fonction `ajout_seul` compare) et date le journal de même ; son horloge ne sert qu'à relire P11
  (durée du jour, au fuseau figé du document). Aucune horloge n'est injectée ; les essais antidatent
  les données.
- **S12V1-E36 — pas d'écran, pas de route, contrat inchangé.** La story dit « Couches : A, Ad, H »
  et ne décrit aucun écran : l'effacement est une tâche du serveur, sans titulaire connecté (son
  compte est fermé). Aucune route n'est ajoutée ; `openapi/`, `frontend/src/genere/api.ts` et
  `public/app/` ne sont pas régénérés ; aucun golden, aucun film, la vitrine n'est pas retouchée.
  L'écran « Fermer mon compte » (1.6) annonce déjà la durée de conservation.
- **S12V1-E38 — le rouge n'a presque pas été observé à part (comme S12V1-E2).** Tests et code de
  chaque couche ont été écrits dans le même tour. Verts **dès leur premier passage** : le domaine,
  l'application, l'adaptateur (gate `integration`, deux modes) et le socle (`s1-7.sh`). **Le seul
  rouge vu** est une faute dans un essai du serveur (`http/src/effacement.rs`, un décompte de
  chiffres faux ; `run-tests.sh` code 101), corrigée dans l'essai, pas dans le code. L'essai inversé
  (`apres_l_echeance_ce_que_la_base_laisse_effacer`) est un rouge **par construction**, pas un rouge
  observé : sur `e7373ab`, il affirmait, vert, que le droit sur l'encaissement ne s'efface pas ; il
  affirme maintenant le contraire, sur le même montage. Les cas négatifs du socle (amendement altéré,
  second amendement, réversion non identique…) prouvent, eux, que le contrôle G2E sait devenir rouge.
- **S12V1-E37 — sauvegardes.** Un document effacé survit dans les sauvegardes jusqu'à leur rotation
  (ADR-017, point 6 ; NF-07) : rien n'est fabriqué ici, la durée se fixe avec la cible.

## Risques de conflit avec la voie 2 (story 7.5), qui passe après

1. **`openapi/copie.schema.json` est touché par cette voie** (5.7 : description de `CopieRemise`).
   C'est une sortie : la voie 2 la **régénère** (`bash harness/gate-lourd.sh bash
   harness/run-contract.sh --regenerer`), elle ne la fusionne pas.
2. **`public/app/**` est rebâti en entier** (noms de fichiers à empreinte, `sw.js`, toutes les pages) :
   la voie 2 **rebâtit** après fusion des sources, elle ne fusionne pas ces fichiers.
3. `openapi/api.json` et `frontend/src/genere/api.ts` : sorties, à régénérer de même.
4. `http/tests/contrat.rs` : scénarios ajoutés (5.7, 1.6), champs du `Jeu` (`session_fermeture`,
   jetons de document), `CHAMPS_INTERDITS` allongé (`adresse_de_contact`).
5. `http/src/catalogue.rs` et `http/src/openapi.rs` : sept routes ajoutées, à la suite des routes du
   mot de passe (1.6) et des factures (5.7) ; `http/src/lib.rs`, `*/src/lib.rs` : modules ajoutés.
6. `harness/parcours-suite.sh` : deux parcours ajoutés **en fin de fichier** (`lien-facture.mjs`,
   `fermer-compte.mjs`) ; `harness/run-integration.sh` : `--test consultation --test fermeture`.
7. `adaptateurs/src/fermeture.rs` : **toute table nouvelle qui porte `compte_id` doit être rangée
   dans `EFFACEES` ou `GARDEES`**, sinon le gate `integration` est rouge. Si 7.5 crée une table,
   c'est ici qu'elle se déclare.
8. `adaptateurs/src/proprietaire.rs` : un accès de plateforme ajouté (`FermetureCompte`).
9. `AGENTS.md`, `.env.example` : deux réglages ajoutés (5.7). Migrations : `1200` prise (plage
   1200 à 1249 de cette voie).
10. Vitrine : `harness/demo/vitrine/index.html` et `videos/` (films ajoutés) ; goldens repris par
    5.7 : `parcours-facture-avoirs.png`, `parcours-facture-annulee.png` (la fiche d'une facture
    émise porte un bloc de plus en bas). Une story de la voie 2 qui touche la fiche de la facture
    reprendra ces goldens à partir de ceux-ci.
