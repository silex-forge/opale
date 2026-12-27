//! Un client hostile d'une surface partagée, pour `silex/essais/partage.py` :
//! chaque demande de travers est refusée sans finir la séance, rien de ce qu'il
//! écrit au mauvais moment ne reste dans les images suivantes, et il survit à la
//! mort du moteur pendant qu'il peint.

use alloc::vec::Vec;

use opale_memoire::Refus;
use opale_scene::Rect;
use opale_silex::delai::Delai;
use opale_silex::image::{self, pair, zone};
use quartz_rt::{Buffer, Line, Say, say};
use quartz_wire::Words;

use crate::mesure::{Durees, OWNER, SHARED, frame, montrer, request, share};
use crate::partage::Peinte;
use crate::{CALL_NS, FRAME_NS, ask, fail, now};

const OK: Option<Words> = Some([image::STATUS_OK, 0, 0, 0]);
/// Zones dites d'une traite : trois fois ce qui peut attendre.
const RAFALE: usize = 192;
/// Partages d'affilée : assez pour épuiser deux fois la fenêtre si une seule
/// plage n'était pas rendue.
const TOURS: u32 = 48;
/// La couleur de l'image que juge le banc.
const PROPRE: u32 = 0xFF18_7A3C;

/// Ce motif, et la séance tient.
fn refused(buffer: &mut Buffer, words: Words, motif: u64) {
    if ask(buffer, words, None, CALL_NS) != Some([image::STATUS_BAD_REQUEST, motif, 0, 0]) {
        Line::new()
            .text(b"presente: odd answer to ")
            .decimal(words[0])
            .text(b"\n")
            .say();
        fail(b"a hostile request was not refused as it should");
    }
}

/// Dit cette zone repeinte.
fn damage(buffer: &mut Buffer, tampon: u32, zone: Rect) -> Option<Words> {
    let words = Peinte::said(SHARED, tampon, zone)?;
    ask(buffer, words, None, CALL_NS)
}

fn paint(held: &Peinte, tampon: u32, whole: Rect, pixels: &[u32]) {
    if held.paint(tampon, whole, pixels, whole.w).is_err() {
        fail(b"shared surface not painted");
    }
}

