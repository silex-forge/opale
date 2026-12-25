//! Le protocole provisoire de la première image : seule une demande
//! exacte, dont la mémoire porte l'image, est servie.
// Code de test : il peut paniquer et calculer sans garde.
#![allow(clippy::unwrap_used, clippy::arithmetic_side_effects)]

use opale_silex::image::{
    LABEL, MAX_SIDE, OP_CLOSE, OP_DRAW, OP_FRAME, OP_OPEN, OP_RESULT, STATUS_BAD_REQUEST, Seance,
    bytes, frame, result, seance,
};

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
        seance(LABEL, [OP_OPEN, 1280, 800, 0], 0),
        Some(Seance::Open(1280, 800))
    );
    assert_eq!(seance(LABEL, [OP_DRAW, 0, 0, 0], 0), Some(Seance::Draw));
    assert_eq!(seance(LABEL, [OP_CLOSE, 0, 0, 0], 0), Some(Seance::Close));
    for op in [OP_OPEN, OP_DRAW, OP_CLOSE] {
        let good = if op == OP_OPEN {
            [op, 1280, 800, 0]
        } else {
            [op, 0, 0, 0]
        };
        assert_eq!(seance(LABEL ^ 1, good, 0), None);
        assert_eq!(seance(LABEL, good, 1), None);
        let [_, a, b, _] = good;
        assert_eq!(seance(LABEL, [op, a, b, 1], 0), None);
    }
    for size in [
        (0, 800),
        (1280, 0),
        (4097, 1),
        (1, 4097),
        (1 << 32 | 16, 16),
    ] {
        assert_eq!(seance(LABEL, [OP_OPEN, size.0, size.1, 0], 0), None);
    }
    assert_eq!(seance(LABEL, [OP_DRAW, 1, 0, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_CLOSE, 0, 1, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_FRAME, 1280, 800, 0], 0), None);
    assert_eq!(seance(LABEL, [OP_RESULT, 0, 0, 0], 0), None);
}
