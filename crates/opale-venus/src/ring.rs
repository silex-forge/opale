//! L'anneau de commandes de Venus.
//!
//! Une mémoire partagée avec l'hôte : trois mots (`head`, `tail`, `status`)
//! chacun sur sa ligne de cache, puis un tampon circulaire dont la taille est
//! une puissance de deux. Opale écrit ses commandes dans le tampon et avance
//! `tail` ; l'hôte les lit et avance `head` ; `status` dit si l'hôte dort
//! (il faut alors le réveiller par `vkNotifyRingMESA`, hors de l'anneau) ou
//! s'il a renoncé.
//!
//! `head` et `status` sont écrits par l'hôte : ils sont **hostiles**. `head`
//! ne recule jamais et ne dépasse jamais `tail` ; un hôte qui dit autre chose
//! est refusé ([`RingError::Hostile`]) et l'anneau ne sert plus. L'anneau ne
//! boucle jamais de lui-même : attendre de la place ou une réponse est
//! l'affaire de l'appelant, qui borne son attente.

/// L'hôte dort : le réveiller par `vkNotifyRingMESA`.
pub const STATUS_IDLE: u32 = 1 << 0;
/// L'hôte a renoncé (commande refusée, contexte perdu).
pub const STATUS_FATAL: u32 = 1 << 1;
/// L'hôte dit qu'il est vivant (surveillance, non utilisée ici).
pub const STATUS_ALIVE: u32 = 1 << 2;

/// Plus petit tampon admis, en octets.
pub const MIN_BUFFER: u32 = 4096;
/// Plus grand tampon admis, en octets.
pub const MAX_BUFFER: u32 = 1 << 24;

/// La mémoire partagée avec l'hôte. Tout décalage est en octets depuis le
/// début de la mémoire ; toute demande hors bornes rend `None`.
///
/// # Contrat d'ordre
///
/// « Atomique » ne suffit pas : l'anneau compte sur **l'ordre** des accès,
/// et qui réalise ce trait doit le tenir.
///
/// - Les octets donnés à [`Shared::write`] sont visibles de l'hôte **avant**
///   tout [`Shared::store`] fait ensuite : l'anneau écrit la commande puis
///   avance `tail`, et l'hôte lit jusqu'à `tail` dès qu'il le voit.
/// - Un [`Shared::store`] est visible de l'hôte **avant** que le
///   [`Shared::load`] suivant ne lise : l'anneau écrit `tail` puis lit
///   `status` pour savoir si l'hôte dort ; l'hôte fait l'inverse (il écrit
///   `status` puis relit `tail`). Si l'un des deux côtés laisse sa lecture
///   passer devant son écriture, chacun peut croire l'autre éveillé, et la
///   commande attend sans fin.
///
/// Sur un processeur à mémoire partagée cela veut dire : écritures et
/// lectures de mots **séquentiellement cohérentes** (`SeqCst`, ou une
/// barrière complète entre l'écriture de `tail` et la lecture de `status`).
/// `Relaxed`, ou `Release` pour l'écriture et `Acquire` pour la lecture, ne
/// suffisent pas : ils n'ordonnent pas une écriture avant une lecture d'un
/// autre mot. Le banc d'essai est en `SeqCst`.
pub trait Shared {
    /// Lit un mot que l'hôte peut changer à tout instant (lecture atomique).
    fn load(&self, offset: usize) -> Option<u32>;
    /// Écrit un mot que l'hôte lit à tout instant (écriture atomique).
    fn store(&mut self, offset: usize, value: u32) -> Option<()>;
    /// Copie des octets vers la mémoire.
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()>;
    /// Copie des octets depuis la mémoire. Ce qui est lu est une copie :
    /// l'hôte ne peut plus la changer sous les yeux de qui la juge.
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()>;
}

/// Où sont les mots et le tampon dans la mémoire (disposition de Mesa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Décalage de `head`.
    pub head: usize,
    /// Décalage de `tail`.
    pub tail: usize,
    /// Décalage de `status`.
    pub status: usize,
    /// Décalage du tampon.
    pub buffer: usize,
    /// Taille du tampon : une puissance de deux.
    pub buffer_size: u32,
    /// Décalage de la zone annexe.
    pub extra: usize,
    /// Taille de la zone annexe.
    pub extra_size: usize,
    /// Taille de toute la mémoire.
    pub size: usize,
}

