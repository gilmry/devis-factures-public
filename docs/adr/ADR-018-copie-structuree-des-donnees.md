# ADR-018 — Copie structurée des données : une archive, un fichier de données décrit, les fichiers présentables

- **Statut** : proposée par l'Architecte le 2026-11-18, en réponse à la correction bloquante **B4** du rapport de validation (`docs/conception/07-validation.md`). À valider par Gilles Maury.
- **Cadre** : défaut annoncé Q9 (registre : téléchargement d'une copie complète, pas de rechargement en première version) ; FR-005 (copie « dans une structure décrite et lisible par un programme ») ; portabilité dans un format électronique structuré (loi n° 2022-59, ADR-016 point 12 ; NF-13). Le PRD laisse le format à l'Architecte (FR-005, « Hors de cette exigence »).
- **Amendée le 2026-11-18**, avec l'architecture v0.7 (PRD v0.4), sans changer le format ni sa version (rien n'est encore fabriqué ; les ajouts sont des champs et une section facultatifs) : (1) `donnees.json` reçoit une section **`prestations`** (FR-081), absente pour 8.2, et chaque client porte **`archive_le`** (vide pour un client courant, FR-027) ; (2) l'alternative « CSV » se lit : écartée **pour la copie complète**, retenue **pour l'export d'une période** à son comptable (ADR-020), qui reprend le conteneur, le manifeste et la marque de complétude de cette fiche.
- **Sert** : la story 1.5 (copie du titulaire) et la story 8.2 (documents conservés d'un compte fermé, « même forme que 1.5 » ; ADR-017, point 7).

## Contexte

FR-005 demande **un seul fichier** qui contienne à la fois des données structurées (entreprise, clients, brouillons, documents émis tels que leurs instantanés les portent, paiements) et le fichier présentable de chaque document émis. Il faut donc un **conteneur**. Le téléchargement se fait sur un réseau lent, et peut couper : `@negative` de 1.5 exige que rien de partiel ne soit présenté comme complet. Carnet n'a pas de bibliothèque d'archive ; le kit non plus.

## Décision proposée

### 1. Le conteneur : une archive ZIP

- **Un fichier** `copie-donnees-AAAA-MM-JJ.zip` (date du jour dans le fuseau du profil, P14), servi en `application/zip`, en pièce à enregistrer (`Content-Disposition: attachment`). **[Choix]** ZIP plutôt que tar : il s'ouvre sans outil sur un téléphone et sur un poste ; compression « deflate » ; noms de fichiers en ASCII.
- **Bibliothèque** : la bibliothèque Rust `zip`, **hors du cœur homologable**, dans `adaptateurs` ; version figée par `Cargo.lock` à la fabrication de 1.5, après vérification de sa licence et de sa maintenance à cette date ; elle entre dans le périmètre du plan de gestion des vulnérabilités. C'est une dépendance **neuve** (ni le kit ni Carnet ne l'ont).

### 2. Ce que contient l'archive

| Fichier | Contenu |
|---|---|
| `LISEZMOI.txt` | En français, texte simple : ce que contient la copie, la version du format, comment la relire, la date de production. Aucune donnée du compte |
| `donnees.json` | **Toutes les données structurées**, en un seul document JSON (RFC 8259), encodé en UTF-8 |
| `schema/donnees.schema.json` | La **description** de `donnees.json` (schéma JSON), pour qu'un autre logiciel la relise sans deviner |
| `documents/<type>-<reference>.pdf` | Le fichier présentable de chaque document émis, refabriqué depuis son instantané (ADR-012) ; `<type>` est la clé générique du type (devis, facture, facture-acompte, avoir), jamais un libellé de pays |
| `manifeste.json` | **Écrit en dernier** : la liste de chaque fichier de l'archive avec sa taille et son empreinte SHA-256, et `"complet": true` |

### 3. La forme de `donnees.json`

