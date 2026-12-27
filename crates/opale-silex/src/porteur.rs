//! Le porteur : [`opale_vulkan::Transport`] au-dessus du pilote graphique
//! de Silex.
//!
//! Le pilote ([`Pilote`]) offre trois choses : créer chez l'hôte un blob de
//! mémoire et le projeter chez nous, relayer une soumission d'au plus
//! [`SUBMIT_MAX`] octets (la taille d'un message du noyau), et l'heure.
//! Cela suffit : seules deux commandes Venus passent par une soumission,
//! `vkCreateRingMESA` à l'ouverture et `vkNotifyRingMESA` pour réveiller
//! l'hôte endormi, et toutes deux tiennent dans un message. Tout le reste
//! est écrit dans l'anneau, un blob partagé que l'hôte lit de son côté, et
//! les réponses reviennent par un second blob.
//!
//! Ce que le pilote rend est jugé : une ressource nulle ou répétée, une
//! mémoire plus courte que demandée, sont refusées avant tout usage.

use opale_venus::ring::{Layout, Shared};
use opale_venus::session::{Carrier, Config, Session, SessionError};
use opale_vulkan::{Transport, TransportError};

/// Octets d'une soumission hors de l'anneau, au plus : ce qu'un message du
/// noyau porte.
pub const SUBMIT_MAX: usize = 256;
/// Une page : un blob en compte un nombre entier.
pub const PAGE: u64 = 4096;
/// Identifiant de l'anneau chez l'hôte : il n'y en a qu'un par session.
const RING_ID: u64 = 1;
/// Les identifiants d'objets sont pris après celui-ci.
const FIRST_ID: u64 = 0x1000;
/// Taille d'une mémoire Vulkan projetée, au plus.
const MAP_MAX: u64 = 1 << 30;

/// Le pilote graphique, vu d'Opale.
pub trait Pilote {
    /// Un blob projeté chez nous.
    type Memory: Shared;
    /// Crée chez l'hôte un blob de `bytes` octets (un nombre entier de
    /// pages) et le projette : `blob` nul, une mémoire partagée neuve ;
    /// sinon la mémoire Vulkan de cet identifiant, déjà allouée. Rend la
    /// ressource de l'hôte et la projection, ou rien si le pilote refuse
    /// ou ne répond pas dans son délai.
    fn create(&mut self, bytes: u64, blob: u64) -> Option<(u32, Self::Memory)>;
    /// Crée chez l'hôte un blob de la mémoire Vulkan `blob`, à offrir à
    /// l'écran, **sans le projeter** : personne n'écrit ses pixels d'ici.
    /// Rend sa ressource.
    fn export(&mut self, bytes: u64, blob: u64) -> Option<u32>;
    /// Crée chez l'hôte un blob de la mémoire Vulkan `blob`, dont la poignée
    /// pourra être confiée à notre client, sans le projeter ici.
    fn lend(&mut self, _bytes: u64, _blob: u64) -> Pret {
        Pret::Refuse
    }
    /// Détruit un blob confié. Fait, plus personne ne le voit.
    fn recall(&mut self, _resource: u32) -> Option<()> {
        None
    }
    /// Relaie une commande au contexte de rendu, hors de l'anneau :
    /// [`SUBMIT_MAX`] octets au plus, par mots entiers. Le pilote ne dit
    /// l'issue qu'une fois la commande **exécutée** par l'hôte, et ferme la
    /// session au-delà d'une seconde : rien de ce qui attend ne passe par
    /// ici, une attente se met dans l'anneau.
    fn submit(&mut self, command: &[u8]) -> Option<()>;
    /// L'heure, en microsecondes depuis un instant quelconque.
    fn now(&mut self) -> u64;
    /// Laisse passer ce temps, en microsecondes.
    fn pause(&mut self, micros: u32);
}

/// Ce que devient un blob demandé pour être prêté.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pret {
    /// Créé, sous cette ressource.
    Fait(u32),
    /// Le pilote n'en a pas créé : rien à reprendre.
    Refuse,
    /// Sans réponse, ou une réponse qui n'en est pas une : il en a peut-être
    /// créé un. La carte est à tenir pour perdue.
    Muet,
}

