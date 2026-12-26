//! Une séance : la carte reste ouverte d'une image à l'autre, et chaque
//! image est dans une sortie que le pilote graphique montre telle quelle.

use basalte_sys::{Error, ObjectType, handle_close, handle_info, receive};
use opale_silex::bureau::{Bureau, IMAGES};
use opale_silex::cloture::tenir;
use opale_silex::garde::{Garde, Raison, Tour};
use opale_silex::image::{
    self, STATUS_BAD_REQUEST, STATUS_BUSY, STATUS_OK, STATUS_PENDING, Seance,
};
use opale_silex::porteur::Porteur;
use opale_silex::remises::{Refus, Remises};
use opale_vulkan::CarteVulkan;
use quartz_fb::RawRect;
use quartz_rt::block::peer_gone;
use quartz_rt::{Line, Say, say};
use quartz_wire::gpu::pack_rect;
use quartz_wire::{Call, Words};

use crate::{BUDGET, DEVICE, ENDPOINT, Gpu, STAGING, answer, now, ring, settle, settled};

/// Sorties : l'une à l'écran, l'autre où la carte écrit.
const OUTPUTS: usize = 2;

type Carte<'a, 'b> = CarteVulkan<&'a mut Porteur<&'b mut Gpu>>;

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

/// Une séance demandée : par qui, pour quel écran, et son témoin de vie.
pub struct Demande {
    owner: u64,
    witness: u64,
    size: (u32, u32),
}

impl Demande {
    /// Prend la poignée jointe : ce doit être une mémoire dont on peut voir
    /// mourir le payeur. Sinon, elle est fermée.
    pub fn new(owner: u64, witness: u64, size: (u32, u32)) -> Option<Self> {
        // Fermée avec la demande, quoi qu'il en soit.
        let asked = Self {
            owner,
            witness,
            size,
        };
        let info = handle_info(witness, 0).ok()?;
        // Le noyau dit la mort du payeur avant de juger les droits : aucun
        // n'est exigé de cette poignée.
        let memory = info.word & 0xFF == ObjectType::Memory as u64;
        (memory && !peer_gone(witness)).then_some(asked)
    }

    /// L'étiquette de qui la demande.
    pub fn owner(&self) -> u64 {
        self.owner
    }
}

impl Drop for Demande {
    fn drop(&mut self) {
        let _ = handle_close(self.witness);
    }
}

/// Comment une séance finit.
pub struct Fin {
    /// Son issue, si quelqu'un l'attend.
    pub outcome: Option<Words>,
    /// La séance qui prend sa place.
    pub next: Option<Demande>,
}

impl Fin {
    const fn with(outcome: Words) -> Self {
        Self {
            outcome: Some(outcome),
            next: None,
        }
    }
}

/// Joue une séance, de l'ouverture à la fermeture confirmée : tout ce
/// qu'elle tenait est rendu à la carte.
pub fn run(gpu: &mut Gpu, asked: Demande) -> Fin {
    let bilan = tenir(gpu, |gpu| match ring(gpu) {
        Some(mut porteur) => play(&mut porteur, &asked),
        None => Fin::with(DEVICE),
    });
    match settled(bilan) {
        Ok(end) => {
            say(b"opaled: session closed, outputs given back\n");
            end
        }
        Err(refused) => Fin::with(refused),
    }
}

