//! La preuve du jalon : le rendu sans effet de la carte logicielle, joué
//! image après image à partir des seules zones abîmées, est **identique au
//! pixel** à une composition simple de toute la scène.
//!
//! La composition simple est écrite ici, à part, sans rien reprendre du
//! planificateur ni de la carte : pour chaque pixel de l'écran, le fond,
//! puis chaque couche de l'arrière vers l'avant.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

use opale_rendu::{Carte, Counters, FausseCarte, render};
use opale_scene::{Content, Layer, LayerId, Rect, Scene, SurfaceId};
use std::collections::BTreeMap;

/// Générateur déterministe (xorshift64*), graine affichée à l'échec.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.below((high - low + 1) as u64) as i32
    }
}

/// Une couleur prémultipliée au hasard, souvent opaque ou transparente.
fn colour(rng: &mut Rng) -> u32 {
    let a = match rng.below(4) {
        0 => 255,
        1 => 0,
        _ => rng.below(256) as u32,
    };
    let mut channel = || (rng.below(256) as u32 * a + 127) / 255;
    a << 24 | channel() << 16 | channel() << 8 | channel()
}

type Surfaces = BTreeMap<u32, (u32, u32, Vec<u32>)>;

/// La composition simple, écrite à part : canal par canal, en entiers.
fn reference(scene: &Scene, surfaces: &Surfaces) -> Vec<u32> {
    let screen = scene.screen();
    let mut out = Vec::new();
    for y in 0..screen.h as i64 {
        for x in 0..screen.w as i64 {
            let mut pixel = scene.background();
            for layer in scene.layers() {
                let (lx, ly) = (x - i64::from(layer.rect.x), y - i64::from(layer.rect.y));
                if lx < 0
                    || ly < 0
                    || lx >= i64::from(layer.rect.w)
                    || ly >= i64::from(layer.rect.h)
                {
                    continue;
                }
                let src = match layer.content {
                    Content::Fill(color) => color,
                    Content::Surface(id) => match surfaces.get(&id.0) {
                        Some((w, h, pixels)) if lx < i64::from(*w) && ly < i64::from(*h) => {
                            pixels[(ly * i64::from(*w) + lx) as usize]
                        }
                        _ => continue,
                    },
                };
                let mut mixed = 0u32;
                let alpha = ((src >> 24) * u32::from(layer.opacity) + 127) / 255;
                for shift in [0, 8, 16, 24] {
                    let s = ((src >> shift & 0xFF) * u32::from(layer.opacity) + 127) / 255;
                    let d = pixel >> shift & 0xFF;
                    mixed |= (s + (d * (255 - alpha) + 127) / 255).min(255) << shift;
                }
                pixel = mixed;
            }
            out.push(pixel);
        }
    }
    out
}

fn rect(rng: &mut Rng, screen: Rect) -> Rect {
    Rect::new(
        rng.between(-8, screen.w as i32 + 4),
        rng.between(-8, screen.h as i32 + 4),
        rng.below(u64::from(screen.w) + 8) as u32,
        rng.below(u64::from(screen.h) + 8) as u32,
    )
}

/// Donne à la carte et au témoin une surface neuve, de taille au hasard
/// (parfois plus petite que sa couche).
fn upload(rng: &mut Rng, carte: &mut FausseCarte, surfaces: &mut Surfaces, id: u32) {
    let (w, h) = (1 + rng.below(40) as u32, 1 + rng.below(40) as u32);
    let pixels: Vec<u32> = (0..w * h).map(|_| colour(rng)).collect();
    carte.upload(SurfaceId(id), w, h, &pixels).unwrap();
    surfaces.insert(id, (w, h, pixels));
}

