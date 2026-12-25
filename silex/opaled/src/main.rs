//! `opaled` : le moteur de rendu d'Opale sur Silex.
//!
//! ```text
//! caps = [receive, endpoint:gpu, log]
//! ```
//!
//! Il est le client de l'accélération du pilote graphique de Quartz
//! (`quartz_wire::accel`) : le manifeste du pilote le désigne
//! (`endpoint:<ce service>`), personne d'autre n'a cette place. Il n'a
//! pas l'écran, et ne le demande pas (protocole provisoire
//! `opale_silex::image`) : ou bien il rend une image, la relit et remet
//! les pixels à qui tient l'écran, dans la mémoire que celui-ci lui
//! confie ; ou bien il ouvre une **séance**, où chaque image reste dans une
//! sortie de la carte, offerte au pilote graphique : qui tient l'écran la
//! lui fait montrer telle quelle, sans qu'un pixel passe par le processeur.
//!
//! Les commandes Venus passent par un anneau dans un blob partagé avec
//! l'hôte ; seules la déclaration de l'anneau et ses réveils passent par
//! le pilote, en messages de 256 octets au plus.
//!
//! Tout ce qui vient du pilote, de la carte, de l'hôte et du client est
//! jugé : tailles et droits des poignées, états, délais. Rien de tout
//! cela ne tue le service : une image refusée est dite à qui l'a demandée.
#![no_std]
#![no_main]

extern crate alloc;

#[cfg(feature = "essai-bloque")]
mod bloque;
mod partage;
mod seance;

use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    Rights, clock_now, handle_close, handle_duplicate, handle_info, memory_create, message_info,
    process_exit, receive, reply, thread_yield,
};
use opale_silex::image::{self, Seance};
use opale_silex::porteur::{Pilote, Porteur, Reglages};
use opale_silex::premiere;
use opale_venus::ring::Shared;
use opale_vulkan::CarteVulkan;
use partage::Partage;
use quartz_rt::{Buffer, Line, Say, rights, say};
use quartz_wire::accel::{
    FLAG_MAPPABLE, LABEL, OP_BLOB_CREATE, OP_BLOB_OFFER, OP_HELLO, OP_RESULT, OP_SUBMIT,
    STATUS_BUSY, STATUS_NONE, STATUS_OK, STATUS_PENDING,
};
use quartz_wire::{Call, Words};

/// Le tas : 32 Mio au plus (une image relue de 1280 × 800 en prend 4).
#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(32 << 20) }> = ProcessHeap::new();

/// Poignées du manifeste, dans l'ordre de `caps` (à partir de 2).
const ENDPOINT: u64 = 2;
const GPU: u64 = 3;

/// Délai d'un appel au pilote : il répond aussitôt, « en cours » au pire.
const CALL_NS: u64 = 2_000_000_000;
/// Attente de l'issue d'une demande au pilote, au plus.
const RESULT_NS: u64 = 5_000_000_000;
/// Tampon d'échange avec la carte, et budget de mémoire de la carte.
const STAGING: usize = 8 << 20;
const BUDGET: u64 = 64 << 20;

fn now() -> u64 {
    clock_now(0).unwrap_or(u64::MAX)
}

/// Ce que le pilote répond.
struct Answer {
    words: Words,
    joined: u64,
    handle: Option<u64>,
}

/// Le pilote graphique, vu de son client de l'accélération.
struct Gpu {
    buffer: Buffer,
    /// Les objets de la carte dont se sert la commande bloquante.
    #[cfg(feature = "essai-bloque")]
    seen: Option<bloque::Objects>,
}

impl Gpu {
    /// Un appel au pilote ; rien s'il ne répond pas dans son délai.
    fn call(&mut self, words: Words, bytes: &[u8], given: Option<u64>) -> Option<Answer> {
        self.buffer.accept(1);
        if !bytes.is_empty() {
            self.buffer.set_data(bytes);
        }
        if let Some(given) = given {
            self.buffer.attach(
                given,
                Rights::READ.union(Rights::MAP).union(Rights::TRANSFER),
            );
        }
        let info = message_info(bytes.len() as u64, u64::from(given.is_some()), LABEL, false);
        let answer = self.buffer.call(GPU, info, words, Some(CALL_NS));
        self.buffer.accept(0);
        let answer = answer.ok()?;
        Some(Answer {
            words: answer.words,
            joined: answer.info & 0x1FF,
            handle: (answer.info >> 9 & 7 == 1).then(|| self.buffer.received()),
        })
    }

    /// Une demande et son issue, redemandée tant qu'elle est en cours.
    fn request(&mut self, words: Words, bytes: &[u8], given: Option<u64>) -> Option<Answer> {
        let mut answer = self.call(words, bytes, given)?;
        let end = now().saturating_add(RESULT_NS);
        while answer.words == [STATUS_PENDING, 0, 0, 0] {
            if let Some(stray) = answer.handle {
                let _ = handle_close(stray);
            }
            if now() > end {
                return None;
            }
            thread_yield();
            answer = self.call([OP_RESULT, 0, 0, 0], &[], None)?;
        }
        Some(answer)
    }

