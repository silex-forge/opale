//! Ce qu'`opaled` fait de plus délicat avec la mémoire, à part pour être
//! essayé sur l'hôte et sous Miri : lire et écrire une mémoire que d'autres
//! changent, y peindre en survivant à sa reprise, et un tas qui efface tout
//! bloc qu'on lui rend.
//!
//! Rien ici ne connaît le noyau : l'adresse et la taille d'une projection
//! sont données par `opaled` (`partage`), qui en répond.
#![no_std]

extern crate alloc;

mod acces;
mod pretee;

use alloc::alloc::{GlobalAlloc, Layout};

pub use pretee::{Lignes, Pretee, Refus};

/// Une mémoire projetée chez nous, que d'autres (l'hôte, la carte, un
/// client) lisent et écrivent au même instant.
///
/// Elle est hors de tout objet de Rust : le compilateur ne peut rien
/// supposer de son contenu, et ces accès (`acces`) ne sont ni atomiques ni
/// ordonnés entre eux, sauf ceux aux mots de contrôle. Un mot lu pendant que l'autre côté l'écrit peut
/// mêler l'ancien et le nouveau. La sûreté de ce qui en est fait ne vient
/// donc pas d'ici : tout ce qui est lu est une copie, prise une fois, et
/// c'est la copie qui est jugée.
#[derive(Debug, Clone, Copy)]
pub struct Fenetre {
    base: *mut u8,
    len: usize,
}

impl Fenetre {
    /// La fenêtre de `len` octets à `base`.
    ///
    /// # Safety
    ///
    /// `base` est multiple de huit ; ces octets sont ceux d'une projection,
    /// lisible, et inscriptible si [`Fenetre::write`], [`Fenetre::verser`] ou
    /// [`Fenetre::poser_mot`] sert, tant que sert cette valeur ou une copie.
    /// Sur Silex, son auteur peut l'ôter : y toucher tue alors le processus.
    /// Aucune référence de Rust ne les désigne.
    #[allow(unsafe_code)]
    #[must_use]
    pub const unsafe fn new(base: *mut u8, len: usize) -> Self {
        Self { base, len }
    }

    /// L'adresse de ces octets, s'ils sont tous dans la fenêtre.
    #[must_use]
    pub fn at(&self, offset: usize, len: usize) -> Option<*mut u8> {
        (offset.checked_add(len)? <= self.len).then(|| self.base.wrapping_add(offset))
    }

