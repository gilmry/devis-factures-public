# Politique de sécurité — Devis-Factures

*Reprise de Carnet (`SECURITY.md`, commit `0599224c`, licence MIT, `AVIS-TIERS.md`), adaptée.*

## Signaler une vulnérabilité

Merci de **ne pas** ouvrir d'issue publique. Signalez la vulnérabilité en privé.

- **Responsable** : *à désigner* (question T7).
- **Canal** : *à désigner* (question T7) ; en attendant, le signalement privé de la forge
  (onglet **Security → Report a vulnerability**), s'il est ouvert sur le dépôt.

Indiquez la version (commit) concernée, les étapes pour reproduire et l'impact supposé. Nous
accusons réception sous 5 jours ouvrés et tenons le déclarant informé jusqu'à la correction. Merci
de laisser le temps de corriger avant toute publication.

## Périmètre

- Le code de ce dépôt (service, pages, harnais) et sa chaîne de contrôles (poste et forge).
- Hors périmètre : les tests de charge ou
  de déni de service ; l'ingénierie sociale ; toute donnée réelle (aucune n'est dans ce dépôt : les
  jeux d'essai sont fictifs, adresses en `.invalid`).

## Ce que fait le service

- La même suite de contrôles tourne sur le poste avant chaque poussée (`.githooks/pre-push`) et sur
  la forge (`.github/workflows/ci.yml` : plancher sur toute branche, suite complète sur la branche
  principale). Aucun contrôle n'a besoin d'un secret de production.
- Chaque passe complète de la branche principale produit un dossier de preuves (inventaires des
  composants, dépendances, licences, secrets, rapport du cœur homologable, garde FIS1) sous un
  manifeste daté et signé par son commit (`harness/preuves.sh`) ; le dossier reste privé.
- Les avis de sécurité des dépendances se trient en revue de jalon
  (`docs/conception/05-plan-vulnerabilites.md`).
- Les détails d'une vulnérabilité ne sont jamais publiés dans ce dépôt avant sa correction.
