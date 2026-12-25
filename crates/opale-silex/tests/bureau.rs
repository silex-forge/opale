//! Le bureau d'essai sur la carte logicielle : chaque image, refaite par
//! zones, est celle d'un écran recomposé en entier.
// Code de test : il peut paniquer et calculer sans garde.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::panic
)]

use opale_rendu::FausseCarte;
use opale_scene::Rect;
use opale_silex::bureau::{Bureau, IMAGES};

const SIZE: (u32, u32) = (640, 400);

/// L'image de ce rang, composée par une carte neuve qui a joué toutes les
/// précédentes dans une autre : ici, sur une carte où la suite commence.
fn fresh(rank: u32) -> Vec<u32> {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    for _ in 0..rank {
        bureau.draw(&mut carte).unwrap();
    }
    // Tout l'écran est refait par la dernière.
    let mut last = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    bureau.repaint(&mut last).unwrap();
    bureau.draw(&mut last).unwrap();
    last.pixels().to_vec()
}

#[test]
fn every_image_redrawn_by_zones_is_the_image_redrawn_whole() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    let whole = Rect::new(0, 0, SIZE.0, SIZE.1);
    let mut seen: Vec<Vec<u32>> = Vec::new();
    // Deux tours : la suite recommence sans rien laisser de la fin.
    for round in 0..2 {
        for rank in 0..IMAGES {
            assert_eq!(bureau.next(), rank);
            let before = carte.pixels().to_vec();
            let image = bureau.draw(&mut carte).unwrap();
            assert_eq!(carte.pixels(), fresh(rank), "tour {round}, image {rank}");
            assert_eq!(image.zone == whole, round == 0 && rank == 0);
            // Rien n'a changé hors de la zone dite.
            for (at, (a, b)) in before.iter().zip(carte.pixels()).enumerate() {
                let x = i32::try_from(at % SIZE.0 as usize).unwrap();
                let y = i32::try_from(at / SIZE.0 as usize).unwrap();
                assert!(
                    a == b || image.zone.contains(&Rect::new(x, y, 1, 1)),
                    "pixel ({x}, {y}) changé hors de {:?}",
                    image.zone
                );
            }
            if round == 0 {
                assert!(!seen.contains(&carte.pixels().to_vec()), "image répétée");
                seen.push(carte.pixels().to_vec());
            } else {
                assert_eq!(carte.pixels(), seen[rank as usize]);
            }
        }
    }
}

#[test]
fn an_image_the_card_refuses_stays_the_next_one() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    bureau.draw(&mut carte).unwrap();
    // Une carte d'une autre taille : l'image n'y tient pas.
    let mut other = FausseCarte::new(8, 8).unwrap();
    assert!(bureau.draw(&mut other).is_err());
    assert_eq!(bureau.next(), 1);
    bureau.draw(&mut carte).unwrap();
    assert_eq!(carte.pixels(), fresh(1));
}
