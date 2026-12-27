//! `opale-vulkan` : le trait `Carte` d'`opale-rendu` réalisé par des
//! commandes Venus (`opale-vk`), au-dessus d'un [`Transport`].
//!
//! La crate ne sait pas ce qui porte les octets : sur l'hôte c'est le banc
//! (anneau d'`opale-venus` sur une mémoire de vtest), sur Silex ce sera
//! `opaled`. Elle ne croit pas l'hôte : chaque réponse est décodée par les
//! décodeurs engendrés, chaque compte et chaque taille annoncés sont bornés,
//! chaque attente est comptée.
//!
//! L'écran est une image `B8G8R8A8_UNORM` ; les couleurs sont prémultipliées
//! et le mélange est « source par-dessus ». Une passe du planificateur est
//! une passe de rendu Vulkan bornée à sa zone ; un tirage est un
//! quadrilatère de quatre sommets (`sommet-quad`), dont le rectangle et le
//! rectangle de texture voyagent dans le bloc de constantes poussées.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod geometrie;
mod inventaire;
mod partage;
mod sorties;
pub use sorties::{MAX_OUTPUTS, STRIDE_ALIGN};

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use inventaire::{recouvert, sans_pixel};
use opale_nuanceur::nuanceurs::{
    FRAGMENT_APLAT_SPV, FRAGMENT_COUCHE_SPV, FRAGMENT_FLOU_COLONNES_SPV, FRAGMENT_FLOU_LIGNES_SPV,
    FRAGMENT_OMBRE_SPV, PUSH_SIZE, SOMMET_QUAD_SPV,
};
use opale_rendu::{Abime, Carte, CarteError, MAX_SIDE, MAX_SURFACES, Partagee, Tirage};
use opale_scene::{Rect, SurfaceId};
use opale_venus::ring::Shared;
use opale_vk::*;
use partage::{Partage, Source};

/// Refus du transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    /// L'hôte a refusé une commande (anneau en état `FATAL`).
    Refused,
    /// L'hôte ment (anneau incohérent, réponse impossible).
    Hostile,
    /// L'hôte n'a pas répondu à temps.
    Timeout,
    /// Mémoire partagée refusée ou trop petite.
    Memory,
}

/// Ce qui porte les commandes Venus jusqu'à l'hôte.
///
/// # Délais : ce que le porteur doit tenir
///
/// La carte borne chaque **opération** ([`OPERATION_DEADLINE_MICROS`],
/// [`OPEN_DEADLINE_MICROS`]) en lisant [`Transport::now`] autour de chaque
/// échange ; elle ne peut pas interrompre un échange en cours. Le porteur
/// doit donc borner lui-même [`Transport::run`], [`Transport::call`] et
/// [`Transport::map`] par un délai, et rendre [`TransportError::Timeout`]
/// au-delà. Le pire cas d'une opération est son échéance **plus ce
/// délai** : pour un compositeur, le choisir court (de l'ordre de
/// l'échéance, pas davantage). Un porteur sans délai rend la carte aussi
/// lente que l'hôte le veut.
pub trait Transport {
    /// Une mémoire de la carte projetée chez nous.
    type Memory: Shared;
    /// Un identifiant d'objet neuf (c'est le client qui les choisit), jamais
    /// rendu deux fois. Nul seulement quand il n'y en a plus : l'hôte
    /// refuse alors la commande qui le porte.
    fn id(&mut self) -> u64;
    /// Met une commande en file. Elle sera exécutée avant toute commande
    /// soumise après elle ; son échec se voit au prochain [`Transport::call`].
    fn run(&mut self, command: &[u8]) -> Result<(), TransportError>;
    /// Soumet une commande à réponse, attend que l'hôte l'ait exécutée, et
    /// copie sa réponse.
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError>;
    /// Projette la mémoire Vulkan de cet identifiant (déjà allouée, visible
    /// de l'hôte), sur cette taille.
    fn map(&mut self, memory: u64, size: u64) -> Result<Self::Memory, TransportError>;
    /// Fait de la mémoire Vulkan de cet identifiant (déjà allouée, visible
    /// de l'hôte, jamais projetée) une ressource que l'hôte sait montrer à
    /// l'écran, et rend son numéro. Une mémoire n'en fait qu'une.
    fn export(&mut self, memory: u64, size: u64) -> Result<u32, TransportError>;
    /// Fait d'une mémoire, déjà allouée chez l'hôte, un blob que notre client
    /// projettera pour y écrire, sans le projeter ici ; rend sa ressource.
    /// [`TransportError::Refused`] : rien n'a été créé, la carte continue ;
    /// toute autre erreur la perd.
    fn lend(&mut self, _memory: u64, _size: u64) -> Result<u32, TransportError> {
        Err(TransportError::Refused)
    }
    /// Reprend un blob prêté : rendu bon, plus aucun processeur ne le lit ni
    /// ne l'écrit, où qu'il ait été projeté.
    fn recall(&mut self, _resource: u32) -> Result<(), TransportError> {
        Err(TransportError::Refused)
    }
    /// Attend que toutes les commandes soient exécutées, puis efface ce que
    /// le chemin en garde : elles portent les couleurs des aplats.
    fn scrub(&mut self) -> Result<(), TransportError>;
    /// Patiente environ ce nombre de microsecondes (entre deux lectures
    /// d'une barrière).
    fn wait(&mut self, micros: u32);

    /// L'horloge du transport, en microsecondes depuis un instant
    /// quelconque. La carte la lit avant et après chaque échange pour
    /// compter le temps passé à attendre l'hôte ; une horloge figée ou qui
    /// recule ne rend pas les attentes infinies (les pauses sont comptées
    /// aussi), mais ne mesure plus les échanges : le délai du porteur reste
    /// alors la seule borne de chacun.
    fn now(&mut self) -> u64;
}

impl<T: Transport> Transport for &mut T {
    type Memory = T::Memory;
    fn id(&mut self) -> u64 {
        (**self).id()
    }
    fn run(&mut self, command: &[u8]) -> Result<(), TransportError> {
        (**self).run(command)
    }
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        (**self).call(command, reply)
    }
    fn map(&mut self, memory: u64, size: u64) -> Result<Self::Memory, TransportError> {
        (**self).map(memory, size)
    }
    fn export(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        (**self).export(memory, size)
    }
    fn lend(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        (**self).lend(memory, size)
    }
    fn recall(&mut self, resource: u32) -> Result<(), TransportError> {
        (**self).recall(resource)
    }
    fn scrub(&mut self) -> Result<(), TransportError> {
        (**self).scrub()
    }
    fn wait(&mut self, micros: u32) {
        (**self).wait(micros);
    }
    fn now(&mut self) -> u64 {
        (**self).now()
    }
}

/// Pourquoi la carte a échoué.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// Le transport.
    Transport(TransportError),
    /// Une commande qu'`opale-vk` refuse d'encoder.
    Encode(EncodeError),
    /// Une réponse de l'hôte refusée par son décodeur.
    Decode(DecodeError),
    /// L'hôte répond ce `VkResult`.
    Vk(i32),
    /// Une valeur hors bornes : annoncée par l'hôte, ou demandée à
    /// l'ouverture.
    Bounds,
    /// L'hôte n'a pas ce qu'il faut (version, file graphique, mémoire
    /// visible, côté d'image).
    Unsupported,
    /// Le budget de mémoire de carte ne suffit pas.
    Budget,
    /// La carte est perdue depuis une erreur précédente (celle que garde
    /// [`CarteVulkan::fault`]) : la commande n'est pas partie.
    Lost,
}

/// Une erreur de la carte : l'étape, et la cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Erreur {
    /// La commande ou l'étape en cours.
    pub what: &'static str,
    /// La cause.
    pub cause: Cause,
}

/// Bornes de ce que l'hôte peut annoncer.
const MAX_DEVICES: u32 = 8;
const MAX_FAMILIES: u32 = 16;
const MAX_ALLOCATION: u64 = 512 << 20;
/// Plus grande commande encodée (un module SPIR-V tient en quelques Kio).
const COMMAND_MAX: usize = 16 * 1024;
/// Plus grande réponse lue.
const REPLY_MAX: usize = 4096;
/// Échéance d'une **opération entière**, en microsecondes, à l'horloge du
/// transport : une image (de sa première passe à la barrière levée), un
/// téléversement, une mise à jour, une relecture, une remise en ordre.
///
/// C'est le **temps passé à attendre l'hôte** qui est compté : la durée
/// de chaque échange, plus les pauses de l'attente de la barrière. Le
/// temps que l'appelant laisse filer entre deux appels (une image ouverte
/// et reprise plus tard) n'est pas à la charge de l'hôte. Jugée après
/// chaque échange ; au-delà, la carte est perdue. Au pire l'hôte retient
/// donc une opération cette échéance plus l'échange en cours, que le
/// porteur borne ([`Transport`]).
pub const OPERATION_DEADLINE_MICROS: u64 = 2_000_000;
/// Échéance de l'ouverture entière, à l'horloge du transport.
pub const OPEN_DEADLINE_MICROS: u64 = 10_000_000;

/// Pause entre deux lectures de la barrière.
const FENCE_WAIT_MICROS: u32 = 1500;
/// Première pause, doublée ensuite jusqu'à [`FENCE_WAIT_MICROS`] : une copie
/// courte ne paie pas l'attente d'une image entière.
const FENCE_FIRST_MICROS: u32 = 20;
/// `VK_COMMAND_GENERATE_REPLY_BIT_EXT`.
const GENERATE_REPLY: u32 = 1;
const FORMAT: VkFormat = VK_FORMAT_B8G8R8A8_UNORM;
const QUEUE_FAMILY_IGNORED: u32 = u32::MAX;
/// `VK_SUBPASS_EXTERNAL`.
const SUBPASS_EXTERNAL: u32 = u32::MAX;

/// Le lien avec l'hôte : encode, soumet, décode.
struct Lien<T: Transport> {
    transport: T,
    /// Une commande est restée sans réponse lisible : ce que l'hôte a
    /// exécuté n'est plus connu. Plus rien ne part.
    lost: bool,
    /// Le temps que l'hôte a déjà pris à l'opération en cours, en
    /// microsecondes ; `None` hors de toute opération.
    spent: Option<u64>,
    /// Ce que l'opération en cours peut prendre en tout.
    budget: u64,
}

