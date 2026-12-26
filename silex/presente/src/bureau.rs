//! Pour le scénario `gpu-opale-bureau` : les images du bureau d'essai,
//! rendues par `opaled` dans des sorties de la carte et montrées sans
//! qu'un pixel passe par le processeur, chacune assez longtemps pour être
//! capturée. Jamais livré.

use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Rights, handle_duplicate, memory_create, memory_derive,
    memory_revoke, message_info,
};
use opale_rendu::Carte;
use opale_silex::bureau::{Bureau, IMAGES};
use opale_silex::dictee::{Canal, Dictee};
use opale_silex::garde::SILENCE_NS;
use opale_silex::image;
use opale_silex::remises::Issue;
use quartz_fb::RawRect;
use quartz_rt::device::Region;
use quartz_rt::{Buffer, Line, Say, ScreenLink, rights, say};
use quartz_wire::{Words, gpu};

use crate::{CALL_NS, FRAME_NS, GPU, LINK_VA, OPALED, PAGE, ask, fail};

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[used]
static TEST_BUILD: [u8; 41] = *b"QUARTZ-TEST-BUILD: presente essai-bureau\n";

/// Ce que l'écran montre avant et après la séance, et chaque image.
const HOLD_NS: u64 = 5_000_000_000;

const WIPE: Words = [image::OP_WIPE, 0, 0, 0];
const CLOSE: Words = [image::OP_CLOSE, 0, 0, 0];

/// Une demande à `opaled` et son issue ; l'état doit être bon.
fn request(buffer: &mut Buffer, words: Words, given: Option<u64>) -> Words {
    let taken = ask(buffer, words, given, CALL_NS);
    if taken != Some([image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"request refused by opaled");
    }
    settled(buffer)
}

/// L'issue de la dernière demande, bonne ; elle se relit à l'identique.
fn settled(buffer: &mut Buffer) -> Words {
    let first = ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS);
    let again = ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS);
    match first {
        Some(outcome @ [image::STATUS_OK, ..]) if again == first => outcome,
        _ => fail(b"outcome refused by opaled"),
    }
}

/// La mémoire de transfert, payée ici, et le chemin vers `opaled`.
struct Lien<'a> {
    buffer: &'a mut Buffer,
    transfer: &'a Region,
    bytes: u64,
}

impl Lien<'_> {
    /// Met la mémoire de transfert à zéro.
    fn erase(&mut self) -> bool {
        const ZEROS: [u8; 4096] = [0; 4096];
        (0..self.bytes)
            .step_by(ZEROS.len())
            .all(|at| self.transfer.store(at, &ZEROS))
    }
}

impl Canal for Lien<'_> {
    fn bytes(&self) -> u64 {
        self.bytes
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> Option<()> {
        self.transfer.store(offset, bytes).then_some(())
    }

    fn ask(&mut self, words: Words) -> Option<()> {
        request(self.buffer, words, None);
        Some(())
    }
}

/// Prête la mémoire de transfert, en lecture seule.
fn lend(buffer: &mut Buffer, memory: u64, bytes: u64) {
    let wanted = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);
    let Ok(double) = handle_duplicate(memory, rights(wanted), 0, 0) else {
        fail(b"transfer not duplicated")
    };
    buffer.attach(double, wanted);
    let info = message_info(0, 1, image::LABEL, false);
    let words = [image::OP_TRANSFER, bytes, 0, 0];
    let taken = buffer.call(OPALED, info, words, Some(CALL_NS));
    let pending = [image::STATUS_PENDING, 0, 0, 0];
    if !taken.is_ok_and(|answer| answer.words == pending) {
        fail(b"transfer refused by opaled");
    }
    settled(buffer);
}

/// Une séance vue d'ici : le bureau confié, la dernière image reçue, et ce
/// qu'elle est devenue.
struct Desk<'a> {
    dictee: Dictee<Lien<'a>>,
    desk: Bureau,
    before: Option<(u32, Issue)>,
    /// La ressource de la dernière image reçue.
    last: u32,
    /// La mémoire de transfert, et ses octets.
    memory: (u64, u64),
}

