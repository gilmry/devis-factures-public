# Montée en charge — combien d'utilisateurs sur un serveur à 5 € par mois ?

*Demande de Gilles Maury du 2026-11-19 (registre `PROJET.md`, ligne « Test de montée en charge »).
Banc joué le 2026-11-20 sur la tête de fabrication `2fc420b` (V8 fusionnée), en local, puis rejoué
le même jour après correction de deux défauts qu'il avait relevés (branche `foyer/charge`, tête
`570ee8e`). À rejouer tel quel sur la version finale avant la phase L.*

## En bref (pour le porteur du projet)

- Nous avons simulé, sur un ordinateur du projet, **un petit serveur comme on en loue pour environ
  5 € par mois** — le gabarit fixé par Gilles Maury : un seul processeur, 1 Go de mémoire et 50 Go
  de disque —, avec le service **et** sa base de données dessus.
- Des « utilisateurs robots » y ont fait, en boucle et en même temps, ce que fait un artisan : se
  connecter, voir l'accueil et ses clients, ajouter un client, préparer un devis chiffré, l'envoyer,
  suivre ses devis et télécharger le fichier PDF du devis.
- **Jusqu'à 400 robots à la fois, le service a tenu** : à 320, 19 réponses sur 20 en moins d'un
  dixième de seconde ; à 400, en 0,13 s, mais le PDF en 2 s (la limite fixée est 3 s). À 480 robots,
  la machine était saturée et le PDF prenait 5 s : c'est la limite.
- Deux défauts relevés au premier passage sont corrigés : la vérification du mot de passe faisait
  attendre toutes les autres requêtes, et quelques actions (une à quatre sur mille) échouaient par
  une connexion fermée trop tôt. Depuis, **aucune erreur** à aucun palier ; le nombre de robots
  tenus, lui, **n'a pas changé** (400) : le processeur reste la limite.
- Un robot est beaucoup plus pressé qu'une personne (il enchaîne un devis complet toutes les
  30 secondes). Traduit avec prudence, **ce petit serveur devrait suffire pour quelques milliers
  d'utilisateurs actifs par jour** (calcul et hypothèses plus bas). Pour le lancement, la capacité
  ne sera pas le problème.
- Ce qui coince en premier, c'est **le processeur**, pas la mémoire : moins de 350 Mo utilisés sur
  1 Go, sans aucun signe de manque, même à la saturation. Passer de 2 Go à 1 Go n'a rien changé.
- **Le disque de 50 Go** ne sera pas un souci avant longtemps : un devis émis occupe environ 4 Ko
  dans la base (mesuré) ; à raison de deux documents par jour ouvré, il faudrait **quelques milliers
  de comptes actifs pendant un an** pour remplir la place réservée à la base (estimation, plus bas).

## Gabarit retenu

| Élément | Valeur | Pourquoi |
|---|---|---|
| Processeur | **1 vCPU** : `--cpus 1` et un cœur réservé (`--cpuset-cpus 7`) | l'entrée de gamme des serveurs virtuels à environ 5 € par mois donne un ou deux vCPU ; on prend le bas |
| Mémoire | **1 Go**, sans échange (`--memory 1g --memory-swap 1g`) | gabarit fixé par Gilles Maury le 2026-11-20 ; sans échange, une pression mémoire se voit (limite atteinte, OOM) au lieu d'être cachée |
| Disque | **50 Go** (hypothèse, non limité par le banc) | gabarit fixé par Gilles Maury ; l'occupation de la base est relevée à la fin du passage (voir « Disque ») |
| Base et service | **dans le même conteneur**, donc sous les mêmes limites | sur un petit serveur, PostgreSQL et le programme se partagent la machine |
| Liaison avec la base | `DF_DB_TLS=desactive` | base sur la machine même (`127.0.0.1`), cas prévu par AGENTS.md ; le harnais habituel, lui, chiffre |
| Programme | binaire **release** (`server`), comme celui que construit `deploiement/alwaysdata/construire.sh` | un binaire de mise au point serait sans rapport avec la production |
| PostgreSQL | `postgres:16` (16.15), épinglé par empreinte, réglages par défaut d'une installation neuve | ce qu'on aurait sans réglage particulier |

Paramètres en variables en tête de `harness/charge/charge.sh` (`DF_CHARGE_CPUS`, `DF_CHARGE_MEMOIRE`,
`DF_CHARGE_PALIERS`…). Un premier gabarit à **2 Go** a été mesuré avant que le gabarit ne soit
fixé ; ses deux passages restent plus bas, en comparaison. **Comparaison** : l'offre mutualisée d'alwaysdata
ne réserve pas de cœur ; on ne l'a **pas sondée** (consigne : jamais de charge sur ce compte) et le
chiffre ci-dessous ne s'y transpose pas directement.

## Outil

**k6 1.4.0** (`grafana/k6:1.4.0@sha256:6a3ee54a…`), dans son propre conteneur, sur d'autres cœurs
(0 à 3), **hors des limites** de la machine testée ; il partage seulement son réseau (`127.0.0.1:8080`).
Lancé avec `--no-usage-report` : aucune requête vers l'extérieur. Relevés pendant chaque palier :
`docker stats` (processeur et mémoire de la machine) et `pg_stat_activity` (connexions à la base),
toutes les 2 à 3 secondes environ.

## Scénario

