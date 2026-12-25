//! Le temps d'une image sur la carte de la machine : un bureau de
//! 1280 × 800 (fond, deux fenêtres, une barre en verre dépoli, un pointeur),
//! joué image par image dans six régimes — le pointeur bouge, une fenêtre
//! redessine un carré, tout l'écran est abîmé, une fenêtre se déplace sans
//! ombre, avec la sienne, puis en verre dépoli. Chaque image est chronométrée
//! de la modification de la scène jusqu'à ce que la carte ait fini (barrière
//! levée). La même suite est jouée sur la carte logicielle : l'écran final
//! de chaque régime doit être le sien, au pixel.

use crate::venus::Session;
use crate::vtest::Result;
use opale_rendu::{Carte, FausseCarte, render};
use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{Content, Layer, LayerId, Material, Reach, Rect, Scene, Shadow, SurfaceId};
use opale_vulkan::CarteVulkan;
use std::time::Instant;

/// L'écran du bureau d'essai.
pub const WIDTH: u32 = 1280;
/// L'écran du bureau d'essai.
pub const HEIGHT: u32 = 800;
/// Images chronométrées par régime.
pub const FRAMES: u32 = 200;
/// Tampon de transfert : l'écran entier s'y relit.
const STAGING: usize = 4 << 20;
/// Budget de mémoire de carte.
const BUDGET: u64 = 64 << 20;

/// Numéros, chez le client du banc, des couches que les régimes changent.
const DESK: u32 = 1;
const WINDOW: u32 = 2;
const MOVING: u32 = 3;
const POINTER: u32 = 5;

/// Le registre du banc, rejoué à l'identique : les identifiants
/// d'application n'ont pas d'autre fabrique, et le même numéro donne
/// toujours le même identifiant.
fn registre() -> Registre {
    Registre::new(Bornes {
        surfaces: 64,
        surfaces_per_client: 64,
        layers: 64,
        layers_per_client: 64,
    })
}

/// La surface de ce numéro du client du banc.
fn sid(n: u32) -> SurfaceId {
    let mut registre = registre();
    let mut last = SurfaceId::system(0);
    for local in 0..=n {
        // 64 numéros au plus : le registre du banc ne refuse pas.
        last = registre.open(ClientId(0), local).unwrap_or(last);
    }
    last
}

/// La couche de ce numéro du client du banc.
fn lid(n: u32) -> LayerId {
    let mut registre = registre();
    let mut last = LayerId::system(0);
    for local in 0..=n {
        last = registre.open_layer(ClientId(0), local).unwrap_or(last);
    }
    last
}
/// Côté du carré qu'une fenêtre redessine.
const PATCH: u32 = 64;

/// Ce qui change d'une image à l'autre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Regime {
    /// Le pointeur (16 × 16) se déplace.
    Pointeur,
    /// Une fenêtre redessine un carré de 64 × 64 : téléversement compris.
    Fenetre,
    /// Tout l'écran est abîmé : rendu complet, flou de la barre compris.
    Tout,
    /// La fenêtre translucide (480 × 360) se déplace, sans ombre.
    Deplacement,
    /// La même, au même endroit, avec une ombre de la plus grande portée :
    /// l'écart au régime précédent est le coût de l'ombre.
    Ombre,
    /// La même, sans ombre, en verre dépoli : l'écart au déplacement est le
    /// coût d'un verre de 480 × 360.
    Verre,
}

/// Les régimes, dans l'ordre joué.
pub const REGIMES: [Regime; 6] = [
    Regime::Pointeur,
    Regime::Fenetre,
    Regime::Tout,
    Regime::Deplacement,
    Regime::Ombre,
    Regime::Verre,
];

/// Le quantile `per_mille` (500 : la médiane) d'une suite triée, par rang
/// le plus proche ; 0 pour une suite vide.
#[must_use]
pub fn quantile(sorted: &[u64], per_mille: u32) -> u64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return 0;
    };
    let rank = (last as u64 * u64::from(per_mille.min(1000)) + 500) / 1000;
    sorted[usize::try_from(rank).unwrap_or(last).min(last)]
}

/// La mesure d'un régime.
#[derive(Debug, Clone, Copy)]
pub struct Mesure {
    /// Le régime.
    pub regime: Regime,
    /// Durée d'une image en microsecondes : minimum, médiane, 95e centile,
    /// maximum.
    pub micros: [u64; 4],
    /// Pixels recomposés par image (médiane).
    pub pixels: u64,
    /// Commandes Venus par image (moyenne).
    pub commands: u64,
}

/// Des pixels opaques qui dépendent de leur place et d'un sel.
fn pattern(w: u32, h: u32, salt: u32) -> Vec<u32> {
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            0xFF00_0000
                | ((x.wrapping_mul(7) ^ salt) & 0xFF) << 16
                | ((y.wrapping_mul(5) ^ salt) & 0xFF) << 8
                | ((x ^ y).wrapping_add(salt) & 0xFF)
        })
        .collect()
}

