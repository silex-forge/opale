//! L'ombre portée d'une couche : où elle se tire, ce qu'elle abîme, et ce
//! qu'elle n'assombrit jamais.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{
    Content, Draw, Layer, LayerId, Material, Reach, Rect, Scene, SceneError, Shadow, Source,
};

const SCREEN: Rect = Rect {
    x: 0,
    y: 0,
    w: 200,
    h: 200,
};
const SHADOW: Shadow = Shadow {
    strength: 100,
    reach: Reach::Short,
    drop: 6,
};

/// Les couches d'essai : une par client.
fn ids() -> [LayerId; 2] {
    let mut registre = Registre::new(Bornes {
        surfaces: 2,
        surfaces_per_client: 1,
        layers: 2,
        layers_per_client: 1,
    });
    [0, 1].map(|client| registre.open_layer(ClientId(client), 0).unwrap())
}

fn layer(id: LayerId, rect: Rect, shadow: Option<Shadow>) -> Layer {
    Layer {
        id,
        rect,
        content: Content::Fill(0xFF20_4060),
        opacity: 255,
        system: id.is_system(),
        material: Material::None,
        shadow,
    }
}

/// Une scène dont tout l'écran est déjà rendu, avec ces couches.
fn scene(layers: &[Layer]) -> Scene {
    let mut scene = Scene::new(SCREEN.w, SCREEN.h, 0);
    for layer in layers {
        scene.push(*layer).unwrap();
    }
    let _ = scene.frame();
    scene.done();
    scene
}

/// Les tirages de tout l'écran.
fn whole(scene: &mut Scene) -> Vec<Draw> {
    scene.repaint();
    let mut frame = scene.frame();
    scene.done();
    assert_eq!(frame.passes.len(), 1);
    frame.passes.remove(0).draws
}

fn shadows(draws: &[Draw]) -> Vec<Rect> {
    let shadow = |d: &&Draw| matches!(d.source, Source::Shadow { .. });
    draws.iter().filter(shadow).map(|d| d.dst).collect()
}

#[test]
fn the_shadow_surrounds_the_layer_and_never_enters_it() {
    let [id, _] = ids();
    let rect = Rect::new(50, 60, 40, 30);
    let mut scene = scene(&[layer(id, rect, Some(SHADOW))]);
    let draws = whole(&mut scene);
    // Une demi-portée (8) autour du rectangle descendu de 6.
    assert_eq!(
        shadows(&draws),
        [
            Rect::new(42, 58, 56, 2),
            Rect::new(42, 90, 56, 14),
            Rect::new(42, 60, 8, 30),
            Rect::new(90, 60, 8, 30),
        ]
    );
    // Derrière la couche : tirée avant elle.
    assert_eq!(draws.len(), 5);
    assert_eq!(draws[4].dst, rect);
    assert_eq!(
        draws[0].source,
        Source::Shadow {
            caster: Rect::new(50, 66, 40, 30),
            reach: Reach::Short,
            strength: 100,
        }
    );
    assert_eq!(Reach::Medium.pixels(), 32);
    assert_eq!(Reach::Long.pixels(), Reach::MAX);
}

#[test]
fn the_shadow_fades_with_its_layer() {
    let [id, _] = ids();
    let mut scene = scene(&[layer(id, Rect::new(50, 60, 40, 30), Some(SHADOW))]);
    scene.set_opacity(id, 128).unwrap();
    // 100 × 128 / 255 = 50,2.
    assert!(matches!(
        whole(&mut scene)[0].source,
        Source::Shadow { strength: 50, .. }
    ));
    scene.set_opacity(id, 0).unwrap();
    assert_eq!(whole(&mut scene), []);
    // Sans force, rien n'est tiré autour de la couche.
    scene.set_opacity(id, 255).unwrap();
    let none = Shadow {
        strength: 0,
        ..SHADOW
    };
    scene.set_shadow(id, Some(none)).unwrap();
    assert_eq!(whole(&mut scene).len(), 1);
}

#[test]
fn whatever_moves_a_layer_redraws_its_shadow_too() {
    let [id, other] = ids();
    let halo = Rect::new(42, 58, 56, 46);
    let rect = Rect::new(50, 60, 40, 30);
    let covered = |scene: &mut Scene, zone: Rect| {
        let frame = scene.frame();
        scene.done();
        assert!(
            frame.passes.iter().any(|p| p.clip.contains(&zone)),
            "{frame:?}"
        );
        // Et rien de plus que la zone attendue autour.
        frame.passes.iter().map(|p| p.clip).collect::<Vec<_>>()
    };
    let mut scene = scene(&[]);
    scene.push(layer(id, rect, Some(SHADOW))).unwrap();
    assert_eq!(covered(&mut scene, halo), [halo]);
    scene.set_rect(id, Rect::new(150, 150, 20, 20)).unwrap();
    assert_eq!(
        covered(&mut scene, halo),
        [halo, Rect::new(142, 148, 36, 36)]
    );
    scene.set_rect(id, rect).unwrap();
    let _ = scene.frame();
    scene.done();
    scene
        .push(layer(other, Rect::new(60, 70, 4, 4), None))
        .unwrap();
    let _ = scene.frame();
    scene.done();
    scene.raise(id).unwrap();
    assert_eq!(covered(&mut scene, halo), [halo]);
    scene.set_shadow(id, None).unwrap();
    assert_eq!(covered(&mut scene, halo), [halo]);
    scene.set_shadow(id, Some(SHADOW)).unwrap();
    assert_eq!(covered(&mut scene, halo), [halo]);
    scene.remove(id).unwrap();
    assert_eq!(covered(&mut scene, halo), [halo]);
    assert_eq!(scene.set_shadow(id, None), Err(SceneError::UnknownLayer));
}

