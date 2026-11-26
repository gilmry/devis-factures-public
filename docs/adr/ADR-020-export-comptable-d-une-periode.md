# ADR-020 — Export d'une période pour son comptable : un tableau CSV et les fichiers, dans l'archive de l'ADR-018

- **Statut** : en deux parts
  - **Cadre : défaut annoncé** au registre (`PROJET.md`, ligne Q12 : « export des factures d'une période (fichier tableur et documents) ; pas d'accès comptable en première version »), écrit en exigence par le PRD v0.4 (**FR-063**). Renversable par Gilles Maury d'une phrase.
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18 (architecture v0.7). À valider par Gilles Maury.
- **Défaut réversible posé ici parce qu'il relève du métier** : la forme que lit le logiciel du comptable (séparateur, montants, encodage), à confirmer avec un comptable (question **R21**).
- **Amendée le 2026-11-19** (architecture v0.8, alignement sur le backlog v0.6), sans changer le mécanisme : la story de FR-063 est **7.5** ; une période de **plus de 366 jours est refusée**, jamais tronquée, et le décompte des jours est écrit (point 3) ; le `LISEZMOI.txt` dit à quelle date vaut `etat_paiement` (point 1) ; l'exception `etat_paiement` est écrite au PRD v0.4.1 (commit `0c0d953`, FR-063).
- **Touche** : ADR-018 (même conteneur, même manifeste ; son alternative « CSV » est précisée), ADR-012 (fichiers présentables), ADR-007 (une seule source pour la forme, comparée par `contrat`), ADR-016 (P1, P14, G4, G7 ; FIS1), `04-architecture.md` v0.7.

## Contexte

FR-063 demande, pour une période choisie, **un fichier tableur avec une ligne par document émis** et **le fichier présentable de chaque document**, pour les remettre à son comptable. L'ADR-018 a écarté le CSV **pour la copie complète d'un compte** (pas de place pour un instantané imbriqué ; séparateurs et décimales qui dépendent du logiciel). Ici le besoin est différent : **lire une période dans un tableur**, une ligne par document, sans imbrication.

Contraintes qui départagent :

- **Deux profils** : la même suite passe sur le Niger et sur la fixture France, qui n'ont pas le même nombre de décimales ; aucun flottant nulle part (G6).
- **FIS1** : aucun en-tête de colonne au nom d'une taxe, d'un identifiant ou d'un prélèvement d'un pays.
- **G7** : une valeur « non renseignée » n'apparaît ni comme zéro ni comme un vide inventé.
- **G4** : aucun montant n'est recalculé ; tout vient de l'instantané.
- **Un tableur exécute ce qu'il croit être une formule** : un nom de client qui commence par `=` est une injection.

## Décision proposée

### 1. Le paquet : l'archive de l'ADR-018

**[Choix]** Un fichier `export-comptable-<du>-<au>.zip` (dates ISO 8601, AAAA-MM-JJ), servi en `application/zip`, en pièce à enregistrer, **produit par le même code que la copie** (bibliothèque `zip` hors du cœur, manifeste écrit en dernier, marque de complétude : ADR-018, points 1 et 5).

| Fichier | Contenu |
|---|---|
| `LISEZMOI.txt` | En français : la période, la règle des montants, la règle des cellules vides, **la date à laquelle vaut la colonne `etat_paiement`** (le jour de l'export, fuseau P14), comment ouvrir le tableau, la version du format. Aucune donnée du compte |
| `documents.csv` | Le tableau : **une ligne par document émis dans la période** |
| `documents/<type>-<reference>.pdf` | Le fichier présentable de chaque document, refabriqué depuis l'instantané (ADR-012) |
| `manifeste.json` | Écrit en dernier : `format` (`"devis-factures.export-comptable"`), `version_format` (**1**), période, **liste des colonnes**, chaque fichier avec taille et empreinte SHA-256, `"complet": true` |

Le tableau est **dans** l'archive, pas servi seul : FR-063 veut les documents avec, et la marque de complétude dit au comptable que rien ne manque.

### 2. La forme du CSV (défaut réversible, question R21)

| Règle | Valeur | Raison |
|---|---|---|
| Norme | RFC 4180 : fin de ligne CRLF, champ entre guillemets s'il contient le séparateur, un guillemet ou une fin de ligne ; guillemet doublé | Lue par tous les tableurs |
| Séparateur | **`;`** | Un tableur réglé en français prend la virgule pour le séparateur décimal, et coupe mal un fichier séparé par des virgules. Ce n'est pas une valeur réglementaire : c'est une convention de lecture, au socle |
| Encodage | **UTF-8 avec marque d'ordre des octets** (BOM) | Sans elle, un tableur courant lit mal les accents des noms de clients |
| Première ligne | Les **clés des colonnes**, en français sans accents (celles du domaine) | Génériques : aucune ne nomme une taxe, un identifiant ou un prélèvement d'un pays (FIS1, contrôle lexical) |
| Montants | **Entiers d'unités mineures**, tels que l'instantané les porte, signe compris ; chaque ligne porte `monnaie` (code) et `decimales` (P1) | **Aucun séparateur décimal n'est écrit** : le nombre se lit pareil dans tous les tableurs, quel que soit leur réglage. Même règle que le contrat et la copie (ADR-018, point 3). Pour une monnaie sans décimale, l'entier est le montant lui-même |
| Dates | ISO 8601, `AAAA-MM-JJ`, date d'émission dans le fuseau du profil (`emis_le`, P14) | Reconnue par les tableurs, sans ambiguïté jour / mois |
| Type de document | Clé générique (`facture`, `facture-acompte`, `avoir`), comme les noms de fichiers de l'ADR-018 | Aucun libellé de pays |
| Valeur absente | **Cellule vide** ; un montant nul s'écrit `0` | « Non renseigné », ou sans objet (pas de net à payer distinct), n'est **jamais** écrit `0` (G7). Le `LISEZMOI.txt` le dit |
| Texte venu d'une saisie | Si le texte commence par `=`, `+`, `-`, `@`, une tabulation ou un retour chariot, il est **précédé d'une apostrophe** | Neutralise l'injection de formule. Ne s'applique qu'aux textes ; les montants sont des entiers produits par le service, jamais neutralisés |

**Colonnes, dans cet ordre** (proposition du PM reprise, FR-063 ; version 1 du format) : `type`, `reference`, `date_emission`, `document_origine` (référence de la facture d'un avoir, du devis d'une facture), `client` (nom, tel que l'instantané le porte), `monnaie`, `decimales`, `total_hors_taxe`, `total_taxe`, `total_du`, `net_a_payer_attendu`, `etat_paiement`, `fichier` (chemin dans l'archive, vide si le fichier ne peut pas être fabriqué), `motif_absence_fichier`.

- **Une seule source pour la forme** (ADR-007) : la ligne d'export est un type annoté ; la liste des colonnes et leur ordre sont **produits par le programme qui produit la spec**, dans `openapi/export-comptable.colonnes.json`, et comparés par le gate `contrat`. Une colonne ajoutée **à la fin** garde `version_format` ; un retrait, un renommage ou un changement d'ordre l'incrémente : c'est une rupture, soumise à un humain.
- **La ventilation par traitement de taxe n'est pas dans la version 1** : elle ne peut pas être une colonne par taxe (FIS1). Si un comptable la demande, elle viendra en **second tableau, en format long** (une ligne par document et par traitement, avec la clé et le libellé du profil figés dans l'instantané), additif.

