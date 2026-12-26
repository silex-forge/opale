//! `opale-banc` : outil de l'hôte qui joue des commandes Venus d'Opale sur
//! la carte de la machine, à travers le `virgl_test_server` installé.
//!
//! Chaque commande lance un serveur à soi (prise et journal dans
//! `target/opale-banc`), y ouvre un contexte Venus, et joue :
//!
//! - `triangle` : un triangle avec les nuanceurs d'Opale, relu et comparé à
//!   une référence calculée ;
//! - `composition [scènes]` : les scènes au hasard d'`opale-essai`,
//!   composées par la carte (`opale-vulkan`), relues après chaque pas et
//!   comparées à la composition de référence ;
//! - `anneau` : l'anneau plein, l'hôte qui refuse, et un `head` menteur,
//!   contre le serveur réel ;
//! - `tout` : les trois.
//!
//! Code de sortie : 0, tout est conforme sur une carte matérielle ; 1, image
//! différente ou rendu logiciel ; 2, le serveur ou la carte ont refusé (le
//! diagnostic est écrit, rien n'est contourné).

mod anneau;
mod cadence;
mod composition;
mod oubli;
mod serveur;
mod sys;
mod triangle;
mod venus;
mod vtest;

use opale_venus::capset::{CAPSET_ID, Capset};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Écrit une image `0xAARRGGBB` en PPM (sans l'alpha), pour l'œil.
fn write_ppm(path: &Path, (width, height): (u32, u32), pixels: &[u32]) -> vtest::Result<()> {
    let mut bytes = format!("P6\n{width} {height}\n255\n").into_bytes();
    for pixel in pixels {
        let [b, g, r, _] = pixel.to_le_bytes();
        bytes.extend([r, g, b]);
    }
    std::fs::write(path, bytes).map_err(|e| format!("{} : {e}", path.display()))
}

/// Scènes jouées sur la carte par défaut : autant que sur la carte
/// logicielle.
const SCENES: u64 = 300;

/// Lance un serveur et y ouvre une session Venus ; dit ce que le serveur
/// annonce si `tell`.
fn open(dir: &Path, buffer: u32, tell: bool) -> vtest::Result<(serveur::Serveur, venus::Session)> {
    let mut serveur = serveur::Serveur::start(dir)?;
    let session = (|| {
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
        if tell {
            println!(
                "  serveur : vtest version {}, {timelines} lignes de temps ; Venus : format de fil {}, protocole {}, registre Vulkan 1.{}.{}",
                vtest::PROTOCOL_VERSION,
                capset.wire_format_version,
                capset.venus_protocol_version,
                capset.vk_xml_version >> 12 & 0x3FF,
                capset.vk_xml_version & 0xFFF,
            );
        }
        vtest.context_init(CAPSET_ID)?;
        venus::Session::open_with(vtest, buffer)
    })();
    match session {
        Ok(session) => Ok((serveur, session)),
        Err(e) => Err(diagnose(&mut serveur, e)),
    }
}

/// Un refus se lit avec ce que le serveur en a dit.
fn diagnose(serveur: &mut serveur::Serveur, refusal: String) -> String {
    let state = if serveur.alive() {
        "le serveur tourne encore"
    } else {
        "le serveur s'est arrêté"
    };
    format!("{refusal}\n  {state} ; {}", serveur.log_tail())
}

fn triangle(dir: &Path) -> vtest::Result<bool> {
    println!("opale-banc triangle");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, true)?;
    let rendu = triangle::render(&mut session).map_err(|e| diagnose(&mut serveur, e))?;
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
        write_ppm(&dir.join(name), (triangle::SIDE, triangle::SIDE), pixels)?;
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
        return Ok(false);
    }
    if !hardware {
        println!("NON PROUVÉ : l'image est identique, mais l'hôte a rendu sans carte matérielle.");
        return Ok(false);
    }
    println!("RÉUSSI : le triangle rendu par la carte est identique au pixel à la référence.");
    Ok(true)
}

