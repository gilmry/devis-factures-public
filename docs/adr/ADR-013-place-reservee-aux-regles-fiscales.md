# ADR-013 — Place réservée aux règles fiscales et comptables ; forme des sommes non modélisée

- **Statut** : **remplacée par l'ADR-016** (socle commun et profils par pays) le 2026-11-18, sur mandat de Gilles Maury. Le texte ci-dessous est gardé pour l'histoire ; il ne fait plus foi. Ce qui en survit : les règles vivent dans le domaine pur ; la quantité reste exacte ; l'état de paiement n'est jamais gardé.
- **Statut d'origine** : en deux parts
  - **Contrainte : acceptée.** « Aucune règle fiscale n'est codée ni posée par défaut, par aucun persona ni aucun rôle » (registre `PROJET.md`) ; « on avance sur le reste » (ligne Q1, Gilles Maury, 2026-11-18).
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury.
- **Question liée** : O7 (N5, le prix avant le comptable)
- **Amendée le 2026-11-18** : le gate F1 est renommé **FIS1** (le nom F1 est déjà pris dans le `verify` de Carnet). Et une précision : Carnet contient des modules qui portent des sommes, dont certains s'appellent `facture`, `devis` et `paiement` ; **aucun n'est repris**, sous aucune forme (ADR-015, point 3), et le gate FIS1 lit le code porté de Carnet comme le reste.

## Contexte

Neuf points attendent un comptable local, qui n'est pas encore désigné : C1 devise, C2 arrondi et unités, C3 totaux, C4 TVA, C5 état de paiement, C6 correction d'une facture émise, C7 mentions et forme du numéro, C8 obligation de suite des numéros, C9 échelle de la numérotation.

Le PRD (§10) précise : la forme des sommes n'est pas posée, et l'Architecte ne doit pas la figer, « y compris à titre provisoire ».

Le prototype, lui, porte des choix provisoires (`Money`, liste des traitements de TVA, compteurs par année, devise par défaut). Un « provisoire » en base devient vite une donnée réelle à migrer.

## Décision proposée

**1. Toutes ces règles se brancheront dans le domaine pur**, et nulle part ailleurs : ni dans l'écran, ni dans le SQL, ni dans la couche HTTP.

| Point | Point de branchement |
|---|---|
| C1, C2 | Un objet-valeur des sommes, dans le module `commun` : seul endroit où une somme se construit et s'arrondit |
| C3 | Une fonction pure du domaine, appelée par le service seul |
| C4 | Un objet-valeur sur la ligne et sur l'entreprise, où « non renseigné » est une valeur à part |
| C5 | Une fonction pure du module `facturation` ; l'état de paiement n'est jamais gardé |
| C6 | Les transitions de l'agrégat facture, et s'il le faut un nouvel agrégat |
| C7 | Le contenu des instantanés, la règle « brouillon complet », le gabarit du document |
| C8, C9 | Le port `Numeroteur` du module `numerotation`, appelé dans la même transaction que l'émission |

**2. Ce qui n'est volontairement pas modélisé aujourd'hui** : aucun type de somme (ni entier, ni décimal, ni chaîne) ; aucune devise ; aucun taux ni traitement de taxe ; aucun total ; aucun numéro ni compteur ; aucun instantané ; aucun identifiant fiscal ; aucun paiement. Ni dans le domaine, ni dans le schéma, ni dans le contrat, ni dans les écrans, **ni dans les exemples et jeux d'essai**.

**3. Additif seulement.** Chaque point confirmé entre par une migration qui ajoute, par des champs nouveaux dans le contrat, par un module ou un objet-valeur nouveau. La première tranche n'aura rien à défaire.

**4. Un gate le prouve.** Le gate **FIS1**, dans `verify`, échoue si un terme monétaire ou fiscal apparaît dans les migrations, la spec du contrat ou le domaine alors que le registre n'a pas levé le point correspondant. La liste des termes est tenue dans le dépôt et s'allège point par point, sur décision tracée.

**5. La quantité n'est pas une somme.** Elle est gardée exacte, telle que saisie (décimal exact, jamais de nombre flottant), sans arrondi ni calcul. Sa précision utile pourra être resserrée par C2 ou C3.

**6. Les états d'un devis** après « brouillon » sont du vocabulaire métier, pas une règle fiscale ; leurs transitions ne sont toutefois pas codées avant leurs stories.

## Alternatives écartées

- **Un type de somme provisoire** (comme `Money` du prototype) : interdit par le PRD ; sa forme répondrait à C2 à la place du comptable.
- **Des colonnes facultatives posées d'avance** (« prix », « taux », vides pour l'instant) : leur type est déjà une réponse ; et une colonne vide finit remplie.
- **Un prix gardé « comme un simple nombre » ou comme du texte** (N5) : même objection ; en texte, il ne serait ni triable ni vérifiable, et il faudrait le relire à la main le jour de la règle.
- **Des règles réglables par l'utilisateur** (`MVP.md` §2 : « champs configurables ») : un réglage a un type et un défaut ; c'est poser la règle sous un autre nom.

## Conséquences

- La première tranche ne permet ni de chiffrer ni d'envoyer un devis. C'est le constat du PRD ; l'architecture ne le contourne pas.
- **Question O7** (N5) : si le PO veut un prix dans le brouillon avant le comptable, il faut une décision écrite qui accepte de répondre à C2 par avance, puis une révision de cette fiche. L'Architecte recommande de ne pas le faire.
- 21 stories restent en attente du comptable seul. La désignation du comptable (au porteur du projet) est le point qui débloque le plus de valeur.
- Le gate FIS1 demande un peu d'entretien (liste de termes) ; il donne en échange une preuve outillée du critère « aucune règle fiscale présumée ».
- Le jour où C1 et C2 sont confirmés : une fiche ADR nouvelle fixe la forme des sommes, avec le comptable nommé comme source.