type Encode<'f> = &'f dyn Fn(&mut Encoder<'_>, u32) -> Result<(), EncodeError>;

/// Une commande dont la réponse n'est qu'un `VkResult` : son nom, son
/// encodage, et le décodeur de sa réponse.
type Simple<'f> = (
    &'static str,
    Encode<'f>,
    fn(&mut Decoder<'_>) -> Result<VkResult, DecodeError>,
);

impl<T: Transport> Lien<T> {
    fn encode(what: &'static str, flags: u32, command: Encode<'_>) -> Result<Vec<u8>, Erreur> {
        let mut buffer = vec![0u8; COMMAND_MAX];
        let mut enc = Encoder::new(&mut buffer);
        command(&mut enc, flags).map_err(|e| Erreur {
            what,
            cause: Cause::Encode(e),
        })?;
        Ok(enc.bytes().to_vec())
    }

    /// Une commande sans réponse, mise en file.
    fn run(&mut self, what: &'static str, command: Encode<'_>) -> Result<(), Erreur> {
        self.alive(what)?;
        let bytes = Self::encode(what, 0, command)?;
        let before = self.transport.now();
        if let Err(e) = self.transport.run(&bytes) {
            self.lost = true;
            return Err(Erreur {
                what,
                cause: Cause::Transport(e),
            });
        }
        let after = self.transport.now();
        self.charge(what, after.saturating_sub(before))
    }

    /// Ouvre l'échéance d'une opération, s'il n'y en a pas déjà une en
    /// cours.
    fn start(&mut self) {
        if self.spent.is_none() {
            self.spent = Some(0);
            self.budget = OPERATION_DEADLINE_MICROS;
        }
    }

    /// L'opération est finie : plus d'échéance.
    fn stop(&mut self) {
        self.spent = None;
    }

    /// Met à la charge de l'opération en cours ce temps passé à attendre
    /// l'hôte. Au-delà de l'échéance, l'hôte est trop lent pour qu'on sache
    /// où il en est à temps : la carte est perdue.
    fn charge(&mut self, what: &'static str, micros: u64) -> Result<(), Erreur> {
        let Some(spent) = self.spent else {
            return Ok(());
        };
        let spent = spent.saturating_add(micros);
        self.spent = Some(spent);
        if spent > self.budget {
            self.lost = true;
            return Err(Erreur {
                what,
                cause: Cause::Transport(TransportError::Timeout),
            });
        }
        Ok(())
    }

    /// Refuse d'envoyer quoi que ce soit à une carte perdue.
    fn alive(&self, what: &'static str) -> Result<(), Erreur> {
        if self.lost {
            return Err(Erreur {
                what,
                cause: Cause::Lost,
            });
        }
        Ok(())
    }

    /// Une commande à réponse.
    fn call<R>(
        &mut self,
        what: &'static str,
        command: Encode<'_>,
        reply: impl FnOnce(&mut Decoder<'_>) -> Result<R, DecodeError>,
    ) -> Result<R, Erreur> {
        self.alive(what)?;
        let bytes = Self::encode(what, GENERATE_REPLY, command)?;
        self.answer(what, &bytes, reply)
    }

    /// Deux commandes à résultat en un seul aller-retour : l'hôte les exécute
    /// dans l'ordre et écrit leurs réponses à la suite. La seconde part sans
    /// attendre l'issue de la première : elle doit rester valide si celle-ci
    /// est refusée. Les deux résultats sont rendus, à juger tous les deux ;
    /// un périphérique perdu, dit par l'un ou l'autre, l'emporte aussitôt sur
    /// tout refus.
    fn pair(
        &mut self,
        first: Simple<'_>,
        second: Simple<'_>,
    ) -> Result<(VkResult, VkResult), Erreur> {
        self.alive(first.0)?;
        let mut bytes = Self::encode(first.0, GENERATE_REPLY, first.1)?;
        bytes.extend(Self::encode(second.0, GENERATE_REPLY, second.1)?);
        let results = self.answer(first.0, &bytes, |d| Ok((first.2(d)?, second.2(d)?)))?;
        for (what, result) in [(first.0, results.0), (second.0, results.1)] {
            if result == VK_ERROR_DEVICE_LOST {
                return Err(self.refused(what, result));
            }
        }
        Ok(results)
    }

    /// Envoie ces octets et décode la réponse.
    fn answer<R>(
        &mut self,
        what: &'static str,
        bytes: &[u8],
        reply: impl FnOnce(&mut Decoder<'_>) -> Result<R, DecodeError>,
    ) -> Result<R, Erreur> {
        let mut answer = vec![0u8; REPLY_MAX];
        // Sans réponse dans le délai, ou avec une réponse illisible, on ne
        // sait pas ce que l'hôte a exécuté : la carte est perdue.
        let before = self.transport.now();
        if let Err(e) = self.transport.call(bytes, &mut answer) {
            self.lost = true;
            return Err(Erreur {
                what,
                cause: Cause::Transport(e),
            });
        }
        let after = self.transport.now();
        self.charge(what, after.saturating_sub(before))?;
        reply(&mut Decoder::new(&answer)).map_err(|e| {
            self.lost = true;
            Erreur {
                what,
                cause: Cause::Decode(e),
            }
        })
    }

    /// Une commande à réponse dont le résultat doit être `VK_SUCCESS`.
    fn done(
        &mut self,
        what: &'static str,
        command: Encode<'_>,
        reply: impl FnOnce(&mut Decoder<'_>) -> Result<VkResult, DecodeError>,
    ) -> Result<(), Erreur> {
        let result = self.call(what, command, reply)?;
        self.judge(what, result)
    }

    /// Un résultat qui doit être `VK_SUCCESS`.
    fn judge(&mut self, what: &'static str, result: VkResult) -> Result<(), Erreur> {
        match result {
            VK_SUCCESS => Ok(()),
            other => Err(self.refused(what, other)),
        }
    }

    /// L'erreur d'un `VkResult` d'échec. Un refus ordinaire laisse l'hôte
    /// dans un état connu ; `VK_ERROR_DEVICE_LOST` non : le périphérique
    /// de l'hôte n'existe plus, la carte est perdue.
    fn refused(&mut self, what: &'static str, result: VkResult) -> Erreur {
        if result == VK_ERROR_DEVICE_LOST {
            self.lost = true;
        }
        Erreur {
            what,
            cause: Cause::Vk(result),
        }
    }
}

/// Une surface gardée par la carte.
struct Texture {
    width: u32,
    height: u32,
    /// Octets de carte que l'hôte a annoncés pour elle.
    bytes: u64,
    /// Surface du système : comptée sur sa réserve.
    system: bool,
    image: VkImage,
    memory: VkDeviceMemory,
    view: VkImageView,
    set: VkDescriptorSet,
    /// La mémoire où son client la peint.
    partage: Option<Partage>,
    /// Elle ne porte plus que des zéros, sa mémoire partagée avec : elle n'est
    /// détruite qu'ainsi.
    recouverte: bool,
}

/// Les pipelines de la carte.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Encre {
    /// Remplissage sans mélange (le fond d'une passe).
    Efface,
    /// `Aplat`, mélangé.
    Aplat,
    /// `Couche`, mélangée.
    Couche,
    /// `Couche` d'une couche du système : couleurs écrites sans mélange,
    /// alpha de l'écran gardé.
    Opaque,
    /// Première passe du flou : de l'écran vers le relais, sans mélange.
    FlouLignes,
    /// Seconde passe du flou : du relais vers l'écran, sans mélange.
    FlouColonnes,
    /// `Ombre`, mélangée.
    Ombre,
}

impl Encre {
    /// Le rang du pipeline de cette encre.
    const fn rank(self) -> usize {
        match self {
            Self::Efface => 0,
            Self::Aplat => 1,
            Self::Couche => 2,
            Self::Opaque => 3,
            Self::FlouLignes => 4,
            Self::FlouColonnes => 5,
            Self::Ombre => 6,
        }
    }
}

/// Les objets à détruire à la fermeture, dans l'ordre de leur création.
enum Objet {
    Module(VkShaderModule),
    RenderPass(VkRenderPass),
    Image(VkImage),
    Memory(VkDeviceMemory),
    View(VkImageView),
    Framebuffer(VkFramebuffer),
    Sampler(VkSampler),
    SetLayout(VkDescriptorSetLayout),
    Pool(VkDescriptorPool),
    Layout(VkPipelineLayout),
    Pipeline(VkPipeline),
    Buffer(VkBuffer),
    CommandPool(VkCommandPool),
    Fence(VkFence),
}

/// La carte Vulkan.
pub struct CarteVulkan<T: Transport> {
    lien: Lien<T>,
    width: u32,
    height: u32,
    name: String,
    hardware: bool,
    instance: VkInstance,
    device: VkDevice,
    queue: VkQueue,
    memory: VkPhysicalDeviceMemoryProperties,
    pass_load: VkRenderPass,
    screen: VkImage,
    framebuffer: VkFramebuffer,
    /// Le relais du flou : une image de la taille de l'écran, où va la
    /// première passe et que lit la seconde. Une image ne se lit pas
    /// pendant qu'on l'écrit.
    relay: VkImage,
    relay_framebuffer: VkFramebuffer,
    /// Les jeux de descripteurs qui donnent à lire l'écran et le relais.
    screen_set: VkDescriptorSet,
    relay_set: VkDescriptorSet,
    layout: VkPipelineLayout,
    pipelines: [VkPipeline; 7],
    texture_layout: VkDescriptorSetLayout,
    pool: VkDescriptorPool,
    sampler_set: VkDescriptorSet,
    staging: VkBuffer,
    staging_memory: T::Memory,
    staging_size: usize,
    commands: VkCommandBuffer,
    fence: VkFence,
    textures: BTreeMap<u32, Texture>,
    free_sets: Vec<VkDescriptorSet>,
    /// Les jeux de descripteurs que l'hôte a bien alloués.
    sets: Vec<VkDescriptorSet>,
    /// Images dont le téléversement a échoué : à rendre une fois l'hôte
    /// remis en ordre.
    limbo: Vec<Texture>,
    /// Objets d'une image dont la création s'est arrêtée en route.
    garbage: Vec<Objet>,
    /// Mémoires partagées reprises à leur client, à effacer puis à détruire.
    rendues: Vec<Partage>,
    objects: Vec<Objet>,
    /// L'état de l'hôte, tel que ses réponses le disent : enregistrement
    /// ouvert, passe ouverte, travail soumis dont la barrière n'est pas
    /// encore remise.
    recording: bool,
    pass: Option<Rect>,
    pending: bool,
    /// La barrière est levée par un travail fini : à remettre avant de
    /// soumettre.
    raised: bool,
    /// Une commande a échoué : rien ne commence avant un abandon abouti.
    broken: bool,
    bound: Option<Encre>,
    fault: Option<Erreur>,
    /// Le plus grand côté d'image : le nôtre ou celui de la carte.
    max_side: u32,
    budget: u64,
    used: u64,
    /// La part du budget gardée au système, et ce qu'il en tient.
    reserve: u64,
    system_used: u64,
    /// Les tampons que l'écran peut montrer, et le rang de celui qui porte
    /// la dernière image.
    outputs: Vec<sorties::Sortie>,
    current: Option<usize>,
    /// Une ouverture des sorties a échoué en route : des objets sont peut-être
    /// restés chez l'hôte.
    spent: bool,
}

fn bounds(what: &'static str) -> Erreur {
    Erreur {
        what,
        cause: Cause::Bounds,
    }
}

fn unsupported(what: &'static str) -> Erreur {
    Erreur {
        what,
        cause: Cause::Unsupported,
    }
}

/// Le premier type de mémoire admis par `bits` qui a toutes les propriétés
/// voulues.
fn memory_type(memory: &VkPhysicalDeviceMemoryProperties, bits: u32, wanted: u32) -> Option<u32> {
    (0..memory.memory_type_count.min(32)).find(|i| {
        let allowed = bits.checked_shr(*i).is_some_and(|b| b & 1 != 0);
        let kind = usize::try_from(*i)
            .ok()
            .and_then(|i| memory.memory_types.get(i));
        allowed && kind.is_some_and(|k| k.property_flags & wanted == wanted)
    })
}

const COLOR_RANGE: VkImageSubresourceRange = VkImageSubresourceRange {
    aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
    base_mip_level: 0,
    level_count: 1,
    base_array_layer: 0,
    layer_count: 1,
};
const COLOR_LAYERS: VkImageSubresourceLayers = VkImageSubresourceLayers {
    aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
    mip_level: 0,
    base_array_layer: 0,
    layer_count: 1,
};

fn words(spv: &[u8]) -> Vec<u32> {
    spv.chunks_exact(4)
        .map(|c| {
            let mut word = [0u8; 4];
            word.copy_from_slice(c);
            u32::from_le_bytes(word)
        })
        .collect()
}

fn area(rect: Rect) -> VkRect2D {
    VkRect2D {
        offset: VkOffset2D {
            x: rect.x,
            y: rect.y,
        },
        extent: VkExtent2D {
            width: rect.w,
            height: rect.h,
        },
    }
}

/// Les deux usages du tampon de transfert.
const TRANSFERS: u32 = VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT;

/// Un tampon et sa mémoire, visible de l'hôte et cohérente.
struct Tampon {
    buffer: VkBuffer,
    memory: VkDeviceMemory,
    /// Ce que l'hôte tient pour lui.
    bytes: u64,
}

impl Tampon {
    /// Crée un tampon de `size` octets, sa mémoire, et les lie. Ce que
    /// l'hôte annonce est jugé : pas moins que demandé, pas plus que
    /// `room`. Ce qui est créé va dans `objects`, même si la suite échoue.
    fn new<T: Transport>(
        lien: &mut Lien<T>,
        device: VkDevice,
        memory: &VkPhysicalDeviceMemoryProperties,
        objects: &mut Vec<Objet>,
        (size, usage): (u64, u32),
        room: u64,
    ) -> Result<Self, Erreur> {
        let buffer = VkBuffer(lien.transport.id());
        let info = VkBufferCreateInfo {
            size,
            usage,
            sharing_mode: VK_SHARING_MODE_EXCLUSIVE,
            ..Default::default()
        };
        let mut made = buffer;
        lien.done(
            "vkCreateBuffer",
            &|e, f| vk_create_buffer(e, f, device, &info, &buffer),
            |d| vk_create_buffer_reply(d, &mut made),
        )?;
        objects.push(Objet::Buffer(buffer));
        let mut needs = VkMemoryRequirements::default();
        lien.call(
            "vkGetBufferMemoryRequirements",
            &|e, f| {
                vk_get_buffer_memory_requirements(
                    e,
                    f,
                    device,
                    buffer,
                    &VkMemoryRequirements::default(),
                )
            },
            |d| vk_get_buffer_memory_requirements_reply(d, &mut needs),
        )?;
        if needs.size < size || needs.size > MAX_ALLOCATION {
            return Err(bounds("vkGetBufferMemoryRequirements"));
        }
        if needs.size > room {
            return Err(Erreur {
                what: "tampon",
                cause: Cause::Budget,
            });
        }
        let visible = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        let kind = memory_type(memory, needs.memory_type_bits, visible)
            .ok_or(unsupported("mémoire visible et cohérente"))?;
        let memory = VkDeviceMemory(lien.transport.id());
        let info = VkMemoryAllocateInfo {
            p_next: None,
            allocation_size: needs.size,
            memory_type_index: kind,
        };
        let mut made = memory;
        lien.done(
            "vkAllocateMemory",
            &|e, f| vk_allocate_memory(e, f, device, &info, &memory),
            |d| vk_allocate_memory_reply(d, &mut made),
        )?;
        objects.push(Objet::Memory(memory));
        lien.done(
            "vkBindBufferMemory",
            &|e, f| vk_bind_buffer_memory(e, f, device, buffer, memory, 0),
            vk_bind_buffer_memory_reply,
        )?;
        Ok(Self {
            buffer,
            memory,
            bytes: needs.size,
        })
    }
}

/// Une image créée, encore sans mémoire, et ce que l'hôte demande pour
/// elle (jugé).
#[derive(Clone, Copy)]
struct Sonde {
    image: VkImage,
    bytes: u64,
    kind: u32,
}

/// Ce qu'il faut pour créer une image et sa mémoire.
struct Atelier<'a, T: Transport> {
    lien: &'a mut Lien<T>,
    device: VkDevice,
    memory: &'a VkPhysicalDeviceMemoryProperties,
    /// Où laisser ce qui a été créé quand la suite échoue.
    garbage: &'a mut Vec<Objet>,
}

impl<T: Transport> Atelier<'_, T> {
    /// Une image 2D de ce format d'écran, sa mémoire et sa vue. Si une
    /// étape échoue, ce qui a déjà été créé est laissé dans `garbage`, à
    /// détruire une fois l'hôte en ordre : rien ne reste à moitié fait.
    fn image(
        &mut self,
        width: u32,
        height: u32,
        usage: u32,
        room: u64,
    ) -> Result<(VkImage, VkDeviceMemory, VkImageView, u64), Erreur> {
        let probe = self.probe(width, height, usage, room)?;
        let (memory, view) = self.back(probe)?;
        Ok((probe.image, memory, view, probe.bytes))
    }

    /// Crée l'image seule et juge ce que l'hôte demande pour elle, avant
    /// toute mémoire : un refus de budget ne coûte que cette image vide.
    fn probe(&mut self, width: u32, height: u32, usage: u32, room: u64) -> Result<Sonde, Erreur> {
        let mut created = Vec::new();
        let outcome = self.sound(width, height, usage, room, &mut created);
        if outcome.is_err() {
            self.garbage.append(&mut created);
        }
        outcome
    }

    /// Donne à l'image sondée sa mémoire et sa vue.
    fn back(&mut self, probe: Sonde) -> Result<(VkDeviceMemory, VkImageView), Erreur> {
        let mut created = alloc::vec![Objet::Image(probe.image)];
        let outcome = self.endow(probe, &mut created);
        if outcome.is_err() {
            self.garbage.append(&mut created);
        }
        outcome
    }

    fn sound(
        &mut self,
        width: u32,
        height: u32,
        usage: u32,
        room: u64,
        created: &mut Vec<Objet>,
    ) -> Result<Sonde, Erreur> {
        let device = self.device;
        let image = VkImage(self.lien.transport.id());
        let info = VkImageCreateInfo {
            image_type: VK_IMAGE_TYPE_2D,
            format: FORMAT,
            extent: VkExtent3D {
                width,
                height,
                depth: 1,
            },
            mip_levels: 1,
            array_layers: 1,
            samples: VK_SAMPLE_COUNT_1_BIT,
            tiling: VK_IMAGE_TILING_OPTIMAL,
            usage,
            sharing_mode: VK_SHARING_MODE_EXCLUSIVE,
            initial_layout: VK_IMAGE_LAYOUT_UNDEFINED,
            ..Default::default()
        };
        let mut made = image;
        self.lien.done(
            "vkCreateImage",
            &|e, f| vk_create_image(e, f, device, &info, &image),
            |d| vk_create_image_reply(d, &mut made),
        )?;
        created.push(Objet::Image(image));
        let mut needs = VkMemoryRequirements::default();
        self.lien.call(
            "vkGetImageMemoryRequirements",
            &|e, f| {
                vk_get_image_memory_requirements(
                    e,
                    f,
                    device,
                    image,
                    &VkMemoryRequirements::default(),
                )
            },
            |d| vk_get_image_memory_requirements_reply(d, &mut needs),
        )?;
        // Ce que l'hôte annonce est jugé avant d'être alloué : pas moins
        // que les pixels, pas plus que ce qui reste du budget.
        let least = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(4);
        let kind = memory_type(
            self.memory,
            needs.memory_type_bits,
            VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        )
        .or_else(|| memory_type(self.memory, needs.memory_type_bits, 0));
        if needs.size < least {
            return Err(bounds("vkGetImageMemoryRequirements"));
        }
        if needs.size > room {
            return Err(Erreur {
                what: "mémoire d'image",
                cause: Cause::Budget,
            });
        }
        let kind = kind.ok_or(unsupported("mémoire d'image"))?;
        Ok(Sonde {
            image,
            bytes: needs.size,
            kind,
        })
    }

    fn endow(
        &mut self,
        probe: Sonde,
        created: &mut Vec<Objet>,
    ) -> Result<(VkDeviceMemory, VkImageView), Erreur> {
        let device = self.device;
        let image = probe.image;
        let memory = VkDeviceMemory(self.lien.transport.id());
        let info = VkMemoryAllocateInfo {
            p_next: None,
            allocation_size: probe.bytes,
            memory_type_index: probe.kind,
        };
        let mut made = memory;
        self.lien.done(
            "vkAllocateMemory",
            &|e, f| vk_allocate_memory(e, f, device, &info, &memory),
            |d| vk_allocate_memory_reply(d, &mut made),
        )?;
        created.push(Objet::Memory(memory));
        self.lien.done(
            "vkBindImageMemory",
            &|e, f| vk_bind_image_memory(e, f, device, image, memory, 0),
            vk_bind_image_memory_reply,
        )?;
        let view = VkImageView(self.lien.transport.id());
        let info = VkImageViewCreateInfo {
            image,
            view_type: VK_IMAGE_VIEW_TYPE_2D,
            format: FORMAT,
            subresource_range: COLOR_RANGE,
            ..Default::default()
        };
        let mut made = view;
        self.lien.done(
            "vkCreateImageView",
            &|e, f| vk_create_image_view(e, f, device, &info, &view),
            |d| vk_create_image_view_reply(d, &mut made),
        )?;
        Ok((memory, view))
    }
}

impl<T: Transport> CarteVulkan<T> {
    /// Ouvre la carte : instance, périphérique, écran de cette taille (noir
    /// et transparent), pipelines, et un tampon de transfert de `staging`
    /// octets pour les téléversements et la relecture.
    ///
    /// `budget` borne les octets de carte tenus (écran, tampon de transfert,
    /// surfaces), comptés comme l'hôte les annonce : ce qui ne tient pas est
    /// refusé avant d'être alloué.
    ///
    /// # Une ouverture qui échoue ne nettoie pas
    ///
    /// Si l'ouverture échoue en route, ce qui était déjà créé chez l'hôte
    /// (instance, périphérique, mémoires, images) **n'est pas détruit** :
    /// le transport est consommé et l'état de l'hôte n'est plus suivi. Le
    /// porteur doit détruire le **contexte entier** (la session Venus)
    /// avant de réessayer ; rouvrir une carte sur la même session ferait
    /// fuir ces objets chez l'hôte à chaque tentative. Même règle pour une
    /// carte perdue ([`CarteVulkan::lost`]).
    #[allow(clippy::too_many_lines)]
    pub fn new(
        transport: T,
        width: u32,
        height: u32,
        staging: usize,
        budget: u64,
    ) -> Result<Self, Erreur> {
        let pixels = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(4);
        let staging_bytes = u64::try_from(staging).map_err(|_| bounds("tampon de transfert"))?;
        if width == 0
            || height == 0
            || width > MAX_SIDE
            || height > MAX_SIDE
            || staging_bytes < pixels
            || staging_bytes > MAX_ALLOCATION
        {
            return Err(bounds("taille de l'écran"));
        }
        // L'écran, son relais pour le flou et le tampon de transfert.
        if pixels.saturating_mul(2).saturating_add(staging_bytes) > budget {
            return Err(Erreur {
                what: "écran, relais et tampon de transfert",
                cause: Cause::Budget,
            });
        }
        let mut lien = Lien {
            transport,
            lost: false,
            // L'ouverture entière a son échéance.
            spent: Some(0),
            budget: OPEN_DEADLINE_MICROS,
        };

        // --- Instance et carte.
        let mut version = 0u32;
        lien.done(
            "vkEnumerateInstanceVersion",
            &|e, f| vk_enumerate_instance_version(e, f, &0),
            |d| vk_enumerate_instance_version_reply(d, &mut version),
        )?;
        if version < (1 << 22 | 1 << 12) {
            return Err(unsupported("Vulkan 1.1"));
        }
        let instance = VkInstance(lien.transport.id());
        let app = VkApplicationInfo {
            p_application_name: Some("opale"),
            api_version: 1 << 22 | 1 << 12,
            ..Default::default()
        };
        let info = VkInstanceCreateInfo {
            p_application_info: Some(&app),
            ..Default::default()
        };
        let mut made = instance;
        lien.done(
            "vkCreateInstance",
            &|e, f| vk_create_instance(e, f, &info, &instance),
            |d| vk_create_instance_reply(d, &mut made),
        )?;

        let mut count = 0u32;
        lien.done(
            "vkEnumeratePhysicalDevices",
            &|e, f| vk_enumerate_physical_devices(e, f, instance, &0, &[]),
            |d| vk_enumerate_physical_devices_reply(d, &mut count, &mut []),
        )?;
        if count == 0 || count > MAX_DEVICES {
            return Err(bounds("vkEnumeratePhysicalDevices"));
        }
        let devices: Vec<VkPhysicalDevice> = (0..count)
            .map(|_| VkPhysicalDevice(lien.transport.id()))
            .collect();
        let mut listed = devices.clone();
        let mut got = 0u32;
        lien.done(
            "vkEnumeratePhysicalDevices",
            &|e, f| vk_enumerate_physical_devices(e, f, instance, &count, &devices),
            |d| vk_enumerate_physical_devices_reply(d, &mut got, &mut listed),
        )?;
        if got != count {
            return Err(bounds("vkEnumeratePhysicalDevices"));
        }
        // La première carte matérielle ; à défaut la première.
        let mut chosen: Option<(VkPhysicalDevice, String, bool, u32)> = None;
        for device in &devices {
            let mut properties = VkPhysicalDeviceProperties::default();
            lien.call(
                "vkGetPhysicalDeviceProperties",
                &|e, f| {
                    vk_get_physical_device_properties(
                        e,
                        f,
                        *device,
                        &VkPhysicalDeviceProperties::default(),
                    )
                },
                |d| vk_get_physical_device_properties_reply(d, &mut properties),
            )?;
            let hardware = [
                VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU,
                VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU,
            ]
            .contains(&properties.device_type);
            if chosen.is_none() || (hardware && !chosen.as_ref().is_some_and(|c| c.2)) {
                let name = properties
                    .device_name
                    .iter()
                    .take_while(|b| **b != 0)
                    .map(|b| {
                        if b.is_ascii_graphic() || *b == b' ' {
                            char::from(*b)
                        } else {
                            '?'
                        }
                    })
                    .collect();
                chosen = Some((
                    *device,
                    name,
                    hardware,
                    properties.limits.max_image_dimension2d,
                ));
            }
        }
        let (physical, name, hardware, card_side) = chosen.ok_or(unsupported("carte"))?;
        // Le plus grand côté : celui de la conception, ou celui de la carte
        // s'il est plus petit.
        let max_side = MAX_SIDE.min(card_side);
        if width > max_side || height > max_side {
            return Err(unsupported("côté de l'écran"));
        }

        let mut families = 0u32;
        lien.call(
            "vkGetPhysicalDeviceQueueFamilyProperties",
            &|e, f| vk_get_physical_device_queue_family_properties(e, f, physical, &0, &[]),
            |d| vk_get_physical_device_queue_family_properties_reply(d, &mut families, &mut []),
        )?;
        if families == 0 || families > MAX_FAMILIES {
            return Err(bounds("vkGetPhysicalDeviceQueueFamilyProperties"));
        }
        let blank = vec![
            VkQueueFamilyProperties::default();
            usize::try_from(families).map_err(|_| bounds("familles"))?
        ];
        let mut list = blank.clone();
        let mut got = 0u32;
        lien.call(
            "vkGetPhysicalDeviceQueueFamilyProperties",
            &|e, f| {
                vk_get_physical_device_queue_family_properties(e, f, physical, &families, &blank)
            },
            |d| vk_get_physical_device_queue_family_properties_reply(d, &mut got, &mut list),
        )?;
        let family = list
            .iter()
            .take(usize::try_from(got.min(families)).unwrap_or(0))
            .position(|q| q.queue_flags & VK_QUEUE_GRAPHICS_BIT != 0 && q.queue_count > 0)
            .and_then(|i| u32::try_from(i).ok())
            .ok_or(unsupported("file graphique"))?;

        let mut memory = VkPhysicalDeviceMemoryProperties::default();
        lien.call(
            "vkGetPhysicalDeviceMemoryProperties",
            &|e, f| {
                vk_get_physical_device_memory_properties(
                    e,
                    f,
                    physical,
                    &VkPhysicalDeviceMemoryProperties::default(),
                )
            },
            |d| vk_get_physical_device_memory_properties_reply(d, &mut memory),
        )?;

        // --- Périphérique et file.
        let device = VkDevice(lien.transport.id());
        let queues = [VkDeviceQueueCreateInfo {
            queue_family_index: family,
            queue_count: 1,
            p_queue_priorities: &[1.0],
            ..Default::default()
        }];
        let info = VkDeviceCreateInfo {
            queue_create_info_count: 1,
            p_queue_create_infos: &queues,
            ..Default::default()
        };
        let mut made = device;
        lien.done(
            "vkCreateDevice",
            &|e, f| vk_create_device(e, f, physical, &info, &device),
            |d| vk_create_device_reply(d, &mut made),
        )?;
        let queue = VkQueue(lien.transport.id());
        let timeline = VkChain::VkDeviceQueueTimelineInfoMESA(VkDeviceQueueTimelineInfoMESA {
            p_next: None,
            ring_idx: 1,
        });
        let info = VkDeviceQueueInfo2 {
            p_next: Some(&timeline),
            flags: 0,
            queue_family_index: family,
            queue_index: 0,
        };
        let mut made = queue;
        lien.call(
            "vkGetDeviceQueue2",
            &|e, f| vk_get_device_queue2(e, f, device, &info, &queue),
            |d| vk_get_device_queue2_reply(d, &mut made),
        )?;

        let mut objects = Vec::new();

        // --- Passes de rendu : l'une efface (une fois, à l'ouverture),
        // l'autre garde ce que l'écran porte. L'image reste en disposition
        // générale : elle sert de cible, de source de copie et de texture.
        let mut passes = [VkRenderPass(0); 2];
        for (pass, (load_op, initial)) in passes.iter_mut().zip([
            (VK_ATTACHMENT_LOAD_OP_CLEAR, VK_IMAGE_LAYOUT_UNDEFINED),
            (VK_ATTACHMENT_LOAD_OP_LOAD, VK_IMAGE_LAYOUT_GENERAL),
        ]) {
            *pass = VkRenderPass(lien.transport.id());
            let attachments = [VkAttachmentDescription {
                format: FORMAT,
                samples: VK_SAMPLE_COUNT_1_BIT,
                load_op,
                store_op: VK_ATTACHMENT_STORE_OP_STORE,
                stencil_load_op: VK_ATTACHMENT_LOAD_OP_DONT_CARE,
                stencil_store_op: VK_ATTACHMENT_STORE_OP_DONT_CARE,
                initial_layout: initial,
                final_layout: VK_IMAGE_LAYOUT_GENERAL,
                ..Default::default()
            }];
            let colors = [VkAttachmentReference {
                attachment: 0,
                layout: VK_IMAGE_LAYOUT_GENERAL,
            }];
            let subpasses = [VkSubpassDescription {
                pipeline_bind_point: VK_PIPELINE_BIND_POINT_GRAPHICS,
                color_attachment_count: 1,
                p_color_attachments: &colors,
                ..Default::default()
            }];
            // La passe qui garde lit ce que d'autres passes ont écrit dans
            // la même image (zones qui se recouvrent, retour du flou, image
            // précédente). Garder est un accès `COLOR_ATTACHMENT_READ` à
            // l'étape `COLOR_ATTACHMENT_OUTPUT` (spécification Vulkan,
            // « Render Pass Load Operations ») ; la dépendance externe
            // implicite n'existe que s'il y a une transition de disposition
            // (« Render Pass Creation », `VkSubpassDependency`), et il n'y
            // en a pas de `GENERAL` à `GENERAL` : elle est donc écrite ici.
            // La passe qui efface part d'`UNDEFINED` et n'a rien à lire,
            // mais elle porte **la même** dépendance : les tampons d'image
            // et les pipelines, créés avec la passe qui garde, ne servent
            // qu'à une passe compatible, et deux passes ne le sont que si
            // elles sont identiques hors dispositions et opérations de
            // chargement et de stockage (« Render Pass Compatibility ») —
            // les dépendances n'en sont pas exceptées.
            let dependencies = [VkSubpassDependency {
                src_subpass: SUBPASS_EXTERNAL,
                dst_subpass: 0,
                src_stage_mask: VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                dst_stage_mask: VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                src_access_mask: VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                dst_access_mask: VK_ACCESS_COLOR_ATTACHMENT_READ_BIT
                    | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                dependency_flags: 0,
            }];
            let info = VkRenderPassCreateInfo {
                attachment_count: 1,
                p_attachments: &attachments,
                subpass_count: 1,
                p_subpasses: &subpasses,
                dependency_count: 1,
                p_dependencies: &dependencies,
                ..Default::default()
            };
            let target = *pass;
            let mut made = target;
            lien.done(
                "vkCreateRenderPass",
                &|e, f| vk_create_render_pass(e, f, device, &info, &target),
                |d| vk_create_render_pass_reply(d, &mut made),
            )?;
            objects.push(Objet::RenderPass(target));
        }
        let [pass_clear, pass_load] = passes;

        // --- L'écran.
        let usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
            | VK_IMAGE_USAGE_TRANSFER_SRC_BIT
            | VK_IMAGE_USAGE_SAMPLED_BIT;
        let (screen, screen_memory, screen_view, screen_bytes) = Atelier {
            lien: &mut lien,
            device,
            memory: &memory,
            // À l'ouverture, un échec ferme tout le contexte.
            garbage: &mut Vec::new(),
        }
        .image(width, height, usage, budget.saturating_sub(staging_bytes))?;
        objects.extend([
            Objet::Image(screen),
            Objet::Memory(screen_memory),
            Objet::View(screen_view),
        ]);
        let framebuffer = VkFramebuffer(lien.transport.id());
        let views = [screen_view];
        let info = VkFramebufferCreateInfo {
            render_pass: pass_load,
            attachment_count: 1,
            p_attachments: &views,
            width,
            height,
            layers: 1,
            ..Default::default()
        };
        let mut made = framebuffer;
        lien.done(
            "vkCreateFramebuffer",
            &|e, f| vk_create_framebuffer(e, f, device, &info, &framebuffer),
            |d| vk_create_framebuffer_reply(d, &mut made),
        )?;
        objects.push(Objet::Framebuffer(framebuffer));

        // --- Le relais du flou, compté au budget comme l'écran.
        let room = budget
            .saturating_sub(staging_bytes)
            .saturating_sub(screen_bytes);
        let (relay, relay_memory, relay_view, relay_bytes) = Atelier {
            lien: &mut lien,
            device,
            memory: &memory,
            garbage: &mut Vec::new(),
        }
        .image(width, height, usage, room)?;
        objects.extend([
            Objet::Image(relay),
            Objet::Memory(relay_memory),
            Objet::View(relay_view),
        ]);
        let relay_framebuffer = VkFramebuffer(lien.transport.id());
        let views = [relay_view];
        let info = VkFramebufferCreateInfo {
            render_pass: pass_load,
            attachment_count: 1,
            p_attachments: &views,
            width,
            height,
            layers: 1,
            ..Default::default()
        };
        let mut made = relay_framebuffer;
        lien.done(
            "vkCreateFramebuffer",
            &|e, f| vk_create_framebuffer(e, f, device, &info, &relay_framebuffer),
            |d| vk_create_framebuffer_reply(d, &mut made),
        )?;
        objects.push(Objet::Framebuffer(relay_framebuffer));

        // --- Échantillonneur de la passe (au plus proche), descripteurs.
        let sampler = VkSampler(lien.transport.id());
        let info = VkSamplerCreateInfo {
            mag_filter: VK_FILTER_NEAREST,
            min_filter: VK_FILTER_NEAREST,
            mipmap_mode: VK_SAMPLER_MIPMAP_MODE_NEAREST,
            address_mode_u: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            address_mode_v: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            address_mode_w: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            max_anisotropy: 1.0,
            ..Default::default()
        };
        let mut made = sampler;
        lien.done(
            "vkCreateSampler",
            &|e, f| vk_create_sampler(e, f, device, &info, &sampler),
            |d| vk_create_sampler_reply(d, &mut made),
        )?;
        objects.push(Objet::Sampler(sampler));

        let mut set_layouts = [VkDescriptorSetLayout(0); 2];
        for (layout, kind) in set_layouts
            .iter_mut()
            .zip([VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, VK_DESCRIPTOR_TYPE_SAMPLER])
        {
            *layout = VkDescriptorSetLayout(lien.transport.id());
            let bindings = [VkDescriptorSetLayoutBinding {
                binding: 0,
                descriptor_type: kind,
                descriptor_count: 1,
                stage_flags: VK_SHADER_STAGE_FRAGMENT_BIT,
                p_immutable_samplers: &[],
            }];
            let info = VkDescriptorSetLayoutCreateInfo {
                flags: 0,
                binding_count: 1,
                p_bindings: &bindings,
            };
            let target = *layout;
            let mut made = target;
            lien.done(
                "vkCreateDescriptorSetLayout",
                &|e, f| vk_create_descriptor_set_layout(e, f, device, &info, &target),
                |d| vk_create_descriptor_set_layout_reply(d, &mut made),
            )?;
            objects.push(Objet::SetLayout(target));
        }
        let [texture_layout, sampler_layout] = set_layouts;

        let surfaces = u32::try_from(MAX_SURFACES).map_err(|_| bounds("surfaces"))?;
        let pool = VkDescriptorPool(lien.transport.id());
        let sizes = [
            VkDescriptorPoolSize {
                r#type: VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE,
                descriptor_count: surfaces.saturating_add(4),
            },
            VkDescriptorPoolSize {
                r#type: VK_DESCRIPTOR_TYPE_SAMPLER,
                descriptor_count: 1,
            },
        ];
        let info = VkDescriptorPoolCreateInfo {
            flags: 0,
            max_sets: surfaces.saturating_add(5),
            pool_size_count: 2,
            p_pool_sizes: &sizes,
        };
        let mut made = pool;
        lien.done(
            "vkCreateDescriptorPool",
            &|e, f| vk_create_descriptor_pool(e, f, device, &info, &pool),
            |d| vk_create_descriptor_pool_reply(d, &mut made),
        )?;
        objects.push(Objet::Pool(pool));

        let sampler_set = VkDescriptorSet(lien.transport.id());
        let layouts = [sampler_layout];
        let info = VkDescriptorSetAllocateInfo {
            descriptor_pool: pool,
            descriptor_set_count: 1,
            p_set_layouts: &layouts,
        };
        let mut made = [sampler_set];
        lien.done(
            "vkAllocateDescriptorSets",
            &|e, f| vk_allocate_descriptor_sets(e, f, device, &info, &[sampler_set]),
            |d| vk_allocate_descriptor_sets_reply(d, &mut made),
        )?;
        let images = [VkDescriptorImageInfo {
            sampler,
            image_view: VkImageView(0),
            image_layout: VK_IMAGE_LAYOUT_UNDEFINED,
        }];
        let writes = [VkWriteDescriptorSet {
            dst_set: sampler_set,
            dst_binding: 0,
            dst_array_element: 0,
            descriptor_count: 1,
            descriptor_type: VK_DESCRIPTOR_TYPE_SAMPLER,
            p_image_info: &images,
            p_buffer_info: &[],
            p_texel_buffer_view: &[],
        }];
        lien.run("vkUpdateDescriptorSets", &|e, f| {
            vk_update_descriptor_sets(e, f, device, 1, &writes, 0, &[])
        })?;

        // --- L'écran et le relais, donnés à lire au flou. Ils restent en
        // disposition générale.
        let mut readable = [VkDescriptorSet(0); 2];
        for (set, view) in readable.iter_mut().zip([screen_view, relay_view]) {
            *set = VkDescriptorSet(lien.transport.id());
            let target = *set;
            let layouts = [texture_layout];
            let info = VkDescriptorSetAllocateInfo {
                descriptor_pool: pool,
                descriptor_set_count: 1,
                p_set_layouts: &layouts,
            };
            let mut made = [target];
            lien.done(
                "vkAllocateDescriptorSets",
                &|e, f| vk_allocate_descriptor_sets(e, f, device, &info, &[target]),
                |d| vk_allocate_descriptor_sets_reply(d, &mut made),
            )?;
            let images = [VkDescriptorImageInfo {
                sampler: VkSampler(0),
                image_view: view,
                image_layout: VK_IMAGE_LAYOUT_GENERAL,
            }];
            let writes = [VkWriteDescriptorSet {
                dst_set: target,
                dst_binding: 0,
                dst_array_element: 0,
                descriptor_count: 1,
                descriptor_type: VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE,
                p_image_info: &images,
                p_buffer_info: &[],
                p_texel_buffer_view: &[],
            }];
            lien.run("vkUpdateDescriptorSets", &|e, f| {
                vk_update_descriptor_sets(e, f, device, 1, &writes, 0, &[])
            })?;
        }
        let [screen_set, relay_set] = readable;

        // --- Pipelines : un quadrilatère en bande, sept encres.
        let layout = VkPipelineLayout(lien.transport.id());
        let stages_both = VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT;
        let ranges = [VkPushConstantRange {
            stage_flags: stages_both,
            offset: 0,
            size: PUSH_SIZE,
        }];
        let info = VkPipelineLayoutCreateInfo {
            set_layout_count: 2,
            p_set_layouts: &set_layouts,
            push_constant_range_count: 1,
            p_push_constant_ranges: &ranges,
            ..Default::default()
        };
        let mut made = layout;
        lien.done(
            "vkCreatePipelineLayout",
            &|e, f| vk_create_pipeline_layout(e, f, device, &info, &layout),
            |d| vk_create_pipeline_layout_reply(d, &mut made),
        )?;
        objects.push(Objet::Layout(layout));

        let mut modules = [VkShaderModule(0); 6];
        for (module, spv) in modules.iter_mut().zip([
            SOMMET_QUAD_SPV,
            FRAGMENT_APLAT_SPV,
            FRAGMENT_COUCHE_SPV,
            FRAGMENT_FLOU_LIGNES_SPV,
            FRAGMENT_FLOU_COLONNES_SPV,
            FRAGMENT_OMBRE_SPV,
        ]) {
            *module = VkShaderModule(lien.transport.id());
            let code = words(spv);
            let info = VkShaderModuleCreateInfo {
                flags: 0,
                code_size: u64::try_from(spv.len()).map_err(|_| bounds("module"))?,
                p_code: &code,
            };
            let target = *module;
            let mut made = target;
            lien.done(
                "vkCreateShaderModule",
                &|e, f| vk_create_shader_module(e, f, device, &info, &target),
                |d| vk_create_shader_module_reply(d, &mut made),
            )?;
            objects.push(Objet::Module(target));
        }
        let [vertex, fill, layer, blur_rows, blur_columns, shadow] = modules;

        let full = Rect::new(0, 0, width, height);
        // (nuanceur de fragments, mélange, masque d'écriture) de chaque
        // encre, dans l'ordre d'`Encre`. La couche du système écrit ses
        // couleurs sans mélange et laisse l'alpha de l'écran, toujours
        // opaque depuis le fond de la passe.
        // Les deux passes du flou remplacent ce qu'elles couvrent.
        let mut pipelines = [VkPipeline(0); 7];
        for (pipeline, (fragment, blend, mask)) in pipelines.iter_mut().zip([
            (fill, 0, 0xF),
            (fill, 1, 0xF),
            (layer, 1, 0xF),
            (layer, 0, 0x7),
            (blur_rows, 0, 0xF),
            (blur_columns, 0, 0xF),
            (shadow, 1, 0xF),
        ]) {
            *pipeline = VkPipeline(lien.transport.id());
            let stages = [
                VkPipelineShaderStageCreateInfo {
                    stage: VK_SHADER_STAGE_VERTEX_BIT,
                    module: vertex,
                    p_name: Some("main"),
                    ..Default::default()
                },
                VkPipelineShaderStageCreateInfo {
                    stage: VK_SHADER_STAGE_FRAGMENT_BIT,
                    module: fragment,
                    p_name: Some("main"),
                    ..Default::default()
                },
            ];
            let vertex_input = VkPipelineVertexInputStateCreateInfo::default();
            let assembly = VkPipelineInputAssemblyStateCreateInfo {
                topology: VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP,
                ..Default::default()
            };
            let viewports = [VkViewport {
                x: 0.0,
                y: 0.0,
                width: geometrie::small(width),
                height: geometrie::small(height),
                min_depth: 0.0,
                max_depth: 1.0,
            }];
            let scissors = [area(full)];
            let viewport = VkPipelineViewportStateCreateInfo {
                viewport_count: 1,
                p_viewports: &viewports,
                scissor_count: 1,
                p_scissors: &scissors,
                ..Default::default()
            };
            let raster = VkPipelineRasterizationStateCreateInfo {
                polygon_mode: VK_POLYGON_MODE_FILL,
                cull_mode: VK_CULL_MODE_NONE,
                front_face: VK_FRONT_FACE_COUNTER_CLOCKWISE,
                line_width: 1.0,
                ..Default::default()
            };
            let multisample = VkPipelineMultisampleStateCreateInfo {
                rasterization_samples: VK_SAMPLE_COUNT_1_BIT,
                ..Default::default()
            };
            // Couleurs prémultipliées, « source par-dessus ».
            let blends = [VkPipelineColorBlendAttachmentState {
                blend_enable: blend,
                src_color_blend_factor: VK_BLEND_FACTOR_ONE,
                dst_color_blend_factor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
                color_blend_op: VK_BLEND_OP_ADD,
                src_alpha_blend_factor: VK_BLEND_FACTOR_ONE,
                dst_alpha_blend_factor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
                alpha_blend_op: VK_BLEND_OP_ADD,
                color_write_mask: mask,
            }];
            let blending = VkPipelineColorBlendStateCreateInfo {
                attachment_count: 1,
                p_attachments: &blends,
                ..Default::default()
            };
            let infos = [VkGraphicsPipelineCreateInfo {
                stage_count: 2,
                p_stages: &stages,
                p_vertex_input_state: Some(&vertex_input),
                p_input_assembly_state: Some(&assembly),
                p_viewport_state: Some(&viewport),
                p_rasterization_state: Some(&raster),
                p_multisample_state: Some(&multisample),
                p_color_blend_state: Some(&blending),
                layout,
                render_pass: pass_load,
                subpass: 0,
                base_pipeline_index: -1,
                ..Default::default()
            }];
            let target = *pipeline;
            let mut made = [target];
            lien.done(
                "vkCreateGraphicsPipelines",
                &|e, f| {
                    vk_create_graphics_pipelines(
                        e,
                        f,
                        device,
                        VkPipelineCache(0),
                        1,
                        &infos,
                        &[target],
                    )
                },
                |d| vk_create_graphics_pipelines_reply(d, &mut made),
            )?;
            objects.push(Objet::Pipeline(target));
        }

        // --- Tampon de transfert, projeté chez nous.
        let Tampon {
            buffer: staging_buffer,
            memory: staging_id,
            bytes: staging_held,
        } = Tampon::new(
            &mut lien,
            device,
            &memory,
            &mut objects,
            (staging_bytes, TRANSFERS),
            budget
                .saturating_sub(screen_bytes)
                .saturating_sub(relay_bytes),
        )?;
        let staging_memory = lien
            .transport
            .map(staging_id.0, staging_held)
            .map_err(|e| Erreur {
                what: "projection du tampon de transfert",
                cause: Cause::Transport(e),
            })?;

        // --- Enregistrement et barrière.
        let command_pool = VkCommandPool(lien.transport.id());
        let info = VkCommandPoolCreateInfo {
            flags: VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
            queue_family_index: family,
        };
        let mut made = command_pool;
        lien.done(
            "vkCreateCommandPool",
            &|e, f| vk_create_command_pool(e, f, device, &info, &command_pool),
            |d| vk_create_command_pool_reply(d, &mut made),
        )?;
        objects.push(Objet::CommandPool(command_pool));
        let commands = VkCommandBuffer(lien.transport.id());
        let info = VkCommandBufferAllocateInfo {
            command_pool,
            level: VK_COMMAND_BUFFER_LEVEL_PRIMARY,
            command_buffer_count: 1,
        };
        let mut made = [commands];
        lien.done(
            "vkAllocateCommandBuffers",
            &|e, f| vk_allocate_command_buffers(e, f, device, &info, &[commands]),
            |d| vk_allocate_command_buffers_reply(d, &mut made),
        )?;
        let fence = VkFence(lien.transport.id());
        let info = VkFenceCreateInfo::default();
        let mut made = fence;
        lien.done(
            "vkCreateFence",
            &|e, f| vk_create_fence(e, f, device, &info, &fence),
            |d| vk_create_fence_reply(d, &mut made),
        )?;
        objects.push(Objet::Fence(fence));

        let opened = screen_bytes
            .saturating_add(relay_bytes)
            .saturating_add(staging_held);
        let mut carte = Self {
            lien,
            width,
            height,
            name,
            hardware,
            instance,
            device,
            queue,
            memory,
            pass_load,
            screen,
            framebuffer,
            relay,
            relay_framebuffer,
            screen_set,
            relay_set,
            layout,
            pipelines,
            texture_layout,
            pool,
            sampler_set,
            staging: staging_buffer,
            staging_memory,
            staging_size: staging,
            commands,
            fence,
            textures: BTreeMap::new(),
            free_sets: Vec::new(),
            sets: Vec::new(),
            limbo: Vec::new(),
            garbage: Vec::new(),
            rendues: Vec::new(),
            objects,
            recording: false,
            pass: None,
            pending: false,
            raised: false,
            broken: false,
            bound: None,
            fault: None,
            max_side,
            budget,
            used: opened,
            reserve: opale_rendu::default_reserve(budget, opened),
            system_used: 0,
            outputs: Vec::new(),
            current: None,
            spent: false,
        };

        // --- L'écran et le relais naissent noirs et transparents, en
        // disposition générale.
        carte.record()?;
        let clears = [VkClearValue::Color(VkClearColorValue::Float32([0.0; 4]))];
        for target in [framebuffer, relay_framebuffer] {
            let info = VkRenderPassBeginInfo {
                render_pass: pass_clear,
                framebuffer: target,
                render_area: area(full),
                clear_value_count: 1,
                p_clear_values: &clears,
            };
            carte.lien.run("vkCmdBeginRenderPass", &|e, f| {
                vk_cmd_begin_render_pass(e, f, commands, &info, VK_SUBPASS_CONTENTS_INLINE)
            })?;
            carte.lien.run("vkCmdEndRenderPass", &|e, f| {
                vk_cmd_end_render_pass(e, f, commands)
            })?;
        }
        carte.submit()?;
        carte.lien.stop();
        Ok(carte)
    }

    /// La carte est-elle perdue ([`CarteError::Lost`]) ?
    pub fn lost(&self) -> bool {
        self.lien.lost
    }

    /// La part du budget gardée aux surfaces du système, en octets.
    #[must_use]
    pub fn system_reserve(&self) -> u64 {
        self.reserve
    }

    /// Change la part du budget gardée aux surfaces du système, que les
    /// surfaces d'applications ne peuvent pas entamer ; par défaut
    /// [`opale_rendu::default_reserve`] (un huitième de ce que l'ouverture
    /// laisse). À faire avant la première surface : une réserve agrandie
    /// après coup ne reprend rien aux applications.
    pub fn set_system_reserve(&mut self, bytes: u64) {
        self.reserve = bytes;
    }

    /// Change le budget, à faire une fois les sorties ouvertes, pour que ce
    /// que l'ouverture n'a pas pris n'aille pas aux surfaces. Ce qui est tenu
    /// le reste : un budget plus petit n'empêche que d'en prendre plus.
    pub fn set_budget(&mut self, bytes: u64) {
        self.budget = bytes;
    }

    /// Rien n'a échoué que la carte n'ait encore à remettre en ordre. Faux
    /// après un oubli refusé : la surface n'a peut-être pas été recouverte.
    #[must_use]
    pub fn sound(&self) -> bool {
        !self.lien.lost && !self.broken
    }

    /// Le transport, pour qui veut le regarder (compteurs, diagnostic).
    pub fn transport(&mut self) -> &mut T {
        &mut self.lien.transport
    }

    /// Octets de carte tenus, comme l'hôte les annonce : écran, tampon de
    /// transfert et surfaces.
    #[must_use]
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Le plus grand côté d'une image : celui d'Opale, ou celui de la carte
    /// s'il est plus petit.
    #[must_use]
    pub fn max_side(&self) -> u32 {
        self.max_side
    }

    /// Nom de la carte, tel que l'hôte le donne (borné, assaini).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Une carte matérielle, par opposition à un rendu logiciel de l'hôte.
    #[must_use]
    pub fn hardware(&self) -> bool {
        self.hardware
    }

    /// La dernière erreur détaillée, quand une méthode de `Carte` a rendu
    /// `CarteError::Device`.
    #[must_use]
    pub fn fault(&self) -> Option<Erreur> {
        self.fault
    }

    /// Commence l'enregistrement, s'il ne l'est pas.
    fn record(&mut self) -> Result<(), Erreur> {
        if self.recording {
            return Ok(());
        }
        let (commands, device, fence) = (self.commands, self.device, self.fence);
        let info = VkCommandBufferBeginInfo::default();
        let begin: Simple<'_> = (
            "vkBeginCommandBuffer",
            &|e, f| vk_begin_command_buffer(e, f, commands, &info),
            vk_begin_command_buffer_reply,
        );
        let (reset, begun) = if self.raised {
            // Commencer reste permis si la barrière n'a pas pu être remise.
            self.lien.pair(
                (
                    "vkResetFences",
                    &|e, f| vk_reset_fences(e, f, device, 1, &[fence]),
                    vk_reset_fences_reply,
                ),
                begin,
            )?
        } else {
            (VK_SUCCESS, self.lien.call(begin.0, begin.1, begin.2)?)
        };
        if begun == VK_SUCCESS {
            self.recording = true;
            self.bound = None;
        }
        if reset == VK_SUCCESS {
            self.raised = false;
        }
        // Les deux sont jugés.
        let begun = self.lien.judge(begin.0, begun);
        self.lien.judge("vkResetFences", reset).and(begun)
    }

    /// Finit l'enregistrement, le soumet, attend la carte, puis rend ce qui
    /// attendait la fin de ce travail.
    fn submit(&mut self) -> Result<(), Erreur> {
        self.play()?;
        self.settle()
    }

    /// Finit l'enregistrement, le soumet, et attend la carte.
    fn play(&mut self) -> Result<(), Erreur> {
        let (commands, queue) = (self.commands, self.queue);
        let (device, fence) = (self.device, self.fence);
        self.stop_recording()?;
        let buffers = [commands];
        let submits = [VkSubmitInfo {
            command_buffer_count: 1,
            p_command_buffers: &buffers,
            ..Default::default()
        }];
        // La barrière lue dans le même aller-retour : lisible même si la
        // soumission est refusée, et déjà levée pour un travail court.
        self.lien.start();
        let (submitted, status) = self.lien.pair(
            (
                "vkQueueSubmit",
                &|e, f| vk_queue_submit(e, f, queue, 1, &submits, fence),
                vk_queue_submit_reply,
            ),
            (
                "vkGetFenceStatus",
                &|e, f| vk_get_fence_status(e, f, device, fence),
                vk_get_fence_status_reply,
            ),
        )?;
        // Refusée, rien n'est soumis : l'état de la barrière ne dit rien.
        self.lien.judge("vkQueueSubmit", submitted)?;
        self.pending = true;
        self.await_card(status)
    }

    /// Attend la carte, bornée.
    fn finish(&mut self) -> Result<(), Erreur> {
        // L'attente est dans l'échéance de l'opération : chaque lecture de
        // la barrière et chaque pause y sont comptées (`Lien::charge`), pour
        // qu'une horloge figée ou qui recule ne rende pas l'attente sans
        // fin.
        self.lien.start();
        let status = self.fence_status()?;
        self.await_card(status)
    }

    /// L'état de la barrière, tel que l'hôte le dit.
    fn fence_status(&mut self) -> Result<VkResult, Erreur> {
        let (device, fence) = (self.device, self.fence);
        self.lien.call(
            "vkGetFenceStatus",
            &|e, f| vk_get_fence_status(e, f, device, fence),
            vk_get_fence_status_reply,
        )
    }

    /// Attend que la barrière, dont voici l'état, soit levée. Elle le reste
    /// jusqu'au prochain enregistrement, qui la remet.
    fn await_card(&mut self, mut status: VkResult) -> Result<(), Erreur> {
        let mut pause = FENCE_FIRST_MICROS;
        while status == VK_NOT_READY {
            // Une pause est du temps passé à attendre l'hôte, que l'horloge
            // avance ou non. Échéance dépassée : le travail soumis tourne
            // peut-être encore, la carte est perdue, rien ne sera
            // réenregistré ni détruit.
            self.lien.transport.wait(pause);
            self.lien.charge("attente de la carte", u64::from(pause))?;
            pause = pause.saturating_mul(2).min(FENCE_WAIT_MICROS);
            status = self.fence_status()?;
        }
        self.lien.judge("vkGetFenceStatus", status)?;
        self.pending = false;
        self.raised = true;
        Ok(())
    }

    /// Remet l'hôte en ordre après un échec : ferme la passe ouverte, finit
    /// l'enregistrement sans le soumettre (le prochain le remplace), attend
    /// le travail déjà soumis.
    fn tidy(&mut self) -> Result<(), Erreur> {
        let commands = self.commands;
        if self.pass.is_some() {
            self.lien.run("vkCmdEndRenderPass", &|e, f| {
                vk_cmd_end_render_pass(e, f, commands)
            })?;
            self.pass = None;
        }
        if self.recording {
            self.stop_recording()?;
        }
        if self.pending {
            self.finish()?;
        }
        self.bound = None;
        self.sweep()?;
        self.settle()
    }

    /// Clôt l'enregistrement. Dès que l'hôte a répondu, succès ou refus,
    /// le tampon n'est plus en enregistrement (un refus le laisse
    /// invalide) : le clore une seconde fois serait une faute.
    fn stop_recording(&mut self) -> Result<(), Erreur> {
        let commands = self.commands;
        let ended = self.lien.done(
            "vkEndCommandBuffer",
            &|e, f| vk_end_command_buffer(e, f, commands),
            vk_end_command_buffer_reply,
        );
        if !self.lien.lost {
            self.recording = false;
        }
        ended
    }

    /// Rend les textures mises de côté : celles qu'on a oubliées pendant
    /// que la carte s'en servait, celles dont le téléversement a échoué.
    /// Et les mémoires partagées que leurs clients ont rendues.
    /// Rien n'est détruit sans avoir été recouvert ; tant que l'hôte le
    /// refuse, elles restent, et la carte ne sert plus.
    /// À n'appeler qu'une fois l'hôte en ordre et le travail soumis fini.
    fn settle(&mut self) -> Result<(), Erreur> {
        self.cover()?;
        while let Some(texture) = self.limbo.pop() {
            // Une destruction ne peut échouer que par le transport : la
            // carte est alors perdue, et le reste n'a plus à partir.
            self.release(&texture)?;
        }
        Ok(())
    }

    /// Recouvre de zéros, d'un seul travail, ce que portent les textures mises
    /// de côté, leurs mémoires partagées et celles qui ont été rendues.
    fn cover(&mut self) -> Result<(), Erreur> {
        let owed: Vec<(VkImage, Rect, Option<Partage>)> = self
            .limbo
            .iter()
            .filter(|t| !t.recouverte)
            .map(|t| {
                let whole = Rect::new(0, 0, t.width, t.height);
                (t.image, whole, t.partage)
            })
            .collect();
        if owed.is_empty() && self.rendues.is_empty() {
            return Ok(());
        }
        let bytes = self.limbo.iter().map(blank_size).max().unwrap_or(0);
        self.stage(Pixels::Blank(bytes))?;
        self.record()?;
        for (image, whole, shared) in owed {
            let source = Source {
                buffer: self.staging,
                offset: 0,
                row: 0,
            };
            // Tout est réécrit : ce qu'elle portait n'a pas à être gardé, qu'elle
            // ait reçu ses pixels ou non.
            self.fill_image(image, whole, source, false)?;
            if let Some(shared) = shared {
                self.zero(shared.buffer, shared.place.bytes())?;
            }
        }
        for shared in self.rendues.clone() {
            self.zero(shared.buffer, shared.place.bytes())?;
        }
        self.play()?;
        self.covered();
        for shared in core::mem::take(&mut self.rendues) {
            self.used = self.used.saturating_sub(shared.bytes);
            self.garbage.push(Objet::Buffer(shared.buffer));
            self.garbage.push(Objet::Memory(shared.memory));
        }
        self.sweep()
    }

    /// Le travail qui recouvrait les textures mises de côté est fini.
    fn covered(&mut self) {
        for texture in &mut self.limbo {
            texture.recouverte = true;
        }
    }

    /// Retire une texture : recouverte puis détruite, tout de suite si rien
    /// n'est en cours ; sinon quand le travail enregistré ou soumis, qui peut
    /// la lire, sera fini.
    fn retire(&mut self, mut texture: Texture) -> Result<(), Erreur> {
        // À son client d'abord, quoi que fasse la carte.
        self.recall(&mut texture)?;
        // Mise de côté d'abord : une copie refusée ne l'oublie pas.
        self.limbo.push(texture);
        if self.broken || self.pending || self.recording {
            return Ok(());
        }
        self.settle()
    }

    /// Avant de commencer quoi que ce soit : si un échec a laissé l'hôte en
    /// désordre, s'y remettre ; sinon refuser.
    fn ready(&mut self) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.broken {
            self.abandon();
        }
        if self.broken {
            return Err(CarteError::Device);
        }
        Ok(())
    }

    /// Une barrière sur toute une image.
    fn barrier(
        &mut self,
        image: VkImage,
        access: (u32, u32),
        layouts: (VkImageLayout, VkImageLayout),
        stages: (u32, u32),
    ) -> Result<(), Erreur> {
        let commands = self.commands;
        let barriers = [VkImageMemoryBarrier {
            src_access_mask: access.0,
            dst_access_mask: access.1,
            old_layout: layouts.0,
            new_layout: layouts.1,
            src_queue_family_index: QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: QUEUE_FAMILY_IGNORED,
            image,
            subresource_range: COLOR_RANGE,
        }];
        self.lien.run("vkCmdPipelineBarrier", &|e, f| {
            vk_cmd_pipeline_barrier(
                e,
                f,
                commands,
                stages.0,
                stages.1,
                0,
                0,
                &[],
                0,
                &[],
                1,
                &barriers,
            )
        })
    }

    /// Les pixels de l'écran, relus de la carte, ligne par ligne.
    pub fn pixels(&mut self) -> Result<Vec<u32>, Erreur> {
        self.read_image(self.screen)
    }

    /// Les pixels du relais du flou, relus de même : pour qui vérifie ce
    /// que [`Carte::wipe`] y laisse.
    pub fn relay_pixels(&mut self) -> Result<Vec<u32>, Erreur> {
        self.read_image(self.relay)
    }

    fn read_image(&mut self, image: VkImage) -> Result<Vec<u32>, Erreur> {
        let refused = Erreur {
            what: "relecture pendant une image, ou carte en désordre",
            cause: Cause::Bounds,
        };
        if self.lien.lost {
            return Err(Erreur {
                what: "relecture",
                cause: Cause::Lost,
            });
        }
        self.ready().map_err(|_| refused)?;
        if self.recording {
            return Err(refused);
        }
        self.lien.start();
        let read = self.read_back(image).inspect_err(|error| {
            self.broken = true;
            if error.cause != Cause::Lost {
                self.fault = Some(*error);
            }
        });
        self.rest();
        read
    }

    /// Ferme l'échéance de l'opération si la carte n'a plus de travail en
    /// cours (ni enregistrement, ni travail soumis) : une image ouverte
    /// garde la sienne jusqu'à `present`, une carte en désordre jusqu'à sa
    /// remise en ordre.
    fn rest(&mut self) {
        if !self.recording && !self.pending {
            self.lien.stop();
        }
    }

    /// Copie ces zones de l'écran (ou de son relais) dans un tampon, et les
    /// rend visibles hors de la carte.
    fn copy_out(
        &mut self,
        screen: VkImage,
        to: VkBuffer,
        regions: &[VkBufferImageCopy],
    ) -> Result<(), Erreur> {
        let commands = self.commands;
        let count = u32::try_from(regions.len()).map_err(|_| bounds("copie de l'écran"))?;
        self.record()?;
        // Ce que les passes ont écrit dans l'écran devient lisible à la
        // copie.
        self.barrier(
            screen,
            (
                VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                VK_ACCESS_TRANSFER_READ_BIT,
            ),
            (VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_GENERAL),
            (
                VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
            ),
        )?;
        self.lien.run("vkCmdCopyImageToBuffer", &|e, f| {
            vk_cmd_copy_image_to_buffer(
                e,
                f,
                commands,
                screen,
                VK_IMAGE_LAYOUT_GENERAL,
                to,
                count,
                regions,
            )
        })?;
        // La barrière levée ne suffit pas : elle ne rend pas les écritures
        // de la carte visibles à l'hôte (spécification Vulkan, « Fences »,
        // note). Une barrière de mémoire vers la lecture par l'hôte le
        // fait.
        self.show_host(to, VK_ACCESS_HOST_READ_BIT)
    }

    /// Rend ce que la carte vient d'écrire dans ce tampon visible à l'hôte,
    /// pour ces accès.
    fn show_host(&mut self, buffer: VkBuffer, access: u32) -> Result<(), Erreur> {
        let commands = self.commands;
        let barriers = [VkBufferMemoryBarrier {
            src_access_mask: VK_ACCESS_TRANSFER_WRITE_BIT,
            dst_access_mask: access,
            src_queue_family_index: QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: QUEUE_FAMILY_IGNORED,
            buffer,
            offset: 0,
            size: u64::MAX,
        }];
        self.lien.run("vkCmdPipelineBarrier", &|e, f| {
            vk_cmd_pipeline_barrier(
                e,
                f,
                commands,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_HOST_BIT,
                0,
                0,
                &[],
                1,
                &barriers,
                0,
                &[],
            )
        })
    }

    fn read_back(&mut self, image: VkImage) -> Result<Vec<u32>, Erreur> {
        let staging = self.staging;
        let whole = VkBufferImageCopy {
            image_subresource: COLOR_LAYERS,
            image_extent: VkExtent3D {
                width: self.width,
                height: self.height,
                depth: 1,
            },
            ..Default::default()
        };
        self.copy_out(image, staging, &[whole])?;
        // Rien n'est mis de côté ici : recouvrir passerait par le même tampon.
        self.submit()?;
        let count = usize::try_from(u64::from(self.width).saturating_mul(u64::from(self.height)))
            .map_err(|_| bounds("relecture"))?;
        let mut raw = vec![0u8; count.saturating_mul(4)];
        self.staging_memory.read(0, &mut raw).ok_or(Erreur {
            what: "relecture",
            cause: Cause::Transport(TransportError::Memory),
        })?;
        Ok(raw
            .chunks_exact(4)
            .map(|c| {
                let mut word = [0u8; 4];
                word.copy_from_slice(c);
                u32::from_le_bytes(word)
            })
            .collect())
    }

    /// Détruit ce qu'une création arrêtée en route a laissé : la vue avant
    /// l'image, l'image avant sa mémoire.
    fn sweep(&mut self) -> Result<(), Erreur> {
        let device = self.device;
        while !self.garbage.is_empty() {
            let object = self.garbage.remove(0);
            let swept = match object {
                Objet::View(h) => self.lien.run("vkDestroyImageView", &|e, f| {
                    vk_destroy_image_view(e, f, device, h)
                }),
                Objet::Memory(h) => self
                    .lien
                    .run("vkFreeMemory", &|e, f| vk_free_memory(e, f, device, h)),
                Objet::Image(h) => self
                    .lien
                    .run("vkDestroyImage", &|e, f| vk_destroy_image(e, f, device, h)),
                Objet::Buffer(h) => self.lien.run("vkDestroyBuffer", &|e, f| {
                    vk_destroy_buffer(e, f, device, h)
                }),
                _ => Ok(()),
            };
            if let Err(error) = swept {
                self.garbage.insert(0, object);
                return Err(error);
            }
        }
        Ok(())
    }

    fn destroy_texture(&mut self, texture: &Texture) -> Result<(), Erreur> {
        let device = self.device;
        let (view, image, memory) = (texture.view, texture.image, texture.memory);
        self.lien.run("vkDestroyImageView", &|e, f| {
            vk_destroy_image_view(e, f, device, view)
        })?;
        self.lien.run("vkDestroyImage", &|e, f| {
            vk_destroy_image(e, f, device, image)
        })?;
        self.lien
            .run("vkFreeMemory", &|e, f| vk_free_memory(e, f, device, memory))?;
        // Reprise à son client avant d'arriver ici.
        if let Some(Partage { buffer, memory, .. }) = texture.partage {
            self.lien.run("vkDestroyBuffer", &|e, f| {
                vk_destroy_buffer(e, f, device, buffer)
            })?;
            self.lien
                .run("vkFreeMemory", &|e, f| vk_free_memory(e, f, device, memory))?;
        }
        Ok(())
    }

    /// Détruit tout ce que la carte a créé, périphérique et instance
    /// compris, et rend le transport.
    pub fn close(mut self) -> Result<T, Erreur> {
        let device = self.device;
        // Une carte perdue ne reçoit plus rien : c'est le contexte entier
        // que le porteur doit détruire.
        if self.lien.lost {
            return Ok(self.lien.transport);
        }
        // La fermeture est une opération comme une autre, avec son échéance.
        self.lien.stop();
        self.lien.start();
        self.tidy()?;
        let mut textures: Vec<Texture> = core::mem::take(&mut self.textures)
            .into_values()
            .chain(core::mem::take(&mut self.limbo))
            .collect();
        for texture in &mut textures {
            self.recall(texture)?;
            self.destroy_texture(texture)?;
        }
        while let Some(object) = self.objects.pop() {
            let lien = &mut self.lien;
            match object {
                Objet::Module(h) => lien.run("vkDestroyShaderModule", &|e, f| {
                    vk_destroy_shader_module(e, f, device, h)
                }),
                Objet::RenderPass(h) => lien.run("vkDestroyRenderPass", &|e, f| {
                    vk_destroy_render_pass(e, f, device, h)
                }),
                Objet::Image(h) => {
                    lien.run("vkDestroyImage", &|e, f| vk_destroy_image(e, f, device, h))
                }
                Objet::Memory(h) => {
                    lien.run("vkFreeMemory", &|e, f| vk_free_memory(e, f, device, h))
                }
                Objet::View(h) => lien.run("vkDestroyImageView", &|e, f| {
                    vk_destroy_image_view(e, f, device, h)
                }),
                Objet::Framebuffer(h) => lien.run("vkDestroyFramebuffer", &|e, f| {
                    vk_destroy_framebuffer(e, f, device, h)
                }),
                Objet::Sampler(h) => lien.run("vkDestroySampler", &|e, f| {
                    vk_destroy_sampler(e, f, device, h)
                }),
                Objet::SetLayout(h) => lien.run("vkDestroyDescriptorSetLayout", &|e, f| {
                    vk_destroy_descriptor_set_layout(e, f, device, h)
                }),
                Objet::Pool(h) => lien.run("vkDestroyDescriptorPool", &|e, f| {
                    vk_destroy_descriptor_pool(e, f, device, h)
                }),
                Objet::Layout(h) => lien.run("vkDestroyPipelineLayout", &|e, f| {
                    vk_destroy_pipeline_layout(e, f, device, h)
                }),
                Objet::Pipeline(h) => lien.run("vkDestroyPipeline", &|e, f| {
                    vk_destroy_pipeline(e, f, device, h)
                }),
                Objet::Buffer(h) => lien.run("vkDestroyBuffer", &|e, f| {
                    vk_destroy_buffer(e, f, device, h)
                }),
                Objet::CommandPool(h) => lien.run("vkDestroyCommandPool", &|e, f| {
                    vk_destroy_command_pool(e, f, device, h)
                }),
                Objet::Fence(h) => {
                    lien.run("vkDestroyFence", &|e, f| vk_destroy_fence(e, f, device, h))
                }
            }?;
        }
        let instance = self.instance;
        self.lien
            .run("vkDestroyDevice", &|e, f| vk_destroy_device(e, f, device))?;
        self.lien.run("vkDestroyInstance", &|e, f| {
            vk_destroy_instance(e, f, instance)
        })?;
        // Une commande à réponse : tout ce qui précède a été exécuté, et un
        // refus de l'hôte se voit ici.
        let mut version = 0u32;
        self.lien.done(
            "vkEnumerateInstanceVersion",
            &|e, f| vk_enumerate_instance_version(e, f, &0),
            |d| vk_enumerate_instance_version_reply(d, &mut version),
        )?;
        Ok(self.lien.transport)
    }

    /// Garde l'erreur détaillée et rend celle du trait.
    fn device_error(&mut self, error: Erreur) -> CarteError {
        // La cause première d'une perte est gardée.
        if error.cause == Cause::Lost {
            return CarteError::Lost;
        }
        self.fault = Some(error);
        if error.cause == Cause::Budget {
            return CarteError::Budget;
        }
        self.broken = true;
        CarteError::Device
    }

    /// Le rectangle, s'il est dans la passe ouverte.
    fn inside(&self, dst: &Rect) -> Result<(), CarteError> {
        let clip = self.pass.ok_or(CarteError::Sequence)?;
        if dst.is_empty() || !clip.contains(dst) {
            return Err(CarteError::Bounds);
        }
        Ok(())
    }

    /// Ouvre chez l'hôte une passe qui garde ce que la cible porte.
    fn open_pass(&mut self, framebuffer: VkFramebuffer, zone: Rect) -> Result<(), Erreur> {
        let (commands, pass) = (self.commands, self.pass_load);
        let info = VkRenderPassBeginInfo {
            render_pass: pass,
            framebuffer,
            render_area: area(zone),
            clear_value_count: 0,
            p_clear_values: &[],
        };
        self.lien.run("vkCmdBeginRenderPass", &|e, f| {
            vk_cmd_begin_render_pass(e, f, commands, &info, VK_SUBPASS_CONTENTS_INLINE)
        })?;
        // La passe est ouverte chez l'hôte dès maintenant.
        self.pass = Some(zone);
        Ok(())
    }

    /// Ferme la passe ouverte chez l'hôte.
    fn close_pass(&mut self) -> Result<(), Erreur> {
        let commands = self.commands;
        self.lien.run("vkCmdEndRenderPass", &|e, f| {
            vk_cmd_end_render_pass(e, f, commands)
        })?;
        self.pass = None;
        Ok(())
    }

    /// Ce qu'une passe vient d'écrire dans cette image devient lisible par
    /// les nuanceurs de la suivante.
    fn readable(&mut self, image: VkImage) -> Result<(), Erreur> {
        self.barrier(
            image,
            (
                VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                VK_ACCESS_SHADER_READ_BIT,
            ),
            (VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_GENERAL),
            (
                VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,
            ),
        )
    }

    /// Le flou de `dst`, dans la passe `clip` de l'écran : la passe est
    /// fermée, les lignes sont floutées de l'écran vers le relais, puis les
    /// colonnes du relais vers l'écran, dans la passe rouverte.
    fn blur(&mut self, clip: Rect, dst: Rect, pas: u32) -> Result<(), Erreur> {
        let (width, height) = (self.width, self.height);
        let rect = geometrie::quad(dst, width, height);
        let (x, y) = (
            u32::try_from(dst.x).map_err(|_| bounds("flou"))?,
            u32::try_from(dst.y).map_err(|_| bounds("flou"))?,
        );
        let uv = geometrie::texels(x, y, dst.w, dst.h, width, height);
        let rows = geometrie::push(rect, uv, geometrie::taps(x, dst.w, width, pas));
        let columns = geometrie::push(rect, uv, geometrie::taps(y, dst.h, height, pas));
        let (screen, relay) = (self.screen, self.relay);
        let (screen_set, relay_set) = (self.screen_set, self.relay_set);
        let (framebuffer, relay_framebuffer) = (self.framebuffer, self.relay_framebuffer);
        self.close_pass()?;
        self.readable(screen)?;
        self.open_pass(relay_framebuffer, dst)?;
        self.quad(Encre::FlouLignes, Some(screen_set), &rows)?;
        self.close_pass()?;
        self.readable(relay)?;
        self.open_pass(framebuffer, clip)?;
        self.quad(Encre::FlouColonnes, Some(relay_set), &columns)
    }

    /// Un quadrilatère de cette encre.
    fn quad(
        &mut self,
        encre: Encre,
        set: Option<VkDescriptorSet>,
        block: &[u8],
    ) -> Result<(), Erreur> {
        let (commands, layout) = (self.commands, self.layout);
        if self.bound != Some(encre) {
            let pipeline = self
                .pipelines
                .get(encre.rank())
                .copied()
                .ok_or(bounds("pipeline"))?;
            self.lien.run("vkCmdBindPipeline", &|e, f| {
                vk_cmd_bind_pipeline(e, f, commands, VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline)
            })?;
            self.bound = Some(encre);
        }
        if let Some(set) = set {
            let sets = [set, self.sampler_set];
            self.lien.run("vkCmdBindDescriptorSets", &|e, f| {
                vk_cmd_bind_descriptor_sets(
                    e,
                    f,
                    commands,
                    VK_PIPELINE_BIND_POINT_GRAPHICS,
                    layout,
                    0,
                    2,
                    &sets,
                    0,
                    &[],
                )
            })?;
        }
        let stages = VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT;
        self.lien.run("vkCmdPushConstants", &|e, f| {
            vk_cmd_push_constants(e, f, commands, layout, stages, 0, PUSH_SIZE, block)
        })?;
        self.lien
            .run("vkCmdDraw", &|e, f| vk_cmd_draw(e, f, commands, 4, 1, 0, 0))
    }

    /// Écrit des pixels au début du tampon de transfert, par petits blocs :
    /// aucune copie de l'image n'est faite en chemin.
    fn stage(&mut self, pixels: Pixels<'_>) -> Result<(), Erreur> {
        let refused = Erreur {
            what: "téléversement",
            cause: Cause::Transport(TransportError::Memory),
        };
        // Dans le tas, et non sur la pile : ce qui y retourne est effacé.
        let mut block = vec![0_u8; STAGE_BLOCK];
        let mut at = 0_usize;
        match pixels {
            Pixels::Given(pixels) => {
                for part in pixels.chunks(STAGE_BLOCK / 4) {
                    for (slot, pixel) in block.chunks_exact_mut(4).zip(part) {
                        slot.copy_from_slice(&pixel.to_le_bytes());
                    }
                    let len = part.len().saturating_mul(4);
                    let bytes = block.get(..len).ok_or(refused)?;
                    self.staging_memory.write(at, bytes).ok_or(refused)?;
                    at = at.saturating_add(len);
                }
            }
            Pixels::Blank(bytes) => {
                while at < bytes {
                    let len = STAGE_BLOCK.min(bytes.saturating_sub(at));
                    let zeros = block.get(..len).ok_or(refused)?;
                    self.staging_memory.write(at, zeros).ok_or(refused)?;
                    at = at.saturating_add(len);
                }
            }
        }
        Ok(())
    }

    /// Les octets que cette surface peut prendre, ce qu'elle tient déjà
    /// (`credit`) compté comme rendu.
    fn room(&self, id: SurfaceId, credit: u64) -> u64 {
        let system = if id.is_system() { credit } else { 0 };
        opale_rendu::room(
            id,
            self.budget,
            self.used.saturating_sub(credit),
            self.system_used.saturating_sub(system),
            self.reserve,
        )
    }

    /// Une texture neuve pour cette surface. Si la surface en a déjà une,
    /// elle n'est pas touchée ici : le budget est jugé comme si elle était
    /// rendue, et c'est l'appelant qui la retire, une fois la nouvelle en
    /// place avec ses pixels. Un remplacement qui échoue, où que ce soit,
    /// garde l'ancienne surface.
    fn texture(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<Texture, Erreur> {
        let device = self.device;
        let usage = VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT;
        let credit = self.textures.get(&id.raw()).map_or(0, |t| t.bytes);
        let room = self.room(id, credit);
        let probed = Atelier {
            lien: &mut self.lien,
            device,
            memory: &self.memory,
            garbage: &mut self.garbage,
        }
        .probe(width, height, usage, room);
        let probe = match probed {
            Ok(probe) => probe,
            Err(error) => {
                // Un refus de budget laisse l'hôte en ordre : l'image
                // refusée est rendue tout de suite.
                if error.cause == Cause::Budget {
                    self.sweep()?;
                }
                return Err(error);
            }
        };
        let (memory, view) = Atelier {
            lien: &mut self.lien,
            device,
            memory: &self.memory,
            garbage: &mut self.garbage,
        }
        .back(probe)?;
        let (image, bytes) = (probe.image, probe.bytes);
        self.used = self.used.saturating_add(bytes);
        let system = id.is_system();
        if system {
            self.system_used = self.system_used.saturating_add(bytes);
        }
        let set = match self.free_sets.pop() {
            Some(set) => set,
            None => VkDescriptorSet(self.lien.transport.id()),
        };
        let texture = Texture {
            width,
            height,
            bytes,
            system,
            image,
            memory,
            view,
            set,
            partage: None,
            recouverte: false,
        };
        let written = self.describe(&texture);
        if let Err(error) = written {
            // Rien à moitié fait : l'image est rendue. Si même cela échoue,
            // l'hôte la garde jusqu'à la fermeture du contexte.
            let _ = self.release(&texture);
            return Err(error);
        }
        Ok(texture)
    }

    /// Alloue au besoin le jeu de descripteurs d'une texture et y écrit sa
    /// vue.
    fn describe(&mut self, texture: &Texture) -> Result<(), Erreur> {
        let device = self.device;
        let set = texture.set;
        if !self.sets.contains(&set) {
            let layouts = [self.texture_layout];
            let info = VkDescriptorSetAllocateInfo {
                descriptor_pool: self.pool,
                descriptor_set_count: 1,
                p_set_layouts: &layouts,
            };
            let mut made = [set];
            self.lien.done(
                "vkAllocateDescriptorSets",
                &|e, f| vk_allocate_descriptor_sets(e, f, device, &info, &[set]),
                |d| vk_allocate_descriptor_sets_reply(d, &mut made),
            )?;
            self.sets.push(set);
        }
        let images = [VkDescriptorImageInfo {
            sampler: VkSampler(0),
            image_view: texture.view,
            image_layout: VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
        }];
        let writes = [VkWriteDescriptorSet {
            dst_set: set,
            dst_binding: 0,
            dst_array_element: 0,
            descriptor_count: 1,
            descriptor_type: VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE,
            p_image_info: &images,
            p_buffer_info: &[],
            p_texel_buffer_view: &[],
        }];
        self.lien.run("vkUpdateDescriptorSets", &|e, f| {
            vk_update_descriptor_sets(e, f, device, 1, &writes, 0, &[])
        })
    }

    /// Détruit une texture, rend ses octets au budget et son jeu de
    /// descripteurs à la réserve.
    fn release(&mut self, texture: &Texture) -> Result<(), Erreur> {
        let shared = texture.partage.map_or(0, |shared| shared.bytes);
        self.used = self
            .used
            .saturating_sub(texture.bytes.saturating_add(shared));
        if texture.system {
            self.system_used = self.system_used.saturating_sub(texture.bytes);
        }
        if self.sets.contains(&texture.set) {
            self.free_sets.push(texture.set);
        }
        self.destroy_texture(texture)
    }

    /// Copie le début du tampon de transfert dans une zone d'une image. Si
    /// `keep`, le reste de l'image garde ce qu'il porte ; sinon l'image est
    /// neuve et son contenu d'avant n'existe pas.
    fn copy(&mut self, image: VkImage, zone: Rect, keep: bool) -> Result<(), Erreur> {
        self.record()?;
        let source = Source {
            buffer: self.staging,
            offset: 0,
            row: 0,
        };
        self.fill_image(image, zone, source, keep)?;
        self.submit()
    }

    /// La copie de [`CarteVulkan::copy`], dans l'enregistrement en cours.
    fn fill_image(
        &mut self,
        image: VkImage,
        zone: Rect,
        source: Source,
        keep: bool,
    ) -> Result<(), Erreur> {
        let commands = self.commands;
        let (x, y) = (zone.x, zone.y);
        let from = if keep {
            (
                VK_ACCESS_SHADER_READ_BIT,
                VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
                VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,
            )
        } else {
            (
                0,
                VK_IMAGE_LAYOUT_UNDEFINED,
                VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
            )
        };
        self.barrier(
            image,
            (from.0, VK_ACCESS_TRANSFER_WRITE_BIT),
            (from.1, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL),
            (from.2, VK_PIPELINE_STAGE_TRANSFER_BIT),
        )?;
        let regions = [VkBufferImageCopy {
            buffer_offset: source.offset,
            buffer_row_length: source.row,
            image_subresource: COLOR_LAYERS,
            image_offset: VkOffset3D { x, y, z: 0 },
            image_extent: VkExtent3D {
                width: zone.w,
                height: zone.h,
                depth: 1,
            },
            ..Default::default()
        }];
        self.lien.run("vkCmdCopyBufferToImage", &|e, f| {
            vk_cmd_copy_buffer_to_image(
                e,
                f,
                commands,
                source.buffer,
                image,
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                1,
                &regions,
            )
        })?;
        self.barrier(
            image,
            (VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT),
            (
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
            ),
            (
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,
            ),
        )
    }

    fn upload_inner(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: Pixels<'_>,
    ) -> Result<(), Erreur> {
        self.stage(pixels)?;
        // Une surface de même taille garde son image.
        let kept = self
            .textures
            .get(&id.raw())
            .filter(|t| (t.width, t.height) == (width, height))
            .map(|t| t.image);
        let whole = Rect::new(0, 0, width, height);
        if let Some(image) = kept {
            // Tout est réécrit ; si la copie échoue, l'image garde ce
            // qu'elle portait.
            return self.copy(image, whole, true);
        }
        let texture = self.texture(id, width, height)?;
        // Une surface n'est connue qu'une fois ses pixels sur la carte : si
        // la copie échoue, l'image neuve est rendue une fois l'hôte remis
        // en ordre, et l'ancienne surface, s'il y en avait une, reste.
        if let Err(error) = self.copy(texture.image, whole, false) {
            self.limbo.push(texture);
            return Err(error);
        }
        // L'ancienne n'est retirée qu'ici, la nouvelle en place : jusque-là
        // l'hôte tient les deux (au plus une surface au-delà du budget, le
        // temps du remplacement).
        if let Some(old) = self.textures.insert(id.raw(), texture)
            && let Err(error) = self.retire(old)
        {
            // La nouvelle est en place : c'est l'ancienne qui n'a pas été
            // recouverte. Même issue qu'un oubli ([`CarteVulkan::sound`]).
            self.device_error(error);
        }
        Ok(())
    }

    /// Donne ou remplace une surface, ses pixels jugés de la bonne longueur.
    fn put(
        &mut self,
        id: SurfaceId,
        (width, height): (u32, u32),
        pixels: Pixels<'_>,
    ) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        let count = u64::from(width).saturating_mul(u64::from(height));
        let bytes = count.saturating_mul(4);
        let sized = width != 0 && height != 0 && width <= self.max_side && height <= self.max_side;
        if !sized || bytes > u64::try_from(self.staging_size).unwrap_or(0) {
            return Err(CarteError::Size);
        }
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        self.ready()?;
        let old = self
            .textures
            .get(&id.raw())
            .map(|t| (t.width, t.height, t.bytes));
        if old.is_none() {
            let apps = self
                .textures
                .keys()
                .filter(|k| **k < SurfaceId::SYSTEM)
                .count();
            opale_rendu::seat(id, apps, self.textures.len())?;
        }
        // Une surface de même taille garde son image ; sinon le budget est
        // jugé avant toute commande, l'ancienne image comptée comme rendue
        // et la réserve du système tenue hors d'atteinte des applications.
        if old.is_none_or(|(w, h, _)| (w, h) != (width, height))
            && bytes > self.room(id, old.map_or(0, |(_, _, held)| held))
        {
            return Err(CarteError::Budget);
        }
        self.lien.start();
        let done = self
            .upload_inner(id, width, height, pixels)
            .map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    /// Remplit toute cette image de noir, dans l'enregistrement en cours.
    fn blacken(&mut self, framebuffer: VkFramebuffer) -> Result<(), Erreur> {
        let whole = Rect::new(0, 0, self.width, self.height);
        let quad = geometrie::quad(whole, self.width, self.height);
        let block = geometrie::push(quad, [0.0; 4], geometrie::colour(0xFF00_0000));
        self.record()?;
        self.open_pass(framebuffer, whole)?;
        self.quad(Encre::Efface, None, &block)?;
        self.close_pass()
    }

    fn wipe_inner(&mut self) -> Result<(), Erreur> {
        // L'inventaire, champ par champ (`inventaire`) : un champ de plus ne se
        // compile pas sans qu'on dise ici s'il porte quelque chose.
        let Self {
            lien,
            width,
            height,
            name,
            hardware,
            instance,
            device,
            queue,
            memory,
            pass_load,
            screen,
            framebuffer,
            relay,
            relay_framebuffer,
            screen_set,
            relay_set,
            layout,
            pipelines,
            texture_layout,
            pool,
            sampler_set,
            staging,
            staging_memory,
            staging_size,
            commands,
            fence,
            textures,
            free_sets,
            sets,
            limbo,
            garbage,
            rendues,
            objects,
            recording,
            pass,
            pending,
            raised,
            broken,
            bound,
            fault,
            max_side,
            budget,
            used,
            reserve,
            system_used,
            outputs,
            current,
            spent,
        } = self;
        // Aucun pixel, leur type en répond.
        sans_pixel(width);
        sans_pixel(height);
        sans_pixel(name);
        sans_pixel(hardware);
        sans_pixel(instance);
        sans_pixel(device);
        sans_pixel(queue);
        sans_pixel(memory);
        sans_pixel(pass_load);
        sans_pixel(layout);
        sans_pixel(pipelines);
        sans_pixel(texture_layout);
        sans_pixel(pool);
        sans_pixel(sampler_set);
        sans_pixel(commands);
        sans_pixel(fence);
        sans_pixel(free_sets);
        sans_pixel(sets);
        sans_pixel(recording);
        sans_pixel(pass);
        sans_pixel(pending);
        sans_pixel(raised);
        sans_pixel(broken);
        sans_pixel(bound);
        sans_pixel(fault);
        sans_pixel(max_side);
        sans_pixel(budget);
        sans_pixel(used);
        sans_pixel(reserve);
        sans_pixel(system_used);
        sans_pixel(current);
        sans_pixel(spent);
        // Recouverts ci-dessous : les commandes, l'échange, les surfaces, et
        // l'écran, le relais et les sorties sous tous leurs noms. `objects` ne
        // tient que ceux-là ; `garbage`, des surfaces jamais remplies.
        recouvert(lien);
        recouvert(staging);
        recouvert(staging_memory);
        recouvert(staging_size);
        recouvert(textures);
        recouvert(limbo);
        recouvert(screen);
        recouvert(screen_set);
        recouvert(framebuffer);
        recouvert(relay);
        recouvert(relay_set);
        recouvert(relay_framebuffer);
        recouvert(outputs);
        recouvert(objects);
        recouvert(garbage);
        recouvert(rendues);
        let (staging_size, relay) = (*staging_size, *relay_framebuffer);
        let screen = *framebuffer;
        // Rien n'est de côté ici : `wipe` ne commence qu'en ordre, travail fini.
        // Pris quand même, l'inventaire ne dépendant de rien d'autre.
        let mut held: Vec<Texture> = core::mem::take(textures)
            .into_values()
            .chain(core::mem::take(limbo))
            .collect();
        let covered: Vec<(VkImage, Rect)> = held
            .iter()
            .map(|t| (t.image, Rect::new(0, 0, t.width, t.height)))
            .collect();
        let shared: Vec<Partage> = held.iter().filter_map(|t| t.partage).collect();
        // Plus personne ne voit les mémoires partagées avant qu'on les efface.
        let taken = held.iter_mut().try_for_each(|t| self.recall(t));
        // Mises de côté d'abord : une copie refusée ne les oublie pas.
        self.limbo = held;
        taken?;
        // L'échange avant tout : c'est de lui que viennent les zéros.
        self.stage(Pixels::Blank(staging_size))?;
        self.record()?;
        for (image, whole) in covered {
            let source = Source {
                buffer: self.staging,
                offset: 0,
                row: 0,
            };
            self.fill_image(image, whole, source, true)?;
        }
        for shared in shared {
            self.zero(shared.buffer, shared.place.bytes())?;
        }
        self.blacken(relay)?;
        self.blacken(screen)?;
        self.blacken_outputs()?;
        // Le travail fini, les surfaces mises de côté sont détruites.
        self.play()?;
        self.covered();
        self.settle()?;
        // Les commandes en dernier : celles-ci passent par le même chemin.
        self.lien.transport.scrub().map_err(|error| {
            self.lien.lost = true;
            Erreur {
                what: "effacement des commandes",
                cause: Cause::Transport(error),
            }
        })
    }
}

