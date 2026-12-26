//! La session : l'anneau, la zone de réponse, les délais et les identifiants,
//! face à un porteur d'essai dont l'hôte lit, dort, renonce, ment ou se tait.
//! L'horloge est celle du porteur : aucun essai n'attend pour de vrai.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use opale_venus::ring::{Layout, STATUS_FATAL, STATUS_IDLE, Shared};
use opale_venus::session::{Carrier, Config, Session, SessionError};

/// Une mémoire partagée d'essai.
struct Memory(Vec<u8>);

impl Memory {
    fn word(&self, offset: usize) -> u32 {
        u32::from_le_bytes(self.0[offset..offset + 4].try_into().unwrap())
    }
    fn set(&mut self, offset: usize, value: u32) {
        self.0[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
}

impl Shared for Memory {
    fn load(&self, offset: usize) -> Option<u32> {
        Some(u32::from_le_bytes(
            self.0
                .get(offset..offset.checked_add(4)?)?
                .try_into()
                .ok()?,
        ))
    }
    fn store(&mut self, offset: usize, value: u32) -> Option<()> {
        self.0
            .get_mut(offset..offset.checked_add(4)?)?
            .copy_from_slice(&value.to_le_bytes());
        Some(())
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        self.0
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        out.copy_from_slice(self.0.get(offset..offset.checked_add(out.len())?)?);
        Some(())
    }
}

/// Ce que fait l'hôte d'essai à chaque pause de la session.
#[derive(Clone, Copy, PartialEq)]
enum Host {
    /// Lit tout ce qui attend, écrit sa réponse.
    Honest,
    /// Ne lit rien avant ce nombre de pauses.
    Late(u32),
    /// Ne lit jamais rien.
    Asleep,
    /// Lit, mais n'écrit jamais de réponse.
    Mute,
    /// Renonce : état FATAL.
    Fatal,
    /// Annonce une lecture au-delà de ce qui est écrit.
    Liar,
    /// Dort, et ne lit que lorsqu'on le réveille.
    OnWake,
}

struct Bench {
    ring: Memory,
    replies: Memory,
    layout: Layout,
    host: Host,
    /// Ce que l'hôte écrit en réponse.
    answer: Vec<u8>,
    /// Les commandes passées hors de l'anneau.
    direct: Vec<Vec<u8>>,
    /// Ce que l'hôte a lu dans l'anneau, lecture par lecture.
    read: Vec<Vec<u8>>,
    /// L'horloge, en microsecondes ; `None` : elle est figée.
    clock: Option<u64>,
    pauses: u32,
    waited: u64,
    /// Le porteur refuse les commandes hors anneau.
    broken: bool,
    /// L'hôte s'endort (bit IDLE) dès qu'il a tout lu.
    sleepy: bool,
    /// Microsecondes d'horloge par microseconde de pause demandée.
    drift: u64,
    /// L'horloge recule à chaque pause.
    reverse: bool,
}

const BUFFER: u32 = 4096;
const REPLY: usize = 256;

fn config() -> Config {
    Config {
        ring_id: 7,
        ring_resource: 31,
        buffer_size: BUFFER,
        reply_resource: 32,
        reply_size: REPLY,
        idle_timeout_ns: 1_000_000,
        command_timeout_us: 2_000_000,
        first_id: 0x1000,
    }
}

fn bench(host: Host) -> Bench {
    let layout = Layout::new(BUFFER, 4).unwrap();
    Bench {
        ring: Memory(vec![0x55; layout.size]),
        replies: Memory(vec![0; REPLY]),
        layout,
        host,
        answer: vec![1, 2, 3, 4, 5, 6, 7, 8],
        direct: Vec::new(),
        read: Vec::new(),
        clock: Some(1_000),
        pauses: 0,
        waited: 0,
        broken: false,
        sleepy: false,
        drift: 1,
        reverse: false,
    }
}

impl Bench {
    /// L'hôte lit tout ce qui attend.
    fn consume(&mut self) {
        let (head, tail) = (
            self.ring.word(self.layout.head),
            self.ring.word(self.layout.tail),
        );
        if head == tail {
            return;
        }
        let mut bytes = Vec::new();
        let mut at = head;
        while at != tail {
            bytes.push(self.ring.0[self.layout.buffer + (at % BUFFER) as usize]);
            at = at.wrapping_add(1);
        }
        self.read.push(bytes);
        if self.host != Host::Mute {
            let answer = self.answer.clone();
            self.replies.0[..answer.len()].copy_from_slice(&answer);
        }
        self.ring.set(self.layout.head, tail);
        if self.sleepy {
            self.ring.set(self.layout.status, STATUS_IDLE);
        }
    }
}

impl Carrier for Bench {
    type Memory = Memory;
    fn ring(&mut self) -> &mut Memory {
        &mut self.ring
    }
    fn replies(&mut self) -> &mut Memory {
        &mut self.replies
    }
    fn submit(&mut self, command: &[u8]) -> Option<()> {
        if self.broken {
            return None;
        }
        self.direct.push(command.to_vec());
        // Un réveil : l'hôte quitte le sommeil.
        if self.direct.len() > 1 && self.sleepy {
            self.ring.set(self.layout.status, 0);
        }
        if self.direct.len() > 1 && self.host == Host::OnWake {
            self.consume();
        }
        Some(())
    }
    fn now(&mut self) -> u64 {
        self.clock.unwrap_or(42)
    }
    fn pause(&mut self, micros: u32) {
        self.pauses += 1;
        self.waited += u64::from(micros);
        if let Some(clock) = &mut self.clock {
            *clock = if self.reverse {
                clock.saturating_sub(u64::from(micros))
            } else {
                clock.wrapping_add(u64::from(micros) * self.drift)
            };
        }
        match self.host {
            Host::Honest | Host::Mute => self.consume(),
            Host::Late(after) if self.pauses >= after => self.consume(),
            Host::Late(_) | Host::Asleep | Host::OnWake => {}
            Host::Fatal => self.ring.set(self.layout.status, STATUS_FATAL),
            Host::Liar => {
                let tail = self.ring.word(self.layout.tail);
                self.ring.set(self.layout.head, tail.wrapping_add(8));
            }
        }
    }
}

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}

/// Une commande d'essai : un numéro reconnaissable, puis du remplissage.
fn command(mark: u32, len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    bytes[..4].copy_from_slice(&mark.to_le_bytes());
    bytes
}

#[test]
fn opening_declares_the_ring_to_the_host() {
    let mut b = bench(Host::Honest);
    let session = Session::open(&mut b, config()).unwrap();
    assert_eq!(b.direct.len(), 1);
    let create = &b.direct[0];
    // vkCreateRingMESA (188), sans réponse, l'anneau 7, puis la disposition.
    assert_eq!(
        (
            word(create, 0),
            word(create, 1),
            word(create, 2),
            word(create, 3)
        ),
        (188, 0, 7, 0)
    );
    let l = b.layout;
    let expected: Vec<u64> = vec![
        31,
        0,
        l.size as u64,
        1_000_000,
        l.head as u64,
        l.tail as u64,
        l.status as u64,
        l.buffer as u64,
        u64::from(BUFFER),
        l.extra as u64,
        l.extra_size as u64,
    ];
    // Après l'en-tête (8), l'anneau (8), le pointeur (8), le type (4) et
    // pNext (8) : les drapeaux, la ressource, puis les champs de 64 bits.
    let fields = &create[36..];
    assert_eq!(word(fields, 0), 0, "flags");
    assert_eq!(word(fields, 1), 31, "resourceId");
    for (i, value) in expected.iter().enumerate().skip(1) {
        let at = 8 + (i - 1) * 8;
        assert_eq!(
            u64::from_le_bytes(fields[at..at + 8].try_into().unwrap()),
            *value,
            "champ {i}"
        );
    }
    // L'anneau est remis à zéro avant d'être déclaré.
    assert_eq!(
        (
            b.ring.word(l.head),
            b.ring.word(l.tail),
            b.ring.word(l.status)
        ),
        (0, 0, 0)
    );
    assert_eq!(session.commands(), 0);
}

#[test]
fn a_carrier_that_fails_or_a_wrong_size_refuses_the_session() {
    let mut b = bench(Host::Honest);
    b.broken = true;
    assert_eq!(
        Session::open(&mut b, config()).err(),
        Some(SessionError::Carrier)
    );
    let mut b = bench(Host::Honest);
    b.ring.0.truncate(1024);
    assert_eq!(
        Session::open(&mut b, config()).err(),
        Some(SessionError::Memory)
    );
    let mut b = bench(Host::Honest);
    let mut c = config();
    c.buffer_size = 1000;
    assert_eq!(Session::open(&mut b, c).err(), Some(SessionError::Layout));
    // Une zone de réponse plus petite que ce que la configuration annonce.
    let mut b = bench(Host::Honest);
    b.replies.0.truncate(REPLY - 1);
    assert_eq!(
        Session::open(&mut b, config()).err(),
        Some(SessionError::Memory)
    );
    // Des délais nuls : la session n'attendrait jamais.
    let mut b = bench(Host::Honest);
    let mut c = config();
    c.command_timeout_us = 0;
    assert_eq!(Session::open(&mut b, c).err(), Some(SessionError::Layout));
}

#[test]
fn identifiers_are_new_each_time_and_never_null() {
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    let ids: Vec<u64> = (0..100).map(|_| session.id().unwrap()).collect();
    assert_eq!(ids[0], 0x1001);
    assert!(ids.windows(2).all(|w| w[1] > w[0]));
    // Le compteur ne repasse jamais par zéro : épuisé, il refuse.
    let mut c = config();
    c.first_id = u64::MAX - 1;
    let mut session = Session::open(&mut bench(Host::Honest), c).unwrap();
    assert_eq!(session.id(), Some(u64::MAX));
    assert_eq!(session.id(), None);
    assert_eq!(session.id(), None);
}

#[test]
fn a_command_without_reply_does_not_wait() {
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    let seqno = session.run(&mut b, &command(0xC0FFEE, 16)).unwrap();
    assert_eq!((seqno, b.pauses, session.commands()), (16, 0, 1));
    assert_eq!(b.ring.word(b.layout.tail), 16);
    assert_eq!(b.ring.word(b.layout.buffer), 0xC0FFEE);
}

#[test]
fn a_call_announces_its_reply_zone_and_copies_the_answer() {
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    session
        .call(&mut b, &command(0xBEEF, 24), &mut reply)
        .unwrap();
    assert_eq!(reply, [1, 2, 3, 4, 5, 6, 7, 8]);
    // L'hôte a lu, d'un coup : vkSetReplyCommandStreamMESA (178) qui désigne
    // la ressource 32 depuis 0 sur toute la zone, puis la commande.
    let read = &b.read[0];
    assert_eq!((word(read, 0), word(read, 1)), (178, 0));
    assert_eq!(word(read, 4), 32, "ressource");
    assert_eq!(
        u64::from_le_bytes(read[20..28].try_into().unwrap()),
        0,
        "décalage"
    );
    assert_eq!(
        u64::from_le_bytes(read[28..36].try_into().unwrap()),
        REPLY as u64,
        "taille"
    );
    assert_eq!(word(&read[36..], 0), 0xBEEF);
    assert_eq!(read.len(), 36 + 24);
    assert_eq!(session.commands(), 2);
}

#[test]
fn a_stale_reply_never_passes_for_a_new_one() {
    // L'hôte exécute mais n'écrit rien : la réponse d'avant, restée dans la
    // zone, ne doit pas être rendue.
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    session.call(&mut b, &command(1, 16), &mut reply).unwrap();
    b.host = Host::Mute;
    let mut second = [0u8; 8];
    session.call(&mut b, &command(2, 16), &mut second).unwrap();
    assert_eq!(
        second, [0xFF; 8],
        "un type de commande impossible, que tout décodeur refuse"
    );
}

/// Deux réponses attendues à la suite (huit octets chacune), une seule écrite :
/// la seconde ne passe ni pour celle d'avant, ni pour un succès.
#[test]
fn a_second_reply_never_written_is_not_the_one_before() {
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    b.answer = vec![9; 16];
    let mut reply = [0u8; 16];
    session.call(&mut b, &command(1, 16), &mut reply).unwrap();
    assert_eq!(reply, [9; 16]);
    b.answer = vec![7; 8];
    session.call(&mut b, &command(2, 16), &mut reply).unwrap();
    assert_eq!((&reply[..8], &reply[8..]), (&[7; 8][..], &[0xFF; 8][..]));
}

#[test]
fn a_reply_larger_than_the_zone_is_refused_before_anything_is_sent() {
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = vec![0u8; REPLY + 1];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Reply)
    );
    assert_eq!((b.ring.word(b.layout.tail), session.commands()), (0, 0));
}

