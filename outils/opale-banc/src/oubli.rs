//! « Tout oublier », prouvé sur la carte de la machine : des couleurs
//! reconnaissables sont posées partout où une image passe, on vérifie
//! qu'elles y sont, puis qu'aussitôt après `wipe`, **sans rien dessiner**,
//! elles n'y sont plus.

use crate::venus::Session;
use crate::vtest::Result;
use opale_rendu::{Carte, Tirage};
use opale_scene::{Rect, SurfaceId};
use opale_venus::ring::Shared;
use opale_vulkan::CarteVulkan;

/// Côté de l'écran d'essai.
const SIDE: u32 = 256;
const FULL: Rect = Rect::new(0, 0, SIDE, SIDE);
/// Une couleur par sortie : la seconde est aussi celle de l'écran et du
/// relais du flou.
const MARKS: [u32; 2] = [0xFFC3_5A71, 0xFF2D_B49E];
/// Un aplat, dont la couleur voyage dans les commandes.
const FLAT: u32 = 0xFF9B_4D17;
const BLACK: u32 = 0xFF00_0000;

type Card<'a> = CarteVulkan<&'a mut Session>;

/// Combien de pixels de chaque lieu ont cette couleur (alpha à part).
struct Lieu {
    name: String,
    pixels: Vec<u32>,
}

impl Lieu {
    fn count(&self, colour: u32) -> usize {
        self.pixels
            .iter()
            .filter(|p| **p << 8 == colour << 8)
            .count()
    }
}

/// Lit chaque lieu : les sorties par leur propre projection, l'écran et le
/// relais recopiés par la carte.
fn lieux(carte: &mut Card<'_>, resources: &[u32]) -> Result<Vec<Lieu>> {
    let row = carte.stride() as usize;
    let mut all = Vec::new();
    for resource in resources {
        let held = carte.transport().outputs.as_deref().unwrap_or_default();
        let (_, mapping) = held
            .iter()
            .find(|(name, _)| name == resource)
            .ok_or("sortie sans projection")?;
        let mut pixels = Vec::new();
        let mut line = vec![0_u8; SIDE as usize * 4];
        for y in 0..SIDE as usize {
            mapping.read(y * row, &mut line).ok_or("sortie illisible")?;
            pixels.extend(
                line.chunks_exact(4)
                    .map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])),
            );
        }
        all.push(Lieu {
            name: format!("sortie {resource}"),
            pixels,
        });
    }
    let screen = carte.pixels().map_err(|e| format!("écran : {e:?}"))?;
    let relay = carte
        .relay_pixels()
        .map_err(|e| format!("relais : {e:?}"))?;
    for (name, pixels) in [("écran", screen), ("relais du flou", relay)] {
        all.push(Lieu {
            name: name.into(),
            pixels,
        });
    }
    Ok(all)
}

/// Cette couleur est-elle encore dans la mémoire de l'anneau ? Elle y est en
/// flottants, dans la commande qui a peint l'aplat.
fn in_the_ring(carte: &mut Card<'_>) -> Result<bool> {
    let ring = &carte.transport().port.ring;
    let mut bytes = vec![0_u8; ring.len()];
    ring.read(0, &mut bytes).ok_or("anneau illisible")?;
    let channel = |shift: u32| ((FLAT >> shift & 0xFF) as f32 / 255.0).to_le_bytes();
    let mark = [channel(16), channel(8)].concat();
    Ok(bytes.windows(8).any(|w| w == mark))
}