Comptes fictifs posés par le jeu d'essai du harnais (`jeu-essai`, adresses en `@parcours.invalid`),
**un compte par utilisateur virtuel** ; mot de passe tiré à chaque passage. Préparation hors mesure :
chaque compte décrit son entreprise et choisit pays et régime (premier profil livré, lu de l'API).

Une itération = **une visite** d'un utilisateur, entrecoupée d'un temps de réflexion de **2 à 5 s**
(tiré au hasard) entre deux écrans :

1. connexion (`POST /session`, mot de passe vérifié par Argon2id) ;
2. accueil (`GET /accueil`) ;
3. liste des clients (`GET /clients`) ;
4. création d'un client (`POST /clients`) ;
5. création d'un devis de deux lignes chiffrées (`POST /devis`), puis relecture avec ses montants
   calculés par le service (`GET /devis/{id}`, montants exigés) ;
6. envoi, c'est-à-dire émission du devis (`POST /devis/{id}/envoi`) ;
7. suivi (`GET /documents`) ;
8. fichier PDF du devis émis (`GET /devis/{id}/fichier`, rendu typst ; réponse 200 **et** contenu
   commençant par `%PDF` exigés) ;
9. déconnexion (`DELETE /session`).

Une visite dure en moyenne **32 s** et porte 10 requêtes (10,5 en moyenne par itération dans les résumés : la dernière visite de chaque utilisateur, coupée en fin de palier, n'est comptée qu'à moitié). Le jeton anti-falsification (`df_csrf`) est
renvoyé dans `X-DF-CSRF` à chaque écriture, comme le fait l'écran.

**Limites de débit du service** (relevées dans le code), et pourquoi le scénario ne les touche pas,
sans rien désactiver :

| Limite | Où | Effet sur le banc |
|---|---|---|
| Verrou après 5 échecs de connexion (`DF_VERROU_*`) | `application/src/identite.rs` | aucune : mots de passe justes |
| Espacement et plafond des messages d'inscription (`DF_INSCRIPTION_*`) | inscription | aucune : comptes posés par le jeu d'essai |
| 5 remises d'un même devis par heure (`REMISES_PAR_HEURE`) | `application/src/remise.rs` | aucune : pas de remise par courriel dans le scénario |
| Demandes et essais de code d'un lien de consultation | `adaptateurs/src/reponse_lien.rs` | aucune : pas de lien public dans le scénario |

Aucune limite par adresse réseau n'existe dans le programme : tous les robots venant de `127.0.0.1`
ne faussent rien. Aucun réglage de test n'a été posé, hors `DF_COOKIE_SECURE=0` (harnais en clair).

## Critère de tenue (écrit avant la mesure)

Un palier **tient** si, sur tout le palier : p95 des requêtes hors PDF **< 1 s**, p95 du PDF
**< 3 s**, erreurs **< 1 %** (code inattendu, coupure, ou PDF qui n'en est pas un), et machine
toujours en marche, sans arrêt pour manque de mémoire. Le résultat est le **dernier palier qui le tient**.
Le critère est entré dans le dépôt (`1799156`) avant le premier passage mesuré et n'a pas été modifié.

## Résultats mesurés

Paliers de 15 s de montée puis 60 s tenus ; arrêt au premier palier qui ne tient pas. Les
colonnes « Visites/min », « Requêtes/s » et « CPU moy. » sont des moyennes sur **tout** le palier
(montée, tenue et fin des visites en cours, environ 107 s) : elles sous-estiment le régime établi
(voir « Goulot »). Les percentiles portent sur toutes les requêtes du palier. Poste : Intel
Core i5-8365U (4 cœurs, 8 fils), sous WSL ; aucun autre gate lourd pendant les passages (verrou
`gate-lourd`). Tableaux recopiés tels quels de `rapports/charge/<date>/tableau.md`.

### Version finale (84 stories), gabarit retenu, 1 vCPU et 1 Go — commit `3443522`, 2026-11-24 02:55 UTC

Même banc, même scénario, mêmes paliers, même critère, même poste que le passage de référence
(`570ee8e`, ci-dessous) ; rien n'a été réglé. Cœur 7 sur 8 réservé à la machine, k6 sur les cœurs
0 à 3. Tableau recopié tel quel de `rapports/charge/20261124T024219Z/tableau.md`.

| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |
|---:|---:|---:|---|---|---:|---|---:|---|:---:|
| 10 | 14.3 | 2.4 | 15 / 64 / 87 | 23 / 36 / 38 | 0.00 % | 4 % / 12 % | 187 Mio | 1 / 10 | oui |
| 80 | 114.7 | 19.8 | 7.8 / 50 / 68 | 22 / 44 / 51 | 0.00 % | 21 % / 37 % | 203 Mio | 1 / 10 | oui |
| 160 | 230.4 | 40.5 | 7.0 / 44 / 93 | 22 / 50 / 89 | 0.00 % | 36 % / 57 % | 216 Mio | 1 / 10 | oui |
| 320 | 458.0 | 80.3 | 8.7 / 80 / 182 | 28 / 138 / 289 | 0.00 % | 56 % / 93 % | 234 Mio | 7 / 10 | oui |
| 400 | 549.6 | 94.2 | 12 / 147 / 365 | 50 / 2013 / 2255 | 0.00 % | 66 % / 95 % | 312 Mio | 1 / 10 | oui |
| 480 | 607.9 | 106.7 | 26 / 861 / 1986 | 261 / 5022 / 5507 | 0.00 % | 74 % / 96 % | 339 Mio | 5 / 10 | **non** |

Dernier palier tenu : 400 utilisateurs simultanés.

Pression mémoire pendant chaque palier (écarts des compteurs du cgroup ; sans échange possible) :

| Utilisateurs | Limite atteinte (`max`) | OOM (`oom_kill`) | Défauts de page majeurs | Pages évincées relues |
|---:|---:|---:|---:|---:|
| 10 | 0 | 0 | 9 | 179 |
| 80 | 0 | 0 | 0 | 0 |
| 160 | 0 | 0 | 0 | 0 |
| 320 | 0 | 0 | 2 | 4 |
| 400 | 0 | 0 | 1 | 42 |
| 480 | 0 | 0 | 0 | 0 |

Par étape (p95, ms) :

| Utilisateurs | connexion | accueil | clients | client_creer | devis_creer | devis_lire | envoi | suivi | pdf | deconnexion |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 82 | 23 | 7.3 | 62 | 50 | 8.1 | 65 | 14 | 36 | 49 |
| 80 | 72 | 16 | 6.7 | 26 | 31 | 9.6 | 41 | 11 | 44 | 36 |
| 160 | 104 | 15 | 7.1 | 13 | 24 | 9.6 | 45 | 13 | 50 | 14 |
| 320 | 212 | 30 | 11 | 18 | 34 | 15 | 71 | 20 | 138 | 68 |
| 400 | 386 | 61 | 27 | 28 | 84 | 46 | 253 | 58 | 2013 | 49 |
| 480 | 1554 | 821 | 351 | 278 | 803 | 560 | 2490 | 530 | 5022 | 442 |

Charge du poste (moyennes 1, 5, 15 min) au début de chaque palier : 10 → 2.68, 1.44, 1.75 ; 80 → 0.67, 1.09, 1.59 ; 160 → 0.39, 0.87, 1.45 ; 320 → 1.00, 0.97, 1.43 ; 400 → 2.04, 1.41, 1.54 ; 480 → 2.99, 2.02, 1.75

En fin de passage : 3 806 devis émis, 640 comptes, base de 25 Mo (dossier de données : 92 Mo, dont
32 Mo de journal). Machine en marche à chaque palier, aucun arrêt pour manque de mémoire.

**Version finale et passage de référence** (même gabarit) :

| | Référence (`570ee8e`, 2026-11-20) | Finale (`3443522`, 2026-11-24) |
|---|---|---|
| Dernier palier tenu | 400 | **400** (inchangé) |
| Cause de la rupture à 480 | p95 du PDF 5,0 s | p95 du PDF 5,0 s |
| Erreurs par palier | 0,00 % | 0,00 % |
| p95 hors PDF à 320 / 400 / 480 | 72 / 130 / 723 ms | 80 / 147 / 861 ms |
| p95 du PDF à 320 / 400 / 480 | 147 / 2 032 / 4 998 ms | 138 / 2 013 / 5 022 ms |
| p95 de la connexion à 400 / 480 | 493 / 813 ms | 386 / 1 554 ms |
| Requêtes par seconde à 400 | 98,3 | 94,2 |
| Visites par minute à 400 | 562 | 550 |
| CPU moyen à 320 / 400 / 480 | 61 / 70 / 78 % | 56 / 66 / 74 % |
| Mémoire max à 400 / 480 | 302 / 340 Mio | 312 / 339 Mio |

Lecture : **aucune régression mesurable** sur ce scénario entre la version du 2026-11-20 et la
version finale ; les écarts (quelques dizaines de millisecondes sous 400, un p95 hors PDF plus haut
à 480, palier déjà rompu) sont de l'ordre de ce qu'un seul passage sur un poste partagé laisse
varier. Un seul passage a été joué : aucune dispersion n'est mesurée.

**Ce que ce passage ne prouve pas.** Le scénario est celui du 2026-11-20 : il ne joue **aucune**
des routes livrées depuis (factures, paiements, avoirs, facture d'acompte, lien de consultation,
copie des données, export comptable, fermeture de compte) ni les commandes d'exploitation
(extraction, violation) ; il mesure donc que le socle et le devis n'ont pas ralenti, pas ce que
coûtent les fonctions neuves — l'export et la copie, qui rendent plusieurs fichiers PDF par
demande, sont les plus lourdes et ne sont pas mesurées (`docs/pilotage/ecarts-finale.md`, FIN-E3).
Le poste est un portable sous WSL, pas l'hébergement : ni son processeur, ni son disque, ni son
relais HTTP, ni le réseau ne sont ceux de la cible (voir « Limites de l'exercice »). Ni le PRD ni
l'architecture ne fixent de seuil chiffré de charge (NF-07, disponibilité : « à fixer avec la
cible » ; les seuils proposés pour NF-02 et NF-08 sont des poids échangés en réseau lent, que ce
banc ne mesure pas) : le seul critère est celui du banc, écrit avant la première mesure. La
section « En bref », en tête, date du passage de référence et n'a pas été réécrite : sa conclusion
(400 utilisateurs simultanés pour l'usage « devis ») est celle de ce passage aussi.

### Gabarit retenu, 1 vCPU et 1 Go, après correction — commit `570ee8e`, 2026-11-20 20:16 UTC (passage de référence)

| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |
|---:|---:|---:|---|---|---:|---|---:|---|:---:|
| 10 | 15.5 | 2.6 | 13 / 53 / 69 | 31 / 40 / 41 | 0.00 % | 5 % / 13 % | 190 Mio | 0 / 10 | oui |
| 80 | 114.2 | 20.6 | 9.3 / 56 / 77 | 26 / 47 / 62 | 0.00 % | 24 % / 44 % | 206 Mio | 1 / 10 | oui |
| 160 | 235.0 | 40.8 | 6.6 / 46 / 79 | 25 / 50 / 67 | 0.00 % | 40 % / 67 % | 214 Mio | 1 / 10 | oui |
| 320 | 471.3 | 81.4 | 7.0 / 72 / 158 | 32 / 147 / 219 | 0.00 % | 61 % / 96 % | 234 Mio | 7 / 10 | oui |
| 400 | 562.5 | 98.3 | 9.3 / 130 / 401 | 45 / 2032 / 2357 | 0.00 % | 70 % / 99 % | 302 Mio | 1 / 11 | oui |
| 480 | 636.1 | 112.1 | 18 / 723 / 1499 | 119 / 4998 / 5657 | 0.00 % | 78 % / 101 % | 340 Mio | 10 / 11 | **non** |

**Dernier palier tenu : 400 utilisateurs simultanés** (480 : p95 du PDF à 5,0 s). Pression mémoire
pendant chaque palier : zéro atteinte de la limite, zéro OOM, zéro défaut de page majeur (27 pages
évincées relues à 10 utilisateurs, aucune ensuite). Fils du programme relevés toutes les 10 s
pendant le passage : **quatre** fils de calcul `df-argon2` dès la première connexion (aucun avant :
l'exécuteur naît au premier calcul), jamais plus ; 42 fils au plus en tout, 243 Mo résidents au plus.

Par étape (p95, ms) :

| Utilisateurs | connexion | accueil | clients | client_creer | devis_creer | devis_lire | envoi | suivi | pdf | deconnexion |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 71 | 17 | 7.8 | 37 | 45 | 8.8 | 64 | 9.3 | 40 | 28 |
| 80 | 82 | 13 | 7.2 | 36 | 42 | 10 | 59 | 8.8 | 47 | 33 |
| 160 | 87 | 13 | 9.2 | 14 | 27 | 11 | 40 | 11 | 50 | 14 |
| 320 | 185 | 19 | 12 | 37 | 58 | 17 | 73 | 13 | 147 | 20 |
| 400 | 493 | 38 | 16 | 21 | 61 | 31 | 289 | 40 | 2032 | 42 |
| 480 | 813 | 347 | 213 | 222 | 918 | 618 | 1893 | 257 | 4998 | 344 |

Charge du poste (moyennes 1, 5, 15 min) au début de chaque palier : 10 → 3.48, 3.60, 3.71 ; 80 →
1.19, 2.81, 3.41 ; 160 → 0.65, 2.15, 3.11 ; 320 → 0.60, 1.68, 2.83 ; 400 → 1.17, 1.59, 2.68 ; 480 →
2.45, 1.97, 2.70 (plus chargé que pour le passage d'avant correction : 1,7 au plus sur 5 min). En fin
de passage : 3 836 devis émis, base de 25 Mo.

**Avant et après correction** (gabarit retenu ; « avant » : passage `238c7df` ci-dessous) :

| | Avant (`238c7df`) | Après (`570ee8e`) |
|---|---|---|
| Dernier palier tenu | 400 | **400** (inchangé) |
| Erreurs par palier | 0,11 à 0,36 % | **0,00 %** à tous les paliers |
| p95 hors PDF à 320 / 400 / 480 | 106 / 274 / 1 195 ms | 72 / **130** / 723 ms |
| p95 de la connexion à 320 / 400 | 209 / 416 ms | 185 / 493 ms |
| p95 de l'accueil à 400 / 480 | 441 / 2 014 ms | **38** / 347 ms |
| p95 du PDF à 320 / 400 / 480 | 190 / 469 / 1 219 ms | 147 / **2 032** / 4 998 ms |
| CPU moyen à 320 / 400 / 480 | 60 / 70 / 76 % | 61 / 70 / 78 % |
| Visites par minute à 400 | 574 | 562 |
| Mémoire max à 400 / 480 | 164 / 191 Mio | 302 / 340 Mio |
| Cause de la rupture à 480 | p95 hors PDF 1,20 s | p95 du PDF 5,0 s |

Ce qui change : plus aucune erreur, et les requêtes légères ne font plus la queue derrière les
calculs de mot de passe (l'accueil à 400 passe de 441 à 38 ms). Ce qui ne change pas : le palier
tenu et le processeur consommé (le calcul coûte autant, il est seulement fait ailleurs). Ce qui
empire : le **PDF** sous saturation (2 s à 400 au lieu de 0,5 s), qui devient la première étape à
franchir sa limite — hypothèse, non mesurée : les rendus et les calculs de mot de passe se
partagent maintenant le cœur hors du fil de travail — et la mémoire (environ 76 Mio de plus pour les quatre fils de calcul,
plus le fil de chaque rendu ; aucun signe de manque).

### Passages intermédiaires de la correction (branche `foyer/charge`)

Gardés parce qu'ils ont changé la correction (détail : `docs/pilotage/ecarts-charge.md`, CH-E2 et
CH-E10). Mêmes paliers, même gabarit.

| Passage | Correction du mot de passe | Dernier palier tenu | Erreurs | Connexion p95 à 320 / 400 | Hors PDF p95 à 400 | PDF p95 à 400 | Mémoire max à 400 / 480 |
|---|---|---|---|---|---|---|---|
| `584cc70`, `20261120T181750Z` | pool bloquant commun, 4 calculs simultanés | 400 | 0 % jusqu'à 400 ; **54 %** à 480 | 178 / 766 ms | 149 ms | 1 549 ms | 823 / 904 Mio — **serveur tué** à 480 |
| `a20ca95`, `20261120T195628Z` | 2 fils fixes | 400 | 0 % | **903 / 2 279 ms** | 940 ms | 2 885 ms | 271 / 296 Mio |
| `570ee8e`, `20261120T201609Z` | 4 fils fixes (retenu) | 400 | 0 % | 185 / 493 ms | 130 ms | 2 032 ms | 302 / 340 Mio |

À 480, au passage `584cc70`, le programme a été tué (« Killed » dans le journal de la machine,
connexions refusées ensuite), presque certainement par manque de mémoire : la mémoire des processus
était à 798 Mo en fin de palier 400. Le compteur `oom_kill` du palier n'a pas pu le confirmer (relevé
avant la fin du palier), et l'indicateur `OOMKilled` de la machine est resté faux, le conteneur
lui-même n'ayant pas été arrêté. Un passage court (`20261120T194817Z`, tête `a20ca95`, paliers 10
puis directement 400, poste chargé à 11,7) n'a pas tenu 400 (p95 hors PDF 1,47 s) : le saut de 10 à
400 fait se connecter 390 robots en 15 s ; il n'est pas comparable aux passages complets.

### Gabarit retenu, 1 vCPU et 1 Go, avant correction — commit `238c7df`, 2026-11-20 16:08 UTC

| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |
|---:|---:|---:|---|---|---:|---|---:|---|:---:|
| 10 | 14.0 | 2.6 | 15 / 60 / 78 | 33 / 41 / 44 | 0.36 % | 6 % / 18 % | 116 Mio | 0 / 10 | oui |
| 80 | 115.5 | 20.1 | 8.5 / 55 / 82 | 27 / 51 / 73 | 0.28 % | 23 % / 43 % | 130 Mio | 0 / 10 | oui |
| 160 | 237.8 | 41.3 | 7.4 / 51 / 94 | 26 / 73 / 118 | 0.11 % | 38 % / 63 % | 136 Mio | 1 / 11 | oui |
| 320 | 464.8 | 81.4 | 9.0 / 106 / 276 | 34 / 190 / 354 | 0.16 % | 60 % / 91 % | 157 Mio | 2 / 10 | oui |
| 400 | 574.5 | 101.0 | 13 / 274 / 586 | 44 / 469 / 692 | 0.18 % | 70 % / 100 % | 164 Mio | 1 / 11 | oui |
| 480 | 628.5 | 111.1 | 25 / 1195 / 2195 | 170 / 1219 / 1850 | 0.21 % | 76 % / 100 % | 191 Mio | 4 / 10 | **non** |

**Dernier palier tenu : 400 utilisateurs simultanés** (480 : p95 hors PDF à 1,20 s). À 400, la
marge est faible (p95 hors PDF 274 ms, p99 586 ms) ; 320 reste le palier confortable.

Pression mémoire pendant chaque palier (écarts des compteurs du cgroup ; sans échange possible) :

| Utilisateurs | Limite atteinte (`max`) | OOM (`oom_kill`) | Défauts de page majeurs | Pages évincées relues |
|---:|---:|---:|---:|---:|
| 10 | 0 | 0 | 0 | 0 |
| 80 | 0 | 0 | 0 | 0 |
| 160 | 0 | 0 | 0 | 0 |
| 320 | 0 | 0 | 0 | 0 |
| 400 | 0 | 0 | 0 | 0 |
| 480 | 0 | 0 | 0 | 0 |

Par étape (p95, ms) :

| Utilisateurs | connexion | accueil | clients | client_creer | devis_creer | devis_lire | envoi | suivi | pdf | deconnexion |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 73 | 19 | 8.2 | 40 | 52 | 10 | 480 | 8.4 | 41 | 41 |
| 80 | 85 | 37 | 21 | 59 | 48 | 11 | 56 | 14 | 51 | 31 |
| 160 | 98 | 43 | 33 | 30 | 29 | 12 | 47 | 21 | 73 | 46 |
| 320 | 209 | 120 | 59 | 47 | 36 | 14 | 108 | 97 | 190 | 160 |
| 400 | 416 | 441 | 139 | 96 | 69 | 30 | 237 | 326 | 469 | 420 |
| 480 | 1714 | 2014 | 908 | 310 | 543 | 252 | 2194 | 742 | 1219 | 1612 |

Charge du poste (moyennes 1, 5, 15 min) au début de chaque palier : 10 → 1.93, 1.73, 1.65 ; 80 →
0.88, 1.44, 1.55 ; 160 → 0.81, 1.29, 1.49 ; 320 → 1.43, 1.41, 1.51 ; 400 → 1.29, 1.37, 1.49 ; 480 →
2.35, 1.73, 1.60. Machine en marche, jamais arrêtée pour manque de mémoire, à chaque palier. (Le p95
de l'envoi à 10 utilisateurs, 480 ms, porte sur une vingtaine d'envois : une seule réponse lente
suffit à le faire.)

À 320 utilisateurs, les **trois passages concordent** (1 Go : 465 visites par minute, p95 hors PDF
106 ms ; 2 Go : 466 et 474, 97 et 105 ms) : la mémoire en plus ne change rien.

### Comparaison : gabarit à 2 Go, passage 2 — commit `95cfaab`, 2026-11-20 15:07 UTC

| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |
|---:|---:|---:|---|---|---:|---|---:|---|:---:|
| 10 | 15.7 | 2.7 | 11 / 52 / 62 | 30 / 53 / 145 | 0.00 % | 4 % / 21 % | 123 Mio | 0 / 10 | oui |
| 80 | 114.2 | 20.1 | 8.6 / 54 / 77 | 27 / 51 / 59 | 0.05 % | 23 % / 39 % | 137 Mio | 1 / 10 | oui |
| 160 | 240.5 | 41.9 | 7.7 / 50 / 86 | 27 / 61 / 108 | 0.11 % | 40 % / 55 % | 143 Mio | 0 / 10 | oui |
| 320 | 465.9 | 81.2 | 9.5 / 97 / 203 | 34 / 154 / 205 | 0.15 % | 60 % / 93 % | 160 Mio | 2 / 10 | oui |
| 480 | 637.0 | 111.8 | 22 / 1178 / 1972 | 111 / 1300 / 1656 | 0.24 % | 74 % / 101 % | 182 Mio | 2 / 10 | **non** |

Dernier palier tenu à 2 Go : 320 (480 : p95 hors PDF à 1,18 s ; 400 n'a pas été joué sur ce gabarit).

Par étape (p95, ms) :

| Utilisateurs | connexion | accueil | clients | client_creer | devis_creer | devis_lire | envoi | suivi | pdf | deconnexion |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 66 | 20 | 7.4 | 23 | 44 | 9.5 | 46 | 8.9 | 53 | 12 |
| 80 | 75 | 23 | 25 | 39 | 41 | 9.1 | 61 | 13 | 51 | 34 |
| 160 | 85 | 45 | 33 | 31 | 31 | 12 | 46 | 18 | 61 | 44 |
| 320 | 171 | 121 | 80 | 52 | 53 | 18 | 90 | 47 | 154 | 120 |
| 480 | 1272 | 1533 | 855 | 422 | 369 | 161 | 3284 | 956 | 1300 | 1286 |

Charge du poste (moyennes 1, 5, 15 min) au début de chaque palier : 10 → 1.61, 1.78, 1.62 ; 80 →
0.82, 1.40, 1.50 ; 160 → 0.62, 1.14, 1.39 ; 320 → 0.98, 1.11, 1.35 ; 480 → 1.34, 1.26, 1.38. En fin
de passage : 2 745 devis émis, base de 21 Mo.

### Comparaison : gabarit à 2 Go, passage 1 — commit `1799156`, 2026-11-20 14:10 UTC

Premier passage, paliers de 10 à 320 : **tous tenus**, la limite n'était pas atteinte ; d'où le
passage 2, aux paliers plus hauts (seule la liste des paliers a changé).

| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |
|---:|---:|---:|---|---|---:|---|---:|---|:---:|
| 10 | 14.1 | 2.6 | 13 / 62 / 85 | 25 / 39 / 420 | 0.37 % | 4 % / 12 % | 123 Mio | 0 / 10 | oui |
| 20 | 29.8 | 5.1 | 12 / 59 / 79 | 25 / 42 / 51 | 0.18 % | 7 % / 16 % | 130 Mio | 0 / 10 | oui |
| 40 | 57.6 | 10.4 | 14 / 61 / 89 | 29 / 42 / 62 | 0.00 % | 13 % / 27 % | 133 Mio | 3 / 11 | oui |
| 80 | 115.8 | 20.3 | 13 / 66 / 98 | 26 / 53 / 69 | 0.09 % | 24 % / 53 % | 138 Mio | 4 / 10 | oui |
| 160 | 236.1 | 41.0 | 16 / 74 / 117 | 27 / 64 / 97 | 0.16 % | 39 % / 62 % | 146 Mio | 4 / 11 | oui |
| 240 | 349.4 | 61.6 | 11 / 85 / 140 | 29 / 104 / 181 | 0.08 % | 51 % / 85 % | 154 Mio | 2 / 10 | oui |
| 320 | 473.6 | 81.3 | 10 / 105 / 236 | 36 / 178 / 287 | 0.22 % | 59 % / 97 % | 168 Mio | 1 / 10 | oui |

Les deux passages concordent à 320 (466 et 474 visites par minute, p95 hors PDF 97 et 105 ms).

## Goulot observé

**Sur le gabarit à 1 Go, le goulot reste le processeur ; la mémoire n'a montré aucun signe de manque**
(après correction ; un état intermédiaire de la correction a, lui, manqué de mémoire : voir plus haut).

- **Processeur : c'est lui.** À 1 Go, la moyenne du processeur sur la tenue seule (de 20 à 75 s
  après le début du palier) est de **68 %** à 320, **82 %** à 400 et **88 %** à 480, avec des
  relevés à 100 % dès 400 (après correction : 61 %, 70 % et 78 % en moyenne sur tout le palier, comme
  avant). Avant correction, à 480, **toutes** les étapes ralentissaient ensemble (p95 de 0,3 à 2,2 s),
  signe d'une file d'attente devant un seul cœur et non d'une étape fautive ; après correction, à 480,
  l'accueil, les listes et la déconnexion restent sous 0,4 s, et ce sont le PDF (5,0 s), l'envoi (1,9 s)
  et la création d'un devis (0,9 s) qui cèdent. Même figure à 2 Go
  (69 % à 320, 87 % à 480). Coût : environ **70 ms de processeur par visite**, service et base
  ensemble (68 % d'un cœur pour environ 10 visites par seconde en régime établi, 320 ÷ 32 s) ;
  plafond vers 14 visites par seconde, soit 430 à 450 utilisateurs du banc, cohérent avec la rupture
  entre 400 et 480. Le banc ne sépare pas encore la part du programme de
  celle de PostgreSQL (amélioration possible : relever le temps processeur de chaque processus).
- **Mémoire : non, même à 1 Go.** Après correction, 340 Mio au plus (480 utilisateurs), dont
  environ 270 Mo de mémoire des processus et 167 Mo de cache de fichiers (compteurs `anon` et `file`
  du cgroup en fin de palier ; avant correction : 191 Mio au plus, 125 et 130 Mo). Les quatre fils de
  calcul du mot de passe gardent chacun la mémoire d'un calcul (environ 19 Mio) ; pendant chaque palier, **zéro** atteinte de la limite, **zéro** OOM, **zéro** défaut
  de page majeur, **zéro** page évincée relue ; machine jamais arrêtée (`OOMKilled` faux). L'échange
  de pages est impossible par construction (`--memory-swap` = `--memory`) : un manque se serait vu
  en OOM. Il reste plus de 800 Mio de marge, que PostgreSQL utilisera en cache quand la base grossira.
- **Pool de connexions : non observé.** 10 connexions ouvertes (le défaut de sqlx, aucun maximum
  réglé dans `adaptateurs/src/lib.rs`), au plus 4 actives au même instant dans les relevés ; pas
  d'attente de connexion constatée (aucune réponse 503). Les relevés sont espacés de 2 à 3 s : une
  saturation brève pourrait leur échapper.
- **PDF : la première étape à céder, depuis la correction.** Le rendu typst est rapide (p50 25 à 36 ms
  jusqu'à 320) et part dans un fil à part (`spawn_blocking`). Avant correction, il souffrait sous
  saturation comme le reste ; depuis, c'est son p95 (5,0 s à 480) qui rompt le critère. Hypothèse, non
  mesurée : il partage maintenant le cœur avec les quatre fils de calcul du mot de passe. Le palier tenu ne change pas.
- **Un seul fil de travail Actix.** Sous la limite d'un cœur, le programme démarre **un seul
  « worker »** (relevé `fils-du-serveur.txt` : un fil `actix-rt|system…`, l'accepteur, le fil
  principal). Normal sur un cœur, mais tout ce qui calcule longtemps sur ce fil bloque toutes les
  autres requêtes pendant ce temps : c'était le cas du mot de passe (défaut 1, corrigé). Les deux
  calculs longs, rendu PDF et Argon2, partent maintenant hors de ce fil.

### Défauts relevés, puis corrigés (branche `foyer/charge`, `docs/pilotage/ecarts-charge.md`)

Les deux défauts décrits au premier passage sont corrigés en rouge, vert, bleu (commits
`corrige(identite)` et `corrige(http)`), puis le banc rejoué (passage de référence ci-dessus). Ce qu'ils étaient, comment ils sont prouvés, et ce que la
correction change :

1. **La vérification du mot de passe bloquait le fil de travail.** `HacheurArgon2::verifier`
   (`adaptateurs/src/crypto.rs`, Argon2id aux paramètres par défaut), et de même le hachage, calculait
   directement dans le traitement asynchrone de la connexion, sur l'unique fil de travail : chaque
   connexion figeait le service entier pendant ce calcul (la connexion était l'étape la plus lente à
   faible charge, p95 66 à 87 ms à 10 utilisateurs, contre 7 à 20 ms pour les lectures). Le code vient
   de Carnet, qui a le même défaut (écart CH-E1).
   - **Correction** : le port `Hacheur` devient asynchrone ; l'adaptateur calcule par
     `spawn_blocking`, hors du fil de travail, sur **quatre fils fixes** propres au hachage (un exécuteur
     tokio privé dont seul le pool bloquant sert ; environ 76 Mio bornés). Le hacheur est préparé au
     démarrage.
   - **Une première correction a été démentie par le banc** (CH-E2) : le calcul partait sur le pool
     bloquant **commun** de tokio, borné à quatre calculs simultanés. Chaque fil qui a fait un calcul
     y garde la mémoire de ce calcul (environ 19 Mio), et ce pool grossit avec la charge (rendus PDF
     compris) : la mémoire du programme a suivi (anon 173 Mio à 10 utilisateurs, 368 à 320, 798 à
     400), et **le serveur a été tué à 480**, presque certainement par manque de mémoire (passage
     `20261120T181750Z`, plus haut). Une deuxième, à **deux** fils fixes, bornait la mémoire mais la
     file des connexions ne se vidait plus (p95 de la connexion 903 ms à 320, 2,3 s à 400 ; CH-E10) :
     sur un vCPU, la part de processeur des calculs suit leur nombre de fils. Quatre fils rendent la
     connexion à son niveau d'avant (185 ms à 320, 493 à 400).
   - **Preuve** : deux tests, sans seuil de temps. Sur un exécuteur à un seul fil (comme le fil de
     travail d'Actix), une tâche légère ne faisait **aucun** tour pendant une vérification ; elle en
     fait maintenant (`crypto::tests`). Sur un vrai serveur Actix à un fil, avec le vrai hacheur, une
     requête légère envoyée pendant une connexion répondait **après** elle (415 µs après) ; elle répond
     maintenant **pendant** (`http/tests/fil_de_travail.rs`).
   - **Effet mesuré, et limite** : sur un seul vCPU, le calcul ne coûte pas moins de processeur ; il
     cesse seulement de faire attendre les autres requêtes derrière lui (accueil p95 à 400 : 38 ms au
     lieu de 441 ; hors PDF : 130 au lieu de 274). En contrepartie, le PDF, qui partage maintenant le
     cœur avec les fils de calcul hors du fil de travail, ralentit sous saturation (2 s à 400 au lieu
     de 0,5). Le palier tenu ne change pas (400). Le gain porte surtout sur la latence pendant une
     vague de connexions (lundi matin, essais de mots de passe), que le banc ne joue pas : une
     connexion par visite de 32 s.
2. **Coupures de connexions gardées ouvertes : cause vérifiée.** Le serveur ne réglait pas
   `keep_alive` ; le défaut d'actix-http 3.13.5 est de 5 s (`keep_alive.rs`). L'échéance est calculée
   sur l'horloge d'actix, mise à jour toutes les 500 ms (`date.rs`) : une connexion silencieuse est
   donc fermée **entre 4,5 et 5 s** après la réponse. Un client qui la réutilise à cet instant envoie
   sa requête sur une connexion que le serveur ferme : « EOF » côté client, rien dans le journal du
   serveur. k6 rejoue de lui-même un `GET` coupé, pas un `POST` ni un `DELETE`.
   - **Reproduction, puis disparition, sur le même binaire** (seule `DF_HTTP_KEEP_ALIVE_S` change ;
     machine du banc, gabarit 1 vCPU et 1 Go ; un palier de 15 s de montée et 60 s tenus) :

     | Passage | keep_alive | Réflexion | Utilisateurs | Requêtes | Erreurs | dont « EOF » |
     |---|---:|---|---:|---:|---:|---:|
     | A2 | 5 s (l'ancien défaut) | 4,5 à 5 s | 160 | 3 200 | **8 (0,25 %)** | 6 : 4 `DELETE /session`, `POST /clients`, `POST /devis/{id}/envoi` |
     | B2 | 120 s (le nouveau défaut) | 4,5 à 5 s | 160 | 3 203 | **0** | 0 |
     | C (témoin) | 5 s | 2 à 4 s | 80 | 2 413 | 0 | 0 |
     | A | 5 s | 5 s exactement | 80 | 1 603 | 0 | 0 |
     | B | 120 s | 5 s exactement | 80 | 1 603 | 0 | 0 |

     Les deux erreurs d'A2 qui ne sont pas des « EOF » en découlent (devis créé puis relu sur un client
     dont la création venait d'être coupée : 404). Le témoin C le confirme : sans silence dans la bande
     de fermeture, pas de coupure, même à 5 s. Le passage A aussi : un silence de 5 s exactement tombe
     **après** la fermeture ; le client voit la connexion fermée avant de s'en servir et en ouvre une
     autre. Seuls les silences de la bande 4,5 à 5 s coupent ; avec une réflexion de 2 à 5 s, un sixième
     des silences y tombe, d'où les 0,05 à 0,37 % du premier passage. Six coupures contre zéro sur
     environ 3 200 requêtes : si la cause était ailleurs, en voir zéro en B2 aurait une chance sur 400.
     Un test le rejoue aussi sans le banc (`http/tests/keep_alive.rs` : un `POST` après 6 s de silence
     sur une connexion gardée ouverte échouait, « Broken pipe », au réglage d'avant).
   - **Correction** : `keep_alive` lu de **`DF_HTTP_KEEP_ALIVE_S`**, **120 s** par défaut (0 désactive,
     3 600 au plus ; vide : le défaut ; illisible : refus de démarrer, 78). La règle : le serveur garde
     une connexion silencieuse **plus longtemps** que ses clients, pour que ce soit toujours le client
     qui la ferme. `client_request_timeout` (5 s) n'est pas réglé : il ne borne que les en-têtes de la
     **première** requête d'une connexion (`h1/dispatcher.rs`, minuteur armé une seule fois), il ne joue
     pas sur une connexion réutilisée ; l'A/B le confirme (zéro coupure en B2 sans y toucher).
   - **Pourquoi 120 s — hypothèses, non vérifiées chez l'hébergeur** (le compte alwaysdata n'est pas
     sondé, et nous ne connaissons pas de page de sa documentation qui donne ce délai ; CH-E6) : en
     production, le client du programme est le **relais HTTP d'alwaysdata**, pas le navigateur. On
     suppose qu'il ferme une connexion amont inactive **en moins de 120 s** (les relais courants le
     font en une minute environ), ou qu'il ne la réutilise pas ; dans les deux cas, plus aucune
     coupure de ce genre. Si le relais garde ses connexions amont plus longtemps, la valeur se règle
     sans recompiler (`DF_HTTP_KEEP_ALIVE_S`, jusqu'à une heure). Côté banc, k6 ne ferme jamais de
     lui-même une connexion inactive et ne reste pas silencieux plus de 5 s : 120 s suffisent. Coût :
     une connexion silencieuse gardée ouverte est un descripteur et quelques Kio ; rien de mesurable
     sur 1 Go.

## Traduction prudente : combien d'utilisateurs par jour ?

Le banc mesure un **débit** : au dernier palier tenu (400, gabarit à 1 Go, après correction),
**562 visites par minute** en moyenne sur tout le palier (574 avant correction), soit environ
**34 000 visites par heure**, chacune avec un devis créé, émis et téléchargé. Hypothèses (écrites
ici, discutables) :

- **H1** — un utilisateur actif fait au plus **5 visites** de ce genre un jour chargé ;
- **H2** — l'heure la plus chargée porte **25 %** des visites de la journée ;
- **H3** — une visite réelle coûte **3 fois** une visite du banc (devis plus longs, pages et fichiers
  de l'écran, factures à venir, base plus grosse après des mois d'usage) ;
- **H4** — le vCPU d'un serveur loué à 5 € est **2 fois** moins rapide qu'un cœur du poste de mesure
  (cœur partagé, fréquence plus basse).

Utilisateurs actifs par jour ≈ 34 000 ÷ 3 (H3) ÷ 2 (H4) ÷ (5 × 25 %) (H1, H2) ≈ **4 500** ; au
palier confortable de 320 (471 visites par minute), ≈ 3 800. La correction ne change pas ce chiffre. On retient **de l'ordre de 3 000
utilisateurs actifs par jour** sur ce gabarit. Vu autrement : un robot du banc
enchaîne un écran toutes les 3,5 s, une personne plutôt toutes les 30 s ; les 400 robots représentent
donc bien plus que 400 personnes connectées en même temps. Ce chiffre est un **ordre de grandeur**,
pas une promesse.

## Disque : 50 Go, combien de comptes ?

Le disque de **50 Go est une hypothèse** du gabarit : le banc ne le limite pas. Ce qui suit sépare
ce qui est **mesuré** (fin du passage à 1 Go, `rapports/charge/20261120T155653Z/occupation.txt`,
après `VACUUM ANALYZE`) de ce qui est **estimé**.

**Mesuré** — 640 comptes, 3 825 clients, 3 818 devis de deux lignes, 3 815 documents émis :

| Table | Lignes | Octets (index compris) | Par ligne |
|---|---:|---:|---:|
| `document_emis` (contenu figé à l'émission) | 3 815 | 10 289 152 | ≈ 2,7 Ko |
| `ligne_devis` | 7 636 | 1 679 360 | ≈ 220 o |
| `devis` | 3 818 | 1 400 832 | ≈ 370 o |
| `client` | 3 825 | 1 048 576 | ≈ 270 o |
| `session` (passagères) | 4 478 | 1 720 320 | — |
| `compte` + `entreprise` | 640 + 640 | 540 672 | ≈ 0,8 Ko par compte |

Base entière : **25 Mo** ; dossier de données de PostgreSQL : **87 Mo**, dont 32 Mo de journal (WAL)
et la part fixe d'une installation neuve. **Un devis émis de deux lignes, avec son client, occupe
environ 3,8 Ko.** Les fichiers PDF ne sont **pas** stockés : ils sont refaits à chaque demande depuis
le contenu figé. Aucun logo dans le banc.

**Estimé** (hypothèses, à revoir avec les vrais usages) :

- **D1** — un document réel pèse **10 Ko** (dix lignes au lieu de deux, mentions plus longues ; ≈ 2,6
  fois la mesure) ; les factures, à venir, pèsent autant qu'un devis ;
- **D2** — un compte actif émet **2 documents par jour ouvré**, 250 jours par an, soit 500 par an :
  **≈ 5 Mo par compte et par an** ; plus, une fois, son logo : **jusqu'à 2 Mo** (logo courant et
  image figée à l'émission, 1 Mio au plus chacun, une seule copie par image distincte) ;
- **D3** — sur 50 Go, on réserve **5 Go** au système et au programme, **2 Go** au journal et à la marge
  de PostgreSQL, et **la moitié du reste aux sauvegardes** sur la même machine : **≈ 20 Go pour la base**.

Soit **≈ 4 000 « comptes-années »** avant saturation : par exemple **4 000 comptes actifs pendant un
an**, ou **400 comptes gardés dix ans** (les documents émis ne s'effacent pas : obligation de
conservation). Avec un logo par compte, retrancher au plus 2 Mo par compte (1 000 comptes : 2 Go).
Le disque ne sera donc pas la première limite au lancement ; il deviendra un sujet de suivi
(alerte d'occupation, sauvegardes hors de la machine) avant le processeur seulement pour un service
gardé de longues années.

## Limites de l'exercice

- **Données fictives** : comptes neufs, deux lignes par devis, pas de logo, base de 25 Mo ; des mois de données
  réelles grossiront les listes et le suivi.
- **Réseau local** : aucune latence ni perte réseau, pas de TLS (porté par l'hébergeur en production),
  pas de pages ni de fichiers statiques chargés (le banc n'appelle que l'API).
- **Machine partagée** : poste de développement sous WSL ; le cœur réservé partage son cœur physique
  avec un autre fil (hyperthreading) et d'autres projets tournaient (charge du poste entre 0,6 et 2,4
  au début des paliers avant correction, entre 0,6 et 3,5 après, relevée ci-dessus) ; aucun autre gate lourd en même temps (verrou).
- **Départs groupés** : tous les utilisateurs d'un palier démarrent dans les mêmes 15 s et ne font
  que 2 ou 3 visites chacun ; leurs écrans tombent donc en partie en même temps, et les vagues du
  processeur viennent aussi de là, pas seulement de la saturation.
- **Paliers courts** (60 s tenus) : ni fuite de mémoire lente, ni effet de la purge des comptes en
  attente, ni sauvegarde de la base pendant la charge.
- **Périmètre** : pas d'inscription, pas de remise par courriel, pas de lien public ni de facture
  (pas encore livrée au premier passage ; livrée depuis, avec les paiements, les avoirs, l'acompte,
  la copie, l'export et la fermeture, et **toujours hors du scénario** au passage final).

## Rejouer

```bash
bash harness/gate-lourd.sh bash harness/charge/charge.sh
```

Non bloquant, hors `ci.sh`, une dizaine de minutes une fois les binaires release compilés (plus le
temps d'attente du verrou). Sorties : `rapports/charge/<date>/` (`tableau.md`, résumés k6 par palier,
relevés, journal de la machine). Le banc **ne touche ni la base partagée du harnais ni aucun
hébergeur** ; il retire à la fin la machine qu'il a créée.