/// Les commandes s'effacent une fois lues : on attend l'hôte d'abord, et un
/// hôte qui ne lit pas refuse l'effacement.
#[test]
fn a_scrub_waits_for_the_host_then_leaves_no_command() {
    let mut b = bench(Host::Late(3));
    let mut session = Session::open(&mut b, config()).unwrap();
    session.run(&mut b, &command(0xC0FFEE, 16)).unwrap();
    session.scrub(&mut b).unwrap();
    assert!(b.pauses >= 3);
    let buffer = b.layout.buffer..b.layout.buffer + BUFFER as usize;
    assert!(b.ring.0[buffer].iter().all(|byte| *byte == 0));
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    session.run(&mut b, &command(0xC0FFEE, 16)).unwrap();
    assert_eq!(session.scrub(&mut b), Err(SessionError::Timeout));
}

#[test]
fn a_host_that_never_executes_times_out_by_the_injected_clock() {
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    let start = b.clock.unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    let elapsed = b.clock.unwrap() - start;
    assert!((2_000_000..2_010_000).contains(&elapsed), "{elapsed} µs");
    // Un délai dépassé n'est pas un mensonge : la session vit encore, et un
    // hôte qui se remet à lire est servi.
    b.host = Host::Honest;
    session.call(&mut b, &command(2, 16), &mut reply).unwrap();
}

