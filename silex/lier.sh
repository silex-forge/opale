#!/usr/bin/env bash
# Pose le lien `silex/quartz` vers un arbre de Quartz (celui dont
# `scripts/basalte.sh` a rapporté Basalte dans `target/basalte`).
#
#   silex/lier.sh <arbre de Quartz>
set -euo pipefail
cd "$(dirname "$0")"
tree="${1:?usage : silex/lier.sh <arbre de Quartz>}"
[[ -f "$tree/services/rt/Cargo.toml" ]] || {
    echo "$tree n'est pas un arbre de Quartz" >&2
    exit 1
}
[[ -f "$tree/target/basalte/user/sys/Cargo.toml" ]] || {
    echo "$tree n'a pas Basalte (scripts/basalte.sh)" >&2
    exit 1
}
ln -sfn "$(cd "$tree" && pwd)" quartz
echo "silex/quartz -> $(readlink quartz)"