impl Layout {
    /// La disposition d'un anneau dont le tampon a cette taille ; `None` si
    /// elle n'est pas une puissance de deux entre [`MIN_BUFFER`] et
    /// [`MAX_BUFFER`].
    #[must_use]
    pub fn new(buffer_size: u32, extra_size: usize) -> Option<Self> {
        if !buffer_size.is_power_of_two() || !(MIN_BUFFER..=MAX_BUFFER).contains(&buffer_size) {
            return None;
        }
        let buffer = 192usize;
        let extra = buffer.checked_add(usize::try_from(buffer_size).ok()?)?;
        Some(Self {
            head: 0,
            tail: 64,
            status: 128,
            buffer,
            buffer_size,
            extra,
            extra_size,
            size: extra.checked_add(extra_size)?,
        })
    }
}

/// Refus de l'anneau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingError {
    /// La mémoire partagée est trop petite pour la disposition, ou une
    /// écriture y a échoué. Définitif : l'état de l'anneau et celui de la
    /// mémoire ne s'accordent peut-être plus.
    Memory,
    /// La disposition n'est pas celle que [`Layout::new`] calcule.
    Layout,
    /// Commande vide, non alignée sur quatre octets, ou plus grande que la
    /// moitié du tampon.
    Command,
    /// Pas assez de place : l'hôte n'a pas encore lu. À retenter.
    Busy,
    /// L'hôte a renoncé (`STATUS_FATAL`). Définitif, même s'il retire le
    /// bit.
    Fatal,
    /// L'hôte ment : `head` a reculé ou dépassé `tail`.
    Hostile,
}

/// Une commande écrite dans l'anneau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Submitted {
    /// Position de `tail` après la commande : elle est exécutée quand `head`
    /// l'a atteinte ([`Ring::done`]).
    pub seqno: u32,
    /// L'hôte dormait : le réveiller par `vkNotifyRingMESA` avec ce `seqno`.
    pub notify: bool,
}

/// L'anneau, vu d'Opale.
#[derive(Debug)]
pub struct Ring {
    layout: Layout,
    head: u32,
    tail: u32,
    /// Pourquoi l'anneau est perdu, s'il l'est : définitif.
    dead: Option<RingError>,
}

impl Ring {
    /// Prépare un anneau neuf : `head`, `tail` et `status` à zéro.
    pub fn new(layout: Layout, memory: &mut impl Shared) -> Result<Self, RingError> {
        // Une disposition écrite à la main (taille qui n'est pas une
        // puissance de deux, mots dans le tampon) donnerait un anneau faux.
        if Layout::new(layout.buffer_size, layout.extra_size) != Some(layout) {
            return Err(RingError::Layout);
        }
        for offset in [layout.head, layout.tail, layout.status] {
            memory.store(offset, 0).ok_or(RingError::Memory)?;
        }
        // La fin du tampon doit être dans la mémoire.
        let last = layout.extra.checked_sub(4).ok_or(RingError::Memory)?;
        memory.write(last, &[0; 4]).ok_or(RingError::Memory)?;
        Ok(Self {
            layout,
            head: 0,
            tail: 0,
            dead: None,
        })
    }

    /// La disposition.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Octets écrits que l'hôte n'a pas encore lus, d'après le dernier
    /// `head` jugé.
    #[must_use]
    pub fn pending(&self) -> u32 {
        self.tail.wrapping_sub(self.head)
    }

    /// La position d'écriture : le numéro de la dernière commande écrite.
    #[must_use]
    pub fn tail(&self) -> u32 {
        self.tail
    }

    /// Perd l'anneau pour de bon, et rend la raison.
    fn lose(&mut self, reason: RingError) -> RingError {
        self.dead = Some(reason);
        reason
    }

    /// Lit `status` et `head`, et les juge. Rend `status`.
    ///
    /// Un anneau perdu (hôte qui a renoncé, hôte menteur, mémoire en panne)
    /// le reste : la même raison est rendue à chaque appel.
    pub fn observe(&mut self, memory: &impl Shared) -> Result<u32, RingError> {
        if let Some(reason) = self.dead {
            return Err(reason);
        }
        let Some(status) = memory.load(self.layout.status) else {
            return Err(self.lose(RingError::Memory));
        };
        if status & STATUS_FATAL != 0 {
            return Err(self.lose(RingError::Fatal));
        }
        let Some(head) = memory.load(self.layout.head) else {
            return Err(self.lose(RingError::Memory));
        };
        // Ce que l'hôte dit avoir lu depuis la dernière fois ne peut pas
        // dépasser ce qui restait à lire : cela refuse d'un coup un `head`
        // qui recule et un `head` qui dépasse `tail`.
        if head.wrapping_sub(self.head) > self.pending() {
            return Err(self.lose(RingError::Hostile));
        }
        self.head = head;
        Ok(status)
    }

