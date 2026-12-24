//! La première image : une surface posée au milieu de l'écran, composée
//! par le planificateur sur la carte logicielle, et sa référence calculée
//! sans carte ni scène.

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

use opale_rendu::FausseCarte;
use opale_silex::premiere::{BACKGROUND, HEIGHT, WIDTH, compose, reference, texel};

#[test]
fn the_software_card_composes_exactly_the_reference() {
    for (w, h) in [(1280, 800), (640, 480), (300, 200), (64, 48), (1, 1)] {
        let mut carte = FausseCarte::new(w, h).unwrap();
        let stats = compose(&mut carte).unwrap();
        assert_eq!(carte.pixels(), reference(w, h), "{w}x{h}");
        // Tout l'écran est rendu, en une passe.
        assert_eq!(stats.passes, 1, "{w}x{h}");
        assert_eq!(stats.pixels, u64::from(w) * u64::from(h), "{w}x{h}");
    }
}

#[test]
fn the_surface_sits_in_the_middle_over_the_background() {
    let (w, h) = (1280u32, 800u32);
    let image = reference(w, h);
    assert_eq!(image.len(), (w * h) as usize);
    let at = |x: u32, y: u32| image[(y * w + x) as usize];
    let (left, top) = ((w - WIDTH) / 2, (h - HEIGHT) / 2);
    // Les coins de l'écran : le fond.
    for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
        assert_eq!(at(x, y), BACKGROUND);
    }
    // Juste dehors, juste dedans.
    assert_eq!(at(left - 1, top), BACKGROUND);
    assert_eq!(at(left, top - 1), BACKGROUND);
    assert_eq!(at(left, top), texel(0, 0));
    assert_eq!(at(left + WIDTH, top + HEIGHT - 1), BACKGROUND);
    assert_eq!(
        at(left + WIDTH - 1, top + HEIGHT - 1),
        texel(WIDTH - 1, HEIGHT - 1)
    );
    assert_eq!(at(left + 100, top + 50), texel(100, 50));
}

#[test]
fn the_surface_is_opaque_and_recognisable() {
    let mut seen = std::collections::BTreeSet::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let pixel = texel(x, y);
            assert_eq!(pixel >> 24, 0xFF, "({x}, {y})");
            seen.insert(pixel);
        }
    }
    // Un dégradé, pas un aplat : une image à l'envers, décalée ou aux
    // canaux échangés ne lui ressemble pas.
    assert!(seen.len() > 10_000);
    assert_ne!(texel(10, 20), texel(20, 10));
    assert_ne!(texel(10, 20), texel(WIDTH - 11, 20));
    assert_ne!(texel(10, 20), texel(10, HEIGHT - 21));
    let [b, g, r, _] = texel(200, 30).to_le_bytes();
    assert!(r != g && g != b && r != b);
    // Le cadre blanc.
    assert_eq!(texel(0, 0), 0xFFFF_FFFF);
    assert_eq!(texel(WIDTH - 1, 77), 0xFFFF_FFFF);
    assert_ne!(texel(8, 8), 0xFFFF_FFFF);
    assert_ne!(BACKGROUND, 0xFFFF_FFFF);
}

#[test]
fn a_screen_smaller_than_the_surface_shows_its_middle() {
    let (w, h) = (64u32, 48u32);
    let image = reference(w, h);
    let (dx, dy) = ((WIDTH - w) / 2, (HEIGHT - h) / 2);
    assert_eq!(image[0], texel(dx, dy));
    assert_eq!(image[(h * w - 1) as usize], texel(dx + w - 1, dy + h - 1));
}
