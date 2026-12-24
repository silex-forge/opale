//! Une session Venus : l'anneau d'`opale-venus` posé sur une mémoire
//! partagée de vtest, et les réponses lues dans une seconde mémoire.
//!
//! Chaque commande est attendue : la suivante ne part que quand l'hôte a
//! exécuté la précédente. C'est lent et simple ; c'est un banc.

use crate::sys::Mapping;
use crate::vtest::{BLOB_FLAG_MAPPABLE, BLOB_TYPE_HOST3D, Result, Vtest};
use opale_venus::ring::{Layout, Ring, RingError, Shared};
use opale_vk::{
    DecodeError, Decoder, EncodeError, Encoder, VkCommandStreamDescriptionMESA,
    VkRingCreateInfoMESA,
};
use std::time::{Duration, Instant};

/// Identifiant de l'anneau (choisi par le client).
const RING_ID: u64 = 1;
/// Taille du tampon de l'anneau : celle du pilote de référence.
const RING_BUFFER: u32 = 128 * 1024;
/// Délai, en nanosecondes, après lequel l'hôte s'endort.
const IDLE_TIMEOUT_NS: u64 = 1_000_000;
/// Taille de la zone de réponse.
const REPLY_SIZE: usize = 16 * 1024;
/// Plus grande commande encodée.
const COMMAND_MAX: usize = 32 * 1024;
/// Délai d'exécution d'une commande par l'hôte (une création de pipeline
/// compile des nuanceurs).
const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);
/// `VK_COMMAND_GENERATE_REPLY_BIT_EXT`.
const GENERATE_REPLY: u32 = 1;

/// La session.
pub struct Session {
    vtest: Vtest,
    memory: Mapping,
    ring: Ring,
    reply: Mapping,
    reply_resource: u32,
    next_id: u64,
    /// Commandes exécutées par l'hôte.
    pub commands: u32,
}