/// Tout, puis garde l'écran : ne rend pas la main.
pub fn play(
    buffer: &mut Buffer,
    (mut held, mut pixels): (Peinte, Vec<u32>),
    mut last: u32,
    (width, height): (u32, u32),
) -> ! {
    let whole = Rect::new(0, 0, width, height);
    let area = zone(whole).unwrap_or(0);
    let number = u64::from(SHARED);
    let other = SHARED.saturating_add(1);

    // Ce qui ne se fait pas : une surface protégée partagée, deux partages, une
    // copie, un tampon ou une zone hors de la surface.
    let kept = [
        image::OP_SURFACE,
        pair(other, OWNER),
        pair(64, 64),
        image::PROTEGEE,
    ];
    request(buffer, kept, None);
    let stride = pair(SHARED, width.saturating_mul(4));
    let outside = area.wrapping_add(1 << 48);
    for (words, motif) in [
        (
            [image::OP_SHARE, u64::from(other), 0, 0],
            image::MOTIF_PROTEGEE,
        ),
        // Protégée, elle ne se refait pas ordinaire sous le même numéro.
        (
            [image::OP_SURFACE, pair(other, OWNER), pair(64, 64), 0],
            image::MOTIF_NUMERO,
        ),
        ([image::OP_SHARE, number, 0, 0], image::MOTIF_PARTAGE),
        ([image::OP_UPDATE, stride, area, 0], image::MOTIF_PARTAGE),
        (
            [image::OP_DAMAGE, pair(SHARED, 2), area, 0],
            image::MOTIF_TAILLE,
        ),
        ([image::OP_DAMAGE, number, u64::MAX, 0], image::MOTIF_TAILLE),
        ([image::OP_DAMAGE, number, outside, 0], image::MOTIF_TAILLE),
        ([image::OP_DAMAGE, number, 0, 0], image::MOTIF_TAILLE),
        (
            [image::OP_DAMAGE, u64::from(other), area, 0],
            image::MOTIF_PARTAGE,
        ),
        (
            [image::OP_UNSHARE, u64::from(other), 0, 0],
            image::MOTIF_PARTAGE,
        ),
    ] {
        refused(buffer, words, motif);
    }
    say(b"presente: hostile requests refused, session kept\n");

    if held.confide(buffer) {
        fail(b"the shared memory was handed on");
    }
    say(b"presente: shared memory cannot be handed on\n");

    // Une rafale : 64 zones attendent, le reste est refusé, l'image suivante
    // les prend toutes.
    paint(&held, 0, whole, &pixels);
    let mut taken = 0_usize;
    for _ in 0..RAFALE {
        match damage(buffer, 0, whole) {
            OK => taken = taken.saturating_add(1),
            Some([image::STATUS_BAD_REQUEST, image::MOTIF_PLACES, 0, 0]) => {}
            _ => fail(b"odd answer in a burst of zones"),
        }
    }
    if taken != opale_silex::confiee::ABIMES {
        fail(b"zones not bounded");
    }
    last = frame(buffer, last, (&mut Durees::new(), &mut Durees::new()));
    if damage(buffer, 1, whole) != OK {
        fail(b"no zone taken after a burst");
    }
    say(b"presente: burst of zones bounded, then drawn\n");

    // Écrire dans le tampon que la carte est en train de lire : l'image en
    // cours peut mêler, à ses seuls dépens.
    let drawing = [image::OP_DRAW, u64::from(last), 0, 0];
    if ask(buffer, drawing, None, CALL_NS) != Some([image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"image refused");
    }
    for rank in 0..6_u32 {
        pixels.fill(0xFFFF_0000_u32.wrapping_add(rank.wrapping_mul(0x2A)));
        paint(&held, 1, whole, &pixels);
    }
    let Some([image::STATUS_OK, name, changed, _]) =
        ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS)
    else {
        fail(b"image lost to a write during the copy")
    };
    let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
    montrer(buffer, half(name), changed);
    last = half(name >> 32);
    // La suivante, peinte dans les règles, ne garde rien de ce mélange.
    pixels.fill(PROPRE);
    paint(&held, 0, whole, &pixels);
    if damage(buffer, 0, whole) != OK {
        fail(b"zone refused after a write during the copy");
    }
    last = frame(buffer, last, (&mut Durees::new(), &mut Durees::new()));
    say(b"presente: written during the copy, next image shown\n");
    // Le temps que le banc la capture.
    let _ = quartz_rt::pause(15_000_000_000);

    // Rendre, écrire, reprendre, sans relâche.
    for _ in 0..TOURS {
        request(buffer, [image::OP_UNSHARE, number, 0, 0], None);
        if held.paint(0, whole, &pixels, width) != Err(Refus::Reprise) {
            fail(b"buffers given back were painted");
        }
        drop(held);
        let Some(again) = share(buffer, SHARED, (width, height)) else {
            fail(b"buffers not given again")
        };
        held = again;
        paint(&held, 1, whole, &pixels);
    }
    say(b"presente: buffers given back, written, asked again, in a loop\n");

    // Autant de surfaces qu'on veut, seize partagées ; leur poignée n'est même
    // pas prise.
    let mut shared = 1_u32;
    for number in 10..30_u32 {
        let words = [image::OP_SURFACE, pair(number, OWNER), pair(64, 64), 0];
        request(buffer, words, None);
        let words = [image::OP_SHARE, u64::from(number), 0, 0];
        if shared < 16 {
            request(buffer, words, None);
            shared = shared.saturating_add(1);
        } else {
            refused(buffer, words, image::MOTIF_PLACES);
        }
    }
    for number in 10..30_u64 {
        request(buffer, [image::OP_FORGET, number, 0, 0], None);
    }
    say(b"presente: shares bounded, handles left untaken\n");

    // Le moteur meurt pendant qu'on peint.
    if damage(buffer, 0, whole) != OK {
        fail(b"painted zone refused by opaled");
    }
    refused(buffer, [u64::MAX, 0, 0, 0], 0);
    let _ = last;
    let mut end = Delai::new(now(), CALL_NS);
    let mut paints = 0_u64;
    while held.paint(0, whole, &pixels, width).is_ok() {
        paints = paints.saturating_add(1);
        if end.passe(now()) {
            fail(b"the memory of a dead renderer is still here");
        }
    }
    Line::new()
        .text(b"presente: renderer died, memory taken back after ")
        .decimal(paints)
        .text(b" paints, survived\n")
        .say();
    loop {
        let _ = quartz_rt::pause(1_000_000_000);
    }
}
