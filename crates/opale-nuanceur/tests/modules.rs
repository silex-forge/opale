//! Les modules SPIR-V du produit : à jour, et jugés valides par un lecteur
//! indépendant (`naga`, dépendance d'essai de l'hôte seulement).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use opale_nuanceur::nuanceurs::TOUS;
use opale_nuanceur::{Shader, Stage, spirv};
use std::path::PathBuf;

fn bytes(shader: &Shader<'_>) -> Vec<u8> {
    let mut words = [0u32; 1024];
    let len = spirv::emit(shader, &mut words).expect("émission");
    words
        .iter()
        .take(len)
        .flat_map(|w| w.to_le_bytes())
        .collect()
}

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spv")
        .join(format!("{name}.spv"))
}

/// Le module commité est exactement celui que l'émetteur écrit.
/// `OPALE_REGENERER=1 cargo test -p opale-nuanceur` les réécrit.
#[test]
fn the_committed_modules_are_what_the_emitter_writes() {
    for (name, shader) in TOUS {
        let fresh = bytes(&shader);
        if std::env::var_os("OPALE_REGENERER").is_some() {
            std::fs::write(path(name), &fresh).expect("écriture");
        }
        let committed = std::fs::read(path(name)).unwrap_or_default();
        assert!(
            fresh == committed,
            "spv/{name}.spv n'est pas à jour : OPALE_REGENERER=1 cargo test -p opale-nuanceur"
        );
    }
}

/// Aucun module commité sans nuanceur, aucun nuanceur sans module.
#[test]
fn the_spv_folder_holds_exactly_the_product_shaders() {
    let mut found: Vec<String> = std::fs::read_dir(path("x").parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    let mut wanted: Vec<String> = TOUS.iter().map(|(name, _)| format!("{name}.spv")).collect();
    wanted.sort();
    assert_eq!(found, wanted);
}

/// Un lecteur SPIR-V indépendant lit chaque module, le valide, et y trouve
/// le point d'entrée du bon étage.
#[test]
fn an_independent_reader_validates_every_module() {
    for (name, shader) in TOUS {
        let module = naga::front::spv::parse_u8_slice(
            &bytes(&shader),
            &naga::front::spv::Options::default(),
        )
        .unwrap_or_else(|e| panic!("{name} : lecture refusée : {e:?}"));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name} : module invalide : {e:?}"));
        let [entry] = module.entry_points.as_slice() else {
            panic!("{name} : un point d'entrée attendu");
        };
        let stage = match shader.stage {
            Stage::Vertex => naga::ShaderStage::Vertex,
            Stage::Fragment => naga::ShaderStage::Fragment,
        };
        assert_eq!(
            (entry.name.as_str(), entry.stage),
            ("main", stage),
            "{name}"
        );
    }
}

/// Le lecteur indépendant refuse bien un module faux : l'essai précédent
/// ne passe pas par complaisance.
#[test]
fn the_independent_reader_refuses_a_broken_module() {
    let mut broken = bytes(&TOUS[0].1);
    // Le mot magique abîmé.
    broken[0] ^= 0xFF;
    assert!(
        naga::front::spv::parse_u8_slice(&broken, &naga::front::spv::Options::default()).is_err()
    );
    // Un module coupé au milieu d'une instruction.
    let whole = bytes(&TOUS[0].1);
    assert!(
        naga::front::spv::parse_u8_slice(
            &whole[..whole.len() - 6],
            &naga::front::spv::Options::default()
        )
        .is_err()
    );
}
