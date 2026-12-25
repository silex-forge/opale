//! Les images remises à qui tient l'écran, et ce que leurs présentations
//! deviennent.
//!
//! Chaque image a une **génération**. Celui qui la reçoit dit, en demandant
//! la suivante, ce qu'il en a fait ([`Issue`]) : montrée, la copie de
//! l'écran est finie ; ou laissée. Les deux rendent la sortie, et celles
//! d'avant. Une sortie pas rendue n'est pas réécrite : sans sortie libre,
//! l'image suivante attend ([`Remises::place`]).
//!
//! **Les zones** dites avec une image partent de la dernière **montrée**,
//! et non de la dernière rendue : ce qu'une image laissée avait changé est
//! redit avec la suivante, sans quoi l'écran garderait les pixels d'avant.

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

/// Une image à remettre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remise {
    /// Sa génération, jamais nulle.
    pub generation: u32,
    /// Ce qui a changé depuis la dernière image montrée.
    pub zone: Rect,
    /// Sa sortie n'a jamais été remise : elle vient d'être remplie en
    /// entier, et peut maintenant être offerte à l'écran.
    pub neuve: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Dehors {
    generation: u32,
    resource: u32,
    /// Ce que cette image seule a changé.
    zone: Rect,
}

/// Les images d'une séance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remises {
    outputs: usize,
    last: u32,
    out: [Option<Dehors>; MAX_OUTPUTS],
    /// Ce qu'ont changé les images laissées.
    missed: Rect,
    offered: [u32; MAX_OUTPUTS],
}

impl Remises {
    /// Une séance de `outputs` sorties, rien de remis.
    #[must_use]
    pub const fn new(outputs: usize) -> Self {
        Self {
            outputs,
            last: 0,
            out: [None; MAX_OUTPUTS],
            missed: Rect::new(0, 0, 0, 0),
            offered: [0; MAX_OUTPUTS],
        }
    }

    /// Reste-t-il une sortie où écrire ?
    #[must_use]
    pub fn place(&self) -> bool {
        self.out.iter().flatten().count() < self.outputs
    }

    /// L'image de cette génération a eu cette issue. Rend les sorties
    /// rendues, la sienne et celles d'avant ; rien si elle n'est pas dehors.
    pub fn regler(&mut self, generation: u32, issue: Issue) -> Option<[Option<u32>; MAX_OUTPUTS]> {
        let mut known = self.out.iter().flatten();
        if !known.any(|out| out.generation == generation) {
            return None;
        }
        let mut freed = [None; MAX_OUTPUTS];
        for (slot, freed) in self.out.iter_mut().zip(&mut freed) {
            if let Some(out) = *slot
                && out.generation <= generation
            {
                *freed = Some(out.resource);
                self.missed = self.missed.union(&out.zone);
                *slot = None;
            }
        }
        // La zone dite avec elle couvrait déjà tout ce qui la précède.
        if issue == Issue::Montree {
            self.missed = Rect::new(0, 0, 0, 0);
        }
        Some(freed)
    }

    /// L'image de `zone` est dans la sortie `resource`.
    pub fn remettre(&mut self, resource: u32, zone: Rect) -> Remise {
        self.last = self.last.checked_add(1).unwrap_or(1);
        let before = self.out.iter().flatten();
        let said = before.fold(self.missed.union(&zone), |all, out| all.union(&out.zone));
        let neuve = !self.offered.contains(&resource);
        if neuve && let Some(slot) = self.offered.iter_mut().find(|slot| **slot == 0) {
            *slot = resource;
        }
        if let Some(slot) = self.out.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Dehors {
                generation: self.last,
                resource,
                zone,
            });
        }
        Remise {
            generation: self.last,
            zone: said,
            neuve,
        }
    }
}
