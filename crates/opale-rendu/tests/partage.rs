//! Les surfaces partagées, sur la carte logicielle : la disposition des
//! tampons, et ce que la carte en prend.
#![allow(clippy::unwrap_used, clippy::panic, clippy::arithmetic_side_effects)]

use opale_rendu::{Abime, Carte, CarteError, FausseCarte, PAGE_PARTAGE, Partagee};
use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{Rect, SurfaceId};

fn sid(n: u32) -> SurfaceId {
    let mut registre = Registre::new(Bornes {
        surfaces: 8,
        surfaces_per_client: 8,
        layers: 8,
        layers_per_client: 8,
    });
    let ids = (0..n).map(|n| registre.open(ClientId(1), n).unwrap());
    ids.last().unwrap()
}

const fn abime(surface: SurfaceId, tampon: u32, zone: Rect) -> Abime {
    Abime {
        surface,
        tampon,
        zone,
    }
}

#[test]
fn a_buffer_starts_on_a_page_and_a_row_on_a_cache_line() {
    let shared = Partagee::of(17, 65).unwrap();
    assert_eq!((shared.stride, shared.step), (128, 3 * PAGE_PARTAGE));
    assert_eq!(shared.bytes(), 6 * PAGE_PARTAGE);
    assert_eq!(shared.at(1, 3, 2), Some(3 * PAGE_PARTAGE + 256 + 12));
    assert_eq!(shared.at(2, 0, 0), None);
    for size in [(0, 1), (1, 0), (u32::MAX, 1), (1 << 30, 1)] {
        assert_eq!(Partagee::of(size.0, size.1), None, "{size:?}");
    }
}

#[test]
fn only_the_named_zone_of_the_named_buffer_reaches_the_surface() {
    let (mut carte, id) = (FausseCarte::new(8, 8).unwrap(), sid(1));
    carte.blank(id, 8, 8).unwrap();
    let shared = carte.share(id).unwrap();
    let step = usize::try_from(shared.step / 4).unwrap();
    let memory = carte.lent(shared.resource).unwrap();
    memory[..step].fill(0xFF00_0001);
    memory[step..].fill(0xFF00_0002);
    let zone = Rect::new(2, 3, 4, 2);
    carte.absorb(&[abime(id, 1, zone)], true).unwrap();
    // Peint après : la carte ne lit plus.
    carte.lent(shared.resource).unwrap().fill(0xFF00_0003);
    let whole = Rect::new(0, 0, 8, 8);
    carte.begin(whole, 0).unwrap();
    carte
        .draw(&opale_rendu::Tirage::Couche {
            dst: whole,
            surface: id,
            x: 0,
            y: 0,
            opacity: 255,
            opaque: false,
        })
        .unwrap();
    for (rank, pixel) in (0..).zip(carte.pixels()) {
        let inside = zone.contains(&Rect::new(rank % 8, rank / 8, 1, 1));
        let wanted = if inside { 0xFF00_0002 } else { 0xFF00_0000 };
        assert_eq!(*pixel, wanted, "pixel {rank}");
    }
}

#[test]
fn every_zone_is_judged_before_the_first_is_copied() {
    let (mut carte, id, other) = (FausseCarte::new(8, 8).unwrap(), sid(1), sid(2));
    carte.blank(id, 8, 8).unwrap();
    carte.blank(other, 8, 8).unwrap();
    carte.share(id).unwrap();
    let good = abime(id, 0, Rect::new(0, 0, 8, 8));
    for (bad, why) in [
        (abime(id, 2, good.zone), CarteError::Bounds),
        (abime(id, 0, Rect::new(0, 0, 9, 1)), CarteError::Bounds),
        (abime(id, 0, Rect::new(-1, 0, 2, 1)), CarteError::Bounds),
        (abime(id, 0, Rect::new(0, 0, 0, 1)), CarteError::Bounds),
        (abime(other, 0, good.zone), CarteError::UnknownSurface),
    ] {
        assert_eq!(carte.absorb(&[good, bad], true), Err(why));
    }
}

#[test]
fn a_share_is_counted_refused_to_the_system_and_taken_back() {
    let (mut carte, id) = (FausseCarte::new(8, 8).unwrap(), sid(1));
    let system = SurfaceId::system(1);
    carte.blank(id, 8, 8).unwrap();
    carte.blank(system, 8, 8).unwrap();
    assert_eq!(carte.share(system), Err(CarteError::UnknownSurface));
    assert_eq!(carte.share(sid(2)), Err(CarteError::UnknownSurface));
    let before = carte.used();
    let shared = carte.share(id).unwrap();
    assert_eq!(carte.used(), before + shared.bytes());
    assert_eq!(carte.share(id), Err(CarteError::Sequence));
    // De même taille, la surface garde sa mémoire ; d'une autre, elle la perd.
    carte.blank(id, 8, 8).unwrap();
    assert!(carte.lent(shared.resource).is_some());
    carte.blank(id, 4, 4).unwrap();
    assert!(carte.lent(shared.resource).is_none());
    let shared = carte.share(id).unwrap();
    carte.forget(id);
    assert!(carte.lent(shared.resource).is_none());
    assert_eq!(carte.used(), before - 8 * 8 * 4);
    carte.blank(id, 8, 8).unwrap();
    let shared = carte.share(id).unwrap();
    carte.wipe().unwrap();
    assert!(carte.lent(shared.resource).is_none());
}

/// Rendue, la mémoire est reprise ; l'image reste, et se partage encore.
#[test]
fn a_shared_memory_given_back_leaves_the_image() {
    let (mut carte, id) = (FausseCarte::new(8, 8).unwrap(), sid(1));
    carte.blank(id, 8, 8).unwrap();
    assert_eq!(carte.unshare(id), Err(CarteError::UnknownSurface));
    assert_eq!(carte.unshare(sid(2)), Err(CarteError::UnknownSurface));
    let before = carte.used();
    let shared = carte.share(id).unwrap();
    carte.unshare(id).unwrap();
    assert!(carte.lent(shared.resource).is_none());
    assert_eq!((carte.used(), carte.surface(id)), (before, Some((8, 8))));
    assert_ne!(carte.share(id).unwrap().resource, shared.resource);
}

#[test]
fn a_share_out_of_the_budget_leaves_the_surface() {
    let mut carte = FausseCarte::with_budget(8, 8, 9000).unwrap();
    let id = sid(1);
    carte.blank(id, 8, 8).unwrap();
    let before = carte.used();
    assert_eq!(carte.share(id), Err(CarteError::Budget));
    assert_eq!((carte.used(), carte.surface(id)), (before, Some((8, 8))));
}
