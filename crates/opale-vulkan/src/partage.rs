//! Les surfaces partagées : un client peint dans une mémoire que la carte
//! lit, sans que ses pixels passent par nous.
//!
//! Un tampon de la carte porte les [`opale_rendu::TAMPONS`] tampons du client ;
//! l'hôte en fait un blob ([`Transport::lend`]) que le pilote confie. La carte
//! n'y lit que les zones dites abîmées, et les copie dans l'image de la
//! surface, privée : ce que le client écrit au même instant peut mêler ses
//! propres pixels, jamais sortir de sa surface ni changer une image déjà
//! composée.
//!
//! **La reprise d'abord.** Avant d'effacer ou de détruire cette mémoire,
//! [`Transport::recall`] doit dire que plus personne ne la voit. Sinon la carte
//! est perdue : rien n'est réemployé, le contexte entier est à détruire.

use super::*;

/// La mémoire partagée d'une surface.
#[derive(Clone, Copy)]
pub(super) struct Partage {
    pub(super) buffer: VkBuffer,
    pub(super) memory: VkDeviceMemory,
    /// Octets que l'hôte tient pour elle.
    pub(super) bytes: u64,
    /// Où le client peint.
    pub(super) place: Partagee,
    /// Un client peut la voir : à reprendre avant tout.
    pub(super) lent: bool,
}

/// D'où viennent les pixels d'une copie.
#[derive(Clone, Copy)]
pub(super) struct Source {
    pub(super) buffer: VkBuffer,
    /// Où est le premier.
    pub(super) offset: u64,
    /// Pixels d'une ligne à la suivante ; 0 : la largeur de la zone.
    pub(super) row: u32,
}

impl<T: Transport> CarteVulkan<T> {
    /// Ouvre une mémoire partagée à cette surface, déjà jugée.
    pub(super) fn open_share(
        &mut self,
        id: SurfaceId,
        place: Partagee,
    ) -> Result<Partagee, Erreur> {
        let room = self.room(id, 0);
        let mut made = Vec::new();
        let opened = self.lend(place, room, &mut made);
        let shared = match opened {
            Ok(shared) => shared,
            Err(error) => {
                // Un refus de budget laisse l'hôte en ordre : ce qui a été
                // créé est rendu tout de suite, le reste avec la remise en
                // ordre.
                self.garbage.append(&mut made);
                if error.cause == Cause::Budget {
                    self.sweep()?;
                }
                return Err(error);
            }
        };
        self.used = self.used.saturating_add(shared.bytes);
        if let Some(texture) = self.textures.get_mut(&id.raw()) {
            texture.partage = Some(shared);
        }
        Ok(shared.place)
    }

    fn lend(
        &mut self,
        place: Partagee,
        room: u64,
        made: &mut Vec<Objet>,
    ) -> Result<Partage, Erreur> {
        let tampon = Tampon::new(
            &mut self.lien,
            self.device,
            &self.memory,
            made,
            (place.bytes(), TRANSFERS),
            room,
        )?;
        // Rien de ce que cette mémoire portait n'est confié avec elle.
        self.record()?;
        self.zero(tampon.buffer, place.bytes())?;
        // Le client les verra, et écrira par-dessus : la fin du travail seule
        // ne le permet pas.
        let seen = VK_ACCESS_HOST_READ_BIT | VK_ACCESS_HOST_WRITE_BIT;
        self.show_host(tampon.buffer, seen)?;
        self.submit()?;
        let what = "mémoire partagée";
        let resource = match self.lien.transport.lend(tampon.memory.0, place.bytes()) {
            Ok(resource) => resource,
            // Le pilote n'en a pas créé : rien à reprendre.
            Err(TransportError::Refused) => {
                return Err(Erreur {
                    what,
                    cause: Cause::Budget,
                });
            }
            Err(error) => {
                self.lien.lost = true;
                return Err(Erreur {
                    what,
                    cause: Cause::Transport(error),
                });
            }
        };
        Ok(Partage {
            buffer: tampon.buffer,
            memory: tampon.memory,
            bytes: tampon.bytes,
            place: Partagee { resource, ..place },
            lent: true,
        })
    }

    /// Reprend à son client la mémoire partagée de cette surface, l'efface et la
    /// détruit ; l'image reste.
    pub(super) fn close_share(&mut self, id: SurfaceId) -> Result<(), Erreur> {
        let Some(mut texture) = self.textures.remove(&id.raw()) else {
            return Ok(());
        };
        let recalled = self.recall(&mut texture);
        let shared = recalled.is_ok().then(|| texture.partage.take()).flatten();
        self.textures.insert(id.raw(), texture);
        recalled?;
        let Some(shared) = shared else {
            return Ok(());
        };
        // Mise de côté d'abord : un effacement refusé ne la perd pas, et ne la
        // détruit pas.
        self.rendues.push(shared);
        self.settle()
    }

    /// Remplit ce tampon de zéros, dans l'enregistrement en cours.
    pub(super) fn zero(&mut self, buffer: VkBuffer, bytes: u64) -> Result<(), Erreur> {
        let commands = self.commands;
        self.lien.run("vkCmdFillBuffer", &|e, f| {
            vk_cmd_fill_buffer(e, f, commands, buffer, 0, bytes, 0)
        })
    }

    /// Reprend à son client la mémoire partagée de cette surface, si elle en a
    /// une qu'il voit encore. Refusé, il la voit peut-être toujours : la carte
    /// est perdue.
    pub(super) fn recall(&mut self, texture: &mut Texture) -> Result<(), Erreur> {
        let Some(shared) = texture.partage.as_mut().filter(|shared| shared.lent) else {
            return Ok(());
        };
        let what = "reprise d'une mémoire partagée";
        self.lien.alive(what)?;
        self.lien
            .transport
            .recall(shared.place.resource)
            .map_err(|error| {
                self.lien.lost = true;
                Erreur {
                    what,
                    cause: Cause::Transport(error),
                }
            })?;
        shared.lent = false;
        Ok(())
    }

    /// Enregistre la copie de cette zone, déjà jugée, dans l'image de sa
    /// surface.
    pub(super) fn take(&mut self, abime: &Abime) -> Result<(), Erreur> {
        let what = "zone d'une surface partagée";
        let texture = self.textures.get(&abime.surface.raw());
        let held = texture.and_then(|t| Some((t.image, t.partage?)));
        let (image, shared) = held.ok_or(bounds(what))?;
        let zone = abime.zone;
        let corner = u32::try_from(zone.x).ok().zip(u32::try_from(zone.y).ok());
        let offset = corner
            .and_then(|(x, y)| shared.place.at(abime.tampon, x, y))
            .ok_or(bounds(what))?;
        let source = Source {
            buffer: shared.buffer,
            offset,
            row: shared.place.stride / 4,
        };
        self.fill_image(image, zone, source, true)
    }
}
