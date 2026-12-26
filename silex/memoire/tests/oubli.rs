//! Après « tout oublier », aucun octet confié ne reste dans le tas, ni dans
//! un bloc tenu ni dans un bloc rendu ; le tampon d'échange est vide.
//!
//! Le tas de cet essai ne ressert jamais un bloc : tout ce qui a été écrit
//! puis rendu s'y lit encore. Le même chemin y est joué deux fois : sans
//! l'effacement, où l'on **doit** retrouver la marque (sinon l'essai ne
//! prouverait rien), puis avec.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]
// L'essai lit tout le tas, blocs jamais écrits compris : hors de Miri.
#![cfg(not(miri))]

#[path = "../../../crates/opale-silex/tests/commun/mod.rs"]
mod commun;
#[path = "../../../crates/opale-vulkan/tests/commun/mod.rs"]
mod docile;

use std::alloc::{GlobalAlloc, Layout};
use std::cell::{RefCell, UnsafeCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use commun::{Heure, Noyau, Pret, Table};
use docile::Docile;
use opale_memoire::Effacant;
use opale_rendu::{Carte, FausseCarte};
use opale_scene::Rect;
use opale_silex::coffre::{Accueil, Coffre, Mots, Suite, Travail};
use opale_silex::confiee::Budget;
use opale_silex::image::{
    LABEL, OP_DRAW, OP_SCENE, OP_SURFACE, OP_TRANSFER, OP_UPDATE, OP_WIPE, STATUS_OK, zone,
};
use opale_silex::projection::Plages;
use opale_vulkan::CarteVulkan;

const ROOM: usize = 512 << 20;

/// Un tas qui avance et ne reprend rien.
#[repr(C, align(4096))]
struct Arene {
    bytes: UnsafeCell<[u8; ROOM]>,
}

// SAFETY: chaque bloc est à un seul preneur, `NEXT` ne recule jamais.
unsafe impl Sync for Arene {}

static ARENE: Arene = Arene {
    bytes: UnsafeCell::new([0; ROOM]),
};
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Avance;

// SAFETY: des blocs disjoints, alignés, dans l'arène, ou rien.
unsafe impl GlobalAlloc for Avance {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let place = |next: usize| {
            let at = next.checked_next_multiple_of(layout.align())?;
            let end = at.checked_add(layout.size())?;
            (end <= ROOM).then_some(end)
        };
        let order = Ordering::Relaxed;
        NEXT.fetch_update(order, order, place)
            .map_or(std::ptr::null_mut(), |next| {
                let at = next.next_multiple_of(layout.align());
                ARENE.bytes.get().cast::<u8>().wrapping_add(at)
            })
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

/// Le tas d'`opaled`, dont l'effacement se coupe pour le contre-essai.
struct Choix;
static EFFACE: AtomicBool = AtomicBool::new(true);

// SAFETY: relayé à l'un ou l'autre, sur la même arène.
unsafe impl GlobalAlloc for Choix {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: relayé.
        unsafe { Effacant(Avance).alloc(layout) }
    }
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if EFFACE.load(Ordering::Relaxed) {
            // SAFETY: relayé.
            unsafe { Effacant(Avance).dealloc(block, layout) }
        }
    }
}

#[global_allocator]
static HEAP: Choix = Choix;

/// Combien de fois cette marque est dans le tas, à partir de là.
fn count(from: usize, mark: [u8; 4]) -> usize {
    let len = NEXT.load(Ordering::Relaxed) - from;
    let base = ARENE.bytes.get().cast::<u8>().wrapping_add(from);
    // SAFETY: l'essai est seul à écrire à cet instant, et l'arène est nulle
    // là où rien n'a été écrit.
    let bytes = unsafe { std::slice::from_raw_parts(base, len) };
    bytes.windows(4).filter(|w| **w == mark).count()
}

const W: u32 = 32;
const H: u32 = 32;

const fn pair(low: u32, high: u32) -> u64 {
    low as u64 | (high as u64) << 32
}

/// La marque des pixels et la couleur d'un aplat, faites à l'exécution.
fn marks() -> (u32, u32) {
    let one = std::hint::black_box(1_u32);
    (0xFFC3_5A70 + one, 0xFF9B_4D16 + one)
}