fn composition(dir: &Path, scenes: u64) -> vtest::Result<bool> {
    println!("opale-banc composition");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    let start = std::time::Instant::now();
    let total = match composition::run(&mut session, scenes, 0) {
        Ok(total) => total,
        Err(e) if e.contains("pixel (") => {
            println!("ÉCHEC : {e}");
            return Ok(false);
        }
        Err(e) => {
            let detail = session
                .last_error
                .take()
                .map(|d| format!(" ; {}", venus::session_error("transport", d)))
                .unwrap_or_default();
            return Err(diagnose(&mut serveur, format!("{e}{detail}")));
        }
    };
    println!(
        "  carte : « {} » ({})",
        total.carte,
        if total.hardware {
            "matérielle"
        } else {
            "PAS une carte matérielle"
        }
    );
    println!(
        "  {} scènes de {} pas (les graines de la carte logicielle), dont {} pas sans rien à rendre ; {} commandes Venus, {} réveils de l'hôte, en {:.1} s",
        total.scenes,
        composition::STEPS,
        total.idle,
        session.commands(),
        session.venus.notified(),
        start.elapsed().as_secs_f64()
    );
    println!(
        "  {} pixels relus et comparés à la composition de référence ; plus grand écart d'un canal : {}",
        total.compared, total.worst
    );
    println!(
        "  dont {} tirages translucides, {} tirages d'ombre et {} flous de trois tours ({} pixels floutés), jugés à la même tolérance : 0",
        total.translucent, total.shadows, total.blurs, total.blurred
    );
    if !total.hardware {
        println!("NON PROUVÉ : l'hôte a rendu sans carte matérielle.");
        return Ok(false);
    }
    println!(
        "RÉUSSI : la composition par la carte, transparences et flous compris, est identique au pixel à la référence."
    );
    Ok(true)
}

/// L'écran de Silex sur le banc de Quartz.
const SIZE: (u32, u32) = (1280, 800);

/// Les images du bureau d'essai de Silex, rendues ici par la carte de la
/// machine à travers deux sorties exportées : chacune est comparée à la
/// carte logicielle, puis écrite (la référence des captures de Silex).
fn bureau(dir: &Path) -> vtest::Result<bool> {
    use opale_silex::bureau::{Bureau, IMAGES};
    println!("opale-banc bureau");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    let mut fausse = opale_rendu::FausseCarte::new(SIZE.0, SIZE.1)
        .map_err(|e| format!("carte logicielle : {e:?}"))?;
    let outcome = (|| {
        let mut carte =
            opale_vulkan::CarteVulkan::new(&mut session, SIZE.0, SIZE.1, 8 << 20, 64 << 20)
                .map_err(|e| format!("ouverture de la carte : {e:?}"))?;
        carte
            .open_outputs(2)
            .map_err(|e| format!("sorties : {e:?} {:?}", carte.fault()))?;
        let mut vraie = Bureau::new(&mut carte).map_err(|e| format!("bureau : {e:?}"))?;
        let mut juge = Bureau::new(&mut fausse).map_err(|e| format!("bureau : {e:?}"))?;
        for rank in 0..IMAGES {
            let image = vraie
                .draw(&mut carte)
                .map_err(|e| format!("image {rank} : {e:?} {:?}", carte.fault()))?;
            // Personne ne lit cette sortie : rendue aussitôt.
            if let Some(resource) = carte.output() {
                carte.release_output(resource);
            }
            juge.draw(&mut fausse)
                .map_err(|e| format!("image {rank}, carte logicielle : {e:?}"))?;
            let pixels = carte.pixels().map_err(|e| format!("relecture : {e:?}"))?;
            if let Some(at) = pixels.iter().zip(fausse.pixels()).position(|(a, b)| a != b) {
                println!(
                    "ÉCHEC : image {rank}, pixel ({}, {}) : {:08x} rendu, {:08x} attendu",
                    at % SIZE.0 as usize,
                    at / SIZE.0 as usize,
                    pixels[at],
                    fausse.pixels()[at]
                );
                return Ok(false);
            }
            let path = dir.join(format!("bureau-1280x800-{rank}.ppm"));
            write_ppm(&path, SIZE, &pixels)?;
            println!(
                "  image {rank} : {} tirages, {} pixels recomposés, sortie {:?} ; {}",
                image.stats.draws,
                image.stats.pixels,
                carte.output(),
                path.display()
            );
        }
        println!("  mémoire de carte tenue : {} Kio", carte.used() >> 10);
        Ok(true)
    })();
    let same = outcome.map_err(|e| diagnose(&mut serveur, e))?;
    if same {
        println!("RÉUSSI : {IMAGES} images identiques au pixel à la carte logicielle.");
    }
    Ok(same)
}

