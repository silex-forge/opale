//! À qui sont les surfaces et les couches.
//!
//! Un client ne nomme jamais une surface ni une couche : il donne **son**
//! numéro, que le service traduit ici en [`SurfaceId`] ou en [`LayerId`].
//! Un numéro qu'il n'a pas ouvert ne désigne rien — ni l'objet d'un autre
//! client, ni un objet du système, quelle que soit la valeur qu'il envoie.
//!
//! **Un identifiant d'application ne sort que d'un registre.** `SurfaceId`
//! et `LayerId` n'ont pas de constructeur public hors de leur moitié du
//! système ; une scène ou une carte ne peut donc recevoir un identifiant
//! d'application qui ne sorte pas d'un registre, et le service n'a aucun
//! moyen de passer tel quel le nombre d'un message. Les identifiants ne
//! sont jamais dans la moitié du système et ne resservent pas : une couche
//! restée sur un identifiant fermé ne montrera pas la surface suivante. Un
//! identifiant de couche porte son client ([`LayerId::owner`]) : la scène
//! peut borner ce qu'un client lui coûte.
//!
//! Ce que cela ne garantit pas, et qui revient au service :
//!
//! - **un seul registre.** [`Registre::new`] est public et rien ne lie un
//!   identifiant au registre qui l'a délivré : un second registre refait
//!   les mêmes identifiants. Le registre n'est pas clonable, mais c'est au
//!   service de n'en créer qu'un ;
//! - **un [`ClientId`] par application**, donné d'après le point d'appel,
//!   pas par connexion : les parts par client valent par identité ;
//! - **les rangs du système pris d'une seule façon** :
//!   [`LayerId::system`] et [`SurfaceId::system`], publics, peuvent heurter
//!   un rang rendu par [`Registre::system_layer`] ou [`Registre::system`].
//!
//! Le registre ne parle ni à la carte ni à la scène : le service téléverse,
//! oublie, pose et retire d'après ce qu'il rend.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::{LayerId, SurfaceId};

/// Un client du service, nommé par le service (jamais par le client).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientId(pub u32);

/// Un refus du registre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistreError {
    /// Ce client a déjà ouvert ce numéro.
    Duplicate,
    /// Ce client tient déjà tout ce à quoi il a droit.
    Quota,
    /// Les applications tiennent ensemble toutes leurs surfaces ou toutes
    /// leurs couches.
    Full,
    /// Plus d'identifiant à attribuer : le service doit repartir.
    Exhausted,
}

/// Les bornes d'un registre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bornes {
    /// Surfaces d'applications, toutes ensemble.
    pub surfaces: usize,
    /// Surfaces par client.
    pub surfaces_per_client: usize,
    /// Couches d'applications, toutes ensemble.
    pub layers: usize,
    /// Couches par client.
    pub layers_per_client: usize,
}

/// Ce qu'un client laisse en partant : à oublier sur la carte, à retirer
/// de la scène.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Depart {
    /// Ses surfaces.
    pub surfaces: Vec<SurfaceId>,
    /// Ses couches.
    pub layers: Vec<LayerId>,
}

/// Une table (client, numéro du client) → identifiant, bornée.
#[derive(Debug)]
struct Table<I> {
    owned: BTreeMap<(ClientId, u32), I>,
    total: usize,
    quota: usize,
    /// Prochain identifiant, jamais réemployé.
    next: u32,
    next_system: u32,
}

impl<I: Copy> Table<I> {
    fn new(total: usize, quota: usize) -> Self {
        Self {
            owned: BTreeMap::new(),
            total,
            quota,
            next: 1,
            next_system: 0,
        }
    }

    fn held(&self, client: ClientId) -> usize {
        self.owned.range((client, 0)..=(client, u32::MAX)).count()
    }

    fn open(
        &mut self,
        client: ClientId,
        local: u32,
        mint: impl FnOnce(u32) -> I,
    ) -> Result<I, RegistreError> {
        if self.owned.contains_key(&(client, local)) {
            return Err(RegistreError::Duplicate);
        }
        if self.held(client) >= self.quota {
            return Err(RegistreError::Quota);
        }
        if self.owned.len() >= self.total {
            return Err(RegistreError::Full);
        }
        // La moitié haute est au système.
        if self.next >= 0x8000_0000 {
            return Err(RegistreError::Exhausted);
        }
        let id = mint(self.next);
        self.next = self.next.saturating_add(1);
        self.owned.insert((client, local), id);
        Ok(id)
    }

    fn leave(&mut self, client: ClientId) -> Vec<I> {
        let keys: Vec<(ClientId, u32)> = self
            .owned
            .range((client, 0)..=(client, u32::MAX))
            .map(|(key, _)| *key)
            .collect();
        keys.iter()
            .filter_map(|key| self.owned.remove(key))
            .collect()
    }

    /// Un rang neuf dans la moitié du système.
    fn system(&mut self) -> Result<u32, RegistreError> {
        if self.next_system >= 0x8000_0000 {
            return Err(RegistreError::Exhausted);
        }
        let rank = self.next_system;
        self.next_system = self.next_system.saturating_add(1);
        Ok(rank)
    }
}

