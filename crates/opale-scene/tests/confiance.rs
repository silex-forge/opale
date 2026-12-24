//! Ce que les applications ne peuvent pas faire au système : le priver de
//! ses couches, dessiner dans sa bande de confiance ou dans ses couches,
//! nommer ses surfaces ou celles d'une autre application, faire payer plus
//! de huit flous par image ; et ce qu'une image en retard ne fait pas perdre.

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

use opale_scene::registre::{ClientId, Registre, RegistreError};
use opale_scene::{
    Content, Layer, LayerId, MAX_BLURS, MAX_LAYERS, Material, Rect, SYSTEM_LAYERS, Scene,
    SceneError, Source, SurfaceId,
};

const W: u32 = 64;
const H: u32 = 48;

fn layer(id: u32, rect: Rect, content: Content, system: bool) -> Layer {
    Layer {
        id: LayerId(id),
        rect,
        content,
        opacity: 255,
        system,
        material: Material::None,
    }
}

fn glass(id: u32, rect: Rect) -> Layer {
    Layer {
        material: Material::Blur,
        ..layer(id, rect, Content::Fill(0x4010_1010), false)
    }
}

#[test]
fn applications_cannot_take_the_layers_reserved_to_the_system() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    let apps = (MAX_LAYERS - SYSTEM_LAYERS) as u32;
    for id in 0..apps {
        scene
            .push(layer(
                id,
                Rect::new(0, 0, 4, 4),
                Content::Fill(0xFF10_1010),
                false,
            ))
            .unwrap();
    }
    // La scène est pleine pour les applications…
    assert_eq!(
        scene.push(layer(
            1000,
            Rect::new(0, 0, 4, 4),
            Content::Fill(0xFF10_1010),
            false
        )),
        Err(SceneError::TooManyLayers)
    );
    // … pas pour le système : l'invite de phrase secrète se pose encore.
    for rank in 0..SYSTEM_LAYERS as u32 {
        scene
            .push(layer(
                2000 + rank,
                Rect::new(8, 8, 16, 8),
                Content::Fill(0xFF20_2020),
                true,
            ))
            .unwrap();
    }
    assert_eq!(scene.layers().len(), MAX_LAYERS);
    assert_eq!(
        scene.push(layer(
            3000,
            Rect::new(8, 8, 16, 8),
            Content::Fill(0xFF20_2020),
            true
        )),
        Err(SceneError::TooManyLayers)
    );
}

#[test]
fn the_system_may_fill_the_whole_scene_but_applications_keep_none_of_its_share() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    // Le système peut occuper plus que sa part quand elle est libre…
    for id in 0..MAX_LAYERS as u32 {
        scene
            .push(layer(
                id,
                Rect::new(0, 0, 4, 4),
                Content::Fill(0xFF10_1010),
                true,
            ))
            .unwrap();
    }
    assert_eq!(
        scene.push(layer(
            999,
            Rect::new(0, 0, 4, 4),
            Content::Fill(0xFF10_1010),
            false
        )),
        Err(SceneError::TooManyLayers)
    );
}

#[test]
fn an_application_layer_cannot_show_a_surface_of_the_system_nor_the_reverse() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    let system = SurfaceId::system(1);
    assert!(system.is_system() && !SurfaceId(1).is_system());
    let whole = Rect::new(0, 0, W, H);
    assert_eq!(
        scene.push(layer(1, whole, Content::Surface(system), false)),
        Err(SceneError::ForeignSurface)
    );
    assert_eq!(
        scene.push(layer(2, whole, Content::Surface(SurfaceId(1)), true)),
        Err(SceneError::ForeignSurface)
    );
    scene
        .push(layer(1, whole, Content::Surface(SurfaceId(1)), false))
        .unwrap();
    scene
        .push(layer(2, whole, Content::Surface(system), true))
        .unwrap();
    // Par changement de contenu non plus.
    assert_eq!(
        scene.set_content(LayerId(1), Content::Surface(system)),
        Err(SceneError::ForeignSurface)
    );
    assert_eq!(
        scene.set_content(LayerId(2), Content::Surface(SurfaceId(7))),
        Err(SceneError::ForeignSurface)
    );
    assert_eq!(scene.layers()[0].content, Content::Surface(SurfaceId(1)));
    assert_eq!(scene.layers()[1].content, Content::Surface(system));
}

