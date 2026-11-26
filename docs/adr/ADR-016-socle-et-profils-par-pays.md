# ADR-016 — Socle commun et profils par pays

- **Statut** : en deux parts
  - **Cadre : accepté.** Mandat de Gilles Maury, 2026-11-18 (registre `PROJET.md`, bloc « Mandat ») : le réglementaire se construit en un socle commun et des ajustements par pays qui coulissent ; aucune valeur propre à un pays hors de son profil ; le Niger est le premier profil.
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury.
- **Amendée le 2026-11-18** (amendement 1) après le complément de recherche `docs/conception/06-complement-recherche.md`. Changent : la source des valeurs, la colonne « État » du profil du Niger (code général des impôts 2026 lu), l'arrondi (P2, question R7 remplacée), les régimes et l'interdiction faite au forfait (P3, nouvelle garantie G8), les groupes de taxation (P4), les mentions (P7), les types de documents (facture d'acompte), les prélèvements (P9 : trois natures, net à payer, deux prélèvements activés), l'émission certifiée (point 6 : deux voies, homologation par version, nouveau point 6 bis « cœur homologable »), le point 7 (le service numérote, le dispositif certifie), l'avoir (P13), les données personnelles (nouveau point 12), le Sénégal (candidat de troisième profil), une section « Positionnement ». Ce qui n'est pas cité ici est inchangé.
- **Amendée le 2026-11-18** (amendement 2) après le rapport de validation (`docs/conception/07-validation.md`), corrections B2, B5, A2, A5 et A8. Changent : les homonymes (« point M1 à M9 », comme le PRD v0.3) ; la garantie G1 (un seul chemin de suppression, à l'échéance d'un compte fermé : ADR-017) ; un paramètre **P14 « Fuseau »** (point 3) ; une **part d'exploitation** du profil, hors du cœur homologable, avec un paramètre **E1** (délai d'avertissement d'une violation de données) ; au point 5, la **correspondance entre la colonne « État » et la confiance**, la règle de la date par valeur et la forme d'une valeur dans le fichier ; les tables des points 10 et 11 (lignes P14 et E1) ; le point 12 (renvois à E1 et à l'ADR-017). Ce qui n'est pas cité ici est inchangé.
- **Amendée le 2026-11-19** (amendement 3, avec l'architecture v0.8, alignement sur le backlog v0.6), sans changer le mécanisme : la **part d'exploitation** (fichier `profils/<code du pays>.exploitation.toml`, paramètre E1) est fabriquée par la story **S0.21** (Sprint 13, juste avant 8.1, son premier usage), et non par S0.15, qui écrit et valide le seul fichier `profils/<code du pays>.toml` (P1 à P14) ; le fichier d'exploitation est **obligatoire** pour tout profil du catalogue, même sans valeur renseignée (refus de démarrer sans lui ; choix du Scrum Master, repris ici). Points 3 et 5, et « Conséquences », se lisent ainsi.
- **Amendée le 2026-11-19** (amendement 4, architecture v0.9, ce que la fabrication a établi), sans changer le mécanisme : **point 6 bis** : les crates du cœur s'appellent `coeur` (bibliothèque standard seule, aucune dépendance : le lecteur des profils y est écrit sans bibliothèque, V2-E8) et `coeur-adaptateurs` (profils embarqués) ; la phrase « le reste du domaine les reprend du cœur, jamais l'inverse » **tient** : `domaine → coeur` est la seule dépendance permise au domaine, et le texte borné et l'identifiant de création réécrits dans `domaine` (E40, S1V2-E12) doivent revenir au cœur (architecture v0.9, « Ce que la fabrication a établi », décision E12). **Point 3 (P14)** : la base des fuseaux embarquée est celle de `jiff-tzdb` 0.1.10, **tzdata 2026f** (et non la 2026e du poste citée plus haut), sans effet sur `Africa/Niamey` ni `Europe/Paris` (V2-E14) ; la version servie sera inscrite dans l'instantané (S0.19).
- **Remplace** : ADR-013 (place réservée aux règles fiscales, forme des sommes non modélisée).
- **Source des valeurs** : `docs/conception/06-referentiel-reglementaire.md` (noté « 06 § n ») et `docs/conception/06-complement-recherche.md` (noté « compl. n.m », par son point et sa sous-section). **Là où le complément contredit le 06, le complément prime** (06, limite L5). Aucune autre source pour une valeur réglementaire ; aucune n'est posée ici sans l'une des deux. **Seule exception, qui n'est pas une valeur réglementaire** (amendement 2) : le fuseau P14, donnée géographique, lu dans la base IANA des fuseaux horaires installée sur le poste de rédaction (tzdata **2026e**).
- **Avertissement repris du 06 et du complément** : recherche documentaire, **non validée par un comptable ni un juriste**. Cette validation est une pièce de l'arbitrage « passage à des données réelles » ; elle ne bloque pas la fabrication.

## Homonymes à ne pas confondre

Le sigle « C1 » désigne deux choses, et le mot « point » quatre. Cette fiche écrit toujours le nom complet :

- **point M1 à M9** : les neuf points du PRD (§ « Les neuf points M1 à M9 »), autrefois « à confirmer par le comptable ». Les versions de cette fiche antérieures à l'amendement 2 les appelaient « point C1 à C9 » : c'est le même objet, renommé par le PRD v0.3 pour lever l'homonymie ;
- **pièce C1 à C3** : les trois constats du 06 (§ 17.1), pièces de l'arbitrage « données réelles » (homologation, lieu de conservation, données personnelles) ;
- **contrôle C1 du kit** : un contrôle du `verify` du kit (contrat présent), sans rapport ;
- **point 1 à 12** (sans autre mot) : les sections de la décision ci-dessous ; **compl. 1 à 6** : les points du complément de recherche.

## Contexte

L'ADR-013 tenait une place vide : aucun type de somme, aucune devise, aucun taux, aucun numéro, tant qu'un comptable n'avait rien confirmé. Le mandat lève cet interdit et le remplace par une règle de rangement : **une règle vaut partout (socle) ou vaut pour un pays (profil), et rien d'un pays ne s'écrit ailleurs que dans son profil.**

Le 06 montre que le socle réellement commun est mince (§ 13, § 14) : monnaie sans décimale dans l'UEMOA, base hors taxe, obligations comptables de l'OHADA. Deux pays qui partagent monnaie, droit commercial et directive de TVA diffèrent sur les taux, les identifiants, la forme du numéro, les prélèvements et le dispositif de certification. Le complément le confirme sur un troisième pays, le Sénégal (compl. 5), et ajoute deux besoins communs : un **net à payer distinct du total toutes taxes** (retenue de TVA par les clients publics au Niger et au Sénégal) et un **droit sur l'encaissement** paramétrable (trois timbres de quittance de structure différente). Le découpage ci-dessous en tire la conséquence.

## Décision proposée

### 1. Trois sortes de règles, jamais mélangées

| Sorte | D'où elle vient | Où elle vit | Exemple |
|---|---|---|---|
| **Garantie du socle** | Principe commun à tous les pays instruits (06 § 13, § 15, § 16 ; compl. 5) | Le code du domaine | Un document émis ne change plus |
| **Valeur de profil** | Une section du 06 ou du complément, avec confiance et date d'effet | Le fichier de profil du pays | Taux normal de TVA ; **une interdiction** (ce que le document d'un régime ne peut pas porter) |
| **Défaut du socle** | Un standard de l'industrie (06 § 16), là où le droit du pays se tait ou ne départage pas | Le code du domaine, **nommé comme défaut**, remplaçable par une valeur de profil | Mode d'arrondi |

Une quatrième chose n'est pas réglementaire du tout : les **défauts de produit** (registre, « Défauts annoncés »). Ils ne sont pas dans les profils.

### 2. Ce que le socle garantit partout

| # | Garantie | Fondement | Comment elle est tenue |
|---|---|---|---|
| G1 | **Un document émis ne change plus**, et ne se supprime pas **avant l'échéance de conservation d'un compte fermé** ; alors, par un seul chemin (amendement 2) | 06 § 13.1 (AUDCIF art. 20, 22-2°) ; 06 § 7 ; § 15 ; § 16 ; compl. 2.1 (arrêté n° 00473, art. 22 : inaltérabilité) | Table des documents émis en ajout seul : la base refuse **toujours** toute modification, et toute suppression **sauf** celle de la tâche d'effacement, sous des conditions qu'elle vérifie elle-même sur ses données (compte fermé, échéance passée, document plus cité : ADR-017, point 4) ; empreinte du contenu figé |
| G2 | **Une facture émise se corrige par un avoir** rattaché à elle, jamais par retouche ; annuler, c'est émettre un avoir total | 06 § 13.1 (art. 20) ; 06 § 7 ; § 14 ; § 15 ; § 16 ; compl. 2.1 (circulaire n° 67 du 2 sept. 2025 : seul moyen) ; compl. 5 (Sénégal) | L'avoir est un type de document du socle ; ses mentions, son motif, son plafond et son sens d'écriture viennent du profil (P13) |
| G3 | **Référence unique, chronologique et continue par émetteur** | 06 § 6 ; § 13.1 (art. 15, 16, 22-3°) ; § 15 ; compl. 5 (art. 447-I-5) | Le socle garantit l'unicité, l'absence de trou et l'ordre des dates ; **qui attribue le numéro est un paramètre du profil** (point 7) |
| G4 | **Instantané** : un document émis porte tout ce qu'il faut pour être relu, sans rien relire ailleurs | 06 § 13.1 (art. 22-7°) ; § 12 | Point 5 |
| G5 | **Conservation** : un document émis reste lisible pendant la durée du profil, même après la fermeture du compte | 06 § 9 ; § 13.1 (art. 24) ; § 15 ; compl. 4.3 ; compl. 5 | Durée et lieu lus du profil ; l'effacement avant l'échéance est impossible par le produit et refusé par la base ; mécanisme, échéance et tâche d'effacement : ADR-017 |
| G6 | **Calcul en entiers d'unité mineure**, par un seul algorithme, côté service seulement | 06 § 1 ; § 16 (ISO 4217, Peppol § 9) ; compl. 2.1 (montants entiers vers le module) | Point 4 |
| G7 | **Une valeur non renseignée ne s'affiche pas et ne se calcule pas** | 06 § 17.3 | Le profil la porte comme « non renseignée, à valider » ; le type l'exprime, ce n'est ni zéro ni vide. Seule exception : un **défaut du socle** nommé (l'arrondi), tracé comme tel dans l'instantané |
| G8 | **Ce qu'un profil interdit ne s'émet pas** (nouvelle) | Niger : compl. 1.2, 3.1 (art. 808-2-i, 832-c : délit de mention de la TVA par un non-assujetti) ; Sénégal : compl. 5 (art. 448-2 : interdiction écrite) | Le profil porte, par régime, une liste d'**interdictions** (point 4, fin). Trois barrières : le type (un régime qui ne facture pas la taxe n'a aucun champ de taxe) ; un **contrôle de l'instantané avant de le sceller** (refus nommé, rien n'est émis) ; la suite commune, qui porte un cas `@security` par interdiction |

L'état de paiement d'une facture (point M5) n'a aucune section dans le 06 ni dans le complément. C'est un **défaut de produit**, pas une règle : état déduit, jamais gardé, en comparant les paiements enregistrés au **net à payer attendu** de l'instantané (point 4, étape 8 ; c'est le total dû quand aucune retenue ne s'applique) : « non payée », « payée en partie », « payée ».

### 3. Le tableau des paramètres d'un profil

Chaque paramètre est **daté** (point 5) et porte sa confiance. « Section source » renvoie au 06 et au complément.

