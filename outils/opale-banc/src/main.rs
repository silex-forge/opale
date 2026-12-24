//! `opale-banc` : outil de l'hôte qui joue des commandes Venus d'Opale sur
//! la carte de la machine, à travers le `virgl_test_server` installé.
//!
//! `opale-banc triangle [dossier]` : lance un serveur à soi (prise et
//! journal dans le dossier, `target/opale-banc` par défaut), y ouvre un
//! contexte Venus, rend un triangle avec les nuanceurs d'Opale, relit
//! l'image et la compare à une référence calculée.
//!
//! Code de sortie : 0, image identique sur une carte matérielle ; 1, image
//! différente ou rendu logiciel ; 2, le serveur ou la carte ont refusé (le
//! diagnostic est écrit, rien n'est contourné).

mod serveur;
mod sys;
mod triangle;
mod venus;
mod vtest;

use opale_venus::capset::{CAPSET_ID, Capset};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Écrit une image `0xAARRGGBB` en PPM (sans l'alpha), pour l'œil.
fn write_ppm(path: &Path, pixels: &[u32]) -> std::io::Result<()> {
    let mut bytes = format!("P6\n{0} {0}\n255\n", triangle::SIDE).into_bytes();
    for pixel in pixels {
        let [b, g, r, _] = pixel.to_le_bytes();
        bytes.extend([r, g, b]);
    }
    std::fs::write(path, bytes)
}

/// Tout le banc ; rend le code de sortie, ou le refus.
fn run(dir: &Path) -> vtest::Result<ExitCode> {
    let mut serveur = serveur::Serveur::start(dir)?;
    let outcome = play(&mut serveur, dir);
    // Un refus se lit avec ce que le serveur en a dit.
    outcome.map_err(|e| {
        let state = if serveur.alive() {
            "le serveur tourne encore"
        } else {
            "le serveur s'est arrêté"
        };
        format!("{e}\n  {state} ; {}", serveur.log_tail())
    })
}

fn play(serveur: &mut serveur::Serveur, dir: &Path) -> vtest::Result<ExitCode> {
    let mut vtest = vtest::Vtest::new(serveur.connect()?)?;
    vtest.create_renderer("opale-banc")?;
    vtest.negotiate()?;
    let timelines = vtest
        .param(vtest::PARAM_MAX_TIMELINE_COUNT)?
        .filter(|n| *n >= 2)
        .ok_or("le serveur n'a pas de lignes de temps : Venus n'y est pas servi")?;
    let raw = vtest
        .capset(CAPSET_ID, 0)?
        .ok_or("le serveur n'a pas le jeu de capacités de Venus (construit sans Venus ?)")?;
    let capset =
        Capset::parse(&raw).map_err(|e| format!("jeu de capacités de Venus refusé : {e:?}"))?;
    println!(
        "  serveur : vtest version {}, {timelines} lignes de temps ; Venus : format de fil {}, protocole {}, registre Vulkan 1.{}.{}",
        vtest::PROTOCOL_VERSION,
        capset.wire_format_version,
        capset.venus_protocol_version,
        capset.vk_xml_version >> 12 & 0x3FF,
        capset.vk_xml_version & 0xFFF,
    );
    vtest.context_init(CAPSET_ID)?;
    let mut session = venus::Session::open(vtest)?;
    let rendu = triangle::render(&mut session)?;
    let hardware = triangle::is_hardware(rendu.sorte);
    println!(
        "  carte : « {} » ({}), Vulkan {}.{} de l'hôte",
        rendu.carte,
        if hardware {
            "matérielle"
        } else {
            "PAS une carte matérielle"
        },
        rendu.version >> 22,
        rendu.version >> 12 & 0x3FF,
    );
    println!(
        "  commandes Venus exécutées par l'hôte, toutes par l'anneau : {}",
        rendu.commandes
    );

    let reference = triangle::reference();
    let wrong: Vec<usize> = (0..reference.len())
        .filter(|i| rendu.pixels.get(*i) != reference.get(*i))
        .collect();
    for (name, pixels) in [
        ("triangle-rendu.ppm", &rendu.pixels),
        ("triangle-reference.ppm", &reference),
    ] {
        write_ppm(&dir.join(name), pixels).map_err(|e| format!("{name} : {e}"))?;
    }
    println!(
        "  image : {0}×{0}, {1} pixels comparés à la référence, {2} différent(s) ; images dans {3}",
        triangle::SIDE,
        reference.len(),
        wrong.len(),
        dir.display()
    );
    if let Some(first) = wrong.first() {
        let side = triangle::SIDE as usize;
        println!(
            "ÉCHEC : premier écart au pixel ({}, {}) : rendu {:08x}, attendu {:08x}",
            first % side,
            first / side,
            rendu.pixels.get(*first).copied().unwrap_or(0),
            reference[*first]
        );
        return Ok(ExitCode::from(1));
    }
    if !hardware {
        println!("NON PROUVÉ : l'image est identique, mais l'hôte a rendu sans carte matérielle.");
        return Ok(ExitCode::from(1));
    }
    println!("RÉUSSI : le triangle rendu par la carte est identique au pixel à la référence.");
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("triangle") {
        eprintln!("usage : opale-banc triangle [dossier]");
        return ExitCode::from(2);
    }
    let dir = args
        .next()
        .map_or_else(|| PathBuf::from("target/opale-banc"), PathBuf::from);
    let dir = std::path::absolute(&dir).unwrap_or(dir);
    println!("opale-banc triangle");
    match run(&dir) {
        Ok(code) => code,
        Err(refusal) => {
            println!("REFUSÉ : {refusal}");
            ExitCode::from(2)
        }
    }
}