/// Le bureau : sa scène, donnée à une carte.
fn desk(carte: &mut impl Carte) -> Result<Scene> {
    let mut scene = Scene::new(WIDTH, HEIGHT, 0xFF10_1010);
    let surfaces = [(1, WIDTH, HEIGHT), (2, 640, 480), (3, 480, 360)];
    for (id, w, h) in surfaces {
        carte
            .upload(sid(id), w, h, &pattern(w, h, id * 41))
            .map_err(|e| format!("téléversement de la surface {id} : {e:?}"))?;
    }
    let layer = |id, rect, content, opacity, material| Layer {
        id: lid(id),
        rect,
        content,
        opacity,
        system: false,
        material,
        shadow: None,
    };
    let none = Material::None;
    let layers = [
        layer(
            1,
            Rect::new(0, 0, WIDTH, HEIGHT),
            Content::Surface(sid(1)),
            255,
            none,
        ),
        layer(
            2,
            Rect::new(80, 60, 640, 480),
            Content::Surface(sid(2)),
            255,
            none,
        ),
        // Une fenêtre translucide, par-dessus la première.
        layer(
            3,
            Rect::new(600, 300, 480, 360),
            Content::Surface(sid(3)),
            230,
            none,
        ),
        // La barre : un verre dépoli teinté.
        layer(
            4,
            Rect::new(0, 760, WIDTH, 40),
            Content::Fill(0x4010_1010),
            255,
            Material::Blur,
        ),
        layer(
            5,
            Rect::new(100, 100, 16, 16),
            Content::Fill(0xFFFF_FFFF),
            255,
            none,
        ),
    ];
    for layer in layers {
        scene.push(layer).map_err(|e| format!("scène : {e:?}"))?;
    }
    Ok(scene)
}

/// L'image `rank` d'un régime : la scène change, la carte reçoit ce qu'il
/// faut. Rien n'est encore rendu.
fn step(scene: &mut Scene, carte: &mut impl Carte, regime: Regime, rank: u32) -> Result<()> {
    let refused = |e| format!("scène : {e:?}");
    match regime {
        Regime::Pointeur => {
            // Une diagonale qui traverse les fenêtres, sans toucher la barre.
            // Dès la première image le pointeur quitte sa place.
            let rank = rank + 1;
            let (x, y) = (100 + (rank * 5) % 1000, 100 + (rank * 3) % 600);
            scene
                .set_rect(
                    lid(POINTER),
                    Rect::new(x.cast_signed(), y.cast_signed(), 16, 16),
                )
                .map_err(refused)
        }
        Regime::Fenetre => {
            let (x, y) = ((rank * 37) % (640 - PATCH), (rank * 23) % (480 - PATCH));
            let zone = Rect::new(x.cast_signed(), y.cast_signed(), PATCH, PATCH);
            carte
                .update(sid(2), zone, &pattern(PATCH, PATCH, rank))
                .map_err(|e| format!("mise à jour : {e:?}"))?;
            scene.damage(lid(WINDOW), zone).map_err(refused)
        }
        Regime::Tout => scene
            .damage(lid(DESK), Rect::new(0, 0, WIDTH, HEIGHT))
            .map_err(refused),
        Regime::Deplacement | Regime::Ombre | Regime::Verre => {
            // Dans la moitié haute : la barre n'est jamais touchée.
            let (x, y) = (300 + (rank * 7) % 400, 60 + (rank * 3) % 200);
            let shadow = (regime == Regime::Ombre).then_some(Shadow {
                strength: 120,
                reach: Reach::Long,
                drop: 10,
            });
            let material = if regime == Regime::Verre {
                Material::Blur
            } else {
                Material::None
            };
            let rect = Rect::new(x.cast_signed(), y.cast_signed(), 480, 360);
            scene
                .set_shadow(lid(MOVING), shadow)
                .and_then(|()| scene.set_material(lid(MOVING), material))
                .and_then(|()| scene.set_rect(lid(MOVING), rect))
                .map_err(refused)
        }
    }
}

