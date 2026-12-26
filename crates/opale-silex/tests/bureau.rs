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
use opale_scene::{LayerId, Rect};
use opale_silex::bureau::{Bureau, IMAGES};

const SIZE: (u32, u32) = (320, 200);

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
    // Une carte d'une autre taille, qui n'a aucune des surfaces : l'image
    // n'y tient pas, quel que soit ce qu'elle change.
    let mut other = FausseCarte::new(8, 8).unwrap();
    for rank in 0..IMAGES {
        assert!(bureau.draw(&mut other).is_err());
        assert_eq!(bureau.next(), rank);
        bureau.draw(&mut carte).unwrap();
        assert_eq!(carte.pixels(), fresh(rank), "image {rank}");
    }
}

/// Le rectangle à l'écran de la couche du système de ce rang.
fn system(bureau: &Bureau, rank: u32) -> Option<Rect> {
    let id = LayerId::system(rank);
    let layers = bureau.scene().layers();
    layers.iter().find(|l| l.id == id).map(|l| l.rect)
}

/// Les pixels de ce rectangle.
fn cut(pixels: &[u32], rect: Rect) -> Vec<u32> {
    let left = usize::try_from(rect.x).unwrap();
    let top = usize::try_from(rect.y).unwrap();
    (top..top + rect.h as usize)
        .flat_map(|y| pixels[y * SIZE.0 as usize + left..][..rect.w as usize].to_vec())
        .collect()
}

#[test]
fn the_scene_has_what_a_desktop_has() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    let screen = Rect::new(0, 0, SIZE.0, SIZE.1);
    let mut panel = None;
    let mut prompt = None;
    let mut orders = Vec::new();
    for rank in 0..IMAGES {
        bureau.draw(&mut carte).unwrap();
        let layers = bureau.scene().layers();
        // Fond, trois fenêtres d'applications différentes, puis le système.
        let owners: Vec<_> = layers.iter().filter_map(|l| l.id.owner()).collect();
        assert_eq!(owners.len(), 4, "image {rank}");
        for (at, owner) in owners.iter().enumerate() {
            assert!(!owners[..at].contains(owner), "deux couches d'un client");
        }
        assert!(layers[..4].iter().all(|l| !l.system));
        assert!(layers[4..].iter().all(|l| l.system));
        if !orders.contains(&owners) {
            orders.push(owners);
        }
        // Une fenêtre sort de l'écran : elle est découpée.
        assert!(layers.iter().any(|l| !screen.contains(&l.rect)));
        // Le panneau est là, le même, quoi que fassent les applications.
        let seen = cut(carte.pixels(), system(&bureau, 0).unwrap());
        assert_eq!(*panel.get_or_insert_with(|| seen.clone()), seen);
        // L'invite du système aussi, tant qu'elle est montrée : une fenêtre
        // passée devant les autres reste derrière elle.
        if let Some(rect) = system(&bureau, 1) {
            let seen = cut(carte.pixels(), rect);
            assert!(
                layers[..4]
                    .iter()
                    .skip(1)
                    .any(|l| !l.rect.intersect(&rect).is_empty()),
                "rien sous l'invite"
            );
            let (count, first) = prompt.get_or_insert_with(|| (0, seen.clone()));
            *count += 1;
            assert_eq!(*first, seen);
        }
    }
    assert!(orders.len() >= 2, "l'ordre des fenêtres ne change jamais");
    assert!(prompt.is_some_and(|(count, _)| count >= 2));
    // À la dernière, la fenêtre passée devant les autres touche l'invite.
    let front = bureau.scene().layers()[3];
    let shown = system(&bureau, 1).unwrap();
    assert!(!front.rect.intersect(&shown).is_empty());
    assert!(front.opacity < 255, "et elle est translucide");
}

#[test]
fn a_translucent_window_shows_what_is_behind_it() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    // La même fenêtre, au même pixel d'elle-même, d'une image à l'autre :
    // ce qu'on y voit dépend de ce qu'elle recouvre.
    let mut seen = Vec::new();
    for _ in 0..2 {
        bureau.draw(&mut carte).unwrap();
        let front = bureau.scene().layers()[3];
        let middle = Rect::new(
            front.rect.x + 8,
            front.rect.y + i32::try_from(front.rect.h / 2).unwrap(),
            32,
            16,
        );
        seen.push((front.id, cut(carte.pixels(), middle)));
    }
    assert_eq!(seen[0].0, seen[1].0);
    assert_ne!(seen[0].1, seen[1].1);
}

#[test]
fn the_windows_and_the_prompt_darken_what_is_around_them() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    for _ in 0..IMAGES {
        bureau.draw(&mut carte).unwrap();
    }
    let layers = bureau.scene().layers();
    let shaded: Vec<bool> = layers.iter().map(|l| l.shadow.is_some()).collect();
    // Fond, trois fenêtres, panneau, invite.
    assert_eq!(shaded, [false, true, true, true, false, true]);
    // Le fond, sous une fenêtre, est plus sombre près d'elle que loin.
    let bare = {
        let size = Rect::new(0, 0, SIZE.0, SIZE.1);
        let mut other = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
        let mut alone = bureau.scene().clone();
        for layer in layers.iter().filter(|l| l.shadow.is_some()) {
            alone.set_shadow(layer.id, None).unwrap();
        }
        bureau.repaint(&mut other).unwrap();
        alone.repaint();
        opale_rendu::render(&mut other, &alone.frame()).unwrap();
        cut(other.pixels(), size)
    };
    let light = |pixel: u32| {
        pixel.to_le_bytes()[..3]
            .iter()
            .map(|c| u32::from(*c))
            .sum::<u32>()
    };
    let pairs = || bare.iter().zip(carte.pixels());
    assert!(pairs().all(|(bare, shaded)| light(*shaded) <= light(*bare)));
    assert!(
        pairs()
            .filter(|(a, b)| light(**b) + 30 < light(**a))
            .count()
            > 1000
    );
}

#[test]
fn the_translucent_window_is_frosted() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    for _ in 0..IMAGES {
        bureau.draw(&mut carte).unwrap();
        let glass = |l: &&opale_scene::Layer| l.material == opale_scene::Material::Blur;
        let layers = bureau.scene().layers();
        assert_eq!(layers.iter().filter(glass).count(), 1);
    }
}

#[test]
fn a_change_inside_a_window_redraws_that_zone_alone() {
    let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
    let mut bureau = Bureau::new(&mut carte).unwrap();
    let mut smallest = u64::MAX;
    for _ in 0..IMAGES {
        smallest = smallest.min(bureau.draw(&mut carte).unwrap().stats.pixels);
    }
    let screen = u64::from(SIZE.0) * u64::from(SIZE.1);
    assert!(
        smallest * 20 < screen,
        "{smallest} pixels au moins par image"
    );
}

/// Un écran si bas que la ligne du terminal n'y tient plus se compose quand
/// même, et chaque image reste celle d'un écran refait en entier.
#[test]
fn a_small_screen_gets_every_image() {
    for (width, height) in [(320, 100), (320, 106), (100, 40), (1, 1)] {
        let mut carte = FausseCarte::new(width, height).unwrap();
        let mut bureau = Bureau::new(&mut carte).unwrap();
        for rank in 0..2 * IMAGES {
            let drawn = bureau.draw(&mut carte);
            // Jamais vide : chaque image change de sortie.
            assert!(
                drawn.is_ok_and(|image| image.stats.passes > 0 && !image.zone.is_empty()),
                "{width}×{height}, image {rank} : {drawn:?}"
            );
        }
    }
}