    /// Ouvre une session neuve (ce que l'ancienne tenait est rendu à la
    /// carte). Rend l'état du pilote et la taille du capset.
    fn hello(&mut self, lifeline: u64) -> Option<(u64, u64)> {
        let end = now().saturating_add(RESULT_NS);
        loop {
            let wanted = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);
            let double = handle_duplicate(lifeline, rights(wanted), 0, 0).ok()?;
            let answer = self.request([OP_HELLO, 0, 0, 0], &[], Some(double))?;
            if let Some(stray) = answer.handle {
                let _ = handle_close(stray);
            }
            let [state, capset, ..] = answer.words;
            if state != STATUS_BUSY {
                return Some((state, capset.min(answer.joined)));
            }
            if now() > end {
                return None;
            }
            let _ = quartz_rt::pause(1_000_000);
        }
    }
}

impl Pilote for Gpu {
    type Memory = Partage;

    fn create(&mut self, bytes: u64, blob: u64) -> Option<(u32, Partage)> {
        let answer = self.request([OP_BLOB_CREATE, bytes, blob, FLAG_MAPPABLE], &[], None)?;
        let ([STATUS_OK, resource, got, _cache], Some(handle)) = (answer.words, answer.handle)
        else {
            if let Some(stray) = answer.handle {
                let _ = handle_close(stray);
            }
            return None;
        };
        if got != bytes {
            let _ = handle_close(handle);
            return None;
        }
        // Un blob d'identifiant non nul est une mémoire de la carte.
        let memory = Partage::map(handle, bytes, true, blob != 0)?;
        Some((u32::try_from(resource).ok()?, memory))
    }

    fn submit(&mut self, command: &[u8]) -> Option<()> {
        let answer = self.request([OP_SUBMIT, 0, 0, 0], command, None)?;
        if let Some(stray) = answer.handle {
            let _ = handle_close(stray);
        }
        (answer.words == [STATUS_OK, 0, 0, 0]).then_some(())
    }

    fn now(&mut self) -> u64 {
        now() / 1000
    }

    fn pause(&mut self, micros: u32) {
        if quartz_rt::pause(u64::from(micros).saturating_mul(1000)).is_err() {
            thread_yield();
        }
    }
}

impl Gpu {
    /// Offre à qui tient l'écran l'image qui commence ce blob.
    fn offer(&mut self, resource: u32, (width, height): (u32, u32), stride: u32) -> Option<()> {
        let size = u64::from(width) | u64::from(height) << 32;
        let words = [OP_BLOB_OFFER, u64::from(resource), size, u64::from(stride)];
        let answer = self.request(words, &[], None)?;
        if let Some(stray) = answer.handle {
            let _ = handle_close(stray);
        }
        (answer.words == [STATUS_OK, 0, 0, 0]).then_some(())
    }
}

/// Répond ces mots à l'appel en cours.
fn answer(words: Words) {
    // Un appelant mort entre-temps n'attend plus de réponse.
    let _ = reply(message_info(0, 0, image::LABEL, false), words);
}

/// Ouvre une session du pilote et son anneau. Refusée : les mots de
/// l'issue.
fn open(gpu: &mut Gpu, lifeline: u64) -> Result<Porteur<&mut Gpu>, Words> {
    let device = [image::STATUS_DEVICE, 0, 0, 0];
    match gpu.hello(lifeline) {
        Some((STATUS_OK, capset)) => {
            Line::new()
                .text(b"opaled: session opened, capset ")
                .decimal(capset)
                .text(b" bytes\n")
                .say();
        }
        Some((STATUS_NONE, _)) => {
            say(b"opaled: no acceleration on this machine\n");
            return Err([image::STATUS_NONE, 0, 0, 0]);
        }
        Some((state, _)) => {
            Line::new()
                .text(b"opaled: session refused, status ")
                .decimal(state)
                .text(b"\n")
                .say();
            return Err(device);
        }
        None => {
            say(b"opaled: the driver does not answer\n");
            return Err(device);
        }
    }
    let Ok(porteur) = Porteur::open(gpu, Reglages::SILEX) else {
        say(b"opaled: ring refused\n");
        return Err(device);
    };
    say(b"opaled: venus ring shared with the host\n");
    Ok(porteur)
}

