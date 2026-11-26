# Avis — code repris d'autres dépôts

Ce fichier couvre **seulement les pièces reprises** ci-dessous. Devis-Factures lui-même est sous
licence MIT (`LICENSE`, question O11 tranchée le 2026-11-26).

Ce qui vient de Gilles Maury, Carnet (`../rmm`) et kit Foyer (`foyer/kit-actix`), entre dans
Devis-Factures **sous licence MIT** (décision T10, registre, 2026-11-18 ; ADR-015, point de
vigilance b). Une pièce modifiée, réduite ou étendue reste une pièce reprise : elle garde sa ligne.
Chaque pièce de Carnet a son propre commit, dont le message cite le fichier et le commit d'origine ;
sa ligne entre dans le même commit. Rien n'est repris de Carnet hors de cette liste.

## Licence des pièces reprises

```
MIT License

© Gilles Maury

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Le texte de la licence du kit, tel qu'il l'a publié, est gardé dans `LICENCE-KIT.txt`.

## Pièces reprises

Une ligne par pièce. Le contrôle AV1 de `verify` refuse une liste vide, un fichier d'arrivée qui
n'existe pas, une origine inconnue ou un commit d'origine mal écrit.

<!-- pieces:debut -->
| Fichier d'arrivée | Origine | Fichier d'origine | Commit d'origine |
|---|---|---|---|
| `LICENCE-KIT.txt` (et le kit instancié en S0.1, commit `be5df71`) | kit Foyer | `foyer/kit-actix` (dossier entier, fichiers suivis) | `aaaeada7` |
| `application/src/etat_service.rs` | Carnet | `application/src/etat_plateforme.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/erreurs.rs` | Carnet | `http-a/src/erreurs.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/sante.rs` | Carnet | `http-a/src/sante.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/catalogue.rs` | Carnet | `http-a/src/catalogue.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/openapi.rs` | Carnet | `http-a/src/openapi.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/bin/openapi.rs` | Carnet | `http-a/src/bin/openapi.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/tests/contrat.rs` | Carnet | `http-a/tests/contrat.rs` (fin : tests sur le document) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/client.ts` | Carnet | `frontend/src/client.ts` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `harness/run-contract.sh` | Carnet | `harness/contrat.sh` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/astro.config.mjs` | Carnet | `frontend/astro.config.mjs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/layouts/Gabarit.astro` | Carnet | `frontend/src/layouts/Gabarit.astro` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `application/src/identite.rs` | Carnet | `application/src/identite.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/jetons.rs` | Carnet | `adaptateurs/src/jetons.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/crypto.rs` | Carnet | `adaptateurs/src/crypto.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/compte.rs` | Carnet | `adaptateurs/src/compte.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `http/src/auth.rs` | Carnet | `http-a/src/auth.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/proprietaire.rs` | Carnet | `adaptateurs/src/tenant.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/tests/proprietaire.rs` | Carnet | `adaptateurs/tests/isolation.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `harness/run-integration.sh` | Carnet | `harness/integration-sans-role.sh` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/courriel.rs` | Carnet | `adaptateurs/src/courriel.rs` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `harness/parcours/parcours.mjs` | Carnet | `harness/e2e/accessibilite.cjs` (audit axe-core, réduit à la fonction `accessibilite`) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `.githooks/pre-push` | Carnet | `.githooks/pre-push` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `.github/workflows/ci.yml` | Carnet | `.github/workflows/ci.yml` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `SECURITY.md` | Carnet | `SECURITY.md` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/composants/Confirmation.svelte` | Carnet | `frontend/src/components/Activation.svelte` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/pages/confirmer.astro` | Carnet | `frontend/src/pages/activer.astro` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/composants/Connexion.svelte` | Carnet | `frontend/src/components/Connexion.svelte` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/pages/connexion.astro` | Carnet | `frontend/src/pages/connexion.astro` | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/composants/MotDePasseOublie.svelte` | Carnet | `frontend/src/components/MotDePasse.svelte` (demande du lien) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/composants/NouveauMotDePasse.svelte` | Carnet | `frontend/src/components/MotDePasse.svelte` (choix du nouveau mot de passe) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/pages/mot-de-passe.astro` | Carnet | `frontend/src/pages/mot-de-passe.astro` (choix du nouveau mot de passe) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `frontend/src/pages/mot-de-passe-oublie.astro` | Carnet | `frontend/src/pages/mot-de-passe.astro` (demande du lien) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/image.rs` | Carnet | `adaptateurs/src/image.rs` (réduit : une seule variante, bornes du logo, refus nommés ; story S4) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/logo.rs` | Carnet | `adaptateurs/src/logo.rs` (transposé de l'établissement au compte, sans journal ; story S4) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `domaine/src/pdf.rs` | Carnet | `domaine/src/pdf.rs` (adapté : l'erreur est une phrase ; contrôle du fichier fabriqué par le service, story 5.1) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/gabarits/commun.typ` | Carnet | `adaptateurs/gabarits/commun.typ` (modèle de mise en page : A4, pied de page paginé ; sans date du jour ni couleur, données par `sys.inputs` ; story 5.1) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `adaptateurs/src/rendu.rs` | Carnet | `adaptateurs/src/pdf.rs` (générateur typst réduit : moteur, sources statiques, polices embarquées, verrou de compilation, contrôle de sortie ; sans fusion de PDF ; décision T13 ; story 5.1) | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
| `Cargo.toml` | Carnet | `Cargo.toml` (lignes `typst`, `typst-pdf`, `typst-as-lib`, `lopdf`, mêmes versions et options : `typst` et `typst-pdf` 0.15, `typst-as-lib` 0.17 sans options par défaut, polices embarquées ; `lopdf` 0.47 sans options par défaut, ici en dépendance de test seule ; leurs lignes `workspace` dans `adaptateurs/Cargo.toml`) ; décision T13 ; story 5.1 | `0599224caa672d236a8fa750a8d2185a59bc26ef` |
<!-- pieces:fin -->