#[test]
fn nothing_of_an_application_is_drawn_in_the_trust_band() {
    let band = 6;
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    scene.set_trust_band(band).unwrap();
    assert_eq!(scene.trust_band(), Rect::new(0, 0, W, band));
    // Une application plein écran, un verre plein écran, une couche à
    // cheval sur la bande, une couche toute dans la bande.
    scene
        .push(layer(
            1,
            Rect::new(0, 0, W, H),
            Content::Surface(SurfaceId(1)),
            false,
        ))
        .unwrap();
    scene
        .push(glass(2, Rect::new(-4, -4, W + 8, H + 8)))
        .unwrap();
    scene
        .push(layer(
            3,
            Rect::new(10, 2, 20, 20),
            Content::Fill(0xFFFF_0000),
            false,
        ))
        .unwrap();
    scene
        .push(layer(
            4,
            Rect::new(40, 0, 10, 6),
            Content::Fill(0xFF00_FF00),
            false,
        ))
        .unwrap();
    // Le système, lui, y dessine.
    scene
        .push(layer(
            9,
            Rect::new(0, 0, W, band),
            Content::Fill(0xFF30_60C0),
            true,
        ))
        .unwrap();
    let frame = scene.frame();
    let band = scene.trust_band();
    let mut system_draws = 0;
    for pass in &frame.passes {
        for draw in &pass.draws {
            if draw.system {
                system_draws += 1;
            } else {
                assert!(
                    draw.dst.intersect(&band).is_empty(),
                    "{draw:?} dans la bande"
                );
            }
        }
    }
    assert_eq!(system_draws, 1);
    // La couche à cheval est rognée, sa source décalée d'autant.
    let all: Vec<_> = frame.passes.iter().flat_map(|p| &p.draws).collect();
    assert!(
        all.iter()
            .any(|d| d.dst == Rect::new(10, 6, 20, 16) && d.source == Source::Fill(0xFFFF_0000))
    );
    let surface = all
        .iter()
        .find(|d| matches!(d.source, Source::Surface { .. }))
        .unwrap();
    assert_eq!(surface.dst, Rect::new(0, 6, W, H - 6));
    assert!(
        matches!(surface.source, Source::Surface { x: 0, y: 6, .. }),
        "{surface:?}"
    );
    // Le verre ne floute pas la bande : il ne lit ni n'écrit ce qu'elle porte.
    let blur = all.iter().find(|d| d.source == Source::Blur).unwrap();
    assert_eq!(blur.dst, Rect::new(0, 6, W, H - 6));
    // La couche toute dans la bande n'est pas tirée du tout.
    assert!(!all.iter().any(|d| d.source == Source::Fill(0xFF00_FF00)));
    // Un dégât dans le verre : la passe s'élargit à ce qui se voit du
    // verre, pas à la bande, qu'il ne touche pas.
    settle(&mut scene);
    scene.damage(LayerId(1), Rect::new(20, 20, 2, 2)).unwrap();
    let clips: Vec<Rect> = scene.frame().passes.iter().map(|p| p.clip).collect();
    assert_eq!(clips, [Rect::new(0, 6, W, H - 6)]);
}

#[test]
fn the_trust_band_is_set_by_the_system_within_the_screen() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    assert!(scene.trust_band().is_empty(), "pas de bande par défaut");
    assert_eq!(scene.set_trust_band(H + 1), Err(SceneError::OutOfScreen));
    settle(&mut scene);
    scene.set_trust_band(4).unwrap();
    // Changer la bande change ce qui se voit : tout l'écran est à refaire.
    assert_eq!(scene.frame().passes[0].clip, Rect::new(0, 0, W, H));
}

