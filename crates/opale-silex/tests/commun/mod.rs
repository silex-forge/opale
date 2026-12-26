//! Ce qui entoure un coffre pendant les essais : un noyau qui projette et
//! retire page par page, un pilote qui reprend les sorties, une horloge.
//! Partagé avec l'essai du tas (`silex/memoire/tests/oubli.rs`).
// Module d'essai : chaque fichier n'en emploie qu'une partie.
#![allow(dead_code, unreachable_pub)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use opale_rendu::Carte;
use opale_silex::coffre::{Chevalet, Transfert, Veille};
use opale_silex::confiee::Lecture;
use opale_silex::projection::{Fermeture, Plages, Projection};

const PAGE: u64 = 4096;

/// La table des pages d'`opaled`, telle que le noyau la tient.
#[derive(Default)]
pub struct Noyau {
    pub pages: RefCell<BTreeSet<u64>>,
    /// Pages que le noyau accepte encore de retirer.
    pub retire: Cell<Option<u64>>,
    /// Pages que le noyau accepte encore de projeter, quatre par appel.
    pub projette: Cell<Option<u64>>,
    /// Poignées de mémoire tenues, et la fermeture refusée.
    pub handles: Cell<u32>,
    pub keeps: Cell<bool>,
    /// La mémoire a été reprise par son auteur.
    pub taken: Cell<bool>,
}

/// La mémoire d'un client, projetée dans ce noyau.
pub struct Pret {
    noyau: Rc<Noyau>,
    plages: Rc<Plages>,
    projection: Projection,
    bytes: Rc<RefCell<Vec<u8>>>,
}

impl Noyau {
    /// `memory_unmap` : les pages traitées, déjà absentes comprises.
    pub fn unmap(&self, va: u64, pages: u64) -> Result<u64, ()> {
        let most = self.retire.get().unwrap_or(pages).min(pages);
        self.retire.set(self.retire.get().map(|left| left - most));
        if most == 0 {
            return Err(());
        }
        let mut held = self.pages.borrow_mut();
        for page in 0..most {
            held.remove(&(va + page * PAGE));
        }
        Ok(most)
    }

    /// `memory_revoke`, appelé par l'auteur de la mémoire : ni projection ni
    /// poignée ne restent. Y lire est une faute de page (« page absente »).
    pub fn revoke(&self) {
        self.pages.borrow_mut().clear();
        self.handles.set(0);
        self.taken.set(true);
    }

    /// `handle_close`.
    pub fn close(&self) -> Fermeture {
        if self.taken.get() {
            return Fermeture::Morte;
        }
        if self.keeps.get() {
            return Fermeture::Refusee;
        }
        self.handles.set(self.handles.get() - 1);
        Fermeture::Faite
    }
}

impl Pret {
    /// Rien si le noyau refuse de tout projeter.
    pub fn new(
        noyau: &Rc<Noyau>,
        plages: &Rc<Plages>,
        bytes: &Rc<RefCell<Vec<u8>>>,
    ) -> Option<Self> {
        let pages = bytes.borrow().len() as u64 / PAGE;
        let projection = Projection::ouvrir(
            plages,
            pages,
            4,
            |va, _, count| {
                let left = noyau.projette.get();
                if left.is_some_and(|left| left < count) {
                    return Err(());
                }
                noyau.projette.set(left.map(|left| left - count));
                let mut held = noyau.pages.borrow_mut();
                held.extend((0..count).map(|page| va + page * PAGE));
                Ok(())
            },
            |va, left| noyau.unmap(va, left),
        );
        noyau.handles.set(noyau.handles.get() + 1);
        if projection.is_none() {
            plages.fermee(noyau.close());
        }
        let projection = projection?;
        Some(Self {
            noyau: Rc::clone(noyau),
            plages: Rc::clone(plages),
            projection,
            bytes: Rc::clone(bytes),
        })
    }
}

impl Lecture for Pret {
    fn bytes(&self) -> u64 {
        self.bytes.borrow().len() as u64
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Option<()> {
        let page = self.projection.va() + offset / PAGE * PAGE;
        assert!(self.noyau.pages.borrow().contains(&page), "page absente");
        let start = usize::try_from(offset).unwrap();
        let bytes = self.bytes.borrow();
        out.copy_from_slice(bytes.get(start..start + out.len())?);
        Some(())
    }
}

impl Transfert for Pret {
    fn retirer(self) -> bool {
        let noyau = &self.noyau;
        let unmap = |va, pages| noyau.unmap(va, pages);
        let gone = self.projection.fermer(&self.plages, unmap) || self.plages.purger(unmap);
        self.plages.fermee(noyau.close()) && gone
    }
}

/// Une carte, et un pilote qui note ce qu'il peut montrer.
pub struct Table<C> {
    pub carte: C,
    /// Les sorties que le pilote tient, et la prochaine remise.
    pub held: BTreeSet<u32>,
    pub outputs: Vec<u32>,
    /// Le pilote refuse de rendre une sortie.
    pub keeps: bool,
    pub sound: bool,
    pub used: fn(&C) -> u64,
    /// Rend une sortie à la carte, pour celle qui en a de vraies.
    pub release: fn(&mut C, u32) -> bool,
    /// La sortie que cette carte vient de remplir.
    pub filled: Option<fn(&C) -> Option<u32>>,
    /// Le noyau et l'inventaire de ses projections.
    pub memory: (Rc<Noyau>, Rc<Plages>),
}

impl<C> Table<C> {
    pub fn new(carte: C, used: fn(&C) -> u64, memory: (Rc<Noyau>, Rc<Plages>)) -> Self {
        Self {
            carte,
            held: BTreeSet::new(),
            outputs: vec![0x102, 0x101],
            keeps: false,
            sound: true,
            used,
            release: |_, _| true,
            filled: None,
            memory,
        }
    }
}

impl<C: Carte> Chevalet for Table<C> {
    type Carte = C;

    fn carte(&mut self) -> &mut C {
        &mut self.carte
    }

    fn tenus(&self) -> u64 {
        (self.used)(&self.carte)
    }

    fn saine(&self) -> bool {
        self.sound
    }

    fn reprendre(&mut self, resource: u32) -> bool {
        if self.keeps || !self.held.remove(&resource) {
            return false;
        }
        self.outputs.push(resource);
        (self.release)(&mut self.carte, resource)
    }

    fn purger(&mut self) -> bool {
        let (noyau, plages) = &self.memory;
        plages.purger(|va, left| noyau.unmap(va, left))
    }

    fn remettre(&mut self) -> Option<u32> {
        let resource = match self.filled {
            Some(filled) => filled(&self.carte)?,
            None => self.outputs.pop()?,
        };
        self.held.insert(resource);
        Some(resource)
    }
}

/// Une horloge qui avance de `step` à chaque lecture, et le client.
#[derive(Default)]
pub struct Heure {
    pub now: u64,
    pub step: u64,
    pub stopped: bool,
    pub dead: bool,
    pub asked: u32,
}

impl Veille for Heure {
    fn now(&mut self) -> Option<u64> {
        self.now += self.step;
        self.asked += 1;
        (!self.stopped).then_some(self.now)
    }

    fn mort(&mut self) -> bool {
        self.dead
    }
}
