//! La preuve du jalon : le rendu sans effet de la carte logicielle, joué
//! image après image à partir des seules zones abîmées, est **identique au
//! pixel** à une composition simple de toute la scène.
//!
//! Les scènes et la composition simple viennent d'`opale-essai` (outil de
//! l'hôte, dépendance d'essai) : le banc joue les mêmes sur la carte réelle.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects
)]

use opale_rendu::{Carte, Counters, FausseCarte, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene};

/// Nombre de scènes, et de pas par scène.
const SCENES: u64 = 300;
const STEPS: u32 = 60;

#[test]
fn the_card_matches_a_simple_composition_to_the_pixel() {
    let mut idle = 0;
    let (mut blurs, mut blurred, mut translucent, mut shadows) = (0, 0, 0, 0);
    for rank in 0..SCENES {
        let (bilan, carte) = opale_essai::play(
            opale_essai::seed(rank),
            STEPS,
            0,
            |w, h| FausseCarte::new(w, h).map_err(|e| format!("{e:?}")),
            |carte| Ok(carte.pixels().to_vec()),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(bilan.worst, 0);
        // Le rendu par zones abîmées ne recompose pas tout l'écran à chaque pas.
        assert!(bilan.drawn <= bilan.full * 2, "scène {rank} : {bilan:?}");
        // Un pas sans changement n'a rien coûté à la carte.
        assert_eq!(
            u64::from(carte.counters().presents),
            u64::from(bilan.steps - bilan.idle)
        );
        idle += bilan.idle;
        blurs += bilan.blurs;
        shadows += bilan.shadows;
        blurred += bilan.blurred;
        translucent += bilan.translucent;
        let _ = carte.size();
    }
    assert!(
        idle > 300,
        "les pas sans changement sont bien joués ({idle})"
    );
    // La campagne joue bien ce qu'elle prétend juger.
    assert!(
        blurs > 2000 && blurred > 500_000 && translucent > 5000 && shadows > 5000,
        "{blurs} flous, {blurred} pixels floutés, {translucent} tirages translucides, {shadows} ombres"
    );
}

#[test]
fn at_rest_nothing_is_rendered() {
    let mut scene = Scene::new(16, 16, 0xFF20_2020);
    let mut carte = FausseCarte::new(16, 16).unwrap();
    let layer = Layer {
        id: lid(1),
        rect: Rect::new(2, 2, 4, 4),
        content: Content::Fill(0x8000_0040),
        opacity: 200,
        system: false,
        material: Material::None,
        shadow: None,
    };
    scene.push(layer).unwrap();
    render(&mut carte, &scene.frame()).unwrap();
    scene.done();
    let after_first = carte.counters();
    assert_eq!(
        after_first,
        Counters {
            passes: 1,
            draws: 1,
            presents: 1
        }
    );
    for _ in 0..100 {
        render(&mut carte, &scene.frame()).unwrap();
    }
    assert_eq!(carte.counters(), after_first);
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
fn sid(n: u32) -> opale_scene::SurfaceId {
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