#[test]
fn a_frozen_clock_does_not_make_the_wait_endless() {
    let mut b = bench(Host::Asleep);
    b.clock = None;
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    // Les pauses demandées tiennent lieu d'horloge.
    assert!(
        (2_000_000..2_010_000).contains(&b.waited),
        "{} µs",
        b.waited
    );
}

#[test]
fn a_clock_that_goes_backwards_is_not_followed() {
    let mut b = bench(Host::Asleep);
    b.clock = Some(u64::MAX - 10);
    let mut session = Session::open(&mut b, config()).unwrap();
    b.clock = Some(5);
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
}

#[test]
fn a_clock_that_goes_backwards_does_not_cut_a_wait_short() {
    // L'horloge recule pendant l'attente : ce n'est pas un délai dépassé,
    // l'hôte lent est attendu quand même.
    let mut b = bench(Host::Late(40));
    b.clock = Some(1_000_000);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    b.reverse = true;
    session.call(&mut b, &command(2, 16), &mut reply).unwrap();
    assert_eq!(b.pauses, 40);
    assert!(b.clock.unwrap() < 1_000_000);
}

#[test]
fn a_pause_longer_than_asked_still_ends_the_wait_on_time() {
    // Chaque pause dure cent fois ce qui est demandé (machine chargée) :
    // c'est l'horloge qui borne, pas le compte des pauses.
    let mut b = bench(Host::Asleep);
    b.drift = 100;
    let mut session = Session::open(&mut b, config()).unwrap();
    let start = b.clock.unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    assert!(b.waited < 30_000, "{} µs de pauses demandées", b.waited);
    assert!(b.clock.unwrap() - start < 2_200_000);
}

