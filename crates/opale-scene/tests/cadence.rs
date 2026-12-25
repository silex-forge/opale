//! Le planificateur ne recompose que ce qui est abîmé : des passes qui ne
//! se paient pas deux fois, et rien de ce qu'un aplat opaque recouvre.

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

use opale_scene::{Content, Frame, Layer, LayerId, Material, Rect, Scene, Source, SurfaceId};

const W: u32 = 200;
const H: u32 = 120;

fn layer(id: u32, rect: Rect, content: Content) -> Layer {
    Layer {
        id: lid(id),
        rect,
        content,
        opacity: 255,
        system: false,
        material: Material::None,
        shadow: None,
    }
}

/// Une scène au repos : une surface plein écran.
fn desk() -> Scene {
    let mut scene = Scene::new(W, H, 0xFF10_1010);
    scene
        .push(layer(1, Rect::new(0, 0, W, H), Content::Surface(sid(1))))
        .unwrap();
    settle(&mut scene);
    scene
}

fn area(rect: &Rect) -> u64 {
    u64::from(rect.w) * u64::from(rect.h)
}

fn cost(frame: &Frame) -> u64 {
    frame.passes.iter().map(|p| area(&p.clip)).sum()
}

#[test]
fn a_small_change_costs_its_rectangle_and_nothing_else() {
    let mut scene = desk();
    scene.damage(lid(1), Rect::new(40, 30, 16, 16)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, Rect::new(40, 30, 16, 16));
    assert_eq!(cost(&frame), 256);
}

#[test]
fn two_distant_changes_stay_two_small_passes() {
    let mut scene = desk();
    scene.damage(lid(1), Rect::new(0, 0, 10, 10)).unwrap();
    scene.damage(lid(1), Rect::new(180, 100, 10, 10)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 2);
    assert_eq!(
        cost(&frame),
        200,
        "pas leur rectangle englobant (20 900 pixels)"
    );
}

#[test]
fn two_changes_that_overlap_are_paid_once() {
    let mut scene = desk();
    // Deux rectangles de 20 × 10 qui se recouvrent de moitié : leur union
    // (30 × 10 = 300) coûte moins que les deux (400).
    scene.damage(lid(1), Rect::new(10, 10, 20, 10)).unwrap();
    scene.damage(lid(1), Rect::new(20, 10, 20, 10)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, Rect::new(10, 10, 30, 10));

    // Deux rectangles côte à côte : l'union coûte autant, une passe de moins.
    let mut scene = desk();
    scene.damage(lid(1), Rect::new(10, 10, 20, 10)).unwrap();
    scene.damage(lid(1), Rect::new(30, 10, 20, 10)).unwrap();
    assert_eq!(scene.frame().passes.len(), 1);

    // Deux rectangles en croix : leur englobant (30 × 30 = 900) coûterait
    // plus que les deux (2 × 300) ; ils restent deux.
    let mut scene = desk();
    scene.damage(lid(1), Rect::new(10, 20, 30, 10)).unwrap();
    scene.damage(lid(1), Rect::new(20, 10, 10, 30)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 2);
    assert_eq!(cost(&frame), 600);
}

#[test]
fn merging_goes_on_until_nothing_more_is_worth_it() {
    let mut scene = desk();
    // Trois rectangles en chaîne : A et C ne se touchent pas, mais chacun
    // recouvre B.
    scene.damage(lid(1), Rect::new(10, 10, 20, 10)).unwrap();
    scene.damage(lid(1), Rect::new(50, 10, 20, 10)).unwrap();
    scene.damage(lid(1), Rect::new(25, 10, 30, 10)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 1);
    assert_eq!(frame.passes[0].clip, Rect::new(10, 10, 60, 10));
}

#[test]
fn random_damage_is_covered_and_no_two_passes_are_worth_merging() {
    let mut state = 0x0CAD_E4CE_u64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n) as u32
    };
    for round in 0..400 {
        let mut scene = desk();
        let mut asked = Vec::new();
        for _ in 0..=next(12) {
            let (x, y) = (next(u64::from(W)), next(u64::from(H)));
            let rect = Rect::new(x as i32, y as i32, 1 + next(40), 1 + next(40));
            scene.damage(lid(1), rect).unwrap();
            asked.push(rect.intersect(&Rect::new(0, 0, W, H)));
        }
        let frame = scene.frame();
        let clips: Vec<Rect> = frame.passes.iter().map(|p| p.clip).collect();
        for rect in &asked {
            assert!(
                clips.iter().any(|c| c.contains(rect)),
                "tour {round} : {rect:?} oublié"
            );
        }
        for (i, a) in clips.iter().enumerate() {
            for b in &clips[i + 1..] {
                assert!(
                    area(&a.union(b)) > area(a) + area(b),
                    "tour {round} : {a:?} et {b:?} se fondraient sans surcoût"
                );
            }
        }
        // Jamais plus cher que les demandes prises une à une.
        assert!(
            cost(&frame) <= asked.iter().map(area).sum::<u64>(),
            "tour {round}"
        );
    }
}