| # | Paramètre | Ce qu'il porte | Section source |
|---|---|---|---|
| P1 | **Monnaie** | Code ISO 4217, **nombre de décimales**, sigle d'affichage, place du sigle, séparateurs ; monnaie de facturation imposée, et conditions d'une autre monnaie | 06 § 1, § 16 ; compl. 2.1 |
| P2 | **Arrondi** | Règle légale si elle existe : **niveau** (ligne, total), **unité** (l'unité mineure ou un multiple), **base de la taxe** (par ligne ou sur le total hors taxe d'un même traitement), **mode** (au plus proche, troncature, ou non renseigné) ; arrondi du net à payer en espèces (pas, plus petite pièce). À défaut : défaut du socle | 06 § 2, § 16 ; compl. 2.1 |
| P3 | **Régimes de l'émetteur** | Liste des régimes, avec nom et synonymes d'affichage ; pour chacun : facture-t-il la taxe, mention à porter s'il ne la facture pas, traitement imposé par le dispositif, **interdictions** (G8) | 06 § 4, § 15 ; compl. 1.2, 3.1, 5 |
| P4 | **Taxe sur la valeur ajoutée** | Traitements de taxe : taux (décimal exact), libellé, champ d'application en clair, **code attendu par le dispositif d'émission** (s'il y en a un) ; traitements déclarés mais non proposés ; « exonéré » et sa mention ; exigibilité et mention liée | 06 § 4, § 13.3, § 15 ; compl. 1.2, 2.1 |
| P5 | **Identifiants de l'émetteur** | Liste de types (nom, obligatoire ou non, sur quels documents, format si connu), références bancaires ; **déclarations de l'émetteur** qui déclenchent un prélèvement (par exemple « vend comme grossiste ») | 06 § 5.1, § 13.2, § 14, § 15 ; compl. 1.2 |
| P6 | **Identifiants et qualités du client** | Idem, avec la distinction professionnel ou particulier quand elle est connue, et les **qualités** qui déclenchent une retenue (par exemple « État ou démembrement ») | 06 § 5.1, § 14, § 15 ; compl. 1.2 |
| P7 | **Types de documents et mentions** | **Types offerts** (devis, facture, facture d'acompte, avoir) ; par type et par régime : liste ordonnée de mentions, libellé exact quand le texte l'impose | 06 § 5.1, § 5.2, § 7, § 13.2, § 15 ; compl. 2.1, 3.1 |
| P8 | **Numérotation** | Qui attribue (le service ou le dispositif) ; échelle ; séries permises ; masque ; préfixes par type | 06 § 6, § 14, § 15 ; compl. 6.1 n° 15 |
| P9 | **Prélèvements additionnels** (liste **ouverte**) | Pour chacun : **nature** (ajouté au dû à l'émission ; retenu par le client au paiement ; droit sur l'encaissement), libellé à porter, assiette (hors taxe ou toutes taxes), taux, montant fixe, **barème par tranches ou par critères** (nature de l'opération, identifiant de l'acheteur présent ou non), seuils, condition (moyen de paiement, déclaration de l'émetteur, qualité du client), qui le retient, mention imposée, état « actif » ou « déclaré, inactif » | 06 § 3.2, § 14 ; compl. 1.2, 3.1, 5 |
| P10 | **Paiement** | Délai par défaut et plafond, pénalités, indemnité forfaitaire, mentions liées ; **taux d'intérêt légal, daté par année** | 06 § 10, § 15 ; compl. 3.1 |
| P11 | **Conservation** | Durée, point de départ, **lieu** exigé, obligations annexes | 06 § 9, § 13.1, § 15 ; compl. 4.3 |
| P12 | **Dispositif d'émission certifiée** | Mode (point 6) et **voies** de raccordement ; état de raccordement ; types de documents concernés et leurs codes ; ce que renvoie le dispositif ; règle hors connexion ; formats de rendu exigés ; obligations de l'éditeur (clôtures, archivage) ; règle d'homologation ; date d'obligation par catégorie d'émetteur ; **textes d'avertissement et mention de non-raccordement** (rédigés par le produit, pas tirés d'un texte) | 06 § 8, § 14, § 15 ; compl. 2.1 |
| P13 | **Avoir** | Mentions propres, **motif obligatoire ou non**, **plafond du cumul** (aucun ; par total ; par total et par traitement de taxe et par prélèvement), contenu permis (mêmes client, objet, articles, traitements), **pièces exigées** selon le type de client, **registre des avoirs** exigé et ses colonnes, préalable, sens d'écriture des montants | 06 § 7, § 14, § 16 ; compl. 2.1 |
| P14 | **Fuseau** (amendement 2) | Nom de la zone dans la base IANA des fuseaux horaires ; il fixe la **date calendaire** d'une émission, d'un paiement et d'une échéance de conservation | Base IANA (tzdata) ; ce n'est pas une valeur réglementaire |

**La part d'exploitation du profil** (amendement 2, correction A5). Le profil embarqué dans le cœur homologable entre dans son empreinte (point 6 bis) : y ranger une règle d'exploitation lierait sa révision à une homologation. Le profil d'un pays a donc **deux fichiers** : `profils/<code du pays>.toml` (P1 à P14, dans le cœur et son empreinte) et `profils/<code du pays>.exploitation.toml` (**hors du cœur**, embarqué dans le programme, avec sa propre empreinte, lu par un adaptateur hors du cœur). Le fichier d'exploitation est **obligatoire** pour tout profil du catalogue, même sans valeur renseignée : sans lui, le service refuse de démarrer (amendement 3). Il est écrit et validé par la story **S0.21**, pas par S0.15 (amendement 3). Les deux suivent la même forme de valeur (point 5) et le même contrôle FIS1 : la règle « aucune valeur propre à un pays hors de son profil » vaut pour les deux, et **aucune valeur d'exploitation n'est écrite dans le code** (la story 8.1 ne code pas de délai). La part d'exploitation n'a aujourd'hui qu'un paramètre :

| # | Paramètre | Ce qu'il porte | Section source |
|---|---|---|---|
| E1 | **Délai d'avertissement d'une violation de données** | Le délai au plus dans lequel le service, sous-traitant pour les fiches clients, prévient le professionnel responsable, compté depuis la détection ; « non renseigné » si le droit du pays n'est pas instruit | compl. 4.1 (pour le Niger) |

Ne sont **pas** des paramètres de profil : les seuils de chiffre d'affaires des régimes (le professionnel déclare son régime, le service ne le déduit pas ; compl. 6.1 n° 7 montre d'ailleurs que les seuils du Niger se mesurent hors taxe pour le réel et toutes taxes pour le forfait) ; la réservation de la commande publique au réel (compl. 1.2, art. 134 : elle ne règle aucun document) ; la langue et le format des dates (catalogue de textes, Q8) ; **le cadre des données personnelles** (point 12) : il pèse sur l'exploitation du service et sur son hébergement, pas sur le calcul d'un document. **Deux exceptions, dites comme telles** : une pièce que le dispositif exige sur un avoir (P13) ; le délai d'avertissement d'une violation, qu'un programme doit appliquer compte par compte (E1, dans la part d'exploitation). Le reste du cadre (formalité, correspondant, transfert, registre) reste hors des profils : c'est de l'organisation et de l'hébergement, pas une valeur qu'un programme applique.

**Le fuseau (P14, amendement 2, correction A8).** Il n'est ni dans le 06 ni dans le complément : ce n'est pas une valeur réglementaire mais une donnée géographique, tirée de la base IANA des fuseaux horaires (point 10, point 11). **Qui convertit** : le cœur homologable **ne lit pas l'horloge** et n'a aucune dépendance de fuseau ; il reçoit la date calendaire d'émission comme une entrée de son interface. Elle est calculée hors du cœur par l'adaptateur `Horloge` (crate `adaptateurs`), dans le fuseau P14 du profil de l'émetteur, avec la bibliothèque **`jiff`** et sa base IANA **embarquée** dans le programme (**[Choix]** : le service ne dépend pas de la base installée chez l'hébergeur ; Carnet n'a que `time`, sans base des fuseaux). L'instantané inscrit le nom du fuseau et la version de la base qui ont servi. Un nom de fuseau inconnu de la base embarquée est un refus de démarrer nommé (S0.15).

### 4. Le type monétaire

- **`Monnaie`** : code et nombre de décimales. Elle ne se construit **que depuis un profil** ; aucun constructeur public à partir d'un littéral.
- **`Montant`** : un entier signé d'unités mineures et sa `Monnaie`. **0 décimale pour XOF, 2 pour EUR** (06 § 1, § 15, § 16) : le nombre est lu, jamais supposé. **Aucun nombre flottant**, nulle part.
- **`Taux`** : décimal exact (entier et échelle, jusqu'à 6 décimales), parce que le 06 contient 5,5 % et 2,1 % (§ 15) et 5,3637 % (§ 10).
- **Opérations permises** : additionner et soustraire deux montants de même monnaie (une monnaie différente est un refus, pas une conversion) ; multiplier un montant par une `QuantiteExacte` ou par un `Taux`, sur un intermédiaire exact large, avec **un seul arrondi** à la fin. L'interdit « aucune opération sur une quantité » de l'ADR-013 est levé.
- **[Choix]** bornes techniques : un montant tient en 15 chiffres d'unités mineures, ce qui reste exact dans un navigateur ; un prix unitaire s'exprime en unités mineures entières (un prix plus fin que l'unité mineure est hors de la première version). Ce choix évite au Niger la scission de ligne que la circulaire n° 0001 de 2022 impose aux prix à décimales (compl. 2.1), **pour une quantité entière** ; avec une quantité à virgule, le net de ligne s'arrondit au franc, et la façon de le transmettre au module (scission ou non) est à valider avec l'interface (compl. 2.2).
- **En base** : un entier long et le code de la monnaie, jamais de décimal ni de valeur par défaut. **Dans le contrat** : un entier d'unités mineures et le code ; le nombre de décimales accompagne le code pour que l'écran affiche sans table en dur.

**Chaîne de calcul du socle** (ordre du 06 § 3.1 ; arrondis du § 16, Peppol § 9, et du profil P2), exécutée par le service seul. Amendée : neuf étapes au lieu de huit.

1. brut de ligne = prix unitaire × quantité (exact) ;
2. net de ligne = brut moins la remise de ligne, **arrondi une fois** au niveau et à l'unité du profil (P2) ;
3. total hors taxe = somme des nets ;
4. par traitement de taxe : base = somme des nets concernés ; taxe = base × taux, **arrondie une fois** selon le mode du profil (P2) ;
5. total toutes taxes ;
6. prélèvements de nature « ajouté au dû à l'émission », chacun sur son assiette, arrondi une fois ;
7. **total dû** (ce que le document appelle « montant total dû par le client ») ;
8. retenues de nature « retenu par le client au paiement » dont la condition est remplie à l'émission (qualité du client) : **net à payer attendu** = total dû moins ces retenues. **Champ distinct, absent quand aucune retenue ne s'applique** ; il sert à l'état de paiement ; son impression sur le document suit P7 ;
9. arrondi du net à payer en espèces : champ distinct, tracé, à zéro tant que le profil n'en déclare pas.

Les **droits sur l'encaissement** (troisième nature de P9) ne sont pas dans cette chaîne : ils naissent d'un **paiement enregistré** (point 5), selon son moyen et son montant, et ne touchent jamais le total facturé ni un document émis.

**Défaut du socle pour l'arrondi** (standard, 06 § 2 et § 16 ; ce n'est la règle d'aucun pays instruit) : au plus proche, la demie s'éloignant de zéro ; arrondi par ligne puis par traitement sur la somme des nets. Un profil qui porte un élément de règle légale remplace l'élément correspondant, et seulement lui : au Niger, le niveau, l'unité et la base sont au profil, **le mode reste au défaut** tant qu'il n'est pas départagé (point 10, question R7). L'instantané dit, élément par élément, ce qui vient du profil et ce qui vient du défaut.

**Régime qui ne facture pas la taxe** (socle, par le type) : ni choix de taux, ni ligne de taxe, ni taux, ni montant de taxe ; son document ne porte que le traitement que le profil lui impose. **Ce qu'il peut écrire de la taxe dépend du profil** : la fixture France imprime « TVA non applicable, art. 293 B du CGI » pour la franchise ; le profil du Niger **interdit** au forfait toute mention de la TVA (G8, point 10). **Interdictions** (G8) : le contrôle porte sur **tout ce que le service écrit** (libellés, totaux, mentions, gabarit). **Limite nommée** : il ne lit pas le texte libre saisi par le professionnel (désignations, notes) ; l'écran le prévient, rien de plus.

### 5. Dates d'effet et instantané

- **Chaque valeur d'un profil est datée** : « en vigueur du … au … », avec sa section source et sa confiance (« établi », « recoupé », « non renseigné »). Une valeur dont la source ne donne pas la date de début ne reçoit pas de date inventée : elle est marquée « constatée au » avec la date de l'état lu.

**Forme d'une valeur dans le fichier de profil, et correspondance avec la colonne « État »** (amendement 2, correction B5). La story S0.15 écrit le fichier du profil (P1 à P14), et la story S0.21 le fichier d'exploitation (E1), d'après les tables des points 10 et 11 ; cette section lui dit, sans choix à faire, ce que devient chaque cellule « État ».

*Les champs d'une valeur.*

| Champ | Valeurs | Obligatoire |
|---|---|---|
| `origine` | `source` (valeur réglementaire ou géographique, tirée d'une source) ; `choix` (marquée **[Choix]** dans les tables, ou choix d'une fixture) ; `defaut_du_socle` (marquée **[Choix du socle]**, ou un élément d'arrondi au défaut) ; `produit` (texte ou état du service : P12, état de raccordement et textes d'avertissement) | Toujours |
| `source` | La section du 06 ou du complément (ou « tzdata 2026e » pour P14) | Si `origine = source` |
| `confiance` | **`etabli`**, **`recoupe`**, **`non_renseigne`** : les trois seules | Si `origine = source` |
| `nature_source` | `texte_2026` ; `texte_anterieur` ; `support` ; `usage` ; `referentiel` (le 06 sans autre précision) ; `extrait` (06 § 15) ; `norme` (ISO 4217, tzdata) | Si `origine = source` |
| `reserve` | Texte court : ce que la confiance ne dit pas (maintien non confirmé, position à valider, lecture à valider) | Si la cellule en porte une |
| `en_vigueur_du`, `en_vigueur_au` | Dates calendaires, quand la source donne une **entrée en vigueur** | L'un de ces deux groupes, si `origine = source` |
| `constatee_au` | Date de l'état lu, quand la source ne donne pas d'entrée en vigueur | |
| `texte_du` | Date de signature ou de publication du texte cité, **pour information** : ce n'est **pas** une date d'effet et elle ne sert jamais à résoudre une valeur | Si la source la donne |
| `decide_par` | La fiche qui fait le choix (par exemple « ADR-016, point 10 ») | Si `origine` ≠ `source` |
| `etat` (prélèvements, P9) | `actif` ; `declare_inactif` : **ce n'est pas une confiance** | Pour P9 |
| `propose` (traitements, P4) | `oui` ; `non` (« déclarés, non proposés ») | Pour P4 |

La validation de S0.15 (et, pour le fichier d'exploitation, celle de S0.21) refuse : une valeur sans `origine` ; une valeur `source` sans `source`, `confiance`, `nature_source` et l'un des deux groupes de dates ; une valeur `choix`, `defaut_du_socle` ou `produit` sans `decide_par`. **Une valeur `choix`, `defaut_du_socle` ou `produit` n'a pas de confiance** : elle n'est pas « non renseignée », elle se calcule et s'affiche selon ce qu'elle dit (c'est ce qui garde les listes vides de la fixture France). Seule `confiance = non_renseigne` déclenche G7.

*Correspondance, fragment par fragment.* Une cellule « État » peut nommer plusieurs sous-valeurs (« 2026 ; groupe : support ») : **chaque sous-valeur prend la ligne du fragment qui la nomme** ; « idem » reprend la cellule de la ligne au-dessus ; une cellule qui ne nomme qu'un état vaut pour toutes les valeurs de sa ligne. Les explications qui suivent un fragment (« rien ne s'imprime », « lève la question du sens », « contredit 06 § 3.2 », « corrige 06 § 2 », « interdiction du profil, contrôlée ; pas un défaut », « informatif », « son absence change le taux du précompte », renvois à une question) ne changent pas la correspondance : elles vont dans `reserve` quand elles disent une limite, sinon nulle part. Deux tournures ont un sens fixe : « **en attendant, …** » (P9, un seul timbre par facture) est une valeur `defaut_du_socle`, `decide_par` « ADR-016, point 10 » ; « **non proposée en première version** » (P1, autre monnaie) se lit comme `propose = non`.

| Fragment de la colonne « État » | `origine` | `confiance` | `nature_source` et `reserve` | Date |
|---|---|---|---|---|
| **2026** (et « 2026 : actif », « interdiction : 2026 », « mention : 2026 », « NIF : 2026 », « taux : 2026 », « 2026 pour le numéro unique », « 2026 (remplace … ») | source | **établi** | `texte_2026` | Code général des impôts 2026 : `en_vigueur_du` **2026-01-01** (ordonnance n° 2025-22, art. 5, compl. 1). Arrêtés n° 000150, 000155, 000160 : `texte_du` 2026-05-04, `constatee_au` 2026-11-18 (aucune entrée en vigueur lue) |
| **texte antérieur** (et « texte antérieur (2025) », « numéro gardé par le logiciel : texte antérieur ») | source | **établi** | `texte_anterieur` ; réserve « maintien sous le code 2026 non confirmé » (compl. 2, réserve générale ; le complément note lui-même « établi (texte lu), maintien … non confirmé ») | `texte_du` = date du texte cité sur la ligne ; `constatee_au` 2026-11-18 |
| **support** (et « groupe : support », « groupe H : support », « types : support ») | source | **recoupé** | `support` ; réserve « guide ou formulaire de l'administration, non normatif » | `constatee_au` 2026-11-18 |
| **recoupé** (et « recoupé (un exemple, pas une règle écrite) », « rattachement à l'acquit : recoupé », « mention : recoupé ») | source | **recoupé** | `referentiel` ; la parenthèse va en réserve | `constatee_au` 2026-11-18 |
| **établi** (06, France ; « durée : établi », « rectificative : établi ») | source | **établi** | `referentiel` | `constatee_au` 2026-11-18, sauf date d'entrée en vigueur donnée sur la ligne |
| **établi (extrait)** (France) | source | **établi** | `extrait` ; réserve « extrait du 06 § 15, à relire avant d'être gravé dans un produit » | Idem |
| **établi (ISO 4217 du 17/09/2026)** | source | **établi** | `norme` | `constatee_au` 2026-09-17 (date de la liste lue) |
| **établi (norme)** (P14, tzdata) ; **établi (reproduction tierce, version de 2022)** (E1) | source | **établi** | `norme` pour P14 ; `referentiel` pour E1, avec sa réserve | P14 : `constatee_au` 2026-11-18. E1 : `texte_du` 2022-12-16, `constatee_au` 2026-11-18 (le texte lu ne porte pas de date d'entrée en vigueur, compl. 4.1) |
| **établi (droit OHADA)**, « RCCM : établi (droit OHADA) » | source | **établi** | `referentiel` | `constatee_au` 2026-11-18 |
| **établi avec la réserve du § 10 ; informatif** (taux d'intérêt légal) | source | **établi** | `referentiel` ; réserve « réserve du 06 § 10 ; valeur annuelle 2026, la période exacte n'est pas lue » | `constatee_au` 2026-11-18 (le 06 § 10 dit « valeur annuelle » sans bornes ; aucune date n'est posée) |
| **absence établie dans les textes lus** (« aucune formule imposée », « devis et pro forma hors certification », « absence de liste : établie ») | source | **établi** | celle du texte lu ; réserve « absence dans les textes lus » (06, méthode, point 3) ; la valeur est « aucune » | `constatee_au` 2026-11-18 |
| **non renseigné** (et toutes ses variantes : « non renseigné, à valider », « non renseignés », « interface … non renseignée », « coût : non renseigné », « portée du lieu … non renseigné », « conditions non renseignées », « formats : non renseigné », « lieu : non renseigné ») | source | **non renseigné** | celle de la ligne ; la suite de la cellule va en réserve | `constatee_au` 2026-11-18 |
| **non renseigné : [Choix du socle] …** (P8 séries, P13 sens des montants) ; **non renseigné : défaut du socle pour chaque élément** (France, P2) ; P2 « mode » | deux valeurs : la valeur réglementaire est `source`, **non renseigné** ; ce qui s'applique est `defaut_du_socle`, `decide_par` « ADR-016, point 4 » (arrondi) ou « point 10 » (P8, P13) | non renseigné (la première) | — | `constatee_au` 2026-11-18 |
| **aucun texte trouvé : champs libres** (P7 conditions, P10) | source | **non renseigné** | réserve « aucun texte trouvé » ; le profil n'impose rien ; les champs libres de l'émetteur restent les siens (ce ne sont pas des valeurs du profil : G7 ne les touche pas) | `constatee_au` 2026-11-18 |
| **état au 31/12/2025, champ 2026 non relu** | source | **non renseigné** | réserve « état au 31/12/2025, champ 2026 non relu » | `constatee_au` 2026-11-18 |
| **non établi** (« qui le retient … non établi ») ; **non trouvées** (« liste et dispense non trouvées ») ; **non arbitrée** (« assiette non arbitrée ») | source | **non renseigné** pour l'élément nommé ; les autres éléments de la ligne gardent la confiance de leur source : pour la taxe sur les paiements en numéraire, taux et seuil sont **établis** (06 § 3.2), l'assiette seule est non renseignée | — | `constatee_au` 2026-11-18 |
| **liste : celle du 06 (la rectificative n'est pas dans l'édition lue)** (P4, exonérations) | source | **établi** | `referentiel` (06 § 4) ; réserve « rectificative d'août 2026 non intégrée » | `constatee_au` 2026-11-18 |
| **« par contribuable » : 06 § 6** (P8) | source | **établi** | `referentiel` ; le 06 § 6 le donne « établi pour “par assujetti” » | `constatee_au` 2026-11-18 |
| **non renseigné (non instruit)** (E1, fixture France) | source | **non renseigné** | réserve « non instruit » | `constatee_au` 2026-11-18. **Priorité** : « non renseigné » l'emporte sur « non instruit » ; la ligne « non instruit » ci-dessous ne vaut que pour une cellule qui nomme une valeur (liste vide, aucun, non offerte) |
| **actif**, **active** | — | — | `etat = actif` | — |
| **inactif**, **inactive**, « → inactif » | — | — | `etat = declare_inactif` : **un état de prélèvement, pas une confiance** ; chaque élément du prélèvement garde la confiance de son propre fragment | — |
| **déclarés, non proposés** | — | — | `propose = non` ; les codes gardent la confiance de leur fragment (support : recoupé) | — |
| **usage constaté, pas une norme ; [Choix]** (P1 sigle) | **choix** | — | `decide_par` « ADR-016, point 10 » ; l'usage relevé (06 § 1) va en réserve | — |
| **cumul retenu**, « cumul : position du complément, à valider » | source (les mentions, chacune établie) ; le cumul lui-même est **choix**, `decide_par` « ADR-016, point 10 », réserve « position du complément, à valider » | établi (les mentions) | — | celle des mentions |
| **la seconde phrase est une lecture, à valider** (P4, « toujours hors taxe ou toutes taxes ») | **choix** pour la seconde phrase, `decide_par` « ADR-016, point 10 » ; la première phrase suit « 2026 » | — | réserve « lecture de l'Architecte, à valider » | — |
| **déclarée par l'émetteur**, « déclarées par l'émetteur par document », « déclarée sur la fiche client » | sans effet sur la confiance : c'est qui saisit le déclencheur | — | — | — |
| **apportés par le dispositif : absents tant qu'il n'est pas raccordé** | source (la liste de l'arrêté n° 000155 suit « 2026 ») | établi | réserve « absents tant que P12 n'est pas raccordé » | celle de « 2026 » |
| **sans objet tant que non raccordé** (P13 préalable) | source | **établi** | `texte_anterieur` ; réserve « sans objet tant que P12 n'est pas raccordé » | comme « texte antérieur » |
| **jeu d'essai du profil** (P2, exemple officiel) | **pas une valeur du profil** : il va dans le fichier des **valeurs attendues** du profil, avec sa source et la confiance de son texte (établi, texte antérieur) | — | — | — |
| **—** (P12, état « requis, non raccordé ») et les textes d'avertissement de P12 | **produit** | — | `decide_par` « ADR-016, point 6 » ; textes : « à valider (R1) » | — |
| **non instruit** (France : « liste vide », « aucun », « aucune », « non offerte », « le reste : non instruit (aucun) ») | **choix** (de la fixture), `decide_par` « ADR-016, point 11 » ; la valeur est celle qu'écrit la table (liste vide, aucun, non offert) | — | réserve « non instruit » | — |
| **les numéros d'articles changent au 01/01/2027** (France, P3) | la mention actuelle : `en_vigueur_au` **2026-12-31** ; puis une seconde valeur `en_vigueur_du` 2027-01-01, **non renseigné** | | | |
| **depuis le 01/09/2026** ; dates d'obligation de P12 France (01/09/2026, 01/09/2027) | source | celle de la ligne | — | `en_vigueur_du` à la date écrite. « 2027 pour les petites entreprises » (P5, P6 France) n'a pas de jour : réserve, aucune date posée |

**Une sous-valeur sourcée à la fois par le code de 2026 et par un arrêté** (par exemple P5, P7, P9) prend la règle la plus prudente : `constatee_au` 2026-11-18, avec le `texte_du` de l'arrêté ; elle ne prend `en_vigueur_du` 2026-01-01 que si **le code seul** l'établit. Une ligne qui cumule deux listes (P7 : arrêté et article du code) les écrit comme deux valeurs, chacune avec sa règle.

Après écriture, S0.15 vérifie mécaniquement que **chaque cellule « État » distincte** des points 10 et 11, hors des lignes E1, trouve sa ligne dans ce tableau ; S0.21 fait de même pour les lignes E1 ; une cellule nouvelle (révision de cette fiche) ajoute sa ligne ici d'abord.

*Résoudre une valeur à une date.*

- `en_vigueur_du D1` (et `en_vigueur_au D2`) : la valeur vaut pour toute date de D1 à D2 ; avant D1, c'est la valeur précédente du même paramètre qui vaut, ou « non renseigné » s'il n'y en a pas.
- `constatee_au D` : **pas de borne basse**. La valeur vaut pour toute date, avant comme après D, jusqu'à la date de début d'une valeur suivante. Raison : le service ne date aucun document dans le passé ; une date antérieure à D ne se présente que dans un test, qui doit le dire. L'instantané inscrit « constatée au D ».
- Une révision du profil qui donne plus tard l'entrée en vigueur d'une valeur « constatée au » remplace `constatee_au` par `en_vigueur_du` : c'est une révision ordinaire, sans effet sur les documents déjà émis.

**La confiance ne change aucun calcul**, sauf `non_renseigne` (G7) : « établi » et « recoupé » se calculent et s'impriment de la même façon. Elle se lit avec la valeur (profil, instantané) ; elle dit à un comptable ce qu'il doit relire en premier.
- **Un profil publié ne se réécrit pas** : toute modification crée une **révision** numérotée ; l'historique git en est l'archive.
- **Quelle date choisit les valeurs** : la **date d'émission** du document ; pour une retenue ou un droit né au paiement, la date du paiement. Un brouillon se calcule avec les valeurs du jour, à titre indicatif, et se recalcule à l'émission.
- **L'instantané** d'un document émis contient (amendement 2 : plus la date d'émission dans le fuseau P14, le nom du fuseau et la version de la base qui ont servi, et la **durée de conservation P11** résolue à cette date, que la base garde aussi dans la colonne `conservation_mois`, ADR-017) : le code du profil, sa révision et son empreinte ; **la version et l'empreinte du cœur de facturation** (point 6 bis) ; **les valeurs résolues qui ont servi** (monnaie et décimales, traitements et leurs codes, mentions, prélèvements, éléments d'arrondi en disant pour chacun « profil » ou « défaut du socle ») ; l'identité de l'émetteur et du client à cet instant, avec les déclarations et qualités qui ont déclenché un prélèvement ; les lignes ; tous les montants calculés, dont le net à payer attendu s'il existe ; ce que le dispositif d'émission a renvoyé, s'il y en a un.
- **Un paiement enregistré** garde de même les valeurs qui ont servi aux droits et retenues nés au paiement. Il ne modifie jamais la facture (G1).
- **Un document émis ne se recalcule jamais.** L'affichage, le fichier, l'export lisent l'instantané et rien d'autre. Une révision ultérieure du profil ne touche aucun document émis. Une valeur de profil reconnue fausse se corrige par une révision ; les documents déjà émis avec elle se corrigent, s'il le faut, par des avoirs, sur décision humaine.

### 6. Point d'extension « émission certifiée »

Quatre modes (06 § 8.4), portés par le paramètre P12 et servis par un port `EmissionCertifiee` (un adaptateur par dispositif et par voie) :

| Mode | Ce que fait le dispositif | Exemple |
|---|---|---|
| **aucun** | Rien : le service émet seul | — |
| **machine ou module** | Un logiciel **homologué**, relié à un module de contrôle, obtient un code et des éléments de sécurité ; **le logiciel garde son numéro d'ordre** | Niger, 06 § 8 ; compl. 2.1, 6.1 n° 15 |
| **plateforme de l'administration** | La plateforme **signe et attribue le numéro** | Côte d'Ivoire, 06 § 14 |
| **plateforme agréée** | Un opérateur agréé transmet la facture dans un format imposé | France, 06 § 15 |

Trois états de raccordement : « sans objet », « **requis, non raccordé** », « raccordé ».

**Les deux voies du Niger** (compl. 2.1 ; textes de 2020 à 2023, maintien sous le code 2026 non confirmé) :

| | Voie en ligne : **e-MCF** | Voie matérielle : **MCF** ou unité de facturation |
|---|---|---|
| Ce que c'est | Module de contrôle en ligne de l'administration, qui certifie les factures d'un système de facturation **homologué** (circulaire n° 00007 du 26 janv. 2023, I) | Machine certifiée chez le contribuable, reliée au logiciel par liaison série ou USB (guide des éditeurs, protocole ; supports non normatifs) |
| Préalable | **Homologation du service**, puis demande d'intégration **par l'éditeur** ; le contribuable s'inscrit sur la plateforme et crée un **jeton** à date d'expiration | Homologation du service ; le contribuable achète et installe la machine |
| Interface | **Non lue** : documentation réservée aux comptes connectés (compl. 2.2) | Sept commandes décrites ; liaison série |
| Hors connexion | **Aucune tolérance** : le contribuable doit avoir une machine physique **de secours** ; la panne de la plateforme ou du réseau ne justifie pas l'absence de facture certifiée (circulaire n° 00007, V-b) | La machine signe localement et transmet au retour du réseau |
| Ce que la voie demande à l'architecture | Un adaptateur réseau de plus derrière le port ; le jeton du professionnel est un **secret** gardé comme tel ; un flux externe de plus (`04-architecture.md`, Données et flux) | Un composant **chez l'utilisateur**, entre le navigateur et la machine : il n'existe pas dans cette architecture (pages statiques, téléphone d'abord) et serait un second programme à livrer. **Non retenu en première version**, sans fermer la porte |

**Ce que la certification ne touche pas** : le devis et la facture pro forma ne passent pas par le dispositif (compl. 2.1 : absents des six types FV, FT, FA, EV, ET, EA). **Le brouillon de devis préparé hors réseau (ADR-009) n'est donc pas touché**, ni l'émission d'un devis. Seuls la facture, la facture d'acompte et l'avoir le sont ; leur émission sur un profil raccordé par la voie en ligne **exige le réseau** : sans réseau, le service refuse l'émission et le dit (le professionnel recourt à sa machine de secours, hors du service).

**Le Niger reste « requis, non raccordé »** (pièce C1, 06 § 8 et § 17.1 ; compl. 2.1). Tant qu'il l'est :

| Le service s'interdit | Le service affiche |
|---|---|
| D'écrire « facture certifiée » ou « facture électronique certifiée » sur un document ou un écran | Au professionnel, avant chaque émission d'une facture, d'une facture d'acompte ou d'un avoir, et dans ses réglages : ce document **n'est pas** une facture certifiée ; au Niger, **tout régime, forfait compris**, doit délivrer une facture certifiée (compl. 1.2, art. 802 ; compl. 2.1) ; le service n'est ni homologué ni raccordé |
| De montrer un code SECeF, un numéro de machine, un code QR, une signature, ou un emplacement vide qui les imite (dernières mentions de l'arrêté n° 000155 : **absentes**, pas vides) | Sur le document de facturation : une mention visible de non-certification (libellé et intitulé du document : **question R1**) |
| D'affirmer que le document ouvre droit à déduction, qu'il est conforme, homologué ou accepté par l'administration | Rien sur les devis : ils sont hors certification (compl. 2.1) ; ils portent le NIF (compl. 1.2, art. 776) |
| De dire que l'obligation ne s'applique pas aux entreprises au forfait : elle s'applique (compl. 1.2, 2.1, 6.1 n° 9) | L'état « requis, non raccordé » dans la page d'information du service |

Ces textes sont propres au pays : **ils vivent dans le profil (P12)**, pas dans les écrans ni dans le gabarit, sans quoi le contrôle lexical de FIS1 échouerait. Ce ne sont pas des valeurs réglementaires mais des textes du produit, marqués « à valider » (question R1).

L'ouverture à de vrais utilisateurs au Niger reste suspendue à la pièce C1 : c'est un arbitrage, pas une story. Le complément y ajoute un risque propre à l'**éditeur** : défaut d'homologation d'un logiciel, 1 000 000 F CFA, 10 000 000 en récidive ; vente de systèmes non homologués, 5 000 000 F CFA (compl. 1.2, art. 828-4 à 7). Si mettre à disposition gratuitement un service qui produit des factures non certifiées est une « mise en distribution » au sens de ces articles : **non établi**, question au juriste (R2).

### 6 bis. Le cœur homologable (nouveau)

**Fait** (compl. 2.1, arrêté n° 00473 du 20 nov. 2020, art. 17-18, lu en partie) : l'attestation d'homologation n'a pas de durée fixe ; elle « est valable tant qu'aucune modification n'est intervenue sur le système » ; **toute nouvelle version, toute modification impose une nouvelle homologation** ; délai d'étude réglementaire : trois mois ; coût : aucun texte trouvé. **Non établi** : ce que l'administration appelle « le système » pour un service en ligne, c'est-à-dire si une modification d'un écran de fiche client est une nouvelle version au sens du texte (compl. 2.2 : circulaires n° 74 et 76 de 2020 non obtenues).

Un service en ligne livré en continu (phase L du pilote : on livre quand tout est vert) et une attestation qui tombe à chaque modification sont incompatibles **si tout le service est le « système »**. L'architecture ne peut pas trancher ce périmètre ; elle se met en état de le réduire, si l'administration l'accepte.

**[Choix proposé] Isoler dès le socle un cœur de facturation homologable**, que le reste du service appelle par une interface étroite et stable :

- **Dans le cœur** : les briques communes dont le calcul et l'émission ont besoin (identifiants, dates, textes bornés, `QuantiteExacte`) et les types monétaires, avec la chaîne de calcul : le reste du domaine les reprend du cœur, jamais l'inverse ; la structure `Profil` et la résolution des valeurs ; l'émission (figer, numéroter, instantané, interdictions G8) ; la facturation (facture, facture d'acompte, avoir, plafond et registre des avoirs) ; le rendu de la facture (exigence d'**identité stricte entre l'imprimé et les données envoyées**, arrêté n° 00473, art. 22) ; le port `EmissionCertifiee` et ses adaptateurs ; les clôtures journalière, mensuelle et annuelle et l'archivage exigés de l'éditeur (arrêté n° 00473, art. 22, une fois raccordé).
- **Hors du cœur** : comptes et sessions, entreprise et clients, brouillons de devis et travail sans réseau, remise et lien d'acceptation, suivi et accueil, courriel, écrans.
- **Versionné à part** : le cœur a son propre numéro de version, son journal des changements et son **empreinte** (sources du cœur, profils qu'il embarque, dépendances figées), inscrits dans chaque instantané (point 5).
- **Dépendances minimales et figées** : chaque dépendance du cœur est une raison de plus de changer de version. Le calcul exact est écrit dans le cœur sans bibliothèque tierce.
- **Contrôle outillé (HOM1, proposé)** : `verify` calcule l'empreinte du cœur. Tant qu'aucun profil livré n'est « raccordé », il **rapporte** seulement les changements du cœur depuis la dernière étiquette (mesure de la cadence, non bloquant). Dès qu'un profil livré est « raccordé », le gate `deploiement` **refuse** un cœur dont l'empreinte ne figure pas dans la liste des versions attestées tenue au dépôt.

**Ce que cela implique pour la cadence de livraison**, une fois un profil raccordé :

- **Deux cadences** : le reste du service continue d'être livré dès que tout est vert ; le cœur n'est livré qu'**avec une attestation**, donc par lots, au rythme des homologations (trois mois d'étude réglementaire par version, compl. 2.1). Un nouveau cœur en production devient un **point d'arbitrage humain**, comme une migration de schéma.
- **Une seule version du cœur en production** : pas de cœurs différents par pays (YAGNI) ; une évolution du cœur demandée par un autre profil attend, elle aussi, l'homologation suivante.
- **Correctifs de sécurité dans le cœur** : chacun coûte une homologation. Le plan de gestion des vulnérabilités (`05-plan-vulnerabilites.md`) doit le prévoir : délai de correction propre au cœur, mesure d'atténuation hors du cœur en attendant.
- **Révision d'un profil** : le profil est embarqué dans le programme et entre dans l'empreinte du cœur. La phrase « une révision du profil, sans toucher au code » reste vraie pour le code, **plus pour l'homologation** : une révision du profil du Niger (un taux qui change) vaut probablement nouvelle version. Sortir le profil du binaire ne l'éviterait pas forcément (le système « modifié » reste à définir). Question au dossier d'homologation (R2).

Tant que le Niger est « non raccordé », rien de ceci ne bloque ni ne ralentit : le découpage ne coûte qu'une frontière de module tenue dès maintenant, quand il est bon marché ; le contrôle HOM1 ne fait que mesurer.

### 7. Ce qu'un dispositif change pour le numéro

Trois cas, désormais. La garantie G3 reste formulée ainsi : **le socle garantit qu'un document émis porte une référence unique, chronologique et continue ; il ne garantit pas que c'est lui qui la fabrique.**

| | Le service attribue, sans dispositif | Le service numérote, le dispositif certifie (Niger raccordé) | Le dispositif attribue (Côte d'Ivoire) |
|---|---|---|---|
| Qui tient le compteur | Le port `Numeroteur`, dans la transaction de l'émission, par émetteur et par série | Le `Numeroteur` pour le numéro d'ordre ; le module tient **ses propres compteurs** et renvoie code SECeF, numéro de machine, compteurs, date et heure, code QR (compl. 2.1, supports non normatifs) | Le dispositif ; le socle ne tient **aucun** compteur légal pour ce type de document |
| Émission | Un temps : numéro, instantané, état « émis » | **Deux temps** : contenu figé, état « en attente de certification » ; demande au module, rejouable sans doublon ; la réponse est gardée et le document passe « émis ». Il n'est imprimable qu'après la réponse (identité imprimé et données envoyées) | **Deux temps** : contenu figé, sans numéro montré ; demande par une file en base, rejouable ; la réponse apporte numéro et éléments de sécurité |
| Échec | Sans objet | **Moment où le numéro d'ordre est pris** (avant la demande, ou avec la réponse) : **non renseigné, à valider** (interface non lue, compl. 2.2 ; articulation avec les compteurs : 06 § 6). Préférence du socle : le prendre dans la transaction qui enregistre la réponse, ce qui ne laisse aucun trou sur un refus, si l'interface le permet | Un refus définitif rend le document à l'état de brouillon, sans trou |
| Ce que le socle garde | Unicité, continuité, ordre des dates | Une seule demande par document ; jamais « émis » sans la réponse ; jamais un numéro d'ordre perdu sans trace | Une seule demande par document ; jamais « émis » sans le numéro reçu |

Le socle porte donc les deux états « en attente de certification » et « refusé par le dispositif » dès maintenant, même si aucun profil livré ne les emploie.

### 8. Le gate FIS1 redéfini

**Avant** : aucun terme monétaire ou fiscal dans le produit. **Maintenant** : **aucune valeur propre à un pays hors d'un profil.**

Trois contrôles, un seul nom, un code de sortie ; les commandes exactes iront dans l'`AGENTS.md` du projet en phase B.

1. **Lexical** (`harness/verify.sh`, contrôle FIS1). Un lexique est **tiré des profils eux-mêmes** (codes de monnaie, sigles, noms d'identifiants, libellés de mentions et de prélèvements, **codes du dispositif** (groupes de taxation, types de documents), noms de dispositifs, noms de pays) et complété d'une courte liste tenue à la main. Le contrôle cherche ces termes dans le domaine, l'application, les adaptateurs, la couche HTTP, les migrations, la spec du contrat et les sources des écrans. Une occurrence hors du dossier des profils et de leurs jeux d'essai fait échouer le gate. Les codes d'une lettre (A à K) ne se cherchent pas par motif : le contrôle structurel interdit toute liste fermée de codes du dispositif dans le code et le contrat.
2. **Structurel** (même commande). Aucune construction de `Monnaie` ou de `Taux` hors du chargement d'un profil et des tests ; aucune valeur par défaut ni contrainte chiffrée sur une colonne de montant, de monnaie ou de taux ; aucune liste fermée de monnaies, de taux, de codes du dispositif ou de types de documents propres à un pays dans le contrat ; le catalogue livré ne contient aucun profil de fixture.
3. **Par le comportement** (`harness/unit.sh` et `harness/integration.sh`). **La même suite de calcul et d'émission tourne, sans une ligne changée, sur le profil du Niger et sur la fixture France.** Les valeurs attendues vivent à côté de chaque profil ; celles du Niger comprennent l'**exemple officiel** de la circulaire n° 0001 de 2022 (point 10, P2). Chaque interdiction d'un profil (G8) a son cas `@security`. Si la suite ne passe que sur un profil, une valeur de pays est restée dans le code.

Le gate lit aussi le code porté de Carnet ; il continue d'ignorer `prototype/` (ADR-004).

### 9. Où vit un profil, comment on en ajoute un

- **Un profil est une donnée versionnée dans le dépôt**, pas une saisie de l'utilisateur. **[Choix]** un fichier par pays, `profils/<code du pays>.toml`, chaque valeur accompagnée de sa section source, de sa confiance et de ses dates (forme exacte : point 5) ; plus, depuis l'amendement 2, sa part d'exploitation `profils/<code du pays>.exploitation.toml`, hors du cœur (point 3). Raison : lisible par un comptable, commentable, relu en proposition de changement comme du code.
- Le fichier est **embarqué dans le programme** et validé au démarrage (refus de démarrer nommé) et dans `verify`. Le domaine définit la structure `Profil` en Rust pur ; la lecture du fichier est un adaptateur, derrière un port `CatalogueProfils`. Le profil entre dans l'empreinte du cœur (point 6 bis).
- **L'utilisateur choisit son pays et son régime**, et fait ses **déclarations** (P5 : par exemple « vend comme grossiste ») ; rien d'autre. **[Choix]** le pays ne se change plus après le premier document émis (question R6).
- **La fixture France** vit dans `profils/fixtures/` ; seuls les tests la chargent ; le programme livré ne la contient pas.

**Ajouter un pays** :

1. instruire le pays dans le référentiel (une section sourcée, comme les § 14 et 15 du 06 ou le point 5 du complément) ;
2. écrire le fichier de profil, chaque valeur avec sa source ; ce qui n'est pas sourcé entre comme « non renseigné » ;
3. écrire ses valeurs attendues et faire passer la suite commune ;
4. si le dispositif d'émission n'est pas « aucun », écrire son adaptateur, ou déclarer « requis, non raccordé » ;
5. tracer l'ajout (ligne au registre) ; la validation par un comptable du pays est exigée avant des données réelles.

**Si l'ajout d'un pays oblige à toucher le code hors du profil et de son adaptateur d'émission, il manque un paramètre au socle** : cela se traite par une révision de cette fiche, pas par un cas particulier.

**Candidat au troisième profil : le Sénégal** (compl. 5, instruit, **non écrit** ici). Il ne demande aucun paramètre de calcul nouveau au-delà de cet amendement, et en éprouverait plusieurs : un seul taux réduit (P4) ; une interdiction écrite de mentionner la taxe pour la contribution globale unique (P3, G8) ; un droit sur l'encaissement **proportionnel** (1 % du paiement en espèces, P9) ; une retenue de 5 % sur certains prestataires et une retenue de la TVA par les clients publics (P9, net à payer) ; une facture électronique d'obligation de principe sans texte d'application trouvé (P12). Il demanderait deux options d'affichage que ni le Niger ni la France n'ont : **montants en chiffres et en lettres** et facture **en double exemplaire** (P7). Son écriture est une décision de produit, pas d'architecture.

### 10. Profil du Niger

Lecture de la colonne « État » (ce que devient chaque cellule dans le fichier de profil, confiance et date comprises : **point 5**, amendement 2) :

- **2026** = établi sur un texte de 2026 lu : code général des impôts 2026 (compl. 1, édition « mise à jour LF 2026 », qui **n'intègre pas** la rectificative d'août 2026), arrêtés n° 000150, 000155, 000160 du 4 mai 2026 ;
- **texte antérieur** = établi sur une circulaire ou un arrêté de 2020 à 2025 lu, dont le **maintien sous le code 2026 n'est pas confirmé** (compl. 2, réserve générale) ; « support » = guide ou formulaire de l'administration, **non normatif** ;
- **recoupé** ;
- **non renseigné** = « non renseignée, à valider » : la valeur n'entre pas, rien ne s'affiche, rien ne se calcule (G7) ;
- **inactif** = prélèvement **déclaré** au profil, nommé, porté par le socle, mais qui n'entre dans aucun calcul ni aucun document.

La mention « état au 31/12/2025, code 2026 non lu » de la version précédente **disparaît** pour tous les articles de la table de correspondance du compl. 1.1 (compl. 6.1 n° 17).

| Param. | Valeur | Source | État |
|---|---|---|---|
| P1 | XOF, code numérique 952, **0 décimale** | 06 § 1 | établi (ISO 4217 du 17/09/2026) |
| P1 | Sigle « F CFA », après le montant ; espace entre les milliers | 06 § 1 | usage constaté, pas une norme ; **[Choix]** entre les deux formes relevées |
| P1 | Facture en F CFA ; une autre monnaie seulement si justifiée, avec contre-valeur en F CFA et commentaire du taux de change | compl. 2.1 (circulaire n° 0001 du 7 janv. 2022, III) | texte antérieur ; **autre monnaie non proposée** en première version |
| P1 | Plus petite pièce en circulation | 06 § 1 | non renseigné |
| P2 | Niveau et unité : **au franc, par ligne** ; montants entiers transmis au module | compl. 2.1 (circulaire n° 0001, II) | texte antérieur ; corrige 06 § 2 (compl. 2.3) |
| P2 | Base de la taxe : **le total hors taxe du groupe** (et non chaque ligne) | compl. 2.1 (exemple de la circulaire n° 0001) | recoupé (un exemple, pas une règle écrite) |
| P2 | **Mode** : au plus proche ou troncature | compl. 2.1, 2.2 | **non renseigné, à valider** : l'exemple officiel ne départage pas pour la taxe. Le **défaut du socle** s'applique, nommé dans l'instantané (question R7) |
| P2 | Valeur attendue sourcée : une ligne nette de 41 564 F au taux normal → taxe 7 897 F (7 897,16), total toutes taxes 49 461 F | compl. 2.1 (exemple de la circulaire n° 0001) | jeu d'essai du profil ; le défaut du socle le satisfait |
| P2 | Arrondi du net à payer en espèces | 06 § 2 | non renseigné : aucun arrondi de paiement |
| P3 | **Réel normal** (art. 118) et **réel simplifié** (art. 119) : facturent la TVA (art. 321) | compl. 1.2 | 2026 |
| P3 | **Régime du forfait** (art. 120), impôt « **forfaitaire** » (art. 121 à 133), forfaits sectoriels compris (transports, restaurateurs, art. 123 à 129) : ne facture pas la TVA. Synonyme d'affichage : « impôt synthétique » (sigle IS des textes antérieurs) | compl. 1.2, 6.1 n° 4 et 5 | 2026 ; il n'y a plus de « régime particulier » |
| P3 | **Forfait, interdiction (G8)** : **aucune ligne, aucun taux, aucun montant de TVA**, ni la mention TVA ; seul traitement permis : le groupe H | compl. 1.2, 3.1 (art. 808-2-i, 832-c : délit) ; compl. 2.1 (guide des éditeurs, p. 23) | interdiction : **2026** ; groupe H : support. **Interdiction du profil, contrôlée ; pas un défaut** |
| P3 | Le forfait est astreint à la délivrance de factures | compl. 1.2 (art. 132) | 2026 |
| P3 | Mention à porter par qui ne facture pas la TVA | compl. 3.1 | **aucune formule imposée** (absence établie dans les textes lus) : rien ne s'imprime |
| P4 | Taux normal **19 %**, groupe **B** | compl. 1.2 (art. 336) ; groupe : compl. 2.1 | 2026 ; groupe : support (formulaire d'homologation) |
| P4 | Taux réduit **10 %**, groupe **C** : transport terrestre de personnes et de marchandises ; hébergement et restauration | idem | idem |
| P4 | Taux réduit **5 %**, groupe **D** : sucre ; huile alimentaire ; aliments pour animaux d'élevage ; lait manufacturé ; farines. Le matériel informatique d'enseignement **n'y figure plus** | idem ; compl. 1.4 | idem |
| P4 | **Exonéré**, groupe **A** ; mention « exonéré » | compl. 3.1 (arrêté n° 000155, art. 2) ; liste des exonérations : 06 § 4 (art. 322, rectifié en août 2026) | mention : 2026 ; liste : celle du 06 (la rectificative n'est pas dans l'édition lue) |
| P4 | **Exportation**, groupe **F** : exonérée avec droit à déduction | 06 § 4 ; compl. 1.1 (art. 322, 337-339) ; groupe : compl. 2.1 | 2026 |
| P4 | **Forfait**, groupe **H** : sans taxe | compl. 2.1 | support ; seul traitement du régime du forfait (P3) |
| P4 | Groupes **G** (régime dérogatoire), **I** (consignation d'emballage), **J** (dépôts), **K** (débours) ; pas de groupe E | compl. 2.1 | **déclarés, non proposés** : leur traitement dans le système n'est pas établi (débours : circulaire n° 66 de 2025 non lue, compl. 2.2) |
| P4 | Exigibilité : biens à la livraison ; services à l'accomplissement ; travaux à l'achèvement ou par tranches ; acomptes au versement ; État et collectivités : au paiement par le Trésor. Aucune mention à porter | compl. 1.2 (art. 332-334) ; 06 § 4 (mention) | 2026 |
| P4 | Facture muette sur la TVA : réputée toutes taxes comprises (sauf prestataire établi hors du Niger). Pour un régime qui facture la taxe, le document dit **toujours** hors taxe ou toutes taxes | compl. 1.2, 3.1 (art. 367) ; compl. 6.1 n° 1 | 2026 ; la seconde phrase est une lecture, à valider |
| P5 | **NIF** de l'émetteur, sur les factures **et sur tout document professionnel remis à des tiers, devis compris** | compl. 1.2 (art. 776, 818) | 2026 |
| P5 | Numéro et lieu d'immatriculation au RCCM, ou numéro d'inscription à un ordre, une chambre professionnelle ou un organisme | compl. 2.1 (arrêté n° 000155) ; 06 § 13.2 | 2026 ; RCCM : établi (droit OHADA) |
| P5 | Entreprenant : numéro de déclaration d'activité et mention « Entreprenant dispensé d'immatriculation » | 06 § 13.2 | établi (droit OHADA) |
| P5 | Références bancaires de l'émetteur qui facture la taxe | compl. 1.2 (art. 366) ; compl. 2.3 | 2026 ; absentes de l'arrêté n° 000155 : **cumul retenu** jusqu'à l'avis d'un professionnel |
| P5 | **Déclaration** « vend comme importateur, grossiste ou industriel » (déclenche le précompte, P9) | compl. 1.2 (art. 87-a, 88-c, 91) ; compl. 3.1 (arrêté n° 000150) | 2026 ; déclarée par l'émetteur, jamais déduite |
| P5, P6 | Format du NIF | — | non renseigné : aucun contrôle de forme |
| P6 | Nom ou raison sociale, **NIF** et adresse du client | compl. 2.1 (arrêté n° 000155) ; compl. 1.2 (art. 366) | 2026 |
| P6 | Client particulier sans NIF | 06 § 5.1 | non renseigné : champ facultatif, absent du document s'il est vide. **Son absence change le taux du précompte** (P9) |
| P6 | **Qualité** « État ou démembrement » (déclenche la retenue de TVA, P9) | compl. 1.2 (art. 357) | 2026 ; déclarée sur la fiche client par l'émetteur |
| P7 | **Types offerts** : devis, facture, **facture d'acompte**, avoir. Correspondance avec le dispositif : facture FV, facture d'acompte FT, avoir FA ; à l'exportation EV, ET, EA | compl. 2.1 (formulaire d'homologation, cas de test, guide) | types : support ; **devis et pro forma hors certification** (absence établie dans les textes lus) |
| P7 | Facture, facture d'acompte, avoir : les mentions de l'**arrêté n° 000155 du 4 mai 2026**, art. 2 (NIF du fournisseur ; numéro d'ordre et date ; nom, adresse et RCCM du fournisseur ; nom, NIF et adresse du client ; nature et objet ; quantité et désignation ; prix unitaire et global par article ; total hors TVA ; taux et montant de la taxe ; le cas échéant « exonéré » ; les précomptes et taxes sur les ventes, le cas échéant ; montant total dû par le client), **cumulées** avec les sept mentions de l'**art. 366** (dont les références bancaires) | compl. 2.1, 2.3 ; compl. 1.2 | 2026 ; cumul : position du complément, à valider |
| P7 | Code SECeF, éléments de sécurité, signature | compl. 2.1 (arrêté n° 000155) | apportés par le dispositif : **absents** tant qu'il n'est pas raccordé |
| P7 | Forfait : mêmes mentions **moins** tout ce qui touche la TVA (G8) | compl. 3.1 | 2026 |
| P7 | Net à payer après retenue (P9) | compl. 2.1 (l'arrêté ne demande que le « montant total dû ») | **non renseigné** : calculé et gardé dans l'instantané, **non imprimé** (question R4) |
| P7 | Facture d'acompte : mentions propres ; déduction des acomptes sur la facture finale | — | **non renseigné, à valider** (question R8) |
| P7 | Devis : **NIF** (art. 776) et RCCM ; aucune liste légale ; validité laissée à l'émetteur | compl. 1.2 ; 06 § 5.2, § 13.2 | NIF : 2026 ; absence de liste : établie (compl. 1.2, recherche plein texte) |
| P7 | Emplacement des mentions sur la page | 06 § 5.1 | non renseigné |
| P7 | Conditions de paiement, échéance, pénalités, escompte | compl. 3.1 | aucun texte trouvé : champs libres de l'émetteur |
| P8 | Numéro unique, suite chronologique et continue, par contribuable ; **attribué par le service**, y compris une fois raccordé (le logiciel garde son numéro d'ordre) | compl. 1.2 (art. 366 : mêmes sept mentions que l'ancien art. 251, dont le numéro unique) ; 06 § 6 ; compl. 2.1 (circulaires n° 41 et 51 de 2021) ; compl. 6.1 n° 15 | 2026 pour le numéro unique ; « par contribuable » : 06 § 6 ; numéro gardé par le logiciel : texte antérieur |
| P8 | Séries par exercice ou par préfixe ; suites par établissement ; articulation avec les compteurs du module | 06 § 6 ; compl. 2.1 | non renseigné : **[Choix du socle]** une suite par type de document, sans remise à zéro (question R5) |
| P9 | **Précompte IS/IBA collecté par le vendeur** — déclencheur : déclaration de l'émetteur (P5), sur ses **livraisons de biens** ; assiette : **toutes taxes comprises**, frais et accessoires compris ; taux : **2 %** acheteur avec NIF, **5 %** sans NIF ; nature : **ajouté au dû** (collecté « par majoration du montant toutes taxes comprises ») ; moment : émission ; libellé « **Précompte IS/IBA** », sur une ligne d'information ; mention et montant **obligatoires** sur la facture | compl. 1.2 (art. 87-a, 88-c, 91, 92, 93, 98-2) ; compl. 3.1 (arrêté n° 000150, art. 4 à 7) ; compl. 3.3 (libellé) | **2026 : actif**. Lève la question du sens (ancienne R4) |
| P9 | Précompte : exclusions (recharges téléphoniques vendues aux distributeurs, factures des administrations publiques…) ; dispense de l'acheteur par attestation | compl. 1.2 (art. 90) ; compl. 1.3 (art. 95 lu en partie) | exclusions : 2026, **déclarées par l'émetteur par document**, liste non codée ; dispense : conditions non renseignées, l'émetteur déclare l'attestation présentée, le service ne la vérifie pas |
| P9 | Précompte sur les **prestations de services** : 5 % avec NIF, 8 % sans NIF | compl. 1.2 (art. 93) | taux : 2026 ; **qui le retient et sur quels clients** en 2026 (« exigible par le paiement », art. 94, 98) : non établi → **inactif** |
| P9 | Précompte **retenu par le client** au paiement (État, entreprises au réel, projets, ONG) | 06 § 3.2 ; compl. 1.1 (champ réécrit, art. 87-89) | état au 31/12/2025, champ 2026 non relu → **inactif** |
| P9 | **Retenue de TVA à la source** par l'**État et ses démembrements** : TVA « intégralement retenue » au paiement des factures des fournisseurs autorisés à la facturer ; nature : retenu par le client au paiement → **net à payer attendu** | compl. 1.2, 1.4 (art. 357-362) | **2026 : active** (contredit 06 § 3.2, le complément prime) |
| P9 | Retenue de TVA par les **organismes et entreprises** dont la liste est arrêtée par circulaire ; dispense | compl. 1.2, 1.3 | liste et dispense non trouvées → **inactive** |
| P9 | **Taxe sur les paiements en numéraire** : 1 % ; paiements en numéraire au-dessus de 100 000 F CFA ; moment : paiement | 06 § 3.2 ; compl. 1 (rectificative non intégrée), 6.1 n° 3 | **inactive** : assiette non arbitrée (hors taxe à la création, toutes taxes pour la retenue de la rectificative) |
| P9 | **Timbre de quittance** : **200 F par facture** (art. 560-2), sur l'acquit d'une facture **réglée en espèces** ; dispense des **factures** de moins de **5 000 F toutes taxes** (art. 543-30°) et des **paiements scripturaux** (virement, chèque, carte, art. 543-29°) ; à la charge du client, le vendeur en répond (art. 546) ; nature : **droit sur l'encaissement**, jamais dans le total facturé | compl. 3.1 | **2026 : actif** : naît du paiement en espèces enregistré sur une facture d'au moins 5 000 F toutes taxes ; rattachement à l'acquit : recoupé. Facture réglée en **plusieurs paiements en espèces** (un timbre par facture ou par acquit) : **non renseigné, à valider** (compl. 3.2) ; en attendant, un seul timbre par facture |
| P9 | Timbre : paiement par **monnaie électronique** ; mention « Timbre fiscal acquitté » (paiement sur état mensuel) | compl. 3.1, 3.2 | non renseignés : pas de timbre calculé sur un paiement en monnaie électronique ; mention non imprimée |
| P10 | Délai maximal, pénalité obligatoire, indemnité forfaitaire, mention imposée | compl. 3.1 | aucun texte trouvé : champs libres |
| P10 | Taux d'intérêt légal 2026 : 5,3637 % | 06 § 10 | établi avec la réserve du § 10 ; informatif, n'apparaît sur aucun document |
| P11 | **Dix ans**, à compter de la dernière opération ou de l'établissement du document, « **en République du Niger** » ; sources du logiciel à la disposition de l'administration ; registres des entreprises au forfait ; papier lisible dix ans | compl. 1.1, 4.3 (art. 801) ; 06 § 9 ; compl. 2.1, 2.3 (circulaire n° 00007, V-c) | 2026 ; portée du lieu pour un hébergement à l'étranger : **non renseigné** (compl. 4.3 ; pièce C2) |
| P12 | Mode « machine ou module », **deux voies** : e-MCF (en ligne) ou MCF / unité de facturation (point 6) | compl. 2.1 | texte antérieur ; interface de l'e-MCF : non renseignée (compl. 2.2) |
| P12 | **Tout régime est concerné, forfait compris** (loi et pratique : outil de l'administration ouvert au forfait depuis le 1er février 2023) | compl. 1.2 (art. 802), 2.1 (circulaire n° 00007, II-a) | **2026** (remplace « non renseigné ») |
| P12 | Types concernés : FV, FT, FA, EV, ET, EA | compl. 2.1 | support |
| P12 | Hors connexion : voie en ligne **sans tolérance** (machine de secours exigée) ; machine : transmission différée | compl. 2.1 | texte antérieur |
| P12 | Rendu de la voie en ligne : PDF, format A4 ou A8 ; facture délivrée pour chaque transaction | compl. 2.1 (circulaire n° 00007, V-a, d) | texte antérieur |
| P12 | Obligations de l'éditeur : inaltérabilité ; clôtures journalière, mensuelle, annuelle ; archivage au moins annuel ; identité entre l'imprimé et les données envoyées ; le contribuable ne choisit pas les factures soumises | compl. 2.1 (arrêté n° 00473, art. 22) | texte antérieur |
| P12 | Homologation : sans durée fixe ; **nouvelle homologation à toute nouvelle version** ; étude en trois mois ; coût non trouvé | compl. 2.1, 2.2 | texte antérieur ; coût : non renseigné |
| P12 | État : **« requis, non raccordé »** | — | — |
| P13 | Avoir **certifié**, seul moyen d'annuler ou de corriger une facture certifiée ; **motif obligatoire** (ligne de commentaire) ; **plafond** : cumul des avoirs ≤ la facture, au total **et** par groupe de taxation, taxe spécifique et précompte ; même client, même objet, tout ou partie des mêmes articles, mêmes groupes ; **référence de la facture d'origine** ; aucun délai | compl. 2.1 (circulaire n° 00067 du 2 sept. 2025, II-1 à 5) | texte antérieur (2025) |
| P13 | Client **particulier** : contact du client et **copie de sa pièce d'identité** | compl. 2.1 (circulaire n° 00067, II-4) | texte antérieur ; **donnée personnelle** (point 12) : collecte tant que non raccordé = question R9 |
| P13 | **Registre spécial des avoirs** : dates et références des factures et des avoirs, motifs, identité du client (NIF et raison sociale, ou nom, prénom et pièce d'identité), contacts, pièces ; à défaut, avoirs traités comme factures fictives | compl. 2.1 (circulaire n° 00067, III ; circulaire n° 00007, V-e) | texte antérieur ; produit par le service à partir des documents émis |
| P13 | Préalable : la facture d'origine est connue du serveur de l'administration | compl. 2.1 (circulaire n° 00067, II-6) | sans objet tant que non raccordé |
| P13 | Sens des montants | — | non renseigné : **[Choix du socle]** montants positifs sur un document inverse |
| P14 | Fuseau **`Africa/Niamey`** : décalage +01:00, sans heure d'été depuis 1960 (amendement 2) | Base IANA des fuseaux horaires, tzdata 2026e (fichier de zone et `zdump` lus sur le poste, 2026-11-18) | établi (norme) ; donnée géographique, pas une valeur réglementaire |
| E1 | *Part d'exploitation* (fichier d'exploitation du profil du Niger, hors du cœur ; amendement 2) : le service, sous-traitant pour les fiches clients, prévient le professionnel responsable **au plus tard dans les 72 heures** après la détection d'une violation | compl. 4.1 (loi n° 2022-59 du 16 décembre 2022, art. 86) | établi (reproduction tierce, version de 2022) ; réserve : ordonnances n° 2024-16, 2024-29 et 2026-30 non lues ; la qualité de sous-traitant du service est une lecture à valider (question R11) |

**Ce qui est actif, ce qui ne l'est pas.** Deux prélèvements s'activent parce que le complément en établit tous les éléments de calcul : le **précompte collecté par le vendeur** (sens, assiette, taux, libellé, déclencheur) et la **retenue de TVA par l'État** (mécanisme, déclencheur, effet sur le net à payer). Le **timbre** s'active comme droit sur l'encaissement, sur le seul paiement en espèces. Restent **déclarés et inactifs** : le précompte sur les prestations et le précompte retenu par le client (champ 2026 non relu), la retenue de TVA par les entreprises listées (liste non trouvée), la taxe sur les paiements en numéraire (assiette non arbitrée). Le socle sait tous les porter ; la fixture et les valeurs attendues le prouvent.

### 11. Fixture France

Second profil, **en fixture** : il prouve que le socle coulisse, il n'est pas livré aux utilisateurs. Choisi parce qu'il diffère sur les décimales, le nombre de taux et le mode d'émission. Toutes les valeurs viennent du § 15 du 06, dont les extraits « doivent être relus avant d'être gravés dans un produit ».

| Param. | Valeur | État (06 § 15) |
|---|---|---|
| P1 | EUR, code numérique 978, **2 décimales** | établi |
| P1 | Sigle et séparateurs | non renseigné : affichage par le code de la monnaie |
| P2 | Règle légale d'arrondi (niveau, base, mode) | non renseigné : défaut du socle pour chaque élément |
| P3 | Franchise en base (ne facture pas la taxe), mention « TVA non applicable, art. 293 B du CGI » ; hors franchise (facture la taxe) | mention : recoupé ; les numéros d'articles changent au 01/01/2027 |
| P3 | Interdictions (G8) | non instruit : **liste vide** |
| P4 | **Quatre taux** : 20 % ; 10 % ; 5,5 % ; 2,1 % (taux de Corse et d'outre-mer non repris) | recoupé |
| P4 | Codes attendus par le dispositif | non instruit : aucun |
| P4 | Exigibilité : biens à la livraison, services à l'encaissement ou option pour les débits ; mention « Option pour le paiement de la taxe d'après les débits » | recoupé ; mention : établi (extrait), depuis le 01/09/2026 |
| P5, P6 | Numéro d'identification et numéro de TVA des parties ; numéro SIREN du client depuis le 01/09/2026 (2027 pour les petites entreprises) | établi (extrait) ; formats : non renseigné |
| P5, P6 | Déclarations de l'émetteur, qualités du client | non instruit : aucune |
| P7 | Types offerts : devis, facture, avoir ; facture d'acompte | facture d'acompte : **non instruit, non offerte** |
| P7 | Mentions fiscales (dont total hors taxe et taxe **par taux**) et commerciales (date de règlement, escompte, taux des pénalités, indemnité forfaitaire) | établi (extrait) |
| P8 | Suite chronologique et continue ; séries distinctes permises ; attribuée par le service | établi |
| P9 | **Liste vide** (aucun prélèvement, aucune retenue, aucun droit sur l'encaissement) | non instruit |
| P10 | 30 jours par défaut ; plafond de 60 jours après l'émission ou 45 jours fin de mois ; pénalités d'au moins trois fois le taux d'intérêt légal ; indemnité forfaitaire de 40 euros | établi (extrait) |
| P10 | Valeur du taux d'intérêt légal | non renseigné |
| P11 | Dix ans (couvre six ans au fiscal et dix au comptable) ; lieu | durée : établi ; lieu : non renseigné |
| P12 | Mode « plateforme agréée » ; obligation d'émettre au 01/09/2026 (grandes entreprises et tailles intermédiaires), au 01/09/2027 (petites, moyennes et microentreprises) ; état « requis, non raccordé » à sa date | établi (extrait) |
| P13 | Facture rectificative adressée au client ; motif, plafond, pièces, registre | rectificative : établi ; le reste : non instruit (aucun) |
| P14 | Fuseau **`Europe/Paris`**, avec heure d'été (amendement 2 ; source : tzdata 2026e, lue sur le poste) | établi (norme) ; il éprouve un fuseau à changement d'heure, que le Niger n'a pas |
| E1 | Délai d'avertissement d'une violation (part d'exploitation) | non renseigné (non instruit) : le chemin « délai non renseigné » de la story 8.1 s'éprouve sur la fixture |

Ce que la fixture force le socle à prouver : deux décimales ; quatre taux dont deux à virgule ; une liste de prélèvements vide, donc **aucun net à payer** ; aucune interdiction ; aucun code du dispositif ; un type de document (facture d'acompte) offert au Niger et pas en France ; une mention de régime qui s'imprime, quand celle du Niger ne s'imprime pas ; des mentions commerciales obligatoires ; un paramètre dont l'obligation commence à une date future ; un arrondi entièrement au défaut du socle, quand celui du Niger l'est en partie. La Côte d'Ivoire (§ 14) n'est pas mise en fixture ; elle sert au point 7 et aux barèmes par tranches de P9.

### 12. Données personnelles (nouveau)

Le complément établit désormais les obligations de fond de la loi n° 2022-59 (compl. 4.1 ; reproduction de la version de 2022, **sous réserve** des ordonnances n° 2024-16, 2024-29 et 2026-30, non obtenues, compl. 4.2). Elles ne sont **pas des paramètres de profil** (point 3) ; elles s'imposent au service et à son hébergement. Ce qu'elles commandent, sans trancher la cible :

| Obligation (compl. 4.1) | Ce qu'elle impose à l'architecture ou à l'hébergement |
|---|---|
| Champ territorial : la loi atteint un éditeur non établi au Niger qui vise des personnes établies au Niger (art. 4) | Elle s'applique au service, où qu'il soit hébergé |
| **Formalité préalable** (déclaration ou autorisation, art. 29 à 36) ; **autorisation** pour un identifiant de portée générale, dont le **numéro de téléphone** (art. 31) | Le dossier exige finalités, catégories, durées, destinataires, sous-traitants et transferts (art. 30) : la section « Données et flux » de l'architecture **est** ce dossier, tenue à jour. Le téléphone du client reste **facultatif** ; la copie d'une pièce d'identité (P13) porte un numéro national : même régime. Guichet inconnu depuis la suppression de l'autorité : rien ne peut être dit accompli (pièce C3) |
| **Correspondant** à la protection des données, sans seuil de taille (art. 79-80) | Organisationnel ; à désigner par l'éditeur (question R11) |
| **Violation** : le responsable notifie « sans délai » ; le **sous-traitant notifie le responsable** dans un délai que la loi fixe (art. 83, 86 ; valeur : **E1**, point 10, amendement 2) | Pour les fiches clients, le service est **sous-traitant** du professionnel (lecture de l'Architecte, à valider). Il doit donc pouvoir, dans le délai E1 du profil de chaque compte touché : détecter, **dire quels comptes une violation touche** (le cloisonnement par propriétaire le permet), et **prévenir chacun** (file des courriels ; un compte fermé à son adresse de contact, ADR-017). Le programme lit E1, il ne l'écrit pas. Procédure et registre des violations au plan de gestion des vulnérabilités (`05-plan-vulnerabilites.md`, § 5) |
| **Transfert vers un autre État** : niveau de protection « suffisant » **et autorisation** préalable, avec chiffrement, disponibilité, confidentialité, intégrité (art. 62) ; dérogations (art. 63) | Un hébergement hors du Niger **est** un transfert : il demande une autorisation que personne ne peut délivrer aujourd'hui (guichet inconnu). S'ajoute la conservation « en République du Niger » (P11). L'architecture garde les deux issues ouvertes (`04-architecture.md`, Couche 5) ; le **chiffrement au repos** (T5) devient une condition écrite du transfert |
| **Registre des opérations** du responsable et du sous-traitant (art. 64) | Portée (registre des traitements, ou journal des opérations sur les données) : non renseignée, à valider. L'architecture garde la place d'un journal en ajout seul, sans donnée personnelle en clair |
| **Droits des personnes**, dont la **portabilité** dans un format électronique structuré (art. 68 à 76) ; suppression écartée quand un texte impose la conservation | La copie des données (FR-005, défaut Q9) est **structurée**, pas seulement des fichiers PDF : format à l'**ADR-018**. Une fiche client sans document se supprime ; avec documents, elle s'archive et les documents émis restent la durée P11 (G1, G5, défaut N7) |
| **Durée** : pas au-delà de la finalité ; conserver au-delà de la durée légale ou déclarée est puni (art. 84, 103) | Chaque donnée a sa durée dans « Données et flux » ; un effacement à l'échéance est exécuté par le service (documents émis d'un compte fermé : durée P11, mécanisme à l'**ADR-017** ; adresse gardée d'un compte fermé : question R17 ; durée de la copie de pièce d'identité : non renseignée, question R9) |

## Positionnement

*Constat factuel. Ce n'est pas une décision d'architecture : c'est une question de produit pour le PO.*

L'administration fiscale du Niger offre elle-même un outil de saisie en ligne, **e-SFE**, module de la plateforme e-SECeF, qui produit des factures certifiées (compl. 2.1, circulaire n° 00007 du 26 janv. 2023, I). Il est **ouvert aux contribuables de l'impôt synthétique**, aujourd'hui impôt forfaitaire, **depuis le 1er février 2023** (même circulaire, II-a : établi). Le 06 le décrit comme **gratuit** (§ 8.2 : recoupé, sources secondaires). Les entreprises au forfait, public visé par Devis-Factures, sont tenues de délivrer des factures certifiées (compl. 1.2, art. 802). Pour la facture, cet outil fait donc aujourd'hui ce que le service, « requis, non raccordé », ne fait pas.

Ce que le service peut apporter **en plus**, d'après son PRD (aucun texte lu ne décrit les fonctions de l'outil de l'administration au-delà de la saisie et de la certification ; rien n'est affirmé ici de ce qu'il ne fait pas) :

- **le devis**, hors certification (compl. 2.1), avec sa suite propre, son document présentable et ses états ;
- **le brouillon préparé sans réseau** (N1, O1) : la voie en ligne de la certification n'a aucune tolérance hors connexion, le devis n'en dépend pas ;
- **le lien d'acceptation avec code** (N3), et la trace de la réponse du client ;
- **le suivi** : devis sans réponse, factures impayées, paiements, sommes en jeu (FR-060 à FR-062) ; et les gestes qui font gagner du temps (défaut N6), c'est-à-dire le problème d'origine (Q3).

Où placer le service par rapport à cet outil : en amont de la facture (devis et suivi, la facture certifiée étant faite ailleurs), à sa place (facture certifiée par le service, ce qui suppose l'homologation, le cœur du point 6 bis et sa cadence), ou l'un puis l'autre. **Au PO de trancher** (question R10). L'architecture garde les trois ouvertes : le devis et le suivi ne dépendent ni du dispositif ni du cœur homologable. Une réserve juridique pèse sur la première : si un service qui produit aussi des factures non certifiées pour de vrais utilisateurs au Niger tombe sous les amendes d'éditeur (point 6), c'est la question R2.

## Alternatives écartées

- **Garder l'ADR-013** (rien de fiscal avant un comptable) : contraire au mandat.
- **Coder le Niger en dur, généraliser plus tard** : chaque valeur écrite dans le code est une migration future ; la comparaison du § 14, et celle du Sénégal (compl. 5), montrent qu'un deuxième pays de la même zone suffit à tout casser.
- **Un type monétaire décimal en base** : deux décimales supposées, fausses pour XOF ; ou une échelle variable par ligne, source d'erreurs d'addition.
- **Des profils saisis par l'utilisateur ou gardés en base** : un réglage se modifie sans trace ni relecture ; un taux devient une opinion.
- **Recalculer les anciens documents quand le profil change** : contraire à G1 et au droit comptable cité.
- **Un interpréteur de règles général** : disproportionné ; le 06 et le complément se laissent décrire par des paramètres, une liste ouverte de prélèvements à trois natures et une liste d'interdictions.
- **Traiter l'interdiction du forfait comme un défaut d'affichage** (masquer la TVA à l'écran) : c'est un délit (art. 832-c), pas une préférence ; elle doit être contrôlée à l'émission (G8).
- **Tout le service dans le périmètre homologué, sans frontière** : chaque correction d'écran vaudrait nouvelle homologation si l'administration lit « système » au sens large ; le découpage du point 6 bis coûte peu aujourd'hui, beaucoup plus tard.
- **La voie matérielle du Niger en première version** : elle demande un programme chez l'utilisateur, entre navigateur et machine, que l'architecture n'a pas.

## Conséquences

- **Ce qui était « en attente du comptable » devient fabricable contre le profil** : prix, taxe, totaux, numérotation, émission, document présentable, facture, facture d'acompte, avoir, paiements. La validation par un comptable se déplace à l'arbitrage « données réelles ».
- **Stories et exigences touchées** : voir `04-architecture.md` v0.6, « Ce que le mandat change pour le PRD et le backlog », « Ce que le complément change pour le PRD et le backlog » et « Ce que la validation change pour le PRD et le backlog » (amendement 2 : S0.15 écrit les fichiers d'après la correspondance du point 5 ; P14 s'ajoute à S0.15 ; 8.1 lit E1. Amendement 3 : la part d'exploitation E1 est la story S0.21, Sprint 13, juste avant 8.1, et non S0.15 ; voir `04-architecture.md` v0.8).
- **Le socle grossit** : types monétaires, structure et chargement des profils, profil du Niger, fixture France, chaîne de calcul en neuf étapes, interdictions (G8), trois natures de prélèvements, facture d'acompte, avoir plafonné et registre, frontière du cœur homologable, FIS1 étendu. À dimensionner par le Scrum Master.
- **La dette « code 2026 non lu » est levée** pour les articles de la table de correspondance (compl. 1.1). Demeurent : la rectificative d'août 2026, absente de l'édition lue ; le maintien des circulaires et arrêtés de 2020 à 2025 sous le code 2026. Une révision du profil y répondra, sans toucher au code, mais avec une nouvelle version du cœur (point 6 bis).
- **Le Niger ne peut pas accueillir de vraies factures** tant que le dispositif est « requis, non raccordé » (pièce C1) ; le raccordement suppose l'homologation, puis une cadence propre au cœur. Les devis ne sont pas concernés.
- **Les pièces C2 et C3 pèsent sur la cible d'hébergement** (T4) : conservation au Niger et transfert sous autorisation (point 12). Contraintes ouvertes, non tranchées ici (`04-architecture.md`, Couche 5).

## Questions pour un humain

Codes à reporter au registre s'ils sont gardés. R1 à R6 sont reprises, R7 est remplacée, R8 à R12 sont nouvelles.

- **R1 — Sur le profil du Niger, tant que le service n'est pas raccordé, comment s'appelle le document de facturation, et quelle mention de non-certification porte-t-il ?** Au juriste ou au comptable. Proposition d'attente : l'intitulé « Facture » suivi de « non certifiée », et un avertissement à l'écran avant l'émission. Le complément ajoute que l'obligation vise aussi le forfait (art. 802) : l'avertissement vaut pour tous les régimes.
- **R2 — Homologation (pièce C1).** Les voies sont connues (point 6). Restent : engage-t-on la démarche, par la voie en ligne ? Et, à poser **par écrit à l'administration** avec le dossier : le périmètre homologué peut-il se limiter au cœur (point 6 bis) ? une révision du profil vaut-elle nouvelle version ? un service hébergé hors du Niger est-il homologable (compl. 2.2) ? quel coût ? un service gratuit qui produit des factures non certifiées est-il « mis en distribution » au sens de l'art. 828 ? La même lettre peut poser la question du lieu de conservation (compl. 4.3, c).
- **R3 — Lieu de conservation et transfert (pièces C2, C3)** : dix ans « en République du Niger » (art. 801) et transfert hors du Niger sous autorisation (art. 62). Un hébergement à l'étranger y satisfait-il, avec ou sans copie complète tenue au Niger ? Au juriste, **avant** de désigner la cible pour de vrais utilisateurs (`04-architecture.md`, Couche 5 ; T4).
- **R4 — Prélèvements du Niger restés inactifs, et le net à payer.** Au comptable : qui retient le précompte sur les prestations, et sur quels clients, en 2026 ? quelle assiette pour la taxe sur les paiements en numéraire ? la monnaie électronique est-elle un paiement scriptural (timbre) ? une facture réglée en plusieurs fois en espèces porte-t-elle un timbre ou un par acquit ? quelles entreprises retiennent la TVA (circulaire) ? faut-il imprimer le net à payer sur une facture adressée à l'État, et sous quel libellé ? **Le sens du précompte collecté par le vendeur et le redevable du timbre sont levés** (compl. 3.1).
- **R5 — Numérotation** : une suite par type de document sans remise à zéro (proposé), ou une suite par exercice avec le millésime ? Au Niger, à rapprocher des compteurs du module (point 7).
- **R6 — Changer le pays d'une entreprise après un premier document émis** : refusé (proposé).
- **R7 (remplace l'ancienne) — Mode d'arrondi au Niger** : niveau (au franc, par ligne) et base (total hors taxe du groupe) sont au profil (circulaire n° 0001 de 2022) ; le **mode** (au plus proche ou troncature) n'est pas départagé par l'exemple officiel. Le défaut du socle (au plus proche) s'applique, nommé. Au comptable, ou à vérifier sur les cas de test de l'homologation.
- **R8 — Facture d'acompte** : ses mentions propres, et la façon dont la facture finale reprend les acomptes déjà facturés (aucune source lue). Au comptable.
- **R9 — Pièce d'identité du client particulier sur un avoir** (circulaire n° 00067) : la collecter dès maintenant, ou seulement une fois raccordé ? Pour quelle durée ? C'est une donnée personnelle qui porte un identifiant de portée générale (art. 31). Proposition d'attente : prévoir la place, ne rien collecter tant que le Niger n'est pas raccordé.
- **R10 — Positionnement face à l'outil de l'administration** : question de produit, au PO (section « Positionnement »).
- **R11 — Rôle du service au regard de la loi sur les données** (sous-traitant pour les fiches clients, responsable pour les comptes : lecture de l'Architecte) et **désignation du correspondant**. Au juriste et à l'éditeur.
- **R12 — Troisième profil** : écrit-on le Sénégal (compl. 5), et quand ? Décision de produit.
