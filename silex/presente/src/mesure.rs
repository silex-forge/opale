//! Pour `silex/essais/mesure.py` : ce que coûtent, vus du bureau, un appel,
//! une copie de surface, une image et sa présentation. Chaque phase finit par
//! `OP_KEEP`, où `opaled` (construit avec `essai-mesure`) dit où est passé son
//! temps. Jamais livré.

use alloc::vec::Vec;

use basalte_sys::{ACCESS_READ, ACCESS_WRITE, Rights, handle_duplicate, memory_create};
#[cfg(not(feature = "essai-mort"))]
use opale_memoire::Refus;
use opale_scene::Rect;
use opale_silex::image::{self, pair, zone};
use quartz_rt::device::Region;
use quartz_rt::{Buffer, Line, Say, ScreenLink, rights, say};
use quartz_wire::{Words, gpu};

use crate::partage::Peinte;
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
/// La surface partagée.
pub const SHARED: u32 = 2;
pub const OWNER: u32 = 7;

/// Le temps laissé au banc pour capturer l'écran, l'image en place.
const TENUE_NS: u64 = 4_000_000_000;

/// Les durées d'une phase, en microsecondes. La médiane d'un nombre pair de
/// mesures est la plus haute des deux centrales, pas leur moyenne.
pub struct Durees {
    all: [u64; TIMES],
    count: usize,
}

