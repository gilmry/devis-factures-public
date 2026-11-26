---
livrable: Plan de gestion des vulnérabilités
projet: Devis-Factures
persona: Architecte (BMAD)
version: 0.4 (à valider ; amendée le 2026-11-18 après le rapport de validation, correction A6 ; puis avec l'architecture v0.7 ; puis le 2026-11-19 avec l'architecture v0.9, ce que la fabrication a établi)
rédigé_le: 2026-11-18
signature_humaine:
  validé_par:
  rôle:
  date:
  version_validée:
---

# Plan de gestion des vulnérabilités — Devis-Factures

*Gabarit : `foyer/bmad/livrables/plan-vulnerabilites.template.md`. Répond à CyFun® 2025 ID.RA-08.1 et ID.RA-08.2 (identifiants seuls). Niveau visé : Essential (ADR-014).*

**État de ce plan** : écrit en conception, avant tout code ; **v0.4 : le plancher tourne depuis S0.2** (2026-11-19) et ses rapports sont lus ici (§ 1 bis, § 2). Ce qui reste une proposition est marqué « non instancié ». Trois rubriques attendent un humain et sont marquées **[À décider]** : le responsable, le canal de signalement, l'applicabilité du CRA (question T7).

**Amendé le 2026-11-18** (reprise de Carnet comme gabarit, ADR-015). (1) Les versions des bibliothèques du socle sont celles que fige Carnet ; elles entrent dans le périmètre de ce plan dès le portage. (2) Tailwind n'est plus dans la chaîne ; les outils du client généré y entrent. (3) Les gates F1 et P1 sont renommés FIS1 et PRO1. (4) Carnet garde des **exceptions d'audit** pour son générateur de PDF (lu dans son ADR-018) : **aucune exception n'est reprise avec le code** ; chacune se redécide ici, par un humain, avec une échéance (question T13). Le socle de la première version ne porte pas ce générateur, donc aucune exception. (5) La politique de signalement de Carnet (`SECURITY.md`) sert de modèle ; le responsable et le canal restent à nommer (T7).