impl<'a> Desk<'a> {
    /// Ouvre une séance pour cet écran, prête la mémoire de transfert, et
    /// confie les surfaces du bureau d'essai.
    fn open(buffer: &'a mut Buffer, own: &'a Own, screen: RawRect) -> Self {
        let wanted = Rights::READ
            .union(Rights::WRITE)
            .union(Rights::MAP)
            .union(Rights::TRANSFER);
        let Ok(double) = handle_duplicate(own.witness, rights(wanted), 0, 0) else {
            fail(b"witness not duplicated")
        };
        let side = |value: i32| u32::try_from(value).unwrap_or(0);
        let size = (side(screen.x1), side(screen.y1));
        let words = [image::OP_OPEN, u64::from(size.0), u64::from(size.1), 0];
        let [_, budget, most, _] = request(buffer, words, Some(double));
        if most < image::bytes(size.0, size.1) || budget < most {
            fail(b"no room for a screen");
        }
        lend(buffer, own.memory, own.bytes);
        let link = Lien {
            buffer,
            transfer: &own.transfer,
            bytes: own.bytes,
        };
        let mut dictee = Dictee::new(link, size);
        let Ok(desk) = Bureau::new(&mut dictee) else {
            fail(b"desk not confided")
        };
        Self {
            dictee,
            desk,
            before: None,
            last: 0,
            memory: (own.memory, own.bytes),
        }
    }

    fn buffer(&mut self) -> &mut Buffer {
        self.dictee.canal().buffer
    }

    /// Change le bureau et demande son image : sa ressource, sa zone, sa
    /// durée. Elle est laissée tant qu'elle n'est pas montrée.
    fn draw(&mut self) -> (u32, u64, u64) {
        if self.desk.draw(&mut self.dictee).is_err()
            || self.dictee.scene(self.desk.scene()).is_none()
        {
            fail(b"desk not confided");
        }
        self.render()
    }

    /// Demande l'image de ce qui est confié.
    fn render(&mut self) -> (u32, u64, u64) {
        let (generation, issue) = match self.before {
            None => (0, 0),
            Some((generation, Issue::Montree)) => (generation, 0),
            Some((generation, Issue::Laissee)) => (generation, 1),
        };
        let words = [image::OP_DRAW, u64::from(generation), issue, 0];
        let [_, name, zone, micros] = request(self.buffer(), words, None);
        if name == 0 {
            fail(b"nothing new in a new image");
        }
        let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
        self.before = Some((half(name >> 32), Issue::Laissee));
        self.last = half(name);
        (half(name), zone, micros)
    }

    /// Fait montrer cette image ; rend les pixels changés.
    fn present(&mut self, resource: u32, zone: u64) -> u64 {
        let mut link = link(self.buffer());
        let zones = gpu::unpack_rect(zone);
        let Ok(shown) = gpu::show_blob(&mut link, resource, zones.as_slice()) else {
            fail(b"output not shown")
        };
        // La réponse du pilote dit la copie finie : la sortie se rend.
        self.before = self.before.map(|(last, _)| (last, Issue::Montree));
        shown.pixels
    }

    /// Demande l'image suivante, et la fait montrer.
    fn show(&mut self, rank: u32) {
        let (resource, zone, micros) = self.draw();
        let pixels = self.present(resource, zone);
        Line::new()
            .text(b"presente: desk image ")
            .decimal(u64::from(rank))
            .text(b" shown from resource ")
            .decimal(u64::from(resource))
            .text(b", ")
            .decimal(pixels)
            .text(b" pixels changed, rendered in ")
            .decimal(micros)
            .text(b" us\n")
            .say();
        let _ = quartz_rt::pause(HOLD_NS);
    }