impl Durees {
    pub const fn new() -> Self {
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
pub fn request(buffer: &mut Buffer, words: Words, given: Option<u64>) -> Words {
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
pub fn frame(buffer: &mut Buffer, before: u32, (draw, show): (&mut Durees, &mut Durees)) -> u32 {
    let [_, name, zone, _] =
        draw.time(|| request(buffer, [image::OP_DRAW, u64::from(before), 0, 0], None));
    if name == 0 {
        fail(b"nothing new in a new image");
    }
    let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
    show.time(|| montrer(buffer, half(name), zone));
    half(name >> 32)
}

/// Fait montrer cette zone de cette sortie.
pub fn montrer(buffer: &mut Buffer, resource: u32, zone: u64) {
    let mut link = ScreenLink {
        endpoint: GPU,
        buffer,
        timeout: Some(CALL_NS),
    };
    if gpu::show_blob(&mut link, resource, gpu::unpack_rect(zone).as_slice()).is_err() {
        fail(b"output not shown");
    }
}

/// Partage la surface `number` ; rien si `opaled` refuse.
pub fn share(buffer: &mut Buffer, number: u32, size: (u32, u32)) -> Option<Peinte> {
    let words = [image::OP_SHARE, u64::from(number), 0, 0];
    if ask(buffer, words, None, CALL_NS) != Some([image::STATUS_PENDING, 0, 0, 0]) {
        return None;
    }
    buffer.accept(1);
    let info = basalte_sys::message_info(0, 0, image::LABEL, false);
    let words = [image::OP_RESULT, 0, 0, 0];
    let answer = buffer.call(OPALED, info, words, Some(FRAME_NS)).ok()?;
    buffer.accept(0);
    let handle = (answer.info >> 9 & 7 == 1).then(|| buffer.received())?;
    Peinte::new(answer.words, handle, size)
}

/// Ce que coûte à un bureau une image dont `zone` a changé, **d'un bout à
/// l'autre** : de son premier pixel copié hors de sa mémoire à la réponse du
/// pilote qui la montre. La même mesure sert la copie et le partage : même
/// taille de surface, même scène d'une couche opaque plein écran, mêmes pixels
/// neufs à chaque image. Les composer (`recolorier`) n'est pas compté : c'est le
/// même travail des deux côtés.
fn bout_en_bout(
    buffer: &mut Buffer,
    (pixels, width): (&mut [u32], u32),
    (zone, count, colour): (Rect, usize, u32),
    last: &mut u32,
    (what, mut bring): (&'static [u8], impl FnMut(&mut Buffer, &[u32], usize)),
) {
    let mut whole = Durees::new();
    for rank in 0..count {
        let ink = colour.wrapping_add(u32::try_from(rank).unwrap_or(0));
        recolorier(pixels, width, zone, ink);
        whole.time(|| {
            bring(buffer, pixels, rank);
            let unused = (&mut Durees::new(), &mut Durees::new());
            *last = frame(buffer, *last, unused);
        });
    }
    whole.say(what);
    spent(buffer);
}

/// Une couleur dans les colonnes et les lignes de cette zone. Rien d'autre :
/// tout recolorier viderait les caches entre deux images, ce qu'aucun bureau ne
/// fait.
fn recolorier(pixels: &mut [u32], width: u32, zone: Rect, ink: u32) {
    let side = |side: u32| usize::try_from(side).unwrap_or(usize::MAX);
    let place = |at: i32| usize::try_from(at).unwrap_or(usize::MAX);
    let rows = pixels.chunks_exact_mut(side(width).max(1));
    for row in rows.skip(place(zone.y)).take(side(zone.h)) {
        for pixel in row.iter_mut().skip(place(zone.x)).take(side(zone.w)) {
            *pixel = ink;
        }
    }
}

/// Copie cette zone de `pixels` dans la surface copiée, comme un bureau : par
/// la mémoire de transfert, en autant de demandes qu'il en faut.
fn copier(buffer: &mut Buffer, link: &Region, (pixels, width): (&[u32], u32), whole: Rect) {
    let stride = whole.w.saturating_mul(4);
    let rows = LENT.checked_div(u64::from(stride)).unwrap_or(1);
    let rows = u32::try_from(rows).unwrap_or(1).max(1);
    let side = |side: u32| usize::try_from(side).unwrap_or(usize::MAX);
    let place = |at: i32| usize::try_from(at).unwrap_or(usize::MAX);
    let mut lines = pixels
        .chunks_exact(side(width).max(1))
        .skip(place(whole.y))
        .take(side(whole.h));
    let mut top = 0;
    while top < whole.h {
        let part = rows.min(whole.h.saturating_sub(top));
        let taken = lines.by_ref().take(side(part));
        let cells = taken.flat_map(|row| row.iter().skip(place(whole.x)).take(side(whole.w)));
        for (at, pixel) in (0_u64..).step_by(4).zip(cells) {
            link.write32(at, *pixel);
        }
        let y = whole.y.saturating_add(i32::try_from(top).unwrap_or(0));
        let Some(place) = zone(Rect::new(whole.x, y, whole.w, part)) else {
            fail(b"zone")
        };
        let words = [image::OP_UPDATE, pair(SURFACE, stride), place, 0];
        request(buffer, words, None);
        top = top.saturating_add(part);
    }
}

/// Garde l'image en place le temps que le banc la juge, séance tenue.
fn tenir(buffer: &mut Buffer, what: &'static [u8]) {
    let hold = |state: &'static [u8]| {
        Line::new()
            .text(b"presente: held ")
            .text(what)
            .text(state)
            .say();
    };
    hold(b"\n");
    let end = now().unwrap_or(0).saturating_add(TENUE_NS);
    while now().is_some_and(|now| now < end) {
        spent(buffer);
        let _ = quartz_rt::pause(200_000_000);
    }
    hold(b" over\n");
}

/// Les pixels d'un bureau, tout l'écran.
fn composes((width, height): (u32, u32)) -> Vec<u32> {
    let count = usize::try_from(u64::from(width).saturating_mul(u64::from(height)));
    alloc::vec![0xFF60_4020_u32; count.unwrap_or(0)]
}

/// La zone d'une ligne de texte.
const LIGNE: Rect = Rect::new(64, 64, 256, 24);

/// Une surface partagée de tout l'écran, seule dans la scène ; rien si `opaled`
/// refuse.
fn seule(buffer: &mut Buffer, link: &Region, size: (u32, u32)) -> Option<Peinte> {
    let (width, height) = size;
    let words = [
        image::OP_SURFACE,
        pair(SHARED, OWNER),
        pair(width, height),
        0,
    ];
    request(buffer, words, None);
    let mut open = Durees::new();
    let Some(held) = open.time(|| share(buffer, SHARED, size)) else {
        say(b"presente: share refused\n");
        return None;
    };
    open.say(b"share");
    for (at, word) in (0_u64..)
        .step_by(4)
        .zip([1, OWNER, 0, 0, width, height, 1, SHARED, 255, 0])
    {
        link.write32(at, word);
    }
    let scene = [image::OP_SCENE, pair(1, 0), 0xFF00_0000, 0];
    request(buffer, scene, None);
    Some(held)
}

/// Les mêmes images, peintes dans une surface partagée ; puis ses tampons sont
/// rendus et redemandés, et la surface oubliée : le client doit y survivre.
#[cfg(not(feature = "essai-mort"))]
fn shared(
    buffer: &mut Buffer,
    (held, mut pixels): (Peinte, Vec<u32>),
    (width, height): (u32, u32),
    mut last: u32,
) {
    let size = (width, height);
    let mut tampon = 0;
    let mut colour = 0xFF50_3020_u32;
    for (zone, count, names) in [
        (
            Rect::new(0, 0, width, height),
            20,
            [
                b"shared paint all" as &'static [u8],
                b"shared damage all",
                b"shared draw all",
                b"shared show all",
            ],
        ),
        (
            Rect::new(0, 0, width, 192),
            20,
            [
                b"shared paint strip",
                b"shared damage strip",
                b"shared draw strip",
                b"shared show strip",
            ],
        ),
        (
            LIGNE,
            TIMES,
            [
                b"shared paint 256x24",
                b"shared damage 256x24",
                b"shared draw 256x24",
                b"shared show 256x24",
            ],
        ),
    ] {
        let mut times = [const { Durees::new() }; 4];
        let [paint, damage, draw, show] = &mut times;
        colour = colour.wrapping_add(0x0010_1000);
        for rank in 0..count {
            // Une couleur par image : le banc juge la dernière de chaque zone.
            let ink = colour.wrapping_add(u32::try_from(rank).unwrap_or(0));
            recolorier(&mut pixels, width, zone, ink);
            if paint
                .time(|| held.paint(tampon, zone, &pixels, width))
                .is_err()
            {
                fail(b"shared surface not painted");
            }
            let Some(words) = Peinte::said(SHARED, tampon, zone) else {
                fail(b"zone")
            };
            let said = damage.time(|| ask(buffer, words, None, CALL_NS));
            if said != Some([image::STATUS_OK, 0, 0, 0]) {
                fail(b"painted zone refused by opaled");
            }
            last = frame(buffer, last, (draw, show));
            tampon ^= 1;
        }
        for (times, name) in times.iter_mut().zip(names) {
            times.say(name);
        }
        spent(buffer);
    }
    // Le même parcours que la copie, dans ses tampons à elle.
    let whole = Rect::new(0, 0, width, height);
    for (zone, count, colour, what) in [
        (whole, 20, 0xFF90_2010, b"whole shared all" as &'static [u8]),
        (LIGNE, TIMES, 0xFF20_9010, b"whole shared 256x24"),
    ] {
        let bring = |buffer: &mut Buffer, pixels: &[u32], rank: usize| {
            let tampon = u32::from(!rank.is_multiple_of(2));
            let said = Peinte::said(SHARED, tampon, zone);
            if held.paint(tampon, zone, pixels, width).is_err()
                || said.and_then(|words| ask(buffer, words, None, CALL_NS))
                    != Some([image::STATUS_OK, 0, 0, 0])
            {
                fail(b"shared surface not painted");
            }
        };
        let drawn = (pixels.as_mut_slice(), width);
        bout_en_bout(
            buffer,
            drawn,
            (zone, count, colour),
            &mut last,
            (what, bring),
        );
    }
    tenir(buffer, b"shared");
    // Recouverte, la surface rend ses tampons, puis les redemande : son image
    // est restée, seule la zone repeinte change.
    let (mut give, mut again) = (Durees::new(), Durees::new());
    let words = [image::OP_UNSHARE, u64::from(SHARED), 0, 0];
    // Le premier tour suit plusieurs secondes sans image : la carte de l'hôte
    // s'est peut-être assoupie, ce que les suivants ne paient pas.
    let mut held = held;
    for _ in 0..5 {
        give.time(|| request(buffer, words, None));
        if held.paint(0, whole, &pixels, width) != Err(Refus::Reprise) {
            fail(b"buffers given back were painted");
        }
        drop(held);
        held = match again.time(|| share(buffer, SHARED, size)) {
            Some(new) => new,
            None => fail(b"buffers not given again"),
        };
    }
    give.say(b"shared give back");
    again.say(b"shared again");
    // D'une couleur jamais vue : l'image de la copie d'avant ne peut pas passer
    // pour celle-ci.
    let zone = LIGNE;
    recolorier(&mut pixels, width, zone, 0xFF10_80C0);
    let said = Peinte::said(SHARED, 0, zone);
    if held.paint(0, zone, &pixels, width).is_err()
        || said.and_then(|words| ask(buffer, words, None, CALL_NS))
            != Some([image::STATUS_OK, 0, 0, 0])
    {
        fail(b"buffers given again not painted");
    }
    frame(buffer, last, (&mut Durees::new(), &mut Durees::new()));
    // Plus de couche, puis plus de surface : la mémoire est reprise.
    request(buffer, [image::OP_SCENE, 0, 0xFF00_0000, 0], None);
    request(buffer, [image::OP_FORGET, u64::from(SHARED), 0, 0], None);
    if held.paint(0, whole, &pixels, width) != Err(Refus::Reprise) {
        fail(b"a memory taken back was painted");
    }
    say(b"presente: shared memory taken back, survived\n");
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
            LIGNE,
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
    // La couche redevient opaque : la scène même qu'aura la surface partagée.
    link.write32(32, 255);
    request(buffer, scene, None);
    let mut pixels = composes(size);
    for (zone, count, colour, what) in [
        (
            Rect::new(0, 0, width, height),
            20,
            0xFF90_2010,
            b"whole copy all" as &'static [u8],
        ),
        (LIGNE, TIMES, 0xFF20_9010, b"whole copy 256x24"),
    ] {
        let bring = |buffer: &mut Buffer, pixels: &[u32], _: usize| {
            copier(buffer, &link, (pixels, width), zone);
        };
        let drawn = (pixels.as_mut_slice(), width);
        bout_en_bout(
            buffer,
            drawn,
            (zone, count, colour),
            &mut last,
            (what, bring),
        );
    }
    tenir(buffer, b"copy");
    if let Some(surface) = seule(buffer, &link, size) {
        let surface = (surface, pixels);
        #[cfg(feature = "essai-mort")]
        crate::hostile::play(buffer, surface, last, size);
        #[cfg(not(feature = "essai-mort"))]
        shared(buffer, surface, size, last);
    }
    say(b"presente: measured\n");
    loop {
        let _ = quartz_rt::pause(1_000_000_000);
    }
}
