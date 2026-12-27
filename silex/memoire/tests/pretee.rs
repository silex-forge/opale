//! Peindre dans une mémoire prêtée : où vont les pixels, ce qui est refusé, et
//! la faute qui revient à la copie au lieu d'arrêter le processus.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use opale_memoire::{Lignes, Pretee, Refus};

const WORDS: usize = 64;

/// Une mémoire de `WORDS` pixels, et une garde de part et d'autre.
fn memory(held: &mut [u64]) -> Pretee {
    let base = held.as_mut_ptr().cast::<u8>().wrapping_add(8);
    // SAFETY: ces octets sont au milieu de `held`, inscriptibles.
    unsafe { Pretee::new(base, WORDS * 4) }
}

const fn lines(pixels: &[u32], row: usize, size: (usize, usize)) -> Lignes<'_> {
    Lignes { pixels, row, size }
}

#[test]
fn every_width_and_place_lands_exactly_between_a_relay_set_and_removed() {
    let source: Vec<u32> = (1..=80).collect();
    for x in 0..5 {
        for width in 1..8 {
            for (height, stride, row) in [(1, 32, 8), (3, 64, 9), (2, 32, 8)] {
                let mut held = [0_u64; WORDS / 2 + 2];
                let pretee = memory(&mut held);
                let mut asked = Vec::new();
                let relay = |entry, stack| {
                    asked.push((entry, stack));
                    true
                };
                let from = lines(&source, row, (width, height));
                pretee.peindre((x * 4, stride), from, relay).unwrap();
                assert_eq!((asked.len(), asked[1]), (2, (0, 0)));
                assert!(asked[0].0 != 0 && asked[0].1.is_multiple_of(16));
                let got: Vec<u32> = held
                    .iter()
                    .flat_map(|w| [*w as u32, (*w >> 32) as u32])
                    .collect();
                let mut wanted = vec![0_u32; got.len()];
                for y in 0..height {
                    for col in 0..width {
                        wanted[2 + y * stride / 4 + x + col] = source[y * row + col];
                    }
                }
                assert_eq!(got, wanted, "{x} {width} {height}");
            }
        }
    }
}

#[test]
fn what_does_not_fit_writes_nothing_and_asks_for_no_relay() {
    let source = [7_u32; 80];
    let mut held = [0_u64; WORDS / 2 + 2];
    let pretee = memory(&mut held);
    for (at, from) in [
        ((0, 32), lines(&source, 8, (0, 1))),
        ((0, 32), lines(&source, 8, (1, 0))),
        ((0, 32), lines(&source, 9, (9, 1))),
        ((0, 32), lines(&source, 7, (8, 1))),
        ((0, 32), lines(&source, 8, (8, 9))),
        ((4, 32), lines(&source, 8, (8, 8))),
        ((2, 32), lines(&source, 8, (1, 1))),
        ((0, 34), lines(&source, 8, (1, 2))),
        ((0, 32), lines(&source[..15], 8, (8, 2))),
        ((usize::MAX - 3, 32), lines(&source, 8, (1, 1))),
        ((0, usize::MAX - 3), lines(&source, 8, (1, 3))),
        ((0, 32), lines(&source, usize::MAX, (1, 3))),
    ] {
        let refused = pretee.peindre(at, from, |_, _| panic!("relais demandé"));
        assert_eq!(refused, Err(Refus::Bornes), "{at:?} {from:?}");
    }
    let refused = pretee.peindre((0, 32), lines(&source, 8, (8, 8)), |_, _| false);
    assert_eq!(refused, Err(Refus::Relais));
    assert!(held.iter().all(|w| *w == 0));
}

/// Le relais, sur l'hôte : un signal joue le noyau de Silex, qui fait reprendre
/// le fil à l'entrée donnée, sur la pile donnée, `rdi` l'adresse et `rsi`
/// l'instruction ; tous les autres registres sont brouillés.
#[cfg(all(target_os = "linux", target_arch = "x86_64", not(miri)))]
mod faute {
    use super::{Refus, lines};
    use opale_memoire::Pretee;
    use std::cell::Cell;
    use std::ffi::c_void;

    #[repr(C)]
    struct Action {
        handler: extern "C" fn(i32, *mut c_void, *mut u64),
        mask: [u64; 16],
        flags: i32,
        restorer: usize,
    }

