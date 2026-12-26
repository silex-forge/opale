//! L'autre bout du protocole, pour les essais : une carte qui ne dessine
//! rien, et confie à `opaled` ce qu'on lui donne. Le bureau d'essai
//! ([`crate::bureau`]) y joue comme sur une carte à lui ; ses surfaces et sa
//! scène passent par la mémoire de transfert, telles que Jaspe les dirait.
//!
//! Une surface d'application a pour numéro son identifiant, et pour
//! propriétaire le client du bureau d'essai qui l'a ouverte : un par
//! fenêtre, dans l'ordre.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use opale_rendu::{Carte, CarteError, Tirage};
use opale_scene::{Content, LayerId, Material, Reach, Rect, Scene, SurfaceId};

use crate::confiee::SYSTEM;
use crate::image::{OP_FORGET, OP_SCENE, OP_SURFACE, OP_UPDATE, OP_WIPE, pair, zone};

/// Ce qui mène à `opaled`.
pub trait Canal {
    /// Octets de la mémoire de transfert.
    fn bytes(&self) -> u64;
    /// Écrit dans la mémoire de transfert.
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Option<()>;
    /// Une demande et son issue ; rien si elle n'est pas faite.
    fn ask(&mut self, words: [u64; 4]) -> Option<()>;
}

/// Une carte qui confie tout.
pub struct Dictee<C> {
    canal: C,
    size: (u32, u32),
    known: BTreeSet<u32>,
}

/// Le propriétaire d'une couche : son client, compté à partir de un.
fn owner(id: LayerId) -> u32 {
    match id.owner() {
        Some(client) if !id.is_system() => client.0.saturating_add(1),
        _ => SYSTEM,
    }
}

impl<C: Canal> Dictee<C> {
    /// Une carte de cette taille, au bout de ce canal.
    #[must_use]
    pub const fn new(canal: C, size: (u32, u32)) -> Self {
        Self {
            canal,
            size,
            known: BTreeSet::new(),
        }
    }

    /// Le canal.
    pub const fn canal(&mut self) -> &mut C {
        &mut self.canal
    }

    /// Dit toute la scène.
    pub fn scene(&mut self, scene: &Scene) -> Option<()> {
        let mut raw = Vec::new();
        for layer in scene.layers() {
            let (kind, value) = match layer.content {
                Content::Fill(colour) => (0, colour),
                Content::Surface(id) => (1, name(id)),
            };
            let glass = u32::from(layer.material == Material::Blur);
            let shadow = layer.shadow.map_or(0, |shadow| {
                let reach = match shadow.reach {
                    Reach::Short => 16,
                    Reach::Medium => 32,
                    Reach::Long => 64,
                };
                u32::from_le_bytes([shadow.strength, reach, shadow.drop, 0])
            });
            let number = layer.id.raw().saturating_add(1);
            let rect = layer.rect;
            for word in [
                number,
                owner(layer.id),
                rect.x.cast_unsigned(),
                rect.y.cast_unsigned(),
                rect.w,
                rect.h,
                kind,
                value,
                u32::from(layer.opacity) | glass << 8,
                shadow,
            ] {
                raw.extend_from_slice(&word.to_le_bytes());
            }
        }
        self.canal.write(0, &raw)?;
        let count = u32::try_from(scene.layers().len()).ok()?;
        let look = pair(count, scene.trust_band().h);
        self.canal
            .ask([OP_SCENE, look, u64::from(scene.background()), 0])
    }

    fn send(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Option<()> {
        let stride = rect.w.checked_mul(4)?;
        let rows = u32::try_from(self.canal.bytes().checked_div(u64::from(stride))?).ok()?;
        let width = usize::try_from(rect.w).ok()?;
        let mut top = rect.y;
        for band in pixels.chunks(width.checked_mul(usize::try_from(rows).ok()?)?) {
            let raw: Vec<u8> = band.iter().flat_map(|p| p.to_le_bytes()).collect();
            self.canal.write(0, &raw)?;
            let height = u32::try_from(band.len().checked_div(width)?).ok()?;
            let zone = zone(Rect::new(rect.x, top, rect.w, height))?;
            self.canal
                .ask([OP_UPDATE, pair(name(id), stride), zone, 0])?;
            top = top.saturating_add_unsigned(height);
        }
        Some(())
    }
}

/// Le numéro d'une surface : jamais nul.
const fn name(id: SurfaceId) -> u32 {
    id.raw().saturating_add(1)
}

impl<C: Canal> Carte for Dictee<C> {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn upload(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: &[u32],
    ) -> Result<(), CarteError> {
        if !self.known.contains(&id.raw()) {
            self.blank(id, width, height)?;
        }
        self.update(id, Rect::new(0, 0, width, height), pixels)
    }

    fn blank(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<(), CarteError> {
        // Les clients du bureau ouvrent une surface chacun, dans l'ordre.
        let owner = if id.is_system() { SYSTEM } else { id.raw() };
        let words = [OP_SURFACE, pair(name(id), owner), pair(width, height), 0];
        self.canal.ask(words).ok_or(CarteError::Device)?;
        self.known.insert(id.raw());
        Ok(())
    }

    fn wipe(&mut self) -> Result<(), CarteError> {
        self.known.clear();
        self.canal.ask([OP_WIPE, 0, 0, 0]).ok_or(CarteError::Device)
    }

    fn update(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Result<(), CarteError> {
        self.send(id, rect, pixels).ok_or(CarteError::Device)
    }

    fn forget(&mut self, id: SurfaceId) {
        self.known.remove(&id.raw());
        let _ = self.canal.ask([OP_FORGET, u64::from(name(id)), 0, 0]);
    }

    fn surface(&self, _: SurfaceId) -> Option<(u32, u32)> {
        None
    }

    fn begin(&mut self, _: Rect, _: u32) -> Result<(), CarteError> {
        Ok(())
    }

    fn draw(&mut self, _: &Tirage) -> Result<(), CarteError> {
        Ok(())
    }

    fn end(&mut self) -> Result<(), CarteError> {
        Ok(())
    }

    fn present(&mut self) -> Result<(), CarteError> {
        Ok(())
    }

    fn abandon(&mut self) {}
}
