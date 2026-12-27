#!/usr/bin/env bash
# Porte de qualité d'Opale.
#
# Usage : ./check.sh            (tout ce qui ne demande pas de carte)
#         ./check.sh --carte    (en plus : l'essai de bout en bout contre
#                                virgl_test_server et la carte de l'hôte)
#
# Étapes : sommes des fichiers tiers, dépendances git, sources de `silex/`
# rapportées, rien de personnel, format, dépendances (aucune tierce
# dans le produit), en-têtes des crates, clippy, construction sans `std`,
# essais (dont : source engendré à jour, modules SPIR-V à jour),
# documentation.
#
# Sur une machine partagée, lancer dans un cgroup à mémoire plafonnée.
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-2}"

mode="${1:-}"
case "$mode" in
    "" | --carte) ;;
    *)
        echo "usage : ./check.sh [--carte]" >&2
        exit 2
        ;;
esac

step() { printf '\n== %s\n' "$1"; }
fail() {
    echo "ÉCHEC : $1" >&2
    exit 1
}

# Crates du produit : `no_std`, sans `unsafe`, sans dépendance tierce.
PRODUCT=()
for manifest in crates/*/Cargo.toml; do
    PRODUCT+=("$(basename "$(dirname "$manifest")")")
done

step "fichiers tiers : sommes de tiers/venus"
(cd tiers/venus && sha256sum --quiet -c SHA256SUMS) || fail "un fichier de tiers/venus a changé"

step "licences tierces : LICENCES-TIERCES.md à jour"
outils/licences.sh | diff -q - LICENCES-TIERCES.md >/dev/null \
    || fail "LICENCES-TIERCES.md ne correspond plus au Cargo.lock : outils/licences.sh > LICENCES-TIERCES.md"

step "dépendances git : dependances.toml"
outils/dependances.sh

# Avant tout `cargo` dans `silex/` : dans un clone neuf, ses manifestes
# nomment des sources qui n'y sont pas encore, et même le format les lit.
step "silex/ : Quartz, et Basalte à la révision qu'il épingle"
outils/quartz.sh
outils/arbres.sh

step "rien de personnel dans les fichiers suivis"
if git ls-files -z -- . ':!tiers' | xargs -0 grep -nIE \
    '/home/[a-z]|/Users/[A-Za-z]|[A-Za-z0-9._-]+@[A-Za-z0-9-]+\.[a-z]{2,}' --; then
    fail "chemin de machine ou adresse dans un fichier suivi"
fi

step "format"
cargo fmt --all --check

step "dépendances : rien de tiers dans le produit, pas de build.rs"
for crate in "${PRODUCT[@]}"; do
    [[ ! -e "crates/$crate/build.rs" ]] || fail "$crate : build.rs"
    # Dépendances normales et de construction, toutes fonctionnalités : seuls
    # les noms « opale-* » et « gres-* » passent.
    foreign=$(cargo tree -p "$crate" -e normal,build --all-features --prefix none --locked |
        awk '{print $1}' | sort -u | grep -v -E '^(opale|gres)-' || true)
    [[ -z "$foreign" ]] || fail "$crate dépend de : $foreign"
done

step "en-têtes : no_std et forbid(unsafe_code) dans chaque crate du produit"
for crate in "${PRODUCT[@]}"; do
    lib="crates/$crate/src/lib.rs"
    grep -q '^#!\[no_std\]' "$lib" || fail "$crate : #![no_std] manque"
    grep -q '^#!\[forbid(unsafe_code)\]' "$lib" || fail "$crate : #![forbid(unsafe_code)] manque"
    if grep -rn --include='*.rs' -w 'unsafe' "crates/$crate/src" | grep -v 'forbid(unsafe_code)'; then
        fail "$crate : le mot unsafe apparaît"
    fi
done

step "unsafe : nulle part hors de outils/opale-banc/src/sys.rs"
if grep -rlw --include='*.rs' 'unsafe' crates outils | grep -v '^outils/opale-banc/src/sys.rs$' \
    | xargs -r grep -nw 'unsafe' | grep -v 'unsafe_code'; then
    echo "ÉCHEC : unsafe hors du module sys du banc" >&2
    exit 1
fi

step "inventaires de l'oubli : aucun champ ignoré par « _ »"
if grep -nE '^\s+\w+: _,$' crates/opale-vulkan/src/lib.rs crates/opale-silex/src/{coffre,confiee}.rs; then
    fail "un champ est nommé puis ignoré : le classer (crates/opale-vulkan/src/inventaire.rs)"
fi

step "clippy (-D warnings, toutes cibles)"
cargo clippy --workspace --all-targets --locked -- -D warnings

step "construction sans std (x86_64-unknown-none)"
for crate in "${PRODUCT[@]}"; do
    cargo build -p "$crate" --target x86_64-unknown-none --locked
done

step "essais"
cargo test --workspace --locked

step "documentation (avertissements refusés)"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

step "silex/ : unsafe seulement dans opale-memoire, les deux partage.rs et aux points d'entrée"
if grep -rnw --include='*.rs' 'unsafe' silex/opaled/src silex/presente/src \
    | grep -v '^silex/opaled/src/partage.rs:\|^silex/presente/src/partage.rs:' \
    | grep -v 'unsafe_code\|unsafe(no_mangle)\|(unsafe { Buffer::new(word) })'; then
    fail "unsafe dans silex/ hors d'opale-memoire, des deux partage.rs et des points d'entrée"
fi
(cd silex && cargo fmt --all -- --check) || fail "silex/ : format"

# Les services de Silex dépendent de Quartz et de Basalte, aux révisions
# épinglées et à elles seules : rapportées plus haut, et vérifiées encore par
# `silex/construire.sh`.
step "silex/ : clippy et construction (opaled, opale-presente)"
silex/construire.sh clippy
silex/construire.sh
step "silex/ : essais d'opale-memoire (accès partagés, tas balayé après l'oubli)"
(cd silex && cargo clippy -p opale-memoire --all-targets --locked -- -D warnings &&
    cargo test -p opale-memoire --locked)

if [[ "$mode" == "--carte" ]]; then
    step "bout en bout : virgl_test_server --venus et la carte de l'hôte"
    # Triangle, anneau (plein, refus de l'hôte, head menteur), « tout oublier »
    # relu sur la carte, composition (les scènes au hasard de la carte
    # logicielle) et cadence, sur la carte de l'hôte.
    cargo run --release -p opale-banc --locked -- tout
    # La première image de Silex, rendue ici : la référence de sa capture.
    cargo run --release -p opale-banc --locked -- premiere
    cargo run --release -p opale-banc --locked -- bureau
fi

printf '\nPorte verte.\n'
