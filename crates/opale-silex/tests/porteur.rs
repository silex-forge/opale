//! Le porteur face à un pilote d'essai : ce qu'il lui demande à
//! l'ouverture, ce qu'il refuse de lui, et les commandes Venus qui passent
//! par l'anneau jusqu'à un hôte d'essai.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use opale_silex::porteur::{Ouverture, PAGE, Pilote, Port, Porteur, Pret, Reglages, SUBMIT_MAX};
use opale_venus::ring::{Layout, STATUS_FATAL, Shared};
use opale_venus::session::{Carrier, SessionError};
use opale_vulkan::{Transport, TransportError};
use std::cell::RefCell;
use std::rc::Rc;

/// Une mémoire partagée d'essai : le pilote d'essai en garde l'autre bout.
#[derive(Clone)]
struct Memory(Rc<RefCell<Vec<u8>>>);

impl Memory {
    fn word(&self, offset: usize) -> u32 {
        self.load(offset).unwrap()
    }
}

impl Shared for Memory {
    fn load(&self, offset: usize) -> Option<u32> {
        let bytes = self.0.borrow();
        Some(u32::from_le_bytes(
            bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
        ))
    }
    fn store(&mut self, offset: usize, value: u32) -> Option<()> {
        self.0
            .borrow_mut()
            .get_mut(offset..offset.checked_add(4)?)?
            .copy_from_slice(&value.to_le_bytes());
        Some(())
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        self.0
            .borrow_mut()
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        out.copy_from_slice(
            self.0
                .borrow()
                .get(offset..offset.checked_add(out.len())?)?,
        );
        Some(())
    }
}

/// Un blob créé par le pilote d'essai.
struct Blob {
    resource: u32,
    bytes: u64,
    blob: u64,
    memory: Memory,
}

/// Le pilote d'essai, et l'hôte derrière lui.
#[derive(Default)]
struct Banc {
    blobs: Vec<Blob>,
    /// Les soumissions hors de l'anneau.
    direct: Vec<Vec<u8>>,
    /// Ce que l'hôte a lu dans l'anneau.
    read: Vec<Vec<u8>>,
    /// Ce que l'hôte écrit en réponse.
    answer: Vec<u8>,
    clock: u64,
    /// Mémoires offertes à l'écran, sans projection : identifiant, octets.
    exported: Vec<(u64, u64)>,
    /// Mémoires confiées, tant qu'elles ne sont pas reprises : identifiant,
    /// octets ; et la ressource que chacune reçoit, si le pilote accepte.
    lent: Vec<(u64, u64)>,
    lend_as: Option<u32>,
    /// Aucune réponse à un prêt.
    mute: bool,
    /// Création refusée à partir de ce rang.
    refuse_from: Option<usize>,
    /// Octets qui manquent à chaque mémoire rendue.
    short: usize,
    /// Les ressources rendues, au lieu de 0x100, 0x101…
    resources: Option<Vec<u32>>,
    /// Soumissions refusées.
    broken: bool,
    /// L'hôte renonce.
    fatal: bool,
    /// L'hôte ne lit rien.
    asleep: bool,
}

const BUFFER: u32 = 4096;
const REPLY: usize = 4096;

fn reglages() -> Reglages {
    Reglages {
        ring_buffer: BUFFER,
        reply_size: REPLY,
        command_timeout_us: 2_000_000,
        idle_timeout_ns: 1_000_000,
    }
}

impl Banc {
    fn consume(&mut self) {
        let layout = Layout::new(BUFFER, 4).unwrap();
        let (Some(ring), Some(replies)) = (self.blobs.first(), self.blobs.get(1)) else {
            return;
        };
        let (mut ring, mut replies) = (ring.memory.clone(), replies.memory.clone());
        if self.fatal {
            ring.store(layout.status, STATUS_FATAL).unwrap();
            return;
        }
        let (head, tail) = (ring.word(layout.head), ring.word(layout.tail));
        if head == tail || self.asleep {
            return;
        }
        let mut bytes = Vec::new();
        let mut at = head;
        while at != tail {
            let mut byte = [0u8];
            ring.read(layout.buffer + (at % BUFFER) as usize, &mut byte)
                .unwrap();
            bytes.push(byte[0]);
            at = at.wrapping_add(1);
        }
        self.read.push(bytes);
        replies.write(0, &self.answer).unwrap();
        ring.store(layout.head, tail).unwrap();
    }
}

