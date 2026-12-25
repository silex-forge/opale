//! Les couches du système restent au-dessus, et une image n'oublie ses
//! zones abîmées qu'une fois rendue.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic)]

use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

fn layer(id: u32, system: bool) -> Layer {
    Layer {
        id: lid(id),
        rect: Rect::new(0, 0, 8, 8),
        content: Content::Surface(if system {
            SurfaceId::system(id)
        } else {
            sid(id)
        }),
        opacity: 255,
        system,
        material: Material::None,
        shadow: None,
    }
}

fn order(scene: &Scene) -> Vec<u32> {
    // Le numéro d'essai sous l'identifiant (voir `lid`).
    scene
        .layers()
        .iter()
        .map(|l| (1..=101).find(|n| lid(*n) == l.id).unwrap_or(u32::MAX))
        .collect()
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
    scene.raise(lid(1)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 100, 101]);
    scene.raise(lid(1)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 100, 101]);
    // Une couche du système passe devant les autres couches du système.
    scene.raise(lid(100)).unwrap();
    assert_eq!(order(&scene), [2, 3, 1, 101, 100]);
    scene.remove(lid(101)).unwrap();
    scene.raise(lid(2)).unwrap();
    assert_eq!(order(&scene), [3, 1, 2, 100]);
}

#[test]
fn raising_a_layer_that_is_already_in_front_of_its_kind_damages_nothing() {
    let mut scene = Scene::new(16, 16, 0);
    scene.push(layer(1, false)).unwrap();
    scene.push(layer(100, true)).unwrap();
    settle(&mut scene);
    scene.raise(lid(1)).unwrap();
    scene.raise(lid(100)).unwrap();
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

/// La couche `n` : à partir de 100, une couche du système ; sinon du client 0.
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    if n >= 100 {
        return LayerId::system(n);
    }
    lid_of(0, n)
}

#[test]
fn gathered_zones_never_repeat_what_another_covers() {
    let mut zones = Vec::new();
    let small = Rect::new(4, 4, 8, 8);
    let large = Rect::new(0, 0, 16, 16);
    opale_scene::gather(&mut zones, small);
    opale_scene::gather(&mut zones, small);
    assert_eq!(zones, [small], "déjà là");
    opale_scene::gather(&mut zones, large);
    assert_eq!(zones, [large], "la petite est couverte");
    opale_scene::gather(&mut zones, small);
    assert_eq!(zones, [large]);
    opale_scene::gather(&mut zones, Rect::new(5, 5, 0, 3));
    assert_eq!(zones, [large], "une zone vide n'est rien");
    // Au-delà du nombre retenu, un seul rectangle les couvre toutes.
    zones.clear();
    assert_eq!(opale_scene::MAX_DAMAGE, 16);
    for at in 0..=16 {
        opale_scene::gather(&mut zones, Rect::new(at * 2, 0, 1, 1));
    }
    assert_eq!(zones, [Rect::new(0, 0, 33, 1)]);
}