/// Un pilote emprunté est un pilote : le service garde le sien d'une
/// session à l'autre, et d'une ouverture refusée à la suivante.
impl<P: Pilote> Pilote for &mut P {
    type Memory = P::Memory;
    fn create(&mut self, bytes: u64, blob: u64) -> Option<(u32, Self::Memory)> {
        (**self).create(bytes, blob)
    }
    fn export(&mut self, bytes: u64, blob: u64) -> Option<u32> {
        (**self).export(bytes, blob)
    }
    fn lend(&mut self, bytes: u64, blob: u64) -> Pret {
        (**self).lend(bytes, blob)
    }
    fn recall(&mut self, resource: u32) -> Option<()> {
        (**self).recall(resource)
    }
    fn submit(&mut self, command: &[u8]) -> Option<()> {
        (**self).submit(command)
    }
    fn now(&mut self) -> u64 {
        (**self).now()
    }
    fn pause(&mut self, micros: u32) {
        (**self).pause(micros);
    }
}

/// Les réglages d'un porteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reglages {
    /// Taille du tampon de l'anneau : une puissance de deux.
    pub ring_buffer: u32,
    /// Taille de la zone de réponse : un nombre entier de pages.
    pub reply_size: usize,
    /// Délai d'exécution d'une commande, en microsecondes.
    pub command_timeout_us: u64,
    /// Délai, en nanosecondes, après lequel l'hôte s'endort.
    pub idle_timeout_ns: u64,
}

impl Reglages {
    /// Ceux d'`opaled` : anneau de 128 Kio, réponses de 16 Kio, deux
    /// secondes par commande (l'hôte compile des nuanceurs), hôte endormi
    /// après une milliseconde.
    pub const SILEX: Self = Self {
        ring_buffer: 128 * 1024,
        reply_size: 16 * 1024,
        command_timeout_us: 2_000_000,
        idle_timeout_ns: 1_000_000,
    };
}

/// Pourquoi un porteur ne s'ouvre pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ouverture {
    /// Les réglages ne tiennent pas debout.
    Layout,
    /// Le pilote refuse un blob, ou le rend plus court que demandé.
    Memory,
    /// Le pilote rend une ressource nulle, ou deux fois la même.
    Resource,
    /// La session Venus refuse.
    Session(SessionError),
}

/// Le pilote et les deux mémoires de la session.
pub struct Port<P: Pilote> {
    /// Le pilote.
    pub pilote: P,
    ring: P::Memory,
    replies: P::Memory,
}

impl<P: Pilote> Carrier for Port<P> {
    type Memory = P::Memory;

    fn ring(&mut self) -> &mut P::Memory {
        &mut self.ring
    }

    fn replies(&mut self) -> &mut P::Memory {
        &mut self.replies
    }

    fn submit(&mut self, command: &[u8]) -> Option<()> {
        if command.is_empty() || command.len() > SUBMIT_MAX || !command.len().is_multiple_of(4) {
            return None;
        }
        self.pilote.submit(command)
    }

    fn now(&mut self) -> u64 {
        self.pilote.now()
    }

    fn pause(&mut self, micros: u32) {
        self.pilote.pause(micros);
    }
}

/// Le dernier octet d'une mémoire de `bytes` octets se lit-il ?
fn holds(memory: &impl Shared, bytes: u64) -> bool {
    bytes
        .checked_sub(1)
        .and_then(|last| usize::try_from(last).ok())
        .is_some_and(|last| memory.read(last, &mut [0u8; 1]).is_some())
}

/// Le porteur : une session Venus ouverte au-dessus du pilote.
pub struct Porteur<P: Pilote> {
    port: Port<P>,
    session: Session,
    last_error: Option<SessionError>,
}

impl<P: Pilote> Porteur<P> {
    /// Demande au pilote les deux blobs de la session (anneau, réponses),
    /// les juge, et déclare l'anneau à l'hôte.
    ///
    /// # Errors
    ///
    /// Voir [`Ouverture`]. Après un refus, ce qui a été créé chez l'hôte
    /// n'est pas rendu un à un : c'est à l'appelant de fermer la session
    /// du pilote.
    pub fn open(mut pilote: P, reglages: Reglages) -> Result<Self, Ouverture> {
        let layout = Layout::new(reglages.ring_buffer, 4).ok_or(Ouverture::Layout)?;
        let wide = |value: usize| u64::try_from(value).map_err(|_| Ouverture::Layout);
        let ring_bytes = wide(layout.size)?
            .div_ceil(PAGE)
            .checked_mul(PAGE)
            .ok_or(Ouverture::Layout)?;
        let reply_bytes = wide(reglages.reply_size)?;
        if reply_bytes == 0 || !reply_bytes.is_multiple_of(PAGE) {
            return Err(Ouverture::Layout);
        }
        let (ring_resource, ring) = pilote.create(ring_bytes, 0).ok_or(Ouverture::Memory)?;
        let (reply_resource, replies) = pilote.create(reply_bytes, 0).ok_or(Ouverture::Memory)?;
        if ring_resource == 0 || reply_resource == 0 || ring_resource == reply_resource {
            return Err(Ouverture::Resource);
        }
        if !holds(&ring, ring_bytes) || !holds(&replies, reply_bytes) {
            return Err(Ouverture::Memory);
        }
        let mut port = Port {
            pilote,
            ring,
            replies,
        };
        let config = Config {
            ring_id: RING_ID,
            ring_resource,
            buffer_size: reglages.ring_buffer,
            reply_resource,
            reply_size: reglages.reply_size,
            idle_timeout_ns: reglages.idle_timeout_ns,
            command_timeout_us: reglages.command_timeout_us,
            first_id: FIRST_ID,
        };
        let session = Session::open(&mut port, config).map_err(Ouverture::Session)?;
        Ok(Self {
            port,
            session,
            last_error: None,
        })
    }

