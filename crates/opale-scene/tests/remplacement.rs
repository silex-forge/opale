//! Remplacer toute la scène d'un bloc : jugée d'abord, puis prise en
//! entier, et seules les différences sont à refaire.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::unwrap_used
)]

use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{
    Content, Layer, LayerId, MAX_LAYERS, Material, Reach, Rect, Rejet, SYSTEM_LAYERS, Scene,
    SceneError, Shadow, SurfaceId,
};

const BLUE: u32 = 0xFF00_00FF;
const RED: u32 = 0xFFFF_0000;

/// Des identifiants d'applications, un client chacune.
fn ids(count: u32) -> Vec<LayerId> {
    let mut registre = Registre::new(Bornes {
        surfaces: 64,
        surfaces_per_client: 64,
        layers: 128,
        layers_per_client: 128,
    });
    (0..count)
        .map(|n| registre.open_layer(ClientId(n), 0).unwrap())
        .collect()
}

fn layer(id: LayerId, rect: Rect) -> Layer {
    Layer {
        id,
        rect,
        content: Content::Fill(BLUE),
        opacity: 255,
        system: id.is_system(),
        material: Material::None,
        shadow: None,
    }
}

/// Une scène où rien n'est à refaire.
fn settled(layers: &[Layer]) -> Scene {
    let mut scene = Scene::new(100, 100, 0);
    scene.replace(layers, 0xFF00_0000, 0).unwrap();
    let _ = scene.frame();
    scene.done();
    assert!(!scene.is_damaged());
    scene
}

fn clips(scene: &Scene) -> Vec<Rect> {
    scene.frame().passes.iter().map(|p| p.clip).collect()
}

#[test]
fn the_same_scene_again_changes_nothing() {
    let ids = ids(2);
    let layers = [
        layer(ids[0], Rect::new(0, 0, 50, 50)),
        layer(ids[1], Rect::new(20, 20, 50, 50)),
    ];
    let mut scene = settled(&layers);
    scene.replace(&layers, 0xFF00_0000, 0).unwrap();
    assert!(!scene.is_damaged());
    assert_eq!(scene.layers(), layers);
}

#[test]
fn a_moved_layer_damages_where_it_was_and_where_it_is() {
    let ids = ids(1);
    let mut scene = settled(&[layer(ids[0], Rect::new(0, 0, 10, 10))]);
    let moved = [layer(ids[0], Rect::new(80, 80, 10, 10))];
    scene.replace(&moved, 0xFF00_0000, 0).unwrap();
    assert_eq!(
        clips(&scene),
        [Rect::new(0, 0, 10, 10), Rect::new(80, 80, 10, 10)]
    );
}

#[test]
fn a_layer_gone_and_a_new_one_are_damaged_shadow_included() {
    let ids = ids(2);
    let mut gone = layer(ids[0], Rect::new(10, 10, 10, 10));
    gone.shadow = Some(Shadow {
        strength: 100,
        reach: Reach::Short,
        drop: 0,
    });
    let mut scene = settled(&[gone]);
    let new = [layer(ids[1], Rect::new(80, 80, 10, 10))];
    scene.replace(&new, 0xFF00_0000, 0).unwrap();
    assert_eq!(
        clips(&scene),
        [Rect::new(2, 2, 26, 26), Rect::new(80, 80, 10, 10)]
    );
}

/// Trois couches se recouvrent, l'ordre change : la zone commune est à
/// refaire, une couche à l'écart non.
#[test]
fn a_new_order_damages_the_layers_that_changed_place() {
    let ids = ids(3);
    let apart = layer(ids[0], Rect::new(0, 0, 10, 10));
    let a = layer(ids[1], Rect::new(40, 40, 20, 20));
    let b = layer(ids[2], Rect::new(50, 50, 20, 20));
    let mut scene = settled(&[apart, a, b]);
    scene.replace(&[apart, b, a], 0xFF00_0000, 0).unwrap();
    let clips = clips(&scene);
    let common = Rect::new(50, 50, 10, 10);
    assert!(clips.iter().any(|clip| clip.contains(&common)));
    assert!(clips.iter().all(|c| c.intersect(&apart.rect).is_empty()));
}