    /// Le verrouillage : l'écran passe à l'image 2D, le moteur oublie tout
    /// sans que la séance ferme, puis tout est confié de nouveau.
    fn lock(&mut self, screen: RawRect) {
        let Some((old, _)) = self.before else {
            fail(b"no image before the lock")
        };
        let last = self.last;
        // L'ordre du bureau : effacer sa mémoire, demander l'oubli, présenter
        // sans attendre l'issue, et la prendre ensuite. L'écran garde la
        // dernière image jusqu'à cette présentation.
        if !self.dictee.canal().erase() {
            fail(b"transfer not erased");
        }
        if ask(self.buffer(), WIPE, None, CALL_NS) != Some([image::STATUS_PENDING, 0, 0, 0]) {
            fail(b"wipe not taken");
        }
        if gpu::present(&mut link(self.buffer()), &[screen]).is_err() {
            fail(b"present at the lock");
        }
        let wiped = settled(self.buffer());
        let [_, first, ..] = wiped;
        match gpu::show_blob(&mut link(self.buffer()), last, &[]) {
            Err(gpu::Error::Refused(gpu::STATUS_BLOB_TAKEN)) => {}
            _ => fail(b"forgotten image still shown"),
        }
        say(b"presente: locked, everything forgotten\n");
        let _ = quartz_rt::pause(HOLD_NS);
        // L'image d'avant ne se règle plus, la mémoire de transfert est
        // rendue, et les vieux numéros ne nomment plus rien. Tout cela se
        // refuse aussitôt, et l'issue de l'oubli se relit encore.
        for (words, motif) in [
            (
                [image::OP_DRAW, u64::from(old), 0, 0],
                image::MOTIF_GENERATION,
            ),
            ([image::OP_FORGET, 2, 0, 0], image::MOTIF_NUMERO),
            ([image::OP_SCENE, 1, 0xFF00_0000, 0], image::MOTIF_TRANSFERT),
        ] {
            let refused = Some([image::STATUS_BAD_REQUEST, motif, 0, 0]);
            if ask(self.buffer(), words, None, CALL_NS) != refused {
                fail(b"something confided before the lock is still known");
            }
        }
        if settled(self.buffer()) != wiped {
            fail(b"outcome lost to a refusal");
        }
        // Ce que le moteur a encore à montrer : rien, du noir partout.
        self.before = None;
        let (resource, zone, _) = self.render();
        let new = self.before.is_some_and(|(new, _)| u64::from(new) >= first);
        if !new || first <= u64::from(old) {
            fail(b"generation given twice");
        }
        self.present(resource, zone);
        Line::new()
            .text(b"presente: nothing left to show from resource ")
            .decimal(u64::from(resource))
            .text(b"\n")
            .say();
        let _ = quartz_rt::pause(HOLD_NS);
        // Déverrouillé : tout est confié de nouveau, sans rouvrir.
        let (memory, bytes) = self.memory;
        lend(self.buffer(), memory, bytes);
        if self.dictee.wipe().is_err() {
            fail(b"forgotten twice");
        }
        lend(self.buffer(), memory, bytes);
        self.before = None;
        if self.desk.repaint(&mut self.dictee).is_err() {
            fail(b"desk not confided again");
        }
        let rank = self.desk.next();
        let (resource, zone, _) = self.draw();
        self.present(resource, zone);
        Line::new()
            .text(b"presente: unlocked on desk image ")
            .decimal(u64::from(rank))
            .text(b"\n")
            .say();
        let _ = quartz_rt::pause(HOLD_NS);
    }
}

fn link(buffer: &mut Buffer) -> ScreenLink<'_> {
    ScreenLink {
        endpoint: GPU,
        buffer,
        timeout: Some(CALL_NS),
    }
}

/// L'image 2D, présentée après l'image neutre du pilote.
fn again(buffer: &mut Buffer, screen: RawRect) {
    let _ = quartz_rt::pause(HOLD_NS);
    if gpu::present(&mut link(buffer), &[screen]).is_err() {
        fail(b"present after a session");
    }
    say(b"presente: own image presented again\n");
    let _ = quartz_rt::pause(HOLD_NS);
}

/// Les deux sorties dehors : une demande de plus est refusée sans rien
/// changer, et rendre la plus récente suffit, l'autre étant encore lue.
fn unordered(desk: &mut Desk<'_>) {
    let kept = desk.before.take();
    let (newest, ..) = desk.draw();
    let last = desk.before.take();
    for _ in 0..2 {
        let more = [image::OP_DRAW, 0, 0, 0];
        if ask(desk.buffer(), more, None, CALL_NS) != Some([image::STATUS_BUSY, 0, 0, 0]) {
            fail(b"third output given");
        }
    }
    desk.before = last;
    let (again, ..) = desk.draw();
    if again != newest || kept.is_none() {
        fail(b"output given back not used again");
    }
    say(b"presente: newest output given back first, used again\n");
}

/// Ce que ce processus paie et prête : son témoin de vie, et la mémoire de
/// transfert.
struct Own {
    witness: u64,
    memory: u64,
    transfer: Region,
    bytes: u64,
}

impl Own {
    /// Une mémoire dérivée de `source`, celle de transfert, que ce processus
    /// peut reprendre ; le double qu'il en prête ne porte pas ce droit.
    fn revocable(&self, source: u64) -> u64 {
        let wanted = Rights::READ
            .union(Rights::MAP)
            .union(Rights::TRANSFER)
            .union(Rights::DUPLICATE)
            .union(Rights::REVOKE);
        let pages = self.bytes / PAGE;
        let Ok(derived) = memory_derive(source, 0, pages, rights(wanted), 0) else {
            fail(b"transfer not derived")
        };
        derived
    }

    fn new(screen: RawRect) -> Self {
        let side = |value: i32| u32::try_from(value).unwrap_or(0);
        let pages = image::bytes(side(screen.x1), side(screen.y1)).div_ceil(PAGE);
        let (Ok(witness), Ok(memory)) = (memory_create(1), memory_create(pages)) else {
            fail(b"witness or transfer memory")
        };
        let access = ACCESS_READ | ACCESS_WRITE;
        let Ok(transfer) = Region::map(memory, LINK_VA, pages, access) else {
            fail(b"transfer mapping")
        };
        Self {
            witness,
            memory,
            transfer,
            bytes: pages.saturating_mul(PAGE),
        }
    }
}

