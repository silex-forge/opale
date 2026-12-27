//! Programme d'essai : le détenteur de l'écran de la première image.
//!
//! ```text
//! caps = [endpoint:gpu, endpoint:opaled, log]
//! ```
//!
//! Il tient la place que Jaspe tiendra. Il prend l'écran au pilote
//! graphique par le chemin 2D (`quartz_wire::gpu`), demande à `opaled` de
//! rendre la première image dans une mémoire qu'il lui confie, la copie
//! dans l'image de balayage et la présente.
//!
//! Sans accélération (`opaled` le dit), il compose **la même image** par
//! la carte logicielle d'Opale : l'écran est identique, au pixel.
#![no_std]
#![no_main]

extern crate alloc;

#[cfg(feature = "essai-bureau")]
mod bureau;
#[cfg(feature = "essai-mort")]
mod hostile;
#[cfg(feature = "essai-mesure")]
mod mesure;
#[cfg(feature = "essai-mesure")]
mod partage;

use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Rights, clock_now, handle_duplicate, memory_create, message_info,
    process_exit, thread_yield,
};
use opale_rendu::FausseCarte;
use opale_silex::delai::Delai;
use opale_silex::{image, premiere};
use quartz_fb::RawRect;
use quartz_rt::device::Region;
use quartz_rt::{Buffer, Line, Say, ScreenLink, rights, say};
use quartz_wire::Words;
use quartz_wire::gpu;

/// Le tas : la carte logicielle compose un écran entier.
#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(32 << 20) }> = ProcessHeap::new();

/// Poignées du manifeste, dans l'ordre de `caps` (à partir de 2).
const GPU: u64 = 2;
const OPALED: u64 = 3;

const PAGE: u64 = 4096;
/// Où l'image de balayage et l'image rendue sont projetées.
const SCANOUT_VA: u64 = 300 << 30;
const FRAME_VA: u64 = 301 << 30;
/// Où la mémoire de transfert est projetée.
#[cfg(feature = "essai-bureau")]
const LINK_VA: u64 = 302 << 30;
/// Délai d'un appel au pilote, de l'attente de l'écran, et du rendu.
const CALL_NS: u64 = 5_000_000_000;
const SCREEN_NS: u64 = 20_000_000_000;
const FRAME_NS: u64 = 60_000_000_000;

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[cfg(feature = "essai-bloque")]
#[used]
static TEST_BUILD: [u8; 41] = *b"QUARTZ-TEST-BUILD: presente essai-bloque\n";

fn fail(why: &'static [u8]) -> ! {
    say(b"presente: FAILED ");
    say(why);
    say(b"\n");
    process_exit(1)
}

fn now() -> Option<u64> {
    clock_now(0).ok()
}

/// Un appel à `opaled`, avec une mémoire jointe s'il y en a une.
fn ask(buffer: &mut Buffer, words: Words, given: Option<u64>, timeout: u64) -> Option<Words> {
    if let Some(given) = given {
        let wanted = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
        buffer.attach(given, wanted.union(Rights::TRANSFER));
    }
    let info = message_info(0, u64::from(given.is_some()), image::LABEL, false);
    let answer = buffer.call(OPALED, info, words, Some(timeout));
    answer.ok().map(|answer| answer.words)
}

/// Copie `bytes` octets, par morceaux, de ce que `read` donne vers
/// l'image de balayage.
fn copy(scanout: &Region, bytes: u64, mut read: impl FnMut(u64, &mut [u8]) -> bool) {
    let mut chunk = [0_u8; 1024];
    let mut at = 0;
    while at < bytes {
        let len = usize::try_from(bytes.saturating_sub(at))
            .map_or(chunk.len(), |left| left.min(chunk.len()));
        let Some(part) = chunk.get_mut(..len) else {
            fail(b"copy")
        };
        if !read(at, part) || !scanout.store(at, part) {
            fail(b"copy out of the image");
        }
        at = at.saturating_add(len as u64);
    }
}