fn play(porteur: &mut Porteur<&mut Gpu>, asked: &Demande) -> Fin {
    let Some((mut carte, mut bureau)) = install(porteur, asked.size) else {
        say(b"opaled: session refused by the card\n");
        return Fin::with(DEVICE);
    };
    let mut remises = Remises::new(OUTPUTS);
    // Sans heure ici, le premier tour finit la séance.
    let mut garde = Garde::new(asked.owner, now().unwrap_or(0));
    let mut outcome = Some([STATUS_OK, u64::from(IMAGES), 0, 0]);
    let abandoned = Fin {
        outcome: None,
        next: None,
    };
    loop {
        let deadline = match garde.tour(now(), || peer_gone(asked.witness)) {
            Tour::Attendre(deadline) => deadline,
            Tour::Finir(reason) => {
                say(match reason {
                    Raison::Mort => b"opaled: session owner gone\n",
                    Raison::Silence => b"opaled: session owner silent, session closed\n",
                    Raison::Horloge => b"opaled: no clock, session closed\n",
                });
                return abandoned;
            }
        };
        carte.transport().pilote().buffer.accept(1);
        let message = match receive(ENDPOINT, deadline) {
            Ok(message) => message,
            Err(Error::TimedOut) => continue,
            Err(_) => {
                if garde.refus() {
                    say(b"opaled: the kernel gives no more messages, session closed\n");
                    return abandoned;
                }
                settle();
                continue;
            }
        };
        let call = Call::from_info(message.label, message.info, message.words);
        let handle = (call.handles != 0).then(|| carte.transport().pilote().buffer.received());
        let asks = image::seance(call.label, call.words, call.handles);
        let own = garde.entendu(call.caller, now());
        if let (Some(Seance::Open(width, height)), Some(handle)) = (asks, handle) {
            if !own {
                let _ = handle_close(handle);
                answer([STATUS_BUSY, 0, 0, 0]);
                continue;
            }
            let Some(next) = Demande::new(call.caller, handle, (width, height)) else {
                answer([STATUS_BAD_REQUEST, 0, 0, 0]);
                continue;
            };
            answer([STATUS_PENDING, 0, 0, 0]);
            say(b"opaled: session replaced\n");
            return Fin {
                outcome: None,
                next: Some(next),
            };
        }
        if let Some(handle) = handle {
            let _ = handle_close(handle);
        }
        if !own {
            answer([STATUS_BUSY, 0, 0, 0]);
            continue;
        }
        let refused = [STATUS_BAD_REQUEST, 0, 0, 0];
        if image::result(call.label, call.words, call.handles) {
            answer(outcome.take().unwrap_or(refused));
            continue;
        }
        match asks {
            Some(Seance::Draw(before)) => {
                let freed = match remises.demander(before) {
                    Ok(freed) => freed,
                    Err(Refus::Inconnue) => {
                        answer(refused);
                        continue;
                    }
                    Err(Refus::Occupee) => {
                        answer([STATUS_BUSY, 0, 0, 0]);
                        continue;
                    }
                };
                if let Some(resource) = freed {
                    // Reprise au pilote d'abord : il ne la copie plus, et ne la
                    // montrera pas pendant qu'elle est réécrite.
                    if carte.transport().pilote().take(resource).is_none() {
                        say(b"opaled: output not taken back, session closed\n");
                        answer(DEVICE);
                        return abandoned;
                    }
                    carte.release_output(resource);
                }
                answer([STATUS_PENDING, 0, 0, 0]);
                let Some(drawn) = draw(&mut carte, &mut bureau, &mut remises, asked.size) else {
                    say(b"opaled: image refused by the card, session closed\n");
                    return Fin::with(DEVICE);
                };
                outcome = Some(drawn);
            }
            Some(Seance::Close) => {
                answer([STATUS_PENDING, 0, 0, 0]);
                #[cfg(feature = "essai-bureau")]
                die_on_second();
                return Fin::with([STATUS_OK, 0, 0, 0]);
            }
            Some(Seance::Keep) => answer([STATUS_OK, 0, 0, 0]),
            Some(Seance::Open(..)) | None => answer(refused),
        }
    }
}

/// Ouvre la carte et ses sorties, et pose le bureau. Rien n'est encore offert
/// à l'écran : une sortie jamais remplie porterait n'importe quoi.
fn install<'a, 'b>(
    porteur: &'a mut Porteur<&'b mut Gpu>,
    size: (u32, u32),
) -> Option<(Carte<'a, 'b>, Bureau)> {
    let mut carte = CarteVulkan::new(porteur, size.0, size.1, STAGING, BUDGET).ok()?;
    carte.open_outputs(OUTPUTS).ok()?;
    let bureau = Bureau::new(&mut carte).ok()?;
    Line::new()
        .text(b"opaled: 2 outputs ready, ")
        .decimal(carte.used() >> 10)
        .text(b" KiB of the card held\n")
        .say();
    Some((carte, bureau))
}

/// L'image suivante : les mots de son issue.
fn draw(
    carte: &mut Carte,
    bureau: &mut Bureau,
    remises: &mut Remises,
    size: (u32, u32),
) -> Option<Words> {
    let started = now()?;
    let image = bureau.draw(carte).ok()?;
    let micros = now()?.saturating_sub(started) / 1000;
    let resource = carte.output()?;
    let given = remises.remettre(resource, image.zone)?;
    // Remise au pilote à chaque image : écrite en entier, plus touchée.
    let stride = carte.stride();
    carte.transport().pilote().offer(resource, size, stride)?;
    let edge = |value: i64| i32::try_from(value).unwrap_or(i32::MAX);
    let zone = pack_rect(RawRect {
        x0: given.zone.x,
        y0: given.zone.y,
        x1: edge(given.zone.right()),
        y1: edge(given.zone.bottom()),
    });
    let name = image::remise(resource, given.generation);
    Some([STATUS_OK, name, zone, micros])
}
