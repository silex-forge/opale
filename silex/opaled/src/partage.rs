//! Une mémoire partagée projetée chez nous : un blob de la carte, ou la
//! mémoire où un client attend ses pixels. Tout l'`unsafe` du service est
//! ici.
//!
//! Ce qui est de l'autre côté (l'hôte, la carte, le client) lit et écrit
//! au même instant. Les **mots** de contrôle de Venus se lisent et
//! s'écrivent par opérations atomiques `SeqCst` : l'anneau exige qu'une
//! écriture précède la lecture d'un autre mot. Les **octets** passent par
//! `opale_memoire::Fenetre`, par accès volatils, ni atomiques ni ordonnés
//! entre eux : un mot lu pendant qu'on l'écrit peut être mêlé. La sûreté ne
//! vient donc pas de l'accès, mais de ce qui en est fait : une copie, prise
//! une fois, et jugée.

use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, MAX_MAP_PAGES, ObjectType, Rights, handle_close,
    handle_info, memory_map, memory_unmap,
};
use core::sync::atomic::{AtomicU32, Ordering};
use opale_memoire::Fenetre;
use opale_silex::coffre::Transfert;
use opale_silex::confiee::Lecture;
use opale_silex::projection::{Plages, Projection};
use opale_venus::ring::Shared;
use quartz_rt::say;

const PAGE: u64 = 4096;
/// Où les mémoires partagées sont projetées : à partir de 700 Gio, loin
/// du tas (512 à 516 Gio), sur 64 Gio. Une adresse n'est redonnée qu'une
/// fois sa projection retirée en entier : une projection oubliée ne retombe
/// pas sur la mémoire suivante.
const BASE: u64 = 700 << 30;
static PLAGES: Plages = Plages::new(BASE, BASE + (64 << 30));

/// Accès demandé en plus pour lire la mémoire d'un client. Basalte 0.38.0
/// laissera ce client la reprendre (`memory_revoke`), à condition que qui la
/// projette l'ait accepté : ce sera `ACCESS_REVOCABLE`. Un client qui la
/// reprend pendant une demande tue ce service, et y perd sa séance ; ses
/// projections à lui, le pilote ne les reprend qu'une fois la session finie.
const ACCESS_LENT: u64 = 0;

/// Une mémoire partagée, projetée en lecture, et en écriture sauf si un
/// client ne l'a prêtée que pour être lue.
#[derive(Debug)]
pub struct Partage {
    /// Rien une fois retirée.
    projection: Option<Projection>,
    fenetre: Fenetre,
    len: usize,
    handle: u64,
    /// Projetée aussi en écriture.
    writable: bool,
    /// Mémoire de la carte : ses octets sont chassés des caches du
    /// processeur avant d'être lus et après avoir été écrits.
    card: bool,
}

fn unmap(va: u64, left: u64) -> Result<u64, Error> {
    memory_unmap(u64::from(INIT_SELF), va, left)
}

/// Réessaie de retirer tout ce dont le retrait n'a pas été confirmé ; vrai
/// s'il n'en reste rien.
pub fn purger() -> bool {
    PLAGES.purger(unmap)
}

/// Ferme la poignée d'une mémoire ; vrai si le noyau l'a dit. Refusée, plus
/// rien n'est dit oublié ([`Plages::fermee`]) : toute poignée reçue d'un
/// client se ferme par ici.
pub fn fermer(handle: u64) -> bool {
    let closed = PLAGES.fermee(handle_close(handle));
    if !closed {
        say(b"opaled: handle not closed, nothing is said forgotten any more\n");
    }
    closed
}

impl Partage {
    /// Projette les `bytes` premiers octets (des pages entières) de la
    /// mémoire `handle`, et la prend : elle est fermée avec la projection.
    /// La poignée doit être une mémoire d'au moins `bytes` octets, et
    /// d'**exactement** `bytes` octets si `exact` (un blob du pilote).
    ///
    /// Refusée, la poignée est fermée.
    pub fn map(handle: u64, bytes: u64, exact: bool, card: bool) -> Option<Self> {
        Self::take(handle, bytes, (exact, card, true))
    }

    /// Projette en lecture seule les `bytes` premiers octets d'une mémoire
    /// prêtée par un client ; ni elle ni ses droits ne demandent plus.
    ///
    /// Refusée, la poignée est fermée.
    pub fn borrow(handle: u64, bytes: u64) -> Option<Self> {
        Self::take(handle, bytes, (false, false, false))
    }

    #[allow(unsafe_code)]
    fn take(handle: u64, bytes: u64, (exact, card, writable): (bool, bool, bool)) -> Option<Self> {
        let mapped = Self::place(handle, bytes, exact, writable);
        if mapped.is_none() {
            fermer(handle);
        }
        let (projection, len) = mapped?;
        // L'adresse d'une projection de ce processus : un entier que le
        // noyau a accepté, pas un pointeur dérivé d'un objet de Rust.
        let base = usize::try_from(projection.va()).unwrap_or(0);
        let base = core::ptr::with_exposed_provenance_mut::<u8>(base);
        // SAFETY: ces `len` octets commencent sur une page et viennent d'être
        // projetés, en écriture si `writable`, sans quoi `write` refuse ;
        // cette valeur ne sert plus une fois la projection retirée
        // ([`Partage::retirer`] la consomme, `Drop` est son dernier usage).
        let fenetre = unsafe { Fenetre::new(base, len) };
        Some(Self {
            projection: Some(projection),
            fenetre,
            len,
            handle,
            writable,
            card,
        })
    }

