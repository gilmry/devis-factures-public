# WBS et dépendances déclarées — Devis-Factures

*Rôle pilotage, 2026-11-19, v0.1. Source : backlog `docs/conception/03-epics-stories.md` v0.6.2
(commit `89937dc`), table « Story par story, dans l'ordre de fabrication » et champ « Dépend de » de
chaque story. Rien n'est inventé : là où la story ne donne pas sa raison, la colonne le dit.*

## WBS

Quatre niveaux, de la livraison au tour :

1. **Lot** : une livraison qui a un sens pour le professionnel (9 lots, ceux du backlog).
2. **Vague** : un sprint Scrum, plus B0a et B0b qui découpent le Sprint 0 en deux, et L qui livre
   (voir `gantt-vagues.md`).
3. **Story** : les 84 stories « Agent IA Ready » du backlog, **toutes classées** ; aucune n'est hors
   WBS. S'y ajoute **B0.0** (ranger le prototype), qui n'est pas une story du backlog : c'est le
   préalable de S0.1 que l'ADR-004 et le champ « Dépend de » de S0.1 décrivent (« un commit validé
   par un humain, avant l'instanciation »). Le plan lui compte **1 tour** `[caler]`, d'où 518 tours
   au lieu de 517.
4. **Tranche** *(hypothèse du pilotage, falsifiable)* : chaque story est coupée en une **tranche
   serveur** (étapes D, A, Ad, C, H et le `+1` quand la story a au moins une de ces couches), une
   **tranche écran** (F1, F2, et le `+1` d'une story sans couche serveur) et le **parcours de
   référence** (P : `e2e`, visuel, doc vivante). Les comptes viennent de la ligne « Étapes (tours) »
   de chaque story. La tranche écran d'une story suit sa tranche serveur (le contrat doit être vert
   avant le client généré) ; elle suit aussi la tranche écran des stories dont elle dépend. C'est ce
   découpage qui permet à deux agents de travailler sur deux stories voisines sans casser l'ordre
   des couches à l'intérieur de chacune. **Une passe réelle qui le contredit le corrige.**

Totaux : **328 tours serveur, 131 tours d'écran, 58 tours de parcours** (517), plus B0.0.

| Hors stories, mais dans le plan | Tours ou passes | Pourquoi |
|---|---|---|
| B0.0 — ranger le prototype | 1 tour `[caler]` | ADR-004, préalable de S0.1 |
| Barrières de fin de vague (16) | 1 passe chacune `[caler]` | `bash harness/ci.sh` complet sur la tête de la branche d'intégration, gate lourd qui ferme les deux voies |
| Vague L — premier déploiement | ≈ 6 passes `[caler]` | séquence A de `foyer/pilote/roles/deployeur-heberge.md` (sonde, preuve minimale, répétition locale deux fois, déploiement, réglage du site, smoke public) |
| Réserve d'émergence | 20 % (103 tours, 12,7 jours) | backlog, « Estimation chiffrée » ; consommée sur décision de Gilles Maury |

## Dépendances déclarées

**206 arêtes** : les 205 de la table du backlog, plus B0.0 → S0.1. Elles sont reprises **telles
quelles**, sans en ajouter ni en retirer.