    /// Le pilote.
    pub fn pilote(&mut self) -> &mut P {
        &mut self.port.pilote
    }

    /// Le pilote et les deux mémoires, tels que la session les voit.
    pub fn port(&mut self) -> &mut Port<P> {
        &mut self.port
    }

    /// Commandes écrites dans l'anneau.
    #[must_use]
    pub fn commands(&self) -> u32 {
        self.session.commands()
    }

    /// Le dernier refus de la session, pour le diagnostic.
    #[must_use]
    pub fn last_error(&self) -> Option<SessionError> {
        self.last_error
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

impl<P: Pilote> Transport for Porteur<P> {
    type Memory = P::Memory;

    fn id(&mut self) -> u64 {
        // Nul quand il n'y en a plus : l'hôte refuse alors la commande.
        self.session.id().unwrap_or(0)
    }

    fn run(&mut self, command: &[u8]) -> Result<(), TransportError> {
        self.session
            .run(&mut self.port, command)
            .map(|_| ())
            .map_err(|e| self.refuse(e))
    }

    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        self.session
            .call(&mut self.port, command, reply)
            .map_err(|e| self.refuse(e))
    }

    fn map(&mut self, memory: u64, size: u64) -> Result<P::Memory, TransportError> {
        self.blob(memory, size).map(|(_, mapped)| mapped)
    }

    fn export(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        // Le blob vit jusqu'à la fin de la session.
        let bytes = whole(memory, size)?;
        let resource = self.port.pilote.export(bytes, memory);
        resource
            .filter(|resource| *resource != 0)
            .ok_or(TransportError::Memory)
    }

    fn lend(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        let bytes = whole(memory, size)?;
        match self.port.pilote.lend(bytes, memory) {
            Pret::Fait(0) => Err(TransportError::Memory),
            Pret::Fait(resource) => Ok(resource),
            Pret::Refuse => Err(TransportError::Refused),
            Pret::Muet => Err(TransportError::Timeout),
        }
    }

    fn recall(&mut self, resource: u32) -> Result<(), TransportError> {
        self.port
            .pilote
            .recall(resource)
            .ok_or(TransportError::Refused)
    }

    fn scrub(&mut self) -> Result<(), TransportError> {
        self.session
            .scrub(&mut self.port)
            .map_err(|e| self.refuse(e))
    }

    fn wait(&mut self, micros: u32) {
        self.port.pilote.pause(micros);
    }

    fn now(&mut self) -> u64 {
        self.port.pilote.now()
    }
}

/// Les octets du blob d'une mémoire Vulkan de cette taille : des pages
/// entières.
fn whole(memory: u64, size: u64) -> Result<u64, TransportError> {
    if memory == 0 || size == 0 || size > MAP_MAX {
        return Err(TransportError::Memory);
    }
    size.div_ceil(PAGE)
        .checked_mul(PAGE)
        .ok_or(TransportError::Memory)
}

impl<P: Pilote> Porteur<P> {
    /// Un blob de la mémoire Vulkan de cet identifiant : sa ressource et sa
    /// projection, jugées.
    fn blob(&mut self, memory: u64, size: u64) -> Result<(u32, P::Memory), TransportError> {
        let bytes = whole(memory, size)?;
        let (resource, mapped) = self
            .port
            .pilote
            .create(bytes, memory)
            .ok_or(TransportError::Memory)?;
        if resource == 0 || !holds(&mapped, bytes) {
            return Err(TransportError::Memory);
        }
        Ok((resource, mapped))
    }
}
