# ADR-014 — Niveau CyFun® visé : Essential, et écarts nommés

- **Statut** : en deux parts
  - **Niveau visé : défaut du registre**, posé le 2026-11-18 selon `foyer/pilote/defaults.md` (« le produit conserve des comptes et des données financières de ses utilisateurs »). Ce n'est pas une ligne du tableau « Tranchés » : aucun PO ne l'a décidé nommément. **À confirmer par Gilles Maury.**
  - **Écart « second facteur » : accepté.** Gilles Maury, le 2026-11-18 (registre, ligne T2). La date de réexamen, elle, est proposée.
  - **Lecture et autres écarts : proposés** par l'Architecte le 2026-11-18.
- **Questions liées** : T8 (confirmation du niveau), T4, T5, T7, T11 (relecture externe), T12 (état par défaut des connexions). T2 est répondue.
- **Amendée le 2026-11-18** : Gilles Maury a répondu à T2 : **première version sans second facteur, écart tracé, avec une date de réexamen** (registre, ligne T2). L'écart n°1 est réécrit ; deux écarts s'ajoutent (6 et 7), venus de la reprise de Carnet.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la session passe à 30 jours glissants (défaut annoncé, O9). La mesure « sessions courtes » qui réduisait le risque de l'écart « pas de second facteur » **s'affaiblit** : restent la révocation des sessions, le verrouillage du compte après 5 échecs et l'adresse confirmée avant d'entrer. L'écart est à réexaminer avant des données réelles.

## Contexte

Le niveau visé règle ce que les gates exigent et ce qui doit être écrit avant de fabriquer. `foyer/skills/conformite.md` (§2bis) donne les exigences par niveau ; les identifiants sont cités ici **sans le texte du référentiel**.

Le projet est porté par très peu de personnes : certaines mesures d'organisation n'ont pas de sens telles quelles et appellent des mesures compensatoires.

Viser un niveau n'est pas l'avoir : aucune vérification par un tiers n'est prévue à ce stade.

## Décision proposée

Le projet **vise Essential** et s'outille pour, dès la conception :

| Sujet | Réponse du projet | Où |
|---|---|---|
| Flux et données cartographiés (ID.AM-03.x, ID.AM-07.1, PR.DS-02.2) | Section « Données et flux » ; tout flux absent est non autorisé | `04-architecture.md` |
| Gestion des vulnérabilités (ID.RA-08.1, automatisation ID.RA-08.2) | Plan écrit, délais, automatisation en CI | `05-plan-vulnerabilites.md` |
| Moindre privilège, accès | Cloisonnement dans les ports et par politique en base ; aucune route d'administration ; login de base sans privilège : **à reconstruire** (écart 7) | ADR-005, ADR-015 |
| Authentification | Argon2id, secrets gardés par empreinte, verrouillage après échecs, adresse confirmée | ADR-005 |
| Données en transit (PR.DS-02.x) | HTTPS partout ; TLS vers la base à activer (le kit ne l'a pas) ; SMTP avec TLS | ADR-006, ADR-010 |
| Développement sûr | Quatre classes de tests, gates identiques en local et en CI, SBOM | ADR-003 |

**Écarts connus, nommés plutôt que cachés**

1. **Second facteur (PR.AA-03.2) : écart accepté.**
   - **Décision** (Gilles Maury, 2026-11-18) : la première version n'a pas de second facteur.
   - **Mesures qui réduisent le risque** : mot de passe de 12 caractères au moins ; verrouillage du compte après 5 échecs ; sessions révocables et courtes (12 heures tant que O9 n'a pas de réponse) ; adresse confirmée avant d'entrer ; aucun compte à privilège dans le produit ; aucune route d'administration.
   - **Hors du code** : les accès de l'équipe (forge, hébergeur, prestataire d'envoi) doivent, eux, avoir un second facteur. À tenir par Gilles Maury.
   - **Date de réexamen proposée** : **au passage à des données réelles, et au plus tard le 2027-05-18** (six mois). La date est une proposition de l'Architecte ; elle est à confirmer ou à changer par Gilles Maury.
   - **Ce que la reprise de Carnet change au coût du réexamen.** Carnet porte un second facteur complet : clé TOTP chiffrée par une clé de service, enrôlement, vérification, dix codes de récupération, « second facteur récent » pour les actions sensibles, programme de rotation de la clé, écrans. Ce code **n'est pas porté** en première version (ADR-015) : moins de code non relu, pas de clé de service à garder. Mais il **reste disponible comme gabarit**, et le socle garde la place : la session a une colonne d'état, la réponse de connexion un champ d'état (une seule valeur aujourd'hui). L'ajouter plus tard est donc un **portage additif** (une migration qui ajoute, des routes en plus, des écrans en plus), sans rupture de contrat et sans réécrire la connexion. Lecture de l'Architecte : le réexamen coûte une décision et un portage, pas une conception. Deux choses resteraient à trancher ce jour-là : obligatoire ou au choix de l'utilisateur ; que faire d'un professionnel qui perd son téléphone.
2. **Chiffrement au repos (PR.DS-01.x).** Les mots de passe et les jetons ne sont jamais en clair. Le reste dépend de l'hébergeur ; le port `Chiffreur` du kit n'a pas d'adaptateur utilisable sans service de clés. **Écart ouvert** jusqu'à T5, à fermer avant le passage à des données réelles.
3. **Sauvegardes, journaux, disponibilité.** Dépendent de la cible de déploiement, pas encore donnée (T4).
4. **Mesures d'organisation** (séparation des rôles, relecture par un second) : porteur quasi seul. Mesure compensatoire : les gates outillés tiennent lieu de second regard, et les points irréversibles s'arrêtent devant un humain.
5. **Boîte d'envoi sur l'appareil** : données lisibles sur un téléphone déverrouillé (ADR-009). Risque résiduel à faire accepter.
6. **Authentification et cloisonnement sans relecture externe.** Carnet, dont ils viennent, n'en a pas eu ; la variante portée est réduite et étendue. **Condition proposée avant des données réelles** : une relecture par un tiers (T11).
7. **État par défaut des connexions à la base.** Le mécanisme repris de Carnet isole une requête faite dans la transaction du propriétaire ; une requête qui l'oublierait verrait tous les comptes, dans les deux modes de Carnet. Sur une base mutualisée s'y ajoute la perte des droits par table ; Carnet réserve ce cas aux données fictives quand plusieurs propriétaires partagent une base, ce qui est le cas ici. **Condition proposée avant des données réelles, quelle que soit la cible** : fermer l'état par défaut (T12, ADR-015 point 5).

## Alternatives écartées

- **Viser Basic** : trop bas pour un service qui garde les données de clients de tiers et, plus tard, des factures.
- **Viser Important** : demande une organisation (rôles séparés, suivi continu) que le projet n'a pas ; à reconsidérer si le service grandit.
- **Ne viser aucun niveau avant la mise en ligne** : les mesures coûtent bien moins cher posées au socle qu'ajoutées après.

## Conséquences

- Le socle porte : CSP (reprise de Carnet), en-têtes de sécurité (repris du kit), verrouillage après échecs, TLS vers la base (à construire), SBOM, détection de secrets, analyse des dépendances (repris de la CI de Carnet).
- Le plan de gestion des vulnérabilités est un livrable de conception ; il lui manque un responsable et un canal de signalement (T7).
- Chaque écart a une échéance : second facteur, réexamen au plus tard le 2027-05-18 ; T4, T5, T11 et T12 avant les données réelles.
- Le cadre de protection des données personnelles applicable au Niger n'est pas identifié (Q11) : il peut ajouter des exigences que cette fiche ne connaît pas.
