#!/usr/bin/env bash
# Construit `opaled` et `opale-presente` pour Silex, comme Quartz
# construit ses services : exécutables indépendants de la position,
# chaque segment au début d'une page. Les binaires sont dans
# `silex/target/x86_64-unknown-none/release/`.
#
#   silex/construire.sh [clippy]
set -euo pipefail
cd "$(dirname "$0")"
[[ -e quartz/services/rt/Cargo.toml ]] || {
    echo "silex/quartz absent : silex/lier.sh <arbre de Quartz>" >&2
    exit 1
}
if [[ "${1:-}" == clippy ]]; then
    cargo clippy --release --target x86_64-unknown-none -- -D warnings
    exit 0
fi
sep=$'\x1f'
CARGO_ENCODED_RUSTFLAGS="-C${sep}relocation-model=pie${sep}-C${sep}link-arg=-zseparate-loadable-segments" \
    cargo build --release --target x86_64-unknown-none
ls -l target/x86_64-unknown-none/release/opaled target/x86_64-unknown-none/release/opale-presente
