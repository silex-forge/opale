#!/usr/bin/env bash
# Vérifie `dependances.toml` par l'outil de Grès (`gres-dependances
# verifier`) : tout amont git est déclaré, à la révision que le dépôt
# épingle, sous une licence admise. L'outil est construit une fois, à la
# révision ci-dessous, dans `target/outils`.
set -euo pipefail
cd "$(dirname "$0")/.."
rev=b50220c4b9cc7c213e6d5a06946e8f7fd68ab227
tool=target/outils/bin/gres-dependances
if [[ ! -x "$tool" || "$(cat target/outils/rev 2>/dev/null)" != "$rev" ]]; then
    cargo install --quiet --locked --git https://github.com/silex-forge/gres \
        --rev "$rev" gres-dependances --root target/outils
    echo "$rev" >target/outils/rev
fi
"$tool" verifier --depot .