#[test]
fn no_more_than_eight_glasses_are_blurred_and_the_others_are_drawn_bare() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    scene
        .push(layer(
            100,
            Rect::new(0, 0, W, H),
            Content::Surface(SurfaceId(1)),
            false,
        ))
        .unwrap();
    let extra = 3;
    for id in 0..(MAX_BLURS + extra) as u32 {
        scene
            .push(glass(id, Rect::new(4 * id as i32, 2, 4, 40)))
            .unwrap();
    }
    let frame = scene.frame();
    let draws: Vec<_> = frame.passes.iter().flat_map(|p| &p.draws).collect();
    let blurred: Vec<Rect> = draws
        .iter()
        .filter(|d| d.source == Source::Blur)
        .map(|d| d.dst)
        .collect();
    // Les huit premiers verres, de l'arrière vers l'avant ; les suivants
    // gardent leur contenu, sans flou.
    let expected: Vec<Rect> = (0..MAX_BLURS as i32)
        .map(|i| Rect::new(4 * i, 2, 4, 40))
        .collect();
    assert_eq!(blurred, expected);
    assert_eq!(MAX_BLURS, 8);
    assert_eq!(
        draws
            .iter()
            .filter(|d| d.source == Source::Fill(0x4010_1010))
            .count(),
        MAX_BLURS + extra
    );
    assert!((0..MAX_BLURS as u32).all(|id| scene.is_frosted(LayerId(id))));
    assert!(!scene.is_frosted(LayerId(MAX_BLURS as u32)));

    // Un verre invisible (opacité 0, hors de l'écran) ne compte pas.
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    for id in 0..MAX_BLURS as u32 {
        let mut hidden = glass(id, Rect::new(0, 0, 8, 8));
        if id % 2 == 0 {
            hidden.opacity = 0;
        } else {
            hidden.rect = Rect::new(-20, 0, 8, 8);
        }
        scene.push(hidden).unwrap();
    }
    scene.push(glass(50, Rect::new(10, 10, 8, 8))).unwrap();
    assert!(scene.is_frosted(LayerId(50)));
}

#[test]
fn a_glass_that_gains_or_loses_its_blur_is_redrawn() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    for id in 0..=MAX_BLURS as u32 {
        scene
            .push(glass(id, Rect::new(6 * id as i32, 2, 5, 5)))
            .unwrap();
    }
    let last = MAX_BLURS as u32;
    settle(&mut scene);
    assert!(!scene.is_frosted(LayerId(last)));
    // Un verre s'en va : le neuvième devient flouté, et doit être refait,
    // bien que rien n'ait changé chez lui.
    scene.remove(LayerId(3)).unwrap();
    assert!(scene.is_frosted(LayerId(last)));
    let clips: Vec<Rect> = scene.frame().passes.iter().map(|p| p.clip).collect();
    let rect = Rect::new(6 * last as i32, 2, 5, 5);
    assert!(clips.iter().any(|c| c.contains(&rect)), "{clips:?}");
    // Un verre flouté passe devant les autres : il perd son flou, et le
    // neuvième le gagne — lui aussi est à refaire.
    settle(&mut scene);
    scene.push(glass(88, Rect::new(30, 30, 5, 5))).unwrap();
    settle(&mut scene);
    assert!(!scene.is_frosted(LayerId(88)));
    scene.raise(LayerId(1)).unwrap();
    assert!(scene.is_frosted(LayerId(88)) && !scene.is_frosted(LayerId(1)));
    let clips: Vec<Rect> = scene.frame().passes.iter().map(|p| p.clip).collect();
    assert!(
        clips.iter().any(|c| c.contains(&Rect::new(30, 30, 5, 5))),
        "{clips:?}"
    );
    scene.remove(LayerId(88)).unwrap();
    // Et l'inverse : un verre passe derrière, le dernier perd son flou.
    scene.done();
    scene.push(glass(77, Rect::new(0, 20, 5, 5))).unwrap();
    settle(&mut scene);
    assert!(!scene.is_frosted(LayerId(77)));
    scene.set_opacity(LayerId(0), 0).unwrap();
    assert!(scene.is_frosted(LayerId(77)));
    let clips: Vec<Rect> = scene.frame().passes.iter().map(|p| p.clip).collect();
    assert!(
        clips.iter().any(|c| c.contains(&Rect::new(0, 20, 5, 5))),
        "{clips:?}"
    );
}

