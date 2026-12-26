//! Où passe le temps d'une demande : ce qu'`opaled` lit chez son client,
//! écrit à la carte, chasse des caches, soumet au pilote et attend. Compté
//! au compteur de cycles, dit au journal à chaque `OP_KEEP`, puis remis à
//! zéro. Seulement avec `essai-mesure` : sinon rien n'est compté.

use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use basalte_sys::{clock_now, cycle_counter};
use quartz_rt::{Line, Say};

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[cfg(feature = "essai-mesure")]
#[used]
static TEST_BUILD: [u8; 38] = *b"OPALE-TEST-BUILD: opaled essai-mesure\n";

/// Ce qui est compté : cycles, et nombre de fois.
pub struct Poste(AtomicU64, AtomicU64);

impl Poste {
    const fn new() -> Self {
        Self(AtomicU64::new(0), AtomicU64::new(0))
    }
}

/// Lire la mémoire du client.
pub static LU: Poste = Poste::new();
/// Écrire dans une mémoire partagée avec l'hôte.
pub static ECRIT: Poste = Poste::new();
/// Chasser des lignes de cache.
pub static CHASSE: Poste = Poste::new();
/// Soumettre au pilote, hors de l'anneau.
pub static SOUMIS: Poste = Poste::new();
/// Attendre l'hôte.
pub static ATTENDU: Poste = Poste::new();
/// Toute la demande.
pub static DEMANDE: Poste = Poste::new();

const POSTES: [(&[u8], &Poste); 6] = [
    (b" on ", &DEMANDE),
    (b", read ", &LU),
    (b", put ", &ECRIT),
    (b", flush ", &CHASSE),
    (b", submit ", &SOUMIS),
    (b", wait ", &ATTENDU),
];

/// Le début du compte : heure et cycles, pour savoir ce que vaut un cycle.
static DEBUT: (AtomicU64, AtomicU64) = (AtomicU64::new(0), AtomicU64::new(0));

/// Fait `travail`, et compte son temps.
pub fn temps<R>(poste: &Poste, travail: impl FnOnce() -> R) -> R {
    if !cfg!(feature = "essai-mesure") {
        return travail();
    }
    let start = cycle_counter();
    let done = travail();
    poste
        .0
        .fetch_add(cycle_counter().saturating_sub(start), Relaxed);
    poste.1.fetch_add(1, Relaxed);
    done
}

/// Dit les comptes en microsecondes, et repart de zéro.
pub fn dire() {
    if !cfg!(feature = "essai-mesure") {
        return;
    }
    let (now, cycles) = (clock_now(0).unwrap_or(0), cycle_counter());
    let micros = now.saturating_sub(DEBUT.0.swap(now, Relaxed)) / 1000;
    let cycles = cycles.saturating_sub(DEBUT.1.swap(cycles, Relaxed));
    let rate = cycles.checked_div(micros).unwrap_or(1).max(1);
    let mut line = Line::new().text(b"opaled: spent");
    for (name, poste) in POSTES {
        let time = poste.0.swap(0, Relaxed).checked_div(rate).unwrap_or(0);
        let count = poste.1.swap(0, Relaxed);
        line = line.text(name).decimal(time).text(b"/").decimal(count);
    }
    line.text(b" us\n").say();
}
