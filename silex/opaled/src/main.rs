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
mod mesure;
mod partage;
mod seance;

use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    Error, Rights, clock_now, handle_close, handle_duplicate, handle_info, memory_create,
    message_info, process_exit, receive, reply, thread_yield,
};
use opale_memoire::Effacant;
#[cfg(not(feature = "essai-bloque"))]
use opale_silex::cloture::tenir;
use opale_silex::cloture::{Bilan, Bonjour, Sessions};
use opale_silex::coffre::{Transfert as _, derniere, refus};
use opale_silex::delai::Delai;
use opale_silex::garde::{REFUS, repos};
use opale_silex::image::{self, Seance};
use opale_silex::porteur::{Pilote, Porteur, Pret, Reglages};
use opale_silex::premiere;
use opale_venus::ring::Shared;
use opale_vulkan::CarteVulkan;
use partage::Partage;
use quartz_rt::{Buffer, Line, Say, rights, say};
use quartz_wire::accel::{
    FLAG_MAPPABLE, FLAG_SHAREABLE, LABEL, OP_BLOB_CREATE, OP_BLOB_DESTROY, OP_BLOB_OFFER,
    OP_BLOB_TAKE, OP_BYE, OP_HELLO, OP_RESULT, OP_SUBMIT, STATUS_BUSY, STATUS_NONE, STATUS_OK,
    STATUS_PENDING, STATUS_WINDOW,
};
use quartz_wire::{Call, Words};

/// Le tas : 32 Mio au plus (une image relue de 1280 × 800 en prend 4). Tout
/// bloc rendu est mis à zéro : aucune copie des pixels d'un client n'y reste.
#[global_allocator]
static HEAP: Effacant<ProcessHeap<{ heap_words(32 << 20) }>> = Effacant(ProcessHeap::new());

/// Poignées du manifeste, dans l'ordre de `caps` (à partir de 2).
const ENDPOINT: u64 = 2;
const GPU: u64 = 3;

/// Délai d'un appel au pilote : il répond aussitôt, « en cours » au pire.
const CALL_NS: u64 = 2_000_000_000;
/// Attente de l'issue d'une demande au pilote, au plus.
const RESULT_NS: u64 = 5_000_000_000;
/// Avant de mourir, le temps de rendre une dernière issue.
const LAST_NS: u64 = 5_000_000_000;
/// Tampon d'échange avec la carte, et budget de mémoire de la carte.
const STAGING: usize = 8 << 20;
const BUDGET: u64 = 64 << 20;

/// L'heure, si le noyau la donne.
fn now() -> Option<u64> {
    clock_now(0).ok()
}

/// Jusqu'à quand attendre au repos. L'heure est redemandée si le noyau la
/// refuse ; sans elle, plus aucun délai ne tient : le service finit, pour être
/// relancé.
fn rest() -> u64 {
    for _ in 0..REFUS {
        if let Some(wake) = now().and_then(repos) {
            return wake;
        }
        settle();
    }
    say(b"opaled: FAILED no clock\n");
    process_exit(1)
}

/// Après une réception refusée par le noyau : laisse passer dix
/// millisecondes.
fn settle() {
    if quartz_rt::pause(10_000_000).is_err() {
        thread_yield();
    }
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
    /// Le témoin de vie de ce service.
    lifeline: u64,
    /// Octets du capset de la session ouverte.
    capset: u64,
    /// Le dernier blob prêté, ressource et poignée, tant qu'elle n'est pas
    /// partie chez qui tient la séance.
    lent: Option<(u32, u64)>,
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
        let mut end = Delai::new(now(), RESULT_NS);
        while answer.words == [STATUS_PENDING, 0, 0, 0] {
            if let Some(stray) = answer.handle {
                let _ = handle_close(stray);
            }
            if end.passe(now()) {
                return None;
            }
            thread_yield();
            answer = self.call([OP_RESULT, 0, 0, 0], &[], None)?;
        }
        Some(answer)
    }

    /// « Bonjour », redit tant que le pilote répond « plus tard » : ses
    /// mots, et les octets joints.
    fn hello(&mut self) -> Option<(Words, u64)> {
        let mut end = Delai::new(now(), RESULT_NS);
        loop {
            let wanted = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);
            let double = handle_duplicate(self.lifeline, rights(wanted), 0, 0).ok()?;
            let answer = self.request([OP_HELLO, 0, 0, 0], &[], Some(double))?;
            if let Some(stray) = answer.handle {
                let _ = handle_close(stray);
            }
            if !matches!(answer.words, [STATUS_BUSY, ..]) {
                return Some((answer.words, answer.joined));
            }
            if end.passe(now()) {
                return None;
            }
            if quartz_rt::pause(1_000_000).is_err() {
                thread_yield();
            }
        }
    }

    /// Demande un blob : sa ressource et sa poignée.
    fn blob(&mut self, bytes: u64, blob: u64, flags: u64) -> Option<(u32, u64)> {
        self.ask_blob(bytes, blob, flags).ok().flatten()
    }

    /// Le même ; rien si le pilote dit ne pas l'avoir créé, [`Muet`] si on ne
    /// sait pas.
    fn ask_blob(&mut self, bytes: u64, blob: u64, flags: u64) -> Result<Option<(u32, u64)>, Muet> {
        let answer = self
            .request([OP_BLOB_CREATE, bytes, blob, flags], &[], None)
            .ok_or(Muet)?;
        if let ([STATUS_OK, resource, got, _cache], Some(handle)) = (answer.words, answer.handle)
            && got == bytes
            && let Ok(resource) = u32::try_from(resource)
        {
            return Ok(Some((resource, handle)));
        }
        if let Some(stray) = answer.handle {
            let _ = handle_close(stray);
        }
        match answer.words {
            [STATUS_OK, ..] => return Err(Muet),
            [STATUS_WINDOW, ..] => {
                say(b"opaled: driver window used up until the driver starts again\n");
            }
            _ => {}
        }
        Ok(None)
    }
}