/// Le registre des surfaces et des couches. Un service n'en tient qu'un :
/// il n'est pas clonable, et un second registre referait les mêmes
/// identifiants.
#[derive(Debug)]
pub struct Registre {
    surfaces: Table<SurfaceId>,
    layers: Table<LayerId>,
    /// Surface d'application → client.
    owners: BTreeMap<u32, ClientId>,
}

impl Registre {
    /// Un registre vide, avec ces bornes.
    #[must_use]
    pub fn new(bornes: Bornes) -> Self {
        Self {
            surfaces: Table::new(bornes.surfaces, bornes.surfaces_per_client),
            layers: Table::new(bornes.layers, bornes.layers_per_client),
            owners: BTreeMap::new(),
        }
    }

    /// Ouvre pour `client` la surface qu'il appelle `local`.
    pub fn open(&mut self, client: ClientId, local: u32) -> Result<SurfaceId, RegistreError> {
        let id = self.surfaces.open(client, local, SurfaceId::application)?;
        self.owners.insert(id.raw(), client);
        Ok(id)
    }

    /// La surface que `client` appelle `local`, s'il l'a ouverte.
    #[must_use]
    pub fn resolve(&self, client: ClientId, local: u32) -> Option<SurfaceId> {
        self.surfaces.owned.get(&(client, local)).copied()
    }

    /// Ferme la surface que `client` appelle `local` ; rend celle que le
    /// service doit oublier sur la carte.
    pub fn close(&mut self, client: ClientId, local: u32) -> Option<SurfaceId> {
        let id = self.surfaces.owned.remove(&(client, local))?;
        self.owners.remove(&id.raw());
        Some(id)
    }

    /// Ouvre pour `client` la couche qu'il appelle `local`. L'identifiant
    /// porte son client.
    pub fn open_layer(&mut self, client: ClientId, local: u32) -> Result<LayerId, RegistreError> {
        self.layers
            .open(client, local, |raw| LayerId::application(raw, client))
    }

    /// La couche que `client` appelle `local`, s'il l'a ouverte.
    #[must_use]
    pub fn layer(&self, client: ClientId, local: u32) -> Option<LayerId> {
        self.layers.owned.get(&(client, local)).copied()
    }

    /// Ferme la couche que `client` appelle `local` ; rend celle que le
    /// service doit retirer de la scène.
    pub fn close_layer(&mut self, client: ClientId, local: u32) -> Option<LayerId> {
        self.layers.owned.remove(&(client, local))
    }

    /// Le client s'en va : rend tout ce qu'il tenait.
    pub fn leave(&mut self, client: ClientId) -> Depart {
        let surfaces = self.surfaces.leave(client);
        for id in &surfaces {
            self.owners.remove(&id.raw());
        }
        Depart {
            surfaces,
            layers: self.layers.leave(client),
        }
    }

    /// Le client à qui est cette surface ; `None` pour une surface du
    /// système ou inconnue.
    #[must_use]
    pub fn owner(&self, id: SurfaceId) -> Option<ClientId> {
        self.owners.get(&id.raw()).copied()
    }

    /// Combien de surfaces ce client tient.
    #[must_use]
    pub fn held(&self, client: ClientId) -> usize {
        self.surfaces.held(client)
    }

    /// Combien de couches ce client tient.
    #[must_use]
    pub fn layers_held(&self, client: ClientId) -> usize {
        self.layers.held(client)
    }

    /// Un identifiant neuf pour une surface du système, hors des comptes
    /// des applications ; jamais rendu deux fois. (La carte borne
    /// elle-même le nombre de surfaces du système qu'elle garde.)
    pub fn system(&mut self) -> Result<SurfaceId, RegistreError> {
        self.surfaces.system().map(SurfaceId::system)
    }

    /// Un identifiant neuf pour une couche du système ; jamais rendu deux
    /// fois.
    pub fn system_layer(&mut self) -> Result<LayerId, RegistreError> {
        self.layers.system().map(LayerId::system)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn registre() -> Registre {
        Registre::new(Bornes {
            surfaces: 4,
            surfaces_per_client: 4,
            layers: 4,
            layers_per_client: 4,
        })
    }

    #[test]
    fn the_system_half_runs_out_instead_of_giving_an_identifier_twice() {
        let mut registre = registre();
        // Au bout de la moitié du système (2³¹ rangs), plus rien.
        registre.surfaces.next_system = 0x7FFF_FFFF;
        registre.layers.next_system = 0x7FFF_FFFF;
        let last = registre.system().unwrap();
        let layer = registre.system_layer().unwrap();
        assert!(last.is_system() && layer.is_system());
        assert_eq!(registre.system(), Err(RegistreError::Exhausted));
        assert_eq!(registre.system(), Err(RegistreError::Exhausted));
        assert_eq!(registre.system_layer(), Err(RegistreError::Exhausted));
    }

    #[test]
    fn the_application_half_runs_out_before_the_system_half() {
        let mut registre = registre();
        registre.surfaces.next = 0x7FFF_FFFF;
        registre.layers.next = 0x7FFF_FFFF;
        let client = ClientId(1);
        assert!(!registre.open(client, 0).unwrap().is_system());
        assert!(!registre.open_layer(client, 0).unwrap().is_system());
        assert_eq!(registre.open(client, 1), Err(RegistreError::Exhausted));
        assert_eq!(
            registre.open_layer(client, 1),
            Err(RegistreError::Exhausted)
        );
    }
}