    /// L'hôte a exécuté la commande de ce `seqno`, d'après le dernier `head`
    /// jugé.
    #[must_use]
    pub fn done(&self, seqno: u32) -> bool {
        self.tail.wrapping_sub(seqno) >= self.pending()
    }

    /// Efface les commandes déjà lues : elles restent sinon dans le tampon
    /// jusqu'à ce que d'autres les recouvrent. L'hôte ne lit qu'entre `head`
    /// et `tail` : rien ne doit l'attendre ([`RingError::Busy`]).
    pub fn scrub(&mut self, memory: &mut impl Shared) -> Result<(), RingError> {
        const ZEROS: [u8; 256] = [0; 256];
        self.observe(memory)?;
        if self.pending() != 0 {
            return Err(RingError::Busy);
        }
        // Le tampon est une puissance de deux, d'au moins MIN_BUFFER octets :
        // un nombre entier de blocs.
        for at in (self.layout.buffer..self.layout.extra).step_by(ZEROS.len()) {
            if memory.write(at, &ZEROS).is_none() {
                return Err(self.lose(RingError::Memory));
            }
        }
        Ok(())
    }

    /// Écrit une commande et avance `tail`.
    pub fn submit(
        &mut self,
        memory: &mut impl Shared,
        command: &[u8],
    ) -> Result<Submitted, RingError> {
        let size = self.layout.buffer_size;
        let len = u32::try_from(command.len()).map_err(|_| RingError::Command)?;
        if len == 0 || len % 4 != 0 || len > size / 2 {
            return Err(RingError::Command);
        }
        self.observe(memory)?;
        if len > size.saturating_sub(self.pending()) {
            return Err(RingError::Busy);
        }
        let at = self.tail & size.wrapping_sub(1);
        let first =
            usize::try_from(len.min(size.wrapping_sub(at))).map_err(|_| RingError::Command)?;
        let (start, rest) = command.split_at_checked(first).ok_or(RingError::Command)?;
        let offset = usize::try_from(at)
            .ok()
            .and_then(|at| self.layout.buffer.checked_add(at))
            .ok_or(RingError::Memory)?;
        // `tail` n'avance, ici comme chez l'hôte, que si tout est écrit ;
        // une écriture qui échoue perd l'anneau.
        let tail = self.tail.wrapping_add(len);
        let written = memory
            .write(offset, start)
            .and_then(|()| memory.write(self.layout.buffer, rest))
            .and_then(|()| memory.store(self.layout.tail, tail));
        if written.is_none() {
            return Err(self.lose(RingError::Memory));
        }
        self.tail = tail;
        // `status` est lu après que `tail` est écrit : un hôte qui s'endort
        // entre les deux relit `tail` avant de dormir.
        let Some(status) = memory.load(self.layout.status) else {
            return Err(self.lose(RingError::Memory));
        };
        if status & STATUS_FATAL != 0 {
            return Err(self.lose(RingError::Fatal));
        }
        Ok(Submitted {
            seqno: self.tail,
            notify: status & STATUS_IDLE != 0,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::arithmetic_side_effects)]
    extern crate std;
    use super::*;
    use std::vec::Vec;

    /// Une mémoire partagée d'essai : l'« hôte » y écrit directement.
    struct Memory(Vec<u8>);

    impl Memory {
        fn new(layout: &Layout) -> Self {
            Self(std::vec![0xAA; layout.size])
        }
        /// L'hôte écrit un mot.
        fn host(&mut self, offset: usize, value: u32) {
            self.0[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    impl Shared for Memory {
        fn load(&self, offset: usize) -> Option<u32> {
            let mut word = [0; 4];
            self.read(offset, &mut word)?;
            Some(u32::from_le_bytes(word))
        }
        fn store(&mut self, offset: usize, value: u32) -> Option<()> {
            self.write(offset, &value.to_le_bytes())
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

    fn ring() -> (Ring, Memory, Layout) {
        let layout = Layout::new(4096, 4).unwrap();
        let mut memory = Memory::new(&layout);
        let ring = Ring::new(layout, &mut memory).unwrap();
        (ring, memory, layout)
    }

    #[test]
    fn the_layout_is_the_one_of_the_reference_driver() {
        let layout = Layout::new(128 * 1024, 4).unwrap();
        assert_eq!(
            (layout.head, layout.tail, layout.status, layout.buffer),
            (0, 64, 128, 192)
        );
        assert_eq!(
            (layout.extra, layout.size),
            (192 + 131_072, 192 + 131_072 + 4)
        );
        for bad in [0, 1, 2048, 4097, 6000, MAX_BUFFER * 2] {
            assert_eq!(Layout::new(bad, 0), None, "{bad}");
        }
    }

    #[test]
    fn a_new_ring_is_zeroed_and_needs_its_whole_memory() {
        let (ring, memory, layout) = ring();
        assert_eq!(
            (
                memory.load(layout.head),
                memory.load(layout.tail),
                memory.load(layout.status)
            ),
            (Some(0), Some(0), Some(0))
        );
        assert_eq!(ring.pending(), 0);
        let mut short = Memory(std::vec![0; layout.extra - 1]);
        assert_eq!(Ring::new(layout, &mut short).err(), Some(RingError::Memory));
    }

    #[test]
    fn a_command_is_written_then_tail_moves() {
        let (mut ring, mut memory, layout) = ring();
        let sent = ring.submit(&mut memory, &[1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!(
            sent,
            Submitted {
                seqno: 8,
                notify: false
            }
        );
        assert_eq!(memory.load(layout.tail), Some(8));
        assert_eq!(
            &memory.0[layout.buffer..layout.buffer + 8],
            [1, 2, 3, 4, 5, 6, 7, 8]
        );
        assert!(!ring.done(8));
        // L'hôte lit la moitié : pas encore fait ; puis tout.
        memory.host(layout.head, 4);
        ring.observe(&memory).unwrap();
        assert!(!ring.done(8));
        memory.host(layout.head, 8);
        ring.observe(&memory).unwrap();
        assert!(ring.done(8));
        assert_eq!(ring.pending(), 0);
    }

    #[test]
    fn a_scrubbed_ring_keeps_no_command_and_goes_on() {
        let (mut ring, mut memory, layout) = ring();
        ring.submit(&mut memory, &[7; 2048]).unwrap();
        // L'hôte n'a pas tout lu : rien n'est touché.
        memory.host(layout.head, 2044);
        assert_eq!(ring.scrub(&mut memory), Err(RingError::Busy));
        assert_eq!(memory.0[layout.buffer + 2047], 7);
        memory.host(layout.head, 2048);
        ring.scrub(&mut memory).unwrap();
        assert!(
            memory.0[layout.buffer..layout.extra]
                .iter()
                .all(|b| *b == 0)
        );
        assert_eq!(&memory.0[layout.extra..], [0xAA; 4]);
        assert_eq!(memory.load(layout.tail), Some(2048));
        assert_eq!(ring.submit(&mut memory, &[1; 4]).unwrap().seqno, 2052);
        // Une mémoire qui manque perd l'anneau.
        memory.host(layout.head, 2052);
        memory.0.truncate(layout.extra - 1);
        assert_eq!(ring.scrub(&mut memory), Err(RingError::Memory));
        assert_eq!(ring.observe(&memory), Err(RingError::Memory));
    }

    #[test]
    fn malformed_commands_are_refused_and_nothing_moves() {
        let (mut ring, mut memory, layout) = ring();
        for bad in [&[][..], &[0; 3], &[0; 6], &[0; 2052]] {
            assert_eq!(ring.submit(&mut memory, bad), Err(RingError::Command));
        }
        assert_eq!(memory.load(layout.tail), Some(0));
        // La moitié du tampon passe.
        ring.submit(&mut memory, &[0; 2048]).unwrap();
    }

    #[test]
    fn a_full_ring_says_busy_until_the_host_reads() {
        let (mut ring, mut memory, layout) = ring();
        ring.submit(&mut memory, &[1; 2048]).unwrap();
        ring.submit(&mut memory, &[2; 2044]).unwrap();
        assert_eq!(ring.submit(&mut memory, &[3; 8]), Err(RingError::Busy));
        assert_eq!(memory.load(layout.tail), Some(4092), "rien n'a été écrit");
        memory.host(layout.head, 2048);
        // La commande passe la fin du tampon : quatre octets au bout, quatre
        // au début.
        let sent = ring.submit(&mut memory, &[3, 3, 3, 3, 4, 4, 4, 4]).unwrap();
        assert_eq!(sent.seqno, 4100);
        assert_eq!(
            &memory.0[layout.buffer + 4092..layout.buffer + 4096],
            [3; 4]
        );
        assert_eq!(&memory.0[layout.buffer..layout.buffer + 4], [4; 4]);
        // La zone annexe, juste après le tampon, n'a pas été touchée.
        assert_eq!(&memory.0[layout.extra..], [0xAA; 4]);
    }

    #[test]
    fn a_sleeping_host_must_be_notified() {
        let (mut ring, mut memory, layout) = ring();
        memory.host(layout.status, STATUS_IDLE | STATUS_ALIVE);
        assert!(ring.submit(&mut memory, &[0; 4]).unwrap().notify);
        memory.host(layout.status, STATUS_ALIVE);
        assert!(!ring.submit(&mut memory, &[0; 4]).unwrap().notify);
    }

    #[test]
    fn a_host_that_gave_up_is_reported() {
        let (mut ring, mut memory, layout) = ring();
        ring.submit(&mut memory, &[0; 4]).unwrap();
        memory.host(layout.status, STATUS_FATAL);
        assert_eq!(ring.observe(&memory), Err(RingError::Fatal));
        assert_eq!(ring.submit(&mut memory, &[0; 4]), Err(RingError::Fatal));
        assert_eq!(
            memory.load(layout.tail),
            Some(4),
            "rien n'est écrit pour un hôte qui a renoncé"
        );
    }

    #[test]
    fn a_lying_host_is_refused_for_good() {
        // `head` au-delà de `tail`.
        let (mut ring, mut memory, layout) = ring();
        ring.submit(&mut memory, &[0; 8]).unwrap();
        memory.host(layout.head, 12);
        assert_eq!(ring.observe(&memory), Err(RingError::Hostile));
        // Même si l'hôte se ravise, l'anneau ne sert plus.
        memory.host(layout.head, 8);
        assert_eq!(ring.observe(&memory), Err(RingError::Hostile));
        assert_eq!(ring.submit(&mut memory, &[0; 4]), Err(RingError::Hostile));
        assert!(
            !ring.done(8),
            "une commande n'est jamais dite faite sur la foi d'un hôte refusé"
        );

        // `head` qui recule.
        let (mut ring, mut memory, layout) = self::ring();
        ring.submit(&mut memory, &[0; 8]).unwrap();
        memory.host(layout.head, 8);
        ring.observe(&memory).unwrap();
        memory.host(layout.head, 4);
        assert_eq!(ring.observe(&memory), Err(RingError::Hostile));

        // `head` absurde sur un anneau vide.
        let (mut ring, mut memory, layout) = self::ring();
        memory.host(layout.head, u32::MAX);
        assert_eq!(ring.submit(&mut memory, &[0; 4]), Err(RingError::Hostile));
        assert_eq!(memory.load(layout.tail), Some(0));
    }

    #[test]
    fn positions_wrap_around_the_32_bits() {
        let (mut ring, mut memory, layout) = ring();
        // Un anneau qui a déjà beaucoup servi : positions près du bout.
        ring.head = u32::MAX - 7;
        ring.tail = u32::MAX - 7;
        memory.host(layout.head, u32::MAX - 7);
        let sent = ring.submit(&mut memory, &[9; 16]).unwrap();
        assert_eq!(sent.seqno, 8, "tail a fait le tour");
        assert!(!ring.done(sent.seqno));
        memory.host(layout.head, u32::MAX - 3);
        ring.observe(&memory).unwrap();
        assert!(!ring.done(sent.seqno));
        memory.host(layout.head, 8);
        ring.observe(&memory).unwrap();
        assert!(ring.done(sent.seqno));
        // Et le mensonge reste vu de l'autre côté du tour.
        memory.host(layout.head, 12);
        assert_eq!(ring.observe(&memory), Err(RingError::Hostile));
    }
}
