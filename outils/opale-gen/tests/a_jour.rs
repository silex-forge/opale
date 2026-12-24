//! Le source commité d'`opale-vk` est exactement celui que le générateur
//! écrit aujourd'hui : personne ne l'a retouché, et ni les XML ni la liste
//! blanche n'ont changé sans régénération.

use std::path::Path;

#[test]
fn the_committed_source_is_what_the_generator_writes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let generated = opale_gen::generate(&root).expect("génération");
    let committed = std::fs::read_to_string(root.join(opale_gen::OUTPUT)).expect("source commité");
    assert!(
        generated == committed,
        "crates/opale-vk/src/genere.rs n'est pas à jour : relancer `cargo run -p opale-gen`"
    );
}
