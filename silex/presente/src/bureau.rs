//! Pour le scénario `gpu-opale-bureau` : les images du bureau d'essai,
//! rendues par `opaled` dans des sorties de la carte et montrées sans
//! qu'un pixel passe par le processeur, chacune assez longtemps pour être
//! capturée. Jamais livré.

use basalte_sys::{Rights, handle_duplicate, memory_create};
use opale_silex::garde::SILENCE_NS;
use opale_silex::image;
use opale_silex::remises::Issue;
use quartz_fb::RawRect;
use quartz_rt::{Buffer, Line, Say, ScreenLink, rights, say};
use quartz_wire::{Words, gpu};

use crate::{CALL_NS, FRAME_NS, GPU, ask, fail};

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[used]
static TEST_BUILD: [u8; 41] = *b"QUARTZ-TEST-BUILD: presente essai-bureau\n";

/// Ce que l'écran montre avant et après la séance, et chaque image.
const HOLD_NS: u64 = 5_000_000_000;

const CLOSE: Words = [image::OP_CLOSE, 0, 0, 0];

/// Une demande à `opaled` et son issue ; l'état doit être bon.
fn request(buffer: &mut Buffer, words: Words, given: Option<u64>) -> Words {
    let taken = ask(buffer, words, given, CALL_NS);
    if taken != Some([image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"request refused by opaled");
    }
    match ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS) {
        Some(outcome @ [image::STATUS_OK, ..]) => outcome,
        _ => fail(b"outcome refused by opaled"),
    }
}

/// Une séance vue d'ici : la dernière image reçue, et ce qu'elle est
/// devenue.
struct Desk<'a> {
    buffer: &'a mut Buffer,
    before: Option<(u32, Issue)>,
}

impl<'a> Desk<'a> {
    /// Ouvre une séance pour cet écran ; rend aussi son nombre d'images.
    fn open(buffer: &'a mut Buffer, witness: u64, screen: RawRect) -> (Self, u64) {
        let wanted = Rights::READ
            .union(Rights::WRITE)
            .union(Rights::MAP)
            .union(Rights::TRANSFER);
        let Ok(double) = handle_duplicate(witness, rights(wanted), 0, 0) else {
            fail(b"witness not duplicated")
        };
        let side = |value: i32| u64::try_from(value).unwrap_or(0);
        let words = [image::OP_OPEN, side(screen.x1), side(screen.y1), 0];
        let [_, images, ..] = request(buffer, words, Some(double));
        let before = None;
        (Self { buffer, before }, images)
    }

    /// Demande l'image suivante : sa ressource, sa zone, sa durée. Elle est
    /// laissée tant qu'elle n'est pas montrée.
    fn draw(&mut self) -> (u32, u64, u64) {
        let (generation, issue) = match self.before {
            None => (0, 0),
            Some((generation, Issue::Montree)) => (generation, 0),
            Some((generation, Issue::Laissee)) => (generation, 1),
        };
        let words = [image::OP_DRAW, u64::from(generation), issue, 0];
        let [_, name, zone, micros] = request(self.buffer, words, None);
        let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
        self.before = Some((half(name >> 32), Issue::Laissee));
        (half(name), zone, micros)
    }

    /// Demande l'image suivante, et la fait montrer.
    fn show(&mut self, rank: u64) {
        let (resource, zone, micros) = self.draw();
        let mut link = link(self.buffer);
        let zones = gpu::unpack_rect(zone);
        let Ok(shown) = gpu::show_blob(&mut link, resource, zones.as_slice()) else {
            fail(b"output not shown")
        };
        // La réponse du pilote dit la copie finie : la sortie se rend.
        self.before = self.before.map(|(last, _)| (last, Issue::Montree));
        Line::new()
            .text(b"presente: desk image ")
            .decimal(rank)
            .text(b" shown from resource ")
            .decimal(u64::from(resource))
            .text(b", ")
            .decimal(shown.pixels)
            .text(b" pixels changed, rendered in ")
            .decimal(micros)
            .text(b" us\n")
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
        if ask(desk.buffer, more, None, CALL_NS) != Some([image::STATUS_BUSY, 0, 0, 0]) {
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

pub fn play(buffer: &mut Buffer, screen: RawRect) {
    let _ = quartz_rt::pause(HOLD_NS);
    // Le témoin de vie de ce processus : une page qu'il paie.
    let Ok(witness) = memory_create(1) else {
        fail(b"witness")
    };
    let (mut desk, images) = Desk::open(buffer, witness, screen);
    for rank in 0..images {
        desk.show(rank);
    }
    // Le moteur écrit dans ses deux sorties, et personne ne présente :
    // l'écran ne doit pas changer.
    let (left, ..) = desk.draw();
    desk.draw();
    say(b"presente: two more images drawn, none presented\n");
    // La première, rendue sans être montrée, est reprise par le moteur : le
    // pilote refuse de la montrer.
    match gpu::show_blob(&mut link(desk.buffer), left, &[]) {
        Err(gpu::Error::Refused(gpu::STATUS_BLOB_TAKEN)) => {
            say(b"presente: output taken back is refused\n");
        }
        _ => fail(b"output taken back still shown"),
    }
    unordered(&mut desk);
    // Un bureau immobile garde sa séance.
    if ask(desk.buffer, [image::OP_KEEP, 0, 0, 0], None, CALL_NS)
        != Some([image::STATUS_OK, 0, 0, 0])
    {
        fail(b"session not kept");
    }
    let _ = quartz_rt::pause(HOLD_NS);
    // Fermée : l'écran est à l'image neutre du pilote, jusqu'à ce que son
    // détenteur présente.
    request(buffer, CLOSE, None);
    say(b"presente: desk closed\n");
    again(buffer, screen);
    // Une séance où ce processus vit, mais ne dit plus rien : le moteur la
    // ferme de lui-même, et l'écran perd son image.
    let (mut desk, _) = Desk::open(buffer, witness, screen);
    desk.show(images);
    let _ = quartz_rt::pause(SILENCE_NS);
    let refused = Some([image::STATUS_BAD_REQUEST, 0, 0, 0]);
    if ask(buffer, [image::OP_KEEP, 0, 0, 0], None, CALL_NS) != refused {
        fail(b"silent session kept");
    }
    say(b"presente: silent desk closed by its renderer\n");
    again(buffer, screen);
    // Une dernière séance, dont le moteur meurt à la fermeture
    // (`opaled` construit avec `essai-bureau`) sans rien rendre.
    let (mut desk, _) = Desk::open(buffer, witness, screen);
    desk.show(images.saturating_add(1));
    let _ = ask(buffer, CLOSE, None, CALL_NS);
    say(b"presente: desk left by its renderer\n");
    again(buffer, screen);
}
