# Journal des changements du cœur homologable

*Cœur de facturation homologable (ADR-016, point 6 bis) : crates `coeur` et `coeur-adaptateurs`,
profils embarqués. Il a sa **propre version** (celle de leurs deux manifestes, égale à l'entrée la
plus haute de ce journal) et son **empreinte**, calculée par `harness/empreinte-coeur.py` et
rapportée par le contrôle HOM1 de `verify`. Une fois un profil livré raccordé, toute nouvelle
version demandera une homologation (trois mois d'étude, compl. 2.1) : chaque entrée dit ce qui
change pour le calcul et l'émission. Étiquette d'une version livrée : `coeur-v<version>` (posée
par l'humain à la livraison, jamais par un agent).*

## 0.6.0 — 2026-11-21 (non livrée, non attestée)

- Avoir correctif (6.5 ; G2 ; ADR-016, P13 ; FR-050) : lecture publique `emission::sceller_avoir`.
  Un avoir se scelle **depuis la facture qu'il corrige**, telle que son instantané l'a figée
  (parties, émetteur, client, prix, traitements) : l'appelant ne dit que les lignes créditées (rang
  dans la facture, quantité) et le motif. Calcul à la **date d'émission de la facture** (ses taux).
  Contenu contrôlé : origine de type facture ou facture d'acompte, au moins une ligne, un rang
  valide cité une fois, cumul des quantités créditées (avoirs antérieurs compris) au plus celui de
  la facture, une ligne remisée créditée en entier ; sinon refus nommé `RefusEmission::Avoir`
  (codes `origine`, `contenu`, `motif_exige`, `plafond`), rien n'est émis. L'avoir qui crédite tout
  le reste (« solde ») se scelle **par différence** : la somme des avoirs est exactement la facture.
  L'instantané d'un avoir gagne un objet `avoir` (origine, motif, lignes d'origine, solde, plafond,
  date de calcul) ; celui des autres documents ne change pas (mêmes octets). Un avoir sans origine
  passe encore par `sceller_complete` (compatibilité), qui refuse désormais un avoir qui en cite une.
- Règle des avoirs (P13 ; 6.12) : lecture `emission::regle_avoir` — clé `avoir`
  (`motif_obligatoire`, `plafond` = `aucun` | `total` | `total_et_par_traitement_et_par_prelevement`),
  sinon la forme `pieces` sans identifiant, sinon le défaut du socle (motif facultatif, plafond
  `total`) ; une forme inconnue refuse le profil. Plafond fin : base et taxe par traitement, montant
  par prélèvement, cumulés sur les avoirs de la facture. Lectures `reste_a_crediter` et `couverte`
  (la facture couverte par ses avoirs : 6.4).
- Registre des avoirs (6.8 ; P13 `registre_avoirs.colonnes`) : lecture `emission::registre_avoirs`
  (profil, date) → `None` si le profil n'en exige pas, sinon les colonnes dans l'ordre du profil
  (`ColonneRegistre` : libellé, `SorteColonne`). La sorte se déduit du libellé (dates et
  références, motif, identité du client, contacts, pièces ; sinon non collectée) ; une forme
  inconnue refuse le profil.
- Message du plafond : il dit le cumul, la facture et l'excédent (« de N en trop »).
- Montants scellés : type public `emission::MontantsScelles` (et `DocumentEmis::montants`), lus de
  l'instantané ; l'écriture de l'objet `montants` est inchangée.

## 0.5.0 — 2026-11-20 (non livrée, non attestée)

- Moyens de paiement (6.6 ; FR-055, part « paiement ») : clé nouvelle du socle `P10
  moyens_de_paiement` (une liste de moyens, chacun une clé et un libellé, sans clé répétée ; une
  liste mal formée refuse le profil au chargement) et lecture publique `paiement::moyens_de_paiement`
  à la date du paiement. Non renseignée : aucun moyen, aucun paiement (G7). Le profil embarqué du
  Niger passe à la révision 5 (liste « produit », à valider : R1). Aucun changement du calcul, de
  l'émission ni de l'instantané.
- Droit sur l'encaissement (6.13 ; FR-055, part « droit » ; FR-071) : lecture publique
  `paiement::droits_sur_encaissement`. Un paiement fait naître les prélèvements P9 de nature
  `droit_sur_encaissement`, **actifs** à la date du paiement, dont la condition nomme son moyen
  (`condition.moyen_de_paiement`), si la facture n'est pas dispensée (`dispense_facture_ttc_inferieure_a`,
  en unités ; total inconnu : aucun droit, G7) et si leur montant est écrit (`montant_fixe`, en
  unités ; sinon aucun droit, G7). Un droit `par = "facture"` déjà né sur la facture (hors paiement
  contre-passé) ne renaît pas ; la règle d'attente de `P9 plusieurs_paiements` (ou son défaut du
  socle) est rendue pour être nommée. Les valeurs qui ont servi sont rendues en texte canonique
  (`emission::valeur_resolue`, désormais visible dans le crate). Une contre-passation ne fait rien
  naître. Aucun changement du calcul, de l'émission ni de l'instantané : le droit n'entre dans aucun
  total.

## 0.4.0 — 2026-11-20 (non livrée, non attestée)

