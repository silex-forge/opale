//! Une session Venus : l'anneau, la zone de réponse, les délais, les réveils
//! de l'hôte et les identifiants d'objets.
//!
//! Tout ce qui décide est ici, sans `std` : le porteur ([`Carrier`]) ne
//! fournit que les deux mémoires partagées, une horloge, une pause, et le
//! passage d'une commande hors de l'anneau (sur Silex : `quartz-gpud` ; sur
//! l'hôte : vtest). La session ne boucle que sous deux bornes : le délai de
//! commande compté par l'horloge du porteur, et le même délai compté par les
//! pauses demandées, pour qu'une horloge figée ou qui recule ne rende aucune
//! attente infinie.
//!
//! Une commande sans réponse est écrite dans l'anneau sans attendre ; une
//! commande à réponse attend que l'hôte l'ait exécutée, elle et toutes
//! celles d'avant, puis sa réponse est **copiée** hors de la mémoire
//! partagée : rien n'est décodé en place.

use crate::ring::{Layout, Ring, RingError, STATUS_IDLE, Shared};
use opale_vk::{
    Encoder, VkCommandStreamDescriptionMESA, VkRingCreateInfoMESA, vk_create_ring_mesa,
    vk_notify_ring_mesa, vk_set_reply_command_stream_mesa,
};

/// Ce qui porte la session.
pub trait Carrier {
    /// La mémoire partagée avec l'hôte.
    type Memory: Shared;
    /// La mémoire de l'anneau.
    fn ring(&mut self) -> &mut Self::Memory;
    /// La mémoire où l'hôte écrit ses réponses.
    fn replies(&mut self) -> &mut Self::Memory;
    /// Passe une commande à l'hôte hors de l'anneau (création de l'anneau,
    /// réveil). `None` : le porteur n'a pas pu.
    fn submit(&mut self, command: &[u8]) -> Option<()>;
    /// L'horloge, en microsecondes. Seuls des écarts sont lus.
    fn now(&mut self) -> u64;
    /// Laisse passer ce temps, en microsecondes.
    fn pause(&mut self, micros: u32);
}

/// Ce qu'une session doit savoir pour s'ouvrir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Identifiant de l'anneau, choisi par l'invité.
    pub ring_id: u64,
    /// Ressource de l'hôte qui porte la mémoire de l'anneau.
    pub ring_resource: u32,
    /// Taille du tampon de l'anneau.
    pub buffer_size: u32,
    /// Ressource de l'hôte qui porte la zone de réponse.
    pub reply_resource: u32,
    /// Taille de la zone de réponse.
    pub reply_size: usize,
    /// Délai, en nanosecondes, après lequel l'hôte s'endort.
    pub idle_timeout_ns: u64,
    /// Délai d'exécution d'une commande, en microsecondes.
    pub command_timeout_us: u64,
    /// Les identifiants d'objets sont pris après celui-ci.
    pub first_id: u64,
}

/// Pourquoi la session refuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError {
    /// La configuration ne tient pas debout.
    Layout,
    /// Une mémoire partagée est trop petite ou refuse l'accès.
    Memory,
    /// Le porteur n'a pas pu passer une commande hors de l'anneau.
    Carrier,
    /// Commande vide, mal alignée ou trop grande pour l'anneau.
    Command,
    /// Réponse demandée plus grande que la zone de réponse.
    Reply,
    /// L'hôte n'a pas lu ou pas exécuté dans le délai. La session vit encore.
    Timeout,
    /// L'hôte a renoncé (état `FATAL`) : il a refusé une commande.
    /// Définitif.
    Refused,
    /// L'hôte ment sur l'anneau. Définitif.
    Hostile,
}

impl From<RingError> for SessionError {
    fn from(error: RingError) -> Self {
        match error {
            RingError::Memory => Self::Memory,
            RingError::Layout => Self::Layout,
            RingError::Command => Self::Command,
            RingError::Busy => Self::Timeout,
            RingError::Fatal => Self::Refused,
            RingError::Hostile => Self::Hostile,
        }
    }
}

/// Pause quand l'anneau est plein, en microsecondes.
const FULL_PAUSE: u32 = 50;
/// Première pause d'une attente d'exécution, puis doublée.
const FIRST_PAUSE: u32 = 5;
/// Plus longue pause d'une attente d'exécution.
const LONGEST_PAUSE: u32 = 1000;
/// Ce qui est écrit en tête de la zone de réponse avant chaque commande à
/// réponse : un type de commande qui n'existe pas, que tout décodeur refuse.
/// Seize octets : les deux résultats d'un groupe de deux commandes.
const POISON: [u8; 16] = [0xFF; 16];
/// `VK_COMMAND_GENERATE_REPLY_BIT_EXT`, que l'appelant met dans sa commande
/// à réponse.
pub const GENERATE_REPLY: u32 = 1;

