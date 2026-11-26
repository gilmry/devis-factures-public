# Écarts — mission finale (vitrine refilmée, banc de charge rejoué)

*Tenu par le rôle `extracteur-couche` (arbre `devis-factures-w1`, branche `foyer/finale`, partie de
`63aba1a`), le 2026-11-24. Même règle que `ecarts-fabrication.md`. Numérotation `FIN-E…`. Rien de
fonctionnel ne change : films, index, rapport de charge et ce fichier seulement.*

## À arbitrer par un humain

<!-- arbitrages:debut -->
- **FIN-E3 — le banc de charge ne couvre aucune route livrée depuis le 2026-11-20.** Son scénario
  (`harness/charge/scenario.js`) joue la connexion, l'accueil, les clients, un devis, son envoi, le
  suivi et le PDF du devis. Il ne joue ni facture, ni paiement, ni avoir, ni facture d'acompte, ni
  lien de consultation, ni copie des données, ni export comptable, ni fermeture de compte, ni les
  commandes d'exploitation (extraction, violation). Rejoué tel quel, comme demandé, sans
  l'élargir. Conséquence : « 400 utilisateurs simultanés tenus » vaut pour l'usage « devis »
  seul. L'export d'une période et la copie des données rendent plusieurs fichiers PDF par demande,
  et le PDF est déjà la première étape à rompre : leur coût sous charge est **inconnu**. **À
  décider** : élargir le scénario (une visite « facture, paiement, export ») avant de s'engager
  sur un nombre d'utilisateurs, ou accepter le chiffre comme borne du seul usage « devis ».
- **FIN-E4 — le banc ne prouve rien de l'hébergement.** Poste de développement (Intel Core
  i5-8365U, 4 cœurs et 8 fils, 7,8 Go, WSL 2), machine simulée par un conteneur limité à 1 vCPU et
  1 Go, réseau local, sans TLS ni relais. Le processeur, le disque, le relais HTTP et le voisinage
  de la cible réelle ne sont pas mesurés. Un seul passage : aucune dispersion. Ni le PRD (NF-07
  « à fixer avec la cible ») ni l'architecture ne fixent de seuil chiffré de charge ou de temps de
  réponse du service : les seuils proposés par l'architecture (Couche 4, pour NF-02 et NF-08)
  sont des **poids échangés** (premier affichage ≤ 200 Ko, « nouveau devis » ≤ 100 Ko de plus,
  brouillon ≤ 10 Ko), que ce banc ne mesure pas. Il n'y a donc aucun seuil de la conception à
  tenir ou à manquer ici, seulement le critère du banc (p95 hors PDF < 1 s, p95 du PDF < 3 s,
  erreurs < 1 %). Le banc lui-même (`harness/charge/`) est identique, octet pour octet, à celui du
  passage de référence (`git diff 570ee8e HEAD -- harness/charge/` vide).
<!-- arbitrages:fin -->

## Fabrication

- **FIN-E1 — vitrine refilmée en entier** par `bash harness/gate-lourd.sh bash harness/run-demo.sh`
  (code 0) sur `63aba1a` : 34 parcours, 34 films, 34 récits, tous non vides, tous de ce passage,
  tous cités une fois par `harness/demo/vitrine/index.html` (acompte, export comptable, fermeture
  de compte, lien de la facture compris) ; un film par parcours du banc, aucun sans parcours.
  Données fictives seulement (comptes en `@parcours.invalid`, aucune adresse dans les récits).
- **FIN-E2 — quatre fichiers vidéo vides retirés à la main.** Le film laisse, à côté des 34 films,
  un fichier de 1 366 octets au nom tiré au hasard pour un onglet ouvert par un parcours et
  aussitôt refermé (aucune image). Deux dataient d'un passage antérieur et étaient suivis par git
  sans être cités nulle part ; deux sont nés de ce passage. Les quatre sont retirés (deux
  `git rm`, deux jamais ajoutés). Aucun film ni l'index n'est touché à la main. Le défaut vient du
  banc (un onglet ouvert hors de `pageEnPlus` n'est pas jeté) : non corrigé ici, rien de
  fonctionnel ne devant changer ; il se reproduira au prochain film.
- **FIN-E5 — le banc télécharge une image.** `charge.sh` tire `grafana/k6:1.4.0`, épinglée par
  empreinte, du registre public quand elle manque au poste : c'était le cas (image absente). Aucun
  autre appel vers l'extérieur ; la charge ne vise que la machine locale jetable, retirée à la fin.
- **FIN-E6 — banc rejoué** : `bash harness/gate-lourd.sh bash harness/charge/charge.sh`, code 0,
  commit `3443522`. Dernier palier tenu : 400, comme au passage de référence (`570ee8e`). Tableau
  et comparaison : `docs/pilotage/montee-en-charge.md`, section « Version finale ». Sorties brutes
  (ignorées par git) : `rapports/charge/20261124T024219Z/`.

## Pilotage

- **FIN-E7 — pas de passe `ci.sh`** (consigne) : seuls changent des films, l'index de la vitrine,
  deux documents de `docs/pilotage/`. `PROJET.md` intouché, rien de poussé.
