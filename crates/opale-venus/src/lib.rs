//! `opale-venus` : le transport de Venus, sans rien savoir de ce qui porte
//! les octets (virtio-gpu sur Silex, vtest sur l'hôte).
//!
//! - [`capset`] : le jeu de capacités que l'hôte annonce, lu comme une
//!   donnée hostile et jugé avant toute commande ;
//! - [`ring`] : l'anneau de commandes en mémoire partagée. L'hôte écrit dans
//!   cette mémoire : chaque valeur qu'on y lit est jugée, et un hôte qui
//!   ment est dit ([`ring::RingError::Hostile`]), jamais suivi ;
//! - [`session`] : une session Venus sur cet anneau — la zone de réponse,
//!   les délais, les réveils de l'hôte et les identifiants d'objets. Le
//!   porteur ([`session::Carrier`]) ne fournit que les deux mémoires, une
//!   horloge, une pause et le passage d'une commande hors de l'anneau.
//!
//! La mémoire partagée est derrière le trait [`ring::Shared`] : cette crate
//! ne contient aucun code non sûr.
#![no_std]
#![forbid(unsafe_code)]

pub mod capset;
pub mod ring;
pub mod session;
