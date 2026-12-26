//! Où les mémoires partagées sont projetées, et comment elles se retirent.

use core::sync::atomic::{AtomicU64, Ordering};

/// Pages qu'une plage peut compter, au plus : ce qu'un mot dit avec son
/// début.
const MOST: u64 = (1 << BITS) - 1;
/// Bits du nombre de pages.
const BITS: u32 = 28;
/// Plages rendues, retenues au plus.
const FREE: usize = 32;
const PAGE: u64 = 4096;

/// Retire les `pages` pages projetées à `va`. Un appel du noyau peut n'en
/// traiter qu'une partie : `unmap` rend le nombre de pages faites, et est
/// rappelé à la suite. Vrai si tout est retiré ; faux dès que le noyau
/// refuse, n'avance plus, ou dit plus que demandé.
pub fn retirer<E>(va: u64, pages: u64, mut unmap: impl FnMut(u64, u64) -> Result<u64, E>) -> bool {
    let (mut va, mut left) = (va, pages);
    while left > 0 {
        let Ok(done @ 1..) = unmap(va, left) else {
            return false;
        };
        let after = done
            .checked_mul(PAGE)
            .and_then(|bytes| va.checked_add(bytes));
        let (Some(rest), Some(after)) = (left.checked_sub(done), after) else {
            return false;
        };
        (va, left) = (after, rest);
    }
    true
}

/// Projette `pages` pages dans une plage neuve, `most` au plus par appel,
/// avec une page de garde après elles ; rend son adresse. `map` reçoit
/// l'adresse, la première page et leur nombre.
///
/// Un appel refusé n'a rien laissé derrière lui : Basalte retire lui-même ce
/// qu'il avait projeté. Ceux d'avant sont retirés par `unmap`, et la plage est
/// rendue ; si ce retrait n'est pas sûr, elle ne ressert pas.
pub fn projeter<E>(
    plages: &Plages,
    pages: u64,
    most: u64,
    mut map: impl FnMut(u64, u64, u64) -> Result<(), E>,
    unmap: impl FnMut(u64, u64) -> Result<u64, E>,
) -> Option<u64> {
    let span = pages.checked_add(1)?.checked_mul(PAGE)?;
    if pages == 0 || most == 0 {
        return None;
    }
    let va = plages.prendre(span)?;
    let mut done = 0;
    while done < pages {
        let count = pages.saturating_sub(done).min(most);
        let at = va.saturating_add(done.saturating_mul(PAGE));
        if map(at, done, count).is_err() {
            if retirer(va, done, unmap) {
                plages.rendre(va, span);
            }
            return None;
        }
        done = done.saturating_add(count);
    }
    Some(va)
}

/// Les adresses des projections. Une plage ne ressert qu'une fois rendue
/// ([`Plages::rendre`]), donc retirée en entier ; une plage dont le retrait
/// n'est pas sûr ne l'est jamais.
#[derive(Debug)]
pub struct Plages {
    next: AtomicU64,
    end: u64,
    /// Une plage rendue par mot : première page, puis pages (28 bits) ; 0 :
    /// aucune.
    free: [AtomicU64; FREE],
}

impl Plages {
    /// Les adresses de `start` à `end`.
    #[must_use]
    pub const fn new(start: u64, end: u64) -> Self {
        Self {
            next: AtomicU64::new(start),
            end,
            free: [const { AtomicU64::new(0) }; FREE],
        }
    }

    /// Une plage de `bytes` octets (des pages entières).
    pub fn prendre(&self, bytes: u64) -> Option<u64> {
        if bytes == 0 || !bytes.is_multiple_of(PAGE) || bytes / PAGE > MOST {
            return None;
        }
        for cell in &self.free {
            let word = cell.load(Ordering::Acquire);
            let (page, pages) = (word >> BITS, word & MOST);
            let wanted = bytes / PAGE;
            if word == 0 || pages < wanted {
                continue;
            }
            // Le début sert ; le reste, s'il y en a un, reste libre.
            let rest = match pages.saturating_sub(wanted) {
                0 => 0,
                rest => page.saturating_add(wanted) << BITS | rest,
            };
            let taken = cell.compare_exchange(word, rest, Ordering::AcqRel, Ordering::Relaxed);
            if taken.is_ok() {
                return Some(page.saturating_mul(PAGE));
            }
        }
        let step = |next: u64| next.checked_add(bytes).filter(|end| *end <= self.end);
        self.next
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, step)
            .ok()
    }

    /// Rend une plage prise, retirée en entier. Sans place pour la retenir,
    /// elle est seulement perdue.
    pub fn rendre(&self, va: u64, bytes: u64) {
        let (page, pages) = (va / PAGE, bytes / PAGE);
        if pages == 0 || pages > MOST {
            return;
        }
        // Collée à une plage libre, elle ne fait qu'une avec elle : le reste
        // d'une plage entamée retrouve son début.
        let (mut page, mut pages) = (page, pages);
        while let Some((at, size)) = self.voisine(page, pages) {
            page = page.min(at);
            pages = pages.saturating_add(size);
        }
        let word = page << BITS | pages;
        for cell in &self.free {
            let kept = cell.compare_exchange(0, word, Ordering::AcqRel, Ordering::Relaxed);
            if kept.is_ok() {
                return;
            }
        }
    }

    /// Prend une plage libre qui touche celle-ci.
    fn voisine(&self, page: u64, pages: u64) -> Option<(u64, u64)> {
        self.free.iter().find_map(|cell| {
            let word = cell.load(Ordering::Acquire);
            let (at, size) = (word >> BITS, word & MOST);
            let touches = at.saturating_add(size) == page || page.saturating_add(pages) == at;
            if word == 0 || !touches || size.saturating_add(pages) > MOST {
                return None;
            }
            cell.compare_exchange(word, 0, Ordering::AcqRel, Ordering::Relaxed)
                .ok()
                .map(|_| (at, size))
        })
    }
}
