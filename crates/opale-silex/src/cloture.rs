//! Tenir une session du pilote graphique, et la rendre **à coup sûr**.
//!
//! Redire « bonjour » ferme l'ancienne session : le pilote retire de
//! l'écran l'image qu'elle offrait et rend ses blobs à la carte. Seule sa
//! réponse le prouve. Quoi qu'il arrive entre les deux ([`tenir`]), la
//! fermeture est demandée, et son issue dite : incertaine, le service n'a
//! plus qu'à mourir, son témoin de vie fera rendre tout le reste.

/// Ce que le pilote répond à « bonjour ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bonjour {
    /// Session neuve ; tout ce que l'ancienne tenait est rendu.
    Ouverte,
    /// Pas d'accélération sur cette machine.
    Absente,
    /// Refusée, avec cet état.
    Refusee(u64),
    /// Pas de réponse dans le délai.
    Muette,
}

/// Le pilote, vu de ses sessions.
pub trait Sessions {
    /// Ouvre une session neuve, à la place de l'ancienne.
    fn bonjour(&mut self) -> Bonjour;
}

/// Ce que vaut une session tenue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bilan<R> {
    /// Jamais ouverte.
    Refusee(Bonjour),
    /// Jouée, puis rendue : le pilote l'a confirmé.
    Rendue(R),
    /// Jouée, mais rien ne dit que ses images ont quitté l'écran.
    Incertaine(R),
}

/// Ouvre une session, la fait jouer, et la rend quoi qu'elle ait donné.
pub fn tenir<P: Sessions, R>(pilote: &mut P, jouer: impl FnOnce(&mut P) -> R) -> Bilan<R> {
    match pilote.bonjour() {
        Bonjour::Ouverte => {}
        refused => return Bilan::Refusee(refused),
    }
    let outcome = jouer(pilote);
    match pilote.bonjour() {
        Bonjour::Ouverte => Bilan::Rendue(outcome),
        _ => Bilan::Incertaine(outcome),
    }
}

/// Ce que ce processus a déjà pris de la fenêtre du pilote. Une plage
/// confiée ne ressert pas tant que le processus vit (le pilote ne sait pas
/// lui retirer sa projection) : quand il ne reste pas de quoi rejouer la
/// plus grosse session, il vaut mieux finir entre deux que pendant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usure {
    window: u64,
    spent: u64,
    session: u64,
    most: u64,
}

impl Usure {
    /// Une session commence, dans une fenêtre de `window` octets.
    pub const fn session(&mut self, window: u64) {
        self.window = window;
        self.session = 0;
    }

    /// Un blob de `bytes` octets a été reçu.
    pub fn pris(&mut self, bytes: u64) {
        self.spent = self.spent.saturating_add(bytes);
        self.session = self.session.saturating_add(bytes);
        self.most = self.most.max(self.session);
    }

    /// Une session de plus risque de ne pas tenir.
    #[must_use]
    pub const fn usee(&self) -> bool {
        self.window.saturating_sub(self.spent) < self.most
    }
}