#[test]
fn wakes_follow_the_clock_or_the_pauses_whichever_says_the_host_slept() {
    // Horloge figée : les pauses demandées comptent, l'hôte endormi est
    // réveillé à chaque délai d'endormissement.
    let mut b = bench(Host::Asleep);
    b.clock = None;
    let mut session = Session::open(&mut b, config()).unwrap();
    let status = b.layout.status;
    b.ring.set(status, STATUS_IDLE);
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    assert!(session.notified() > 1_900, "{} réveils", session.notified());
    // Pauses plus longues que demandé, hôte qui s'endort après 10 ms : c'est
    // l'horloge qui dit qu'il s'est rendormi, à chaque pause.
    let mut b = bench(Host::Asleep);
    b.drift = 100;
    let mut c = config();
    c.idle_timeout_ns = 10_000_000;
    let mut session = Session::open(&mut b, c).unwrap();
    b.ring.set(status, STATUS_IDLE);
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    assert!(session.notified() >= 15, "{} réveils", session.notified());
}

#[test]
fn a_slow_host_is_waited_for() {
    let mut b = bench(Host::Late(40));
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    session.call(&mut b, &command(1, 16), &mut reply).unwrap();
    assert_eq!((reply[0], b.pauses), (1, 40));
}

#[test]
fn a_full_ring_waits_for_the_host_then_goes_on() {
    let mut b = bench(Host::Late(3));
    let mut session = Session::open(&mut b, config()).unwrap();
    // Trois commandes de 2000 octets dans un tampon de 4096 : la troisième
    // attend que l'hôte ait lu.
    for mark in 1..=3 {
        session.run(&mut b, &command(mark, 2000)).unwrap();
    }
    assert_eq!((session.full(), b.pauses, b.read.len()), (3, 3, 1));
    assert_eq!(b.read[0].len(), 4000);
    // Un hôte qui ne lit jamais : délai, et la session le dit.
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    session.run(&mut b, &command(1, 2000)).unwrap();
    session.run(&mut b, &command(2, 2000)).unwrap();
    assert_eq!(
        session.run(&mut b, &command(3, 2000)),
        Err(SessionError::Timeout)
    );
    assert_eq!(session.commands(), 2);
}

