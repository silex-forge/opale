//! Le matériau « flou » : ce qui est sous la couche, dans son rectangle, est
//! flouté avant qu'elle soit posée. Le flou d'un pixel dépend de ses
//! voisins : la scène doit donc donner à la carte le rectangle entier de la
//! couche dès qu'une zone abîmée le touche, dans une seule passe.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SceneError, Source, SurfaceId};

fn layer(id: u32, rect: Rect, material: Material) -> Layer {
    Layer {
        id: lid(id),
        rect,
        content: Content::Fill(0x4020_2020),
        opacity: 255,
        system: false,
        material,
        shadow: None,
    }
}

/// Une scène rendue une fois : plus rien n'est abîmé.
fn settled(layers: &[Layer]) -> Scene {
    let mut scene = Scene::new(64, 64, 0xFF10_1010);
    for l in layers {
        scene.push(*l).unwrap();
    }
    assert_eq!(scene.frame().passes.len(), 1);
    settle(&mut scene);
    scene
}

const GLASS: Rect = Rect::new(16, 16, 24, 24);

#[test]
fn a_blurred_layer_blurs_its_whole_rectangle_then_draws_itself() {
    let mut scene = Scene::new(64, 64, 0xFF10_1010);
    scene
        .push(layer(1, Rect::new(0, 0, 64, 64), Material::None))
        .unwrap();
    scene.push(layer(2, GLASS, Material::Blur)).unwrap();
    let frame = scene.frame();
    let draws = &frame.passes[0].draws;
    assert_eq!(draws.len(), 3);
    assert_eq!((draws[1].dst, draws[1].source), (GLASS, Source::Blur));
    assert_eq!(
        (draws[2].dst, draws[2].source),
        (GLASS, Source::Fill(0x4020_2020))
    );
}

#[test]
fn a_damaged_pixel_under_the_glass_gives_the_whole_glass_in_one_pass() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
    ]);
    // Un pixel de la couche du dessous change, sous le verre.
    scene.damage(lid(1), Rect::new(20, 20, 1, 1)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, GLASS);
    assert!(
        frame.passes[0]
            .draws
            .iter()
            .any(|d| d.source == Source::Blur && d.dst == GLASS)
    );
    // Rien n'est oublié tant que l'image n'est pas dite rendue.
    assert_eq!(scene.frame(), frame);
}

#[test]
fn a_zone_that_only_overlaps_the_glass_is_widened_to_hold_it() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
    ]);
    // À cheval sur le bord gauche du verre.
    scene.damage(lid(1), Rect::new(10, 20, 10, 4)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, Rect::new(10, 16, 30, 24));
}

#[test]
fn a_zone_away_from_the_glass_is_left_alone() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
    ]);
    scene.damage(lid(1), Rect::new(0, 0, 8, 8)).unwrap();
    // Collée au verre sans le toucher.
    scene.damage(lid(1), Rect::new(40, 16, 4, 4)).unwrap();
    let frame = scene.frame();
    let clips: Vec<Rect> = frame.passes.iter().map(|p| p.clip).collect();
    assert_eq!(clips, [Rect::new(0, 0, 8, 8), Rect::new(40, 16, 4, 4)]);
    assert!(
        frame
            .passes
            .iter()
            .all(|p| p.draws.iter().all(|d| d.source != Source::Blur))
    );
}

#[test]
fn zones_that_touch_the_same_glass_become_one_pass() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
    ]);
    scene.damage(lid(1), Rect::new(17, 17, 2, 2)).unwrap();
    scene.damage(lid(1), Rect::new(30, 30, 2, 2)).unwrap();
    scene.damage(lid(1), Rect::new(0, 60, 2, 2)).unwrap();
    let frame = scene.frame();
    let clips: Vec<Rect> = frame.passes.iter().map(|p| p.clip).collect();
    // Le verre une seule fois : deux passes le floutant chacune liraient,
    // pour la seconde, des pixels déjà floutés.
    assert_eq!(clips.iter().filter(|c| c.contains(&GLASS)).count(), 1);
    assert_eq!(clips.len(), 2);
    assert!(clips.contains(&Rect::new(0, 60, 2, 2)));
}

#[test]
fn glasses_that_overlap_are_widened_together() {
    let other = Rect::new(36, 36, 20, 20);
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
        layer(3, other, Material::Blur),
    ]);
    // Seul le premier verre est touché ; mais la passe qui le contient
    // touche le second.
    scene.damage(lid(1), Rect::new(17, 17, 2, 2)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, Rect::new(16, 16, 40, 40));
    let blurs: Vec<Rect> = frame.passes[0]
        .draws
        .iter()
        .filter(|d| d.source == Source::Blur)
        .map(|d| d.dst)
        .collect();
    assert_eq!(blurs, [GLASS, other]);
}

