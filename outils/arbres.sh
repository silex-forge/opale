#!/usr/bin/env bash
# Refuse toute dépendance de `silex/` prise hors du dépôt, lien suivi : ce
# qui se construit ici vient des révisions épinglées, que `outils/quartz.sh`
# rapporte dans `target/quartz`, jamais d'un arbre de travail voisin. Refuse
# aussi un arbre rapporté qui n'est plus celui de son épingle.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$(pwd -P)"
cargo metadata --manifest-path silex/Cargo.toml --locked --format-version 1 |
    python3 -I -c '
import json, os, sys
root = sys.argv[1] + os.sep
packages = json.load(sys.stdin)["packages"]
paths = [os.path.realpath(p["manifest_path"]) for p in packages if p["source"] is None]
bad = [path for path in paths if not path.startswith(root)]
if bad:
    sys.exit("dépendances hors du dépôt :\n" + "\n".join(bad))
' "$root"
# arbre <dossier> <révision>
arbre() {
    [[ "$(git -C "$1" rev-parse HEAD)" == "$2" ]] || {
        echo "$1 n'est pas à $2 : outils/quartz.sh" >&2
        exit 1
    }
    git -C "$1" diff --quiet HEAD -- || {
        echo "$1 : fichiers modifiés après coup" >&2
        exit 1
    }
}
arbre target/quartz "$(tr -d '[:space:]' <quartz.rev)"
arbre target/quartz/target/basalte "$(tr -d '[:space:]' <target/quartz/basalte.rev)"
