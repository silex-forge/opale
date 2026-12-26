//! À qui est la séance, et quand elle finit sans qu'il la ferme.
//!
//! La séance est à qui l'a ouverte ; tout autre est refusé. Elle finit
//! d'elle-même, et ses ressources sont rendues, dès que ([`Raison`]) :
//!
//! - son témoin de vie est mort, regardé toutes les [`REGARD_NS`] ;
//! - il se tait depuis [`SILENCE_NS`], même vivant, même si personne
//!   n'attend la place. Un bureau immobile le dit
//!   ([`crate::image::OP_KEEP`]) ;
//! - l'horloge refuse : rien ne pourrait plus réveiller la surveillance.
//!
//! Une attente a donc toujours une échéance ([`Tour::Attendre`]).

/// Entre deux regards au témoin de vie.
pub const REGARD_NS: u64 = 1_000_000_000;
/// Silence au-delà duquel la séance est fermée.
pub const SILENCE_NS: u64 = 30_000_000_000;
/// Sans séance, réveil au plus tard.
pub const REPOS_NS: u64 = 60_000_000_000;
/// Refus du noyau de suite, au plus.
pub const REFUS: u8 = 8;

/// Pourquoi une séance finit sans être fermée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raison {
    /// Son témoin de vie est mort.
    Mort,
    /// Celui qui la tient ne dit plus rien.
    Silence,
    /// Le noyau ne donne plus l'heure.
    Horloge,
}

/// Ce que la séance fait de ce tour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tour {
    /// Attendre un message, jusqu'à cette heure au plus.
    Attendre(u64),
    /// La fermer.
    Finir(Raison),
}

/// Sans séance, jusqu'à quand attendre une demande. Rien au bout des nombres :
/// pour le noyau, ce serait une attente sans fin.
#[must_use]
pub fn repos(now: u64) -> Option<u64> {
    now.checked_add(REPOS_NS).filter(|wake| *wake != u64::MAX)
}

/// La garde d'une séance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Garde {
    owner: u64,
    heard: u64,
    look: u64,
    failures: u8,
}

impl Garde {
    /// La séance de `owner`, ouverte à `now`.
    #[must_use]
    pub const fn new(owner: u64, now: u64) -> Self {
        Self {
            owner,
            heard: now,
            look: now.saturating_add(REGARD_NS),
            failures: 0,
        }
    }

    /// À jouer avant chaque attente, même si la file ne se vide pas. `now` :
    /// l'heure, si le noyau la donne ; `mort` : le témoin de vie est-il mort ?
    pub fn tour(&mut self, now: Option<u64>, mort: impl FnOnce() -> bool) -> Tour {
        let Some(now) = now else {
            return Tour::Finir(Raison::Horloge);
        };
        let next = now.saturating_add(REGARD_NS);
        if now >= self.look {
            if mort() {
                return Tour::Finir(Raison::Mort);
            }
            self.look = next;
        }
        // Une heure qui a reculé ne repousse pas le regard suivant.
        self.look = self.look.min(next);
        let end = self.heard.saturating_add(SILENCE_NS);
        if now >= end {
            return Tour::Finir(Raison::Silence);
        }
        match self.look.min(end) {
            // Pour le noyau, une attente sans fin.
            u64::MAX => Tour::Finir(Raison::Horloge),
            wake => Tour::Attendre(wake),
        }
    }

    /// Un message de `caller` est arrivé ; vrai si la séance est à lui.
    pub fn entendu(&mut self, caller: u64, now: Option<u64>) -> bool {
        self.failures = 0;
        let own = caller == self.owner;
        if own {
            self.heard = now.unwrap_or(self.heard);
        }
        own
    }

    /// Le noyau a refusé une réception ; vrai s'il refuse de suite depuis
    /// trop longtemps.
    pub const fn refus(&mut self) -> bool {
        self.failures = self.failures.saturating_add(1);
        self.failures >= REFUS
    }
}