    fn place(handle: u64, bytes: u64, exact: bool, writable: bool) -> Option<(Projection, usize)> {
        let info = handle_info(handle, 0).ok()?;
        if info.word & 0xFF != ObjectType::Memory as u64 {
            return None;
        }
        // Les droits de la poignée : lire, projeter, et écrire s'il le faut.
        let read = Rights::READ.union(Rights::MAP);
        let (wanted, access) = if writable {
            (read.union(Rights::WRITE), ACCESS_READ | ACCESS_WRITE)
        } else {
            (read, ACCESS_READ | ACCESS_LENT)
        };
        let held = info.word >> 8 & 0x3FF;
        if held & quartz_rt::rights(wanted) != quartz_rt::rights(wanted) {
            return None;
        }
        if bytes == 0 || !bytes.is_multiple_of(PAGE) || info.bytes < bytes {
            return None;
        }
        if exact && info.bytes != bytes {
            return None;
        }
        let len = usize::try_from(bytes).ok()?;
        let pages = bytes / PAGE;
        let own = u64::from(INIT_SELF);
        let projection = Projection::ouvrir(
            &PLAGES,
            pages,
            MAX_MAP_PAGES,
            |va, first, count| memory_map(own, handle, va, first, count, access).map(|_| ()),
            unmap,
        )?;
        Some((projection, len))
    }

    /// Retire la projection et ferme la poignée ; vrai si les deux sont dits
    /// faits par le noyau.
    fn rendre(&mut self) -> bool {
        let Some(projection) = self.projection.take() else {
            return true;
        };
        // Refusée, elle est à l'inventaire : reprise une fois tout de suite.
        let gone = projection.fermer(&PLAGES, unmap) || purger();
        if !gone {
            say(b"opaled: projection not removed, its range is not used again\n");
        }
        fermer(self.handle) && gone
    }

    /// Le mot à ce décalage, s'il est aligné et dans la projection.
    #[allow(unsafe_code)]
    fn word(&self, offset: usize) -> Option<&AtomicU32> {
        if !offset.is_multiple_of(4) {
            return None;
        }
        let at = self.fenetre.at(offset, 4)?;
        // SAFETY: le décalage est aligné (la projection l'est sur une
        // page) et dans la projection, qui vit autant que `self` ; un mot
        // partagé avec un autre processus ou avec l'hôte se lit et
        // s'écrit par opérations atomiques.
        Some(unsafe { AtomicU32::from_ptr(at.cast()) })
    }

    /// Chasse ces octets des caches du processeur, dans les deux sens
    /// (mémoire de la carte seulement) : ce qu'on vient d'écrire part en
    /// mémoire, ce qu'on va lire en reviendra. Même raison que sur le banc
    /// de l'hôte (`opale-banc`, `sys.rs`) : une carte qui ne partage pas
    /// le dernier niveau de cache écrit sans que le cache le sache.
    #[allow(unsafe_code)]
    fn flush(&self, offset: usize, len: usize) {
        const LINE: usize = 64;
        if !self.card || len == 0 {
            return;
        }
        let start = offset.saturating_sub(offset % LINE);
        let end = offset.saturating_add(len).min(self.len);
        let Some(base) = self.fenetre.at(0, end) else {
            return;
        };
        // SAFETY: `mfence` n'a pas d'opérande ; `clflush` ne lit ni
        // n'écrit, et chaque adresse est dans la projection
        // (`start ≤ at < end ≤ len`). Ni l'une ni l'autre ne touche à la
        // pile ni aux drapeaux.
        unsafe {
            core::arch::asm!("mfence", options(nostack, preserves_flags));
            for at in (start..end).step_by(LINE) {
                core::arch::asm!(
                    "clflush [{}]",
                    in(reg) base.wrapping_add(at),
                    options(nostack, preserves_flags)
                );
            }
            core::arch::asm!("mfence", options(nostack, preserves_flags));
        }
    }
}

impl Shared for Partage {
    fn load(&self, offset: usize) -> Option<u32> {
        Some(self.word(offset)?.load(Ordering::SeqCst))
    }

    fn store(&mut self, offset: usize, value: u32) -> Option<()> {
        if !self.writable {
            return None;
        }
        self.word(offset)?.store(value, Ordering::SeqCst);
        Some(())
    }

    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        if !self.writable {
            return None;
        }
        self.fenetre.write(offset, bytes)?;
        self.flush(offset, bytes.len());
        Some(())
    }

    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        self.fenetre.at(offset, out.len())?;
        self.flush(offset, out.len());
        self.fenetre.read(offset, out)
    }
}

impl Lecture for Partage {
    fn bytes(&self) -> u64 {
        self.len as u64
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Option<()> {
        Shared::read(self, usize::try_from(offset).ok()?, out)
    }
}

impl Transfert for Partage {
    fn retirer(mut self) -> bool {
        self.rendre()
    }
}

/// Le secours : les mémoires de la carte, et ce qu'une erreur abandonne. Qui
/// doit savoir si c'est fait appelle [`Transfert::retirer`].
impl Drop for Partage {
    fn drop(&mut self) {
        let _ = self.rendre();
    }
}