fn encode(
    what: &str,
    f: impl FnOnce(&mut Encoder<'_>) -> std::result::Result<(), EncodeError>,
) -> Result<Vec<u8>> {
    let mut buffer = vec![0u8; COMMAND_MAX];
    let mut enc = Encoder::new(&mut buffer);
    f(&mut enc).map_err(|e| format!("{what} : encodage refusé ({e:?})"))?;
    Ok(enc.bytes().to_vec())
}

impl Session {
    /// Crée l'anneau et la zone de réponse, et les déclare à l'hôte.
    pub fn open(mut vtest: Vtest) -> Result<Self> {
        let layout = Layout::new(RING_BUFFER, 4).ok_or("disposition de l'anneau refusée")?;
        let (resource, fd) =
            vtest.create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, layout.size as u64, 0)?;
        let mut memory =
            Mapping::new(&fd, layout.size).map_err(|e| format!("mémoire de l'anneau : {e}"))?;
        let ring = Ring::new(layout, &mut memory).map_err(|e| format!("anneau : {e:?}"))?;
        let info = VkRingCreateInfoMESA {
            flags: 0,
            resource_id: resource,
            offset: 0,
            size: layout.size as u64,
            idle_timeout: IDLE_TIMEOUT_NS,
            head_offset: layout.head as u64,
            tail_offset: layout.tail as u64,
            status_offset: layout.status as u64,
            buffer_offset: layout.buffer as u64,
            buffer_size: u64::from(layout.buffer_size),
            extra_offset: layout.extra as u64,
            extra_size: layout.extra_size as u64,
        };
        let create = encode("vkCreateRingMESA", |e| {
            opale_vk::vk_create_ring_mesa(e, 0, RING_ID, &info)
        })?;
        vtest.submit(&create)?;
        let (reply_resource, fd) =
            vtest.create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, REPLY_SIZE as u64, 0)?;
        let reply =
            Mapping::new(&fd, REPLY_SIZE).map_err(|e| format!("mémoire des réponses : {e}"))?;
        Ok(Self {
            vtest,
            memory,
            ring,
            reply,
            reply_resource,
            next_id: 0x1000,
            commands: 0,
        })
    }

    /// Un identifiant d'objet neuf : c'est le client qui les choisit.
    pub fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    /// Le serveur vtest, pour créer une mémoire.
    pub fn vtest(&mut self) -> &mut Vtest {
        &mut self.vtest
    }

    fn ring_error(what: &str, error: RingError) -> String {
        match error {
            RingError::Fatal => format!(
                "{what} : l'hôte a renoncé (anneau en état FATAL) — commande refusée par le serveur"
            ),
            RingError::Hostile => format!("{what} : l'hôte ment sur l'anneau (head incohérent)"),
            other => format!("{what} : anneau ({other:?})"),
        }
    }

    /// Écrit une commande dans l'anneau et attend que l'hôte l'ait exécutée.
    fn execute(&mut self, what: &str, command: &[u8]) -> Result<()> {
        let start = Instant::now();
        let sent = loop {
            match self.ring.submit(&mut self.memory, command) {
                Ok(sent) => break sent,
                Err(RingError::Busy) if start.elapsed() < COMMAND_TIMEOUT => {
                    std::thread::sleep(Duration::from_micros(200))
                }
                Err(e) => return Err(Self::ring_error(what, e)),
            }
        };
        if sent.notify {
            let notify = encode("vkNotifyRingMESA", |e| {
                opale_vk::vk_notify_ring_mesa(e, 0, RING_ID, sent.seqno, 0)
            })?;
            self.vtest.submit(&notify)?;
        }
        let mut pause = Duration::from_micros(20);
        loop {
            self.ring
                .observe(&self.memory)
                .map_err(|e| Self::ring_error(what, e))?;
            if self.ring.done(sent.seqno) {
                self.commands += 1;
                return Ok(());
            }
            if start.elapsed() > COMMAND_TIMEOUT {
                return Err(format!(
                    "{what} : l'hôte n'a pas exécuté la commande en {COMMAND_TIMEOUT:?}"
                ));
            }
            std::thread::sleep(pause);
            pause = (pause * 2).min(Duration::from_millis(2));
        }
    }

    /// Une commande sans réponse.
    pub fn run(
        &mut self,
        what: &str,
        command: impl FnOnce(&mut Encoder<'_>, u32) -> std::result::Result<(), EncodeError>,
    ) -> Result<()> {
        let bytes = encode(what, |e| command(e, 0))?;
        self.execute(what, &bytes)
    }

    /// Une commande avec réponse : la réponse est copiée hors de la mémoire
    /// partagée, puis décodée.
    pub fn call<R>(
        &mut self,
        what: &str,
        command: impl FnOnce(&mut Encoder<'_>, u32) -> std::result::Result<(), EncodeError>,
        reply: impl FnOnce(&mut Decoder<'_>) -> std::result::Result<R, DecodeError>,
    ) -> Result<R> {
        // Une réponse d'avant ne doit pas pouvoir passer pour celle-ci.
        self.reply
            .write(0, &[0xFF; 16])
            .ok_or("zone de réponse trop petite")?;
        let stream = VkCommandStreamDescriptionMESA {
            resource_id: self.reply_resource,
            offset: 0,
            size: REPLY_SIZE as u64,
        };
        let set = encode("vkSetReplyCommandStreamMESA", |e| {
            opale_vk::vk_set_reply_command_stream_mesa(e, 0, &stream)
        })?;
        self.execute(what, &set)?;
        let bytes = encode(what, |e| command(e, GENERATE_REPLY))?;
        self.execute(what, &bytes)?;
        let mut copy = vec![0u8; REPLY_SIZE];
        self.reply
            .read(0, &mut copy)
            .ok_or("zone de réponse trop petite")?;
        reply(&mut Decoder::new(&copy))
            .map_err(|e| format!("{what} : réponse de l'hôte refusée ({e:?})"))
    }
}
