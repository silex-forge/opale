//! Le jeu de capacités de Venus (`virgl_renderer_capset_venus`), tel que
//! l'hôte l'annonce.

/// Numéro du jeu de capacités de Venus.
pub const CAPSET_ID: u32 = 4;
/// Taille du jeu de capacités connu, en octets. Un hôte plus récent peut en
/// donner davantage : la suite est ignorée.
pub const CAPSET_SIZE: usize = 160;
/// Le seul format de fil qu'Opale parle.
pub const WIRE_FORMAT: u32 = 1;

/// Plus ancien registre Vulkan admis chez l'hôte : Vulkan 1.1.0, celui des
/// commandes d'`opale-vk`.
pub const MIN_VK_XML: u32 = 1 << 22 | 1 << 12;
/// Plus ancienne version de `VK_MESA_venus_protocol` admise : la plus
/// ancienne contre laquelle Opale a été éprouvée.
pub const MIN_VENUS_PROTOCOL: u32 = 3;

/// Le jeu de capacités.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capset {
    /// Version du format de fil.
    pub wire_format_version: u32,
    /// Version du registre Vulkan de l'hôte.
    pub vk_xml_version: u32,
    /// Version de `VK_EXT_command_serialization`.
    pub command_serialization_version: u32,
    /// Version de `VK_MESA_venus_protocol`.
    pub venus_protocol_version: u32,
    /// L'hôte sait créer une ressource de mémoire partagée (identifiant 0).
    pub supports_blob_id_0: bool,
    /// Masque des extensions que l'hôte sait relayer.
    pub extension_mask: [u32; 32],
    /// L'hôte permet d'attendre sur ses objets de synchronisation.
    pub allow_vk_wait_syncs: bool,
    /// L'hôte tient plusieurs lignes de temps.
    pub supports_multiple_timelines: bool,
    /// L'hôte veut la mémoire de l'invité pour ses images.
    pub use_guest_vram: bool,
}

/// Refus d'un jeu de capacités.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapsetError {
    /// Moins de [`CAPSET_SIZE`] octets.
    Short,
    /// Format de fil inconnu.
    WireFormat(u32),
    /// Registre Vulkan de l'hôte plus ancien que [`MIN_VK_XML`].
    Registry(u32),
    /// `VK_EXT_command_serialization` absente (version 0).
    Serialization(u32),
    /// `VK_MESA_venus_protocol` plus ancienne que [`MIN_VENUS_PROTOCOL`].
    Protocol(u32),
    /// Une seule ligne de temps : la file d'Opale n'aurait pas la sienne.
    NoTimelines,
    /// Pas de mémoire partagée : ni anneau, ni réponses.
    NoSharedMemory,
    /// Mode « mémoire de l'invité » : Opale ne le parle pas.
    GuestVram,
}

impl Capset {
    /// Lit et juge un jeu de capacités. Rien n'est cru : un jeu qu'Opale ne
    /// sait pas servir est refusé ici, avant toute commande.
    pub fn parse(bytes: &[u8]) -> Result<Self, CapsetError> {
        let mut words = bytes.chunks_exact(4).map(|c| {
            let mut word = [0u8; 4];
            word.copy_from_slice(c);
            u32::from_le_bytes(word)
        });
        if bytes.len() < CAPSET_SIZE {
            return Err(CapsetError::Short);
        }
        let mut next = || words.next().ok_or(CapsetError::Short);
        let wire_format_version = next()?;
        let vk_xml_version = next()?;
        let command_serialization_version = next()?;
        let venus_protocol_version = next()?;
        let supports_blob_id_0 = next()? != 0;
        let mut extension_mask = [0u32; 32];
        for word in &mut extension_mask {
            *word = next()?;
        }
        let capset = Self {
            wire_format_version,
            vk_xml_version,
            command_serialization_version,
            venus_protocol_version,
            supports_blob_id_0,
            extension_mask,
            allow_vk_wait_syncs: next()? != 0,
            supports_multiple_timelines: next()? != 0,
            use_guest_vram: next()? != 0,
        };
        if capset.wire_format_version != WIRE_FORMAT {
            return Err(CapsetError::WireFormat(capset.wire_format_version));
        }
        if capset.vk_xml_version < MIN_VK_XML {
            return Err(CapsetError::Registry(capset.vk_xml_version));
        }
        if capset.command_serialization_version == 0 {
            return Err(CapsetError::Serialization(0));
        }
        if capset.venus_protocol_version < MIN_VENUS_PROTOCOL {
            return Err(CapsetError::Protocol(capset.venus_protocol_version));
        }
        if !capset.supports_multiple_timelines {
            return Err(CapsetError::NoTimelines);
        }
        if !capset.supports_blob_id_0 {
            return Err(CapsetError::NoSharedMemory);
        }
        if capset.use_guest_vram {
            return Err(CapsetError::GuestVram);
        }
        Ok(capset)
    }
}

impl Capset {
    /// L'hôte sait relayer l'extension de ce numéro. Opale n'en exige
    /// aucune (Vulkan 1.1 du cœur) ; qui en voudra une la demandera ici
    /// avant de s'en servir.
    #[must_use]
    pub fn has_extension(&self, number: u32) -> bool {
        let word = usize::try_from(number / 32)
            .ok()
            .and_then(|i| self.extension_mask.get(i));
        word.is_some_and(|w| w >> (number % 32) & 1 != 0)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    /// Un jeu de capacités sain, mot par mot.
    fn words() -> Vec<u32> {
        let mut words = std::vec![1, 0x0040_4000, 1, 3, 1];
        words.extend((0..32).map(|i| 0x1000 | i));
        words.extend([1, 1, 0]);
        words
    }

    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    #[test]
    fn a_sound_capset_is_read_field_by_field() {
        let capset = Capset::parse(&bytes(&words())).unwrap();
        assert_eq!(capset.wire_format_version, 1);
        assert_eq!(capset.vk_xml_version, 0x0040_4000);
        assert_eq!(capset.command_serialization_version, 1);
        assert_eq!(capset.venus_protocol_version, 3);
        assert!(capset.supports_blob_id_0);
        assert_eq!(capset.extension_mask[0], 0x1000);
        assert_eq!(capset.extension_mask[31], 0x101F);
        assert!(capset.allow_vk_wait_syncs && capset.supports_multiple_timelines);
        assert!(!capset.use_guest_vram);
        // Un hôte plus récent en dit plus long : la suite est ignorée.
        let mut longer = bytes(&words());
        longer.extend([0xFF; 16]);
        assert_eq!(Capset::parse(&longer), Ok(capset));
    }

    #[test]
    fn a_capset_opale_cannot_serve_is_refused() {
        let sound = bytes(&words());
        for len in [0, 1, 4, CAPSET_SIZE - 1] {
            assert_eq!(Capset::parse(&sound[..len]), Err(CapsetError::Short));
        }
        let with = |at: usize, value: u32| {
            let mut w = words();
            w[at] = value;
            Capset::parse(&bytes(&w))
        };
        assert_eq!(with(0, 0), Err(CapsetError::WireFormat(0)));
        assert_eq!(with(0, 2), Err(CapsetError::WireFormat(2)));
        assert_eq!(with(4, 0), Err(CapsetError::NoSharedMemory));
        assert_eq!(with(39, 1), Err(CapsetError::GuestVram));
        assert_eq!(with(39, u32::MAX), Err(CapsetError::GuestVram));
    }
}