### 3. Ce qui entre, et d'où cela vient

- **Période** : dates calendaires de début et de fin, **comprises**, comparées à `emis_le` (fuseau P14). Fin avant début : refus. **[Choix]** au plus **366 jours** par export (réglable par l'environnement) ; **une période de plus de 366 jours est refusée** (erreur de validation nommée, 400), jamais tronquée ni découpée par le service. Décompte : bornes comprises, la période compte (fin − début + 1) jours ; du 1er janvier au 31 décembre d'une année bissextile, 366 jours, accepté ; 367 jours, refusé. Raison : l'export se produit dans la requête, comme la copie (ADR-018, point 6).
- **Documents** : les factures, factures d'acompte et avoirs émis dans la période (proposition du PM, FR-063, à valider). Pas les devis.
- **Un document qui n'est pas imprimable** (« en attente de certification », « refusé » sur un profil raccordé) : sa ligne est écrite, sans fichier, avec son motif (même règle que l'ADR-018).
- **Tout vient de l'instantané**, au chiffre près, **sauf une colonne** : `etat_paiement`, **à la date de l'export**, déduit des paiements enregistrés et du net à payer attendu (point M5 : jamais gardé). C'est une **exception nommée** au critère `@security` de FR-063 (« aucune donnée hors des instantanés ») : la donnée vient des paiements, en ajout seul, et d'aucune table modifiable. L'exception est écrite dans FR-063 par le PRD v0.4.1 (commit `0c0d953`).
- **Production** : une lecture (`GET`, sous session, propriétaire seul), dans **une seule transaction de lecture**, en flux. Jamais gardée par le service.

## Alternatives écartées

- **Un classeur au format d'un tableur** (`.xlsx`, `.ods`) : une dépendance plus lourde que `zip`, et un format qui porte formules et styles ; le CSV suffit à une ligne par document.
- **Montants en décimal** (`12,50`) : le séparateur décimal dépend du réglage du tableur ; c'est la raison pour laquelle l'ADR-018 a écarté le CSV. L'entier n'a pas ce défaut. Une colonne décimale pourrait s'ajouter à la fin si un comptable la demande, additive.
- **Séparateur virgule** : coupe mal dans un tableur réglé en français.
- **Le JSON de l'ADR-018 à la place du tableau** : FR-063 demande un tableur.
- **Un accès donné au comptable** : hors de la première version (Q12).

## Conséquences

- **La story de FR-063** (**7.5**, backlog v0.6, Sprint 12) **dépend de 1.5** (code de l'archive et du manifeste ; si l'export passe avant, c'est lui qui le pose et 1.5 le reprend), de **6.11** (rendu de la facture, donc T13), de **6.7** (état de paiement déduit) ; les avoirs et factures d'acompte entrent avec 6.5 et 6.9 sans retoucher le code.
- **Aucune dépendance neuve** au-delà de `zip` (ADR-018) : le CSV s'écrit sans bibliothèque. Le plan de gestion des vulnérabilités n'a rien à ajouter.
- L'ADR-018, alternative « CSV », se lit désormais : écarté **pour la copie complète**, retenu **pour l'export d'une période** (cette fiche).
- **Limite nommée** : un tableur peut encore convertir de lui-même une référence qui ressemble à un nombre ou à une date (zéros de tête perdus). Le CSV ne sait pas l'empêcher ; le `LISEZMOI.txt` dit comment ouvrir le fichier en déclarant les colonnes comme du texte.

## Questions pour un humain

- **R21 — Forme lue par le comptable.** Défaut : CSV séparé par `;`, UTF-8 avec BOM, montants en entiers d'unités mineures avec la monnaie et le nombre de décimales, une ligne par document, sans ventilation par taxe. À faire confirmer par un comptable qui travaille au Niger : son logiciel l'importe-t-il ? veut-il la ventilation par traitement ?
