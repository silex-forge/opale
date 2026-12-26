# Licences des dépendances tierces

Engendré par `outils/licences.sh` depuis `Cargo.lock` : ne pas modifier à la
main. La porte (`check.sh`) refuse une liste qui ne correspond plus.

Ce sont les licences **déclarées par chaque paquet** dans son manifeste ;
les textes ne sont pas recopiés ici, aucun de ces paquets n’étant
redistribué par ce dépôt.

**Aucun de ces paquets n’entre dans ce qui tourne sur Silex.** Les crates
`no_std` d’Opale (`opale-vk`, `opale-nuanceur`, `opale-scene`, `opale-rendu`,
`opale-venus`, `opale-vulkan`, `opale-silex`) n’ont aucune dépendance hors du dépôt, ce que
la porte vérifie. Tout ce qui suit ne sert qu’aux essais et aux outils de
l’hôte : `naga` et ses dépendances (relecture des nuanceurs, dépendance
d’essai), `libc` (banc `opale-banc`).

Les sources copiées de venus-protocol (`tiers/venus/`, « Apache-2.0 OR MIT »)
ont leur propre avis : `tiers/venus/PROVENANCE.md`, avec l’en-tête `vn_ring.h`
du harnais de référence (MIT), qui en vient aussi et ne sert qu’à l’hôte.
`silex/` se construit avec Quartz et Basalte (Silex, « MIT OR Apache-2.0 ») :
`dependances.toml`.

| Paquet | Version | Licence déclarée | Dépôt |
|---|---|---|---|
| `arrayvec` | 0.7.9 | MIT OR Apache-2.0 | https://github.com/bluss/arrayvec |
| `autocfg` | 1.5.2 | Apache-2.0 OR MIT | https://github.com/cuviper/autocfg |
| `bit-set` | 0.11.1 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-vec |
| `bit-vec` | 0.10.2 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-vec |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck |
| `bytemuck_derive` | 1.12.1 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if |
| `cfg_aliases` | 0.2.2 | MIT | https://github.com/katharostech/cfg_aliases |
| `codespan-reporting` | 0.13.1 | Apache-2.0 | https://github.com/brendanzab/codespan |
| `crunchy` | 0.2.4 | MIT | https://github.com/eira-fransham/crunchy |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent |
| `fixedbitset` | 0.5.9 | MIT OR Apache-2.0 | https://github.com/petgraph/fixedbitset |
| `foldhash` | 0.1.5 | Zlib | https://github.com/orlp/foldhash |
| `foldhash` | 0.2.0 | Zlib | https://github.com/orlp/foldhash |
| `half` | 2.7.1 | MIT OR Apache-2.0 | https://github.com/VoidStarKat/half-rs |
| `hashbrown` | 0.15.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap |
| `libc` | 0.2.192 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc |
| `libm` | 0.2.16 | MIT | https://github.com/rust-lang/compiler-builtins |
| `log` | 0.4.35 | MIT OR Apache-2.0 | https://github.com/rust-lang/log |
| `naga` | 31.0.1 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu |
| `naga-types` | 31.0.1 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell |
| `petgraph` | 0.8.3 | MIT OR Apache-2.0 | https://github.com/petgraph/petgraph |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote |
| `rustc-hash` | 1.1.0 | Apache-2.0/MIT | https://github.com/rust-lang-nursery/rustc-hash |
| `spirv` | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | https://github.com/gfx-rs/rspirv |
| `syn` | 2.0.119 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `syn` | 3.0.10 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `thiserror` | 2.0.24 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thiserror-impl` | 2.0.24 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident |
| `unicode-width` | 0.2.3 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-width |
| `zerocopy` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| `zerocopy-derive` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |

39 paquets, 9 expressions de licence : « (MIT OR Apache-2.0) AND Unicode-3.0 » ; « Apache-2.0 » ; « Apache-2.0 OR MIT » ; « Apache-2.0/MIT » ; « BSD-2-Clause OR Apache-2.0 OR MIT » ; « MIT » ; « MIT OR Apache-2.0 » ; « Zlib » ; « Zlib OR Apache-2.0 OR MIT ».
