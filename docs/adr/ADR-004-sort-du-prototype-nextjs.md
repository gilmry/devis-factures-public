# ADR-004 — Sort du prototype Next.js

- **Statut** : proposée, pour la phase B0. **Rien n'est déplacé ni supprimé par cette fiche.**
- **Proposée par** : l'Architecte, le 2026-11-18
- **À décider par** : Gilles Maury (modalité technique), avec l'accord du porteur du projet, dans le dépôt duquel vit le prototype (questions T9 et O8)
- **Amendée le 2026-11-18** : Tailwind n'est plus conservé (ADR-008 amendée : on part du gabarit et des styles de Carnet) ; le gate F1 est renommé FIS1 (le nom F1 est déjà pris dans le `verify` de Carnet). Le reste de la proposition ne change pas ; elle est devenue la question T9.
- **Amendée le 2026-11-18 (2)** : précision d'ordre, pour que le registre et les documents disent la même chose : le rangement du prototype (étiquette git, dossier `prototype/`) est **le préalable de S0.1**, première story du socle, qui pose le kit à la racine. Il attend la décision T9/O8 (Gilles Maury, avec l'accord du porteur du projet) ; rien n'est déplacé avant.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : le gate FIS1 est redéfini (« aucune valeur propre à un pays hors d'un profil ») ; il continue d'ignorer `prototype/`. Le type `Money` du prototype reste non repris : le type monétaire est celui de l'ADR-016.
- **Amendée le 2026-11-19 (architecture v0.9, écart E12 de B0a)** : point 7, une exception, plus stricte : le détecteur de secrets (gitleaks, plancher) lit l'arbre de travail **hors** `prototype/`, mais **tout l'historique git, prototype compris** ; un secret commité est fuité, où qu'il soit. Les autres gates ignorent toujours `prototype/`.

## Contexte

Le dépôt contient un prototype Next.js 16 / React 19 / Tailwind 4, données dans le navigateur : écrans clients, devis, factures, paramètres, sauvegarde, tableau de bord. Le registre dit : « laissés tels quels ; leur sort se décide en phase B0 ».

Le kit Rust s'instancie à la racine d'un dépôt (`Cargo.toml`, `src/`, `public/`, `harness/`). Le prototype occupe aussi la racine (`app/`, `lib/`, `package.json`). Les deux ne peuvent pas y vivre ensemble sans se gêner (deux `package.json`, deux `public/`).

Le prototype a une vraie valeur : il montre les écrans que le PO a en tête, leur vocabulaire, leur enchaînement. Il porte aussi des choix que le projet s'interdit : un type de somme provisoire (`Money`), une liste de traitements de TVA, des compteurs de numérotation, et une devise posée par défaut dans le code (`DEFAULT_CURRENCY` dans `app/(app)/_lib/quotes-store.ts`).

## Décision proposée

1. En B0, **poser une étiquette git** sur l'état actuel (par exemple `prototype-nextjs`), pour le retrouver intact.
2. **Déplacer le prototype dans un dossier `prototype/`**, par `git mv` (l'historique est gardé), avec une note en tête : « référence d'écrans, non maintenu, ne fait pas foi ».
3. **Instancier le kit à la racine.**
4. Le prototype sert de **référence visuelle et de vocabulaire** pour les écrans (mise en forme, libellés, enchaînements). Sa mise en forme est reprise à la main dans les styles du produit ; Tailwind n'est pas conservé (ADR-008).
5. **Aucun code du prototype n'est repris tel quel** dans le produit. En particulier ne sont pas repris : `Money`, `VatTreatment`, les séquences `{année, compteur}`, la devise par défaut, les prix dans les lignes, le stockage dans le navigateur comme source de vérité.
6. `MVP.md` et `README.md` restent à la racine comme entrées de conception ; le `README.md` sera à réécrire quand le produit existera.
7. Les gates du projet **ignorent** `prototype/` (ni build, ni analyse) ; le gate FIS1 (aucun terme fiscal dans le produit) ne le lit pas non plus.

## Alternatives écartées

- **Supprimer le prototype** : on perd la référence d'écrans que le PO reconnaît. Possible plus tard, quand les écrans du produit l'auront remplacée.
- **Le laisser à la racine à côté du kit** : collisions de fichiers, deux chaînes de construction, risque qu'un agent prenne le prototype pour le produit.
- **Le garder seulement sur une branche ou une étiquette** : il disparaît de la vue de travail ; la comparaison écran par écran devient pénible.
- **En faire le frontend du produit** : contraire à ADR-002 (îlots d'abord, contrat matérialisé) ; il faudrait défaire son stockage local et ses types fiscaux provisoires.

## Conséquences

- Un commit de déplacement en B0, à faire **avant** l'instanciation du kit, validé par un humain.
- Les dépendances du prototype ne sont plus suivies : il ne doit jamais être déployé. Le plan de gestion des vulnérabilités l'exclut de son périmètre et le dit.
- Risque : qu'un contributeur corrige le prototype au lieu du produit. Mesure : la note en tête du dossier.
- Si le porteur du projet préfère garder le prototype utilisable pour des démonstrations, il le reste depuis l'étiquette git, sans rien changer à cette décision.
