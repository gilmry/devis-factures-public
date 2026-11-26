# Écarts de fabrication — vague B0b, voie 2 (S0.11, S0.15, S0.16, S0.17)

*Tenu par le rôle `extracteur-couche` de la voie 2 (arbre `devis-factures-w2`, branche
`foyer/b0b-voie2`). Même règle que `ecarts-fabrication.md` : un écart entre la conception et ce qui
est fabriqué s'écrit ici, daté, avec ce qu'il coûte et qui peut le renverser ; les documents de
conception ne sont pas modifiés. Les numéros (V2-E…) sont propres à cette voie, pour ne pas
croiser ceux de la voie 1 ; le pilote les reportera au rapprochement.*

## S0.11 (2026-11-19)

- **V2-E1 — test `@happy` de S0.4 « crates du cœur vides au départ »** : il ne pouvait que passer au
  rouge dès la première brique du cœur. Il est remplacé par « les crates du cœur existent et portent
  leur frontière (ADR-016, point 6 bis) ». Rien d'autre ne change dans `harness/tests/s0-4.sh`.
- **V2-E2 — défaut du contrôle H1 de `verify`, corrigé** : `find | xargs sed | grep -q` sous
  `pipefail` rendait « faux » dès que la sortie dépassait un tampon (`grep -q` sort tôt, `sed` meurt
  d'un tube cassé) : avec les sources du cœur, H1 ne voyait plus un `sqlx::` posé dans
  `application/` (test `@negative` de S0.4 rouge). `grep` lit désormais tout son flux.
- **V2-E3 — `Version` dans `domaine`, `CompteId` laissé à la voie 1** : l'architecture (Couche 1)
  garde `CompteId` et `Version` hors du cœur. `Version` est un fichier neuf, `domaine/src/version.rs`
  (une ligne `pub mod` dans `domaine/src/lib.rs`) ; `CompteId` sert le propriétaire en base, porté
  par la voie 1. `domaine` ne dépend toujours pas du cœur (E17 demeure).
- **V2-E4 — bornes techniques choisies dans le cœur** (défauts annoncés, réversibles ; ce ne sont pas
  des règles fiscales) : une `Monnaie` a au plus **4** décimales (la norme ISO 4217 n'en connaît pas
  plus) ; un `Taux` est un **pourcentage** de moins de **1 000 %** (trois chiffres avant la virgule,
  six après) ; une quantité se relit avec le séparateur « . » (« 12,5 » saisi se relit « 12.5 »,
  mêmes chiffres, zéros de la fraction gardés) ; un horodatage s'écrit
  `AAAA-MM-JJTHH:MM:SS[.fraction](Z|±HH:MM)`. Un montant : 15 chiffres d'unités mineures, comme
  l'ADR-016 le dit.
- **V2-E5 — `Monnaie` et `Taux` sans constructeur public** : `depuis_profil` est `pub(crate)` ; seuls
  le module `profil` du cœur (S0.15) et les tests du cœur les construisent. Le contrôle est tenu par
  le compilateur (champs privés) et relu par `harness/tests/s0-11.sh` ; le contrôle structurel FIS1
  complet reste S0.18.
- **V2-E6 — tests par propriétés écrits à la main** (générateur déterministe xorshift, bibliothèque
  standard) : `proptest` ou `quickcheck` entreraient au verrou comme dépendances du cœur, que le test
  `@security` de S0.4 refuse, même en `dev-dependencies`.
- **V2-E7 — « aucun nombre flottant »** se contrôle sur les types `f32` et `f64` (commentaires
  retirés) : un littéral flottant sans type écrit finirait typé `f64` et serait refusé par le
  compilateur à son premier usage avec un entier.

## S0.15 (2026-11-19)

- **V2-E8 — lecture des profils dans le cœur, sans bibliothèque** : un sous-ensemble strict de TOML
  (tables, tableaux de tables, textes, entiers, booléens, listes, tables en ligne ; ni flottant, ni
  clé en double), écrit dans `coeur/src/profil/lecture.rs`. Raison : le cœur homologable garde des
  dépendances minimales (ADR-016, point 6 bis) ; la bibliothèque `toml` en tirait huit
  (serde, toml_edit, winnow…). `verify` relit les mêmes fichiers avec `tomllib` (Python) : deux
  lecteurs indépendants. `coeur-adaptateurs` ne fait qu'embarquer les fichiers (`include_str!`).
- **V2-E9 — forme du fichier** (défaut annoncé) : une section `[profil]` (code, nom, révision) et
  une liste plate `[[valeurs]]` ; chaque valeur porte `parametre`, `cle`, `id` facultatif,
  `valeur` (table), les champs du point 5, et **`etat_adr`** : les fragments de la table de
  correspondance qui lui donnent sa forme. Les clés permises par paramètre sont la table `CLES` du
  cœur (`coeur/src/profil/schema.rs`), lue telle quelle par `verify`. Un décimal (taux) s'écrit en
  texte (« 5.5 ») ; les dates en texte `AAAA-MM-JJ`.
- **V2-E10 — sous-valeurs sans état nommé, laissées « non renseignées »** (règle : aucune valeur
  inventée) : le groupe **A** de l'exonération (P4 : la cellule ne nomme que « mention » et
  « liste ») ; le **RCCM sur le devis** (P7 : la cellule ne nomme que « NIF » et « absence de
  liste ») ; la source des lignes « Format du NIF », « mentions de la facture d'acompte » et « sens
  des montants », dont la colonne Source est « — » (source écrite : « aucune section citée »). Fixture
  France : l'état de la ligne P3 (« mention : recoupé ») est appliqué aux deux régimes ; les types
  offerts (P7) sont un `choix` de la fixture, la cellule ne parlant que de la facture d'acompte.