/// Une attente bornée deux fois : par l'horloge et par les pauses demandées.
struct Wait {
    start: u64,
    paused: u64,
    limit: u64,
}

impl Wait {
    fn new(carrier: &mut impl Carrier, limit: u64) -> Self {
        Self {
            start: carrier.now(),
            paused: 0,
            limit,
        }
    }

    /// Vrai tant que le délai n'est pas passé. Une horloge qui recule ne
    /// compte pas ; les pauses, elles, comptent toujours.
    fn goes_on(&self, carrier: &mut impl Carrier) -> bool {
        let clock = carrier.now().saturating_sub(self.start);
        clock < self.limit && self.paused < self.limit
    }

    fn pause(&mut self, carrier: &mut impl Carrier, micros: u32) {
        carrier.pause(micros);
        self.paused = self.paused.saturating_add(u64::from(micros));
    }
}

/// La session.
#[derive(Debug)]
pub struct Session {
    ring: Ring,
    config: Config,
    next_id: u64,
    commands: u32,
    full: u32,
    notified: u32,
    /// L'heure du dernier réveil, et les pauses demandées depuis.
    last_notify: Option<(u64, u64)>,
}

impl Session {
    /// Remet l'anneau à zéro et le déclare à l'hôte.
    pub fn open(carrier: &mut impl Carrier, config: Config) -> Result<Self, SessionError> {
        if config.command_timeout_us == 0 || config.reply_size < POISON.len() {
            return Err(SessionError::Layout);
        }
        let layout = Layout::new(config.buffer_size, 4).ok_or(SessionError::Layout)?;
        // La zone de réponse a bien la taille annoncée à l'hôte.
        let last = config
            .reply_size
            .checked_sub(1)
            .ok_or(SessionError::Layout)?;
        carrier
            .replies()
            .read(last, &mut [0u8; 1])
            .ok_or(SessionError::Memory)?;
        let ring = Ring::new(layout, carrier.ring())?;
        let wide = |value: usize| u64::try_from(value).map_err(|_| SessionError::Layout);
        let info = VkRingCreateInfoMESA {
            flags: 0,
            resource_id: config.ring_resource,
            offset: 0,
            size: wide(layout.size)?,
            idle_timeout: config.idle_timeout_ns,
            head_offset: wide(layout.head)?,
            tail_offset: wide(layout.tail)?,
            status_offset: wide(layout.status)?,
            buffer_offset: wide(layout.buffer)?,
            buffer_size: u64::from(layout.buffer_size),
            extra_offset: wide(layout.extra)?,
            extra_size: wide(layout.extra_size)?,
        };
        let mut buffer = [0u8; 160];
        let mut enc = Encoder::new(&mut buffer);
        vk_create_ring_mesa(&mut enc, 0, config.ring_id, &info)
            .map_err(|_| SessionError::Layout)?;
        carrier.submit(enc.bytes()).ok_or(SessionError::Carrier)?;
        Ok(Self {
            ring,
            config,
            next_id: config.first_id,
            commands: 0,
            full: 0,
            notified: 0,
            last_notify: None,
        })
    }

    /// Un identifiant d'objet neuf : c'est l'invité qui les choisit. Jamais
    /// nul, jamais deux fois le même ; `None` quand il n'y en a plus.
    pub fn id(&mut self) -> Option<u64> {
        self.next_id = self.next_id.checked_add(1)?;
        Some(self.next_id)
    }

    /// Commandes écrites dans l'anneau.
    pub fn commands(&self) -> u32 {
        self.commands
    }

    /// Fois où l'anneau était plein et où il a fallu attendre l'hôte.
    pub fn full(&self) -> u32 {
        self.full
    }

    /// Réveils envoyés à l'hôte.
    pub fn notified(&self) -> u32 {
        self.notified
    }

    /// L'anneau, pour qui veut le regarder.
    pub fn ring(&self) -> &Ring {
        &self.ring
    }

    /// Réveille l'hôte endormi, au plus une fois par délai d'endormissement :
    /// il ne peut pas s'être rendormi plus tôt.
    fn wake(&mut self, carrier: &mut impl Carrier, seqno: u32) -> Result<(), SessionError> {
        let idle = self.config.idle_timeout_ns / 1000;
        let now = carrier.now();
        if let Some((at, paused)) = self.last_notify
            && now.saturating_sub(at) < idle
            && paused < idle
        {
            return Ok(());
        }
        let mut buffer = [0u8; 32];
        let mut enc = Encoder::new(&mut buffer);
        vk_notify_ring_mesa(&mut enc, 0, self.config.ring_id, seqno, 0)
            .map_err(|_| SessionError::Command)?;
        carrier.submit(enc.bytes()).ok_or(SessionError::Carrier)?;
        self.last_notify = Some((now, 0));
        self.notified = self.notified.saturating_add(1);
        Ok(())
    }