/// « Tout oublier » : ce que la carte porte avant et juste après.
fn oubli(dir: &Path) -> vtest::Result<bool> {
    println!("opale-banc oubli");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    let faults = oubli::run(&mut session).map_err(|e| diagnose(&mut serveur, e))?;
    for fault in &faults {
        println!("ÉCHEC : {fault}");
    }
    if faults.is_empty() {
        println!("RÉUSSI : sorties, écran, relais, anneau et surfaces ne portent plus rien.");
    }
    Ok(faults.is_empty())
}

/// La première image de Silex, rendue ici par la carte de la machine :
/// la référence à laquelle la capture de l'écran de Silex est comparée.
fn premiere(dir: &Path) -> vtest::Result<bool> {
    use opale_silex::premiere::{compose, reference};
    println!("opale-banc premiere");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    let outcome = (|| {
        let mut carte =
            opale_vulkan::CarteVulkan::new(&mut session, SIZE.0, SIZE.1, 8 << 20, 64 << 20)
                .map_err(|e| format!("ouverture de la carte : {e:?}"))?;
        compose(&mut carte).map_err(|e| format!("composition : {e:?}"))?;
        carte.pixels().map_err(|e| format!("relecture : {e:?}"))
    })();
    let pixels: Vec<u32> = match outcome {
        Ok(pixels) => pixels,
        Err(e) => return Err(diagnose(&mut serveur, e)),
    };
    let expected = reference(SIZE.0, SIZE.1);
    let path = dir.join("premiere-1280x800.ppm");
    write_ppm(&path, SIZE, &pixels)?;
    println!(
        "  image rendue par la carte de la machine : {}",
        path.display()
    );
    if let Some(at) = pixels.iter().zip(&expected).position(|(a, b)| a != b) {
        println!(
            "ÉCHEC : pixel ({}, {}) : {:08x} rendu, {:08x} attendu",
            at % SIZE.0 as usize,
            at / SIZE.0 as usize,
            pixels[at],
            expected[at]
        );
        return Ok(false);
    }
    if pixels.len() != expected.len() {
        println!(
            "ÉCHEC : {} pixels relus pour {}",
            pixels.len(),
            expected.len()
        );
        return Ok(false);
    }
    println!(
        "RÉUSSI : {} pixels identiques à la référence calculée sans carte ; {} commandes Venus.",
        pixels.len(),
        session.commands()
    );
    Ok(true)
}

/// La charge moyenne de la machine, telle que le noyau la dit.
fn load() -> String {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|l| {
            let parts: Vec<&str> = l.split_whitespace().take(3).collect();
            (parts.len() == 3).then(|| parts.join(" "))
        })
        .unwrap_or_else(|| "illisible".to_owned())
}

