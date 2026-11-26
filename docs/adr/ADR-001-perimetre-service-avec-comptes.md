# ADR-001 — Périmètre : service en ligne avec comptes

- **Statut** : acceptée
- **Décidée par** : Gilles Maury (PO méthode et technique), le 2026-11-18 (registre `PROJET.md`, tableau « Tranchés », ligne « Périmètre du premier produit », et lignes Q2, Q6, Q7)
- **Tracée par** : l'Architecte, le 2026-11-18

## Contexte

Le cadrage d'origine (`MVP.md` §1) décrivait un outil « 100 % côté appareil » : données dans le navigateur, un seul utilisateur, pas de serveur, avec une migration vers un service en ligne « plus tard ». Le prototype présent dans le dépôt suit ce cadrage.

Lecture de l'Architecte (le registre ne donne pas le motif de la décision) : ce cadrage ne tient pas le besoin : un professionnel qui change de téléphone, ou le perd, perd ses clients et ses documents ; et aucune des voies de remise voulues (courriel du service, lien d'acceptation) n'existe sans service.

## Décision

Le premier produit est un **service en ligne avec comptes**.

- Chaque professionnel a un compte ; ses données sont gardées en ligne.
- Un compte = **une seule personne**, seule sur ses données dans la première version.
- On s'identifie par **adresse électronique et mot de passe**.
- **Gratuit d'abord** : ni paiement ni abonnement à construire.
- Le §1 de `MVP.md` est écarté. Le reste de `MVP.md` (états, numérotation à l'émission, instantanés, points fiscaux ouverts) reste une entrée de conception.

## Alternatives écartées

Le registre donne la décision, pas ses motifs. Les motifs ci-dessous sont la lecture de l'Architecte.

- **Appareil seul, sans serveur** (`MVP.md` §1) : écartée par la décision du PO. Lecture de l'Architecte : perte des données avec l'appareil, pas de remise par le service.
- **Appareil d'abord, service ensuite** : non retenue. Lecture de l'Architecte : elle oblige à construire deux fois la conservation des données et à migrer des données réelles.

## Conséquences

- Le produit garde des données personnelles et, plus tard, financières : archétype stateful (ADR-003), niveau CyFun® Essential (ADR-014), authentification et cloisonnement obligatoires avant la première donnée (ADR-005).
- La sauvegarde et la restauration par fichier JSON de `MVP.md` §11 ne sont plus le moyen de conservation ; leur sort est la question Q9 (copie de ses données), ouverte.
- Le travail sans réseau devient un cas à concevoir à part (ADR-009), et non l'état normal.
- Un hébergeur et un lieu de conservation des données sont à désigner (Q11, ouverte).
- « Plusieurs personnes sur un même compte » est hors de la première version ; le propriétaire d'une donnée est un compte, ce qui laisse la place d'ajouter une notion d'équipe sans défaire l'existant.
