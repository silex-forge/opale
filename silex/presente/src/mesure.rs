//! Pour `silex/essais/mesure.py` : ce que coûtent, vus du bureau, un appel,
//! une copie de surface, une image et sa présentation. Chaque phase finit par
//! `OP_KEEP`, où `opaled` (construit avec `essai-mesure`) dit où est passé son
//! temps. Jamais livré.

use basalte_sys::{ACCESS_READ, ACCESS_WRITE, Rights, handle_duplicate, memory_create};
use opale_scene::Rect;
use opale_silex::image::{self, pair, zone};
use quartz_rt::device::Region;
use quartz_rt::{Buffer, Line, Say, ScreenLink, rights, say};
use quartz_wire::{Words, gpu};

use crate::{CALL_NS, FRAME_NS, GPU, OPALED, PAGE, ask, fail, now};

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[used]
static TEST_BUILD: [u8; 41] = *b"QUARTZ-TEST-BUILD: presente essai-mesure\n";

const LINK_VA: u64 = 303 << 30;
const MIB: u64 = 1 << 20;
/// Ce qu'une copie porte au plus d'un coup dans la première phase, comme
/// Jaspe 0.85.0 ; la seconde prend tout le transfert.
const LENT: u64 = 8 * MIB;
/// Mesures d'une phase.
const TIMES: usize = 60;
const SURFACE: u32 = 1;
const OWNER: u32 = 7;

/// Les durées d'une phase, en microsecondes.
struct Durees {
    all: [u64; TIMES],
    count: usize,
}

impl Durees {
    const fn new() -> Self {
        Self {
            all: [0; TIMES],
            count: 0,
        }
    }

    fn time<R>(&mut self, work: impl FnOnce() -> R) -> R {
        let start = now().unwrap_or(0);
        let done = work();
        let micros = now().unwrap_or(0).saturating_sub(start) / 1000;
        if let Some(slot) = self.all.get_mut(self.count) {
            *slot = micros;
            self.count = self.count.saturating_add(1);
        }
        done
    }

    fn say(&mut self, what: &'static [u8]) {
        let Some(held) = self.all.get_mut(..self.count) else {
            return;
        };
        let first = held.first().copied().unwrap_or(0);
        let total: u64 = held.iter().sum();
        held.sort_unstable();
        let at = |rank: usize| held.get(rank).copied().unwrap_or(0);
        Line::new()
            .text(b"presente: ")
            .text(what)
            .text(b" x")
            .decimal(held.len() as u64)
            .text(b": first ")
            .decimal(first)
            .text(b", median ")
            .decimal(at(held.len() / 2))
            .text(b", worst ")
            .decimal(at(held.len().saturating_sub(1)))
            .text(b", total ")
            .decimal(total)
            .text(b" us\n")
            .say();
    }
}

/// Une demande et son issue, comme le bureau : prise, puis redemandée.
fn request(buffer: &mut Buffer, words: Words, given: Option<u64>) -> Words {
    if ask(buffer, words, given, CALL_NS) != Some([image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"request refused by opaled");
    }
    match ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS) {
        Some(outcome @ [image::STATUS_OK, ..]) => outcome,
        _ => fail(b"outcome refused by opaled"),
    }
}

/// Fait dire à `opaled` où est passé le temps depuis la dernière fois.
fn spent(buffer: &mut Buffer) {
    if ask(buffer, [image::OP_KEEP, 0, 0, 0], None, CALL_NS) != Some([image::STATUS_OK, 0, 0, 0]) {
        fail(b"session not kept");
    }
}

fn lend(buffer: &mut Buffer, memory: u64) {
    let wanted = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);
    let Ok(double) = handle_duplicate(memory, rights(wanted), 0, 0) else {
        fail(b"transfer not duplicated")
    };
    buffer.attach(double, wanted);
    let info = basalte_sys::message_info(0, 1, image::LABEL, false);
    let taken = buffer.call(
        OPALED,
        info,
        [image::OP_TRANSFER, LENT, 0, 0],
        Some(CALL_NS),
    );
    if !taken.is_ok_and(|answer| answer.words == [image::STATUS_PENDING, 0, 0, 0]) {
        fail(b"transfer refused by opaled");
    }
    if ask(buffer, [image::OP_RESULT, 0, 0, 0], None, FRAME_NS) != Some([image::STATUS_OK, 0, 0, 0])
    {
        fail(b"transfer refused by opaled");
    }
}

/// Peint tout l'écran dans la surface, par tranches de `slice` octets.
fn fill(
    buffer: &mut Buffer,
    link: &Region,
    (width, height): (u32, u32),
    slice: u64,
    names: (&'static [u8], &'static [u8]),
) {
    let stride = width.saturating_mul(4);
    let rows = u32::try_from(slice.checked_div(u64::from(stride)).unwrap_or(1)).unwrap_or(1);
    let (mut paint, mut copy) = (Durees::new(), Durees::new());
    let mut top = 0;
    while top < height {
        let part = rows.min(height.saturating_sub(top));
        paint.time(|| {
            let bytes = u64::from(stride).saturating_mul(u64::from(part));
            for at in (0..bytes).step_by(4) {
                link.write32(at, 0xFF20_4060);
            }
        });
        let y = i32::try_from(top).unwrap_or(0);
        let Some(zone) = zone(Rect::new(0, y, width, part)) else {
            fail(b"zone")
        };
        let words = [image::OP_UPDATE, pair(SURFACE, stride), zone, 0];
        copy.time(|| request(buffer, words, None));
        top = top.saturating_add(part);
    }
    paint.say(names.0);
    copy.say(names.1);
    spent(buffer);
}