- **V2-E11 — contrôle de correspondance « par fragments »** : un fragment est une clé en gras ou
  entre guillemets de la première colonne de la table du point 5 (« … » vaut une suite de mots) ;
  une cellule « État » trouve sa ligne si elle contient au moins un fragment. Les fragments courts
  (« 2026 », « aucun », « établi ») rendent ce contrôle **permissif** : il prend une cellule
  nouvelle sans aucun fragment connu, pas une cellule qui en contient un. Les contraintes d'une
  ligne (origine, confiance, nature) sont lues de ses colonnes et vérifiées valeur par valeur.
  « idem » reprend la cellule du dessus. La tournure « en attendant, … » (sous la table) est un
  fragment `defaut_du_socle`.
- **V2-E12 — révision d'un profil publié** : `verify` compare chaque profil au dernier commit ; un
  contenu changé sans révision plus haute est refusé. Un profil est « publié » dès qu'il est commité.
- **V2-E13 — refus de démarrer : fonction livrée, appel non branché** :
  `adaptateurs::profils::catalogue_au_demarrage(date)` charge le catalogue livré, le valide et
  vérifie chaque fuseau P14 ; elle est testée directement. Son appel (une ligne dans
  `http/src/main.rs`, avant l'écoute, refus en 78) n'est pas fait : le HTTP est hors de la voie 2.
  **À brancher au rapprochement des voies.**
- **V2-E14 — `jiff` 0.2, base IANA embarquée** (`default-features = false`, `std`,
  `tzdb-bundle-always` : pas de lecture de la base du système), dans `adaptateurs` seulement. Verrou :
  `jiff` 0.2.46, `jiff-tzdb` 0.1.10, qui embarque la **tzdata 2026f**, et non la 2026e du poste
  citée par l'ADR-016 (P14) : sans effet sur `Africa/Niamey` et `Europe/Paris` ; la version servie
  sera inscrite dans l'instantané (S0.19). Licence : Unlicense ou MIT. À inscrire au plan de vulnérabilités
  (`05-plan-vulnerabilites.md`, document de conception : non modifié ici).
- **V2-E15 — empreinte SHA-256 écrite dans le cœur** (`coeur::commun::sha256_hex`, vecteurs de la
  norme en test) : empreinte d'un profil = SHA-256 du fichier embarqué.

## S0.16 (2026-11-19)

- **V2-E16 — la chaîne vit dans le cœur** (`coeur/src/calcul/`), entrée : lignes saisies (prix
  unitaire, quantité, remise, traitement, nature d'opération) et parties (régime, déclarations de
  l'émetteur, qualités et identifiants présents du client), à une date ; aucun total n'entre de
  l'extérieur. La remise est un montant **de ligne** (pas par unité).
- **V2-E17 — ce que le socle prend en charge, nommé** : niveau d'arrondi « ligne » et unité
  « unité mineure » seulement (les seules valeurs des deux profils et du défaut) ; base de la taxe
  « total du traitement » (défaut) ou « ligne » ; mode « au plus proche, demie loin de zéro »
  (défaut) ou « troncature ». Une autre valeur de profil est un refus nommé, pas un calcul
  approché. L'arrondi en espèces reste à zéro (aucun profil n'en déclare).
- **V2-E18 — lecture des prélèvements** (défauts annoncés) : assiette `hors_taxe`, `toutes_taxes`
  ou `montant_de_taxe` ; `part = "integrale"` pour une retenue de toute la taxe ; barème par
  présence d'un identifiant du client ; `operations` : si le document mêle des opérations visées et
  d'autres (ou une opération non déclarée), l'assiette n'est **pas** calculée (G7, raison tracée)
  plutôt que répartie ; un `seuil_atteint` (≥) n'existe que dans le profil d'essai synthétique, aucun
  vrai profil n'en ayant d'actif. Une condition de moyen de paiement ne se remplit jamais à
  l'émission.
- **V2-E19 — un régime qui facture la taxe peut employer un traitement sans taxe** (par exemple le
  groupe du forfait au réel) : aucune source ne l'interdit ; rien n'est refusé. À trancher avec les
  interdictions (S0.20).
- **V2-E20 — valeurs attendues** : `profils/ne.attendus.toml` (l'exemple officiel, sourcé, joué
  sous sa forme scindée 500 × 83 puis 64 × 1, plus sept cas construits) et
  `profils/fixtures/fr.attendus.toml` (deux cas construits). Les cas construits ne sont pas des
  valeurs réglementaires : ils prouvent le mécanisme sur les valeurs du profil. La fixture France
  n'a aucun traitement sans taxe : un document au régime de la franchise n'y est pas calculable
  (rien ne lui est imposé), ce qui relève de S0.20.

## S0.17 (2026-11-19)

- **V2-E21 — version propre au cœur** : `version = "0.1.0"` écrite dans les deux manifestes du cœur
  (au lieu de `version.workspace`), égale à l'entrée la plus haute de `coeur/JOURNAL.md` (journal
  des changements). Étiquette d'une version livrée : `coeur-v<version>`, posée par l'humain ; aucune
  n'est posée ici (les étiquettes sont communes aux arbres de travail).