#[test]
fn damage_marked_while_a_frame_is_out_is_not_lost() {
    let mut scene = Scene::new(W, H, 0xFF00_0000);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, W, H),
            Content::Surface(SurfaceId(1)),
            false,
        ))
        .unwrap();
    settle(&mut scene);
    scene.damage(LayerId(1), Rect::new(2, 2, 4, 4)).unwrap();
    let frame = scene.frame();
    // L'image est partie à la carte ; pendant ce temps un client redessine.
    scene.damage(LayerId(1), Rect::new(40, 30, 4, 4)).unwrap();
    // L'image partie est finie : ce qui a été abîmé depuis ne l'est pas.
    scene.done();
    assert!(
        scene.is_damaged(),
        "le dégât venu pendant l'image est gardé"
    );
    let clips: Vec<Rect> = scene.frame().passes.iter().map(|p| p.clip).collect();
    assert!(
        clips.iter().any(|c| c.contains(&Rect::new(40, 30, 4, 4))),
        "{clips:?}"
    );
    // Sans rien de neuf, `done` vide tout.
    scene.done();
    assert!(!scene.is_damaged());
    assert_eq!(frame.passes.len(), 1);
    // `done` sans image demandée depuis le dernier dégât ne perd rien non plus.
    scene.damage(LayerId(1), Rect::new(1, 1, 1, 1)).unwrap();
    scene.done();
    assert!(scene.is_damaged());
}

#[test]
fn a_client_can_only_name_its_own_surfaces() {
    let mut registre = Registre::new(6, 4);
    let (a, b) = (ClientId(1), ClientId(2));
    // Les deux clients emploient les mêmes numéros : ce sont les leurs.
    let a7 = registre.open(a, 7).unwrap();
    let b7 = registre.open(b, 7).unwrap();
    assert_ne!(a7, b7);
    assert!(!a7.is_system() && !b7.is_system());
    assert_eq!(registre.resolve(a, 7), Some(a7));
    assert_eq!(registre.resolve(b, 7), Some(b7));
    assert_eq!((registre.owner(a7), registre.owner(b7)), (Some(a), Some(b)));
    // Un numéro qu'un client n'a pas ouvert ne désigne rien — ni la surface
    // d'un autre, ni une surface du système, quel que soit le numéro donné.
    let a8 = registre.open(a, 8).unwrap();
    assert_eq!(registre.resolve(b, 8), None);
    for forged in [
        a8.0,
        a7.0,
        SurfaceId::system(0).0,
        SurfaceId::system(1).0,
        u32::MAX,
    ] {
        assert_eq!(
            registre.resolve(b, forged).filter(|s| *s != b7),
            None,
            "{forged:#x}"
        );
        assert_eq!(registre.close(b, forged).filter(|s| *s != b7), None);
    }
    assert_eq!(registre.open(a, 7), Err(RegistreError::Duplicate));
    // Fermer rend la surface à détruire ; l'identifiant ne ressert jamais :
    // une couche restée sur l'ancien ne montrera pas la surface suivante.
    assert_eq!(registre.close(a, 7), Some(a7));
    assert_eq!(registre.resolve(a, 7), None);
    let again = registre.open(a, 7).unwrap();
    assert!(again != a7 && again != b7 && again != a8);
    assert_eq!(registre.owner(a7), None);
}

#[test]
fn a_client_cannot_exhaust_the_surfaces_of_the_others_nor_of_the_system() {
    let mut registre = Registre::new(6, 4);
    let (a, b, c) = (ClientId(1), ClientId(2), ClientId(3));
    // Quatre par client.
    for local in 0..4 {
        registre.open(a, local).unwrap();
    }
    assert_eq!(registre.open(a, 4), Err(RegistreError::Quota));
    // Six pour toutes les applications.
    registre.open(b, 0).unwrap();
    registre.open(b, 1).unwrap();
    assert_eq!(registre.open(c, 0), Err(RegistreError::Full));
    // Le système prend ses identifiants à part, hors de ces comptes.
    let (s0, s1) = (registre.system(), registre.system());
    assert!(s0.is_system() && s1.is_system() && s0 != s1);
    assert_eq!(registre.owner(s0), None);
    // Un client qui part rend tout ce qu'il tenait.
    let mut gone = registre.leave(a);
    gone.sort_by_key(|s| s.0);
    assert_eq!(gone.len(), 4);
    assert!(gone.iter().all(|s| !s.is_system()));
    assert_eq!(registre.resolve(a, 0), None);
    registre.open(c, 0).unwrap();
}

/// L'image en cours est tenue pour rendue : plus rien n'est abîmé.
fn settle(scene: &mut Scene) {
    let _ = scene.frame();
    scene.done();
}