/// Le pilote n'a pas répondu, ou n'importe quoi.
struct Muet;

impl Sessions for Gpu {
    fn bonjour(&mut self) -> Bonjour {
        match self.hello() {
            Some(([STATUS_OK, capset, ..], joined)) => {
                self.capset = capset.min(joined);
                Bonjour::Ouverte
            }
            Some(([STATUS_NONE, ..], _)) => Bonjour::Absente,
            Some(([state, ..], _)) => Bonjour::Refusee(state),
            None => Bonjour::Muette,
        }
    }

    fn adieu(&mut self) -> bool {
        self.forget_lent();
        self.told([OP_BYE, 0, 0, 0]).is_some()
    }
}

impl Pilote for Gpu {
    type Memory = Partage;

    fn create(&mut self, bytes: u64, blob: u64) -> Option<(u32, Partage)> {
        let (resource, handle) = self.blob(bytes, blob, FLAG_MAPPABLE)?;
        // Un blob d'identifiant non nul est une mémoire de la carte.
        let memory = Partage::map(handle, bytes, true, blob != 0)?;
        Some((resource, memory))
    }

    fn export(&mut self, bytes: u64, blob: u64) -> Option<u32> {
        let (resource, handle) = self.blob(bytes, blob, FLAG_MAPPABLE)?;
        // Le blob vit jusqu'à la fin de la session, sans sa poignée.
        let _ = handle_close(handle);
        Some(resource)
    }

    fn lend(&mut self, bytes: u64, blob: u64) -> Pret {
        let flags = FLAG_MAPPABLE | FLAG_SHAREABLE;
        let (resource, handle) = match self.ask_blob(bytes, blob, flags) {
            Ok(Some(made)) => made,
            Ok(None) => return Pret::Refuse,
            Err(Muet) => return Pret::Muet,
        };
        self.forget_lent();
        self.lent = Some((resource, handle));
        Pret::Fait(resource)
    }

    /// Le pilote ne répond bon qu'une fois le blob repris partout et rendu par
    /// la carte.
    fn recall(&mut self, resource: u32) -> Option<()> {
        self.forget_lent();
        self.told([OP_BLOB_DESTROY, u64::from(resource), 0, 0])
    }

    fn submit(&mut self, command: &[u8]) -> Option<()> {
        let answer = mesure::temps(&mesure::SOUMIS, || {
            self.request([OP_SUBMIT, 0, 0, 0], command, None)
        })?;
        if let Some(stray) = answer.handle {
            let _ = handle_close(stray);
        }
        (answer.words == [STATUS_OK, 0, 0, 0]).then_some(())
    }

    /// Sans heure, la même toujours : la session Venus compte aussi ses
    /// pauses, et finit par elles.
    fn now(&mut self) -> u64 {
        now().unwrap_or(0) / 1000
    }

    fn pause(&mut self, micros: u32) {
        mesure::temps(&mesure::ATTENDU, || {
            if quartz_rt::pause(u64::from(micros).saturating_mul(1000)).is_err() {
                thread_yield();
            }
        });
    }
}

impl Gpu {
    /// Ferme la poignée d'un blob prêté que personne n'est venu chercher.
    fn forget_lent(&mut self) {
        if let Some((_, handle)) = self.lent.take() {
            // Reprise par le pilote, elle est déjà morte.
            let _ = handle_close(handle);
        }
    }