/// Joue une vie entière puis « tout oublier », et rend ce que le tas porte
/// de confié depuis `from` : pixels, couleur d'aplat, la même en flottant.
fn life<C: Carte>(mut table: Table<C>, blank: impl FnOnce(&mut C)) -> [usize; 3] {
    let (noyau, plages) = table.memory.clone();
    let from = NEXT.load(Ordering::Relaxed);
    let (pixel, colour) = marks();
    let budget = Budget::of(W, H, 2);
    let mut coffre = Coffre::new((W, H), 2, &budget, (table.used)(&table.carte));
    let mut heure = Heure::default();
    let lent = Rc::new(RefCell::new(vec![0_u8; 8 * 4096]));
    let whole = zone(Rect::new(0, 0, 16, 16)).unwrap();
    let mut ask = |words: Mots| {
        let handles = u8::from(words[0] == OP_TRANSFER);
        let suite = match coffre.accueillir(LABEL, words, (handles, 0)) {
            Accueil::Prendre(Travail::Scene(asks)) => {
                coffre.servir(&mut table, &mut heure, &asks, |_| {
                    Pret::new(&noyau, &plages, &lent)
                })
            }
            Accueil::Prendre(Travail::Image(before)) => {
                coffre.dessiner(&mut table, &mut heure, before)
            }
            other => panic!("{words:?} : {other:?}"),
        };
        assert!(
            matches!(suite, Suite::Issue([STATUS_OK, ..])),
            "{words:?} : {suite:?}"
        );
        coffre.finir(&suite);
    };
    let write = |at: usize, words: &[u32]| {
        for (rank, word) in words.iter().enumerate() {
            let at = at + 4 * rank;
            lent.borrow_mut()[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
    };
    ask([OP_TRANSFER, 8 * 4096, 0, 0]);
    ask([OP_SURFACE, pair(7, 3), pair(16, 16), 0]);
    for rank in 0..256 {
        write(4 * rank, &[pixel]);
    }
    ask([OP_UPDATE, pair(7, 64), whole, 0]);
    write(4096, &[1, 3, 0, 0, 16, 16, 1, 7, 255, 0]);
    write(4136, &[2, 3, 16, 16, 8, 8, 0, colour, 255, 0]);
    ask([OP_SCENE, pair(2, 0), u64::from(0xFF10_2030_u32), 4096]);
    ask([OP_DRAW, 0, 0, 0]);
    // Le client efface sa mémoire, comme le protocole le lui demande.
    lent.borrow_mut().fill(0);
    ask([OP_WIPE, 0, 0, 0]);
    assert!(noyau.pages.borrow().is_empty(), "la projection est absente");
    // Ce que l'hôte simulé garde des commandes n'est pas à nous.
    blank(&mut table.carte);
    let red = (((colour >> 16) & 0xFF) as f32 / 255.0).to_le_bytes();
    [
        count(from, pixel.to_le_bytes()),
        count(from, colour.to_le_bytes()),
        count(from, red),
    ]
}

/// Une vie sur la carte de référence, puis une sur la carte Vulkan devant
/// un hôte simulé, tampon d'échange projeté compris.
fn lives() -> ([usize; 3], [usize; 3]) {
    let memory = || {
        let noyau: Rc<Noyau> = Rc::default();
        (noyau, Rc::new(Plages::new(1 << 30, 1 << 40)))
    };
    let soft = life(
        Table::new(FausseCarte::new(W, H).unwrap(), FausseCarte::used, memory()),
        |_| {},
    );
    let mut carte = CarteVulkan::new(Docile::new(), W, H, 64 << 10, 16 << 20).unwrap();
    carte.open_outputs(2).unwrap();
    let mut table = Table::new(carte, CarteVulkan::used, memory());
    table.release = CarteVulkan::release_output;
    table.filled = Some(|carte| carte.output());
    let card = life(table, |carte| {
        let host = carte.transport();
        assert!(!host.scrubs.is_empty(), "l'anneau est effacé");
        for command in &mut host.log {
            command.fill(0);
        }
    });
    (soft, card)
}

#[test]
fn nothing_confided_is_left_in_the_heap() {
    // Sans l'effacement, chaque marque se retrouve : l'essai sait la voir.
    EFFACE.store(false, Ordering::Relaxed);
    let (soft, card) = lives();
    EFFACE.store(true, Ordering::Relaxed);
    assert!(soft[0] >= 256 && card[0] >= 256, "{soft:?} {card:?}");
    assert!(soft[1] > 0 && card[1] > 0, "{soft:?} {card:?}");
    assert!(card[2] > 0, "la couleur dans une commande : {card:?}");
    // Avec, aucune.
    assert_eq!(lives(), ([0; 3], [0; 3]));
}
