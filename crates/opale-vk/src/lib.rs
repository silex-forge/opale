//! `opale-vk` : le sous-ensemble de Vulkan qu'Opale envoie à l'hôte par
//! Venus, encodé selon `VK_EXT_command_serialization`.
//!
//! Deux parties :
//!
//! - [`cs`], écrit à la main : l'écriture et la lecture bornées des valeurs
//!   élémentaires ;
//! - le reste, **engendré** par `outils/opale-gen` depuis les registres XML
//!   épinglés dans `tiers/venus/` et la liste blanche
//!   `outils/opale-gen/liste-blanche.txt` : types, structures, une fonction
//!   d'encodage par commande et, quand la commande répond, une fonction de
//!   décodage. Ne pas le modifier à la main : un essai d'`opale-gen` refuse
//!   un source qui n'est pas celui que le générateur écrit.
//!
//! Rien n'alloue. Une commande s'écrit dans une tranche fournie par
//! l'appelant ; une réponse se lit depuis une copie privée de ce que l'hôte
//! a écrit, et tout compte lu est borné par ce que l'appelant peut recevoir.
//!
//! Les noms des types et des constantes sont ceux de Vulkan, pour se relire
//! contre la norme ; les fonctions et les champs sont en `snake_case`.
#![no_std]
#![forbid(unsafe_code)]

pub mod cs;

#[rustfmt::skip]
mod genere;

pub use cs::{DecodeError, Decoder, EncodeError, Encoder, MAX_REPLY_COUNT};
pub use genere::*;
