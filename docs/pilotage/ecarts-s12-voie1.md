# Écarts de fabrication — Sprints 1 et 2, voie 1 (stories 1.3, 3.1, 3.2, 3.3)

*Tenu par le rôle `extracteur-couche`, sur `foyer/s12-voie1` (partie de `foyer/fabrication` à
`7fc1418`). Même règle que `ecarts-fabrication.md` : un écart entre la conception, le plan et ce qui
est fabriqué s'écrit ici, daté, avec ce qu'il coûte et qui peut le renverser ; les documents de
conception ne sont pas modifiés. Numérotation propre à la voie (`S12V1-E…`), à reprendre à la suite
d'E71 à la fusion. `PROJET.md` n'est pas touché (consigne du pilote).*

## Préalables (2026-11-19)

- **S12V1-E1 — coexistence avec la voie 2.** Fichiers neufs par module partout où c'était possible
  (`domaine/src/mot_de_passe.rs`, `domaine/src/clients.rs`, `application/src/{mot_de_passe,clients}.rs`,
  `adaptateurs/src/{mot_de_passe,clients}.rs`, `http/src/{mot_de_passe,clients}.rs`, leurs tests,
  `harness/parcours/{banc,fc5,clients}.mjs`, `harness/parcours-suite.sh`, `frontend/src/textes/clients.ts`,
  `frontend/src/styles/fiches.css`). Dans les fichiers communs, ajouts localisés seulement : lignes
  `mod`, catalogue des routes, `paths(...)` du document, scénarios et jeu de `http/tests/contrat.rs`,
  `--test` de `run-integration.sh`, une ligne d'appel à la fin de `parcours.sh`, lien de la barre
  basse (`textes/socle.ts`), quatre lignes d'`AVIS-TIERS.md`. Rien du domaine d'exemple (`Clock`,
  `IdGenerator`, `application::Error`) n'est employé, ni modifié ; aucune constante de durée de
  l'identité n'est modifiée. **Liens sémantiques avec la voie 2** : `mot_de_passe.rs` appelle
  `domaine::inscription::envoi_permis` (plafonds d'envoi) et `NOUVEAU_MOT_DE_PASSE_DUREE_S` ; si la
  voie 2 en fait des réglages, l'appel suit à la fusion (une signature, pas une règle).
- **S12V1-E2 — migration numérotée 0100** (consigne du pilote : la voie 2 prend 0050 à 0099). Les
  gates remettent la base à neuf (`reset` : tout annuler, tout rejouer dans l'ordre des numéros) ; une
  base qui porterait déjà 0100 sans les migrations 0050 à 0099 (aucune hors des arbres de travail) est
  à vérifier à la fusion.
- **S12V1-E3 — commits par couche, servis aux trois stories des clients.** Les couches serveur de 3.1,
  3.2 et 3.3 vivent dans les mêmes fichiers (un module par couche) : un commit par couche, au nom de
  3.1, qui nomme ce qu'il porte pour 3.2 et 3.3 ; les écrans ont leurs commits par story ; le parcours
  et les pages construites (1.3 et 3.1 à 3.3, une seule construction : les fichiers à empreinte sont
  communs) sont committés une fois. Les commits intermédiaires de 1.3 ont été faits avant ceux des
  clients, document et client régénérés sans eux ; seule la tête est jouée par `ci.sh`.

## 1.3 Retrouver l'accès, et changer de mot de passe

- **S12V1-E4 — `ReinitialiserMotDePasse` = `NouveauMotDePasseParLien` (S0.8)**, route `POST
  /api/v1/mot-de-passe` inchangée ; alias de type au nom de l'architecture. Neufs : `POST
  /api/v1/mot-de-passe/oublie` (202 toujours ; 400 ; 503 sans `DF_ADRESSE_PUBLIQUE`) et `PUT
  /api/v1/compte/mot-de-passe` (204 ; 400 ; 401 ; 403 ; 429).
- **S12V1-E5 — plafonds d'envoi du mot de passe oublié** (ADR-005 : « mêmes plafonds ») : un message
  par adresse toutes les 15 minutes, cinq par 24 heures, comptés en base parmi les seuls messages
  « nouveau mot de passe » de l'adresse (pas avec ceux de l'inscription). « Deux demandes de suite :
  seule la dernière vaut » se lit donc ainsi : la seconde, à moins de 15 minutes, ne part pas (le
  premier lien vaut toujours) ; au-delà, elle part et retire le premier. Prouvé en intégration, temps
  injecté. Aucun message pour un compte en attente ou fermé (même réponse).
- **S12V1-E6 — changer depuis « Mon compte » ferme les AUTRES sessions** (FR-006 ; la story dit « mes
  autres sessions ») ; celle du changement reste ouverte. Le lien, lui, ferme toutes les sessions
  (S0.8, inchangé). Un mot de passe actuel faux répond **400** (jamais 401 : l'écran renverrait à la
  connexion) et compte comme un échec de connexion (verrou au cinquième) ; compte verrouillé :
  **429**. Port neuf `ChangementsDeMotDePasse` (dans `domaine/src/mot_de_passe.rs`, implémenté sur le
  dépôt des comptes) au lieu d'une méthode de plus à `DepotComptes`, pour ne pas toucher aux fichiers
  de l'identité que la voie 2 reprend.
- **S12V1-E7 — après un nouveau mot de passe par le lien**, l'écran dit « changé » et propose de se
  connecter (comme Carnet) ; il n'ouvre pas de session (ce que fait la confirmation de 1.1).
- **S12V1-E8 — le corps d'une route de compte est éprouvé sur la base réelle.** Le test généré « champ
  inconnu » jouait chaque corps sans session : une route de compte y répond 401 avant de lire le corps
  (test généré suivant). Il saute désormais ces routes, et la partie vivante du contrat les rejoue
  avec une session (champ inconnu, « propriétaire », `compte_id`, `compte` : 400).
- **S12V1-E9 — FC-5 et les clients ne sont pas dans `parcours.mjs`** : ils sont dans
  `harness/parcours/fc5.mjs` et `clients.mjs`, sur des outils communs (`banc.mjs`, tirés de
  `parcours.mjs`, qui garde ses copies), lancés par `harness/parcours-suite.sh` (une ligne à la fin de
  `parcours.sh`), pour ne pas toucher au parcours de FC-1 que la voie 2 allonge (2.1). FC-5 est joué sur
  le compte B du jeu d'essai (A a déjà son lien), son lien lu par un second guetteur ; les clients sur
  deux comptes neufs d'un second passage du jeu d'essai (C, D). Conséquence : l'étape « ajouter un
  client » de FC-1 (3.1) est filmée dans le film « clients », pas ajoutée au film de FC-1 ; à réunir à
  la fusion si l'on veut un seul film de FC-1. L'audit d'accessibilité (rapport de jalon) ne lit pas
  encore les pages neuves.
- **S12V1-E10 — rouge d'abord** : non observé ; tests écrits avec le code, verts au premier passage
  (unit, intégration, contrat, parcours), sauf deux fautes de compilation des tests et une du lanceur
  (apostrophe dans un `${…:?}`).

## 3.1 à 3.3 Clients

- **S12V1-E11 — table `client` (0100)** : clé primaire `(compte_id, id)` sans unicité de `id` seul (E46),
  politique forcée, `ON DELETE CASCADE` vers `compte` (comme la file des courriels ; la fermeture,
  ADR-017, reste à 1.6). Colonne `type_client` (et non `type`). Pas de `nom_cle` (3.5) ni
  d'`archive_le` (3.7) : ajouts de leurs stories. **« Données et flux » de l'architecture gagne la
  fiche client** (nom, type, adresse, ville, téléphone facultatif, adresse électronique, notes) : dû
  par la Definition of Done, document de conception non modifié, à reporter par le pilote.
- **S12V1-E12 — champ « ville »** : absent de FR-020 et de la story, présent dans l'architecture (Couche
  1, `clients`, et « Longueurs maximales ») : gardé, facultatif.
- **S12V1-E13 — bornes des textes écrites dans le domaine**, pas reprises du cœur : l'architecture met
  le mécanisme dans le cœur (`coeur::commun::TexteBorne`) et D1 permet `domaine → coeur`, mais le
  contrôle de S0.4 (et AGENTS.md) exige un domaine sans aucune dépendance déclarée (vu rouge par
  `socle` : premier passage de `ci.sh`). Même règle, réécrite en vingt lignes
  (`domaine/src/clients.rs`), comme `IdentifiantDeCreation` (E40) ; à réunir quand le domaine reprendra
  le cœur (décision à prendre : relâcher le contrôle de S0.4). Les refus sont des phrases en français
  dans `details` (code de l'enveloppe : `corps_invalide`), pas les codes `texte_trop_long` /
  `texte_obligatoire` de l'architecture : à trancher si l'écran doit lire un code par champ. Le contrat
  porte les `maxLength`.
- **S12V1-E18 — provenance des pièces de 1.3** : chaque ligne d'avis entre par le commit de sa pièce
  (contrôle de S0.5, rouge au premier passage de `ci.sh` : lignes entrées ensemble) ; l'historique
  local, jamais poussé, a été rejoué pour cela. `MotDePasseOublie` (application) et le dépôt sont écrits
  à neuf sur le modèle de Carnet, lus, non recopiés : pas de ligne d'avis.
- **S12V1-E14 — type hors liste** : refusé par la désérialisation (400 `corps_invalide`, « unknown
  variant »), le contrat porte la liste (`particulier`, `entreprise`, liste du produit, pas d'un pays).
- **S12V1-E15 — contrôles de 1.4, à la main** : 1.4 n'est pas faite (hors de la voie) ; le test croisé
  par dépôt (`adaptateurs/tests/clients.rs`, deux modes) et des scénarios croisés écrits à la main
  (lecture et modification d'une fiche d'un autre compte : 404, même corps qu'une fiche absente)
  tiennent la classe `@security` ; le générateur de scénarios croisés reste à 1.4.
- **S12V1-E16 — conflit à l'écran (3.3)** : la saisie reste, la fiche en ligne est montrée (nom, type,
  téléphone, adresse électronique) avec « repartir de la fiche en ligne » ; un nouvel enregistrement
  part alors de la version en ligne (choix fait en connaissance). L'écran des deux versions complet
  est S1. Une création en conflit (même identifiant, autre contenu) passe en modification de la fiche
  en ligne : rien n'est créé deux fois.
- **S12V1-E17 — goldens.** Neufs : `parcours-mot-de-passe-oublie`, `parcours-nouveau-mot-de-passe`,
  `parcours-clients-vide`, `parcours-nouveau-client`, `parcours-nouveau-client-erreur`,
  `parcours-clients`, `parcours-fiche-client`, `parcours-modifier-client`, à relire. **Réécrit, à
  relire** : `parcours-compte` (bloc « changer de mot de passe », 7 % de pixels changés ; supprimé puis
  repris par le gate en mode `compare`). **Non réécrits, sous la tolérance** (0,5 %) alors que leur
  rendu a changé : `gabarit-360`, `parcours-accueil`, `parcours-introuvable` (« Clients » dans la barre
  basse, 0,2 %), `parcours-connexion`, `-erreur`, `-verrou` (lien « mot de passe oublié », 0,4 %) :
  à reprendre à la fusion avec la voie 2, qui touche aussi la barre basse.