/// Les octets nuls qui recouvrent cette surface.
fn blank_size(texture: &Texture) -> usize {
    let count = u64::from(texture.width).saturating_mul(u64::from(texture.height));
    usize::try_from(count.saturating_mul(4)).unwrap_or(usize::MAX)
}

/// Ce qui va au tampon de transfert.
#[derive(Clone, Copy)]
enum Pixels<'a> {
    /// Ces pixels.
    Given(&'a [u32]),
    /// Tant d'octets nuls.
    Blank(usize),
}

/// Octets écrits à la fois dans le tampon de transfert.
const STAGE_BLOCK: usize = 4096;

impl<T: Transport> Carte for CarteVulkan<T> {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn blank(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<(), CarteError> {
        let bytes = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(4);
        let bytes = usize::try_from(bytes).map_err(|_| CarteError::Size)?;
        self.put(id, (width, height), Pixels::Blank(bytes))
    }

    fn wipe(&mut self) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        // Une sortie encore lue ne s'efface pas.
        if self.pass.is_some() || self.recording || !self.outputs_back() {
            return Err(CarteError::Sequence);
        }
        self.ready()?;
        self.lien.start();
        let done = self.wipe_inner().map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    fn upload(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: &[u32],
    ) -> Result<(), CarteError> {
        let count = u64::from(width).saturating_mul(u64::from(height));
        if u64::try_from(pixels.len()).ok() != Some(count) {
            return Err(CarteError::Size);
        }
        self.put(id, (width, height), Pixels::Given(pixels))
    }

    fn update(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        let texture = self
            .textures
            .get(&id.raw())
            .ok_or(CarteError::UnknownSurface)?;
        if rect.is_empty() || !Rect::new(0, 0, texture.width, texture.height).contains(&rect) {
            return Err(CarteError::Bounds);
        }
        let count = u64::from(rect.w).saturating_mul(u64::from(rect.h));
        if u64::try_from(pixels.len()).ok() != Some(count)
            || count.saturating_mul(4) > u64::try_from(self.staging_size).unwrap_or(0)
        {
            return Err(CarteError::Size);
        }
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        let image = texture.image;
        self.ready()?;
        self.lien.start();
        let done = self
            .stage(Pixels::Given(pixels))
            .and_then(|()| self.copy(image, rect, true))
            .map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    fn forget(&mut self, id: SurfaceId) {
        let Some(texture) = self.textures.remove(&id.raw()) else {
            return;
        };
        // Perdue, la carte ne reçoit plus rien : le contexte sera détruit.
        if self.lien.lost {
            return;
        }
        self.lien.start();
        if let Err(error) = self.retire(texture) {
            self.device_error(error);
        }
        self.rest();
    }

    fn surface(&self, id: SurfaceId) -> Option<(u32, u32)> {
        self.textures.get(&id.raw()).map(|t| (t.width, t.height))
    }

    fn share(&mut self, id: SurfaceId) -> Result<Partagee, CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        let known = self.textures.get(&id.raw()).filter(|t| !t.system);
        let texture = known.ok_or(CarteError::UnknownSurface)?;
        if self.pass.is_some() || texture.partage.is_some() {
            return Err(CarteError::Sequence);
        }
        let place = Partagee::of(texture.width, texture.height).ok_or(CarteError::Size)?;
        if place.bytes() > self.room(id, 0) {
            return Err(CarteError::Budget);
        }
        self.ready()?;
        // Remise en ordre, elle n'enregistre plus rien : c'est donc une image.
        if self.recording {
            return Err(CarteError::Sequence);
        }
        self.lien.start();
        let done = self.open_share(id, place);
        let done = done.map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    fn unshare(&mut self, id: SurfaceId) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        let texture = self.textures.get(&id.raw());
        if texture.is_none_or(|t| t.partage.is_none()) {
            return Err(CarteError::UnknownSurface);
        }
        self.ready()?;
        if self.recording {
            return Err(CarteError::Sequence);
        }
        self.lien.start();
        let done = self.close_share(id).map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    fn absorb(&mut self, zones: &[Abime], alone: bool) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        for abime in zones {
            let texture = self.textures.get(&abime.surface.raw());
            let shared = texture.filter(|t| t.partage.is_some());
            abime.judge(shared.map(|t| (t.width, t.height)))?;
        }
        if zones.is_empty() {
            return Ok(());
        }
        self.ready()?;
        if self.recording {
            return Err(CarteError::Sequence);
        }
        // L'échéance court jusqu'à la barrière de l'image qui suit.
        self.lien.start();
        let taken = self
            .record()
            .and_then(|()| zones.iter().try_for_each(|abime| self.take(abime)))
            .and_then(|()| if alone { self.submit() } else { Ok(()) })
            .map_err(|e| self.device_error(e));
        self.rest();
        taken
    }

    fn begin(&mut self, clip: Rect, clear: u32) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        if clip.is_empty() || !Rect::new(0, 0, self.width, self.height).contains(&clip) {
            return Err(CarteError::Bounds);
        }
        // Une sortie que l'écran lit encore ne se réécrit pas : l'image
        // attend, sans rien commencer.
        if !self.output_ready() {
            return Err(CarteError::Sequence);
        }
        self.ready()?;
        // Avant la première commande : une image arrêtée en route laisse la
        // zone à refaire sur toutes les sorties.
        self.late(clip);
        // L'échéance de l'image court de sa première passe à la barrière
        // levée (`present`).
        self.lien.start();
        let framebuffer = self.framebuffer;
        // Le fond d'une passe est opaque, quoi que dise la scène.
        let block = geometrie::push(
            geometrie::quad(clip, self.width, self.height),
            [0.0; 4],
            geometrie::colour(clear | 0xFF00_0000),
        );
        let begun = self.record().and_then(|()| {
            self.open_pass(framebuffer, clip)?;
            self.quad(Encre::Efface, None, &block)
        });
        begun.map_err(|e| self.device_error(e))
    }

