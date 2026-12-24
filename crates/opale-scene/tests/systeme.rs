//! Les couches du système restent au-dessus, et une image n'oublie ses
//! zones abîmées qu'une fois rendue.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic)]

use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

fn layer(id: u32, system: bool) -> Layer {
    Layer {
        id: LayerId(id),
        rect: Rect::new(0, 0, 8, 8),
        content: Content::Surface(if system {
            SurfaceId::system(id)
        } else {
            SurfaceId(id)
        }),
        opacity: 255,
        system,
        material: Material::None,
    }
}

fn order(scene: &Scene) -> Vec<u32> {
    scene.layers().iter().map(|l| l.id.0).collect()
}

#[test]
fn an_application_layer_never_gets_above_a_system_layer() {
    let mut scene = Scene::new(16, 16, 0);
    scene.push(layer(1, false)).unwrap();
    scene.push(layer(100, true)).unwrap();
    // Posée après : devant les autres applications, derrière le système.
    scene.push(layer(2, false)).unwrap();
    assert_eq!(order(&scene), [1, 2, 100]);
    scene.push(layer(101, true)).unwrap();
    scene.push(layer(3, false)).unwrap();
    assert_eq!(order(&scene), [1, 2, 3, 100, 101]);
    // Passée devant : devant les applications seulement.
    scene.raise(LayerId(1)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 100, 101]);
    scene.raise(LayerId(1)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 100, 101]);
    // Une couche du système passe devant les autres couches du système.
    scene.raise(LayerId(100)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 101, 100]);
    scene.remove(LayerId(101)).unwrap();
    scene.raise(LayerId(2)).unwrap();
    assert_eq!(order(&scene), [3, 1, 2, 100]);
}

#[test]
fn raising_a_layer_that_is_already_in_front_of_its_kind_damages_nothing() {
    let mut scene = Scene::new(16, 16, 0);
    scene.push(layer(1, false)).unwrap();
    scene.push(layer(100, true)).unwrap();
    settle(&mut scene);
    scene.raise(LayerId(1)).unwrap();
    scene.raise(LayerId(100)).unwrap();
    assert!(!scene.is_damaged());
}

#[test]
fn a_draw_says_whether_it_belongs_to_the_system() {
    let mut scene = Scene::new(16, 16, 0);
    scene.push(layer(1, false)).unwrap();
    scene.push(layer(100, true)).unwrap();
    let frame = scene.frame();
    let systems: Vec<bool> = frame.passes[0].draws.iter().map(|d| d.system).collect();
    assert_eq!(systems, [false, true]);
}

#[test]
fn damage_is_kept_until_the_frame_is_done() {
    let mut scene = Scene::new(16, 16, 0);
    scene.push(layer(1, false)).unwrap();
    let first = scene.frame();
    assert!(!first.passes.is_empty());
    // L'image n'a pas été rendue (la carte a échoué) : elle est redonnée.
    assert!(scene.is_damaged());
    assert_eq!(scene.frame(), first);
    settle(&mut scene);
    assert!(!scene.is_damaged());
    assert!(scene.frame().passes.is_empty());
}

/// L'image en cours est tenue pour rendue : plus rien n'est abîmé.
fn settle(scene: &mut Scene) {
    let _ = scene.frame();
    scene.done();
}
