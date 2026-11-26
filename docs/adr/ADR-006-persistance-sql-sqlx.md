# ADR-006 — Persistance : PostgreSQL, SQL pur par `sqlx`, un seul adaptateur

- **Statut** : proposée
- **Proposée par** : l'Architecte, le 2026-11-18
- **À valider par** : Gilles Maury (le persona Architecte demande une validation humaine du mécanisme de persistance)
- **Amendée le 2026-11-18** : la proposition est confirmée par Carnet, qui a fait le même choix (son ADR-004 : `sqlx` seul, pas d'ORM) ; on reprend son découpage (`adaptateurs/`, migrations `NNNN_nom.{up,down}.sql` embarquées) et ses versions figées. Trois précisions s'ajoutent, ci-dessous.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la phrase « aucune colonne de somme, de taxe, de numéro ni de compteur » est levée. Un montant est un entier long d'unités mineures accompagné du code de sa monnaie, sans valeur par défaut ; les documents émis vivent dans une table en ajout seul (`04-architecture.md` v0.4, Couche 3).
- **Amendée le 2026-11-18 (ADR-017, compte fermé)**, après le rapport de validation (correction B2). Les tables en ajout seul (`document_emis`, `certification`, `paiement`, `trace_remise`, `reponse_devis`, `image_emise`, `echeance_conservation`) refusent **toujours** la modification ; elles refusent la suppression **sauf** sous des conditions que la base vérifie sur ses propres données (compte fermé, échéance de conservation passée, ligne plus citée), par des déclencheurs posés dans leur forme finale dès S0.19. La comparaison se fait à `CURRENT_DATE` (le contrôle G2 du kit refuse `NOW()`) ; aucune durée n'est écrite dans une migration (FIS1) : elle est une donnée de la ligne. En mode par rôle, seul le rôle de la tâche d'effacement a le droit de suppression ; en mode « sans rôle », les déclencheurs sont la seule barrière (limite nommée à l'ADR-017, point 4). `journal_effacement` et `trace_extraction` ne s'effacent jamais.

## Contexte

`kit-actix` livre **deux** adaptateurs de persistance derrière le même port : SQL pur par `sqlx` (lecture et écriture séparées), qui est le défaut, et un ORM (`sea-orm`), choisi par une variable d'environnement. Le kit les tient tous deux pour prouver que le port est enfichable.

`foyer/pilote/defaults.md` : PostgreSQL, « pas d'ORM sauf besoin réel ».

## Décision proposée

- **PostgreSQL**, comme le kit.
- **Un seul adaptateur : `sqlx`**, SQL écrit à la main, requêtes paramétrées, lecture et écriture séparées. L'adaptateur `sea-orm` est retiré à l'instanciation.
- Identifiants **UUID tirés hors de la base** (par le service, ou par l'appareil pour les créations rejouables d'ADR-009).
- Migrations du kit : embarquées, tracées, chacune avec son fichier de retour, SQL portable ; login de l'application sans privilège de schéma.
- **Contrôle de version** sur toute donnée modifiable : colonne `version`, écriture conditionnelle (ADR-009).
- **Connexion chiffrée à la base** : le kit compile `sqlx` sans TLS ; l'activer est un travail du socle, exigé dès que la base n'est pas sur la même machine que l'application.
- Les quantités sont gardées en **décimal exact**, jamais en nombre flottant. ~~**Aucune colonne de somme, de taxe, de numéro ni de compteur** (ADR-013).~~ *(Levée par l'ADR-016 : voir son amendement en tête.)*

**Précisions du 2026-11-18 (reprise de Carnet, ADR-015)**

- **Sécurité par ligne** sur toute table métier, en plus du propriétaire dans les ports (ADR-005 amendée). Les tables globales sont listées avec leur raison.
- **« Login sans privilège de schéma »** : cette propriété du kit **ne s'hérite d'aucun des deux modes d'isolation de Carnet** (ADR-015, point 5) : dans l'un son login est superutilisateur hors transaction du tenant (lu dans son ADR-023), dans l'autre il est propriétaire des tables, et le retour arrière des migrations y est refusé. À reconstruire ici avec la fermeture de l'état par défaut (T12).
- **Connexion chiffrée à la base** : Carnet compile aussi `sqlx` sans TLS. Ce point **reste à construire** ; il ne vient ni du kit ni de Carnet.
- Noms de tables au singulier, identifiants UUID v7 fournis par l'application, comme Carnet. Pour les créations rejouables (ADR-009), l'identifiant vient de l'appareil.
- Le retrait de `sea-orm` n'est plus un écart à faire : on part du découpage de Carnet, qui ne l'a pas.

## Alternatives écartées

- **Garder les deux adaptateurs** : chaque table et chaque test d'intégration en double, pour un besoin (démontrer l'enfichage) qui est celui du kit, pas du produit.
- **L'ORM seul** : cache les requêtes, alors que le cloisonnement et les écritures conditionnelles doivent se lire dans le SQL.
- **Supabase** (idée du prototype) : un tiers et un flux externe de plus, hors du kit ; écarté avec ADR-002.
- **SQLite** : hors du kit ; pas de login sans privilège.

## Conséquences

- Moins de code et un seul jeu de tests d'intégration.
- Réversible : le port de dépôt reste le point d'enfichage ; un second adaptateur peut revenir sans toucher au domaine.
- Le SQL est écrit à la main : la relecture doit vérifier que chaque requête porte le propriétaire (aidée par le gate `integration` et l'analyse des injections SQL).
- **Toute migration en production reste un point d'arrêt** soumis à un humain.
- Écart avec le kit à reverser ou non : décision de Gilles Maury.
