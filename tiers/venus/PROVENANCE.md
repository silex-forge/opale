# Registres XML de Vulkan et de Venus

Ces fichiers ne sont pas d'Opale. Ils sont copiés **sans modification** du
dépôt venus-protocol et servent d'entrée à `outils/opale-gen`, qui en tire le
source d'`opale-vk`.

| Fichier | Avis du fichier | Licence |
|---|---|---|
| `vk.xml` | Copyright 2015-2026 The Khronos Group Inc. | Apache-2.0 OR MIT |
| `VK_EXT_command_serialization.xml` | Copyright 2020 Google LLC | Apache-2.0 OR MIT |
| `VK_MESA_venus_protocol.xml` | Copyright 2020 Google LLC | Apache-2.0 OR MIT |
| `LICENSE-venus-protocol` | Copyright 2020 Google LLC, Copyright 2022 Collabora Ltd. | MIT (licence du dépôt d'origine) |

- Origine : <https://gitlab.freedesktop.org/virgl/venus-protocol>, dossier `xmls/`.
- Révision épinglée : `c26b440a5fb6a861b7e38deeeb18aed786d3ae6b` (4 décembre 2026).
- Les textes des licences Apache-2.0 et MIT sont à la racine du dépôt
  (`LICENSE-APACHE`, `LICENSE-MIT`) ; la licence MIT du dépôt d'origine est
  recopiée ici telle quelle.

Un quatrième fichier en vient, hors de ce dossier :
`crates/opale-vk/tests/reference/harnais/vn_ring.h`, copie exacte de
`tests/vn_ring.h` (Copyright 2020 Google LLC, MIT, texte dans
`LICENSE-venus-protocol`). Il ne sert qu'à compiler, à la main et sur l'hôte,
les encodeurs de référence.

Le générateur Python de venus-protocol (`vn_protocol.py`) n'est **pas**
repris : `opale-gen` est écrit pour Opale, en Rust, sans dépendance.

## Mettre à jour

1. Recopier les trois XML depuis la révision voulue de venus-protocol.
2. Mettre à jour la révision ici et dans `outils/opale-gen/src/lib.rs`
   (`UPSTREAM`).
3. `cargo run -p opale-gen`, relire l'écart de
   `crates/opale-vk/src/genere.rs`, rejouer les essais (les flux de référence
   d'`opale-vk` et l'essai de bout en bout d'`opale-banc`).

Somme SHA-256 des fichiers à la révision épinglée : voir `SHA256SUMS`, que
`check.sh` vérifie.