    unsafe extern "C" {
        fn sigaction(signal: i32, new: *const Action, old: *mut c_void) -> i32;
        fn mmap(at: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
        fn mprotect(at: *mut u8, len: usize, prot: i32) -> i32;
        fn _exit(code: i32) -> !;
    }

    std::thread_local! {
        static RELAIS: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    }

    const SEGV: i32 = 11;
    /// Le processus est mort d'une faute que personne ne rattrape.
    const SANS_RELAIS: i32 = 77;
    const PAGE: usize = 4096;

    extern "C" fn kernel(_: i32, info: *mut c_void, context: *mut u64) {
        let (entry, stack) = RELAIS.replace((0, 0));
        if entry == 0 {
            // Sans relais, une vraie faute arrête le processus.
            // SAFETY: ne revient pas.
            unsafe { _exit(SANS_RELAIS) };
        }
        // SAFETY: `si_addr` de `siginfo_t`, donné par le système.
        let address = unsafe { info.cast::<u64>().add(2).read() };
        // Les registres de `ucontext_t` : r8 à r15, rdi, rsi, rbp, rbx, rdx,
        // rax, rcx, rsp, rip.
        // SAFETY: le contexte que le système donne au traitant.
        let registers = unsafe { core::slice::from_raw_parts_mut(context.add(5), 17) };
        let rip = registers[16];
        registers.fill(0xDEAD_BEEF_DEAD_BEEF);
        registers[8] = address;
        registers[9] = rip;
        registers[15] = stack - 8;
        registers[16] = entry;
    }

    /// Pose le noyau, et rend deux pages projetées en lecture et écriture.
    fn pages() -> *mut u8 {
        let action = Action {
            handler: kernel,
            mask: [0; 16],
            // SA_SIGINFO | SA_NODEFER.
            flags: 0x4000_0004,
            restorer: 0,
        };
        // SAFETY: une disposition de glibc, un traitant qui vit toujours.
        assert_eq!(
            unsafe { sigaction(SEGV, &raw const action, core::ptr::null_mut()) },
            0
        );
        // SAFETY: une projection neuve, privée et anonyme.
        let base = unsafe { mmap(core::ptr::null_mut(), 2 * PAGE, 3, 0x22, -1, 0) };
        assert!(!base.is_null() && base.addr() != usize::MAX);
        base
    }

    /// Pose le relais comme le fait le client.
    fn set(entry: u64, stack: u64) -> bool {
        RELAIS.set((entry, stack));
        true
    }

    /// Les pixels du client manquent : c'est son défaut, pas une reprise. La
    /// faute n'est pas masquée, le processus en meurt.
    #[test]
    fn a_fault_of_the_source_is_not_a_memory_taken_back() {
        const ENFANT: &str = "OPALE_PRETEE_SOURCE";
        const NAME: &str = "faute::a_fault_of_the_source_is_not_a_memory_taken_back";
        let Ok(at) = std::env::var(ENFANT) else {
            for at in ["0", "1", "2", "3", "4", "5"] {
                let own = std::env::current_exe().unwrap();
                let ended = std::process::Command::new(own)
                    .args(["--exact", NAME, "--test-threads=1"])
                    .env(ENFANT, at)
                    .output()
                    .unwrap();
                assert_eq!(ended.status.code(), Some(SANS_RELAIS), "{at} : {ended:?}");
            }
            return;
        };
        // La source au-dessus de la projection, puis au-dessous.
        let at: usize = at.parse().unwrap();
        let (one, other) = (pages(), pages());
        let (low, high) = (one.min(other), one.max(other));
        let (base, source) = if at < 3 { (low, high) } else { (high, low) };
        // SAFETY: la nôtre ; la seconde page de la source manque.
        assert_eq!(unsafe { mprotect(source.add(PAGE), PAGE, 0) }, 0);
        // SAFETY: la projection ci-dessus, que rien d'autre ne désigne.
        let pretee = unsafe { Pretee::new(base, 2 * PAGE) };
        // Deux pixels dans la page présente, le reste dans celle qui manque : des
        // pointeurs, qu'aucune référence ne couvre.
        let pixels = source.wrapping_add(PAGE - 8).cast::<u32>();
        // SAFETY: la page présente.
        assert_eq!(unsafe { pixels.wrapping_add(1).read_volatile() }, 0);
        // Au milieu des paires, au premier pixel seul, au dernier.
        let (to, from, width) = [(0, 0, 8), (4, 2, 3), (0, 0, 3)][at % 3];
        let given = (pixels.wrapping_add(from).cast_const(), 8 - from);
        // SAFETY: rien ici ne lit la page qui manque que la routine en
        // assembleur, et cette faute-là, le processus doit en mourir.
        let done = unsafe { pretee.peindre_brut((to, PAGE), given, (width, (width, 1)), set) };
        panic!("vraie faute masquée : {done:?}");
    }

    #[test]
    fn a_memory_taken_back_under_the_copy_is_a_refusal() {
        let base = pages();
        // La seconde page est reprise.
        // SAFETY: la nôtre.
        assert_eq!(unsafe { mprotect(base.add(PAGE), PAGE, 0) }, 0);
        // SAFETY: la projection ci-dessus, que rien d'autre ne désigne.
        let pretee = unsafe { Pretee::new(base, 2 * PAGE) };
        let source = [0x5A5A_5A5A_u32; 2048];
        // La faute tombe sur le premier pixel seul, au milieu des paires, et
        // sur le dernier pixel seul.
        for (at, width) in [(PAGE, 8), (PAGE + 4, 8), (PAGE - 16, 9), (PAGE - 8, 3)] {
            let kept = (at, width, source.len());
            for _ in 0..3 {
                let one = lines(&source, 1024, (width, 1));
                let single = pretee.peindre((at, PAGE), one, set);
                assert_eq!(single, Err(Refus::Reprise), "{at} {width}");
                assert_eq!(RELAIS.get(), (0, 0), "le noyau l'a consommé");
            }
            assert_eq!(kept, (at, width, source.len()), "registres rendus");
        }
        // La seconde ligne seulement : la première est peinte.
        let from = lines(&source, 1024, (4, 2));
        assert_eq!(pretee.peindre((0, PAGE), from, set), Err(Refus::Reprise));
        // Et la page qui reste se peint toujours.
        let from = lines(&source, 1024, (1024, 1));
        assert_eq!(pretee.peindre((0, PAGE), from, set), Ok(()));
        // SAFETY: la première page, inscrite à l'instant.
        assert_eq!(unsafe { base.cast::<u32>().add(1023).read() }, 0x5A5A_5A5A);
    }
}
