#!/usr/bin/env bash
# Construit `opaled` et `opale-presente` pour Silex, comme Quartz
# construit ses services : exécutables indépendants de la position,
# chaque segment au début d'une page. Les binaires sont dans
# `silex/target/x86_64-unknown-none/release/`.
#
#   silex/construire.sh [clippy]
#   OPALE_ESSAI=bloque silex/construire.sh   (binaires du scénario gpu-opale-bloque)
#   OPALE_ESSAI=bureau silex/construire.sh   (binaires du scénario gpu-opale-bureau)
#   OPALE_ESSAI=mesure silex/construire.sh   (silex/essais/mesure.py)
#   OPALE_ESSAI=mort silex/construire.sh     (silex/essais/partage.py)
#   OPALE_ESSAI=reprise silex/construire.sh  (silex/essais/reprise.py ; opaled livré)
set -euo pipefail
cd "$(dirname "$0")"
../outils/quartz.sh
../outils/arbres.sh
features=()
case "${OPALE_ESSAI:-}" in
    "") ;;
    reprise) features=(--features opale-presente/essai-reprise) ;;
    *) features=(--features "opaled/essai-$OPALE_ESSAI,opale-presente/essai-$OPALE_ESSAI") ;;
esac
if [[ "${1:-}" == clippy ]]; then
    cargo clippy --locked --release --target x86_64-unknown-none -- -D warnings
    for essai in bloque bureau mesure mort; do
        cargo clippy --locked --release --target x86_64-unknown-none \
            --features "opaled/essai-$essai,opale-presente/essai-$essai" -- -D warnings
    done
    cargo clippy --locked --release --target x86_64-unknown-none \
        --features opale-presente/essai-reprise -- -D warnings
    exit 0
fi
sep=$'\x1f'
CARGO_ENCODED_RUSTFLAGS="-C${sep}relocation-model=pie${sep}-C${sep}link-arg=-zseparate-loadable-segments" \
    cargo build --locked --release --target x86_64-unknown-none ${features[@]+"${features[@]}"}
ls -l target/x86_64-unknown-none/release/opaled target/x86_64-unknown-none/release/opale-presente
