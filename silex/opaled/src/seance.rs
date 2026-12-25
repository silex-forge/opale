//! Une séance : la carte reste ouverte d'une image à l'autre, et chaque
//! image est dans une sortie que le pilote graphique montre telle quelle.

use basalte_sys::{handle_close, receive};
use opale_silex::bureau::{Bureau, IMAGES};
use opale_silex::image::{
    self, STATUS_BAD_REQUEST, STATUS_DEVICE, STATUS_OK, STATUS_PENDING, Seance,
};
use opale_silex::porteur::Porteur;
use opale_vulkan::CarteVulkan;
use quartz_fb::RawRect;
use quartz_rt::{Line, Say, say};
use quartz_wire::gpu::pack_rect;
use quartz_wire::{Call, Words};

use crate::{BUDGET, ENDPOINT, Gpu, STAGING, answer, now, open};

/// Sorties : l'une à l'écran, l'autre où la carte écrit.
const OUTPUTS: usize = 2;

type Carte<'a, 'b> = CarteVulkan<&'a mut Porteur<&'b mut Gpu>>;

const DEVICE: Words = [STATUS_DEVICE, 0, 0, 0];

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[cfg(feature = "essai-bureau")]
#[used]
static TEST_BUILD: [u8; 39] = *b"QUARTZ-TEST-BUILD: opaled essai-bureau\n";

/// La deuxième séance fermée est celle dont le service meurt.
#[cfg(feature = "essai-bureau")]
fn die_on_second() {
    use core::sync::atomic::{AtomicBool, Ordering};
    static CLOSED: AtomicBool = AtomicBool::new(false);
    if CLOSED.swap(true, Ordering::Relaxed) {
        say(b"opaled: dies with its image on screen\n");
        basalte_sys::process_exit(1);
    }
}

/// Joue une séance, de l'ouverture à la fermeture. Rend les mots de sa
/// dernière issue ; tout ce qu'elle tenait est rendu à la carte.
pub fn run(gpu: &mut Gpu, lifeline: u64, size: (u32, u32)) -> Words {
    let outcome = match open(gpu, lifeline) {
        Ok(mut porteur) => play(&mut porteur, size),
        Err(refused) => return refused,
    };
    // Redire bonjour ferme l'ancienne session : le pilote remontre l'image
    // du détenteur de l'écran, puis rend les sorties.
    let _ = gpu.hello(lifeline);
    say(b"opaled: session closed, outputs given back\n");
    outcome
}

fn play(porteur: &mut Porteur<&mut Gpu>, size: (u32, u32)) -> Words {
    let Some((mut carte, mut bureau)) = install(porteur, size) else {
        say(b"opaled: session refused by the card\n");
        return DEVICE;
    };
    let mut outcome = Some([STATUS_OK, u64::from(IMAGES), 0, 0]);
    loop {
        carte.transport().pilote().buffer.accept(0);
        let Ok(message) = receive(ENDPOINT, u64::MAX) else {
            continue;
        };
        let call = Call::from_info(message.label, message.info, message.words);
        if call.handles != 0 {
            let _ = handle_close(carte.transport().pilote().buffer.received());
        }
        let refused = [STATUS_BAD_REQUEST, 0, 0, 0];
        if image::result(call.label, call.words, call.handles) {
            answer(outcome.take().unwrap_or(refused));
            continue;
        }
        match image::seance(call.label, call.words, call.handles) {
            Some(Seance::Draw) => {
                answer([STATUS_PENDING, 0, 0, 0]);
                let Some(drawn) = draw(&mut carte, &mut bureau) else {
                    say(b"opaled: image refused by the card, session closed\n");
                    return DEVICE;
                };
                outcome = Some(drawn);
            }
            Some(Seance::Close) => {
                answer([STATUS_PENDING, 0, 0, 0]);
                #[cfg(feature = "essai-bureau")]
                die_on_second();
                return [STATUS_OK, 0, 0, 0];
            }
            Some(Seance::Open(..)) | None => answer(refused),
        }
    }
}

/// Ouvre la carte et ses sorties, les offre à l'écran, pose le bureau.
fn install<'a, 'b>(
    porteur: &'a mut Porteur<&'b mut Gpu>,
    size: (u32, u32),
) -> Option<(Carte<'a, 'b>, Bureau)> {
    let mut carte = CarteVulkan::new(porteur, size.0, size.1, STAGING, BUDGET).ok()?;
    carte.open_outputs(OUTPUTS).ok()?;
    let stride = carte.stride();
    let mut outputs = [0; OUTPUTS];
    for (slot, resource) in outputs.iter_mut().zip(carte.outputs()) {
        *slot = resource;
    }
    for resource in outputs {
        carte.transport().pilote().offer(resource, size, stride)?;
    }
    let bureau = Bureau::new(&mut carte).ok()?;
    Line::new()
        .text(b"opaled: 2 outputs offered to the screen, ")
        .decimal(carte.used() >> 10)
        .text(b" KiB of the card held\n")
        .say();
    Some((carte, bureau))
}

/// L'image suivante : les mots de son issue.
fn draw(carte: &mut Carte, bureau: &mut Bureau) -> Option<Words> {
    let started = now();
    let image = bureau.draw(carte).ok()?;
    let micros = now().saturating_sub(started) / 1000;
    let resource = carte.output()?;
    let edge = |value: i64| i32::try_from(value).unwrap_or(i32::MAX);
    let zone = pack_rect(RawRect {
        x0: image.zone.x,
        y0: image.zone.y,
        x1: edge(image.zone.right()),
        y1: edge(image.zone.bottom()),
    });
    Some([STATUS_OK, u64::from(resource), zone, micros])
}
