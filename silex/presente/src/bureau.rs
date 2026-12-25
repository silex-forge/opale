//! Pour le scénario `gpu-opale-bureau` : les images du bureau d'essai,
//! rendues par `opaled` dans des sorties de la carte et montrées sans
//! qu'un pixel passe par le processeur, chacune assez longtemps pour être capturée. Jamais livré.

use opale_silex::image;
use quartz_rt::{Buffer, Line, Say, ScreenLink, say};
use quartz_wire::{Words, gpu};

use crate::{CALL_NS, FRAME_NS, GPU, ask, fail};

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[used]
static TEST_BUILD: [u8; 41] = *b"QUARTZ-TEST-BUILD: presente essai-bureau\n";

/// Ce que l'écran montre avant et après la séance, et chaque image.
const HOLD_NS: u64 = 8_000_000_000;

const DRAW: Words = [image::OP_DRAW, 0, 0, 0];

/// Une demande à `opaled` et son issue ; l'état doit être bon.
fn request(buffer: &mut Buffer, words: Words) -> Words {
    let taken = ask(buffer, words, None, CALL_NS);
    if taken != Some([image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"request refused by opaled");
    }
    match ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS) {
        Some(outcome @ [image::STATUS_OK, ..]) => outcome,
        _ => fail(b"outcome refused by opaled"),
    }
}

pub fn play(buffer: &mut Buffer, width: u32, height: u32) {
    let _ = quartz_rt::pause(HOLD_NS);
    let size = [u64::from(width), u64::from(height)];
    let open = [image::OP_OPEN, size[0], size[1], 0];
    let [_, images, ..] = request(buffer, open);
    for rank in 0..images {
        show(buffer, rank);
    }
    // Le moteur écrit dans ses deux sorties, dont celle de l'image à
    // l'écran, et personne ne présente : l'écran ne doit pas changer.
    for _ in 0..2 {
        request(buffer, DRAW);
    }
    say(b"presente: two more images drawn, none presented\n");
    let _ = quartz_rt::pause(HOLD_NS);
    request(buffer, [image::OP_CLOSE, 0, 0, 0]);
    say(b"presente: desk closed\n");
    let _ = quartz_rt::pause(HOLD_NS);
    // Une seconde séance, dont le moteur meurt à la fermeture
    // (`opaled` construit avec `essai-bureau`) sans rien rendre.
    request(buffer, open);
    show(buffer, images);
    let _ = ask(buffer, [image::OP_CLOSE, 0, 0, 0], None, CALL_NS);
    say(b"presente: desk left by its renderer\n");
}

/// Demande l'image suivante, et la fait montrer.
fn show(buffer: &mut Buffer, rank: u64) {
    let [_, resource, zone, micros] = request(buffer, DRAW);
    let Ok(resource) = u32::try_from(resource) else {
        fail(b"resource out of range")
    };
    let mut link = ScreenLink {
        endpoint: GPU,
        buffer: &mut *buffer,
        timeout: Some(CALL_NS),
    };
    let zones = gpu::unpack_rect(zone);
    let Ok(shown) = gpu::show_blob(&mut link, resource, zones.as_slice()) else {
        fail(b"output not shown")
    };
    Line::new()
        .text(b"presente: desk image ")
        .decimal(rank)
        .text(b" shown from resource ")
        .decimal(u64::from(resource))
        .text(b", ")
        .decimal(shown.pixels)
        .text(b" pixels changed, rendered in ")
        .decimal(micros)
        .text(b" us\n")
        .say();
    let _ = quartz_rt::pause(HOLD_NS);
}