fn one_scene(seed: u64) {
    let mut rng = Rng(seed | 1);
    let (w, h) = (1 + rng.below(48) as u32, 1 + rng.below(48) as u32);
    let mut scene = Scene::new(w, h, colour(&mut rng));
    let mut carte = FausseCarte::new(w, h).unwrap();
    let mut surfaces = Surfaces::new();
    let mut next = 0u32;
    let mut full = 0u64;
    let mut drawn = 0u64;
    for step in 0..60 {
        let ids: Vec<LayerId> = scene.layers().iter().map(|l| l.id).collect();
        let pick = |rng: &mut Rng| ids[rng.below(ids.len() as u64) as usize];
        match rng.below(if ids.is_empty() { 1 } else { 9 }) {
            0 | 1 => {
                next += 1;
                let content = if rng.below(2) == 0 {
                    Content::Fill(colour(&mut rng))
                } else {
                    // Une fois sur huit, une surface que la carte n'a pas.
                    if rng.below(8) != 0 {
                        upload(&mut rng, &mut carte, &mut surfaces, next);
                    }
                    Content::Surface(SurfaceId(next))
                };
                let opacity = if rng.below(2) == 0 {
                    255
                } else {
                    rng.below(256) as u8
                };
                let layer = Layer {
                    id: LayerId(next),
                    rect: rect(&mut rng, scene.screen()),
                    content,
                    opacity,
                    system: false,
                };
                scene.push(layer).unwrap();
            }
            2 => scene
                .set_rect(pick(&mut rng), rect(&mut rng, scene.screen()))
                .unwrap(),
            3 => scene
                .set_opacity(pick(&mut rng), rng.below(256) as u8)
                .unwrap(),
            4 => scene.raise(pick(&mut rng)).unwrap(),
            5 => {
                scene.remove(pick(&mut rng)).unwrap();
            }
            6 => scene
                .set_content(pick(&mut rng), Content::Fill(colour(&mut rng)))
                .unwrap(),
            7 => {
                // Le client redessine sa surface : nouveaux pixels, et la
                // couche entière abîmée.
                let id = pick(&mut rng);
                let layer = *scene.layers().iter().find(|l| l.id == id).unwrap();
                if let Content::Surface(surface) = layer.content {
                    upload(&mut rng, &mut carte, &mut surfaces, surface.0);
                    scene
                        .damage(id, Rect::new(0, 0, layer.rect.w, layer.rect.h))
                        .unwrap();
                }
            }
            // Rien ne change : l'image doit être vide.
            _ => {}
        }
        let before = carte.counters();
        let damaged = scene.is_damaged();
        let stats = render(&mut carte, &scene.frame()).unwrap();
        if !damaged {
            assert_eq!(
                carte.counters(),
                before,
                "graine {seed}, pas {step} : la carte a été touchée au repos"
            );
        }
        full += u64::from(w) * u64::from(h);
        drawn += stats.pixels;
        let expected = reference(&scene, &surfaces);
        if carte.pixels() != expected {
            let at = carte
                .pixels()
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap();
            panic!(
                "graine {seed}, pas {step} : pixel ({}, {}) rendu {:08x}, attendu {:08x}",
                at as u32 % w,
                at as u32 / w,
                carte.pixels()[at],
                expected[at]
            );
        }
    }
    // Le rendu par zones abîmées ne recompose pas tout l'écran à chaque pas.
    assert!(
        drawn <= full * 2,
        "graine {seed} : {drawn} pixels recomposés pour {full} d'écran"
    );
}

#[test]
fn the_card_matches_a_simple_composition_to_the_pixel() {
    for seed in 0..300 {
        one_scene(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed + 1));
    }
}

#[test]
fn at_rest_nothing_is_rendered() {
    let mut scene = Scene::new(16, 16, 0xFF20_2020);
    let mut carte = FausseCarte::new(16, 16).unwrap();
    let layer = Layer {
        id: LayerId(1),
        rect: Rect::new(2, 2, 4, 4),
        content: Content::Fill(0x8000_0040),
        opacity: 200,
        system: false,
    };
    scene.push(layer).unwrap();
    render(&mut carte, &scene.frame()).unwrap();
    let after_first = carte.counters();
    assert_eq!(
        after_first,
        Counters {
            passes: 1,
            draws: 1,
            presents: 1
        }
    );
    for _ in 0..100 {
        render(&mut carte, &scene.frame()).unwrap();
    }
    assert_eq!(carte.counters(), after_first);
}
