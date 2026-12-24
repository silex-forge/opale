//! `opale-gen` : engendre le source d'`opale-vk`.
//!
//! Entrées, toutes dans le dépôt : les trois registres XML de
//! `tiers/venus/` (épinglés, voir `tiers/venus/PROVENANCE.md`) et la liste
//! blanche `outils/opale-gen/liste-blanche.txt`. Sortie :
//! `crates/opale-vk/src/genere.rs`.
//!
//! Outil de l'hôte, jamais livré ; aucune dépendance.

pub mod emission;
pub mod registre;
pub mod xml;

use std::path::Path;

/// Chemin du source engendré, depuis la racine du dépôt.
pub const OUTPUT: &str = "crates/opale-vk/src/genere.rs";

/// Révision de venus-protocol dont viennent les XML.
pub const UPSTREAM: &str = "c26b440a5fb6a861b7e38deeeb18aed786d3ae6b";

fn read(root: &Path, relative: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(relative)).map_err(|e| format!("{relative} : {e}"))
}

/// Engendre le source depuis les fichiers du dépôt de racine `root`.
pub fn generate(root: &Path) -> Result<String, String> {
    let mut registry = registre::Registry::default();
    for (file, emit_all) in [
        ("tiers/venus/vk.xml", false),
        ("tiers/venus/VK_EXT_command_serialization.xml", true),
        ("tiers/venus/VK_MESA_venus_protocol.xml", true),
    ] {
        let document = xml::parse(&read(root, file)?).map_err(|e| format!("{file} : {e}"))?;
        registry
            .load(&document, emit_all)
            .map_err(|e| format!("{file} : {e}"))?;
    }
    let list = emission::parse_whitelist(&read(root, "outils/opale-gen/liste-blanche.txt")?)?;
    let banner = format!(
        "// Engendré par `outils/opale-gen` : NE PAS MODIFIER À LA MAIN.\n\
         //\n\
         // Sources : `tiers/venus/vk.xml`, `VK_EXT_command_serialization.xml` et\n\
         // `VK_MESA_venus_protocol.xml`, copiés de venus-protocol à la révision\n\
         // {UPSTREAM}, et la liste blanche\n\
         // `outils/opale-gen/liste-blanche.txt`.\n\
         //\n\
         // Avis des sources (« SPDX-License-Identifier: Apache-2.0 OR MIT ») :\n\
         //   Copyright 2015-2026 The Khronos Group Inc. (vk.xml)\n\
         //   Copyright 2020 Google LLC (les deux registres de Venus)\n\
         // Textes des licences : `tiers/venus/`.\n"
    );
    emission::generate(&registry, &list, &banner)
}