    /// Répond ces mots, et confie la poignée de ce blob prêté : lire, écrire,
    /// projeter, sans pouvoir la confier plus loin. Partie ou non, elle n'est
    /// plus ici.
    fn give(&mut self, words: Words, resource: u32) {
        let held = self.lent.take_if(|(lent, _)| *lent == resource);
        let Some((_, handle)) = held else {
            answer(words);
            return;
        };
        let granted = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
        self.buffer.attach(handle, granted);
        if reply(message_info(0, 1, image::LABEL, false), words).is_err() {
            let _ = handle_close(handle);
            // Sans la poignée, l'appelant ne peut qu'oublier la surface.
            answer(words);
        }
    }

    /// Remet à qui tient l'écran l'image qui commence ce blob : elle n'est
    /// plus écrite avant d'être reprise ([`Gpu::take`]).
    fn offer(&mut self, resource: u32, (width, height): (u32, u32), stride: u32) -> Option<()> {
        let size = u64::from(width) | u64::from(height) << 32;
        self.told([OP_BLOB_OFFER, u64::from(resource), size, u64::from(stride)])
    }

    /// Reprend l'image de ce blob, pour la réécrire : le pilote répond une fois
    /// sa dernière copie finie, et ne la montre plus.
    fn take(&mut self, resource: u32) -> Option<()> {
        self.told([OP_BLOB_TAKE, u64::from(resource), 0, 0])
    }