/// La mémoire de transfert reprise sous le moteur, d'abord sans qu'il y
/// touche, puis juste avant de lui demander de la lire.
fn taken_back(buffer: &mut Buffer, mut own: Own, screen: RawRect) {
    let source = own.memory;
    let revoke = |memory| {
        if memory_revoke(memory).is_err() {
            fail(b"transfer not taken back");
        }
    };
    let first = own.revocable(source);
    let second = own.revocable(source);
    own.memory = first;
    let mut desk = Desk::open(buffer, &own, screen);
    desk.show(0);
    // Sans rien lire : tout oublier est vrai, et la séance continue.
    revoke(first);
    if desk.dictee.wipe().is_err() {
        fail(b"wipe refused after the memory was taken back");
    }
    say(b"presente: memory taken back untouched, session goes on\n");
    lend(desk.buffer(), second, own.bytes);
    desk.before = None;
    if desk.desk.repaint(&mut desk.dictee).is_err() {
        fail(b"desk not confided again");
    }
    desk.show(1);
    revoke(second);
    say(b"presente: memory taken back, renderer asked to read it\n");
    // Prise ou non, la demande n'a pas d'issue : le moteur est mort.
    let scene = [image::OP_SCENE, 1, 0xFF00_0000, 0];
    let _ = ask(desk.buffer(), scene, None, CALL_NS);
    if ask(desk.buffer(), [image::OP_RESULT, 0, 0, 0], None, FRAME_NS).is_some() {
        fail(b"renderer alive after reading a memory taken back");
    }
    say(b"presente: desk left by its renderer\n");
    again(buffer, screen);
}

pub fn play(buffer: &mut Buffer, screen: RawRect) {
    let _ = quartz_rt::pause(HOLD_NS);
    let own = Own::new(screen);
    if cfg!(feature = "essai-reprise") {
        taken_back(buffer, own, screen);
        return;
    }
    let mut desk = Desk::open(buffer, &own, screen);
    for rank in 0..IMAGES {
        desk.show(rank);
    }
    // Rien n'a changé : rien à montrer, et rien de pris.
    let Some((shown, _)) = desk.before.take() else {
        fail(b"no image shown")
    };
    let same = [image::OP_DRAW, u64::from(shown), 0, 0];
    if request(desk.buffer(), same, None) != [image::STATUS_OK, 0, 0, 0] {
        fail(b"an image of nothing new");
    }
    // Le moteur écrit dans ses deux sorties, et personne ne présente :
    // l'écran ne doit pas changer.
    let (left, ..) = desk.draw();
    desk.draw();
    say(b"presente: two more images drawn, none presented\n");
    // La première, rendue sans être montrée, est reprise par le moteur : le
    // pilote refuse de la montrer.
    match gpu::show_blob(&mut link(desk.buffer()), left, &[]) {
        Err(gpu::Error::Refused(gpu::STATUS_BLOB_TAKEN)) => {
            say(b"presente: output taken back is refused\n");
        }
        _ => fail(b"output taken back still shown"),
    }
    unordered(&mut desk);
    // Un bureau immobile garde sa séance.
    if ask(desk.buffer(), [image::OP_KEEP, 0, 0, 0], None, CALL_NS)
        != Some([image::STATUS_OK, 0, 0, 0])
    {
        fail(b"session not kept");
    }
    let _ = quartz_rt::pause(HOLD_NS);
    desk.lock(screen);
    // Fermée : l'écran est à l'image neutre du pilote, jusqu'à ce que son
    // détenteur présente.
    request(buffer, CLOSE, None);
    say(b"presente: desk closed\n");
    again(buffer, screen);
    // Une séance où ce processus vit, mais ne dit plus rien : le moteur la
    // ferme de lui-même, et l'écran perd son image.
    let mut desk = Desk::open(buffer, &own, screen);
    desk.show(IMAGES);
    let _ = quartz_rt::pause(SILENCE_NS);
    let refused = Some([image::STATUS_BAD_REQUEST, 0, 0, 0]);
    if ask(buffer, [image::OP_KEEP, 0, 0, 0], None, CALL_NS) != refused {
        fail(b"silent session kept");
    }
    say(b"presente: silent desk closed by its renderer\n");
    again(buffer, screen);
    // Une dernière séance, dont le moteur meurt à la fermeture
    // (`opaled` construit avec `essai-bureau`) sans rien rendre.
    let mut desk = Desk::open(buffer, &own, screen);
    desk.show(IMAGES.saturating_add(1));
    let _ = ask(buffer, CLOSE, None, CALL_NS);
    say(b"presente: desk left by its renderer\n");
    again(buffer, screen);
}
