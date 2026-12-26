#!/usr/bin/env bash
# Écrit sur la sortie la liste des licences des paquets tiers du Cargo.lock,
# telles que chaque paquet les déclare (`cargo metadata`). La porte compare
# cette sortie à LICENCES-TIERCES.md : la liste ne peut pas vieillir.
#
# Usage : outils/licences.sh > LICENCES-TIERCES.md
set -euo pipefail
cd "$(dirname "$0")/.."
cargo metadata --format-version 1 --locked | python3 -c '
import json, sys
meta = json.load(sys.stdin)
ours = set(meta["workspace_members"])
rows = sorted(
    (p["name"], p["version"], p.get("license") or "non déclarée", p.get("repository") or "")
    for p in meta["packages"] if p["id"] not in ours
)
print("# Licences des dépendances tierces")
print()
print("Engendré par `outils/licences.sh` depuis `Cargo.lock` : ne pas modifier à la")
print("main. La porte (`check.sh`) refuse une liste qui ne correspond plus.")
print()
print("Ce sont les licences **déclarées par chaque paquet** dans son manifeste ;")
print("les textes ne sont pas recopiés ici, aucun de ces paquets n’étant")
print("redistribué par ce dépôt.")
print()
print("**Aucun de ces paquets n’entre dans ce qui tourne sur Silex.** Les crates")
print("`no_std` d’Opale (`opale-vk`, `opale-nuanceur`, `opale-scene`, `opale-rendu`,")
print("`opale-venus`, `opale-vulkan`, `opale-silex`) n’ont aucune dépendance hors du dépôt, ce que")
print("la porte vérifie. Tout ce qui suit ne sert qu’aux essais et aux outils de")
print("l’hôte : `naga` et ses dépendances (relecture des nuanceurs, dépendance")
print("d’essai), `libc` (banc `opale-banc`).")
print()
print("Les sources copiées de venus-protocol (`tiers/venus/`, « Apache-2.0 OR MIT »)")
print("ont leur propre avis : `tiers/venus/PROVENANCE.md`, avec l’en-tête `vn_ring.h`")
print("du harnais de référence (MIT), qui en vient aussi et ne sert qu’à l’hôte.")
print("`silex/` se construit avec Quartz et Basalte (Silex, « MIT OR Apache-2.0 ») :")
print("`dependances.toml`.")
print()
print("| Paquet | Version | Licence déclarée | Dépôt |")
print("|---|---|---|---|")
for name, version, licence, repository in rows:
    print(f"| `{name}` | {version} | {licence} | {repository} |")
print()
kinds = sorted({licence for _, _, licence, _ in rows})
print(f"{len(rows)} paquets, {len(kinds)} expressions de licence : " + " ; ".join(f"« {k} »" for k in kinds) + ".")
'