**Amendé le 2026-11-18 (v0.2)**, après le rapport de validation (`07-validation.md`, correction A6) et l'architecture v0.6. (1) Le § 4 a un **délai propre au cœur homologable** (ADR-016, point 6 bis). (2) Le § 5 a une **procédure d'avertissement en cas de violation de données** et un **registre des violations** ; le délai n'est plus « non affirmé » : c'est la valeur **E1** de la part d'exploitation du profil (ADR-016, points 3 et 10), sous les réserves qui y sont écrites (qualité de sous-traitant du service : question R11 ; ordonnances non lues ; guichet de l'autorité inconnu : pièce C3). (3) Deux dépendances neuves entrent dans le périmètre : `zip` (copie des données, ADR-018) et `jiff` avec sa base des fuseaux embarquée (date d'émission, ADR-016, point 3) ; aucune n'est dans le cœur.

**Amendé le 2026-11-18 (v0.3)**, avec l'architecture v0.7 (PRD v0.4). (1) Une dépendance neuve entre dans le périmètre, si elle n'est pas déjà dans l'arbre : `unicode-normalization`, pour plier les accents de la recherche (FR-025), dans `adaptateurs`, hors du cœur. L'export pour le comptable (ADR-020) n'en ajoute aucune : il reprend `zip` et écrit son CSV sans bibliothèque. (2) Une **seconde surface ouverte sans compte** entre dans les cibles des analyses dynamiques et de la relecture externe (T11) : le lien de consultation d'une facture (ADR-019), avec son compteur de fichiers contre l'épuisement du service par le rendu.

**Amendé le 2026-11-19 (v0.4)**, avec l'architecture v0.9 (section « Ce que la fabrication a établi »). (1) Les outils réellement instanciés remplacent les propositions au § 2 ; `cargo deny` est remplacé, l'analyse statique **manque** et doit revenir (E44). (2) Nouveau **§ 1 bis** : les dépendances entrées par la fabrication et les **avis relevés, à trier en revue de jalon** (22 avis Rust et 3 npm « high » en B0a ; 28 et 3 au dernier rapport). (3) Mesures de sécurité établies par le code et qui entrent dans le périmètre de la relecture externe (T11) : isolation **fermée par défaut**, accès de plateforme à **motifs énumérés**, garde au démarrage, TLS exigé vers la base et le serveur d'envoi. (4) Le **module de mesure du kit** (foyer#28) est dans le programme livré, éteint par défaut : il doit en sortir. (5) `SECURITY.md` existe (S0.14) ; responsable et canal restent à nommer (T7).

## 1. Périmètre

| Dans le périmètre | Détail |
|---|---|
| Le code du produit | Programme Rust (domaine, application, adaptateurs, HTTP), migrations SQL, pages et îlots |
| Les dépendances Rust | Tout ce que fige `Cargo.lock`, dépendances indirectes comprises |
| Les dépendances npm | Chaîne de construction du frontend (Astro, Svelte, Vite, `openapi-typescript`, `openapi-fetch`) et harnais (Playwright) : tout ce que figent les fichiers de verrouillage |
| Les images de conteneur des gates | Images publiques utilisées par le harnais |
| La chaîne Rust | Version figée par `rust-toolchain.toml` |
| La configuration | En-têtes, CSP, réglages de session (v0.4 : variables `DF_…`, table d'`AGENTS.md`) |
| Le cœur homologable | Crates `coeur` (aucune dépendance) et `coeur-adaptateurs` (`coeur` seul) : **aucune bibliothèque externe** (v0.4 ; la règle « version exacte, aucun chemin hors du cœur » bloque dans `verify`, HOM1) ; son lecteur de profils est écrit sans bibliothèque |
| Le module de mesure du kit (v0.4) | Routes `/api/personnes`, `/api/mesure/compteurs` **sans session**, table globale `personnes`, flux vers OpenBao, montés si `DF_CHIFFREMENT` est posée (absente par défaut) ; dépendances `aes-gcm`, `base64`, `reqwest`. **Doit sortir du programme livré avant la première instance en ligne** (architecture v0.9) ; tant qu'il y est, ses avis comptent comme ceux du programme |

| Hors périmètre | Pourquoi | Qui en répond |
|---|---|---|
| Système, PostgreSQL, serveur frontal de l'hébergeur | Hébergement infogéré : le projet ne les administre pas | L'hébergeur, à désigner (T4) ; ses avis sont à suivre |
| Le prestataire d'envoi de courriels | Tiers | Le prestataire, à désigner (T3) |
| Le prototype Next.js (`prototype/` après B0, ADR-004) | Référence d'écrans, non maintenu, **jamais déployé** | Personne : ses dépendances ne sont pas suivies. S'il devait être déployé, ce plan serait à revoir d'abord |
| Les téléphones et navigateurs des utilisateurs | Hors de la main du projet | L'utilisateur ; le produit ne suppose pas un navigateur sain (CSP, pas de secret gardé côté écran) |

## 1 bis. Ce que la fabrication a fait entrer, et les avis relevés (v0.4)

**Dépendances entrées dans le périmètre** (Sprint 0 à 2.1 ; versions figées par `Cargo.lock` et les verrous npm) : Rust, programme livré : `argon2`, `sha2`, `rand`, **`lettre` 0.11.23** (envoi SMTP, rustls et ring), `utoipa`, `jiff` 0.2.46 avec **`jiff-tzdb` 0.1.10** (tzdata **2026f**, embarquée ; dans `adaptateurs` seulement, hors du cœur), `sqlx` avec `tls-rustls-ring-webpki`, et celles du module de mesure ; Rust, tests : `jsonschema`. npm, livré : Astro, Svelte, `openapi-fetch` (paquet `frontend/`) ; npm, chaîne : `openapi-typescript`, Vite ; harnais : Playwright 1.49 (Chromium), axe-core 4.10.3. Outils du plancher : gitleaks 8.30.1, cargo-cyclonedx 0.5.10, cargo-audit 0.23.0, cyclonedx-npm 7.0.1 (empreintes vérifiées). `unicode-normalization` et `zip` ne sont pas encore entrés (3.5, 1.5).

**Avis relevés, à trier en revue de jalon** (procédure du § 3, délais du § 4, **comptés depuis la détection**) :

| Relevé | Rust (`cargo audit`) | npm (`npm audit`) |
|---|---|---|
| B0a, 2026-11-19, sur le verrou du kit (E11, constat de S0.2) | 22 avis (actix-http, actix-web, actix-files, rustls, h2, zstd, rsa…) | 3 « high » (vite, devalue, source-map-js ; outils de construction de l'îlot d'exemple ; ils reviennent par `frontend/`, ligne suivante) |
| Dernier rapport du plancher lu, commit `7fc1418`, 2026-11-19 06:15, **avant** le retrait du domaine d'exemple (`rapports/plancher/dependances.json`, non suivi par git ; base RustSec du 2026-11-18) ; **à rejouer à la tête** pour la revue | **28 avis** : actix-files (1), actix-http (6), actix-web (1), h2 (1), **lettre (6)**, libsqlite3-sys (1), rsa (1), rustls (5), rustls-webpki (1), webpki-roots (1), zstd et zstd-sys (2), zstd-safe (2) | **3 « high »** (devalue, source-map-js, vite) et 1 « moderate » (astro) |

Ce qui est fixé ici, sans trancher à la place d'un humain : (1) le tri suit le § 3 avis par avis, **atteignabilité d'abord** (programme livré, chaîne de construction, harnais, ou rien : un paquet présent au verrou sans être compilé dans le binaire `server`) ; (2) la gravité retenue, et toute **acceptation de risque**, sont écrites par un humain, jamais par un agent (§ 4) ; (3) le délai court depuis le **2026-11-19** : un avis retenu « haute » bloque la livraison au-delà du **2026-12-19**, un avis retenu « critique » ou exploité bloque tout de suite ; (4) **monter une version est une décision à part** (ADR-015, « Conséquences » : les versions sont celles de Carnet), prise dans la revue, story par story s'il le faut ; (5) le dossier de preuves de chaque revue porte le rapport et le commit trié. Rien de cela ne retient la fabrication en cours ; tout cela retient la première instance en ligne.

**Mesures de sécurité établies par le code** (à relire par T11 ; détail : architecture v0.9, Couche 3) : isolation par propriétaire **fermée par défaut dans les deux modes** ; accès hors propriétaire dans une transaction de plateforme ouverte pour un **motif énuméré** (`Identite`, `Inscription`, `EnvoiCourriels`), que la politique nomme ; mode `sans_role` par défaut (le login y est propriétaire des tables : une injection pourrait retirer la politique) ; refus de démarrer sur un login superutilisateur ou `BYPASSRLS` ; TLS exigé vers la base (`DF_DB_TLS=exige`) et vers le serveur d'envoi ; corps borné à 64 Kio ; `no-store` sur l'API et les pages de `/app/` ; refus de démarrer qui nomme la variable, jamais sa valeur ; journal d'une ligne par requête, motif de route seulement.

**Responsable du plan** : **[À décider]** (T7). **Suppléant** : **[À décider]**. Porteur quasi seul : sans suppléant, la mesure compensatoire est l'automatisation du §7 et la règle « un gate bloquant rouge arrête la livraison ».

## 2. Identifier

| Source | Outil proposé | Quand |
|---|---|---|
| Inventaire des composants | SBOM CycloneDX (Rust et npm) | À chaque build ; archivé à chaque gate review |
| Vulnérabilités des dépendances Rust | `cargo audit` (base RustSec) | À chaque poussée ; **et une fois par semaine sans changement de code** |
| Licences, sources et doublons Rust | `cargo deny` (proposé) ; **v0.4 : remplacé** par le rapport des licences tiré des deux inventaires CycloneDX (E11) ; sources et doublons ne sont pas suivis | À chaque poussée |
| Vulnérabilités des dépendances npm | `npm audit` sur les fichiers de verrouillage | À chaque poussée ; hebdomadaire |
| Secrets dans le dépôt | `gitleaks` | À chaque poussée (crochet local et CI) |
| Défauts du code | `cargo clippy` en mode strict ; analyse des injections SQL sur les requêtes écrites à la main | À chaque poussée. **v0.4 : non instancié** (E44) ; **le code doit revenir** : d'abord en rapport dans le plancher, avant la revue de jalon qui suit le Sprint 1 |
| Images de conteneur | `trivy` | Hebdomadaire. **v0.4 : non instancié** ; avec la forge (E45) |
| Comportement du service en marche | Analyse dynamique sur les flux critiques FC-1 à FC-5 | À chaque jalon |
| Signalements de l'extérieur | Canal du §6 | En continu |
| Avis des fournisseurs | Hébergeur, prestataire d'envoi, annonces de sécurité de Rust et d'Actix | Lus à chaque gate review |

Les versions exactes des outils sont figées dans le harnais et écrites dans chaque rapport, avec le commit et la date.

**v0.4, ce qui tourne** (plancher, S0.2 ; `harness/plancher.sh`) : inventaires CycloneDX 1.6 (Rust : celui du binaire `server`, qui tire toutes les crates ; npm : les paquets livrés, `frontend/`) ; `cargo audit` et `npm audit` ; gitleaks sur l'arbre **hors** `prototype/` et sur **tout l'historique git, prototype compris** (ADR-004 amendée) ; un secret trouvé est bloquant. La date d'un rapport est **celle du commit**, son numéro de série en est tiré, et le rapport dit si l'arbre était modifié (E13) ; l'analyse des dépendances nomme l'état de la base d'avis. Le balayage hebdomadaire et les propositions de mise à jour de la forge attendent la forge (rien n'est poussé, E45).

## 3. Analyser

Pour chaque vulnérabilité trouvée, trois questions, dans l'ordre :

1. **Est-elle atteignable ?** Le composant est-il dans le programme livré, ou seulement dans la chaîne de construction ou le harnais ? La fonction touchée est-elle appelée ?
2. **Qu'expose-t-elle ici ?** Par ordre de gravité pour ce produit : les données d'un professionnel vues par un autre (cloisonnement) ; la prise d'un compte ; la fuite des fiches clients (données de tiers sans compte) ; plus tard, l'altération d'un document émis ou d'un numéro ; l'envoi de courriels au nom d'autrui ; l'arrêt du service.
3. **Est-elle exploitée ?** Exploitation connue ou code d'attaque public.

La gravité retenue part du score publié (CVSS) et se corrige par ces trois réponses. La correction, dans un sens ou dans l'autre, est **écrite et motivée** dans le suivi : on ne baisse pas une gravité sans dire pourquoi.

Suivi : une entrée par vulnérabilité dans le suivi de tickets du dépôt (étiquette `securite`), avec la source, la gravité retenue, la décision, l'échéance. Une vulnérabilité non corrigée du service en ligne se traite en ticket **privé**.

## 4. Délais de traitement

| Gravité retenue | Délai de correction | Effet sur les gates |
|---|---|---|
| Critique, ou exploitée | **7 jours** | Bloque toute livraison tout de suite |
| Haute | **30 jours** | Bloque la livraison au-delà du délai |
| Moyenne | **90 jours** | Rapport de jalon |
| Basse | Backlog, revue à chaque jalon | Rapport de jalon |

- Le délai court à partir de la détection.
- **Accepter un risque** au lieu de corriger se fait par écrit (ticket, ou ADR si c'est durable), avec une date de réexamen, et par un humain : jamais par un agent.
- Corriger en production passe par les gates et, s'il y a une migration de schéma, par le point d'arrêt habituel. Une faille critique ne dispense pas du retour arrière prévu.
- Si la correction n'existe pas encore chez l'éditeur : mesure d'attente (désactiver la fonction, filtrer l'entrée), écrite dans le ticket.

### 4 bis. Délai propre au cœur homologable (v0.2)

Le cœur de facturation (calcul, profils embarqués, émission, facturation, rendu de la facture, émission certifiée) a sa propre version et son empreinte (ADR-016, point 6 bis ; contrôle HOM1). Une fois un profil livré **raccordé** à un dispositif d'émission certifiée, toute nouvelle version du cœur demande une nouvelle homologation, dont l'étude réglementaire dure trois mois (compl. 2.1, repris à l'ADR-016, point 6 bis). Un correctif du cœur ne peut donc pas tenir les délais du § 4 en production.

| Situation | Délai de correction | Ce qui est obligatoire en attendant |
|---|---|---|
| **Aucun profil livré raccordé** (cas actuel : le Niger est « requis, non raccordé ») | **Ceux du § 4**, sans différence | Rien de plus ; le contrôle HOM1 rapporte le changement du cœur |
| **Un profil livré raccordé** | **[Choix]** (1) Une **atténuation hors du cœur** (filtrer l'entrée avant l'interface du cœur, désactiver la fonction exposée, restreindre la route) **dans le délai du § 4** selon la gravité ; (2) le correctif du cœur **préparé et proposé à l'homologation dans ce même délai** ; (3) mise en production du nouveau cœur **à réception de l'attestation**, par l'arbitrage humain que demande toute nouvelle version du cœur (Couche 6 de l'architecture) | L'atténuation, écrite et éprouvée par un test `@security` dans le ticket ; un réexamen chaque semaine jusqu'à l'attestation |
| **Critique ou exploitée, sans atténuation possible hors du cœur** | Pas de délai tenable dans le cœur | **Arbitrage humain immédiat** (responsable du plan et PO) : suspendre l'émission des documents certifiés par le service le temps de l'homologation (le professionnel recourt alors au moyen de secours que le dispositif prévoit, ADR-016, point 6), ou accepter le risque par écrit avec une date. Jamais par un agent |

**Ce qui réduit l'exposition** : les dépendances du cœur sont minimales et figées (ADR-016, point 6 bis) ; chaque dépendance du cœur est listée avec sa source d'avis et suivie au balayage hebdomadaire comme les autres ; le rapport HOM1 de chaque gate review dit combien de changements du cœur attendent une homologation.

## 5. Communiquer

| Qui | Quand | Par qui |
|---|---|---|
| Les deux PO | Toute vulnérabilité critique ou haute, à la détection | Le responsable du plan |
| Les professionnels dont les données ont pu être vues ou modifiées (comptes ouverts ou fermés) | Dès qu'une violation de données personnelles est qualifiée ; **au plus tard dans le délai E1** du profil de chaque compte touché | Le responsable du plan, par la procédure du § 5 bis (commande de la story 8.1, file des courriels) |
| L'autorité de protection des données | Pour les données dont le service est **responsable** (les comptes) : « sans délai » (loi n° 2022-59, art. 83, compl. 4.1) | Le responsable du plan. **Le guichet n'est pas connu** depuis la suppression de l'autorité (pièce C3) : la procédure note la tentative et son résultat ; ce plan n'affirme aucune notification possible aujourd'hui |
| L'hébergeur, le prestataire d'envoi | Si la faille vient de chez eux ou les touche | Le responsable du plan |

### 5 bis. Violation de données : procédure d'avertissement et registre (v0.2)

**Ce qui fait foi pour le délai** : la valeur **E1** de la part d'exploitation du profil du pays de chaque compte touché (`profils/<code du pays>.exploitation.toml` ; ADR-016, points 3 et 10). Pour le Niger, E1 porte le délai que la loi n° 2022-59 (art. 86) fixe au **sous-traitant envers le responsable : 72 heures** au plus après la détection, valeur citée de l'ADR-016, point 10. **Deux réserves restent ouvertes** et ne sont pas tranchées ici : la **loi en jeu** (texte de 2022 lu dans une reproduction tierce ; ordonnances n° 2024-16, 2024-29 et 2026-30 non lues) et la **qualité du service** (sous-traitant pour les fiches clients, responsable pour les comptes : **question R11**, au juriste). Si E1 est « non renseigné » pour un pays, l'avertissement part **sans attendre**, et le rapport le dit.

**Déroulé**, compté depuis la détection (T0) :

| # | Étape | Qui | Trace |
|---|---|---|---|
| 1 | **Détection** : alerte, signalement (§ 6), constat dans les journaux. Ouverture d'un ticket **privé**, étiquettes `securite` et `violation`, heure T0 | Quiconque constate ; le responsable du plan est prévenu tout de suite | T0 dans le ticket |
| 2 | **Qualification** : des données personnelles sont-elles touchées ? Quel **périmètre** (tables, identifiants de lignes ou toutes, période) ? Première mesure pour arrêter la fuite | Responsable du plan | Périmètre écrit dans le ticket, sous la forme qu'attend la commande de 8.1 |
| 3 | **Comptes touchés** : la commande d'exploitation de la story 8.1 rend la liste des comptes et, pour chacun, le délai E1 de son profil ; **le plus court gouverne l'échéance** de l'étape 4 | Responsable du plan | Rapport de la commande (identifiants de comptes seulement) |
| 4 | **Avertissement de chaque professionnel touché** : la commande dépose un message au texte fixé par gabarit (texte à valider avec R11), un par compte, à l'adresse du compte, ou à son adresse de contact s'il est fermé (ADR-017) ; avant l'échéance de l'étape 3 | Responsable du plan, sur confirmation | Heure de dépôt de chaque avertissement ; heure d'envoi lue dans la file des courriels |
| 5 | **Autorité** : pour les données dont le service est responsable, notification « sans délai » ; guichet inconnu (pièce C3) : la tentative et son résultat sont notés | Responsable du plan | Date, voie, réponse, ou motif d'impossibilité |
| 6 | **Correction et clôture** : par le § 4 (et le § 4 bis si le cœur est touché) | Responsable du plan | Lien vers la correction |

**Registre des violations** : la liste des tickets `violation`, exportée à chaque gate review avec les rapports. Chaque entrée porte : T0 ; nature ; périmètre ; données touchées par catégorie (pas les données elles-mêmes) ; comptes touchés (nombre et identifiants) ; délai E1 retenu ; heure de chaque avertissement ; notification à l'autorité (ou motif) ; mesures prises ; décision de clôture. **Aucune donnée personnelle en clair** dans le registre. Une violation sans donnée personnelle s'y inscrit aussi, avec la mention « aucune donnée personnelle ».

**Exercice** : la story 8.1 rejoue le déroulé sur une base d'essai et mesure le temps de T0 au dernier avertissement déposé, comparé au délai E1. **[Choix]** L'exercice est passé une fois avant la première instance à données réelles, puis à chaque jalon.

**Responsable** : celui du plan, **[À décider]** (T7). Tant qu'il n'est pas nommé, la procédure existe mais personne n'en répond : c'est une condition de l'arbitrage « données réelles ».

**Règlement européen sur la cyber-résilience (CRA) : applicable ? [À décider]** (T7). Le produit est un service gratuit visant d'abord le Niger ; son applicabilité n'est pas établie ici et dépend notamment de sa mise à disposition dans l'Union. Si la réponse est oui, les obligations de signalement s'ajoutent à cette section.

## 6. Divulgation coordonnée (CVD)

- **Fichier `SECURITY.md` à la racine** : v0.4 : **créé par S0.14**, repris de Carnet ; il renvoie au signalement privé de la forge en attendant le canal (T7).
- **Canal de signalement** : **[À décider]** (T7). Proposition : une adresse électronique dédiée, lue par le responsable et son suppléant, et le signalement privé de la forge si le dépôt devient public.
- **Engagements proposés** : accusé de réception sous **5 jours ouvrés** ; échange de bonne foi avec la personne qui signale ; publication coordonnée, au plus tard **90 jours** après le signalement, plus tôt si la correction est en ligne.
- **Ce que le projet demande** : pas d'accès aux données d'autrui au-delà de la preuve, pas d'interruption du service.
- Tant que le service n'est pas en ligne avec de vrais utilisateurs, cette section est préparée, pas active.

## 7. Automatiser (niveau Essential)

| Automatisme | Où | Effet |
|---|---|---|
| Plancher à chaque poussée : SBOM, secrets, `cargo audit`, `cargo deny`, `npm audit` | Crochet `pre-push` local et CI | Secret détecté ou vulnérabilité critique : **bloquant** ; le reste en rapport. v0.4 : `cargo deny` remplacé (§ 2) ; le crochet `pre-push` existe et joue la suite complète, **non installé** sur le poste (aucune poussée prévue, E43) ; sur la forge, plancher et `verify` sur toute branche (E47), workflow jamais joué (E45) |
| Balayage hebdomadaire sans changement de code | CI planifiée, sur la branche principale | Ouvre un ticket si une vulnérabilité nouvelle touche une dépendance déjà en place |
| Propositions de mise à jour des dépendances | Outil de la forge | Une proposition par mise à jour de sécurité ; passe par tous les gates |
| Rapports horodatés | Archivés à chaque gate review | Preuve : commit, date, version de l'outil |
| Gates propres au projet | `verify` | FIS1 (aucune valeur propre à un pays hors d'un profil, ADR-016 ; amendé le 2026-11-18), PRO1 (toute table métier porte le propriétaire et sa politique), HOM1 (empreinte du cœur, en rapport), G2 étendu (aucun code ni migration ne désactive les déclencheurs des tables en ajout seul, ADR-017) |

**Contrainte du projet** : les minutes de CI sont comptées. La suite complète tourne **en local** avant chaque poussée ; en CI, le plancher tourne partout, la suite complète sur la branche principale seulement. Le balayage hebdomadaire est court (analyse des fichiers de verrouillage, sans build).

**Ce que l'automatisation ne voit pas** : une faille de logique (un cloisonnement oublié, par exemple). Elle est couverte par les tests `@security` de chaque story et par le test d'accès croisé du gate `integration`, pas par ce plan.

## 8. Exemple

*Cas inventé, pour montrer le déroulé. Aucune vulnérabilité réelle n'est décrite ici.*

1. **Identifier.** Un lundi, le balayage hebdomadaire signale un avis publié sur une bibliothèque Rust utilisée par l'adaptateur HTTP, score publié « haute ». Un ticket privé s'ouvre, étiquette `securite`.
2. **Analyser.** Atteignable ? Oui, la bibliothèque est dans le programme livré, et la fonction touchée traite les corps de requête. Qu'expose-t-elle ? L'arrêt du service par une requête forgée ; pas d'accès aux données. Exploitée ? Pas d'attaque connue. Gravité retenue : **haute**, inchangée, motif écrit.
3. **Délai.** 30 jours. Les deux PO sont prévenus le jour même.
4. **Corriger.** La version corrigée existe. La proposition de mise à jour passe tous les gates en local, puis en CI. Pas de migration : livraison par la phase L, sans point d'arrêt.
5. **Vérifier.** Le balayage suivant ne signale plus rien ; le rapport est archivé avec le commit.
6. **Communiquer.** Aucune donnée touchée : pas d'information aux utilisateurs. Le ticket est fermé avec la date, la version et le lien vers le rapport.

*Variante* : si aucune version corrigée n'existait, mesure d'attente (borne plus stricte sur la taille des corps, déjà prévue par l'architecture), écrite dans le ticket, et réexamen chaque semaine.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
