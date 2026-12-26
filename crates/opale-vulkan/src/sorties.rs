//! Les sorties : des tampons de la carte que l'écran montre tels quels.
//!
//! L'image se compose dans une image de la carte, que seule la carte sait
//! lire (disposition optimale). Une **sortie** est un tampon linéaire
//! (`0xFFRRGGBB`, [`CarteVulkan::stride`] octets par ligne) dont l'hôte sait
//! faire une ressource d'écran ([`Transport::export`]). À chaque image, la
//! carte copie elle-même dans la sortie suivante les zones qui ont changé
//! depuis que cette sortie a servi : aucun pixel ne passe par le processeur.
//!
//! Les sorties tournent (une sortie encore lue passe son tour), et chacune est **remise** à qui montre l'image dès
//! qu'elle est remplie : elle ne se réécrit pas avant d'avoir été rendue
//! ([`CarteVulkan::release_output`]), sans quoi l'écran pourrait montrer une
//! image à moitié copiée. Une image qui n'aurait pas de sortie où aller est
//! refusée avant sa première commande.

use super::{
    CarteError, CarteVulkan, Cause, Erreur, Tampon, Transport, TransportError,
    VK_BUFFER_USAGE_TRANSFER_DST_BIT, VkBuffer, VkBufferImageCopy, VkExtent3D, VkOffset3D, bounds,
};
use alloc::vec::Vec;
use opale_scene::Rect;

/// Sorties d'une carte, au plus.
pub const MAX_OUTPUTS: usize = 3;
/// Les lignes d'une sortie commencent à un multiple de ces octets : ce que
/// les cartes de l'hôte demandent d'une image linéaire à l'écran.
pub const STRIDE_ALIGN: u32 = 256;

/// Une sortie.
pub(super) struct Sortie {
    buffer: VkBuffer,
    /// Son numéro chez l'hôte.
    resource: u32,
    /// Ce qui a changé à l'écran depuis qu'elle a été remplie.
    late: Vec<Rect>,
    /// Remplie, et pas encore rendue par qui la lit.
    lent: bool,
}

impl<T: Transport> CarteVulkan<T> {
    /// Octets d'une ligne d'une sortie à la suivante.
    #[must_use]
    pub fn stride(&self) -> u32 {
        // Un côté est borné : aucun débordement.
        self.width.saturating_mul(4).next_multiple_of(STRIDE_ALIGN)
    }

    /// Ouvre `count` sorties, comptées dans le budget de la carte ; à faire
    /// une fois, hors d'une image. Refusé, la carte reste sans sortie. Un
    /// budget trop court pour toutes est refusé sans rien créer ; un refus
    /// venu en route laisse des objets que seule la fermeture rend (une
    /// exportation ne se défait pas une à une), et aucune autre ouverture
    /// n'est tentée d'ici là ([`CarteError::Sequence`]).
    pub fn open_outputs(&mut self, count: usize) -> Result<(), CarteError> {
        if count == 0 || count > MAX_OUTPUTS {
            return Err(CarteError::Size);
        }
        if !self.outputs.is_empty() || self.spent || self.pass.is_some() || self.recording {
            return Err(CarteError::Sequence);
        }
        self.ready()?;
        let wanted = u64::try_from(count)
            .ok()
            .and_then(|count| self.output_size().checked_mul(count));
        if wanted.is_none_or(|wanted| wanted > self.budget.saturating_sub(self.used)) {
            return Err(CarteError::Budget);
        }
        self.lien.start();
        let mut opened = Vec::new();
        let done = (0..count).try_for_each(|_| {
            let output = self.open_output(&opened)?;
            opened.push(output);
            Ok(())
        });
        let done = done.map_err(|e| self.device_error(e));
        self.rest();
        self.spent = done.is_err();
        done?;
        self.outputs = opened;
        Ok(())
    }

    /// Octets d'une sortie, avant l'arrondi de l'hôte.
    fn output_size(&self) -> u64 {
        u64::from(self.stride()).saturating_mul(u64::from(self.height))
    }

    fn open_output(&mut self, opened: &[Sortie]) -> Result<Sortie, Erreur> {
        let size = self.output_size();
        // Les sorties sont au système : sa réserve leur est ouverte.
        let room = self.budget.saturating_sub(self.used);
        let tampon = Tampon::new(
            &mut self.lien,
            self.device,
            &self.memory,
            &mut self.objects,
            (size, VK_BUFFER_USAGE_TRANSFER_DST_BIT),
            room,
        )?;
        self.used = self.used.saturating_add(tampon.bytes);
        let resource = self
            .lien
            .transport
            .export(tampon.memory.0, tampon.bytes)
            .map_err(|e| {
                // Sans réponse, l'état de l'hôte n'est plus connu.
                self.lien.lost |= e == TransportError::Timeout;
                Erreur {
                    what: "exportation d'une sortie",
                    cause: Cause::Transport(e),
                }
            })?;
        if resource == 0 || opened.iter().any(|o| o.resource == resource) {
            return Err(bounds("ressource d'une sortie"));
        }
        Ok(Sortie {
            buffer: tampon.buffer,
            resource,
            late: alloc::vec![Rect::new(0, 0, self.width, self.height)],
            lent: false,
        })
    }

