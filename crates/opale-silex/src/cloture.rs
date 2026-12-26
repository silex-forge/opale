//! Tenir une session du pilote graphique, et la rendre **à coup sûr**.
//!
//! « Au revoir » ferme la session : le pilote retire de l'écran l'image
//! qu'elle offrait, rend ses blobs et son contexte à la carte, et n'en ouvre
//! pas d'autre. Entre deux sessions, ce service ne tient donc rien. Seule sa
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
    /// Ferme la session ; vrai si le pilote confirme que tout est rendu.
    fn adieu(&mut self) -> bool;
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
    if pilote.adieu() {
        Bilan::Rendue(outcome)
    } else {
        Bilan::Incertaine(outcome)
    }
}