impl Pilote for Banc {
    type Memory = Memory;

    fn create(&mut self, bytes: u64, blob: u64) -> Option<(u32, Memory)> {
        let rank = self.blobs.len();
        if self.refuse_from.is_some_and(|from| rank >= from) {
            return None;
        }
        let resource = match &self.resources {
            Some(list) => list[rank],
            None => 0x100 + rank as u32,
        };
        let memory = Memory(Rc::new(RefCell::new(vec![
            0x55;
            bytes as usize - self.short
        ])));
        self.blobs.push(Blob {
            resource,
            bytes,
            blob,
            memory: memory.clone(),
        });
        Some((resource, memory))
    }

    fn export(&mut self, bytes: u64, blob: u64) -> Option<u32> {
        self.exported.push((blob, bytes));
        match &self.resources {
            Some(list) => list.get(self.blobs.len()).copied(),
            None => Some(0x900),
        }
    }

    fn lend(&mut self, bytes: u64, blob: u64) -> Pret {
        if self.mute {
            return Pret::Muet;
        }
        let Some(resource) = self.lend_as else {
            return Pret::Refuse;
        };
        self.lent.push((blob, bytes));
        Pret::Fait(resource)
    }

    fn recall(&mut self, resource: u32) -> Option<()> {
        (self.lend_as == Some(resource)).then(|| self.lent.pop())?;
        Some(())
    }

    fn submit(&mut self, command: &[u8]) -> Option<()> {
        if self.broken {
            return None;
        }
        self.direct.push(command.to_vec());
        Some(())
    }

    fn now(&mut self) -> u64 {
        self.clock
    }

    fn pause(&mut self, micros: u32) {
        self.clock += u64::from(micros);
        self.consume();
    }
}

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}

fn open() -> Porteur<Banc> {
    Porteur::open(
        Banc {
            answer: vec![9, 8, 7, 6, 5, 4, 3, 2],
            ..Banc::default()
        },
        reglages(),
    )
    .unwrap()
}

#[test]
fn opening_asks_the_driver_for_two_shared_blobs_in_whole_pages() {
    let mut porteur = open();
    let layout = Layout::new(BUFFER, 4).unwrap();
    let banc = porteur.pilote();
    assert_eq!(banc.blobs.len(), 2);
    let (ring, replies) = (&banc.blobs[0], &banc.blobs[1]);
    // Ni l'un ni l'autre n'est une mémoire Vulkan.
    assert_eq!((ring.blob, replies.blob), (0, 0));
    // Deux ressources du pilote, distinctes.
    assert_eq!((ring.resource, replies.resource), (0x100, 0x101));
    assert_eq!(ring.bytes, (layout.size as u64).div_ceil(PAGE) * PAGE);
    assert_eq!(ring.bytes % PAGE, 0);
    assert!(ring.bytes >= layout.size as u64);
    assert_eq!(replies.bytes, REPLY as u64);
}

#[test]
fn opening_declares_the_ring_in_one_submission_a_message_can_carry() {
    let mut porteur = open();
    let layout = Layout::new(BUFFER, 4).unwrap();
    let banc = porteur.pilote();
    assert_eq!(banc.direct.len(), 1);
    let command = &banc.direct[0];
    assert!(command.len() <= SUBMIT_MAX);
    assert_eq!(command.len() % 4, 0);
    // vkCreateRingMESA : la ressource de l'anneau et sa taille y sont.
    let words: Vec<u32> = (0..command.len() / 4).map(|i| word(command, i)).collect();
    assert!(words.contains(&0x100));
    assert!(words.contains(&(layout.size as u32)));
    // L'anneau est remis à zéro avant d'être déclaré.
    let ring = banc.blobs[0].memory.clone();
    assert_eq!((ring.word(layout.head), ring.word(layout.tail)), (0, 0));
}

#[test]
fn a_null_or_repeated_resource_is_refused() {
    for resources in [vec![0, 0x101], vec![0x100, 0], vec![0x100, 0x100]] {
        let banc = Banc {
            resources: Some(resources),
            ..Banc::default()
        };
        assert_eq!(
            Porteur::open(banc, reglages()).err(),
            Some(Ouverture::Resource)
        );
    }
}

#[test]
fn a_memory_shorter_than_asked_is_refused() {
    let banc = Banc {
        short: 1,
        ..Banc::default()
    };
    assert_eq!(
        Porteur::open(banc, reglages()).err(),
        Some(Ouverture::Memory)
    );
}

