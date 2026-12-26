//! L'inventaire de ce qu'une carte tient, champ par champ, pour
//! [`crate::CarteVulkan`] quand elle oublie tout.
//!
//! Déstructurer sans `..` oblige à **nommer** chaque champ, pas à le traiter.
//! Chacun passe donc par une de ces deux fonctions, et `_` n'y est pas permis
//! (`check.sh`) : un champ nommé puis ignoré est une variable inutilisée, que
//! clippy refuse. [`sans_pixel`] n'accepte que des types qui ne peuvent rien
//! porter de confié : une image, un tampon, une liste d'octets n'en sont pas.
//! Que ce qui est dit [`recouvert`] le soit vraiment, aucun type ne le
//! prouve : ce sont les essais, qui relisent.

use alloc::string::String;
use alloc::vec::Vec;

use opale_scene::Rect;
use opale_vk::{
    VkCommandBuffer, VkDescriptorPool, VkDescriptorSet, VkDescriptorSetLayout, VkDevice, VkFence,
    VkInstance, VkPhysicalDeviceMemoryProperties, VkPipeline, VkPipelineLayout, VkQueue,
    VkRenderPass,
};

use crate::{Encre, Erreur};

/// Un type qui ne porte aucun pixel ni aucune couleur confiés, et ne mène à
/// aucun. Jamais `VkImage`, `VkBuffer`, `VkFramebuffer`, ni un `Vec` d'entiers.
pub(crate) trait SansPixel {}

macro_rules! sans_pixel {
    ($($kind:ty),* $(,)?) => { $(impl SansPixel for $kind {})* };
}

sans_pixel!(
    bool,
    u32,
    u64,
    Option<usize>,
    Option<Rect>,
    Option<Encre>,
    Option<Erreur>,
    // Le nom de la carte.
    String,
    VkInstance,
    VkDevice,
    VkQueue,
    VkPhysicalDeviceMemoryProperties,
    VkRenderPass,
    VkPipelineLayout,
    [VkPipeline; 7],
    VkDescriptorSetLayout,
    VkDescriptorPool,
    VkDescriptorSet,
    Vec<VkDescriptorSet>,
    VkCommandBuffer,
    VkFence,
);

/// Ce champ ne porte rien de confié : son type le dit.
pub(crate) fn sans_pixel(_: &impl SansPixel) {}

/// Ce champ en porte, ou nomme ce qui en porte : l'appelant le recouvre.
pub(crate) fn recouvert<T: ?Sized>(_: &T) {}
