#!/usr/bin/env bash
# Gate `integration` — adaptateurs sqlx (seul adaptateur, ADR-006) contre PostgreSQL réel, via Docker, avec le
# LOGIN SANS PRIVILÈGE de la cible (le gate échoue si le login est superutilisateur ou dispensé de RLS).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/harness/ensure-images.sh"; ensure_rust_image; ensure_postgres; ensure_app_db
# S0.9 : base remise à neuf AVANT (le gate ne dépend pas de ce qu'un autre gate, ou un autre arbre,
# y a laissé), le rôle du propriétaire posé avant les migrations (mode « par rôle »).
ensure_role_proprietaire; reset_schema
docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" \
  "${DB_ENV[@]}" \
  devis-factures-rust:local cargo run --quiet --bin integration
# S0.8 et suivantes : tests d'intégration des adaptateurs (#[ignore] sans base), sur la même base,
# **dans les deux modes d'isolation** (S0.9, ADR-015 point 5), un test à la fois. Le superutilisateur
# du harnais n'y sert qu'à prouver le refus d'un login trop puissant (garde au démarrage).
ADMIN=harnais
# Story 8.2 : l'archive témoin de l'exercice d'extraction, relue ici HORS du service (aucun python
# dans l'image des essais). Dossier provisoire, retiré à la sortie.
TEMOIN="$(mktemp -d)"; chmod 0777 "$TEMOIN"; trap 'rm -rf "$TEMOIN"' EXIT
for mode in role sans_role; do
  echo "intégration des adaptateurs : DF_ISOLATION=$mode"
  docker run --rm --network host -v "$ROOT":/app -w /app "${CARGO_VOLS[@]}" "${DB_ENV[@]}" -e DF_ISOLATION="$mode" \
    -e DF_ADMIN_URL="postgres://$ADMIN:$ADMIN@127.0.0.1:$DF_PG_PORT/$DF_DB?sslmode=require" \
    devis-factures-rust:local cargo test --quiet -p adaptateurs --test identite --test proprietaire --test courriel --test inscription --test entreprise --test mot_de_passe --test clients --test cloisonnement --test devis --test suivi --test reglage --test recherche --test emission --test logo --test identifiants --test prix --test numerotation --test envoi --test prestations --test retrait --test lien --test reponse_lien --test refaire --test remise --test avertissement --test factures --test transformation --test emission_facture --test paiements --test copie --test avoirs --test consultation --test fermeture --test export_comptable --test acompte -- --ignored --test-threads=1
  # Story 8.1 : l'exercice de la commande d'exploitation, sur le binaire du serveur tel qu'il est
  # livré (aucun envoi configuré : les avertissements restent dans la file de la base d'essai).
  # Story 8.2 : de même pour l'extraction des documents conservés d'un compte fermé ; son archive
  # est relue par le programme de relecture de la copie (périmètre « documents-conserves »).
  docker run --rm --network host -v "$ROOT":/app -w /app -v "$TEMOIN":/temoin -e DF_ARCHIVE_TEMOIN=/temoin "${CARGO_VOLS[@]}" "${DB_ENV[@]}" -e DF_ISOLATION="$mode" \
    -e DF_ADMIN_URL="postgres://$ADMIN:$ADMIN@127.0.0.1:$DF_PG_PORT/$DF_DB?sslmode=require" \
    devis-factures-rust:local cargo test --quiet -p df-http --test exploitation -- --ignored --test-threads=1
  python3 -I "$ROOT/harness/relire-copie.py" "$TEMOIN/documents-conserves-$mode.zip"
done
reset_schema