/// Rend la première image, de cette taille, dans `out`. Rend les mots de
/// l'issue.
fn render(gpu: &mut Gpu, lifeline: u64, width: u32, height: u32, out: &mut Partage) -> Words {
    let device = [image::STATUS_DEVICE, 0, 0, 0];
    let mut porteur = match open(gpu, lifeline) {
        Ok(porteur) => porteur,
        Err(outcome) => return outcome,
    };
    let mut step: &'static [u8] = b"card";
    #[cfg(feature = "essai-bloque")]
    let mut seen = None;
    let pixels = (|| {
        #[cfg(feature = "essai-bloque")]
        let mut porteur = bloque::Espion::new(&mut porteur, &mut seen);
        let mut carte = CarteVulkan::new(&mut porteur, width, height, STAGING, BUDGET).ok()?;
        step = b"composition";
        premiere::compose(&mut carte).ok()?;
        step = b"read back";
        carte.pixels().ok()
    })();
    let commands = porteur.commands();
    #[cfg(feature = "essai-bloque")]
    {
        porteur.pilote().seen = seen;
    }
    let Some(pixels) = pixels else {
        Line::new()
            .text(b"opaled: refused at ")
            .text(step)
            .text(b" after ")
            .decimal(u64::from(commands))
            .text(b" venus commands\n")
            .say();
        return device;
    };
    if pixels.len() as u64 != u64::from(width).saturating_mul(u64::from(height)) {
        say(b"opaled: image of another size read back\n");
        return device;
    }
    // Ligne par ligne, dans la mémoire du client : `0xFFRRGGBB`.
    let mut row = alloc::vec::Vec::new();
    let stride = (width as usize).saturating_mul(4);
    for (y, line) in pixels.chunks(width as usize).enumerate() {
        row.clear();
        for pixel in line {
            row.extend_from_slice(&pixel.to_le_bytes());
        }
        if out.write(y.saturating_mul(stride), &row).is_none() {
            return device;
        }
    }
    Line::new()
        .text(b"opaled: frame ")
        .decimal(u64::from(width))
        .text(b"x")
        .decimal(u64::from(height))
        .text(b" rendered by the card, ")
        .decimal(u64::from(commands))
        .text(b" venus commands\n")
        .say();
    [
        image::STATUS_OK,
        u64::from(width),
        u64::from(height),
        u64::from(commands),
    ]
}

// Le point d'entrée que `basalte-sys` appelle doit garder son nom, et le
// tampon de messages se prend au mot de départ.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64, _: u64) -> ! {
    // SAFETY: `word` est le mot de départ donné par `init` à ce fil, le
    // fil initial ; aucun autre `Buffer` n'est construit.
    let Some(buffer) = (unsafe { Buffer::new(word) }) else {
        say(b"opaled: FAILED no message buffer\n");
        process_exit(1)
    };
    buffer.open_log();
    // Le témoin de vie : une page que ce processus paie. Le pilote voit
    // par elle la mort du service et rend ce que sa session tenait.
    let Ok(lifeline) = memory_create(1) else {
        say(b"opaled: FAILED lifeline\n");
        process_exit(1)
    };
    let mut gpu = Gpu {
        buffer,
        #[cfg(feature = "essai-bloque")]
        seen: None,
    };
    say(b"opaled: ready\n");
    // L'issue de la dernière image, tant que personne ne l'a prise.
    let mut outcome: Option<Words> = None;
    loop {
        gpu.buffer.accept(1);
        let Ok(message) = receive(ENDPOINT, u64::MAX) else {
            continue;
        };
        let call = Call::from_info(message.label, message.info, message.words);
        let handle = (call.handles != 0).then(|| gpu.buffer.received());
        if image::result(call.label, call.words, call.handles) {
            answer(
                outcome
                    .take()
                    .unwrap_or([image::STATUS_BAD_REQUEST, 0, 0, 0]),
            );
            // L'image est chez qui tient l'écran, et il la présente.
            #[cfg(feature = "essai-bloque")]
            if outcome.is_none()
                && let Some(objects) = gpu.seen.take()
            {
                let _ = quartz_rt::pause(1_000_000_000);
                for _ in 0..bloque::ROUNDS {
                    bloque::block(&mut gpu, objects);
                }
            }
            continue;
        }
        if let Some(Seance::Open(width, height)) =
            image::seance(call.label, call.words, call.handles)
        {
            answer([image::STATUS_PENDING, 0, 0, 0]);
            outcome = Some(seance::run(&mut gpu, lifeline, (width, height)));
            continue;
        }
        let Some(handle) = handle else {
            answer([image::STATUS_BAD_REQUEST, 0, 0, 0]);
            continue;
        };
        let bytes = handle_info(handle, 0).map_or(0, |info| info.bytes);
        let size = match image::frame(call.label, call.words, call.handles, bytes) {
            Ok(size) => size,
            Err(status) => {
                let _ = handle_close(handle);
                answer([status, 0, 0, 0]);
                continue;
            }
        };
        // Des pages entières : ce que l'image demande, arrondi.
        let wanted = image::bytes(size.0, size.1)
            .div_ceil(4096)
            .saturating_mul(4096);
        let Some(mut out) = Partage::map(handle, wanted, false, false) else {
            answer([image::STATUS_BAD_REQUEST, 0, 0, 0]);
            continue;
        };
        answer([image::STATUS_PENDING, 0, 0, 0]);
        outcome = Some(render(&mut gpu, lifeline, size.0, size.1, &mut out));
    }
}
