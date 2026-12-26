//! Les images remises à qui tient l'écran, et ce que leurs présentations
//! deviennent.
//!
//! Chaque image a une **génération**. Celui qui la reçoit dit, en demandant
//! une suivante, ce qu'il en a fait ([`Issue`]) : montrée, la copie de
//! l'écran est finie ; ou laissée. Les deux rendent **sa** sortie, et elle
//! seule : une image d'avant peut être encore lue. Une sortie pas rendue
//! n'est pas réécrite : sans sortie libre, l'image suivante attend
//! ([`Remises::place`]).
//!
//! **Les zones** dites avec une image partent de la dernière **montrée**,
//! et non de la dernière rendue : ce qu'une image laissée avait changé est
//! redit avec la suivante, sans quoi l'écran garderait les pixels d'avant.
//! Chaque image dehors retient donc ce qui a changé après elle.

use opale_scene::Rect;
use opale_vulkan::MAX_OUTPUTS;

/// Ce qu'est devenue une image remise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issue {
    /// L'écran la montre, ou l'a montrée.
    Montree,
    /// Elle ne sera pas montrée.
    Laissee,
}

/// Pourquoi une image de plus est refusée ; rien n'a changé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refus {
    /// L'image dont l'issue est dite n'est pas dehors.
    Inconnue,
    /// Toutes les sorties sont encore lues.
    Occupee,
}

/// Une image à remettre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remise {
    /// Sa génération, jamais nulle.
    pub generation: u32,
    /// Ce qui a changé depuis la dernière image montrée.
    pub zone: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Dehors {
    generation: u32,
    resource: u32,
    /// Ce qu'ont changé les images d'après.
    after: Rect,
}

/// Les images d'une séance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remises {
    outputs: usize,
    last: u32,
    out: [Option<Dehors>; MAX_OUTPUTS],
    /// Ce qui a changé depuis la dernière image montrée.
    missed: Rect,
}

impl Remises {
    /// Une séance de `outputs` sorties, rien de remis.
    #[must_use]
    pub const fn new(outputs: usize) -> Self {
        Self::suite(outputs, 0)
    }

    /// Comme [`Remises::new`], la génération `last` étant la dernière prise.
    #[must_use]
    pub const fn suite(outputs: usize, last: u32) -> Self {
        Self {
            outputs,
            last,
            out: [None; MAX_OUTPUTS],
            missed: Rect::new(0, 0, 0, 0),
        }
    }

    /// Reste-t-il une sortie où écrire ?
    #[must_use]
    pub fn place(&self) -> bool {
        self.out.iter().flatten().count() < self.outputs
    }

    /// Une image de plus est demandée, avec l'issue de l'une d'avant s'il y en
    /// a une. Rend la sortie rendue, à réécrire. Une issue rend une sortie : la
    /// demande qui en dit une a donc toujours où aller.
    ///
    /// # Errors
    ///
    /// [`Refus`] : la même demande peut être refaite, telle quelle.
    pub fn demander(&mut self, before: Option<(u32, Issue)>) -> Result<Option<u32>, Refus> {
        match before {
            Some((generation, issue)) => self
                .regler(generation, issue)
                .map(Some)
                .ok_or(Refus::Inconnue),
            None if self.place() => Ok(None),
            None => Err(Refus::Occupee),
        }
    }

    /// Ce qui a changé depuis la dernière image montrée.
    #[must_use]
    pub const fn missed(&self) -> Rect {
        self.missed
    }

    /// Tout est oublié : plus aucune image n'est dehors. Rend les sorties à
    /// reprendre, et la plus petite génération à venir, s'il en reste ;
    /// aucune d'avant ne vaut plus.
    pub fn vider(&mut self) -> ([Option<u32>; MAX_OUTPUTS], Option<u32>) {
        let out = core::mem::replace(&mut self.out, [None; MAX_OUTPUTS]);
        self.missed = Rect::new(0, 0, 0, 0);
        let next = self.last.checked_add(1);
        (out.map(|slot| slot.map(|out| out.resource)), next)
    }

    /// L'image de cette génération a eu cette issue. Rend sa sortie, à
    /// réécrire ; rien si elle n'est pas dehors.
    pub fn regler(&mut self, generation: u32, issue: Issue) -> Option<u32> {
        let mut slots = self.out.iter_mut();
        let slot = slots.find(|slot| slot.is_some_and(|out| out.generation == generation))?;
        let out = slot.take()?;
        if issue == Issue::Montree {
            // Vrai aussi d'une image dite après une plus récente : ce qui l'a
            // suivie contient ce qui a suivi l'autre. Les générations n'ont donc
            // pas à se comparer.
            self.missed = out.after;
        }
        Some(out.resource)
    }

    /// L'image de `zone` est dans la sortie `resource`. Rien si cette sortie
    /// est déjà dehors, si aucune place ne reste (une sortie ne porte pas
    /// deux générations), ou à bout de générations : la séance finit.
    pub fn remettre(&mut self, resource: u32, zone: Rect) -> Option<Remise> {
        let mut known = self.out.iter().flatten();
        if !self.place() || known.any(|out| out.resource == resource) {
            return None;
        }
        self.missed = self.missed.union(&zone);
        for out in self.out.iter_mut().flatten() {
            out.after = out.after.union(&zone);
        }
        // À bout de nombres, la séance finit : une génération ne ressert pas.
        let generation = self.last.checked_add(1)?;
        *self.out.iter_mut().find(|slot| slot.is_none())? = Some(Dehors {
            generation,
            resource,
            after: Rect::new(0, 0, 0, 0),
        });
        self.last = generation;
        Some(Remise {
            generation,
            zone: self.missed,
        })
    }
}
