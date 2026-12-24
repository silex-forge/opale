#!/usr/bin/env bash
# Régénère les flux de référence d'opale-vk et les compare à ceux du dépôt.
#
#   crates/opale-vk/tests/reference/regenerer.sh <venus-protocol> [--ecrire]
#
# <venus-protocol> : un clone de https://gitlab.freedesktop.org/virgl/venus-protocol
# à la révision épinglée (tiers/venus/PROVENANCE.md). Il faut python3 avec
# mako, et un compilateur C. Rien de tout cela n'entre dans le produit ni
# dans la porte : c'est la preuve, rejouable par qui veut, que les vecteurs
# viennent bien des encodeurs de référence.
#
# Sans `--ecrire`, le script échoue si un flux diffère de celui du dépôt.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
amont="${1:?usage : regenerer.sh <venus-protocol> [--ecrire]}"
ecrire="${2:-}"
revision="c26b440a5fb6a861b7e38deeeb18aed786d3ae6b"

if [[ "$(git -C "$amont" rev-parse HEAD)" != "$revision" ]]; then
    echo "regenerer : $amont n'est pas à la révision épinglée $revision" >&2
    exit 1
fi

travail="$(mktemp -d)"
trap 'rm -rf "$travail"' EXIT
mkdir "$travail/pilote" "$travail/serveur"
python3 "$amont/vn_protocol.py" --outdir "$travail/pilote"
python3 "$amont/vn_protocol.py" --renderer --outdir "$travail/serveur"

cc="${CC:-cc}"
"$cc" -std=gnu11 -w -I"$here/harnais" -I"$travail/pilote" -I"$amont/include" -o "$travail/vecteurs" "$here/harnais/vecteurs.c"
"$cc" -std=gnu11 -w -I"$here/harnais" -I"$travail/serveur" -I"$amont/include" -o "$travail/reponses" "$here/harnais/reponses.c"
"$travail/vecteurs" > "$travail/vecteurs.txt"
"$travail/reponses" > "$travail/reponses.txt"

if [[ "$ecrire" == "--ecrire" ]]; then
    cp "$travail/vecteurs.txt" "$travail/reponses.txt" "$here/"
    echo "regenerer : vecteurs.txt ($(wc -l < "$here/vecteurs.txt") flux) et reponses.txt ($(wc -l < "$here/reponses.txt") réponses) écrits"
else
    cmp "$travail/vecteurs.txt" "$here/vecteurs.txt"
    cmp "$travail/reponses.txt" "$here/reponses.txt"
    echo "regenerer : les flux du dépôt sont ceux des encodeurs de référence"
fi