fn cadence(dir: &Path) -> vtest::Result<bool> {
    println!("opale-banc cadence");
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    let before = load();
    let (mesures, carte, hardware) = match cadence::run(&mut session) {
        Ok(done) => done,
        Err(e) if e.contains("pixel (") => {
            println!("ÉCHEC : {e}");
            return Ok(false);
        }
        Err(e) => {
            let detail = session
                .last_error
                .take()
                .map(|d| format!(" ; {}", venus::session_error("transport", d)))
                .unwrap_or_default();
            return Err(diagnose(&mut serveur, format!("{e}{detail}")));
        }
    };
    println!(
        "  carte : « {carte} » ({}) ; écran {}×{} ; {} images par régime ; charge moyenne de la machine (1, 5, 15 min) : {before} avant, {} après",
        if hardware {
            "matérielle"
        } else {
            "logicielle"
        },
        cadence::WIDTH,
        cadence::HEIGHT,
        cadence::FRAMES,
        load()
    );
    for m in &mesures {
        let [min, median, p95, max] = m.micros.map(|u| u as f64 / 1000.0);
        println!(
            "  {:?} : {} pixels recomposés par image, {} commandes Venus ; durée d'une image : médiane {median:.2} ms, 95e centile {p95:.2} ms (minimum {min:.2}, maximum {max:.2})",
            m.regime, m.pixels, m.commands
        );
    }
    if !hardware {
        println!("NON PROUVÉ : l'hôte a rendu sans carte matérielle.");
        return Ok(false);
    }
    println!(
        "RÉUSSI : écran final de chaque régime identique au pixel à la carte logicielle ; une image au repos ne coûte aucune commande. Les durées sont des mesures, pas des seuils."
    );
    Ok(true)
}

fn anneau(dir: &Path) -> vtest::Result<bool> {
    println!("opale-banc anneau");
    let (mut serveur, mut session) = open(dir, anneau::SMALL, false)?;
    let seen = anneau::plein(&mut session).map_err(|e| diagnose(&mut serveur, e))?;
    println!(
        "  plein : anneau de {} octets rempli {} fois pendant le sommeil de l'hôte, puis une commande de plus à chaque fois : la session a trouvé l'anneau plein ({} attentes), réveillé l'hôte et continué ({} commandes, {} octets : les positions ont fait {} fois le tour) ; elle répond encore",
        anneau::SMALL,
        seen.busy,
        seen.waited,
        seen.commands,
        seen.bytes,
        seen.bytes / u64::from(anneau::SMALL)
    );
    drop((session, serveur));
    let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
    anneau::refus(&mut session).map_err(|e| diagnose(&mut serveur, e))?;
    println!(
        "  refus : une commande sur des objets inconnus met l'anneau en état FATAL ; le client le dit et n'écrit plus rien"
    );
    drop((session, serveur));
    for beyond in [true, false] {
        let (mut serveur, mut session) = open(dir, venus::RING_BUFFER, false)?;
        anneau::menteur(&mut session, beyond).map_err(|e| diagnose(&mut serveur, e))?;
        println!(
            "  menteur : head {} (écrit par le banc dans la mémoire partagée avec le serveur, qui dormait) : refusé pour de bon, rien n'est écrit",
            if beyond {
                "au-delà de tail"
            } else {
                "qui recule"
            }
        );
    }
    println!("RÉUSSI : anneau plein, refus de l'hôte et head menteur, contre le serveur réel.");
    Ok(true)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let dir = std::path::absolute("target/opale-banc")
        .unwrap_or_else(|_| PathBuf::from("target/opale-banc"));
    // Un nombre de scènes illisible ou nul ne prouverait rien : refusé,
    // plutôt que remplacé en silence ou « réussi » sans un pixel comparé.
    let scenes = match args.next().map(|n| n.parse::<u64>()) {
        None => SCENES,
        Some(Ok(n)) if n > 0 => n,
        Some(_) => {
            eprintln!("opale-banc : le nombre de scènes est un entier d'au moins 1");
            return ExitCode::from(2);
        }
    };
    let outcome = match command.as_str() {
        "triangle" => triangle(&dir),
        "composition" => composition(&dir, scenes),
        "anneau" => anneau(&dir),
        "cadence" => cadence(&dir),
        "premiere" => premiere(&dir),
        "bureau" => bureau(&dir),
        "oubli" => oubli(&dir),
        "tout" => (|| {
            let first = triangle(&dir)? & anneau(&dir)? & oubli(&dir)?;
            Ok(first & composition(&dir, scenes)? & cadence(&dir)?)
        })(),
        _ => {
            eprintln!(
                "usage : opale-banc triangle | composition [scènes] | anneau | cadence | premiere | bureau | oubli | tout"
            );
            return ExitCode::from(2);
        }
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(refusal) => {
            println!("REFUSÉ : {refusal}");
            ExitCode::from(2)
        }
    }
}