    /// Une demande dont la réponse n'est qu'un état ; il doit être bon.
    fn told(&mut self, words: Words) -> Option<()> {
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

const DEVICE: Words = [image::STATUS_DEVICE, 0, 0, 0];

/// Ouvre l'anneau de la session du pilote qui vient de s'ouvrir.
fn ring(gpu: &mut Gpu) -> Option<Porteur<&mut Gpu>> {
    Line::new()
        .text(b"opaled: session opened, capset ")
        .decimal(gpu.capset)
        .text(b" bytes\n")
        .say();
    let Ok(porteur) = Porteur::open(gpu, Reglages::SILEX) else {
        say(b"opaled: ring refused\n");
        return None;
    };
    say(b"opaled: venus ring shared with the host\n");
    Some(porteur)
}

/// Ce que vaut une session finie. Sans la preuve que le pilote l'a rendue,
/// le service meurt : le pilote voit son témoin de vie, retire l'image et
/// rend le reste. Celui qui attend l'issue l'apprend par l'échec de son
/// appel, jamais par un état bon.
fn settled<R>(bilan: Bilan<R>) -> Result<R, Words> {
    match bilan {
        Bilan::Rendue(outcome) => Ok(outcome),
        Bilan::Refusee(Bonjour::Absente) => {
            say(b"opaled: no acceleration on this machine\n");
            Err([image::STATUS_NONE, 0, 0, 0])
        }
        Bilan::Refusee(Bonjour::Refusee(state)) => {
            Line::new()
                .text(b"opaled: session refused, status ")
                .decimal(state)
                .text(b"\n")
                .say();
            Err(DEVICE)
        }
        Bilan::Refusee(_) => {
            say(b"opaled: the driver does not answer\n");
            Err(DEVICE)
        }
        Bilan::Incertaine(_) => {
            say(b"opaled: FAILED session not given back, leaving\n");
            process_exit(1)
        }
    }
}

/// Rend la première image, de cette taille, dans `out`. Rend les mots de
/// l'issue ; la session est rendue au pilote.
fn render(gpu: &mut Gpu, width: u32, height: u32, out: &mut Partage) -> Words {
    #[cfg(not(feature = "essai-bloque"))]
    let bilan = tenir(gpu, |gpu| paint(gpu, width, height, out));
    // L'essai bloque l'hôte avec les objets de cette session : elle reste.
    #[cfg(feature = "essai-bloque")]
    let bilan = match gpu.bonjour() {
        Bonjour::Ouverte => Bilan::Rendue(paint(gpu, width, height, out)),
        refused => Bilan::Refusee(refused),
    };
    match settled(bilan) {
        Ok(outcome) | Err(outcome) => outcome,
    }
}

/// Une projection d'un client reste peut-être ici, et seule la fin du
/// processus l'ôte à coup sûr. L'issue est d'abord rendue à qui l'attend,
/// s'il la demande dans les cinq secondes ; toute autre demande reçoit
/// « occupé » ([`derniere`]).
fn leave(gpu: &mut Gpu, outcome: Option<(u64, Words)>) -> ! {
    say(b"opaled: FAILED a client memory may still be mapped, leaving\n");
    let deadline = now().and_then(|now| now.checked_add(LAST_NS));
    while let (Some(outcome), Some(deadline)) = (outcome, deadline) {
        // Le noyau livre un appel déjà en file même après l'échéance : sans
        // regarder l'heure, des appels sans fin retarderaient cette mort.
        if now().is_none_or(|now| now >= deadline) {
            break;
        }
        gpu.buffer.accept(1);
        let Ok(message) = receive(ENDPOINT, deadline) else {
            break;
        };
        let call = Call::from_info(message.label, message.info, message.words);
        if call.handles != 0 {
            let _ = handle_close(gpu.buffer.received());
        }
        let joined = (call.handles, u64::from(call.bytes));
        let (words, last) = derniere(outcome, call.caller, (call.label, call.words), joined);
        answer(words);
        if last {
            break;
        }
    }
    process_exit(1)
}

fn paint(gpu: &mut Gpu, width: u32, height: u32, out: &mut Partage) -> Words {
    let Some(mut porteur) = ring(gpu) else {
        return DEVICE;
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
        return DEVICE;
    };
    if pixels.len() as u64 != u64::from(width).saturating_mul(u64::from(height)) {
        say(b"opaled: image of another size read back\n");
        return DEVICE;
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
            return DEVICE;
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
        lifeline,
        capset: 0,
        lent: None,
        #[cfg(feature = "essai-bloque")]
        seen: None,
    };
    say(b"opaled: ready\n");
    // L'issue de la dernière demande, et qui l'a faite.
    let mut outcome: Option<(u64, Words)> = None;
    let mut refused = 0_u8;
    loop {
        let deadline = rest();
        gpu.buffer.accept(1);
        let message = match receive(ENDPOINT, deadline) {
            Ok(message) => message,
            Err(Error::TimedOut) => continue,
            Err(_) => {
                refused = refused.saturating_add(1);
                if refused >= REFUS {
                    say(b"opaled: FAILED the kernel gives no more messages\n");
                    process_exit(1)
                }
                settle();
                continue;
            }
        };
        refused = 0;
        let call = Call::from_info(message.label, message.info, message.words);
        let handle = (call.handles != 0).then(|| gpu.buffer.received());
        let faute = refus(image::faute(call.label, call.words, false));
        if call.bytes != 0 {
            if let Some(handle) = handle {
                partage::fermer(handle);
            }
            answer(faute);
            continue;
        }
        if image::result(call.label, call.words, call.handles) {
            // Elle se relit, jusqu'à la prochaine demande prise.
            let own = outcome.filter(|(owner, _)| *owner == call.caller);
            answer(own.map_or([image::STATUS_BAD_REQUEST, 0, 0, 0], |(_, words)| words));
            // L'image est chez qui tient l'écran, et il la présente.
            #[cfg(feature = "essai-bloque")]
            if own.is_some()
                && let Some(objects) = gpu.seen.take()
            {
                let _ = quartz_rt::pause(1_000_000_000);
                for _ in 0..bloque::ROUNDS {
                    bloque::block(&mut gpu, objects);
                }
            }
            continue;
        }
        let Some(handle) = handle else {
            answer(faute);
            continue;
        };
        if let Some(Seance::Open(width, height)) =
            image::seance(call.label, call.words, call.handles)
        {
            let Some(asked) = seance::Demande::new(call.caller, handle, (width, height)) else {
                answer(refus(image::MOTIF_MEMOIRE));
                continue;
            };
            answer([image::STATUS_PENDING, 0, 0, 0]);
            outcome = None;
            // Une séance peut finir remplacée par une autre.
            let mut next = Some(asked);
            while let Some(asked) = next.take() {
                let owner = asked.owner();
                let end = seance::run(&mut gpu, asked);
                outcome = end.outcome.map(|words| (owner, words));
                next = end.next;
                if end.condamne {
                    leave(&mut gpu, outcome);
                }
            }
            continue;
        }
        let bytes = handle_info(handle, 0).map_or(0, |info| info.bytes);
        let size = match image::frame(call.label, call.words, call.handles, bytes) {
            Ok(size) => size,
            Err(status) => {
                partage::fermer(handle);
                answer(if status == image::STATUS_BAD_REQUEST {
                    faute
                } else {
                    [status, 0, 0, 0]
                });
                continue;
            }
        };
        // Des pages entières : ce que l'image demande, arrondi.
        let wanted = image::bytes(size.0, size.1)
            .div_ceil(4096)
            .saturating_mul(4096);
        let Some(mut out) = Partage::map(handle, wanted, false, false) else {
            answer(refus(image::MOTIF_MEMOIRE));
            continue;
        };
        answer([image::STATUS_PENDING, 0, 0, 0]);
        outcome = Some((call.caller, render(&mut gpu, size.0, size.1, &mut out)));
        // Projetée en écriture chez son client : même règle qu'un transfert.
        if !out.retirer() {
            let left = [image::STATUS_DEVICE, image::RESTE_PROJECTION, 0, 0];
            leave(&mut gpu, Some((call.caller, left)));
        }
    }
}