#[test]
fn a_driver_that_refuses_a_blob_or_the_declaration_is_reported() {
    for from in [0, 1] {
        let banc = Banc {
            refuse_from: Some(from),
            ..Banc::default()
        };
        assert_eq!(
            Porteur::open(banc, reglages()).err(),
            Some(Ouverture::Memory)
        );
    }
    let banc = Banc {
        broken: true,
        ..Banc::default()
    };
    assert_eq!(
        Porteur::open(banc, reglages()).err(),
        Some(Ouverture::Session(SessionError::Carrier))
    );
    // Des réglages qui ne tiennent pas debout : rien n'est demandé.
    let wrong = Reglages {
        ring_buffer: 1000,
        ..reglages()
    };
    assert_eq!(
        Porteur::open(Banc::default(), wrong).err(),
        Some(Ouverture::Layout)
    );
    let wrong = Reglages {
        reply_size: 0,
        ..reglages()
    };
    assert_eq!(
        Porteur::open(Banc::default(), wrong).err(),
        Some(Ouverture::Layout)
    );
}

#[test]
fn a_call_goes_through_the_ring_and_brings_the_answer_back() {
    let mut porteur = open();
    let command = [0xAB_u8; 24];
    let mut reply = [0u8; 8];
    porteur.call(&command, &mut reply).unwrap();
    assert_eq!(reply, [9, 8, 7, 6, 5, 4, 3, 2]);
    let banc = porteur.pilote();
    // L'hôte a lu la commande dans l'anneau, après l'annonce de la zone de
    // réponse ; rien n'est passé hors de l'anneau qu'un message ne porte.
    let read: Vec<u8> = banc.read.concat();
    assert!(read.ends_with(&command));
    assert!(read.len() > command.len());
    assert!(banc.direct.iter().all(|c| c.len() <= SUBMIT_MAX));
}

#[test]
fn a_command_without_reply_is_queued_and_identifiers_are_new() {
    let mut porteur = open();
    porteur.run(&[1u8; 16]).unwrap();
    assert_eq!(porteur.commands(), 1);
    let (a, b) = (porteur.id(), porteur.id());
    assert!(a != 0 && b != 0 && a != b);
}

#[test]
fn a_vulkan_memory_is_mapped_as_a_blob_of_its_identifier_in_whole_pages() {
    let mut porteur = open();
    let mut memory = porteur.map(0x1234, 5000).unwrap();
    memory.store(4996, 7).unwrap();
    let banc = porteur.pilote();
    let blob = banc.blobs.last().unwrap();
    assert_eq!((blob.blob, blob.bytes), (0x1234, 8192));
    assert_eq!(blob.memory.word(4996), 7);
    // Une taille déjà entière n'est pas agrandie.
    let _ = porteur.map(0x1235, 8192).unwrap();
    assert_eq!(porteur.pilote().blobs.last().unwrap().bytes, 8192);
}

#[test]
fn an_exported_memory_is_the_blob_the_driver_numbered() {
    let mut porteur = open();
    let projected = porteur.pilote().blobs.len();
    assert_eq!(porteur.export(0x1234, 5000), Ok(0x900));
    let banc = porteur.pilote();
    assert_eq!(banc.exported, [(0x1234, 8192)]);
    assert_eq!(banc.blobs.len(), projected, "rien n'est projeté");
    // Refusée par le pilote, ou rendue sans numéro.
    banc.resources = Some(vec![]);
    assert!(porteur.export(0x1234, 5000).is_err());
    porteur.pilote().resources = Some(vec![0; 3]);
    assert!(porteur.export(0x1234, 5000).is_err());
    porteur.pilote().resources = None;
    assert!(porteur.export(0, 5000).is_err());
    assert!(porteur.export(0x1235, 0).is_err());
}

#[test]
fn a_mapping_the_driver_refuses_or_shortens_is_a_memory_error() {
    let mut porteur = open();
    // Ni vide, ni sans identifiant, ni démesurée.
    assert_eq!(porteur.map(0x1234, 0).err(), Some(TransportError::Memory));
    assert_eq!(porteur.map(0, 4096).err(), Some(TransportError::Memory));
    assert_eq!(
        porteur.map(0x1234, u64::MAX).err(),
        Some(TransportError::Memory)
    );
    assert_eq!(porteur.pilote().blobs.len(), 2);
    porteur.pilote().short = 1;
    assert_eq!(
        porteur.map(0x1234, 4096).err(),
        Some(TransportError::Memory)
    );
    porteur.pilote().short = 0;
    porteur.pilote().resources = Some(vec![0, 0, 0, 0]);
    assert_eq!(
        porteur.map(0x1235, 4096).err(),
        Some(TransportError::Memory)
    );
    porteur.pilote().resources = None;
    porteur.pilote().refuse_from = Some(0);
    assert_eq!(
        porteur.map(0x1236, 4096).err(),
        Some(TransportError::Memory)
    );
}