/// Une image toute de cette surface, floutée par le relais, puis un aplat.
fn image(carte: &mut Card<'_>, id: SurfaceId, colour: u32) -> Result<u32> {
    let say = |what: &'static str| move |e| format!("{what} : {e:?}");
    let pixels = vec![colour; (SIDE * SIDE) as usize];
    carte
        .upload(id, SIDE, SIDE, &pixels)
        .map_err(say("surface"))?;
    carte.begin(FULL, BLACK).map_err(say("image"))?;
    for tirage in [
        Tirage::Couche {
            dst: FULL,
            surface: id,
            x: 0,
            y: 0,
            opacity: 255,
            opaque: true,
        },
        Tirage::Flou { pas: 1, dst: FULL },
        Tirage::Aplat {
            dst: Rect::new(0, 0, 16, 16),
            color: FLAT,
        },
    ] {
        carte.draw(&tirage).map_err(say("tirage"))?;
    }
    carte.end().map_err(say("fin d'image"))?;
    carte.present().map_err(say("sortie"))?;
    carte.output().ok_or_else(|| "aucune sortie remplie".into())
}

/// Joue l'essai ; rend ce qui manque, ou rien.
pub fn run(session: &mut Session) -> Result<Vec<String>> {
    session.outputs = Some(Vec::new());
    let mut faults = Vec::new();
    let mut carte = CarteVulkan::new(&mut *session, SIDE, SIDE, 1 << 20, 64 << 20)
        .map_err(|e| format!("ouverture de la carte : {e:?}"))?;
    carte
        .open_outputs(2)
        .map_err(|e| format!("sorties : {e:?}"))?;
    let (one, two) = (SurfaceId::system(1), SurfaceId::system(2));
    let first = image(&mut carte, one, MARKS[0])?;
    let second = image(&mut carte, two, MARKS[1])?;
    if first == second {
        faults.push("les deux images sont dans la même sortie".into());
    }
    // Avant : sans la marque partout, l'essai ne prouverait rien.
    if !in_the_ring(&mut carte)? {
        faults.push("avant l'oubli, l'anneau ne porte pas la couleur témoin".into());
    }
    let marks = [MARKS[0], MARKS[1], MARKS[1], MARKS[1]];
    for (lieu, mark) in lieux(&mut carte, &[first, second])?.iter().zip(marks) {
        let seen = lieu.count(mark);
        println!("  avant : {} porte {seen} pixels témoins", lieu.name);
        if seen < lieu.pixels.len() / 2 {
            faults.push(format!("avant l'oubli, {} n'a pas la couleur", lieu.name));
        }
    }
    for resource in [first, second] {
        if !carte.release_output(resource) {
            faults.push(format!("sortie {resource} pas reprise"));
        }
    }
    carte
        .wipe()
        .map_err(|e| format!("oubli : {e:?} {:?}", carte.fault()))?;
    // Aussitôt après, et avant toute autre commande : l'anneau.
    if in_the_ring(&mut carte)? {
        faults.push("l'anneau porte encore la couleur témoin".into());
    }
    for lieu in lieux(&mut carte, &[first, second])? {
        let left = lieu.pixels.len() - lieu.count(BLACK);
        println!(
            "  après : {} a {left} pixels qui ne sont pas noirs",
            lieu.name
        );
        if left != 0 {
            faults.push(format!("après l'oubli, {} n'est pas noir", lieu.name));
        }
    }
    // Une surface recréée sans rien y écrire, tirée sur du vert : elle est
    // transparente, donc seul le vert se voit.
    let green = 0xFF00_FF00;
    let made = carte
        .blank(one, SIDE, SIDE)
        .and_then(|()| carte.begin(FULL, green))
        .and_then(|()| {
            carte.draw(&Tirage::Couche {
                dst: FULL,
                surface: one,
                x: 0,
                y: 0,
                opacity: 255,
                opaque: false,
            })
        })
        .and_then(|()| carte.end())
        .and_then(|()| carte.present());
    made.map_err(|e| format!("surface recréée : {e:?}"))?;
    let pixels = carte.pixels().map_err(|e| format!("relecture : {e:?}"))?;
    let other = pixels.iter().filter(|p| **p != green).count();
    println!("  surface recréée : {other} pixels d'une autre couleur que le fond");
    if other != 0 {
        faults.push("une surface recréée n'est pas transparente".into());
    }
    carte.close().map_err(|e| format!("fermeture : {e:?}"))?;
    Ok(faults)
}
