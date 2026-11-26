# Image du gate `plancher` (S0.2) — base PUBLIQUE, la même que l'image Rust du projet
# (rust:1.97.0-slim-bookworm), plus deux outils figés par version ET empreinte, pris dans les
# binaires publiés par leurs projets (aucune compilation à la construction de l'image) :
#   - cargo-cyclonedx 0.5.10 (Apache-2.0) : inventaire des composants Rust, CycloneDX ;
#   - cargo-audit 0.23.0 (MIT/Apache-2.0) : analyse des dépendances Rust (base RustSec) ;
# et clippy, composant de la chaîne figée (1.97.0, rustup) : défauts du code, en rapport (E77).
# Construite à la demande par harness/ensure-images.sh (ensure_plancher_image).
FROM rust:1.97.0-slim-bookworm
ARG CYCLONEDX_URL=https://github.com/CycloneDX/cyclonedx-rust-cargo/releases/download/cargo-cyclonedx-0.5.10/cargo-cyclonedx-x86_64-unknown-linux-gnu.tar.xz
ARG CYCLONEDX_SHA256=2e4ef64a53c0a38d4b7d805c593b5f47ecd29821e98d81e484d03abaa0edb95f
ARG AUDIT_URL=https://github.com/rustsec/rustsec/releases/download/cargo-audit%2Fv0.23.0/cargo-audit-x86_64-unknown-linux-musl-v0.23.0.tgz
ARG AUDIT_SHA256=4f01c74ed84b2dffd0b1d37012a62cdf2a92c96e25bdf8eec7fcc0d4d3eb7811
# build-essential et pkg-config : clippy compile les crates qui en ont besoin (ring…), comme l'image
# Rust du projet ; sans eux, un clone neuf (volume de compilation vide) ne passerait pas (E83).
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl xz-utils git build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/* \
    && cd /tmp \
    && curl -fsSL -o cyclonedx.tar.xz "$CYCLONEDX_URL" \
    && echo "$CYCLONEDX_SHA256  cyclonedx.tar.xz" | sha256sum -c - \
    && tar -xJf cyclonedx.tar.xz --strip-components=1 -C /usr/local/bin cargo-cyclonedx-x86_64-unknown-linux-gnu/cargo-cyclonedx \
    && curl -fsSL -o audit.tgz "$AUDIT_URL" \
    && echo "$AUDIT_SHA256  audit.tgz" | sha256sum -c - \
    && tar -xzf audit.tgz --strip-components=1 -C /usr/local/bin cargo-audit-x86_64-unknown-linux-musl-v0.23.0/cargo-audit \
    && rm -f /tmp/cyclonedx.tar.xz /tmp/audit.tgz \
    && rustup component add clippy \
    && cargo cyclonedx --version && cargo audit --version && cargo clippy --version