#[test]
fn a_glass_partly_off_screen_blurs_what_is_on_screen() {
    let mut scene = settled(&[layer(1, Rect::new(0, 0, 64, 64), Material::None)]);
    scene
        .push(layer(2, Rect::new(-8, 50, 24, 24), Material::Blur))
        .unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    let blur = frame.passes[0]
        .draws
        .iter()
        .find(|d| d.source == Source::Blur)
        .unwrap();
    assert_eq!(blur.dst, Rect::new(0, 50, 16, 14));
    assert_eq!(frame.passes[0].clip, Rect::new(0, 50, 16, 14));
}

#[test]
fn an_invisible_glass_blurs_nothing() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::Blur),
    ]);
    scene.set_opacity(lid(2), 0).unwrap();
    settle(&mut scene);
    scene.damage(lid(1), Rect::new(20, 20, 1, 1)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes[0].clip, Rect::new(20, 20, 1, 1));
    assert!(
        frame.passes[0]
            .draws
            .iter()
            .all(|d| d.source != Source::Blur)
    );
}

#[test]
fn changing_the_material_damages_the_layer() {
    let mut scene = settled(&[
        layer(1, Rect::new(0, 0, 64, 64), Material::None),
        layer(2, GLASS, Material::None),
    ]);
    scene.set_material(lid(2), Material::None).unwrap();
    assert!(!scene.is_damaged(), "le même matériau : rien à refaire");
    scene.set_material(lid(2), Material::Blur).unwrap();
    assert_eq!(scene.frame().passes[0].clip, GLASS);
    assert_eq!(
        scene.set_material(lid(9), Material::Blur),
        Err(SceneError::UnknownLayer)
    );
}

#[test]
fn a_system_layer_takes_no_material() {
    // Exigence OJ-7 : une couche du système est opaque et sans matériau.
    let mut scene = Scene::new(64, 64, 0xFF00_0000);
    let mut system = layer(1, GLASS, Material::Blur);
    system.id = LayerId::system(1);
    system.system = true;
    system.content = Content::Surface(SurfaceId::system(1));
    assert_eq!(scene.push(system), Err(SceneError::SystemLayerMustBeOpaque));
    system.material = Material::None;
    scene.push(system).unwrap();
    settle(&mut scene);
    assert_eq!(
        scene.set_material(LayerId::system(1), Material::Blur),
        Err(SceneError::SystemLayerMustBeOpaque)
    );
    assert!(!scene.is_damaged());
}

#[test]
fn every_blur_of_a_frame_is_whole_and_inside_its_pass() {
    // Des scènes au hasard : dans chaque passe, un flou couvre tout le
    // rectangle visible de sa couche et tient dans la passe ; et aucun verre
    // n'est flouté par deux passes.
    let mut state = 0x0FA1_E5E5_u64;
    let mut next = |n: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % u64::from(n)) as i32
    };
    for _ in 0..400 {
        let mut scene = Scene::new(64, 64, 0xFF00_0000);
        let mut glasses = Vec::new();
        for id in 0..6 {
            let rect = Rect::new(
                next(70) - 6,
                next(70) - 6,
                1 + next(30) as u32,
                1 + next(30) as u32,
            );
            let material = if next(2) == 0 {
                Material::Blur
            } else {
                Material::None
            };
            scene.push(layer(id, rect, material)).unwrap();
            if material == Material::Blur {
                glasses.push(rect.intersect(&scene.screen()));
            }
        }
        settle(&mut scene);
        for _ in 0..4 {
            let id = lid(next(6).cast_unsigned());
            scene
                .damage(
                    id,
                    Rect::new(
                        next(20),
                        next(20),
                        1 + next(6).cast_unsigned(),
                        1 + next(6).cast_unsigned(),
                    ),
                )
                .unwrap();
        }
        let frame = scene.frame();
        for glass in glasses.iter().filter(|g| !g.is_empty()) {
            let mut blurred = 0;
            for pass in &frame.passes {
                let touched = !pass.clip.intersect(glass).is_empty();
                let blur = pass
                    .draws
                    .iter()
                    .filter(|d| d.source == Source::Blur && d.dst == *glass)
                    .count();
                assert_eq!(
                    blur,
                    usize::from(touched),
                    "passe {:?}, verre {glass:?}",
                    pass.clip
                );
                if touched {
                    assert!(
                        pass.clip.contains(glass),
                        "passe {:?}, verre {glass:?}",
                        pass.clip
                    );
                    blurred += 1;
                }
            }
            assert!(blurred <= 1, "verre {glass:?} flouté {blurred} fois");
        }
    }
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

/// La couche `n` : chacune à son client, pour que la part de flou d'un
/// client ne joue que là où l'essai le veut (`lid_of`).
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    lid_of(n, 0)
}
