//! À qui sont les surfaces.
//!
//! Un client ne nomme jamais une surface de la carte : il donne **son**
//! numéro, que le service traduit ici en [`SurfaceId`]. Un numéro qu'il n'a
//! pas ouvert ne désigne rien — ni la surface d'un autre client, ni une
//! surface du système, quelle que soit la valeur qu'il envoie. Les
//! identifiants sont attribués par le service, jamais dans la moitié du
//! système ([`SurfaceId::SYSTEM`]), et ne resservent pas : une couche restée
//! sur un identifiant fermé ne montrera pas la surface suivante.
//!
//! Le registre ne parle pas à la carte : le service téléverse et oublie les
//! surfaces d'après ce qu'il rend.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::SurfaceId;

/// Un client du service, nommé par le service (jamais par le client).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientId(pub u32);

/// Un refus du registre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistreError {
    /// Ce client a déjà ouvert ce numéro.
    Duplicate,
    /// Ce client tient déjà toutes les surfaces auxquelles il a droit.
    Quota,
    /// Les applications tiennent ensemble toutes leurs surfaces.
    Full,
    /// Plus d'identifiant à attribuer : le service doit repartir.
    Exhausted,
}

/// Le registre des surfaces.
#[derive(Debug, Clone)]
pub struct Registre {
    /// (client, numéro du client) → surface.
    owned: BTreeMap<(ClientId, u32), SurfaceId>,
    /// Surface → client.
    owners: BTreeMap<u32, ClientId>,
    /// Bornes : toutes applications réunies, et par client.
    total: usize,
    quota: usize,
    /// Prochains identifiants, jamais réemployés.
    next: u32,
    next_system: u32,
}

impl Registre {
    /// Un registre vide : au plus `total` surfaces d'applications, dont au
    /// plus `quota` par client.
    #[must_use]
    pub fn new(total: usize, quota: usize) -> Self {
        Self {
            owned: BTreeMap::new(),
            owners: BTreeMap::new(),
            total,
            quota,
            next: 1,
            next_system: 0,
        }
    }

    /// Ouvre pour `client` la surface qu'il appelle `local`.
    pub fn open(&mut self, client: ClientId, local: u32) -> Result<SurfaceId, RegistreError> {
        if self.owned.contains_key(&(client, local)) {
            return Err(RegistreError::Duplicate);
        }
        if self.held(client) >= self.quota {
            return Err(RegistreError::Quota);
        }
        if self.owned.len() >= self.total {
            return Err(RegistreError::Full);
        }
        if self.next >= SurfaceId::SYSTEM {
            return Err(RegistreError::Exhausted);
        }
        let id = SurfaceId(self.next);
        self.next = self.next.saturating_add(1);
        self.owned.insert((client, local), id);
        self.owners.insert(id.0, client);
        Ok(id)
    }

    /// La surface que `client` appelle `local`, s'il l'a ouverte.
    #[must_use]
    pub fn resolve(&self, client: ClientId, local: u32) -> Option<SurfaceId> {
        self.owned.get(&(client, local)).copied()
    }

    /// Ferme la surface que `client` appelle `local` ; rend celle que le
    /// service doit oublier sur la carte.
    pub fn close(&mut self, client: ClientId, local: u32) -> Option<SurfaceId> {
        let id = self.owned.remove(&(client, local))?;
        self.owners.remove(&id.0);
        Some(id)
    }

    /// Le client s'en va : rend toutes ses surfaces, à oublier.
    pub fn leave(&mut self, client: ClientId) -> Vec<SurfaceId> {
        let keys: Vec<(ClientId, u32)> = self
            .owned
            .range((client, 0)..=(client, u32::MAX))
            .map(|(key, _)| *key)
            .collect();
        keys.into_iter()
            .filter_map(|(client, local)| self.close(client, local))
            .collect()
    }

    /// Le client à qui est cette surface ; `None` pour une surface du
    /// système ou inconnue.
    #[must_use]
    pub fn owner(&self, id: SurfaceId) -> Option<ClientId> {
        self.owners.get(&id.0).copied()
    }

    /// Combien de surfaces ce client tient.
    #[must_use]
    pub fn held(&self, client: ClientId) -> usize {
        self.owned.range((client, 0)..=(client, u32::MAX)).count()
    }

    /// Un identifiant neuf pour une surface du système, hors des comptes
    /// des applications. (La carte borne elle-même le nombre de surfaces
    /// du système qu'elle garde.)
    pub fn system(&mut self) -> SurfaceId {
        let id = SurfaceId::system(self.next_system);
        self.next_system = self.next_system.saturating_add(1);
        id
    }
}