// Le point d'entrée que `basalte-sys` appelle doit garder son nom, et le
// tampon de messages se prend au mot de départ.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64, _: u64) -> ! {
    // SAFETY: `word` est le mot de départ donné par `init` à ce fil, le
    // fil initial ; aucun autre `Buffer` n'est construit.
    let Some(mut buffer) = (unsafe { Buffer::new(word) }) else {
        fail(b"no message buffer")
    };
    buffer.open_log();
    // L'écran, par le chemin 2D : attendu tant que le pilote s'installe.
    let mut end = Delai::new(now(), SCREEN_NS);
    let (offer, scanout) = loop {
        let mut link = ScreenLink {
            endpoint: GPU,
            buffer: &mut buffer,
            timeout: Some(CALL_NS),
        };
        if let Ok(offer) = gpu::hello(&mut link)
            && offer.caps & gpu::CAP_SCANOUT != 0
            && let Ok(scanout) = gpu::acquire(&mut link)
        {
            break (offer, scanout);
        }
        if end.passe(now()) {
            fail(b"no screen");
        }
        thread_yield();
    };
    let (width, height) = (scanout.width, scanout.height);
    let _ = offer;
    #[cfg(feature = "essai-mesure")]
    mesure::play(&mut buffer, width, height);
    let bytes = image::bytes(width, height);
    let pages = bytes.div_ceil(PAGE);
    let access = ACCESS_READ | ACCESS_WRITE;
    let Ok(screen) = Region::map(
        scanout.handle,
        SCANOUT_VA,
        scanout.bytes.div_ceil(PAGE).min(pages),
        access,
    ) else {
        fail(b"scanout mapping")
    };
    // La mémoire où opaled écrira : payée ici, confiée par un double.
    let Ok(frame) = memory_create(pages) else {
        fail(b"frame memory")
    };
    let Ok(region) = Region::map(frame, FRAME_VA, pages, access) else {
        fail(b"frame mapping")
    };
    let wanted = Rights::READ
        .union(Rights::WRITE)
        .union(Rights::MAP)
        .union(Rights::TRANSFER);
    let Ok(double) = handle_duplicate(frame, rights(wanted), 0, 0) else {
        fail(b"frame handle")
    };
    let taken = ask(
        &mut buffer,
        [image::OP_FRAME, u64::from(width), u64::from(height), 0],
        Some(double),
        CALL_NS,
    );
    let outcome = match taken {
        Some([image::STATUS_PENDING, 0, 0, 0]) => {
            ask(&mut buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS)
        }
        other => other,
    };
    let what: &'static [u8] = match outcome {
        Some([image::STATUS_OK, w, h, commands])
            if w == u64::from(width) && h == u64::from(height) =>
        {
            copy(&screen, bytes, |at, part| region.load(at, part));
            Line::new()
                .text(b"presente: image rendered by opaled, ")
                .decimal(commands)
                .text(b" venus commands\n")
                .say();
            b"accelerated"
        }
        refused => {
            let status = refused.map_or(u64::MAX, |[status, ..]| status);
            if status == image::STATUS_NONE {
                say(b"presente: no acceleration, software card\n");
            } else {
                Line::new()
                    .text(b"presente: opaled refused, status ")
                    .decimal(status)
                    .text(b", software card\n")
                    .say();
            }
            // Le repli : la même image, par la carte logicielle.
            let Ok(mut carte) = FausseCarte::new(width, height) else {
                fail(b"software card")
            };
            if premiere::compose(&mut carte).is_err() {
                fail(b"software composition");
            }
            let pixels = carte.pixels();
            copy(&screen, bytes, |at, part| {
                let first = usize::try_from(at / 4).unwrap_or(usize::MAX);
                for (slot, pixel) in part.chunks_exact_mut(4).zip(pixels.iter().skip(first)) {
                    slot.copy_from_slice(&pixel.to_le_bytes());
                }
                true
            });
            b"software"
        }
    };
    let side = |value: u32| i32::try_from(value).unwrap_or(i32::MAX);
    let all = RawRect {
        x0: 0,
        y0: 0,
        x1: side(width),
        y1: side(height),
    };
    let mut link = ScreenLink {
        endpoint: GPU,
        buffer: &mut buffer,
        timeout: Some(CALL_NS),
    };
    let Ok(done) = gpu::present(&mut link, &[all]) else {
        fail(b"present")
    };
    Line::new()
        .text(b"presente: ")
        .text(what)
        .text(b" image ")
        .decimal(u64::from(width))
        .text(b"x")
        .decimal(u64::from(height))
        .text(b" presented, ")
        .decimal(done.pixels)
        .text(b" pixels\n")
        .say();
    #[cfg(feature = "essai-bureau")]
    bureau::play(&mut buffer, all);
    #[cfg(feature = "essai-bloque")]
    {
        let (mut worst, mut failed, mut done) = (0_u64, 0_u64, 0_u64);
        let mut end = Delai::new(now(), 14_000_000_000);
        while !end.passe(now()) {
            let started = now().unwrap_or(0);
            let mut link = ScreenLink {
                endpoint: GPU,
                buffer: &mut buffer,
                timeout: Some(CALL_NS),
            };
            if gpu::present(&mut link, &[all]).is_ok() {
                done = done.saturating_add(1);
            } else {
                failed = failed.saturating_add(1);
            }
            worst = worst.max(now().unwrap_or(u64::MAX).saturating_sub(started) / 1_000_000);
        }
        Line::new()
            .text(b"presente: presented ")
            .decimal(done)
            .text(b" times, ")
            .decimal(failed)
            .text(b" refused, slowest call ")
            .decimal(worst)
            .text(b" ms\n")
            .say();
    }
    // Vivant : l'écran reste à ce processus.
    loop {
        let _ = quartz_rt::pause(1_000_000_000);
    }
}
