//! Un accès à une mémoire partagée, à la fois.
//!
//! En assembleur : sur Silex, son auteur peut reprendre cette mémoire à tout
//! instant (`memory_revoke`), et y toucher est alors une faute de page, dont le
//! processus meurt. C'est voulu, et rien ne la prévient ; mais pour Rust, lire
//! par un pointeur une page absente est un comportement indéfini, même en
//! accès volatil. Une instruction donnée telle quelle n'en a pas.
//!
//! Sous Miri, qui ne lit pas l'assembleur, les accès volatils et atomiques de
//! Rust : il juge les adresses, les essais de l'hôte jugent les instructions.
//!
//! # Safety
//!
//! Partout : l'adresse est celle d'une projection de ce processus, où aucun
//! objet de Rust ne vit, alignée sur la taille de l'accès.

/// Un accès par instruction : `mov` lit et écrit un mot aligné d'un coup.
#[cfg(not(miri))]
#[allow(unsafe_code)]
mod un {
    use core::arch::asm;

    /// Lit un octet.
    pub unsafe fn octet(at: *const u8) -> u8 {
        let value;
        // SAFETY: tenu par l'appelant ; ni pile ni drapeaux.
        unsafe {
            asm!("mov {0}, byte ptr [{1}]", out(reg_byte) value, in(reg) at,
                options(nostack, preserves_flags, readonly));
        }
        value
    }

    /// Lit huit octets.
    pub unsafe fn huit(at: *const u64) -> u64 {
        let value;
        // SAFETY: de même.
        unsafe {
            asm!("mov {0}, qword ptr [{1}]", out(reg) value, in(reg) at,
                options(nostack, preserves_flags, readonly));
        }
        value
    }

    /// Écrit un octet.
    pub unsafe fn poser_octet(at: *mut u8, value: u8) {
        // SAFETY: de même.
        unsafe {
            asm!("mov byte ptr [{0}], {1}", in(reg) at, in(reg_byte) value,
                options(nostack, preserves_flags));
        }
    }

    /// Écrit huit octets droit en mémoire, sans les laisser dans les caches :
    /// une ligne qui y serait en sort. Dans le désordre, jusqu'à [`barriere`].
    pub unsafe fn verser(at: *mut u64, value: u64) {
        // SAFETY: de même.
        unsafe {
            asm!("movnti qword ptr [{0}], {1}", in(reg) at, in(reg) value,
                options(nostack, preserves_flags));
        }
    }

    /// Écrit la ligne de cache de cette adresse en mémoire, et l'ôte des
    /// caches.
    pub unsafe fn chasser(at: *const u8) {
        // SAFETY: de même ; rien n'est changé.
        unsafe { asm!("clflush [{0}]", in(reg) at, options(nostack, preserves_flags)) };
    }

    /// Tout ce qui est écrit avant est visible avant ce qui l'est après.
    pub fn barriere() {
        // SAFETY: `mfence` n'a pas d'opérande.
        unsafe { asm!("mfence", options(nostack, preserves_flags)) };
    }

    /// Lit un mot de contrôle : sur `x86_64`, une lecture ordinaire vaut
    /// `SeqCst` quand les écritures sont des échanges.
    pub unsafe fn mot(at: *mut u32) -> u32 {
        let value;
        // SAFETY: de même. Sans `readonly` : aucun accès de Rust ne passe
        // par-dessus.
        unsafe {
            asm!("mov {0:e}, dword ptr [{1}]", out(reg) value, in(reg) at,
                options(nostack, preserves_flags));
        }
        value
    }

    /// Écrit un mot de contrôle, `SeqCst` : un échange est verrouillé.
    pub unsafe fn poser_mot(at: *mut u32, value: u32) {
        // SAFETY: de même.
        unsafe {
            asm!("xchg dword ptr [{0}], {1:e}", in(reg) at, inout(reg) value => _,
                options(nostack, preserves_flags));
        }
    }
}

/// Les mêmes, en Rust, sur une mémoire présente.
#[cfg(miri)]
#[allow(unsafe_code)]
mod un {
    use core::sync::atomic::{AtomicU32, Ordering};

    pub unsafe fn octet(at: *const u8) -> u8 {
        // SAFETY: tenu par l'appelant.
        unsafe { at.read_volatile() }
    }

    pub unsafe fn huit(at: *const u64) -> u64 {
        // SAFETY: tenu par l'appelant.
        unsafe { at.read_volatile() }
    }

    pub unsafe fn poser_octet(at: *mut u8, value: u8) {
        // SAFETY: tenu par l'appelant.
        unsafe { at.write_volatile(value) };
    }

    pub unsafe fn verser(at: *mut u64, value: u64) {
        // SAFETY: tenu par l'appelant.
        unsafe { at.write_volatile(value) };
    }

    pub unsafe fn chasser(at: *const u8) {
        // SAFETY: tenu par l'appelant ; lire suffit à juger l'adresse.
        let _ = unsafe { at.read_volatile() };
    }

    pub fn barriere() {
        core::sync::atomic::fence(Ordering::SeqCst);
    }

    pub unsafe fn mot(at: *mut u32) -> u32 {
        // SAFETY: tenu par l'appelant.
        unsafe { AtomicU32::from_ptr(at) }.load(Ordering::SeqCst)
    }

    pub unsafe fn poser_mot(at: *mut u32, value: u32) {
        // SAFETY: tenu par l'appelant.
        unsafe { AtomicU32::from_ptr(at) }.store(value, Ordering::SeqCst);
    }
}

pub(crate) use un::{barriere, chasser, huit, mot, octet, poser_mot, poser_octet, verser};
