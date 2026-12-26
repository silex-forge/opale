//! Ce qu'Opale fait sur Silex, hors de ce qui touche le noyau.
//!
//! - [`porteur`] : le transport des commandes Venus au-dessus du pilote
//!   graphique de Silex. Le pilote ne sait que créer un blob de mémoire de
//!   l'hôte, le projeter, et relayer une courte soumission ; tout le flux
//!   des commandes passe par un anneau posé dans un blob, comme le fait
//!   Venus sous Linux.
//! - [`bureau`] : les images du bureau d'essai, composées l'une après
//!   l'autre par la même carte.
//! - [`cloture`], [`garde`], [`remises`], [`delai`], [`projection`] : ce que
//!   le service décide (rendre une session à coup sûr, à qui est la séance,
//!   quelles sorties sont lues, quand renoncer, où projeter), sans noyau,
//!   pour l'essayer ici.
//! - [`premiere`] : la première image, une surface composée par le
//!   planificateur, et sa référence calculée sans carte.
//!
//! Rien ici n'appelle le noyau : le service `opaled` réalise
//! [`porteur::Pilote`] par des appels au pilote, et tout le reste s'essaie
//! sur l'hôte.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod bureau;
pub mod cloture;
pub mod coffre;
pub mod confiee;
pub mod delai;
pub mod dictee;
pub mod garde;
pub mod image;
pub mod porteur;
pub mod premiere;
pub mod projection;
pub mod remises;
