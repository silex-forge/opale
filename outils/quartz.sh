#!/usr/bin/env bash
# Pose dans `target/quartz` le dépôt de Quartz à la révision de `quartz.rev`,
# et dedans, dans `target/quartz/target/basalte`, celui de Basalte à la
# révision que ce Quartz épingle (son `basalte.rev`) ; puis le lien
# `silex/quartz`. Des sources seulement : rien n'y est construit, et rien
# n'en est commité ici.
#
# Sources : OPALE_QUARTZ_SOURCE et OPALE_BASALTE_SOURCE, sinon les dépôts
# frères `../quartz` et `../basalte` (jamais modifiés : on les clone), sinon
# les dépôts publics.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"

# poser <nom> <révision> <dossier> <source donnée, ou vide>
poser() {
    local name=$1 rev=$2 clone=$3 source=$4
    [[ "$rev" =~ ^[0-9a-f]{40}$ ]] || {
        echo "$name : révision de 40 chiffres hexadécimaux attendue" >&2
        exit 1
    }
    if [[ -z "$source" ]]; then
        source="https://github.com/silex-forge/$name.git"
        [[ ! -d "$root/../$name/.git" ]] || source="$root/../$name"
    fi
    if [[ ! -d "$clone/.git" ]]; then
        mkdir -p "$(dirname "$clone")"
        git init -q "$clone"
    fi
    if [[ "$(git -C "$clone" rev-parse -q --verify HEAD || true)" != "$rev" ]]; then
        git -C "$clone" fetch -q --depth 1 "$source" "$rev" || {
            echo "$name : $rev introuvable dans $source" >&2
            exit 1
        }
        git -C "$clone" checkout -q --force --detach "$rev"
    fi
    echo "$name $rev : ${clone#"$root/"}"
}

lire() { tr -d '[:space:]' <"$1"; }

clone="$root/target/quartz"
poser quartz "$(lire quartz.rev)" "$clone" "${OPALE_QUARTZ_SOURCE:-}"
poser basalte "$(lire "$clone/basalte.rev")" "$clone/target/basalte" "${OPALE_BASALTE_SOURCE:-}"
silex/lier.sh "$clone"
