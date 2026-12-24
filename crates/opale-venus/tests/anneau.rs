//! L'anneau éprouvé par propriétés : des suites au hasard de commandes, de
//! lectures honnêtes de l'hôte, de changements d'état et de mensonges, jugées
//! contre un modèle. La graine de chaque campagne est dans le message d'échec.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use opale_venus::ring::{Layout, Ring, RingError, STATUS_ALIVE, STATUS_FATAL, STATUS_IDLE, Shared};

/// Un générateur de hasard déterministe (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Une mémoire partagée d'essai : elle note tout ce que l'anneau y écrit, et
/// peut refuser les écritures.
struct Memory {
    bytes: Vec<u8>,
    /// Chaque écriture de l'anneau : décalage et longueur.
    writes: Vec<(usize, usize)>,
    /// Écritures encore admises avant la panne.
    budget: Option<u32>,
}

impl Memory {
    fn new(layout: &Layout) -> Self {
        Self {
            bytes: vec![0xAA; layout.size],
            writes: Vec::new(),
            budget: None,
        }
    }
    /// L'hôte écrit un mot.
    fn host(&mut self, offset: usize, value: u32) {
        self.bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    fn word(&self, offset: usize) -> u32 {
        u32::from_le_bytes(self.bytes[offset..offset + 4].try_into().unwrap())
    }
}

impl Shared for Memory {
    fn load(&self, offset: usize) -> Option<u32> {
        Some(self.word(offset))
    }
    fn store(&mut self, offset: usize, value: u32) -> Option<()> {
        self.write(offset, &value.to_le_bytes())
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        if let Some(budget) = &mut self.budget {
            *budget = budget.checked_sub(1)?;
        }
        self.bytes
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        self.writes.push((offset, bytes.len()));
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        out.copy_from_slice(self.bytes.get(offset..offset.checked_add(out.len())?)?);
        Some(())
    }
}

const SIZE: u32 = 4096;

fn ring() -> (Ring, Memory, Layout) {
    let layout = Layout::new(SIZE, 4).unwrap();
    let mut memory = Memory::new(&layout);
    let ring = Ring::new(layout, &mut memory).unwrap();
    memory.writes.clear();
    (ring, memory, layout)
}

#[test]
fn a_host_that_gave_up_stays_lost_even_if_it_takes_the_bit_back() {
    let (mut ring, mut memory, layout) = ring();
    ring.submit(&mut memory, &[1; 8]).unwrap();
    memory.host(layout.status, STATUS_FATAL);
    assert_eq!(ring.observe(&memory), Err(RingError::Fatal));
    // L'hôte retire le bit : l'anneau ne ressert pas.
    memory.host(layout.status, 0);
    let before = memory.bytes.clone();
    assert_eq!(ring.observe(&memory), Err(RingError::Fatal));
    assert_eq!(ring.submit(&mut memory, &[2; 8]), Err(RingError::Fatal));
    assert_eq!(
        memory.bytes, before,
        "rien n'est écrit pour un hôte qui a renoncé"
    );
}

#[test]
fn a_handmade_layout_is_refused() {
    let good = Layout::new(SIZE, 4).unwrap();
    let mut memory = Memory::new(&good);
    // Taille qui n'est pas une puissance de deux, mots dans le tampon,
    // tampon qui déborde sur la zone annexe : chaque disposition écrite à la
    // main est refusée, même si elle tient dans la mémoire.
    let bad = [
        Layout {
            buffer_size: 3000,
            ..good
        },
        Layout { head: 200, ..good },
        Layout { tail: 0, ..good },
        Layout {
            status: 196,
            ..good
        },
        Layout {
            buffer: 128,
            ..good
        },
        Layout {
            extra: good.extra - 64,
            ..good
        },
        Layout {
            size: good.size - 1,
            ..good
        },
    ];
    for layout in bad {
        assert_eq!(
            Ring::new(layout, &mut memory).err(),
            Some(RingError::Layout),
            "{layout:?}"
        );
    }
    assert!(Ring::new(good, &mut memory).is_ok());
}

#[test]
fn a_failed_write_loses_the_ring_for_good() {
    // La panne tombe à chaque écriture possible d'une commande qui fait le
    // tour du tampon (deux morceaux, puis `tail`).
    for budget in 0..3 {
        let (mut ring, mut memory, layout) = ring();
        ring.submit(&mut memory, &[1; 2048]).unwrap();
        ring.submit(&mut memory, &[1; 2040]).unwrap();
        memory.host(layout.head, 4088);
        let tail = memory.word(layout.tail);
        memory.budget = Some(budget);
        assert_eq!(
            ring.submit(&mut memory, &[3; 16]),
            Err(RingError::Memory),
            "panne à l'écriture {budget}"
        );
        assert_eq!(memory.word(layout.tail), tail, "`tail` ne bouge pas");
        // La mémoire remarche : l'anneau, lui, ne ressert pas, car son état
        // et celui de la mémoire ne s'accordent peut-être plus.
        memory.budget = None;
        assert_eq!(ring.submit(&mut memory, &[4; 8]), Err(RingError::Memory));
        assert_eq!(ring.observe(&memory), Err(RingError::Memory));
        assert_eq!(memory.word(layout.tail), tail);
    }
}

/// Une campagne : rend le nombre de commandes acceptées.
fn campaign(seed: u64) -> u32 {
    let (mut ring, mut memory, layout) = ring();
    let mut rng = Rng(seed);
    // Le modèle : ce que l'hôte a vraiment lu, ce qui a été écrit, et les
    // commandes en attente (leur `seqno`).
    let (mut head, mut tail) = (0u32, 0u32);
    let mut status = 0u32;
    let mut waiting: Vec<u32> = Vec::new();
    let mut accepted = 0u32;
    let steps = 200 + rng.below(400);
    for step in 0..steps {
        let context = format!("graine {seed:#x}, pas {step}");
        match rng.below(10) {
            // L'hôte lit, honnêtement : n'importe où entre `head` et `tail`.
            0..=2 => {
                head = head.wrapping_add(rng.below(u64::from(tail.wrapping_sub(head)) + 1) as u32);
                memory.host(layout.head, head);
            }
            // L'hôte change d'état (sans renoncer).
            3 => {
                status = [0, STATUS_IDLE, STATUS_ALIVE, STATUS_IDLE | STATUS_ALIVE]
                    [rng.below(4) as usize];
                memory.host(layout.status, status);
            }
            // Une commande.
            _ => {
                let len = (1 + rng.below(u64::from(SIZE) / 8)) as usize * 4;
                let command: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
                let free = SIZE - tail.wrapping_sub(head);
                memory.writes.clear();
                match ring.submit(&mut memory, &command) {
                    Ok(sent) => {
                        assert!(
                            len as u32 <= free,
                            "{context} : commande acceptée sans place"
                        );
                        // Les octets sont dans le tampon, à leur place, tour compris.
                        for (i, byte) in command.iter().enumerate() {
                            let at = (tail.wrapping_add(i as u32) & (SIZE - 1)) as usize;
                            assert_eq!(
                                memory.bytes[layout.buffer + at],
                                *byte,
                                "{context} : octet {i}"
                            );
                        }
                        tail = tail.wrapping_add(len as u32);
                        assert_eq!(sent.seqno, tail, "{context}");
                        assert_eq!(memory.word(layout.tail), tail, "{context}");
                        assert_eq!(sent.notify, status & STATUS_IDLE != 0, "{context}");
                        // Jamais d'écriture hors du tampon, sauf le mot `tail`,
                        // et `tail` est écrit en dernier.
                        let (last, data) = memory.writes.split_last().unwrap();
                        assert_eq!(*last, (layout.tail, 4), "{context}");
                        for (offset, size) in data {
                            assert!(
                                *offset >= layout.buffer && offset + size <= layout.extra,
                                "{context} : écriture en {offset}+{size}"
                            );
                        }
                        waiting.push(tail);
                        accepted += 1;
                    }
                    Err(RingError::Busy) => {
                        assert!(
                            len as u32 > free,
                            "{context} : « plein » avec {free} octets libres pour {len}"
                        );
                        assert!(
                            memory.writes.is_empty(),
                            "{context} : écriture malgré le refus"
                        );
                    }
                    Err(other) => panic!("{context} : {other:?}"),
                }
            }
        }
        // Après chaque pas : ce que l'anneau croit s'accorde avec le modèle.
        assert_eq!(ring.observe(&memory), Ok(status), "{context}");
        assert_eq!(ring.pending(), tail.wrapping_sub(head), "{context}");
        assert!(ring.pending() <= SIZE, "{context}");
        // Une commande est dite exécutée quand `head` l'a passée, pas avant.
        let base = tail.wrapping_sub(SIZE);
        for seqno in &waiting {
            let executed = seqno.wrapping_sub(base) <= head.wrapping_sub(base);
            assert_eq!(
                ring.done(*seqno),
                executed,
                "{context} : seqno {seqno}, head {head}, tail {tail}"
            );
        }
        waiting.retain(|s| s.wrapping_sub(base) > head.wrapping_sub(base));
    }

    // La fin : un mensonge, ou un renoncement. Toujours vu, et définitif.
    let pending = tail.wrapping_sub(head);
    let (lie, refusal) = match rng.below(3) {
        0 => (
            head.wrapping_add(pending)
                .wrapping_add(1 + rng.below(1 << 20) as u32),
            RingError::Hostile,
        ),
        1 => (
            head.wrapping_sub(1 + rng.below(1 << 20) as u32),
            RingError::Hostile,
        ),
        _ => (head, RingError::Fatal),
    };
    let context = format!("graine {seed:#x}, fin ({refusal:?}, head {head} → {lie}, tail {tail})");
    memory.host(layout.head, lie);
    if refusal == RingError::Fatal {
        memory.host(layout.status, STATUS_FATAL | status);
    }
    let first = if rng.below(2) == 0 {
        ring.observe(&memory).err()
    } else {
        ring.submit(&mut memory, &[0; 4]).err()
    };
    assert_eq!(first, Some(refusal), "{context}");
    // L'hôte se reprend : trop tard.
    memory.host(layout.head, head);
    memory.host(layout.status, 0);
    let before = memory.bytes.clone();
    assert_eq!(ring.observe(&memory), Err(refusal), "{context}");
    assert_eq!(ring.submit(&mut memory, &[0; 4]), Err(refusal), "{context}");
    assert_eq!(memory.bytes, before, "{context} : écriture après la perte");
    accepted
}

#[test]
fn any_interleaving_keeps_the_ring_right_and_every_lie_is_seen() {
    let mut accepted = 0u64;
    for rank in 0..400u64 {
        accepted += u64::from(campaign(rank.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x0BA1E));
    }
    // Les campagnes ont vraiment fait tourner l'anneau.
    assert!(
        accepted > 400 * 40,
        "{accepted} commandes acceptées seulement"
    );
}