#[test]
fn a_command_the_ring_cannot_carry_is_refused() {
    let mut b = bench(Host::Honest);
    let mut session = Session::open(&mut b, config()).unwrap();
    assert_eq!(
        session.run(&mut b, &command(1, 2052)),
        Err(SessionError::Command)
    );
    assert_eq!(session.run(&mut b, &[1, 2, 3]), Err(SessionError::Command));
    assert_eq!(session.run(&mut b, &[]), Err(SessionError::Command));
    // Refuser une commande n'abîme rien.
    session.run(&mut b, &command(1, 16)).unwrap();
}

#[test]
fn a_host_that_gives_up_is_refused_for_good() {
    let mut b = bench(Host::Fatal);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Refused)
    );
    // L'hôte retire le bit : trop tard.
    b.host = Host::Honest;
    let status = b.layout.status;
    b.ring.set(status, 0);
    let tail = b.ring.word(b.layout.tail);
    assert_eq!(
        session.run(&mut b, &command(2, 16)),
        Err(SessionError::Refused)
    );
    assert_eq!(b.ring.word(b.layout.tail), tail, "plus rien n'est écrit");
}

#[test]
fn a_lying_host_is_refused_for_good() {
    let mut b = bench(Host::Liar);
    let mut session = Session::open(&mut b, config()).unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(1, 16), &mut reply),
        Err(SessionError::Hostile)
    );
    b.host = Host::Honest;
    assert_eq!(
        session.call(&mut b, &command(2, 16), &mut reply),
        Err(SessionError::Hostile)
    );
}

#[test]
fn a_sleeping_host_is_woken_but_not_flooded() {
    // L'hôte dort dès le départ et ne lit rien : chaque commande demande un
    // réveil, mais la session n'en envoie qu'un par délai d'endormissement
    // (1 ms), l'hôte ne pouvant pas s'être rendormi plus tôt.
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    let status = b.layout.status;
    b.ring.set(status, STATUS_IDLE);
    for mark in 0..10 {
        session.run(&mut b, &command(mark, 16)).unwrap();
    }
    assert_eq!((b.direct.len() - 1, session.notified()), (1, 1));
    // vkNotifyRingMESA (190) de l'anneau 7, avec le numéro de la commande.
    let notify = &b.direct[1];
    assert_eq!(
        (word(notify, 0), word(notify, 2), word(notify, 4)),
        (190, 7, 16)
    );
    // Pendant une attente, un réveil par milliseconde, pas un par tour.
    let mut reply = [0u8; 8];
    assert_eq!(
        session.call(&mut b, &command(99, 16), &mut reply),
        Err(SessionError::Timeout)
    );
    let woken = u64::from(session.notified());
    assert!((1_900..=2_100).contains(&woken), "{woken} réveils en 2 s");
    assert!(u64::from(b.pauses) >= woken);
}

#[test]
fn a_carrier_that_cannot_wake_the_host_is_reported() {
    let mut b = bench(Host::Asleep);
    let mut session = Session::open(&mut b, config()).unwrap();
    let status = b.layout.status;
    b.ring.set(status, STATUS_IDLE);
    b.broken = true;
    assert_eq!(
        session.run(&mut b, &command(1, 16)),
        Err(SessionError::Carrier)
    );
}

#[test]
fn a_full_ring_wakes_the_host_that_sleeps() {
    // L'hôte dort et ne lit que réveillé. La deuxième commande suit la
    // première de trop près pour un second réveil ; la troisième trouve
    // l'anneau plein : attendre sans réveiller l'hôte serait attendre pour
    // rien.
    let mut b = bench(Host::OnWake);
    b.sleepy = true;
    let mut session = Session::open(&mut b, config()).unwrap();
    let status = b.layout.status;
    b.ring.set(status, STATUS_IDLE);
    for mark in 1..=6 {
        session.run(&mut b, &command(mark, 2000)).unwrap();
    }
    assert!(session.full() > 0 && session.notified() >= 3);
    assert!(b.waited < 10_000, "{} µs d'attente", b.waited);
}