#[test]
fn a_new_background_or_band_redoes_the_whole_screen() {
    let ids = ids(1);
    let layers = [layer(ids[0], Rect::new(0, 0, 10, 10))];
    for (background, band) in [(RED, 0), (0xFF00_0000, 5)] {
        let mut scene = settled(&layers);
        scene.replace(&layers, background, band).unwrap();
        assert_eq!(clips(&scene), [scene.screen()]);
        assert_eq!(scene.background(), background);
        assert_eq!(scene.trust_band().h, band);
    }
}

/// Un verre qui perd son flou, sans avoir bougé, est à refaire.
#[test]
fn a_glass_that_loses_its_blur_is_redone() {
    let mut registre = Registre::new(Bornes {
        surfaces: 1,
        surfaces_per_client: 1,
        layers: 3,
        layers_per_client: 3,
    });
    let glasses: Vec<Layer> = (0..3)
        .map(|n| Layer {
            content: Content::Fill(0x8000_0000),
            material: Material::Blur,
            ..layer(
                registre.open_layer(ClientId(0), n).unwrap(),
                Rect::new(i32::try_from(n).unwrap() * 30, 0, 10, 10),
            )
        })
        .collect();
    let mut scene = settled(&glasses[1..]);
    assert!(scene.is_frosted(glasses[2].id));
    scene.replace(&glasses, 0xFF00_0000, 0).unwrap();
    assert!(!scene.is_frosted(glasses[2].id));
    let last = glasses[2].rect;
    assert!(clips(&scene).iter().any(|clip| clip.contains(&last)));
}

/// Un refus dit la couche fautive et laisse la scène telle quelle.
#[test]
fn a_refused_scene_changes_nothing() {
    let ids = ids(3);
    let good = layer(ids[0], Rect::new(0, 0, 10, 10));
    let system = layer(LayerId::system(0), Rect::new(0, 0, 5, 5));
    let other = layer(ids[1], Rect::new(20, 0, 10, 10));
    let clear = Layer {
        content: Content::Fill(0x00FF_0000),
        ..other
    };
    let glass = Layer {
        opacity: 100,
        ..system
    };
    let stolen = Layer {
        content: Content::Surface(SurfaceId::system(0)),
        ..other
    };
    let lying = Layer {
        system: true,
        ..other
    };
    for (layers, rank, error) in [
        (vec![other, good, good], 2, SceneError::DuplicateLayer),
        (vec![other, system, good], 2, SceneError::BehindSystem),
        (vec![good, clear], 1, SceneError::NotPremultiplied),
        (vec![good, glass], 1, SceneError::SystemLayerMustBeOpaque),
        (vec![good, stolen], 1, SceneError::ForeignSurface),
        (vec![good, lying], 1, SceneError::ForeignLayer),
    ] {
        let mut scene = settled(&[good]);
        let refused = scene.replace(&layers, RED, 3);
        assert_eq!(
            refused,
            Err(Rejet {
                rank: Some(rank),
                error
            })
        );
        assert!(!scene.is_damaged());
        assert_eq!(scene.layers(), [good]);
        assert_eq!((scene.background(), scene.trust_band().h), (0xFF00_0000, 0));
    }
    let mut scene = settled(&[good]);
    assert_eq!(
        scene.replace(&[], RED, 101),
        Err(Rejet {
            rank: None,
            error: SceneError::OutOfScreen
        })
    );
    assert_eq!(scene.layers(), [good]);
}

#[test]
fn a_replaced_scene_keeps_the_place_of_the_system() {
    let most = MAX_LAYERS - SYSTEM_LAYERS;
    let ids = ids(u32::try_from(most + 1).unwrap());
    let rect = Rect::new(0, 0, 1, 1);
    let apps: Vec<Layer> = ids.iter().map(|id| layer(*id, rect)).collect();
    let system = (0..8).map(|n| layer(LayerId::system(n), rect));
    let mut full: Vec<Layer> = apps[..most].to_vec();
    full.extend(system);
    let mut scene = settled(&full);
    assert_eq!(scene.layers().len(), MAX_LAYERS);
    let refused = scene.replace(&apps, 0xFF00_0000, 0).unwrap_err();
    assert_eq!(refused.error, SceneError::TooManyLayers);
    full.push(layer(LayerId::system(9), rect));
    let refused = scene.replace(&full, 0xFF00_0000, 0).unwrap_err();
    assert_eq!(refused.error, SceneError::TooManyLayers);
}
