//! Une session Venus sur vtest : le banc ne fournit que le portage — deux
//! mémoires partagées créées par vtest, l'horloge de l'hôte, une pause, et
//! le passage d'une commande hors de l'anneau. Tout ce qui décide (anneau,
//! zone de réponse, délais, réveils, identifiants) est dans
//! `opale_venus::session`, sans `std`, comme sur Silex.
//!
//! La session est aussi le [`Transport`] d'`opale-vulkan`.

use crate::sys::Mapping;
use crate::vtest::{BLOB_FLAG_MAPPABLE, BLOB_TYPE_HOST3D, Result, Vtest};
use opale_venus::ring::Layout;
use opale_venus::session::{Carrier, Config, GENERATE_REPLY, SessionError};
use opale_vk::{DecodeError, Decoder, EncodeError, Encoder};
use opale_vulkan::{Transport, TransportError};
use std::time::{Duration, Instant};

/// Identifiant de l'anneau (choisi par le client).
const RING_ID: u64 = 1;
/// Taille du tampon de l'anneau : celle du pilote de référence.
pub const RING_BUFFER: u32 = 128 * 1024;
/// Délai, en nanosecondes, après lequel l'hôte s'endort.
const IDLE_TIMEOUT_NS: u64 = 1_000_000;
/// Taille de la zone de réponse.
const REPLY_SIZE: usize = 16 * 1024;
/// Plus grande commande encodée.
const COMMAND_MAX: usize = 32 * 1024;
/// Délai d'exécution d'une commande par l'hôte (une création de pipeline
/// compile des nuanceurs).
const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);

/// Ce qui porte la session : vtest et les deux mémoires.
pub struct Port {
    vtest: Vtest,
    /// La mémoire de l'anneau (le banc de l'anneau y joue l'hôte menteur).
    pub ring: Mapping,
    replies: Mapping,
    start: Instant,
    /// Les réveils sont retenus : l'hôte endormi le reste (banc de l'anneau
    /// plein).
    pub mute: bool,
}

impl Carrier for Port {
    type Memory = Mapping;

    fn ring(&mut self) -> &mut Mapping {
        &mut self.ring
    }

    fn replies(&mut self) -> &mut Mapping {
        &mut self.replies
    }

    fn submit(&mut self, command: &[u8]) -> Option<()> {
        if self.mute {
            return Some(());
        }
        self.vtest.submit(command).ok()
    }

    fn now(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_micros()).unwrap_or(u64::MAX)
    }

    fn pause(&mut self, micros: u32) {
        std::thread::sleep(Duration::from_micros(u64::from(micros)));
    }
}

/// La session du banc : le portage, et la session d'`opale-venus`.
pub struct Session {
    /// Le portage.
    pub port: Port,
    /// La session.
    pub venus: opale_venus::session::Session,
    /// Le dernier refus du transport, pour le diagnostic.
    pub last_error: Option<SessionError>,
    /// Les sorties exportées, projetées pour être relues, si on le veut.
    pub outputs: Option<Vec<(u32, Mapping)>>,
}

