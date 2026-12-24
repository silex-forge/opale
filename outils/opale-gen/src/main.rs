//! Écrit `crates/opale-vk/src/genere.rs`. À lancer depuis n'importe où dans
//! le dépôt : `cargo run -p opale-gen`.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    // La racine du dépôt : deux niveaux au-dessus de cette crate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = match opale_gen::generate(&root) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("opale-gen : {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(root.join(opale_gen::OUTPUT), &source) {
        eprintln!("opale-gen : {} : {error}", opale_gen::OUTPUT);
        return ExitCode::FAILURE;
    }
    println!(
        "opale-gen : {} écrit, {} lignes",
        opale_gen::OUTPUT,
        source.lines().count()
    );
    ExitCode::SUCCESS
}