/// Joue les régimes sur la carte de la machine et les mesure ; rend
/// aussi le nom de la carte et si elle est matérielle.
pub fn run(session: &mut Session) -> Result<(Vec<Mesure>, String, bool)> {
    let mut carte = CarteVulkan::new(&mut *session, WIDTH, HEIGHT, STAGING, BUDGET)
        .map_err(|e| format!("ouverture de la carte : {e:?}"))?;
    let mut witness = FausseCarte::new(WIDTH, HEIGHT).map_err(|e| format!("témoin : {e:?}"))?;
    let mut scene = desk(&mut carte)?;
    let mut twin = desk(&mut witness)?;
    // La première image : tout le bureau.
    render(&mut carte, &scene.frame()).map_err(|e| format!("première image : {e:?}"))?;
    render(&mut witness, &twin.frame()).map_err(|e| format!("témoin : {e:?}"))?;
    scene.done();
    twin.done();
    // Au repos, une image ne coûte aucune commande.
    let before = carte.transport().commands();
    let idle = render(&mut carte, &scene.frame()).map_err(|e| format!("repos : {e:?}"))?;
    if idle != opale_rendu::Stats::default() || carte.transport().commands() != before {
        return Err("une image au repos a touché la carte".to_owned());
    }
    let mut mesures = Vec::new();
    for regime in REGIMES {
        let mut micros = Vec::new();
        let mut pixels = Vec::new();
        let commands = carte.transport().commands();
        for rank in 0..FRAMES {
            let start = Instant::now();
            step(&mut scene, &mut carte, regime, rank)?;
            let stats = render(&mut carte, &scene.frame())
                .map_err(|e| format!("{regime:?}, image {rank} : {e:?}"))?;
            scene.done();
            micros.push(u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX));
            pixels.push(stats.pixels);
            step(&mut twin, &mut witness, regime, rank)?;
            render(&mut witness, &twin.frame()).map_err(|e| format!("témoin : {e:?}"))?;
            twin.done();
        }
        let commands = u64::from(carte.transport().commands().wrapping_sub(commands));
        let got = carte.pixels().map_err(|e| format!("relecture : {e:?}"))?;
        if let Some(at) = got.iter().zip(witness.pixels()).position(|(a, b)| a != b) {
            let at = u32::try_from(at).unwrap_or(0);
            return Err(format!(
                "{regime:?} : pixel ({}, {}) rendu {:08x}, attendu {:08x}",
                at % WIDTH,
                at / WIDTH,
                got[at as usize],
                witness.pixels()[at as usize]
            ));
        }
        micros.sort_unstable();
        pixels.sort_unstable();
        mesures.push(Mesure {
            regime,
            micros: [0, 500, 950, 1000].map(|q| quantile(&micros, q)),
            pixels: quantile(&pixels, 500),
            commands: commands / u64::from(FRAMES),
        });
    }
    let (name, hardware) = (carte.name().to_owned(), carte.hardware());
    carte
        .close()
        .map_err(|e| format!("fermeture de la carte : {e:?}"))?;
    Ok((mesures, name, hardware))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quantiles_of_a_sorted_series() {
        let series: Vec<u64> = (1..=101).collect();
        assert_eq!(quantile(&series, 0), 1);
        assert_eq!(quantile(&series, 500), 51);
        assert_eq!(quantile(&series, 950), 96);
        assert_eq!(quantile(&series, 1000), 101);
        assert_eq!(quantile(&series, 5000), 101, "borné à la fin");
        assert_eq!(quantile(&[7], 950), 7);
        assert_eq!(quantile(&[], 500), 0);
        // Rang le plus proche : sur quatre valeurs, la médiane est la 3e
        // (rang 1,5 arrondi à 2).
        assert_eq!(quantile(&[10, 20, 30, 40], 500), 30);
    }

    #[test]
    fn the_desk_is_the_same_on_both_cards_and_each_regime_costs_what_it_says() {
        let mut carte = FausseCarte::new(WIDTH, HEIGHT).unwrap();
        let mut scene = desk(&mut carte).unwrap();
        let first = render(&mut carte, &scene.frame()).unwrap();
        scene.done();
        assert_eq!(first.pixels, u64::from(WIDTH) * u64::from(HEIGHT));
        let mut cost = |regime, rank| {
            step(&mut scene, &mut carte, regime, rank).unwrap();
            let stats = render(&mut carte, &scene.frame()).unwrap();
            scene.done();
            stats.pixels
        };
        // Le pointeur : son ancienne place et la nouvelle, 16 × 16 chacune.
        assert_eq!(cost(Regime::Pointeur, 7), 2 * 256);
        // Un pas de (5, 3) : les deux places se recouvrent, une passe de
        // 21 × 19 coûte moins que deux de 16 × 16.
        assert_eq!(cost(Regime::Pointeur, 8), 21 * 19);
        assert_eq!(cost(Regime::Fenetre, 3), u64::from(PATCH * PATCH));
        assert_eq!(cost(Regime::Tout, 0), u64::from(WIDTH) * u64::from(HEIGHT));
        // D'une place à la suivante, à (7, 3) : le rectangle des deux.
        cost(Regime::Deplacement, 0);
        assert_eq!(cost(Regime::Deplacement, 1), 487 * 363);
        // L'ombre déborde de 32 pixels de chaque côté.
        cost(Regime::Ombre, 0);
        assert_eq!(cost(Regime::Ombre, 1), 551 * 427);
        cost(Regime::Verre, 0);
        assert_eq!(cost(Regime::Verre, 1), 487 * 363);
    }
}