- Avertissement de non-certification (6.10 ; ADR-016, point 6 ; FR-072, part « avertissement ») :
  règle « avertissement vu », par type de document et par état du dispositif (P12). Tant que le
  dispositif du profil est « requis, non raccordé », une facture, une facture d'acompte ou un avoir
  ne se scelle que si la demande porte, mot pour mot, le texte `P12 avertissement_emission` du jour
  (`Complements::avertissement_vu`, écrit par le service à la confirmation) ; sinon refus nommé
  `RefusEmission::AvertissementNonVu`, rien n'est émis. Le devis n'est jamais concerné, aucun régime
  n'en est dispensé. Requis sans texte, ou état inconnu du socle : refus nommé (aucun texte de
  repli, échoue fermé). Date d'obligation (`P12 obligation`, datée par catégorie) : l'état ne vaut
  qu'à partir de la première commencée ; un profil qui n'en porte pas (le Niger) est obligé depuis
  toujours. Lectures publiques `avertissement_d_emission` et `etat_raccordement`. L'instantané garde
  `avertissement_vu` (texte et provenance) **seulement présent** : un devis, ou un document d'un
  profil sans dispositif requis, garde l'instantané de 0.3.0, octet pour octet. Aucun changement du
  calcul ni du profil embarqué.

## 0.3.0 — 2026-11-19 (non livrée, non attestée)

- Compléments de l'émetteur (4.7, première émission d'un devis ; S6VA-E1) : `Complements` et
  `sceller_complete` ; l'instantané garde l'unité de chaque ligne, la date de validité, les notes,
  les conditions et le motif de chaque exclusion déclarée, pour que le document émis se relise et
  se reprenne (4.12) sans rien relire ailleurs (G4). Texte libre de l'émetteur : non contrôlé contre
  les interdictions (limite nommée, ADR-016, point 4). Chaque champ ne s'écrit que présent :
  `sceller` est `sceller_complete` sans complément, et l'instantané d'un document sans complément ne
  change pas d'un octet (forme 1 inchangée). Aucun changement du calcul.

## 0.2.1 — 2026-11-19 (non livrée, non attestée)

- Forme des numéros (2.3, P8, G3 ; voie 2 du Sprint 5, écrite d'abord sous 0.1.0, reportée ici
  au rapprochement) : un profil permet le réglage quand il dit expressément que des séries
  distinctes sont permises ; le réglage est un préfixe par type de document, qui nomme la
  série (« type:préfixe », nouvelle suite à 1) ; bornes du préfixe choisies par le socle (1 à 8
  caractères, ne finit pas par un chiffre), deux types sous un même préfixe refusés ; le préfixe
  lu sous le verrou du compteur est reçu au scellement, et l'instantané porte préfixe et référence
  **seulement** quand un préfixe est réglé (sans réglage, il ne change pas d'un octet).
- Profil embarqué : Niger, révision 4 (E89, décision du pilote, défaut réversible) : la mention
  « le cas échéant « exonéré » » de l'arrêté n° 000155 (art. 2) vise une opération exonérée d'un
  assujetti (compl. 3.1) et reçoit `regimes` : réservée aux régimes qui facturent la taxe. Une
  facture du forfait bâtie sur le lecteur des mentions se scelle.

## 0.2.0 — 2026-11-19 (non livrée, non attestée)

- Exclusions déclarées (S4V1-E22) : `Parties` porte les exclusions et dispenses que l'émetteur
  déclare pour un document (prélèvement visé, sorte) ; la chaîne refuse celle que le profil ne
  permet pas (P9 `exclusions`, `dispense`) à la date, et retire le prélèvement visé avant son
  assiette. L'instantané d'émission les garde dans ses parties.
- Mentions par régime (S3V2-E19, S4V1-E7) : lecteur des mentions d'un document (P7), par type et par
  régime (`regimes`, sur la valeur ou sur une mention ; absent : tous ; mal écrit : aucun) ; le
  contrôle d'avant le scellement refuse une mention du profil écrite hors de ses régimes
  (`mention_hors_regime`).
- Profil embarqué : Niger, révision 3 (`regimes` sur les références bancaires et sur deux mentions
  de l'arrêté n° 000155, réservées aux régimes qui facturent la taxe).

## 0.1.0 — 2026-11-19 (non livrée, non attestée)

- Briques communes (S0.11) : identifiant, dates, texte borné, quantité exacte ; `Monnaie`,
  `Montant`, `Taux` ; multiplication sur intermédiaire exact et un seul arrondi.
- Profil d'un pays (S0.15) : structure P1 à P14, forme d'une valeur (ADR-016, point 5),
  résolution à une date, révision et empreinte ; lecteur TOML restreint ; empreinte SHA-256.
  Profil embarqué : Niger, révision 2 (révision 1 : sous-valeurs « obligatoire », « documents » et
  trois dates de texte que l'ADR-016 ne porte pas, retirées).
- Chaîne de calcul du socle en neuf étapes (S0.16), défaut d'arrondi tracé ; un prélèvement dû non
  calculable laisse le total dû non calculé (G7) ; une retenue nulle n'est pas une retenue.
- Émission (S0.19) : sceller un document (types du socle offerts par P7, numéro du compteur quand
  le service l'attribue, P8 ; durée de conservation P11 en mois, vide si non renseignée ; date
  calendaire reçue dans le fuseau P14 ; état initial selon P12), instantané canonique et son
  empreinte ; états « émis », « en attente de certification », « refusé par le dispositif » ; port
  `EmissionCertifiee`, sans adaptateur.
- Interdictions d'un profil (S0.20, G8) : contrôle, avant de sceller, de tout ce que le service
  écrit (lignes de taxe, taux, montants, textes venus de la taxe) contre les interdictions du
  régime du jour ; une interdiction inconnue du socle ou une liste non renseignée est un refus.
- Lecteur de parts paramétré par un schéma (S0.21) : `lire_part` et `resoudre_valeurs`, la même règle
  de forme et de résolution prêtée à la part d'exploitation, qui vit hors du cœur (le cœur ne la
  lit pas ; elle n'entre pas dans son empreinte). Le profil (P1 à P14) se lit comme avant.
- Aucune dépendance (bibliothèque standard seule).