/// Un refus de la session, en clair.
pub fn session_error(what: &str, error: SessionError) -> String {
    match error {
        SessionError::Refused => format!(
            "{what} : l'hôte a renoncé (anneau en état FATAL) — commande refusée par le serveur"
        ),
        SessionError::Hostile => format!("{what} : l'hôte ment sur l'anneau (head incohérent)"),
        SessionError::Timeout => {
            format!("{what} : l'hôte n'a pas exécuté la commande en {COMMAND_TIMEOUT:?}")
        }
        other => format!("{what} : session ({other:?})"),
    }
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
    /// Crée les deux mémoires, avec un tampon d'anneau de cette taille, et
    /// ouvre la session.
    pub fn open_with(mut vtest: Vtest, buffer: u32) -> Result<Self> {
        let layout = Layout::new(buffer, 4).ok_or("disposition de l'anneau refusée")?;
        let (ring_resource, fd) =
            vtest.create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, layout.size as u64, 0)?;
        let ring =
            Mapping::new(&fd, layout.size).map_err(|e| format!("mémoire de l'anneau : {e}"))?;
        let (reply_resource, fd) =
            vtest.create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, REPLY_SIZE as u64, 0)?;
        let replies =
            Mapping::new(&fd, REPLY_SIZE).map_err(|e| format!("mémoire des réponses : {e}"))?;
        let mut port = Port {
            vtest,
            ring,
            replies,
            start: Instant::now(),
            mute: false,
        };
        let config = Config {
            ring_id: RING_ID,
            ring_resource,
            buffer_size: buffer,
            reply_resource,
            reply_size: REPLY_SIZE,
            idle_timeout_ns: IDLE_TIMEOUT_NS,
            command_timeout_us: u64::try_from(COMMAND_TIMEOUT.as_micros()).unwrap_or(u64::MAX),
            first_id: 0x1000,
        };
        let venus = opale_venus::session::Session::open(&mut port, config)
            .map_err(|e| session_error("ouverture de la session", e))?;
        Ok(Self {
            port,
            venus,
            last_error: None,
            outputs: None,
        })
    }

    /// Un identifiant d'objet neuf : c'est le client qui les choisit.
    pub fn id(&mut self) -> u64 {
        // Nul quand il n'y en a plus (2⁶⁴ objets) : l'hôte refuse alors la
        // commande.
        self.venus.id().unwrap_or(0)
    }

    /// Le serveur vtest, pour créer une mémoire.
    pub fn vtest(&mut self) -> &mut Vtest {
        &mut self.port.vtest
    }

    /// Commandes écrites dans l'anneau.
    pub fn commands(&self) -> u32 {
        self.venus.commands()
    }

    /// Attend que l'hôte ait exécuté la commande de ce numéro.
    pub fn settle(&mut self, what: &str, seqno: u32) -> Result<()> {
        self.venus
            .settle(&mut self.port, seqno)
            .map_err(|e| session_error(what, e))
    }

    /// Une commande sans réponse, attendue quand même (le premier triangle
    /// joue ses commandes une à une).
    pub fn run(
        &mut self,
        what: &str,
        command: impl FnOnce(&mut Encoder<'_>, u32) -> std::result::Result<(), EncodeError>,
    ) -> Result<()> {
        let bytes = encode(what, |e| command(e, 0))?;
        let seqno = self
            .venus
            .run(&mut self.port, &bytes)
            .map_err(|e| session_error(what, e))?;
        self.settle(what, seqno)
    }

    /// Une commande avec réponse, décodée d'une copie.
    pub fn call<R>(
        &mut self,
        what: &str,
        command: impl FnOnce(&mut Encoder<'_>, u32) -> std::result::Result<(), EncodeError>,
        reply: impl FnOnce(&mut Decoder<'_>) -> std::result::Result<R, DecodeError>,
    ) -> Result<R> {
        let bytes = encode(what, |e| command(e, GENERATE_REPLY))?;
        let mut copy = vec![0u8; REPLY_SIZE];
        self.venus
            .call(&mut self.port, &bytes, &mut copy)
            .map_err(|e| session_error(what, e))?;
        reply(&mut Decoder::new(&copy))
            .map_err(|e| format!("{what} : réponse de l'hôte refusée ({e:?})"))
    }

    /// Garde le refus et le range dans une sorte du transport.
    fn refuse(&mut self, error: SessionError) -> TransportError {
        self.last_error = Some(error);
        match error {
            SessionError::Refused => TransportError::Refused,
            SessionError::Hostile => TransportError::Hostile,
            SessionError::Timeout => TransportError::Timeout,
            _ => TransportError::Memory,
        }
    }
}

impl Transport for Session {
    type Memory = Mapping;

    fn id(&mut self) -> u64 {
        Session::id(self)
    }

    fn run(&mut self, command: &[u8]) -> std::result::Result<(), TransportError> {
        self.venus
            .run(&mut self.port, command)
            .map(|_| ())
            .map_err(|e| self.refuse(e))
    }

    fn call(
        &mut self,
        command: &[u8],
        reply: &mut [u8],
    ) -> std::result::Result<(), TransportError> {
        self.venus
            .call(&mut self.port, command, reply)
            .map_err(|e| self.refuse(e))
    }

    fn map(&mut self, memory: u64, size: u64) -> std::result::Result<Mapping, TransportError> {
        let len = usize::try_from(size).map_err(|_| TransportError::Memory)?;
        let (_, fd) = self
            .port
            .vtest
            .create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, size, memory)
            .map_err(|_| TransportError::Memory)?;
        Mapping::card(&fd, len).map_err(|_| TransportError::Memory)
    }

    fn export(&mut self, memory: u64, size: u64) -> std::result::Result<u32, TransportError> {
        let (resource, fd) = self
            .port
            .vtest
            .create_blob(BLOB_TYPE_HOST3D, BLOB_FLAG_MAPPABLE, size, memory)
            .map_err(|_| TransportError::Memory)?;
        if let Some(outputs) = &mut self.outputs {
            let len = usize::try_from(size).map_err(|_| TransportError::Memory)?;
            let mapping = Mapping::card(&fd, len).map_err(|_| TransportError::Memory)?;
            outputs.push((resource, mapping));
        }
        Ok(resource)
    }

    fn scrub(&mut self) -> std::result::Result<(), TransportError> {
        self.venus.scrub(&mut self.port).map_err(|e| self.refuse(e))
    }

    fn wait(&mut self, micros: u32) {
        std::thread::sleep(Duration::from_micros(u64::from(micros)));
    }

    fn now(&mut self) -> u64 {
        opale_venus::session::Carrier::now(&mut self.port)
    }
}