#[test]
fn what_an_opaque_fill_covers_is_not_drawn() {
    let mut scene = desk();
    scene
        .push(layer(
            2,
            Rect::new(20, 20, 100, 60),
            Content::Fill(0xFF20_4060),
        ))
        .unwrap();
    scene
        .push(layer(
            3,
            Rect::new(30, 30, 20, 20),
            Content::Fill(0x8000_0040),
        ))
        .unwrap();
    settle(&mut scene);
    // Une zone toute sous l'aplat opaque : la surface du dessous n'est pas
    // tirée, ce qui est au-dessus l'est.
    scene.damage(lid(1), Rect::new(30, 30, 10, 10)).unwrap();
    let frame = scene.frame();
    let sources: Vec<Source> = frame.passes[0].draws.iter().map(|d| d.source).collect();
    assert_eq!(
        sources,
        [Source::Fill(0xFF20_4060), Source::Fill(0x8000_0040)]
    );

    // Une zone qui dépasse de l'aplat : tout est tiré.
    settle(&mut scene);
    scene.damage(lid(1), Rect::new(10, 30, 30, 10)).unwrap();
    assert_eq!(scene.frame().passes[0].draws.len(), 3);
}

#[test]
fn a_fill_that_lets_something_through_hides_nothing() {
    for (color, opacity) in [(0xFE20_4060, 255), (0xFF20_4060, 254)] {
        let mut scene = desk();
        let mut fill = layer(2, Rect::new(20, 20, 100, 60), Content::Fill(color));
        fill.opacity = opacity;
        scene.push(fill).unwrap();
        settle(&mut scene);
        scene.damage(lid(1), Rect::new(30, 30, 10, 10)).unwrap();
        assert_eq!(
            scene.frame().passes[0].draws.len(),
            2,
            "{color:#x} à {opacity}"
        );
    }
    // Une surface n'est jamais tenue pour opaque : la scène ignore ses pixels.
    let mut scene = desk();
    scene
        .push(layer(
            2,
            Rect::new(20, 20, 100, 60),
            Content::Surface(sid(2)),
        ))
        .unwrap();
    settle(&mut scene);
    scene.damage(lid(1), Rect::new(30, 30, 10, 10)).unwrap();
    assert_eq!(scene.frame().passes[0].draws.len(), 2);
}

#[test]
fn an_opaque_glass_hides_what_is_under_it_and_blurs_nothing() {
    let mut scene = desk();
    let mut glass = layer(2, Rect::new(20, 20, 100, 60), Content::Fill(0xFF20_4060));
    glass.material = Material::Blur;
    scene.push(glass).unwrap();
    settle(&mut scene);
    scene.damage(lid(1), Rect::new(30, 30, 10, 10)).unwrap();
    let frame = scene.frame();
    // Le verre touché est entier dans la passe ; son flou ne se verrait pas.
    assert_eq!(frame.passes[0].clip, Rect::new(20, 20, 100, 60));
    let sources: Vec<Source> = frame.passes[0].draws.iter().map(|d| d.source).collect();
    assert_eq!(sources, [Source::Fill(0xFF20_4060)]);
}

#[test]
fn of_two_opaque_fills_only_the_upper_one_is_drawn() {
    let mut scene = desk();
    for (id, color) in [(2, 0xFF20_4060), (3, 0xFF60_4020)] {
        scene
            .push(layer(id, Rect::new(20, 20, 100, 60), Content::Fill(color)))
            .unwrap();
    }
    settle(&mut scene);
    scene.damage(lid(1), Rect::new(30, 30, 10, 10)).unwrap();
    let sources: Vec<Source> = scene.frame().passes[0]
        .draws
        .iter()
        .map(|d| d.source)
        .collect();
    assert_eq!(sources, [Source::Fill(0xFF60_4020)]);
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

/// La couche `n` : du client d'essai 0.
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    lid_of(0, n)
}