#[test]
fn a_host_that_gives_up_or_sleeps_is_told_apart() {
    let mut porteur = open();
    porteur.pilote().asleep = true;
    let mut reply = [0u8; 8];
    assert_eq!(
        porteur.call(&[0u8; 16], &mut reply).err(),
        Some(TransportError::Timeout)
    );
    assert_eq!(porteur.last_error(), Some(SessionError::Timeout));
    // Le délai est celui des réglages, à l'horloge du pilote.
    assert!(porteur.pilote().clock >= 2_000_000);
    assert!(porteur.pilote().clock < 4_100_000);

    let mut porteur = open();
    porteur.pilote().fatal = true;
    assert_eq!(
        porteur.call(&[0u8; 16], &mut reply).err(),
        Some(TransportError::Refused)
    );
    assert_eq!(porteur.last_error(), Some(SessionError::Refused));
}

#[test]
fn the_port_never_hands_the_driver_more_than_a_message_carries() {
    let mut porteur = open();
    let port: &mut Port<Banc> = porteur.port();
    let before = port.pilote.direct.len();
    assert_eq!(Carrier::submit(port, &[0u8; SUBMIT_MAX + 4]), None);
    assert_eq!(Carrier::submit(port, &[]), None);
    assert_eq!(Carrier::submit(port, &[0u8; 6]), None);
    assert_eq!(port.pilote.direct.len(), before);
    assert_eq!(Carrier::submit(port, &[0u8; SUBMIT_MAX]), Some(()));
    assert_eq!(port.pilote.direct.len(), before + 1);
}

#[test]
fn waiting_and_the_clock_are_the_drivers() {
    let mut porteur = open();
    let before = porteur.now();
    porteur.wait(250);
    assert_eq!(porteur.now(), before + 250);
}

#[test]
fn a_borrowed_driver_survives_its_carrier() {
    // Le service garde son pilote : une ouverture refusée, puis une
    // session entière, sur le même.
    let mut banc = Banc {
        refuse_from: Some(0),
        answer: vec![1, 2, 3, 4],
        ..Banc::default()
    };
    assert!(Porteur::open(&mut banc, reglages()).is_err());
    banc.refuse_from = None;
    {
        let mut porteur = Porteur::open(&mut banc, reglages()).unwrap();
        let mut reply = [0_u8; 4];
        porteur.call(&[1, 0, 0, 0, 0, 0, 0, 0], &mut reply).unwrap();
        assert_eq!(reply, [1, 2, 3, 4]);
    }
    // Le pilote est toujours là, avec ce que la session y a créé.
    assert_eq!(banc.blobs.len(), 2);
}

/// Une mémoire confiée : des pages entières, par un pilote emprunté comme par
/// un autre ; un refus du pilote est un refus propre.
#[test]
fn a_lent_memory_is_numbered_by_the_driver_and_taken_back() {
    let mut banc = Banc::default();
    let mut porteur = Porteur::open(&mut banc, reglages()).unwrap();
    assert_eq!(porteur.lend(7, 5000), Err(TransportError::Refused));
    assert_eq!(porteur.recall(9), Err(TransportError::Refused));
    porteur.pilote().lend_as = Some(9);
    assert_eq!(porteur.lend(0, 5000), Err(TransportError::Memory));
    assert_eq!(porteur.lend(7, 5000), Ok(9));
    assert_eq!(porteur.pilote().lent, [(7, 8192)]);
    assert_eq!(porteur.recall(8), Err(TransportError::Refused));
    assert_eq!(porteur.recall(9), Ok(()));
    assert!(porteur.pilote().lent.is_empty());
    porteur.pilote().lend_as = Some(0);
    assert_eq!(porteur.lend(7, 5000), Err(TransportError::Memory));
    // Sans réponse, il en existe peut-être un : ce n'est pas un refus.
    porteur.pilote().mute = true;
    assert_eq!(porteur.lend(7, 5000), Err(TransportError::Timeout));
}