    /// Copie ces octets, chacun lu une fois ; rien s'ils n'y sont pas tous.
    #[allow(unsafe_code)]
    pub fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        let mut from = self.at(offset, out.len())?;
        // Par mots de huit octets dès que l'adresse est alignée : les pixels
        // d'une surface passent par ici.
        let head = offset.next_multiple_of(8).wrapping_sub(offset);
        let (head, rest) = out.split_at_mut(head.min(out.len()));
        let (words, tail) = rest.as_chunks_mut::<8>();
        for byte in head {
            // SAFETY: `from` avance avec `out`, tout entier dans la fenêtre.
            *byte = unsafe { acces::octet(from) };
            from = from.wrapping_add(1);
        }
        for word in words {
            // SAFETY: de même ; et après `head`, le décalage est multiple de
            // huit, comme la base.
            *word = unsafe { acces::huit(from.cast()) }.to_ne_bytes();
            from = from.wrapping_add(8);
        }
        for byte in tail {
            // SAFETY: comme `head`.
            *byte = unsafe { acces::octet(from) };
            from = from.wrapping_add(1);
        }
        Some(())
    }

    /// Écrit ces octets ; rien s'ils n'y tiennent pas tous.
    #[allow(unsafe_code)]
    pub fn write(&self, offset: usize, bytes: &[u8]) -> Option<()> {
        let mut to = self.at(offset, bytes.len())?;
        for byte in bytes {
            // SAFETY: `to` avance avec `bytes`, tout entier dans la fenêtre.
            unsafe { acces::poser_octet(to, *byte) };
            to = to.wrapping_add(1);
        }
        Some(())
    }

    /// Écrit ces octets droit en mémoire, hors des caches ; rien s'ils n'y
    /// tiennent pas tous. Pour une mémoire que la carte lit sans regarder nos
    /// caches : écrire puis chasser chaque ligne ferait de même, bien plus
    /// lentement. Fini, tout est en mémoire.
    #[allow(unsafe_code)]
    pub fn verser(&self, offset: usize, bytes: &[u8]) -> Option<()> {
        let to = self.at(offset, bytes.len())?;
        let (head, rest) = bytes.split_at(to.align_offset(8).min(bytes.len()));
        let (words, tail) = rest.as_chunks::<8>();
        let middle = head.len();
        let last = middle.wrapping_add(words.len().wrapping_mul(8));
        // Les bouts, moins de huit octets chacun, passent par les caches :
        // leur ligne en est chassée. La barrière avant : rien ici ne compte
        // sur l'ordre d'une écriture et de la chasse de sa ligne, que tous les
        // processeurs ne promettent pas.
        let ends = [(0, head), (last, tail)];
        for (from, end) in ends {
            self.write(offset.wrapping_add(from), end)?;
        }
        if !(head.is_empty() && tail.is_empty()) {
            acces::barriere();
        }
        for (from, end) in ends {
            for at in 0..end.len() {
                // SAFETY: un des octets de `bytes`, dans la fenêtre.
                unsafe { acces::chasser(to.wrapping_add(from.wrapping_add(at))) };
            }
        }
        let mut at = to.wrapping_add(middle);
        for word in words {
            // SAFETY: `at` avance avec `words` ; après `head`, il est aligné.
            unsafe { acces::verser(at.cast(), u64::from_ne_bytes(*word)) };
            at = at.wrapping_add(8);
        }
        acces::barriere();
        Some(())
    }

    /// Le mot de contrôle à ce décalage, s'il est aligné et dans la fenêtre :
    /// lu d'un coup, dans l'ordre de tous les mots de contrôle.
    #[allow(unsafe_code)]
    #[must_use]
    pub fn mot(&self, offset: usize) -> Option<u32> {
        let at = self.place_du_mot(offset)?;
        // SAFETY: aligné et dans la fenêtre.
        Some(unsafe { acces::mot(at) })
    }

    /// Écrit ce mot de contrôle, d'un coup et dans l'ordre de tous.
    #[allow(unsafe_code)]
    pub fn poser_mot(&self, offset: usize, value: u32) -> Option<()> {
        let at = self.place_du_mot(offset)?;
        // SAFETY: aligné et dans la fenêtre.
        unsafe { acces::poser_mot(at, value) };
        Some(())
    }

    fn place_du_mot(&self, offset: usize) -> Option<*mut u32> {
        if !offset.is_multiple_of(4) {
            return None;
        }
        Some(self.at(offset, 4)?.cast())
    }
}

/// Un tas qui met à zéro tout bloc avant de le rendre : ce qu'un `Vec` a
/// porté, agrandi ou abandonné sur une erreur, ne lui survit pas. Personne
/// n'a à y penser : c'est le tas du programme.
///
/// Il ne couvre ni la pile, ni les registres, ni un bloc encore tenu.
#[derive(Debug)]
pub struct Effacant<A>(pub A);

// SAFETY: chaque appel est relayé tel quel, avec le même `layout`. Le bloc
// rendu est encore à nous quand il est mis à zéro : `layout.size()` octets,
// que `dealloc` reçoit valides. `realloc` n'est pas relayé : celui par
// défaut alloue, copie, puis rend l'ancien bloc par ce `dealloc`-ci.
#[allow(unsafe_code)]
unsafe impl<A: GlobalAlloc> GlobalAlloc for Effacant<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: relayé.
        unsafe { self.0.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: relayé.
        unsafe { self.0.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: le bloc est à nous, de cette taille.
        unsafe { effacer(block, layout.size()) };
        // SAFETY: relayé.
        unsafe { self.0.dealloc(block, layout) }
    }
}

/// Met ces octets à zéro, par écritures volatiles : écrire un bloc qu'on va
/// rendre ne sert à rien aux yeux du compilateur, qui ôterait un effacement
/// ordinaire.
///
/// # Safety
///
/// `len` octets inscriptibles à `at`, que rien d'autre ne lit ni n'écrit.
#[allow(unsafe_code)]
unsafe fn effacer(at: *mut u8, len: usize) {
    let head = at.align_offset(8).min(len);
    let words = len.wrapping_sub(head) / 8;
    let tail = head.wrapping_add(words.wrapping_mul(8));
    for byte in (0..head).chain(tail..len) {
        // SAFETY: `byte < len`.
        unsafe { at.wrapping_add(byte).write_volatile(0) };
    }
    for word in 0..words {
        let to = at.wrapping_add(head.wrapping_add(word.wrapping_mul(8)));
        // SAFETY: aligné sur huit par `head`, et `head + 8 × words ≤ len`.
        unsafe { to.cast::<u64>().write_volatile(0) };
    }
}
