# MVP — `devis-factures` (Niger, 100 % client-side)

> Document de cadrage. **Aucune règle fiscale n'est codée ni définie par défaut.**
> Tout ce qui touche à la TVA, à la devise, à l'arrondi et aux calculs reste
> **à confirmer avec un comptable local** avant implémentation.

## 1. Vision
Outil de **devis & facturation** pour TPE/PME/artisans au **Niger**.
- **MVP 100 % client-side** (localStorage), mono-utilisateur, **sans backend**.
- **Export PDF via impression navigateur** (`window.print()` + CSS `@media print`) → **aucune dépendance ajoutée**.
- **Conçu pour une migration Supabase future** (id + `created_at/updated_at` + clés étrangères partout).

## 2. Contexte réglementaire nigérien — 🔴 TOUT À CONFIRMER (indicatif, non figé)
| Élément | Hypothèse visée | Statut |
|---|---|---|
| Devise | Franc CFA **XOF** (BCEAO) | 🔴 à confirmer |
| TVA standard | 19 % (spécifique Niger, vs 18 % UEMOA) | 🔴 à confirmer |
| Taux réduits | 10 % / 5 % (selon biens & services) | 🔴 à confirmer |
| Assujettissement | Selon régime (réel / simplifié / synthétique) | 🔴 à confirmer |
| Identifiants | **NIF** (footer, jamais en-tête) + **RCCM** | 🔴 à confirmer |
| Autorité fiscale | **DGI** — Direction Générale des Impôts | — |
| Mentions TVA | « TVA sur les débits » / « sur les encaissements » ; sinon « non assujetti » | 🔴 à confirmer |

> Principe : ces éléments sont des **champs/options configurables**, jamais des valeurs figées dans le code.

## 3. Périmètre fonctionnel
**Inclus (MVP) :**
1. Paramètres entreprise (identité, TVA, mentions, formats de numéro).
2. Clients (fiche).
3. Devis : brouillon → envoi, lignes, totaux, validité, statuts.
4. Conversion **devis → facture** (report des lignes + instantanés).
5. Facture : brouillon → émission, statuts, **paiements datés** (`payment[]`).
6. Tableau de bord simple (documents récents, statuts).
7. **Export PDF** via impression.
8. **Sauvegarde / restauration JSON**.

**Hors périmètre (V2+) :** backend/cloud, e-facturation DGI, multi-utilisateurs,
avoirs/notes de crédit, mobile money intégré, multi-devises, compta SYSCOHADA.

## 4. Statuts — cycle de vie ≠ paiement
**Cycle de vie (saisi) :**
- **Devis** : `draft · sent · accepted · refused · expired · converted`
- **Facture** : `draft · issued · sent · cancelled`

**Paiement (`PaymentStatus`) — ÉTAT CALCULÉ, jamais stocké :**
- `unpaid | partially_paid | paid` — **déduit** de la somme des `payment[]` vs total TTC.
- Non stocké sur `Invoice` → aucune contradiction possible avec les paiements réels.
- 🔴 Règle exacte de déduction **à confirmer comptable**, **non implémentée**.

## 5. Numérotation
- **Attribution à l'émission** : devis à `sent`, facture à `issued`.
- **Brouillon = `number = null`**, ne consomme pas le compteur → supprimer un brouillon ne crée aucun trou.
- **Séquences séparées** : `sequence_quote { year, counter }` / `sequence_invoice { year, counter }`, incrément à l'émission.
- **Contrainte d'unicité** (type + année) empêche les **doublons** mais **ne garantit pas l'absence de trous**.
- Format **configurable** (aucun format légal imposé). 🔴 Obligation éventuelle « sans saut ni doublon » (OHADA/DGI) à confirmer.

## 6. Instantanés figés à l'émission
Un document émis est **immuable** :
- **Devis** : `client_snapshot` + `company_snapshot` figés à `sent`.
- **Facture** : `client_snapshot` + `company_snapshot` figés à `issued`.
- `client_id` reste une **référence** ; les valeurs faisant foi = celles de l'instantané.

## 7. Modifications interdites après émission
| | Devis envoyé | Facture émise |
|---|---|---|
| Statut de cycle de vie | ✅ | ✅ |
| Paiements | — | ✅ (`payment[]`) |
| Lignes / totaux / snapshots / numéro / dates | 🔒 interdits | 🔒 interdits |
| Retour au brouillon | 🔒 interdit | 🔒 interdit |

- **Corriger un contenu** : 🔴 **à définir après avis comptable** (avoir / rectification / nouveau document) — aucune règle prescrite pour l'instant.
- **Brouillons supprimables** ; **documents émis conservés** et seulement **annulables** (`cancelled`).

## 8. Traitement TVA — représentation neutre (aucune règle fiscale)
Deux champs distincts, pour **ne pas confondre** « non renseigné » avec « exonéré / non assujetti / taux zéro » :
```
vat_treatment : "taxable" | "zero_rate" | "exempt" | "not_subject" | null
vat_rate      : number | null   // significatif seulement si vat_treatment = "taxable"
```
- `null` = **non renseigné** (état inconnu, aucune hypothèse).
- `"zero_rate"` ≠ `"exempt"` ≠ `"not_subject"`.
- La liste est une **représentation de données** ; leur sens fiscal exact et les taux restent **à confirmer**.

## 9. Montants, calculs & arrondi — 🔴 NON DÉFINIS
- Devise visée **XOF** (non figée). Représentation monétaire **provisoire** (`Money`).
- 🔴 **Non définis tant que non confirmés** : formules de totaux, **unité** (entier vs décimal), **arrondi** (mode + portée), nature des montants — y compris pour `payment` et la déduction de `payment_status`.
- Le code **n'implémentera aucun calcul ni arrondi** avant validation comptable.

## 10. Modèle de données (élevé niveau)
```
company_settings   (unique)   — champs fiscaux tous optionnels / null
client             (référentiel maître)
quote + quote_line            — union discriminée sur status ; vat par ligne
invoice + invoice_line        — union discriminée sur status ; vat par ligne
payment                       — liste datée, conservée (MVP)
sequence_quote { year, counter }
sequence_invoice { year, counter }
settings { schema_version, ... }
```
Dates stockées en **ISO `YYYY-MM-DD`** ; horodatages d'audit en ISO 8601 complet.
Le détail typé précis vit dans **`lib/types.ts`**.

## 11. Sauvegarde / restauration JSON
- **Export** : tout le jeu versionné (`settings` + toutes les tables + séquences).
- **Restauration** : validation du `schema_version`, migration si besoin, **remplacement complet** (pas de fusion → évite les collisions d'`id`).
- **Risques** : incohérence de version, altération manuelle → d'où `schema_version` + validation.

## 12. 🔴 À confirmer avec un comptable local (rien codé ni par défaut)
1. Devise (XOF visée, non figée)
2. Arrondi & unités monétaires (y compris paiements)
3. Calculs de totaux (formules lignes/document)
4. Règles de TVA (définition des `vat_treatment`, taux, exonérations, exigibilité, assujettissement)
5. Règle de déduction de `payment_status`
6. Correction d'une facture émise (mécanisme)
7. Mentions obligatoires & format de numéro (footer, NIF/RCCM)
8. Obligation de séquence (« sans saut ni doublon » — OHADA/DGI)


