//! Ce que le planificateur et la carte de référence garantissent quand tout
//! ne va pas bien : une couche du système ne laisse rien voir à travers
//! elle, une carte qui échoue ne fait rien perdre, la mémoire de carte est
//! comptée.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

use opale_rendu::{Carte, CarteError, FausseCarte, MAX_SIDE, RenduError, Tirage, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

const RED: u32 = 0xFFFF_0000;

fn scene_with_a_system_layer(rect: Rect) -> Scene {
    let mut scene = Scene::new(16, 16, 0xFF00_0000);
    let app = Layer {
        id: lid(1),
        rect: Rect::new(0, 0, 16, 16),
        content: Content::Fill(RED),
        opacity: 255,
        system: false,
        material: Material::None,
        shadow: None,
    };
    let system = Layer {
        id: LayerId::system(2),
        rect,
        content: Content::Surface(SurfaceId::system(7)),
        opacity: 255,
        system: true,
        material: Material::None,
        shadow: None,
    };
    scene.push(app).unwrap();
    scene.push(system).unwrap();
    scene
}

/// Rouge visible dans le rectangle ?
fn red_inside(carte: &FausseCarte, rect: Rect) -> usize {
    let mut seen = 0;
    for y in rect.y..rect.y + rect.h as i32 {
        for x in rect.x..rect.x + rect.w as i32 {
            let pixel = carte.pixels()[(y * 16 + x) as usize];
            seen += usize::from(pixel >> 16 & 0xFF != 0 || pixel >> 24 != 0xFF);
        }
    }
    seen
}

#[test]
fn nothing_shows_through_a_system_layer() {
    let rect = Rect::new(4, 4, 8, 8);
    // Une surface du système dont des pixels sont transparents ou
    // translucides (coins, surface pas encore peinte).
    let mut pixels = vec![0x0000_0000u32; 64];
    pixels[9] = 0x8000_4000;
    pixels[10] = 0xFF00_FF00;
    let mut carte = FausseCarte::new(16, 16).unwrap();
    carte.upload(SurfaceId::system(7), 8, 8, &pixels).unwrap();
    let mut scene = scene_with_a_system_layer(rect);
    render(&mut carte, &scene.frame()).unwrap();
    assert_eq!(
        red_inside(&carte, rect),
        0,
        "une application se voit à travers le système"
    );
    // Ses pixels sont tirés tels quels, alpha forcé.
    assert_eq!(carte.pixels()[5 * 16 + 5], 0xFF00_4000);
    assert_eq!(carte.pixels()[5 * 16 + 6], 0xFF00_FF00);
    assert_eq!(carte.pixels()[4 * 16 + 4], 0xFF00_0000);
    // Hors de la couche, l'application se voit.
    assert_eq!(carte.pixels()[0], RED);
    scene.done();
}

#[test]
fn a_system_layer_hides_what_is_behind_even_without_its_pixels() {
    let rect = Rect::new(4, 4, 8, 8);
    // Surface plus petite que la couche, puis surface que la carte n'a pas.
    for surface in [Some((3u32, 2u32)), None] {
        let mut carte = FausseCarte::new(16, 16).unwrap();
        if let Some((w, h)) = surface {
            carte
                .upload(
                    SurfaceId::system(7),
                    w,
                    h,
                    &vec![0xFF00_00FF; (w * h) as usize],
                )
                .unwrap();
        }
        let scene = scene_with_a_system_layer(rect);
        render(&mut carte, &scene.frame()).unwrap();
        assert_eq!(red_inside(&carte, rect), 0, "surface {surface:?}");
        assert_eq!(
            carte.pixels()[11 * 16 + 11],
            0xFF00_0000,
            "noir opaque là où le système n'a rien donné"
        );
    }
}

/// Une carte qui échoue à son n-ième appel de rendu.
struct Fragile {
    inner: FausseCarte,
    calls: u32,
    fail_at: u32,
    abandoned: u32,
}

impl Fragile {
    fn tick(&mut self) -> Result<(), CarteError> {
        self.calls += 1;
        if self.calls == self.fail_at {
            Err(CarteError::Device)
        } else {
            Ok(())
        }
    }
}

impl Carte for Fragile {
    fn size(&self) -> (u32, u32) {
        self.inner.size()
    }
    fn upload(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: &[u32],
    ) -> Result<(), CarteError> {
        self.inner.upload(id, width, height, pixels)
    }
    fn update(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Result<(), CarteError> {
        self.inner.update(id, rect, pixels)
    }
    fn blank(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<(), CarteError> {
        self.inner.blank(id, width, height)
    }
    fn wipe(&mut self) -> Result<(), CarteError> {
        self.inner.wipe()
    }
    fn forget(&mut self, id: SurfaceId) {
        self.inner.forget(id);
    }
    fn surface(&self, id: SurfaceId) -> Option<(u32, u32)> {
        self.inner.surface(id)
    }
    fn begin(&mut self, clip: Rect, clear: u32) -> Result<(), CarteError> {
        self.tick()?;
        self.inner.begin(clip, clear)
    }
    fn draw(&mut self, tirage: &Tirage) -> Result<(), CarteError> {
        self.tick()?;
        self.inner.draw(tirage)
    }
    fn end(&mut self) -> Result<(), CarteError> {
        self.tick()?;
        self.inner.end()
    }
    fn present(&mut self) -> Result<(), CarteError> {
        self.tick()?;
        self.inner.present()
    }
    fn abandon(&mut self) {
        self.abandoned += 1;
        self.inner.abandon();
    }
}

/// Une scène de trois couches, puis un changement qui abîme deux zones.
fn busy_scene(carte: &mut impl Carte) -> Scene {
    let mut scene = Scene::new(24, 24, 0xFF20_2020);
    carte.upload(sid(1), 10, 10, &[0x8040_2010; 100]).unwrap();
    let layers = [
        Layer {
            id: lid(1),
            rect: Rect::new(1, 1, 12, 12),
            content: Content::Fill(0xC080_4020),
            opacity: 200,
            system: false,
            material: Material::None,
            shadow: None,
        },
        Layer {
            id: lid(2),
            rect: Rect::new(6, 6, 10, 10),
            content: Content::Surface(sid(1)),
            opacity: 255,
            system: false,
            material: Material::None,
            shadow: None,
        },
        Layer {
            id: lid(3),
            rect: Rect::new(14, 2, 8, 20),
            content: Content::Fill(0xFF00_8000),
            opacity: 90,
            system: false,
            material: Material::None,
            shadow: None,
        },
    ];
    for layer in layers {
        scene.push(layer).unwrap();
    }
    scene
}

fn change(scene: &mut Scene) {
    scene.set_rect(lid(2), Rect::new(9, 12, 10, 10)).unwrap();
    scene.set_opacity(lid(3), 180).unwrap();
}

#[test]
fn a_failing_card_loses_nothing() {
    // Le témoin : la même histoire, sans panne.
    let mut witness = FausseCarte::new(24, 24).unwrap();
    let mut scene = busy_scene(&mut witness);
    render(&mut witness, &scene.frame()).unwrap();
    scene.done();
    change(&mut scene);
    render(&mut witness, &scene.frame()).unwrap();

    let mut failures = 0;
    for fail_at in 1..64 {
        let mut carte = Fragile {
            inner: FausseCarte::new(24, 24).unwrap(),
            calls: 0,
            fail_at: u32::MAX,
            abandoned: 0,
        };
        let mut scene = busy_scene(&mut carte);
        render(&mut carte, &scene.frame()).unwrap();
        scene.done();
        change(&mut scene);
        // La panne tombe pendant la seconde image.
        carte.calls = 0;
        carte.fail_at = fail_at;
        match render(&mut carte, &scene.frame()) {
            Ok(_) => {
                assert_eq!(carte.abandoned, 0);
                scene.done();
            }
            Err(error) => {
                failures += 1;
                assert_eq!(
                    error,
                    RenduError::Carte(CarteError::Device),
                    "panne à l'appel {fail_at}"
                );
                assert_eq!(
                    carte.abandoned, 1,
                    "panne à l'appel {fail_at} : la carte n'a pas été prévenue"
                );
                // La scène n'a rien oublié : l'image suivante refait les
                // mêmes zones, et la carte la prend (aucune passe restée
                // ouverte).
                assert!(scene.is_damaged());
                carte.fail_at = u32::MAX;
                render(&mut carte, &scene.frame()).unwrap_or_else(|e| {
                    panic!("panne à l'appel {fail_at} : reprise refusée ({e:?})")
                });
                scene.done();
            }
        }
        assert!(
            carte.inner.pixels() == witness.pixels(),
            "panne à l'appel {fail_at} : l'écran diffère du témoin"
        );
    }
    // Les trois zones abîmées se fondent en une passe : ouverture, trois
    // tirages, fermeture, présentation — chacun de ces appels a échoué.
    assert!(
        failures >= 6,
        "{failures} pannes seulement : l'essai ne couvre pas l'image"
    );
}

#[test]
fn card_memory_is_counted_and_bounded() {
    // Écran de 16 × 16 (1 024 octets), budget de 4 096 octets.
    let mut carte = FausseCarte::with_budget(16, 16, 4096).unwrap();
    // Sans part du système ici : c'est le budget seul qui est jugé.
    carte.set_system_reserve(0);
    assert_eq!(carte.used(), 1024);
    carte.upload(sid(1), 16, 16, &[0; 256]).unwrap();
    carte.upload(sid(2), 16, 16, &[0; 256]).unwrap();
    assert_eq!(carte.used(), 3072);
    // Il reste 1 024 octets : une surface de 2 048 est refusée, et rien ne
    // change.
    assert_eq!(
        carte.upload(sid(3), 32, 16, &[0; 512]),
        Err(CarteError::Budget)
    );
    assert_eq!((carte.used(), carte.surface(sid(3))), (3072, None));
    // Remplacer une surface rend d'abord ce qu'elle tenait.
    carte.upload(sid(2), 32, 16, &[0; 512]).unwrap();
    assert_eq!(carte.used(), 4096);
    assert_eq!(
        carte.upload(sid(1), 16, 17, &[0; 272]),
        Err(CarteError::Budget)
    );
    assert_eq!(
        carte.surface(sid(1)),
        Some((16, 16)),
        "un remplacement refusé garde l'ancienne surface"
    );
    carte.forget(sid(2));
    assert_eq!(carte.used(), 2048);
    // Un écran qui ne tient pas dans le budget n'ouvre pas de carte.
    assert_eq!(
        FausseCarte::with_budget(64, 64, 4096).err(),
        Some(CarteError::Budget)
    );
    // Le budget par défaut refuse ce qu'une machine ne peut pas donner, au
    // lieu de tenter l'allocation : le plus grand écran admis par côté.
    assert_eq!(
        FausseCarte::new(MAX_SIDE, MAX_SIDE).err(),
        Some(CarteError::Budget)
    );
    assert_eq!(MAX_SIDE, 16_384);
}

#[test]
fn a_part_of_a_surface_can_be_replaced() {
    let mut carte = FausseCarte::new(8, 8).unwrap();
    let mut pixels: Vec<u32> = (0..64).map(|i| 0xFF00_0000 | i).collect();
    carte.upload(sid(1), 8, 8, &pixels).unwrap();
    // Une zone de 3 × 2 en (2, 5).
    let part = [
        0xFFAA_0001,
        0xFFAA_0002,
        0xFFAA_0003,
        0xFFAA_0004,
        0xFFAA_0005,
        0xFFAA_0006,
    ];
    carte.update(sid(1), Rect::new(2, 5, 3, 2), &part).unwrap();
    for (i, value) in part.iter().enumerate() {
        pixels[(5 + i / 3) * 8 + 2 + i % 3] = *value;
    }
    let draw = Tirage::Couche {
        dst: Rect::new(0, 0, 8, 8),
        surface: sid(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    carte.begin(Rect::new(0, 0, 8, 8), 0xFF00_0000).unwrap();
    carte.draw(&draw).unwrap();
    carte.end().unwrap();
    assert_eq!(carte.pixels(), pixels.as_slice());
    // Hors de la surface, vide, mal compté, surface inconnue : refusé.
    assert_eq!(
        carte.update(sid(1), Rect::new(6, 0, 3, 1), &[0; 3]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(-1, 0, 2, 1), &[0; 2]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(0, 0, 0, 1), &[]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(0, 0, 2, 2), &[0; 3]),
        Err(CarteError::Size)
    );
    assert_eq!(
        carte.update(sid(9), Rect::new(0, 0, 1, 1), &[0]),
        Err(CarteError::UnknownSurface)
    );
}

#[test]
fn applications_cannot_exhaust_the_share_of_the_system() {
    use opale_rendu::{MAX_SURFACES, SYSTEM_SURFACES};
    // Écran de 16 × 16 (1 024 octets), budget de 8 192, dont 2 048 gardés
    // aux surfaces du système.
    let mut carte = FausseCarte::with_budget(16, 16, 8192).unwrap();
    carte.set_system_reserve(2048);
    // Les applications remplissent tout ce qu'elles peuvent : 5 120 octets.
    for id in 1..=5 {
        carte.upload(sid(id), 16, 16, &[0; 256]).unwrap();
    }
    assert_eq!(
        carte.upload(sid(6), 1, 1, &[0]),
        Err(CarteError::Budget),
        "la part du système n'est pas aux applications"
    );
    // Le système téléverse encore l'image de son invite.
    carte
        .upload(SurfaceId::system(0), 16, 16, &[0; 256])
        .unwrap();
    carte
        .upload(SurfaceId::system(1), 16, 16, &[0; 256])
        .unwrap();
    assert_eq!(carte.used(), 8192);
    // Sa part dépensée, il n'a pas plus que le budget.
    assert_eq!(
        carte.upload(SurfaceId::system(2), 1, 1, &[0]),
        Err(CarteError::Budget)
    );
    // Une application qui rend une surface ne reprend que sa part : la
    // réserve, elle, se reconstitue quand le système rend la sienne.
    carte.forget(SurfaceId::system(1));
    assert_eq!(
        carte.upload(sid(6), 16, 16, &[0; 256]),
        Err(CarteError::Budget)
    );
    carte.forget(sid(5));
    carte.upload(sid(6), 16, 16, &[0; 256]).unwrap();
    // Remplacer une surface d'application par plus grand n'entame pas la
    // réserve non plus.
    assert_eq!(
        carte.upload(sid(6), 16, 17, &[0; 272]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.surface(sid(6)), Some((16, 16)));

    // Le système redessine son image : ce qu'il tient de sa réserve ne
    // grossit pas, et ce qu'il n'en a pas dépensé reste gardé.
    carte
        .upload(SurfaceId::system(0), 16, 16, &[1; 256])
        .unwrap();
    carte
        .upload(SurfaceId::system(0), 16, 16, &[2; 256])
        .unwrap();
    assert_eq!(carte.upload(sid(7), 1, 1, &[0]), Err(CarteError::Budget));
    carte
        .upload(SurfaceId::system(1), 16, 16, &[0; 256])
        .unwrap();

    // Le nombre : les applications n'occupent pas les places du système.
    let mut carte = FausseCarte::new(4, 4).unwrap();
    let apps = u32::try_from(MAX_SURFACES - SYSTEM_SURFACES).unwrap();
    for id in 0..apps {
        carte.upload(sid(id), 1, 1, &[0]).unwrap();
    }
    assert_eq!(
        carte.upload(sid(apps), 1, 1, &[0]),
        Err(CarteError::TooManySurfaces)
    );
    for rank in 0..u32::try_from(SYSTEM_SURFACES).unwrap() {
        carte.upload(SurfaceId::system(rank), 1, 1, &[0]).unwrap();
    }
    assert_eq!(
        carte.upload(SurfaceId::system(99), 1, 1, &[0]),
        Err(CarteError::TooManySurfaces)
    );
    // Remplacer reste permis, carte pleine.
    carte.upload(sid(3), 2, 2, &[0; 4]).unwrap();
    carte.upload(SurfaceId::system(3), 2, 2, &[0; 4]).unwrap();
}

#[test]
fn the_share_of_the_system_exists_without_being_asked_for() {
    // Personne n'appelle `set_system_reserve` : un huitième de ce que
    // l'écran laisse du budget est gardé au système dès l'ouverture.
    let mut carte = FausseCarte::with_budget(16, 16, 1024 + 8 * 1024).unwrap();
    assert_eq!(carte.system_reserve(), 1024);
    for id in 1..=7 {
        carte.upload(sid(id), 16, 16, &[0; 256]).unwrap();
    }
    assert_eq!(carte.upload(sid(8), 1, 1, &[0]), Err(CarteError::Budget));
    carte
        .upload(SurfaceId::system(0), 16, 16, &[0; 256])
        .unwrap();
    // Le budget par défaut aussi a sa part.
    let carte = FausseCarte::new(16, 16).unwrap();
    assert_eq!(
        carte.system_reserve(),
        (opale_rendu::DEFAULT_BUDGET - 1024) / 8
    );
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

/// La couche `n` : du client d'essai 0.
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    lid_of(0, n)
}

/// Une image faite à la main ne passe pas le quota de verres de la scène :
/// neuf flous, dans une passe ou dans plusieurs, sont refusés avant tout
/// appel à la carte ; huit passent.
#[test]
fn a_hand_made_frame_keeps_the_blur_quota() {
    use opale_scene::{Draw, Frame, MAX_BLURS, Pass, Source};
    let clip = Rect::new(0, 0, 16, 16);
    let pass = |blurs: usize| Pass {
        clip,
        clear: RED,
        draws: vec![
            Draw {
                dst: clip,
                source: Source::Blur,
                system: false,
            };
            blurs
        ],
    };
    let mut carte = FausseCarte::new(16, 16).unwrap();
    for passes in [
        vec![pass(MAX_BLURS + 1)],
        vec![pass(MAX_BLURS), pass(1)],
        vec![pass(1); MAX_BLURS + 1],
    ] {
        let before = carte.pixels().to_vec();
        assert_eq!(
            render(&mut carte, &Frame { passes }),
            Err(RenduError::TooLarge)
        );
        assert_eq!(carte.pixels(), before);
    }
    let passes = vec![pass(MAX_BLURS - 1), pass(1)];
    assert!(render(&mut carte, &Frame { passes }).is_ok());
}