    /// Une pause, comptée aussi pour l'écart entre deux réveils.
    fn pause(&mut self, carrier: &mut impl Carrier, wait: &mut Wait, micros: u32) {
        wait.pause(carrier, micros);
        if let Some((_, paused)) = &mut self.last_notify {
            *paused = paused.saturating_add(u64::from(micros));
        }
    }

    /// Écrit une commande dans l'anneau sans attendre son exécution ; si
    /// l'anneau est plein, attend, dans le délai, que l'hôte ait lu. Rend le
    /// numéro (`seqno`) de la commande.
    pub fn run(&mut self, carrier: &mut impl Carrier, command: &[u8]) -> Result<u32, SessionError> {
        let mut wait = Wait::new(carrier, self.config.command_timeout_us);
        let sent = loop {
            match self.ring.submit(carrier.ring(), command) {
                Ok(sent) => break sent,
                Err(RingError::Busy) if wait.goes_on(carrier) => {
                    self.full = self.full.saturating_add(1);
                    // Plein devant un hôte endormi : c'est à nous de le
                    // réveiller, il ne lira rien sinon.
                    if self.ring.observe(carrier.ring())? & STATUS_IDLE != 0 {
                        self.wake(carrier, self.ring.tail())?;
                    }
                    self.pause(carrier, &mut wait, FULL_PAUSE);
                }
                Err(e) => return Err(e.into()),
            }
        };
        self.commands = self.commands.saturating_add(1);
        if sent.notify {
            self.wake(carrier, sent.seqno)?;
        }
        Ok(sent.seqno)
    }

    /// Attend, dans le délai, que l'hôte ait exécuté la commande de ce
    /// numéro.
    pub fn settle(&mut self, carrier: &mut impl Carrier, seqno: u32) -> Result<(), SessionError> {
        let mut wait = Wait::new(carrier, self.config.command_timeout_us);
        let mut pause = FIRST_PAUSE;
        loop {
            let status = self.ring.observe(carrier.ring())?;
            if self.ring.done(seqno) {
                return Ok(());
            }
            if !wait.goes_on(carrier) {
                return Err(SessionError::Timeout);
            }
            // L'hôte s'est rendormi avec du travail en attente.
            if status & STATUS_IDLE != 0 {
                self.wake(carrier, seqno)?;
            }
            self.pause(carrier, &mut wait, pause);
            pause = pause.saturating_mul(2).min(LONGEST_PAUSE);
        }
    }

    /// Attend que tout soit exécuté, puis efface les commandes de l'anneau.
    pub fn scrub(&mut self, carrier: &mut impl Carrier) -> Result<(), SessionError> {
        self.settle(carrier, self.ring.tail())?;
        Ok(self.ring.scrub(carrier.ring())?)
    }

    /// Une commande à réponse (l'appelant y a mis [`GENERATE_REPLY`]) : la
    /// zone de réponse est annoncée, la commande attendue, et le début de la
    /// zone copié dans `reply`. Ce qui est copié reste hostile : c'est à un
    /// décodeur de le juger.
    pub fn call(
        &mut self,
        carrier: &mut impl Carrier,
        command: &[u8],
        reply: &mut [u8],
    ) -> Result<(), SessionError> {
        if reply.len() > self.config.reply_size {
            return Err(SessionError::Reply);
        }
        let mut buffer = [0u8; 48];
        let mut enc = Encoder::new(&mut buffer);
        let stream = VkCommandStreamDescriptionMESA {
            resource_id: self.config.reply_resource,
            offset: 0,
            size: u64::try_from(self.config.reply_size).map_err(|_| SessionError::Layout)?,
        };
        vk_set_reply_command_stream_mesa(&mut enc, 0, &stream)
            .map_err(|_| SessionError::Command)?;
        // Une réponse d'avant ne doit pas pouvoir passer pour celle-ci.
        carrier
            .replies()
            .write(0, &POISON)
            .ok_or(SessionError::Memory)?;
        self.run(carrier, enc.bytes())?;
        let seqno = self.run(carrier, command)?;
        self.settle(carrier, seqno)?;
        carrier.replies().read(0, reply).ok_or(SessionError::Memory)
    }
}
