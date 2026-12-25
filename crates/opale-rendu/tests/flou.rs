//! Le tirage `Flou` de la carte logicielle : un flou gaussien séparable de
//! neuf points en deux passes, en entiers, qui ne lit que dans son
//! rectangle. C'est lui que la carte réelle doit reproduire.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

use opale_rendu::{Carte, CarteError, FLOU, FausseCarte, PAS_DU_FLOU, RenduError, Tirage, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

const SIDE: u32 = 32;

/// Une carte dont l'écran porte ces pixels (tous opaques).
fn screen(pixel: impl Fn(u32, u32) -> u32) -> FausseCarte {
    let mut carte = FausseCarte::new(SIDE, SIDE).unwrap();
    let pixels: Vec<u32> = (0..SIDE * SIDE)
        .map(|i| pixel(i % SIDE, i / SIDE) | 0xFF00_0000)
        .collect();
    carte.upload(sid(1), SIDE, SIDE, &pixels).unwrap();
    let all = Rect::new(0, 0, SIDE, SIDE);
    carte.begin(all, 0).unwrap();
    carte
        .draw(&Tirage::Couche {
            dst: all,
            surface: sid(1),
            x: 0,
            y: 0,
            opacity: 255,
            opaque: false,
        })
        .unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    carte
}

/// Floute `dst` dans une passe qui est tout l'écran, sans rien y redessiner
/// d'autre : la passe repart du fond, on y repose donc l'écran d'abord.
fn blur(carte: &mut FausseCarte, dst: Rect, pas: u32) {
    let all = Rect::new(0, 0, SIDE, SIDE);
    carte.begin(all, 0).unwrap();
    carte
        .draw(&Tirage::Couche {
            dst: all,
            surface: sid(1),
            x: 0,
            y: 0,
            opacity: 255,
            opaque: false,
        })
        .unwrap();
    carte.draw(&Tirage::Flou { dst, pas }).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
}

/// Le témoin, écrit à part : deux passes, chacune arrondie au plus proche,
/// les bords du rectangle prolongés.
fn witness(pixels: &[u32], dst: Rect, pas: i32) -> Vec<u32> {
    let weights = [1u32, 8, 28, 56, 69, 56, 28, 8, 1];
    let (left, top) = (dst.x, dst.y);
    let (right, bottom) = (dst.x + dst.w as i32 - 1, dst.y + dst.h as i32 - 1);
    let pass = |source: &[u32], horizontal: bool| {
        let mut out = source.to_vec();
        for y in top..=bottom {
            for x in left..=right {
                let mut channels = [0u32; 4];
                for (k, weight) in weights.iter().enumerate() {
                    let shift = (k as i32 - 4) * pas;
                    let (sx, sy) = if horizontal {
                        ((x + shift).clamp(left, right), y)
                    } else {
                        (x, (y + shift).clamp(top, bottom))
                    };
                    let texel = source[(sy * SIDE as i32 + sx) as usize].to_le_bytes();
                    for (channel, byte) in channels.iter_mut().zip(texel) {
                        *channel += weight * u32::from(byte);
                    }
                }
                let bytes = channels.map(|sum| ((sum + 127) / 255) as u8);
                out[(y * SIDE as i32 + x) as usize] = u32::from_le_bytes(bytes);
            }
        }
        out
    };
    pass(&pass(pixels, true), false)
}

#[test]
fn the_kernel_is_the_one_of_the_contract() {
    assert_eq!(FLOU, [1, 8, 28, 56, 69, 56, 28, 8, 1]);
    // Somme 255 : une couleur unie reste exactement elle-même.
    assert_eq!(FLOU.iter().map(|w| u32::from(*w)).sum::<u32>(), 255);
}

#[test]
fn a_single_bright_pixel_spreads_as_the_kernel_says() {
    let mut carte = screen(|x, y| if (x, y) == (16, 16) { 0x00FF_FFFF } else { 0 });
    blur(&mut carte, Rect::new(4, 4, 24, 24), 1);
    let at = |x: u32, y: u32| carte.pixels()[(y * SIDE + x) as usize];
    // Première passe : le poids ; seconde : poids × poids / 255, arrondi.
    assert_eq!(at(16, 16), 0xFF13_1313, "69 × 69 / 255 = 18,67");
    assert_eq!(at(17, 16), 0xFF0F_0F0F, "56 × 69 / 255 = 15,15");
    assert_eq!(at(16, 15), 0xFF0F_0F0F);
    assert_eq!(at(18, 18), 0xFF03_0303, "28 × 28 / 255 = 3,07");
    assert_eq!(at(20, 16), 0xFF00_0000, "1 × 69 / 255 = 0,27");
    assert_eq!(at(21, 16), 0xFF00_0000, "hors du noyau");
}

#[test]
fn a_flat_colour_is_left_exactly_as_it_is() {
    for colour in [0x0000_0000, 0x00FF_FFFF, 0x0012_3456, 0x0001_FE80] {
        let mut carte = screen(|_, _| colour);
        let before = carte.pixels().to_vec();
        blur(&mut carte, Rect::new(0, 0, SIDE, SIDE), 1);
        blur(&mut carte, Rect::new(3, 5, 7, 2), 4);
        assert_eq!(carte.pixels(), before, "{colour:#x}");
    }
}

#[test]
fn the_blur_reads_nothing_outside_its_rectangle() {
    // Du rouge vif tout autour, du noir dedans : le rectangle reste noir.
    let inside = Rect::new(8, 8, 10, 6);
    let mut carte = screen(|x, y| {
        if inside.contains(&Rect::new(x as i32, y as i32, 1, 1)) {
            0
        } else {
            0x00FF_0000
        }
    });
    for pas in PAS_DU_FLOU {
        blur(&mut carte, inside, pas);
    }
    for y in 0..SIDE {
        for x in 0..SIDE {
            let dark = inside.contains(&Rect::new(x as i32, y as i32, 1, 1));
            let expected = if dark { 0xFF00_0000 } else { 0xFFFF_0000 };
            assert_eq!(
                carte.pixels()[(y * SIDE + x) as usize],
                expected,
                "({x}, {y})"
            );
        }
    }
}

#[test]
fn random_screens_blur_as_the_witness_says() {
    let mut state = 0x0F10_0000_0001_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for round in 0..60 {
        let pas = 1 + round % 5;
        let noise: Vec<u32> = (0..SIDE * SIDE).map(|_| next() as u32).collect();
        let mut carte = screen(|x, y| noise[(y * SIDE + x) as usize]);
        let (x, y) = ((next() % 28) as i32, (next() % 28) as i32);
        let dst = Rect::new(
            x,
            y,
            1 + (next() % (32 - x as u64)) as u32,
            1 + (next() % (32 - y as u64)) as u32,
        );
        let expected = witness(carte.pixels(), dst, pas);
        blur(&mut carte, dst, pas as u32);
        assert_eq!(carte.pixels(), expected, "tour {round}, {dst:?}");
        assert!(
            carte.pixels().iter().all(|p| p >> 24 == 0xFF),
            "l'écran reste opaque"
        );
    }
}

#[test]
fn a_blur_out_of_its_moment_or_of_its_pass_is_refused() {
    let mut carte = screen(|_, _| 0);
    assert_eq!(
        carte.draw(&Tirage::Flou {
            dst: Rect::new(0, 0, 4, 4),
            pas: 1,
        }),
        Err(CarteError::Sequence)
    );
    carte.begin(Rect::new(8, 8, 8, 8), 0).unwrap();
    assert_eq!(
        carte.draw(&Tirage::Flou {
            dst: Rect::new(6, 8, 4, 4),
            pas: 1,
        }),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.draw(&Tirage::Flou {
            dst: Rect::new(8, 8, 0, 4),
            pas: 1,
        }),
        Err(CarteError::Bounds)
    );
    carte
        .draw(&Tirage::Flou {
            dst: Rect::new(8, 8, 8, 8),
            pas: 1,
        })
        .unwrap();
    carte.end().unwrap();
}

#[test]
fn the_planner_plays_the_blur_of_a_glass_layer() {
    let mut carte = FausseCarte::new(SIDE, SIDE).unwrap();
    let stripes: Vec<u32> = (0..SIDE * SIDE)
        .map(|i| if i % 2 == 0 { 0xFFFF_FFFF } else { 0xFF00_0000 })
        .collect();
    carte.upload(sid(1), SIDE, SIDE, &stripes).unwrap();
    let mut scene = Scene::new(SIDE, SIDE, 0xFF00_0000);
    let glass = Rect::new(8, 8, 16, 16);
    for (id, rect, content, material) in [
        (
            1,
            Rect::new(0, 0, SIDE, SIDE),
            Content::Surface(sid(1)),
            Material::None,
        ),
        (2, glass, Content::Fill(0), Material::Blur),
    ] {
        scene
            .push(Layer {
                id: lid(id),
                rect,
                content,
                opacity: 255,
                system: false,
                material,
                shadow: None,
            })
            .unwrap();
    }
    let stats = render(&mut carte, &scene.frame()).unwrap();
    scene.done();
    // Les rayures, les trois tours du verre et son contenu.
    assert_eq!(stats.draws, 5);
    assert_eq!(PAS_DU_FLOU, [1, 2, 4]);
    let expected = [1, 2, 4]
        .iter()
        .fold(stripes, |image, pas| witness(&image, glass, *pas));
    assert_eq!(carte.pixels(), expected);
    // Des rayures d'un pixel, floutées : du gris au milieu du verre, les
    // rayures intactes dehors.
    let at = |x: u32, y: u32| carte.pixels()[(y * SIDE + x) as usize];
    assert!(
        (0x70..=0x90).contains(&(at(16, 16) & 0xFF)),
        "{:#x}",
        at(16, 16)
    );
    assert_eq!((at(0, 0), at(1, 0)), (0xFFFF_FFFF, 0xFF00_0000));

    // Un flou qui sortirait de sa passe : l'image entière est refusée avant
    // tout appel à la carte.
    scene.damage(lid(1), Rect::new(10, 10, 1, 1)).unwrap();
    let mut frame = scene.frame();
    frame.passes[0].clip = Rect::new(8, 8, 8, 16);
    let before = carte.counters();
    assert_eq!(render(&mut carte, &frame), Err(RenduError::Bounds));
    assert_eq!(carte.counters(), before);
}

std::thread_local! {
    /// Le registre des essais de ce fil : la seule fabrique des
    /// identifiants d'application, comme dans le produit.
    static REGISTRE: std::cell::RefCell<opale_scene::registre::Registre> =
        std::cell::RefCell::new(opale_scene::registre::Registre::new(
            opale_scene::registre::Bornes {
                surfaces: usize::MAX,
                surfaces_per_client: usize::MAX,
                layers: usize::MAX,
                layers_per_client: usize::MAX,
            },
        ));
}

/// La surface `n` du client d'essai 0 : toujours la même pour un numéro.
#[allow(dead_code)]
fn sid(n: u32) -> SurfaceId {
    let client = opale_scene::registre::ClientId(0);
    REGISTRE.with_borrow_mut(|r| {
        r.resolve(client, n)
            .unwrap_or_else(|| r.open(client, n).unwrap())
    })
}

/// La couche `n` du client `client` : toujours la même pour un numéro.
#[allow(dead_code)]
fn lid_of(client: u32, n: u32) -> LayerId {
    let client = opale_scene::registre::ClientId(client);
    REGISTRE.with_borrow_mut(|r| {
        r.layer(client, n)
            .unwrap_or_else(|| r.open_layer(client, n).unwrap())
    })
}

/// La couche `n` : du client d'essai 0.
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    lid_of(0, n)
}