- **V2-E22 — périmètre de l'empreinte** (défaut annoncé) : manifestes, `src/` et journal des deux
  crates du cœur, **sans** les fichiers de tests (`tests/`, `tests.rs`, hors du programme) ; les
  profils de la liste `PROFILS_LIVRES` (ni fixtures, ni attendus, ni part d'exploitation) ; la
  fermeture des dépendances du cœur lue dans `Cargo.lock` (nom, version, somme), pas le verrou
  entier : une dépendance de la voie 1 ne la change pas.
- **V2-E23 — HOM1 en deux parts** : le rapport (empreinte, version, commits du cœur depuis la
  dernière étiquette, ou depuis le premier commit) **ne bloque pas** ; la règle « dépendances du
  cœur figées à une version exacte, aucune par chemin hors du cœur » **bloque** (test `@security`
  de la story) et **ferme E30**. Un rapport impossible (cœur illisible) fait échouer `verify` :
  jamais un rapport muet.
- **V2-E24 — `AGENTS.md`** : un paragraphe ajouté sous la table des gates (PRF1, HOM1, suite
  commune), sans retoucher la ligne `verify` de la table.

## Relecture de fin de voie (2026-11-19)

- **V2-E25 — `Profil::taux_ecrit` fermé** (`pub(crate)`) : il construisait un `Taux` depuis un texte
  hors d'un profil, pour toute crate. Le contrôle de `harness/tests/s0-11.sh` couvre désormais tout
  le cœur : aucune fonction publique sans `self` ne rend une `Monnaie` ou un `Taux` (vu rouge avant
  la correction).
- **V2-E26 — G7 jusqu'aux étapes 7 et 8** : un prélèvement dû mais non calculable (opération non
  déclarée ou mêlée, assiette ou taux non établis) laisse **non calculés** le total dû et le net à
  payer, au lieu de les rendre sans lui. **Une retenue nulle n'est pas une retenue** (régime du
  forfait ou ligne exonérée, client État) : le net à payer reste absent. Deux cas ajoutés aux
  attendus du Niger ; tests vus rouges avant la correction.
- **V2-E27 — révision 2 des deux profils** : retrait des sous-valeurs que les tables de l'ADR-016
  ne portent pas (`obligatoire`, `documents` en P5 et P6 ; trois `texte_du` de P12 sur des lignes
  qui ne citent aucun texte : mode, hors connexion, homologation). Aucun code ne les lisait.
  `coeur/JOURNAL.md` le dit ; la version du cœur reste 0.1.0 (non livrée, non attestée).
- **V2-E28 — PRF1 contrôle aussi le dernier commit** qui touche un profil contre le précédent :
  sur un arbre propre (à la barrière), le contrôle arbre contre `HEAD` ne voyait rien.
- **V2-E29 — dates par prudence** (règle du point 5 : une sous-valeur sourcée à la fois par le code
  et par un autre texte prend `constatee_au`) : exigibilité (P4), obligations annexes de la
  conservation (P11) et régimes concernés par le dispositif (P12) sont « 2026 » en
  `constatee_au 2026-11-18`, pas en `en_vigueur_du 2026-01-01`. Choix de lecture, réversible.
- **V2-E30 — rouge d'abord** : observé pour S0.11 (21 tests rouges sur ébauches), S0.16 (deux tests
  rouges, profil d'essai et cas de refus corrigés) et la relecture de fin de voie ; pour S0.15 et
  S0.17, les tests ont été écrits avec le code, dans la même passe, sans passage rouge observé.
- **V2-E31 — base du harnais partagée entre les deux arbres** : le conteneur
  `devis-factures-postgres` et sa base `devis_factures_app` sont communs aux voies 1 et 2. Après un
  gate de la voie 1, la base porte ses migrations 2 et 3 (`identite`, `proprietaire`), inconnues de
  cet arbre : le gate `integration` de la voie 2 sort en 101 (`migrations: VersionMissing(2)`), sans
  défaut du code. La CI de fin de voie a été rejouée, sous le verrou, après `reset_schema` (base
  remise à neuf), puis `bash harness/ci.sh` : verte. À corriger dans le harnais (rôle `harnais`) :
  une base par arbre de travail, comme le dossier de compilation (E25).