/// Une image : la scène, le dessin, la présentation. Rend la génération.
fn frame(buffer: &mut Buffer, before: u32, (draw, show): (&mut Durees, &mut Durees)) -> u32 {
    let [_, name, zone, _] =
        draw.time(|| request(buffer, [image::OP_DRAW, u64::from(before), 0, 0], None));
    if name == 0 {
        fail(b"nothing new in a new image");
    }
    let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
    let shown = show.time(|| {
        let mut link = ScreenLink {
            endpoint: GPU,
            buffer,
            timeout: Some(CALL_NS),
        };
        gpu::show_blob(&mut link, half(name), gpu::unpack_rect(zone).as_slice())
    });
    if shown.is_err() {
        fail(b"output not shown");
    }
    half(name >> 32)
}

/// Mesure tout, puis garde l'écran : ne rend pas la main.
pub fn play(buffer: &mut Buffer, width: u32, height: u32) {
    let access = ACCESS_READ | ACCESS_WRITE;
    let (Ok(witness), Ok(memory)) = (memory_create(1), memory_create(LENT / PAGE)) else {
        fail(b"witness or transfer memory")
    };
    let Ok(link) = Region::map(memory, LINK_VA, LENT / PAGE, access) else {
        fail(b"transfer mapping")
    };
    let mut open = Durees::new();
    let given = Some(witness);
    let size = [image::OP_OPEN, u64::from(width), u64::from(height), 0];
    open.time(|| request(buffer, size, given));
    open.say(b"open");
    lend(buffer, memory);
    spent(buffer);

    let mut keep = Durees::new();
    for _ in 0..TIMES {
        keep.time(|| ask(buffer, [image::OP_RESULT, 0, 0, 0], None, CALL_NS));
    }
    keep.say(b"bare call");
    let words = [
        image::OP_SURFACE,
        pair(SURFACE, OWNER),
        pair(width, height),
        0,
    ];
    let mut surface = Durees::new();
    surface.time(|| request(buffer, words, None));
    surface.say(b"surface");
    spent(buffer);

    let size = (width, height);
    fill(buffer, &link, size, MIB, (b"paint 1 MiB", b"copy 1 MiB"));
    fill(buffer, &link, size, LENT, (b"paint 8 MiB", b"copy 8 MiB"));

    // Une seule couche : la surface, plein écran.
    for (at, word) in (0_u64..)
        .step_by(4)
        .zip([1, OWNER, 0, 0, width, height, 1, SURFACE, 255, 0])
    {
        link.write32(at, word);
    }
    let (mut draw, mut show) = (Durees::new(), Durees::new());
    let scene = [image::OP_SCENE, pair(1, 0), 0xFF00_0000, 0];
    request(buffer, scene, None);
    let mut last = frame(buffer, 0, (&mut draw, &mut show));
    draw.say(b"first draw");
    show.say(b"first show");
    spent(buffer);

    // Une ligne de texte qui change, puis tout l'écran.
    for (zone_of, count, names) in [
        (
            Rect::new(64, 64, 256, 24),
            TIMES,
            [
                b"copy 256x24" as &'static [u8],
                b"draw 256x24",
                b"show 256x24",
            ],
        ),
        (
            Rect::new(0, 0, width, 192),
            20,
            [b"copy strip", b"draw strip", b"show strip"],
        ),
    ] {
        let (mut copy, mut draw, mut show) = (Durees::new(), Durees::new(), Durees::new());
        let Some(place) = zone(zone_of) else {
            fail(b"zone")
        };
        let stride = zone_of.w.saturating_mul(4);
        let words = [image::OP_UPDATE, pair(SURFACE, stride), place, 0];
        for _ in 0..count {
            copy.time(|| request(buffer, words, None));
            last = frame(buffer, last, (&mut draw, &mut show));
        }
        copy.say(names[0]);
        draw.say(names[1]);
        show.say(names[2]);
        spent(buffer);
    }
    // Plein écran : la couche entière change d'opacité à chaque image.
    let (mut draw, mut show) = (Durees::new(), Durees::new());
    for rank in 0..20_u32 {
        link.write32(32, 200_u32.saturating_add(rank));
        request(buffer, scene, None);
        last = frame(buffer, last, (&mut draw, &mut show));
    }
    draw.say(b"draw all");
    show.say(b"show all");
    spent(buffer);
    say(b"presente: measured\n");
    loop {
        let _ = quartz_rt::pause(1_000_000_000);
    }
}
