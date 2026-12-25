//! Une mémoire partagée projetée chez nous : un blob de la carte, ou la
//! mémoire où un client attend ses pixels. Tout l'`unsafe` du service est
//! ici.
//!
//! Ce qui est de l'autre côté (l'hôte, la carte, le client) lit et écrit
//! au même instant : les mots se lisent et s'écrivent par opérations
//! atomiques `SeqCst` (l'anneau de Venus exige qu'une écriture précède la
//! lecture d'un autre mot), les octets par accès volatils, un par un, et
//! tout ce qui est lu est une copie.

use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, INIT_SELF, MAX_MAP_PAGES, ObjectType, Rights, handle_close,
    handle_info, memory_map, memory_unmap,
};
use core::sync::atomic::{AtomicU32, Ordering};
use opale_silex::projection::{Plages, retirer};
use opale_venus::ring::Shared;
use quartz_rt::say;

const PAGE: u64 = 4096;
/// Où les mémoires partagées sont projetées : à partir de 700 Gio, loin
/// du tas (512 à 516 Gio), sur 64 Gio. Une adresse n'est redonnée qu'une
/// fois sa projection retirée en entier : une projection oubliée ne retombe
/// pas sur la mémoire suivante.
const BASE: u64 = 700 << 30;
static PLAGES: Plages = Plages::new(BASE, BASE + (64 << 30));

/// Retire les `pages` pages projetées à `va` ; vrai si c'est fait en entier.
fn unmap(va: u64, pages: u64) -> bool {
    let done = retirer(va, pages, |va, left| {
        memory_unmap(u64::from(INIT_SELF), va, left)
    });
    if !done {
        say(b"opaled: projection not removed, its range is not used again\n");
    }
    done
}

/// Une mémoire partagée, projetée en lecture et en écriture.
#[derive(Debug)]
pub struct Partage {
    va: u64,
    len: usize,
    handle: u64,
    /// Mémoire de la carte : ses octets sont chassés des caches du
    /// processeur avant d'être lus et après avoir été écrits.
    card: bool,
}

impl Partage {
    /// Projette les `bytes` premiers octets (des pages entières) de la
    /// mémoire `handle`, et la prend : elle est fermée avec la projection.
    /// La poignée doit être une mémoire d'au moins `bytes` octets, et
    /// d'**exactement** `bytes` octets si `exact` (un blob du pilote).
    ///
    /// Refusée, la poignée est fermée.
    pub fn map(handle: u64, bytes: u64, exact: bool, card: bool) -> Option<Self> {
        let mapped = Self::place(handle, bytes, exact);
        if mapped.is_none() {
            let _ = handle_close(handle);
        }
        let (va, len) = mapped?;
        Some(Self {
            va,
            len,
            handle,
            card,
        })
    }

    fn place(handle: u64, bytes: u64, exact: bool) -> Option<(u64, usize)> {
        let info = handle_info(handle, 0).ok()?;
        if info.word & 0xFF != ObjectType::Memory as u64 {
            return None;
        }
        // Les droits de la poignée : lire, écrire, projeter.
        let wanted = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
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
        // Une page de garde après chaque projection.
        let span = bytes.checked_add(PAGE)?;
        let va = PLAGES.prendre(span)?;
        let mut done = 0;
        while done < pages {
            let count = pages.saturating_sub(done).min(MAX_MAP_PAGES);
            let at = va.saturating_add(done.saturating_mul(PAGE));
            if memory_map(
                u64::from(INIT_SELF),
                handle,
                at,
                done,
                count,
                ACCESS_READ | ACCESS_WRITE,
            )
            .is_err()
            {
                // Ce que l'appel refusé a projeté n'est pas connu : la plage
                // ne ressert pas.
                let _ = unmap(va, done);
                return None;
            }
            done = done.saturating_add(count);
        }
        Some((va, len))
    }

    fn pointer(&self, offset: usize) -> *mut u8 {
        // L'adresse d'une projection de ce processus : un entier que le
        // noyau a accepté, pas un pointeur dérivé d'un objet de Rust.
        let base = usize::try_from(self.va).unwrap_or(0);
        core::ptr::with_exposed_provenance_mut::<u8>(base).wrapping_add(offset)
    }

    /// Le mot à ce décalage, s'il est aligné et dans la projection.
    #[allow(unsafe_code)]
    fn word(&self, offset: usize) -> Option<&AtomicU32> {
        if !offset.is_multiple_of(4) || offset.checked_add(4)? > self.len {
            return None;
        }
        // SAFETY: le décalage est aligné (la projection l'est sur une
        // page) et dans la projection, qui vit autant que `self` ; un mot
        // partagé avec un autre processus ou avec l'hôte se lit et
        // s'écrit par opérations atomiques.
        Some(unsafe { AtomicU32::from_ptr(self.pointer(offset).cast()) })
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
        // SAFETY: `mfence` n'a pas d'opérande ; `clflush` ne lit ni
        // n'écrit, et chaque adresse est dans la projection
        // (`start ≤ at < end ≤ len`). Ni l'une ni l'autre ne touche à la
        // pile ni aux drapeaux.
        unsafe {
            core::arch::asm!("mfence", options(nostack, preserves_flags));
            for at in (start..end).step_by(LINE) {
                core::arch::asm!(
                    "clflush [{}]",
                    in(reg) self.pointer(at),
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
        self.word(offset)?.store(value, Ordering::SeqCst);
        Some(())
    }

    #[allow(unsafe_code)]
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        if offset.checked_add(bytes.len())? > self.len {
            return None;
        }
        for (i, byte) in bytes.iter().enumerate() {
            // SAFETY: `offset + i` est dans la projection (vérifié).
            // L'écriture est volatile : un autre lit cette mémoire, le
            // compilateur ne doit rien supposer de ce qu'elle contient.
            unsafe {
                self.pointer(offset.wrapping_add(i)).write_volatile(*byte);
            }
        }
        self.flush(offset, bytes.len());
        Some(())
    }

    #[allow(unsafe_code)]
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        if offset.checked_add(out.len())? > self.len {
            return None;
        }
        self.flush(offset, out.len());
        for (i, byte) in out.iter_mut().enumerate() {
            // SAFETY: `offset + i` est dans la projection (vérifié). La
            // lecture est volatile : l'autre côté peut écrire au même
            // instant, chaque octet n'est lu qu'une fois, et l'appelant
            // juge ce qu'il obtient comme hostile.
            *byte = unsafe { self.pointer(offset.wrapping_add(i)).read_volatile() };
        }
        Some(())
    }
}

impl Drop for Partage {
    fn drop(&mut self) {
        let bytes = self.len as u64;
        if unmap(self.va, bytes / PAGE) {
            // Avec sa page de garde.
            PLAGES.rendre(self.va, bytes.saturating_add(PAGE));
        }
        let _ = handle_close(self.handle);
    }
}
