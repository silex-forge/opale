//! Lecture et écriture aux bords d'une fenêtre, et effacement des blocs
//! rendus. À jouer aussi sous Miri.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;

use opale_memoire::{Effacant, Fenetre};

/// Une mémoire de tant d'octets, alignée sur huit.
fn memoire(len: usize) -> (Vec<u64>, Fenetre) {
    assert!(len.is_multiple_of(8));
    let mut words = vec![0_u64; len / 8];
    // SAFETY: le `Vec` est rendu avec la fenêtre, et n'est lu que par elle.
    let fenetre = unsafe { Fenetre::new(words.as_mut_ptr().cast(), len) };
    (words, fenetre)
}

#[test]
fn every_offset_and_length_near_both_ends_reads_exactly() {
    let len = 64;
    let (_words, fenetre) = memoire(len);
    let bytes: Vec<u8> = (1..=64).collect();
    fenetre.write(0, &bytes).unwrap();
    for offset in 0..=len + 1 {
        for count in 0..=len + 1 {
            let mut out = vec![0xAA_u8; count];
            let read = fenetre.read(offset, &mut out);
            if offset + count <= len {
                assert_eq!(read, Some(()));
                assert_eq!(out, bytes[offset..offset + count]);
            } else {
                assert_eq!(read, None);
                assert!(out.iter().all(|b| *b == 0xAA), "rien n'est écrit");
            }
        }
    }
    let mut out = [0; 4];
    assert_eq!(fenetre.read(usize::MAX - 2, &mut out), None);
    assert_eq!(fenetre.read(usize::MAX, &mut []), None);
}

#[test]
fn a_write_stays_inside() {
    let (_words, fenetre) = memoire(16);
    assert_eq!(fenetre.write(13, &[7; 4]), None);
    assert_eq!(fenetre.write(usize::MAX, &[7; 4]), None);
    fenetre.write(13, &[7; 3]).unwrap();
    let mut out = [0; 16];
    fenetre.read(0, &mut out).unwrap();
    assert_eq!(out[..13], [0; 13]);
    assert_eq!(out[13..], [7; 3]);
}

/// L'écriture directe en mémoire : mêmes octets qu'une écriture ordinaire, à
/// tout décalage et toute longueur, et rien à côté.
#[test]
fn a_direct_write_is_the_same_bytes_and_nothing_else() {
    let len = 64;
    let bytes: Vec<u8> = (1..=64).collect();
    for offset in 0..=len + 1 {
        for count in 0..=len + 1 {
            let (_words, fenetre) = memoire(len);
            fenetre.write(0, &[0xAA; 64]).unwrap();
            let part = bytes.get(..count).unwrap_or(&[7; 65]);
            let done = fenetre.verser(offset, part);
            let mut out = [0; 64];
            fenetre.read(0, &mut out).unwrap();
            let mut wanted = [0xAA; 64];
            if offset + count <= len {
                assert_eq!(done, Some(()));
                wanted[offset..offset + count].copy_from_slice(part);
            } else {
                assert_eq!(done, None);
            }
            assert_eq!(out, wanted, "{offset}, {count}");
        }
    }
    let (_words, fenetre) = memoire(8);
    assert_eq!(fenetre.verser(usize::MAX, &[1; 2]), None);
}

/// De même quand la fenêtre ne commence pas sur huit octets, et sans rien
/// toucher autour d'elle.
#[test]
fn a_direct_write_from_an_odd_base_stays_inside() {
    let bytes: Vec<u8> = (1..=40).collect();
    for lead in 0..8 {
        for offset in 0..9 {
            for count in 0..=40 - offset {
                let mut words = vec![0xAAAA_AAAA_AAAA_AAAA_u64; 7];
                let base = words.as_mut_ptr().cast::<u8>().wrapping_add(lead);
                // SAFETY: 40 octets depuis `lead < 8`, dans les 56 de `words`,
                // relus seulement après la dernière écriture de la fenêtre.
                let fenetre = unsafe { Fenetre::new(base, 40) };
                fenetre.verser(offset, &bytes[..count]).unwrap();
                assert_eq!(fenetre.verser(offset, &[7; 41]), None);
                let seen: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
                let mut wanted = [0xAA; 56];
                wanted[lead + offset..lead + offset + count].copy_from_slice(&bytes[..count]);
                assert_eq!(seen, wanted, "{lead}, {offset}, {count}");
            }
        }
    }
}

/// Les mots de contrôle : alignés, entiers, chacun à sa place.
#[test]
fn a_control_word_is_aligned_and_alone() {
    let (_words, fenetre) = memoire(16);
    fenetre.poser_mot(8, 0x1122_3344).unwrap();
    assert_eq!(fenetre.mot(8), Some(0x1122_3344));
    assert_eq!((fenetre.mot(4), fenetre.mot(12)), (Some(0), Some(0)));
    let mut out = [0; 4];
    fenetre.read(8, &mut out).unwrap();
    assert_eq!(out, 0x1122_3344_u32.to_le_bytes());
    for offset in [1, 2, 3, 9, 13, 16, usize::MAX - 3] {
        assert_eq!(fenetre.mot(offset), None, "{offset}");
        assert_eq!(fenetre.poser_mot(offset, 7), None, "{offset}");
    }
    assert_eq!((fenetre.mot(0), fenetre.mot(12)), (Some(0), Some(0)));
}

/// Un tas qui garde ce que valait chaque bloc au moment d'être rendu.
#[derive(Default)]
struct Temoin(RefCell<Vec<Vec<u8>>>);

// SAFETY: relayé au tas du système.
unsafe impl GlobalAlloc for Temoin {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: relayé.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: le bloc est encore à nous, et l'essai l'a tout écrit.
        let bytes = unsafe { std::slice::from_raw_parts(block, layout.size()) };
        self.0.borrow_mut().push(bytes.to_vec());
        // SAFETY: relayé.
        unsafe { System.dealloc(block, layout) }
    }
}

#[test]
fn every_block_given_back_is_zeroed() {
    for (size, align) in [(1, 1), (7, 1), (8, 8), (23, 1), (64, 16), (4096, 4096)] {
        let heap = Effacant(Temoin::default());
        let layout = Layout::from_size_align(size, align).unwrap();
        // SAFETY: tailles non nulles ; chaque bloc est écrit puis rendu avec
        // son `layout`.
        unsafe {
            let block = heap.alloc(layout);
            block.write_bytes(0xA5, size);
            // Agrandir rend l'ancien bloc : effacé aussi, une fois copié.
            let grown = heap.realloc(block, layout, size * 2);
            assert_eq!(*grown.add(size - 1), 0xA5);
            grown.write_bytes(0xA5, size * 2);
            heap.dealloc(grown, Layout::from_size_align(size * 2, align).unwrap());
        }
        let given = heap.0.0.borrow();
        assert_eq!(given.len(), 2);
        assert!(given.iter().flatten().all(|b| *b == 0), "{size}, {align}");
    }
}
