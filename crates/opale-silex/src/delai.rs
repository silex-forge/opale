//! Un délai qui finit toujours, même si l'horloge ne répond plus.

/// Tours de boucle d'un délai, au plus : bien plus que n'en fait une attente
/// honnête, et un compte qui finit si l'heure n'avance pas.
pub const TOURS: u32 = 1 << 23;

/// Un délai en cours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delai {
    end: Option<u64>,
    left: u32,
}

impl Delai {
    /// Un délai de `length` depuis `now` ; `None` : l'horloge ne répond pas,
    /// il est déjà passé.
    #[must_use]
    pub fn new(now: Option<u64>, length: u64) -> Self {
        Self {
            end: now.map(|now| now.saturating_add(length)),
            left: TOURS,
        }
    }

    /// Un tour de plus ; vrai si le délai est passé.
    pub fn passe(&mut self, now: Option<u64>) -> bool {
        let Some(left) = self.left.checked_sub(1) else {
            return true;
        };
        self.left = left;
        match (self.end, now) {
            (Some(end), Some(now)) => now >= end,
            _ => true,
        }
    }
}