    fn draw(&mut self, tirage: &Tirage) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        let Some(clip) = self.pass else {
            return Err(CarteError::Sequence);
        };
        if self.broken {
            return Err(CarteError::Device);
        }
        let (encre, set, block) = match *tirage {
            Tirage::Aplat { dst, color } => {
                self.inside(&dst)?;
                (
                    Encre::Aplat,
                    None,
                    geometrie::push(
                        geometrie::quad(dst, self.width, self.height),
                        [0.0; 4],
                        geometrie::colour(color),
                    ),
                )
            }
            Tirage::Couche {
                dst,
                surface,
                x,
                y,
                opacity,
                opaque,
            } => {
                self.inside(&dst)?;
                let texture = self
                    .textures
                    .get(&surface.raw())
                    .ok_or(CarteError::UnknownSurface)?;
                let fits = |from: u32, size: u32, limit: u32| {
                    from.checked_add(size).is_some_and(|end| end <= limit)
                };
                if !fits(x, dst.w, texture.width) || !fits(y, dst.h, texture.height) {
                    return Err(CarteError::Bounds);
                }
                let uv = geometrie::texels(x, y, dst.w, dst.h, texture.width, texture.height);
                let alpha = [f32::from(opacity) / 255.0, 0.0, 0.0, 0.0];
                (
                    if opaque { Encre::Opaque } else { Encre::Couche },
                    Some(texture.set),
                    geometrie::push(geometrie::quad(dst, self.width, self.height), uv, alpha),
                )
            }
            Tirage::Ombre {
                dst,
                porteur,
                portee,
                force,
            } => {
                self.inside(&dst)?;
                (
                    Encre::Ombre,
                    None,
                    geometrie::push(
                        geometrie::quad(dst, self.width, self.height),
                        geometrie::since(dst, porteur),
                        geometrie::shadow(porteur, portee, force),
                    ),
                )
            }
            Tirage::Flou { dst, pas } => {
                self.inside(&dst)?;
                return self.blur(clip, dst, pas).map_err(|e| self.device_error(e));
            }
        };
        self.quad(encre, set, &block)
            .map_err(|e| self.device_error(e))
    }

    fn end(&mut self) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.pass.is_none() {
            return Err(CarteError::Sequence);
        }
        if self.broken {
            return Err(CarteError::Device);
        }
        self.close_pass().map_err(|e| self.device_error(e))
    }

    fn present(&mut self) -> Result<(), CarteError> {
        if self.lien.lost {
            return Err(CarteError::Lost);
        }
        if self.pass.is_some() || !self.recording {
            return Err(CarteError::Sequence);
        }
        if self.broken {
            return Err(CarteError::Device);
        }
        let done = self
            .fill_next()
            .and_then(|next| {
                self.submit()?;
                self.filled(next);
                Ok(())
            })
            .map_err(|e| self.device_error(e));
        self.rest();
        done
    }

    fn abandon(&mut self) {
        if self.lien.lost {
            return;
        }
        // La remise en ordre a son échéance à elle : une image abandonnée
        // tard ne lui laisse pas qu'un reste.
        self.lien.stop();
        self.lien.start();
        let tidied = self.tidy();
        self.rest();
        match tidied {
            Ok(()) => self.broken = false,
            Err(error) => {
                self.broken = true;
                if error.cause != Cause::Lost {
                    self.fault = Some(error);
                }
            }
        }
    }
}