    /// Les ressources des sorties, telles que l'hôte les connaît.
    pub fn outputs(&self) -> impl Iterator<Item = u32> + '_ {
        self.outputs.iter().map(|output| output.resource)
    }

    /// La sortie qui porte la dernière image montrée ; aucune avant la
    /// première, ou si la carte n'a pas de sortie.
    #[must_use]
    pub fn output(&self) -> Option<u32> {
        let output = self.outputs.get(self.current?)?;
        Some(output.resource)
    }

    /// Le rang de la sortie de la prochaine image : la première libre après la
    /// dernière remplie, quel que soit l'ordre où elles sont rendues.
    fn next_output(&self) -> usize {
        let first = self.current.map_or(0, |current| current.saturating_add(1));
        let free = |rank: &usize| self.outputs.get(*rank).is_some_and(|output| !output.lent);
        (first..self.outputs.len())
            .chain(0..first)
            .find(free)
            .unwrap_or(0)
    }

    /// La prochaine image a-t-elle une sortie où aller ? Vrai aussi pour une
    /// carte sans sortie.
    #[must_use]
    pub fn output_ready(&self) -> bool {
        self.outputs
            .get(self.next_output())
            .is_none_or(|output| !output.lent)
    }

    /// Qui montrait cette sortie a fini de la lire : elle peut resservir.
    /// Faux si aucune n'a ce numéro.
    pub fn release_output(&mut self, resource: u32) -> bool {
        let found = self.outputs.iter_mut().find(|o| o.resource == resource);
        found.map(|output| output.lent = false).is_some()
    }

    /// Toutes les sorties sont-elles rendues ?
    pub(super) fn outputs_back(&self) -> bool {
        self.outputs.iter().all(|output| !output.lent)
    }

    /// Enregistre la copie de tout l'écran, qui vient d'être noirci, dans
    /// chaque sortie. Aucune ne porte plus d'image : la prochaine les
    /// refait en entier.
    pub(super) fn blacken_outputs(&mut self) -> Result<(), Erreur> {
        let whole = Rect::new(0, 0, self.width, self.height);
        let region = region(&whole, self.stride()).ok_or(bounds("zone d'une sortie"))?;
        self.late(whole);
        self.current = None;
        let buffers: Vec<VkBuffer> = self.outputs.iter().map(|o| o.buffer).collect();
        for buffer in buffers {
            self.copy_out(self.screen, buffer, &[region])?;
        }
        Ok(())
    }

    /// Cette zone de l'écran va changer : toutes les sorties l'ont à refaire.
    pub(super) fn late(&mut self, zone: Rect) {
        for output in &mut self.outputs {
            opale_scene::gather(&mut output.late, zone);
        }
    }

    /// Enregistre la copie, dans la sortie suivante, de ce qui lui manque ;
    /// rend son rang.
    pub(super) fn fill_next(&mut self) -> Result<Option<usize>, Erreur> {
        let next = self.next_output();
        let stride = self.stride();
        let Some(output) = self.outputs.get(next) else {
            return Ok(None);
        };
        let buffer = output.buffer;
        let regions = output
            .late
            .iter()
            .map(|zone| region(zone, stride))
            .collect::<Option<Vec<_>>>()
            .ok_or(bounds("zone d'une sortie"))?;
        self.copy_out(self.screen, buffer, &regions)?;
        Ok(Some(next))
    }

    /// Cette sortie porte l'image : la copie est faite.
    pub(super) fn filled(&mut self, rank: Option<usize>) {
        if let Some(output) = rank.and_then(|rank| self.outputs.get_mut(rank)) {
            output.late.clear();
            output.lent = true;
            self.current = rank;
        }
    }
}

/// La copie d'une zone de l'écran à sa place dans une sortie.
fn region(zone: &Rect, stride: u32) -> Option<VkBufferImageCopy> {
    let (x, y) = (u32::try_from(zone.x).ok()?, u32::try_from(zone.y).ok()?);
    let row = u64::from(y).checked_mul(u64::from(stride))?;
    Some(VkBufferImageCopy {
        buffer_offset: row.checked_add(u64::from(x).checked_mul(4)?)?,
        buffer_row_length: stride / 4,
        image_subresource: super::COLOR_LAYERS,
        image_offset: VkOffset3D {
            x: zone.x,
            y: zone.y,
            z: 0,
        },
        image_extent: VkExtent3D {
            width: zone.w,
            height: zone.h,
            depth: 1,
        },
        ..Default::default()
    })
}
