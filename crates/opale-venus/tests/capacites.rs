//! Un hôte qu'Opale ne sait pas servir est refusé à l'ouverture, pas à la
//! première commande qu'il ne comprend pas.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use opale_venus::capset::{Capset, CapsetError, MIN_VENUS_PROTOCOL, MIN_VK_XML};

/// Un jeu de capacités sain, mot par mot : celui de l'hôte du banc.
fn words() -> Vec<u32> {
    let mut words = vec![1, 0x0040_4000, 1, 3, 1];
    words.extend([0u32; 32]);
    words.extend([1, 1, 0]);
    words
}

fn parse(change: impl FnOnce(&mut Vec<u32>)) -> Result<Capset, CapsetError> {
    let mut words = words();
    change(&mut words);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    Capset::parse(&bytes)
}

#[test]
fn an_old_registry_is_refused() {
    // Opale parle Vulkan 1.1 : un hôte dont le registre est plus ancien ne
    // connaît pas toutes ses commandes.
    assert_eq!(MIN_VK_XML, 1 << 22 | 1 << 12);
    assert!(parse(|w| w[1] = MIN_VK_XML).is_ok());
    for old in [0, 1 << 22, MIN_VK_XML - 1] {
        assert_eq!(
            parse(|w| w[1] = old).err(),
            Some(CapsetError::Registry(old))
        );
    }
}

#[test]
fn an_old_protocol_is_refused() {
    assert_eq!(
        parse(|w| w[2] = 0).err(),
        Some(CapsetError::Serialization(0))
    );
    assert!(parse(|w| w[3] = MIN_VENUS_PROTOCOL).is_ok());
    assert!(parse(|w| w[3] = MIN_VENUS_PROTOCOL + 5).is_ok());
    for old in 0..MIN_VENUS_PROTOCOL {
        assert_eq!(
            parse(|w| w[3] = old).err(),
            Some(CapsetError::Protocol(old))
        );
    }
}

#[test]
fn a_host_without_timelines_is_refused() {
    // La file d'Opale est sur la ligne de temps 1 de l'anneau.
    assert_eq!(parse(|w| w[38] = 0).err(), Some(CapsetError::NoTimelines));
}

#[test]
fn the_extension_mask_can_be_asked() {
    // Opale n'exige aucune extension ; le masque se lit bit par bit.
    let capset = parse(|w| {
        w[5] = 1 << 3;
        w[5 + 31] = 1 << 31;
    })
    .unwrap();
    assert!(capset.has_extension(3));
    assert!(capset.has_extension(1023));
    assert!(!capset.has_extension(0) && !capset.has_extension(4) && !capset.has_extension(1022));
    // Hors du masque : jamais.
    assert!(!capset.has_extension(1024) && !capset.has_extension(u32::MAX));
}