- **En tête** : `format` (`"devis-factures.copie"`), `version_format` (entier, **1** pour cette fiche), `produite_le` (horodatage ISO 8601), `perimetre` (`"compte"` pour 1.5, `"documents-conserves"` pour 8.2), `compte_ferme_le` (8.2 seulement).
- **Sections** : `entreprise` (identité, pays, régime, déclarations), `identifiants_legaux`, `clients` (identifiants et qualités compris), `brouillons` (avec leurs lignes ; « à rattacher » quand le client manque), `documents_emis`. Pour 8.2, les quatre premières sections sont **absentes** (le compte fermé ne les a plus) et la section `echeances` donne, pour chaque document, l'échéance de conservation écrite (ADR-017, point 5).
- **Un document émis** : identifiant, type, référence, date d'émission, document d'origine, état d'émission ; **`instantane` recopié tel qu'il est gardé**, jamais recalculé (G4), avec son `empreinte_contenu` telle que S0.19 la calcule, que le programme de relecture peut recalculer ; ses `paiements` (avec moyen, retenues et droits nés du paiement et les valeurs qui ont servi) ; ses traces (`trace_remise`, `reponse_devis`) ; `fichier` (chemin dans l'archive, ou `null` avec `motif_absence` quand le fichier ne peut pas être fabriqué, par exemple un document « en attente de certification »).
- **Règles de forme, celles du contrat** (`04-architecture.md`, « Contrat API ») : **un montant est un entier d'unités mineures**, accompagné du code de sa monnaie et de son nombre de décimales ; jamais de nombre flottant ; dates calendaires et horodatages en ISO 8601 ; identifiants UUID ; noms de champs en français sans accents, ceux du domaine ; régimes, traitements de taxe, types d'identifiants, déclarations et qualités par **leur clé du profil**, accompagnée du code et de la révision du profil. **Aucune liste fermée** de monnaies, de taux, de régimes ni de types d'identifiants dans le schéma (FIS1, contrôle structurel).
- **Une valeur « non renseignée »** absente du document émis est absente de la copie (G7) ; elle n'y apparaît ni comme zéro ni comme vide.
- **Jamais dans la copie** : empreinte de mot de passe, secrets et empreintes de session ou de lien, jetons d'acceptation, file des courriels, journaux, données d'un autre compte.

### 4. La description : produite par le programme, comme la spec du contrat

**[Choix]** Le schéma de `donnees.json` n'est pas écrit à la main. Les types de la copie sont des DTO annotés comme ceux du contrat (`utoipa`, ADR-007) ; le **programme qui produit la spec** produit aussi `openapi/copie.schema.json`, extrait des mêmes composants. Le **gate `contrat`** le régénère et le compare, comme la spec : une copie qui change de forme sans changer sa description fait échouer le gate. L'archive embarque ce fichier sous `schema/donnees.schema.json`.

**Version du format** : un ajout de champ facultatif garde `version_format` ; un retrait, un renommage ou un changement de sens l'incrémente, et c'est une rupture, donc un point soumis à un humain (même règle que le contrat).

### 5. La marque de complétude

- Le `manifeste.json` est le **dernier** fichier écrit. Une archive **sans manifeste**, ou dont une taille ou une empreinte ne correspond pas, est **incomplète**.
- Le répertoire central d'une archive ZIP est à sa fin : un téléchargement coupé donne un fichier que les outils refusent d'ouvrir. L'écran ne dit « copie prête » qu'à la fin du téléchargement ; une coupure le dit (1.5 `@negative`).
- Le programme d'essai de 1.5 (et de 8.2) ouvre l'archive, vérifie le manifeste, valide `donnees.json` contre le schéma et retrouve chaque élément du compte fourni.

### 6. Production

- **[Choix]** Produite à la demande, dans la requête, en flux, **dans une seule transaction de lecture** du propriétaire (lecture cohérente : rien de ce qui s'écrit pendant la copie n'y entre à moitié). La route est une lecture (`GET`, sous session ; aucune écriture).
- **Limite nommée** : un compte très fourni fait fabriquer beaucoup de fichiers présentables. 1.5 mesure la durée sur son compte fourni (`@edge`) ; si elle dépasse ce que la cible tolère pour une requête (T4), la copie passe à une préparation en tâche avec un lien à usage unique, par une révision de cette fiche.
- **8.2** : même programme, appelé par la commande d'exploitation, `perimetre` `"documents-conserves"` ; l'archive est **écrite dans un fichier remis à l'exploitant**, qui la relit avec le programme d'essai de 1.5, puis ne la remet qu'à l'adresse gardée du compte fermé (ADR-017, point 7). Aucun courriel ne la porte.

## Alternatives écartées

- **JSON seul, fichiers présentables encodés dedans** : un fichier lourd et illisible à l'œil ; FR-005 demande aussi les fichiers présentables.
- **Fichiers PDF seuls** : pas une structure lisible par un programme (FR-005, portabilité).
- **CSV** : une table par fichier, sans place naturelle pour un instantané imbriqué ; séparateurs et décimales dépendent du logiciel qui l'ouvre.
- **Un format de facture électronique normalisé** (UBL, Factur-X) : utile pour échanger une facture avec l'administration ou un client, pas pour emporter un compte entier ; il pourra s'ajouter par profil, sans remplacer cette copie.
- **Un schéma écrit à la main** : il dériverait du code ; c'est la dérive que le contrat matérialisé évite (ADR-007).

## Conséquences

- **1.5** : couches et étapes inchangées dans leur liste ; l'étape Ad porte l'archive et le manifeste, l'étape C le schéma produit et comparé par `contrat`. **Au Scrum Master** : retirer la note « choix de l'Architecte, à faire avec la story », citer cette fiche.
- **8.2** : « même forme que 1.5 » se lit « même format, `perimetre` `"documents-conserves"` ».
- Une dépendance neuve (`zip`) entre dans le plan de gestion des vulnérabilités.
- **Au Product Manager** : FR-005 peut citer cette fiche au lieu de « le format exact est un choix de l'Architecte ».