#[test]
fn an_application_never_darkens_the_band_nor_the_system() {
    let [id, _] = ids();
    let panel = LayerId::system(0);
    let mut scene = scene(&[
        layer(id, Rect::new(20, 22, 40, 30), Some(SHADOW)),
        layer(panel, Rect::new(0, 0, 16, 200), None),
    ]);
    scene.set_trust_band(21).unwrap();
    let draws = whole(&mut scene);
    let band = scene.trust_band();
    assert!(!shadows(&draws).is_empty());
    for dst in shadows(&draws) {
        assert!(dst.intersect(&band).is_empty(), "{dst:?}");
    }
    // Le panneau est tiré après toutes les ombres.
    assert_eq!(draws.last().unwrap().dst, Rect::new(0, 0, 16, 200));
    // Celle du système tombe où elle doit, bande comprise.
    scene
        .push(layer(
            LayerId::system(1),
            Rect::new(80, 10, 40, 30),
            Some(SHADOW),
        ))
        .unwrap();
    let draws = whole(&mut scene);
    let over = |dst: &Rect| !dst.intersect(&band).is_empty();
    assert!(shadows(&draws).iter().any(over));
}

#[test]
fn a_shadow_dropped_far_below_is_drawn_where_it_is() {
    let [id, _] = ids();
    let rect = Rect::new(50, 40, 40, 30);
    // Une demi-portée : 8. De plus en plus bas : l'ombre commence dans la
    // couche, puis sous elle.
    for (drop, wanted) in [
        (
            20,
            vec![
                Rect::new(42, 70, 56, 28),
                Rect::new(42, 52, 8, 18),
                Rect::new(90, 52, 8, 18),
            ],
        ),
        (60, vec![Rect::new(42, 92, 56, 46)]),
    ] {
        let shadow = Shadow { drop, ..SHADOW };
        let mut scene = scene(&[layer(id, rect, Some(shadow))]);
        assert_eq!(shadows(&whole(&mut scene)), wanted, "{drop}");
    }
}

#[test]
fn an_empty_layer_has_no_shadow() {
    let [id, _] = ids();
    for rect in [Rect::new(50, 40, 0, 30), Rect::new(50, 40, 40, 0)] {
        let mut scene = scene(&[layer(id, rect, Some(SHADOW))]);
        assert_eq!(whole(&mut scene), []);
    }
}

#[test]
fn extreme_shadows_stay_in_the_screen() {
    let [id, _] = ids();
    let far = u32::MAX;
    for rect in [
        Rect::new(i32::MIN, i32::MIN, far, far),
        Rect::new(i32::MAX, i32::MAX, far, far),
        Rect::new(-10, 190, 5, 50),
        Rect::new(-5, -5, 210, 210),
        Rect::new(10, 10, 0, 50),
    ] {
        for reach in [Reach::Short, Reach::Medium, Reach::Long] {
            let shadow = Shadow {
                strength: 255,
                reach,
                drop: 255,
            };
            let mut scene = scene(&[layer(id, rect, Some(shadow))]);
            for draw in whole(&mut scene) {
                assert!(!draw.dst.is_empty() && SCREEN.contains(&draw.dst));
                if let Source::Shadow { .. } = draw.source {
                    assert!(draw.dst.intersect(&rect).is_empty());
                }
            }
        }
    }
}

/// Une couche qui commence au bout des nombres et finit dans l'écran garde
/// l'ombre de son bord visible : seul le bord hors de portée est coupé.
#[test]
fn a_layer_from_the_far_edge_keeps_the_shadow_of_its_visible_side() {
    let [id, _] = ids();
    let low = i32::MIN;
    let to = |edge: i32| edge.abs_diff(low);
    // Bord droit à 100 ; bord bas à 100. Demi-portée : 8.
    for (rect, wanted) in [
        (Rect::new(low, 40, to(100), 30), Rect::new(100, 40, 8, 30)),
        (Rect::new(40, low, 30, to(100)), Rect::new(32, 100, 46, 8)),
    ] {
        let shadow = Shadow { drop: 0, ..SHADOW };
        let mut scene = scene(&[layer(id, rect, Some(shadow))]);
        let pieces = shadows(&whole(&mut scene));
        assert!(pieces.contains(&wanted), "{rect:?} : {pieces:?}");
    }
}
