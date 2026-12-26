//! Pour les scénarios `gpu-opale-bloque` et `gpu-opale-retenu` du banc de
//! Quartz : une vraie commande Venus qui attend chez l'hôte, soumise hors
//! de l'anneau. Jamais livré.

use opale_silex::porteur::Pilote;
use opale_vulkan::{Transport, TransportError};
use quartz_rt::{Line, Say, say};

use crate::now;

/// Marque lue dans l'image de démarrage : cette construction n'est pas
/// livrable.
#[used]
static TEST_BUILD: [u8; 39] = *b"QUARTZ-TEST-BUILD: opaled essai-bloque\n";

/// L'attente demandée à l'hôte : trois fois le délai que le pilote donne à
/// un lot de l'écran et à une commande accélérée.
const WAIT_NS: u64 = 3_000_000_000;
/// Retenues de suite : la carte ne prend pas toujours le blob avant le lot
/// de l'écran.
pub const ROUNDS: u32 = 3;
/// Numéros de `vkCreateFence` et `vkWaitForFences` dans le protocole Venus.
const CREATE_FENCE: [u8; 4] = 35_u32.to_le_bytes();
const WAIT_FOR_FENCES: u32 = 39;
/// `vkResetFences`.
const RESET_FENCES: u32 = 37;

/// Le périphérique et la barrière de la carte : tels qu'ils sont écrits
/// dans la commande.
pub type Objects = ([u8; 8], [u8; 8]);

/// Le porteur, qui retient au passage la barrière créée par la carte.
pub struct Espion<'a, T> {
    inner: T,
    seen: &'a mut Option<Objects>,
}

impl<'a, T> Espion<'a, T> {
    pub fn new(inner: T, seen: &'a mut Option<Objects>) -> Self {
        Self { inner, seen }
    }
}

impl<T: Transport> Transport for Espion<'_, T> {
    type Memory = T::Memory;
    fn id(&mut self) -> u64 {
        self.inner.id()
    }
    fn run(&mut self, command: &[u8]) -> Result<(), TransportError> {
        self.inner.run(command)
    }
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        // Type, drapeaux, périphérique, …, barrière en dernier.
        if command.starts_with(&CREATE_FENCE)
            && let Some(device) = command.get(8..).and_then(|rest| rest.first_chunk::<8>())
            && let Some(fence) = command.last_chunk::<8>()
        {
            *self.seen = Some((*device, *fence));
        }
        self.inner.call(command, reply)
    }
    fn map(&mut self, memory: u64, size: u64) -> Result<T::Memory, TransportError> {
        self.inner.map(memory, size)
    }
    fn export(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        self.inner.export(memory, size)
    }
    fn scrub(&mut self) -> Result<(), TransportError> {
        self.inner.scrub()
    }
    fn wait(&mut self, micros: u32) {
        self.inner.wait(micros);
    }
    fn now(&mut self) -> u64 {
        self.inner.now()
    }
}

/// Soumet hors de l'anneau `vkWaitForFences` sur une barrière que rien ne
/// lèvera : le fil du contexte, chez l'hôte, attend [`WAIT_NS`]. Puis
/// demande un blob, que l'hôte ne peut faire qu'après.
pub fn block(pilote: &mut impl Pilote, (device, fence): Objects) {
    let mut command = [0_u8; 48];
    let fields: [(usize, &[u8]); 7] = [
        (0, &WAIT_FOR_FENCES.to_le_bytes()),
        (8, &device),
        (16, &1_u32.to_le_bytes()),
        (20, &1_u64.to_le_bytes()),
        (28, &fence),
        (36, &1_u32.to_le_bytes()),
        (40, &WAIT_NS.to_le_bytes()),
    ];
    for (at, bytes) in fields {
        if let Some(slot) = command.get_mut(at..at.saturating_add(bytes.len())) {
            slot.copy_from_slice(bytes);
        }
    }
    // La carte laisse sa barrière levée une fois son travail fini : sans la
    // remettre, l'attente rendrait la main aussitôt.
    let mut reset = [0_u8; 36];
    let fields: [(usize, &[u8]); 5] = [
        (0, &RESET_FENCES.to_le_bytes()),
        (8, &device),
        (16, &1_u32.to_le_bytes()),
        (20, &1_u64.to_le_bytes()),
        (28, &fence),
    ];
    for (at, bytes) in fields {
        if let Some(slot) = reset.get_mut(at..at.saturating_add(bytes.len())) {
            slot.copy_from_slice(bytes);
        }
    }
    // Dit au banc, qui l'exige du premier tour : barrière levée, l'attente ne
    // retiendrait rien. Refusé aux suivants, la session étant condamnée.
    say(if pilote.submit(&reset).is_some() {
        b"opaled: fence reset accepted\n"
    } else {
        b"opaled: fence reset refused\n"
    });
    say(b"opaled: submitting a command the host waits on\n");
    let started = now().unwrap_or(0);
    let taken = pilote.submit(&command).is_some();
    let submitted = now().unwrap_or(0);
    let made = pilote.create(4096, 0).is_some();
    let state = |done| {
        if done {
            b"accepted" as &[u8]
        } else {
            b"refused"
        }
    };
    Line::new()
        .text(b"opaled: blocking command ")
        .text(state(taken))
        .text(b" after ")
        .decimal(submitted.saturating_sub(started) / 1_000_000)
        .text(b" ms, next blob ")
        .text(state(made))
        .text(b" after ")
        .decimal(now().unwrap_or(0).saturating_sub(submitted) / 1_000_000)
        .text(b" ms\n")
        .say();
}