**La convention du rôle n'est pas tenue partout.** `foyer/pilote/roles/pilotage.md` demande une
raison écrite par dépendance (« Dépend de : #N — parce que … »). Sur 84 stories, **17 écrivent une
raison** pour au moins une de leurs dépendances ; trois autres (S0.8, S0.10, 5.1) portent après la
liste une note qui n'est pas une raison de dépendance. **67 n'en écrivent aucune** (seul le champ
« Dépend de » de chaque story a été lu) : leurs arêtes sont
gardées, parce que le Validateur les a contrôlées (PASS 100/100) et que la plupart se lisent dans
les couches de la story, mais elles sont marquées **« déclarée sans raison écrite, à confirmer »**.
**À faire** par le Scrum Master à la prochaine retouche du backlog, ou dans le corps de l'issue
quand les stories deviendront des issues : écrire la raison, ou retirer l'arête. Le pilotage ne
touche pas au backlog.

Le graphe est une **hypothèse falsifiable** : une passe réelle qui montre qu'une story pouvait
partir plus tôt, ou qu'il lui manquait une dépendance, corrige le graphe et le Gantt, et le registre
le dit.

### Dépendances que le plan ajoute ou précise

| Arête | Raison |
|---|---|
| B0.0 → S0.1 | ADR-004 : le prototype quitte la racine avant que le kit y soit instancié (deux `package.json`, deux `public/`) |
| Tranche serveur → tranche écran d'une même story | ordre des couches : le contrat (C) est vert avant le client généré (F1) |
| Barrière de vague → toute story de la vague suivante | un gate rouge arrête tout (`foyer/pilote/README.md`, invariant 3) ; la vague suivante part d'une tête verte |
| T13 (décision humaine) → 5.1 | marque `[ATTEND T13]` de 5.1 |
| S0.14 (part locale) → 1.1 | 1.1 demande « un socle entièrement vert, intégration continue comprise » ; la part forge de S0.14 ne peut pas être prouvée sans poussée, elle est inscrite « non prouvée » et ne retient pas 1.1 (**écart au backlog, à confirmer par Gilles Maury** ; le lever demande une poussée, donc son oui) |
| Promotion de `foyer/fabrication` → vague L | on ne livre que la tête d'une branche dont la promotion est jugée (`foyer/pilote/arbitrage.md`) |

### Barrières internes (stories habilitantes)

Rien ne les franchit avant leur fermeture :

| Story | Ce qu'elle ouvre |
|---|---|
| S0.1 | tout : le kit est vert à froid |
| S0.6 | toute tranche écran (le client généré existe) |
| S0.13 | tout parcours de référence (le banc `e2e`, visuel, doc vivante tourne) |
| S0.14 | le lot 1 (1.1) |
| S0.16 | toute story qui calcule (suite commune sur deux profils) |
| S0.18 | FIS1 lexical et structurel devient bloquant pour tout ce qui suit |
| S0.19, S0.20 | toute émission (4.7, puis 6.3, 6.5, 6.9) |
| 5.1 | tout rendu de fichier (et donc T13) |

## Stories, par lot

Colonnes : vague du plan ; taille et tours du backlog, avec le découpage en tranches (serveur /
écran / parcours) ; dépendances de la table du backlog ; le champ « Dépend de » de la story quand il
porte une raison.

### Lot 1 — Mon compte, mon entreprise, mes clients

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| S0.1 | Poser le kit dans le dépôt et le voir vert à froid | B0a | S | 2 (2 / 0 / 0) | B0.0 | T9/O8 (ADR-004). Le déplacement du prototype est un commit validé par un humain, avant l'instanciation ; il se fait en local, la poussée attend l'accord du porteur du projet. |
| S0.2 | Compléter le plancher : inventaire des composants, dépendances et licences, détection de secrets | B0a | S | 3 (3 / 0 / 0) | S0.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.3 | Chiffrer la liaison avec la base, alléger les réponses, tenir un journal sans donnée personnelle | B0a | S | 4 (4 / 0 / 0) | S0.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.4 | Ranger le code en quatre modules étanches, et poser la frontière du cœur homologable | B0a | S | 3 (3 / 0 / 0) | S0.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.5 | Dire les erreurs d'une seule façon, et dire si le service va bien | B0b | S | 4 (4 / 0 / 0) | S0.4 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.6 | Le contrat des échanges est produit par le code, et vérifié | B0b | M | 5 (4 / 1 / 0) | S0.5 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.7 | Des pages légères, pensées pour le téléphone | B0b | M | 6 (3 / 3 / 0) | S0.6 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.8 | Le mécanisme d'identité : sessions, mots de passe, liens à usage unique, verrou | B0b | M | 6 (6 / 0 / 0) | S0.6 | S0.6. La durée de session est un réglage : 30 jours glissants, révocable (défaut O9). L'échéance est repoussée à l'usage (architecture v0.5). |
| S0.9 | Chaque donnée a un propriétaire, et la base le vérifie elle-même | B0b | M | 6 (6 / 0 / 0) | S0.8 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.10 | La file des courriels du service | B0b | M | 5 (5 / 0 / 0) | S0.9 | S0.9. **T3** : rien à configurer en local. L'architecture a écarté le faux adaptateur d'envoi : c'est la file en base, sans envoi configuré, qui en tient lieu (ADR-010). |
| S0.11 | Les briques communes du métier, montants compris | B0b | M | 5 (5 / 0 / 0) | S0.4 | S0.4. S0.4 pose les crates du cœur où elle s'écrit. |
| S0.12 | Rien n'est écrasé, rien n'est créé deux fois | B0b | S | 4 (4 / 0 / 0) | S0.5, S0.6, S0.11 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.13 | Le banc d'essai des parcours : un vrai navigateur, deux comptes, un réseau qu'on coupe | B0b | M | 7 (7 / 0 / 0) | S0.7, S0.8, S0.10 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.15 | Le profil d'un pays : lire, valider ; profil du Niger et fixture France | B0b | M | 7 (7 / 0 / 0) | S0.4, S0.11 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.16 | La chaîne de calcul du socle, et la même suite sur deux profils | B0b | M | 5 (5 / 0 / 0) | S0.15 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.17 | Le cœur homologable a sa version et son empreinte | B0b | S | 3 (3 / 0 / 0) | S0.4, S0.15 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.18 | Garde FIS1 : aucune valeur propre à un pays hors d'un profil (contrôles lexical et structurel) | B0b | S | 4 (4 / 0 / 0) | S0.2, S0.6, S0.11, S0.15 | S0.2, S0.6, S0.11, S0.15. Le lexique se tire des profils (S0.15) : pas de lexique d'amorce tenu à la main. |
| S0.14 | Les mêmes contrôles sur le poste et sur la forge | B0b | S | 4 (4 / 0 / 0) | S0.2, S0.13, S0.16, S0.17, S0.18 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 1.1 | Créer son compte | V1 | L | 8 (5 / 2 / 1) | S0.8, S0.9, S0.10, S0.12, S0.13, S0.14 | S0.8, S0.9, S0.10, S0.12, S0.13, S0.14. S0.14 : le premier compte se fabrique sur un socle entièrement vert, intégration continue comprise. |
| 1.2 | Se connecter, se déconnecter, retrouver ses données | V1 | S | 4 (1 / 2 / 1) | 1.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 1.3 | Retrouver l'accès quand on a oublié son mot de passe, et en changer | V1 | M | 6 (3 / 2 / 1) | 1.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 2.1 | Décrire l'identité de son entreprise | V1 | L | 8 (5 / 2 / 1) | 1.2, S0.9, S0.12 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.1 | Ajouter un client | V2 | L | 8 (5 / 2 / 1) | 1.2, S0.9, S0.12 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.2 | Retrouver et consulter ses clients | V2 | M | 6 (3 / 2 / 1) | 3.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 1.4 | Chacun ne voit que ses données | V2 | M | 5 (4 / 0 / 1) | 3.1, 3.2, 2.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.3 | Modifier une fiche client | V2 | M | 7 (4 / 2 / 1) | 3.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |

### Lot 2 — Je prépare et je chiffre un devis

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| 4.1 | Préparer un brouillon de devis | V3 | L | 9 (5 / 3 / 1) | 3.2, S0.11, S0.12 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.2 | Reprendre, modifier, supprimer un brouillon, et lui rattacher un client | V3 | M | 7 (4 / 2 / 1) | 4.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S1 | Choisir entre deux versions quand une donnée a changé ailleurs | V3 | M | 7 (0 / 6 / 1) | 2.1, 3.3, 4.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.5 | Chercher un client par son nom | V3 | L | 8 (5 / 2 / 1) | 3.2, 4.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.6 | Créer un client depuis le brouillon de devis | V3 | S | 3 (0 / 2 / 1) | 3.1, 4.2, S1, 3.5 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 7.1 | Accueil : reprendre là où j'en étais | V3 | M | 6 (3 / 2 / 1) | 4.2, 2.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 2.2 | Choisir son pays et son régime, faire ses déclarations | V3 | L | 8 (5 / 2 / 1) | S0.15, 2.1, 7.1 | S0.15, 2.1, 7.1. 7.1 pour le guide de démarrage de l'accueil. |
| 2.4 | Déclarer ses identifiants et ses références bancaires | V4 | M | 7 (4 / 2 / 1) | 2.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.4 | Renseigner les identifiants et les qualités d'un client | V4 | M | 7 (4 / 2 / 1) | 2.4, 3.3 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.4 | Saisir les prix et les remises des lignes | V4 | L | 8 (5 / 2 / 1) | S0.11, S0.15, 2.2, 4.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.5 | Indiquer le traitement de taxe d'une ligne | V4 | M | 7 (4 / 2 / 1) | 2.2, 4.4 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.6 | Voir les montants et les totaux d'un devis | V4 | M | 7 (4 / 2 / 1) | S0.16, 4.4, 4.5 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.11 | Voir les prélèvements, le total dû et le net à payer d'un devis | V4 | M | 6 (3 / 2 / 1) | 4.6, 3.4, 2.2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |

### Lot 3 — Je travaille sans réseau, et je reprends mes prestations

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| S6 | Ouvrir le service sans réseau | V5 | M | 5 (0 / 4 / 1) | 7.1, S0.13 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.3 | Préparer un brouillon de devis sans connexion | V5 | L | 8 (0 / 7 / 1) | S6, 4.2, 7.1, 4.4, 4.6 | S6, 4.2, 7.1, 4.4, 4.6. 4.4 et 4.6 : les prix se saisissent hors réseau, les montants apparaissent au retour. |
| S2 | Créer une fiche client sans connexion | V5 | S | 4 (0 / 3 / 1) | 4.3, 3.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.10 | Se déconnecter alors qu'un élément n'est pas encore en ligne | V5 | S | 4 (0 / 3 / 1) | 4.3, S2 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.13 | Garder ses prestations habituelles et les ajouter à un brouillon | V5 | L | 8 (5 / 2 / 1) | 4.3, 4.4, 4.5, 3.5 | 4.3, 4.4, 4.5, 3.5. 4.3 pour le cas hors réseau ; 3.5 pour le pliage. |

### Lot 4 — J'envoie mon devis, je le remets, je suis la réponse

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| S0.19 | L'émission : un document émis ne change plus et porte une référence sans trou | V6 | L | 8 (8 / 0 / 0) | S0.9, S0.12, S0.15, S0.17 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| S0.20 | Ce qu'un profil interdit ne s'émet pas | V6 | S | 4 (4 / 0 / 0) | S0.19, S0.16 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 2.3 | Voir, et régler si le profil le permet, la forme de ses numéros | V6 | M | 7 (4 / 2 / 1) | 2.2, S0.19 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.7 | Envoyer un devis | V6 | L | 8 (5 / 2 / 1) | S0.19, S0.20, 2.3, 2.4, 4.11 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.8 | Suivre la réponse à un devis envoyé | V6 | M | 7 (4 / 2 / 1) | 4.7 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.9 | Annuler un devis déjà envoyé | V6 | M | 7 (4 / 2 / 1) | 4.8 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.5 | Le client consulte son devis par un lien | V7 | L | 8 (5 / 2 / 1) | 4.8 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.6 | Le client accepte ou refuse avec un code | V7 | M | 7 (4 / 2 / 1) | 5.5, S0.10 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 7.2 | Suivre ses documents émis et leurs états | V7 | M | 6 (3 / 2 / 1) | 4.8 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 7.4 | Accueil : ce qui attend une action, et les documents récents | V7 | M | 6 (3 / 2 / 1) | 4.8, 7.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 4.12 | Refaire un devis à partir d'un ancien | V7 | M | 7 (4 / 2 / 1) | 4.2, 4.5, 4.6, 4.7 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 3.7 | Retirer un client : l'archiver ou le supprimer | V7 | M | 7 (4 / 2 / 1) | 3.3, 3.5, 4.2, S0.19, 4.7 | 3.3, 3.5, 4.2, S0.19, 4.7. S0.19 pour la colonne `client` ; 4.7 pour un premier document émis qui la remplit. |
| S4 | Ajouter le logo de son entreprise, figé sur chaque document émis | V8 | L | 8 (5 / 2 / 1) | 2.1, S0.19 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.1 | Obtenir un devis présentable | V8 | L | 8 (5 / 2 / 1) | 4.7, S0.20, S4 | 4.7, S0.20, S4. **T13** (décision humaine sur la bibliothèque de rendu), avant la story. |
| 5.2 | Imprimer un document | V8 | S | 2 (0 / 1 / 1) | 5.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.3 | Obtenir un fichier à envoyer soi-même | V8 | S | 3 (0 / 2 / 1) | 5.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.4 | Envoyer un document par courriel depuis le service, fichier joint | V8 | L | 9 (6 / 2 / 1) | 5.1, 5.3, S0.10 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |

### Lot 5 — Je facture et j'encaisse

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| 6.2 | Préparer une facture sans devis | V9 | L | 8 (5 / 2 / 1) | 4.6, 4.11, 3.5, 3.6, 3.7, 4.13 | 4.6, 4.11 ; *(v0.6)* 3.5, 3.6, 3.7, 4.13 (réutilisés, aucun tour de plus). |
| 6.1 | Transformer un devis accepté en facture | V9 | M | 7 (4 / 2 / 1) | 6.2, 4.8 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.10 | Avertir et marquer tant que le dispositif n'est pas raccordé | V9 | L | 9 (5 / 3 / 1) | S0.15, S0.19 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.14 | Ne jamais se dire certifié : les termes interdits refusés partout où le service écrit | V9 | S | 3 (3 / 0 / 0) | 6.10, S0.18 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.3 | Émettre une facture | V9 | M | 7 (4 / 2 / 1) | 6.10, 6.14, 6.2, 6.1, S0.20 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.11 | Rendre une facture présentable, et la remettre par les mêmes voies qu'un devis | V10 | M | 5 (3 / 1 / 1) | 5.1, 5.2, 5.3, 5.4, 6.3, 6.10 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.6 | Enregistrer un paiement reçu | V10 | M | 7 (4 / 2 / 1) | 6.3 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.13 | Le droit sur l'encaissement né d'un paiement | V10 | M | 6 (4 / 1 / 1) | 6.6 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.7 | Voir si une facture est payée | V10 | M | 7 (4 / 2 / 1) | 6.6, 7.2, 7.4 | 6.6, 7.2, 7.4. 7.2 et 7.4, où l'état de paiement s'ajoute. |
| 7.3 | Voir les sommes en jeu | V10 | M | 6 (3 / 2 / 1) | 6.7 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |

### Lot 6 — Je corrige une facture par un avoir, je donne le lien d'une facture

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| 6.5 | Corriger une facture émise par un avoir | V11 | L | 9 (6 / 2 / 1) | 6.3, 6.11, 6.7 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.12 | Plafonner l'avoir par traitement de taxe et par prélèvement | V11 | S | 4 (3 / 1 / 0) | 6.5 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.4 | Annuler une facture émise, par un avoir total | V11 | M | 7 (4 / 2 / 1) | 6.5 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 6.8 | Tenir le registre des avoirs | V11 | M | 6 (3 / 2 / 1) | 6.5, 5.1 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 5.7 | Le client consulte et télécharge sa facture par un lien | V11 | L | 9 (6 / 2 / 1) | 5.5, 5.4, 6.11, 6.5, 6.4 | 5.5, 5.4, 6.11, 6.5, 6.4. 5.5 pour la table ; 5.4 pour `trace_remise` ; 6.11 pour le rendu de la facture (donc T13) ; 6.5 et 6.4 pour les avoirs comptés et la facture annulée. |

### Lot 7 — Mes données m'appartiennent

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| 1.5 | Récupérer une copie structurée de ses données | V12 | M | 7 (4 / 2 / 1) | S0.19, 5.1, 3.7, 4.13 | S0.19, 5.1 ; *(v0.6)* 3.7 et 4.13, pour `archive_le` et `prestations`. |
| 7.5 | Exporter les factures d'une période pour son comptable | V12 | L | 9 (6 / 2 / 1) | 1.5, 6.11, 6.7, 6.5 | 1.5, 6.11, 6.7, 6.5. 1.5 pour l'archive et son manifeste ; 6.11 pour le rendu de la facture (donc T13) ; 6.7 pour l'état de paiement déduit ; 6.5 pour les avoirs. |
| 1.6 | Fermer son compte ; les documents émis restent conservés | V12 | L | 9 (6 / 2 / 1) | 1.5, 5.7 | 1.5 ; *(v0.6)* 5.7, pour le seul cas du lien de consultation d'un compte fermé (si l'épopée 6 recule, ce cas passe à 5.7, et 1.6 n'attend pas). |
| 1.7 | Les documents d'un compte fermé s'effacent à leur échéance, et pas avant | V12 | M | 5 (5 / 0 / 0) | 1.6 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |

### Lot 8 — Prêt pour de vraies données (exploitation)

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| S0.21 | La part d'exploitation du profil, hors du cœur : le délai d'avertissement d'une violation | V13 | S | 4 (4 / 0 / 0) | S0.15, S0.17, S0.18 | *non écrite : à écrire (`Dépend de : … — parce que …`)* |
| 8.1 | Dire quels comptes une violation touche, et prévenir chacun | V13 | M | 5 (5 / 0 / 0) | S0.9, S0.10, S0.21, 1.6 | S0.9, S0.10, S0.21, 1.6. 1.6 pour le compte fermé et son adresse de contact (correction S8). |
| 8.2 | Extraire les documents conservés d'un compte fermé, avec trace | V13 | S | 4 (4 / 0 / 0) | 1.6, 1.5, 1.7 | 1.6, 1.5, 1.7. 1.7 pour le cas des documents arrivés à échéance. |

### Lot 9 — Je demande un acompte

| N° | Story | Vague | Taille | Tours (srv / écr / parc) | Dépend de | « Dépend de » tel qu'écrit dans la story, quand il porte une raison |
|---|---|---|---|---|---|---|
| 6.9 | Émettre une facture d'acompte | V14 | L | 8 (5 / 2 / 1) | 6.3, 6.5, 6.11, 6.7, 5.7, 7.5 | 6.3, 6.5, 6.11, 6.7, 5.7, 7.5. 6.5 et 6.11 pour l'avoir et le rendu d'une facture d'acompte ; *(v0.6)* 5.7 et 7.5 pour deux cas de test, sans tour de plus (le code de 5.7 et de 7.5 prend le type sans changer). |

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
