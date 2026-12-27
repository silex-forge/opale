//! Le protocole provisoire de la première image : seule une demande
//! exacte, dont la mémoire porte l'image, est servie.
// Code de test : il peut paniquer et calculer sans garde.
#![allow(clippy::unwrap_used, clippy::arithmetic_side_effects)]

use opale_silex::image::{
    LABEL, MAX_SIDE, OP_CLOSE, OP_DRAW, OP_FRAME, OP_KEEP, OP_OPEN, OP_RESULT, STATUS_BAD_REQUEST,
    STATUS_OK, Seance, bytes, frame, pair, partagee, remise, result, seance,
};
use opale_silex::remises::Issue;

const BAD: Result<(u32, u32), u64> = Err(STATUS_BAD_REQUEST);

#[test]
fn an_exact_request_with_room_for_the_pixels_is_served() {
    assert_eq!(bytes(1280, 800), 4_096_000);
    assert_eq!(
        frame(LABEL, [OP_FRAME, 1280, 800, 0], 1, 4_096_000),
        Ok((1280, 800))
    );
    // Une mémoire plus grande que l'image convient (des pages entières).
    assert_eq!(frame(LABEL, [OP_FRAME, 1, 1, 0], 1, 4096), Ok((1, 1)));
    let side = u64::from(MAX_SIDE);
    assert_eq!(
        frame(LABEL, [OP_FRAME, side, side, 0], 1, side * side * 4),
        Ok((MAX_SIDE, MAX_SIDE))
    );
}

#[test]
fn anything_else_is_refused() {
    let room = 4_096_000;
    // Une autre étiquette, une autre demande, un mot de trop.
    assert_eq!(frame(LABEL ^ 1, [OP_FRAME, 1280, 800, 0], 1, room), BAD);
    assert_eq!(frame(LABEL, [OP_FRAME + 1, 1280, 800, 0], 1, room), BAD);
    assert_eq!(frame(LABEL, [OP_FRAME, 1280, 800, 1], 1, room), BAD);
    // Pas de mémoire, ou deux poignées.
    assert_eq!(frame(LABEL, [OP_FRAME, 1280, 800, 0], 0, room), BAD);
    assert_eq!(frame(LABEL, [OP_FRAME, 1280, 800, 0], 2, room), BAD);
    // Une image vide ou démesurée.
    let side = u64::from(MAX_SIDE);
    for (width, height) in [
        (0, 800),
        (1280, 0),
        (side + 1, 1),
        (1, side + 1),
        (u64::MAX, 1),
        (1 << 32 | 16, 16),
        (16, 1 << 32 | 16),
    ] {
        assert_eq!(frame(LABEL, [OP_FRAME, width, height, 0], 1, u64::MAX), BAD);
    }
    // Une mémoire trop courte d'un octet, ou qui n'en est pas une.
    assert_eq!(frame(LABEL, [OP_FRAME, 1280, 800, 0], 1, room - 1), BAD);
    assert_eq!(frame(LABEL, [OP_FRAME, 1280, 800, 0], 1, 0), BAD);
}

#[test]
fn the_outcome_is_asked_exactly() {
    assert!(result(LABEL, [OP_RESULT, 0, 0, 0], 0));
    assert!(!result(LABEL ^ 1, [OP_RESULT, 0, 0, 0], 0));
    assert!(!result(LABEL, [OP_FRAME, 0, 0, 0], 0));
    assert!(!result(LABEL, [OP_RESULT, 1, 0, 0], 0));
    assert!(!result(LABEL, [OP_RESULT, 0, 1, 0], 0));
    assert!(!result(LABEL, [OP_RESULT, 0, 0, 1], 0));
    assert!(!result(LABEL, [OP_RESULT, 0, 0, 0], 1));
}

#[test]
fn a_session_is_asked_exactly() {
    assert_eq!(
        seance(LABEL, [OP_OPEN, 1280, 800, 0], 1),
        Some(Seance::Open(1280, 800))
    );
    assert_eq!(
        seance(LABEL, [OP_DRAW, 0, 0, 0], 0),
        Some(Seance::Draw(None))
    );
    // L'image d'avant, montrée ou laissée.
    let last = u64::from(u32::MAX);
    assert_eq!(
        seance(LABEL, [OP_DRAW, 1, 0, 0], 0),
        Some(Seance::Draw(Some((1, Issue::Montree))))
    );
    assert_eq!(
        seance(LABEL, [OP_DRAW, last, 1, 0], 0),
        Some(Seance::Draw(Some((u32::MAX, Issue::Laissee))))
    );
    assert_eq!(seance(LABEL, [OP_CLOSE, 0, 0, 0], 0), Some(Seance::Close));
    assert_eq!(seance(LABEL, [OP_KEEP, 0, 0, 0], 0), Some(Seance::Keep));
    for op in [OP_OPEN, OP_DRAW, OP_CLOSE, OP_KEEP] {
        let good = if op == OP_OPEN {
            [op, 1280, 800, 0]
        } else {
            [op, 0, 0, 0]
        };
        // Seule l'ouverture joint une poignée : le témoin de vie.
        let handles = u8::from(op == OP_OPEN);
        assert!(seance(LABEL, good, handles).is_some());
        assert_eq!(seance(LABEL ^ 1, good, handles), None);
        assert_eq!(seance(LABEL, good, handles ^ 1), None);
        assert_eq!(seance(LABEL, good, 2), None);
        let [_, a, b, _] = good;
        assert_eq!(seance(LABEL, [op, a, b, 1], handles), None);
    }
    for size in [
        (0, 800),
        (1280, 0),
        (4097, 1),
        (1, 4097),
        (1 << 32 | 16, 16),
    ] {
        assert_eq!(seance(LABEL, [OP_OPEN, size.0, size.1, 0], 1), None);
    }
    assert_eq!(seance(LABEL, [OP_DRAW, 0, 1, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_DRAW, 1, 2, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_DRAW, 1 << 32, 0, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_CLOSE, 0, 1, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_KEEP, 0, 0, 1], 0), None);
    assert_eq!(seance(LABEL, [OP_FRAME, 1280, 800, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_RESULT, 0, 0, 0], 0), None);
}

#[test]
fn an_image_is_named_by_its_output_and_its_generation() {
    assert_eq!(remise(0x101, 7), 0x7_0000_0101);
    assert_eq!(remise(u32::MAX, u32::MAX), u64::MAX);
}

/// Un client ne projette que ce que demande sa surface : une issue qui en dit
/// plus, moins ou autre chose est refusée.
#[test]
fn a_client_takes_no_more_than_its_surface_needs() {
    let good = [STATUS_OK, 2 * 4_096_000, pair(5120, 2), 4_096_000];
    // 1270 pixels : 5080 octets, une ligne à un multiple de 64.
    let size = (1270, 800);
    let place = partagee(good, size);
    assert_eq!(place.map(|p| (p.stride, p.step)), Some((5120, 4_096_000)));
    for (at, word) in [
        (0, 1),
        (1, 1 << 30),
        (1, 4_096_000),
        (2, pair(5120, 3)),
        (2, pair(5120, 1)),
        (2, pair(5184, 2)),
        (2, pair(5080, 2)),
        (3, 0),
        (3, 4096),
        (3, u64::MAX),
    ] {
        let mut lie = good;
        lie[at] = word;
        assert_eq!(partagee(lie, size), None, "{lie:?}");
    }
    assert_eq!(partagee(good, (1280, 720)), None);
    assert_eq!(partagee([STATUS_OK, 0, pair(0, 2), 0], (0, 0)), None);
}
