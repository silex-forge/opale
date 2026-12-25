//! À qui est la séance, et quand elle finit sans qu'il la ferme.
//!
//! La séance est à qui l'a ouverte, tant qu'il vit : son témoin de vie est
//! regardé toutes les [`REGARD_NS`]. Un bureau immobile ne demande rien
//! pendant des heures, et sa séance porte l'image à l'écran : le silence
//! seul ne la ferme pas. Il la rend seulement **prenable** : passé
//! [`SILENCE_NS`], une autre ouverture la remplace, au lieu d'être refusée.
//! Celui qui la tient peut toujours la rouvrir.

/// Entre deux regards au témoin de vie.
pub const REGARD_NS: u64 = 1_000_000_000;
/// Silence au-delà duquel un autre peut prendre la place.
pub const SILENCE_NS: u64 = 10_000_000_000;
/// Refus du noyau de suite à la réception, au plus.
pub const REFUS: u8 = 8;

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

    /// Jusqu'à quand dormir : le prochain regard.
    #[must_use]
    pub const fn reveil(&self) -> u64 {
        self.look
    }

    /// Est-il temps de regarder le témoin de vie ?
    pub const fn regard(&mut self, now: u64) -> bool {
        if now < self.look {
            return false;
        }
        self.look = now.saturating_add(REGARD_NS);
        true
    }

    /// Un message de `caller` est arrivé ; vrai si la séance est à lui.
    pub const fn entendu(&mut self, caller: u64, now: u64) -> bool {
        self.failures = 0;
        let own = caller == self.owner;
        if own {
            self.heard = now;
        }
        own
    }

    /// `caller` peut-il ouvrir sa séance à la place de celle-ci ?
    #[must_use]
    pub const fn prenable(&self, caller: u64, now: u64) -> bool {
        caller == self.owner || now.saturating_sub(self.heard) >= SILENCE_NS
    }

    /// Le noyau a refusé une réception ; vrai s'il refuse de suite depuis
    /// trop longtemps.
    pub const fn refus(&mut self) -> bool {
        self.failures = self.failures.saturating_add(1);
        self.failures >= REFUS
    }
}
