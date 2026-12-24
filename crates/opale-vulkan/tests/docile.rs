//! La carte Vulkan face à un hôte d'essai docile : il répond ce qu'un hôte
//! Venus répondrait (réponses de référence d'`opale-vk`, identifiants
//! redits), garde chaque commande, et juge leur ordre comme Vulkan le
//! demande (enregistrement, passe, soumission, barrière). Ce que la carte
//! **dessine** se juge sur une vraie carte, par le banc ; ici, ce qu'elle
//! **demande**.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use opale_rendu::{Carte, CarteError, RenduError, Tirage, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};
use opale_venus::ring::Shared;
use opale_vk::*;
use opale_vulkan::{CarteVulkan, Cause, Transport, TransportError};

const REPLIES: &str = include_str!("../../opale-vk/tests/reference/reponses.txt");

/// Une réponse de référence d'`opale-vk`.
fn reference(name: &str) -> Vec<u8> {
    let line = REPLIES
        .lines()
        .find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix(' ')))
        .unwrap();
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        .collect()
}

/// La valeur la plus récente attachée à cette clé.
fn pair(pairs: &[(u64, u64)], key: u64) -> Option<u64> {
    pairs.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}

struct Memory(Vec<u8>);

impl Shared for Memory {
    fn load(&self, _: usize) -> Option<u32> {
        None
    }
    fn store(&mut self, _: usize, _: u32) -> Option<()> {
        None
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        self.0
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        out.copy_from_slice(self.0.get(offset..offset.checked_add(out.len())?)?);
        Some(())
    }
}

/// L'hôte docile.
struct Docile {
    /// Chaque commande reçue.
    log: Vec<Vec<u8>>,
    next: u64,
    /// Le transport échoue (délai dépassé, rien n'est exécuté) à l'appel de
    /// ce rang, compté depuis l'armement.
    fail_at: Option<u32>,
    /// Le transport échoue à tous les appels.
    down: bool,
    /// Ce que l'hôte annonce pour la mémoire d'une image.
    image_bytes: u64,
    /// Ce que l'hôte annonce comme plus grand côté d'image.
    max_side: u32,
    // L'état que Vulkan impose.
    recording: bool,
    executable: bool,
    in_pass: bool,
    signaled: bool,
    /// La vue d'image de chaque tampon d'image, et celle de chaque jeu de
    /// descripteurs.
    attachments: Vec<(u64, u64)>,
    sampled: Vec<(u64, u64)>,
    views: Vec<u64>,
    /// Le tampon d'image de la passe ouverte, et le jeu de texture lié
    /// depuis le dernier changement de pipeline.
    target: u64,
    bound: Option<u64>,
    /// Les tampons d'image des passes ouvertes, dans l'ordre, et leurs
    /// zones de rendu (x, y, largeur, hauteur).
    targets: Vec<u64>,
    areas: Vec<[u32; 4]>,
    /// L'image de chaque vue, et les images écrites par une passe que nulle
    /// barrière n'a encore rendues lisibles.
    images: Vec<(u64, u64)>,
    unsettled: Vec<u64>,
}

impl Docile {
    fn new() -> Self {
        Self {
            log: Vec::new(),
            next: 100,
            fail_at: None,
            down: false,
            image_bytes: 4096,
            max_side: 16384,
            recording: false,
            executable: false,
            in_pass: false,
            signaled: false,
            attachments: Vec::new(),
            sampled: Vec::new(),
            views: Vec::new(),
            target: 0,
            bound: None,
            targets: Vec::new(),
            areas: Vec::new(),
            images: Vec::new(),
            unsettled: Vec::new(),
        }
    }

    /// Les commandes de ce type reçues depuis ce rang du journal.
    fn of(&self, kind: i32, since: usize) -> Vec<&[u8]> {
        self.log[since..]
            .iter()
            .filter(|c| word(c, 0) == kind.cast_unsigned())
            .map(Vec::as_slice)
            .collect()
    }

    fn fails(&mut self) -> Result<(), TransportError> {
        if self.down {
            return Err(TransportError::Timeout);
        }
        match &mut self.fail_at {
            Some(0) => {
                self.fail_at = None;
                Err(TransportError::Timeout)
            }
            Some(rank) => {
                *rank -= 1;
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// Reçoit une commande : juge l'ordre, puis rend la réponse.
    #[allow(non_upper_case_globals, clippy::too_many_lines)]
    fn receive(&mut self, command: &[u8]) -> Vec<u8> {
        assert!(command.len() >= 8 && command.len().is_multiple_of(4));
        self.log.push(command.to_vec());
        let kind = word(command, 0).cast_signed();
        let tail = |n: usize| command[command.len() - n..].to_vec();
        let result = |ret: i32| words(&[kind.cast_unsigned(), ret.cast_unsigned()]);
        let wide = |at: usize| u64::from_le_bytes(command[at..at + 8].try_into().unwrap());
        let created = || {
            let mut reply = words(&[kind.cast_unsigned(), 0, 1, 0]);
            reply.extend(tail(8));
            reply
        };
        let listed = || {
            let mut reply = words(&[kind.cast_unsigned(), 0, 1, 0]);
            reply.extend(tail(8));
            reply
        };
        match kind {
            VK_COMMAND_TYPE_vkEnumerateInstanceVersion_EXT => {
                reference("vkEnumerateInstanceVersion")
            }
            VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT => {
                if word(command, 7) == 0 {
                    reference("vkEnumeratePhysicalDevices.compte")
                } else {
                    let mut reply = words(&[kind.cast_unsigned(), 0, 1, 0, 2, 2, 0]);
                    reply.extend(tail(16));
                    reply
                }
            }
            VK_COMMAND_TYPE_vkGetPhysicalDeviceProperties_EXT => {
                let mut reply = reference("vkGetPhysicalDeviceProperties");
                // maxImageDimension2D : le premier 16384 de la réponse.
                let at = (0..reply.len() / 4)
                    .find(|i| word(&reply, *i) == 16384)
                    .unwrap();
                reply[at * 4..at * 4 + 4].copy_from_slice(&self.max_side.to_le_bytes());
                reply
            }
            VK_COMMAND_TYPE_vkGetPhysicalDeviceQueueFamilyProperties_EXT => {
                if word(command, 7) == 0 {
                    reference("vkGetPhysicalDeviceQueueFamilyProperties.compte")
                } else {
                    reference("vkGetPhysicalDeviceQueueFamilyProperties")
                }
            }
            VK_COMMAND_TYPE_vkGetPhysicalDeviceMemoryProperties_EXT => {
                reference("vkGetPhysicalDeviceMemoryProperties")
            }
            VK_COMMAND_TYPE_vkGetDeviceQueue2_EXT => {
                let mut reply = words(&[kind.cast_unsigned(), 1, 0]);
                reply.extend(tail(8));
                reply
            }
            VK_COMMAND_TYPE_vkGetImageMemoryRequirements_EXT => {
                let mut reply = words(&[kind.cast_unsigned(), 1, 0]);
                reply.extend(self.image_bytes.to_le_bytes());
                reply.extend(4096u64.to_le_bytes());
                reply.extend(words(&[1]));
                reply
            }
            VK_COMMAND_TYPE_vkGetBufferMemoryRequirements_EXT => {
                // La taille demandée à la création du tampon, arrondie.
                let create = self
                    .of(VK_COMMAND_TYPE_vkCreateBuffer_EXT, 0)
                    .last()
                    .map(|c| u64::from_le_bytes(c[40..48].try_into().unwrap()))
                    .unwrap();
                let mut reply = words(&[kind.cast_unsigned(), 1, 0]);
                reply.extend(create.next_multiple_of(4096).to_le_bytes());
                reply.extend(4096u64.to_le_bytes());
                reply.extend(words(&[1]));
                reply
            }
            VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT
            | VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT
            | VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT => listed(),
            VK_COMMAND_TYPE_vkCreateInstance_EXT
            | VK_COMMAND_TYPE_vkCreateDevice_EXT
            | VK_COMMAND_TYPE_vkCreateImage_EXT
            | VK_COMMAND_TYPE_vkAllocateMemory_EXT
            | VK_COMMAND_TYPE_vkCreateRenderPass_EXT
            | VK_COMMAND_TYPE_vkCreateSampler_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT
            | VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT
            | VK_COMMAND_TYPE_vkCreateShaderModule_EXT
            | VK_COMMAND_TYPE_vkCreateBuffer_EXT
            | VK_COMMAND_TYPE_vkCreateCommandPool_EXT
            | VK_COMMAND_TYPE_vkCreateFence_EXT => created(),
            VK_COMMAND_TYPE_vkBindImageMemory_EXT | VK_COMMAND_TYPE_vkBindBufferMemory_EXT => {
                result(0)
            }
            VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT => {
                assert!(
                    !self.recording,
                    "vkBeginCommandBuffer pendant un enregistrement"
                );
                assert!(
                    !self.signaled,
                    "vkBeginCommandBuffer avant la fin du travail soumis"
                );
                self.recording = true;
                self.executable = false;
                result(0)
            }
            VK_COMMAND_TYPE_vkEndCommandBuffer_EXT => {
                assert!(self.recording, "vkEndCommandBuffer sans enregistrement");
                assert!(!self.in_pass, "vkEndCommandBuffer dans une passe");
                self.recording = false;
                self.executable = true;
                result(0)
            }
            VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT => {
                assert!(
                    self.recording && !self.in_pass,
                    "vkCmdBeginRenderPass mal placé"
                );
                self.in_pass = true;
                self.target = wide(44);
                assert!(
                    self.attachments.iter().any(|(fb, _)| *fb == self.target),
                    "passe sur un tampon d'image inconnu"
                );
                self.targets.push(self.target);
                self.areas.push([13, 14, 15, 16].map(|i| word(command, i)));
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdBindPipeline_EXT => {
                assert!(self.in_pass, "pipeline lié hors d'une passe");
                self.bound = None;
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdBindDescriptorSets_EXT => {
                assert!(self.in_pass, "descripteurs liés hors d'une passe");
                // Le premier jeu : celui de la texture.
                self.bound = Some(wide(44));
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdDraw_EXT => {
                assert!(self.in_pass, "tirage hors d'une passe");
                // Vulkan interdit de lire l'image qu'on est en train d'écrire.
                if let Some(set) = self.bound {
                    let read = pair(&self.sampled, set).expect("jeu de descripteurs jamais écrit");
                    let written = pair(&self.attachments, self.target).unwrap();
                    assert_ne!(read, written, "tirage qui lit l'image qu'il écrit");
                    // Ni une image qu'une passe a écrite sans qu'une barrière
                    // l'ait rendue lisible.
                    if let Some(image) = pair(&self.images, read) {
                        assert!(
                            !self.unsettled.contains(&image),
                            "tirage qui lit une image écrite sans barrière"
                        );
                    }
                }
                Vec::new()
            }
            VK_COMMAND_TYPE_vkUpdateDescriptorSets_EXT => {
                // Une image échantillonnée (type 2) : sa vue doit exister.
                if word(command, 15) == 2 {
                    let (set, view) = (wide(40), wide(80));
                    assert!(self.views.contains(&view), "descripteur d'une vue inconnue");
                    self.sampled.push((set, view));
                }
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCreateImageView_EXT => {
                self.views.push(wide(command.len() - 8));
                self.images.push((wide(command.len() - 8), wide(40)));
                created()
            }
            VK_COMMAND_TYPE_vkCreateFramebuffer_EXT => {
                let view = wide(60);
                assert!(
                    self.views.contains(&view),
                    "tampon d'image sur une vue inconnue"
                );
                self.attachments.push((wide(command.len() - 8), view));
                created()
            }
            VK_COMMAND_TYPE_vkCmdEndRenderPass_EXT => {
                assert!(self.in_pass, "vkCmdEndRenderPass sans passe");
                self.in_pass = false;
                // Ce que la passe a écrit n'est pas encore lisible.
                let written = pair(&self.attachments, self.target).unwrap();
                self.unsettled.push(pair(&self.images, written).unwrap());
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdPushConstants_EXT => {
                assert!(self.in_pass, "constantes poussées hors d'une passe");
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT => {
                assert!(self.recording && !self.in_pass, "barrière mal placée");
                // Écriture de cible de couleur (0x100) rendue lisible aux
                // nuanceurs (0x20).
                if word(command, 19) & 0x100 != 0 && word(command, 20) & 0x20 != 0 {
                    let image = wide(100);
                    self.unsettled.retain(|i| *i != image);
                }
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT
            | VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT => {
                assert!(self.recording && !self.in_pass, "copie mal placée");
                Vec::new()
            }
            VK_COMMAND_TYPE_vkQueueSubmit_EXT => {
                assert!(self.executable, "vkQueueSubmit d'un tampon non fini");
                assert!(!self.signaled, "vkQueueSubmit avec une barrière déjà levée");
                self.executable = false;
                self.signaled = true;
                result(0)
            }
            VK_COMMAND_TYPE_vkGetFenceStatus_EXT => result(if self.signaled {
                VK_SUCCESS
            } else {
                VK_NOT_READY
            }),
            VK_COMMAND_TYPE_vkResetFences_EXT => {
                self.signaled = false;
                result(0)
            }
            // Destructions et mises à jour : rien à répondre.
            _ => Vec::new(),
        }
    }
}

impl Transport for Docile {
    type Memory = Memory;
    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
    fn run(&mut self, command: &[u8]) -> Result<(), TransportError> {
        self.fails()?;
        let reply = self.receive(command);
        assert!(reply.is_empty(), "commande à réponse passée sans réponse");
        Ok(())
    }
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        self.fails()?;
        assert_eq!(
            word(command, 1),
            1,
            "commande à réponse sans le bit de réponse"
        );
        let answer = self.receive(command);
        assert!(
            !answer.is_empty(),
            "commande {} sans réponse connue",
            word(command, 0)
        );
        reply[..answer.len()].copy_from_slice(&answer);
        Ok(())
    }
    fn map(&mut self, _: u64, size: u64) -> Result<Memory, TransportError> {
        self.fails()?;
        Ok(Memory(vec![0; usize::try_from(size).unwrap()]))
    }
    fn wait(&mut self, _: u32) {}
}

const STAGING: usize = 64 * 1024;
const BUDGET: u64 = 16 << 20;

fn open(host: &mut Docile) -> CarteVulkan<&mut Docile> {
    CarteVulkan::new(host, 32, 32, STAGING, BUDGET).unwrap()
}

fn layer(id: u32, rect: Rect, content: Content, system: bool) -> Layer {
    Layer {
        id: LayerId(id),
        rect,
        content,
        opacity: 255,
        system,
        material: Material::None,
    }
}

/// Une scène : un aplat d'application, une surface d'application, une
/// surface du système.
fn scene() -> Scene {
    let mut scene = Scene::new(32, 32, 0xFF10_2030);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, 20, 20),
            Content::Fill(0x8040_0000),
            false,
        ))
        .unwrap();
    scene
        .push(layer(
            2,
            Rect::new(4, 4, 8, 8),
            Content::Surface(SurfaceId(1)),
            false,
        ))
        .unwrap();
    scene
        .push(layer(
            3,
            Rect::new(16, 16, 8, 8),
            Content::Surface(SurfaceId(2)),
            true,
        ))
        .unwrap();
    scene
}

/// Les mots (activation, masque) de l'état de mélange d'un pipeline : la
/// suite « ONE, ONE_MINUS_SRC_ALPHA, ADD, ONE, ONE_MINUS_SRC_ALPHA, ADD »
/// n'apparaît qu'une fois dans sa création.
fn blend_of(pipeline: &[u8]) -> (u32, u32) {
    let all: Vec<u32> = (0..pipeline.len() / 4).map(|i| word(pipeline, i)).collect();
    let at: Vec<usize> = (1..all.len() - 7)
        .filter(|i| all[*i..*i + 6] == [1, 7, 0, 1, 7, 0])
        .collect();
    assert_eq!(at.len(), 1);
    (all[at[0] - 1], all[at[0] + 6])
}

#[test]
fn the_card_opens_and_plays_a_frame_in_a_valid_order() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
        .unwrap();
    carte
        .upload(SurfaceId(2), 8, 8, &[0xFF00_00FF; 64])
        .unwrap();
    let mut scene = scene();
    let stats = render(&mut carte, &scene.frame()).unwrap();
    scene.done();
    assert_eq!((stats.passes, stats.draws, stats.skipped), (1, 3, 0));
    let pixels = carte.pixels().unwrap();
    assert_eq!(pixels.len(), 32 * 32);
    carte.close().unwrap();
    assert!(!host.recording && !host.in_pass && !host.signaled);
    // Trois passes (celles qui effacent l'écran et le relais du flou à
    // l'ouverture, celle de l'image), quatre tirages : le fond, puis les
    // trois couches.
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT, 0).len(),
        3
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len(), 4);
    // Tout ce qui a été créé est détruit.
    for (made, destroyed) in [
        (
            VK_COMMAND_TYPE_vkCreateImage_EXT,
            VK_COMMAND_TYPE_vkDestroyImage_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkAllocateMemory_EXT,
            VK_COMMAND_TYPE_vkFreeMemory_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateImageView_EXT,
            VK_COMMAND_TYPE_vkDestroyImageView_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT,
            VK_COMMAND_TYPE_vkDestroyPipeline_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateShaderModule_EXT,
            VK_COMMAND_TYPE_vkDestroyShaderModule_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateDevice_EXT,
            VK_COMMAND_TYPE_vkDestroyDevice_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateInstance_EXT,
            VK_COMMAND_TYPE_vkDestroyInstance_EXT,
        ),
    ] {
        assert_eq!(
            host.of(made, 0).len(),
            host.of(destroyed, 0).len(),
            "{made}"
        );
    }
}

#[test]
fn a_system_layer_is_drawn_without_blending_and_keeps_the_screen_opaque() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0x8000_8000; 64])
        .unwrap();
    carte
        .upload(SurfaceId(2), 8, 8, &[0x4000_0040; 64])
        .unwrap();
    let scene = scene();
    render(&mut carte, &scene.frame()).unwrap();
    drop(carte);
    // Le pipeline lié pour chaque tirage, dans l'ordre : fond, aplat,
    // couche d'application, couche du système.
    let bound: Vec<u64> = host
        .of(VK_COMMAND_TYPE_vkCmdBindPipeline_EXT, 0)
        .iter()
        .map(|c| u64::from_le_bytes(c[c.len() - 8..].try_into().unwrap()))
        .collect();
    assert_eq!(bound.len(), 4);
    let blend: Vec<(u32, u32)> = bound
        .iter()
        .map(|handle| {
            let pipelines = host.of(VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT, 0);
            let made: Vec<&&[u8]> = pipelines
                .iter()
                .filter(|c| u64::from_le_bytes(c[c.len() - 8..].try_into().unwrap()) == *handle)
                .collect();
            assert_eq!(made.len(), 1);
            blend_of(made[0])
        })
        .collect();
    // (mélange, masque d'écriture) : le fond remplace tout ; l'aplat et la
    // couche d'application se mélangent ; la couche du système écrit ses
    // couleurs sans mélange et ne touche pas à l'alpha de l'écran.
    assert_eq!(blend, [(0, 0xF), (1, 0xF), (1, 0xF), (0, 0x7)]);
}

#[test]
fn updating_a_zone_copies_only_that_zone_and_keeps_the_image() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
        .unwrap();
    assert_eq!(
        carte.update(SurfaceId(9), Rect::new(0, 0, 1, 1), &[0]),
        Err(CarteError::UnknownSurface)
    );
    assert_eq!(
        carte.update(SurfaceId(1), Rect::new(6, 0, 3, 1), &[0; 3]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(SurfaceId(1), Rect::new(-1, 0, 2, 1), &[0; 2]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(SurfaceId(1), Rect::new(0, 0, 0, 1), &[]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(SurfaceId(1), Rect::new(2, 3, 4, 2), &[0; 7]),
        Err(CarteError::Size)
    );
    let since = carte.transport().log.len();
    carte
        .update(SurfaceId(1), Rect::new(2, 3, 4, 2), &[0xFFFF_FFFF; 8])
        .unwrap();
    drop(carte);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).is_empty());
    let copies = host.of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since);
    assert_eq!(copies.len(), 1);
    // La région finit par le décalage (2, 3, 0) et l'étendue (4, 2, 1).
    let copy = copies[0];
    let end: Vec<u32> = (copy.len() / 4 - 6..copy.len() / 4)
        .map(|i| word(copy, i))
        .collect();
    assert_eq!(end, [2, 3, 0, 4, 2, 1]);
    // L'image garde ce qu'elle porte : la première barrière part de la
    // disposition de lecture (5), pas de « indéfinie » (0) qui jetterait tout.
    let barriers = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, since);
    assert_eq!(barriers.len(), 2);
    assert_eq!(layouts(barriers[0]), (5, 7));
    assert_eq!(layouts(barriers[1]), (7, 5));
}

#[test]
fn a_frame_that_fails_anywhere_is_abandoned_and_the_next_one_is_valid() {
    // Combien d'appels au transport coûte une image ?
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
        .unwrap();
    carte
        .upload(SurfaceId(2), 8, 8, &[0xFF00_00FF; 64])
        .unwrap();
    let scene = scene();
    render(&mut carte, &scene.frame()).unwrap();
    drop(carte);
    let draws = host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len();
    let mut failed = 0;
    for rank in 0..64 {
        // L'hôte juge l'ordre ; l'échec tombe au rang voulu de l'image.
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte
            .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
            .unwrap();
        carte
            .upload(SurfaceId(2), 8, 8, &[0xFF00_00FF; 64])
            .unwrap();
        arm(&mut carte, rank);
        let first = render(&mut carte, &scene.frame());
        if first.is_err() {
            failed += 1;
            assert_eq!(
                first,
                Err(RenduError::Carte(CarteError::Device)),
                "rang {rank}"
            );
            assert!(carte.fault().is_some());
        }
        // L'image suivante, la même (la scène n'a rien oublié), passe, et
        // l'hôte n'a vu aucune commande hors de son moment (il paniquerait).
        disarm(&mut carte);
        render(&mut carte, &scene.frame()).unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .pixels()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .close()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        assert!(
            !host.recording && !host.in_pass && !host.signaled,
            "rang {rank}"
        );
        assert!(host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len() >= draws);
    }
    // L'image coûte bien plus d'une dizaine d'appels, et chacun a échoué une
    // fois.
    assert!((12..64).contains(&failed), "{failed} rangs d'échec");
}

fn arm(carte: &mut CarteVulkan<&mut Docile>, rank: u32) {
    carte.transport().fail_at = Some(rank);
}

fn disarm(carte: &mut CarteVulkan<&mut Docile>) {
    carte.transport().fail_at = None;
}

#[test]
fn a_transport_that_stays_down_never_leaves_the_card_out_of_order() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
        .unwrap();
    let scene = scene();
    for rank in [3, 9, 15] {
        arm(&mut carte, rank);
        let _ = render(&mut carte, &scene.frame());
        carte.transport().down = true;
        // L'abandon lui-même échoue : la carte le sait et ne commence rien
        // tant qu'elle n'a pas pu se remettre en ordre.
        assert!(render(&mut carte, &scene.frame()).is_err());
        assert_eq!(
            carte.upload(SurfaceId(3), 4, 4, &[0; 16]),
            Err(CarteError::Device)
        );
        assert!(carte.pixels().is_err());
        carte.transport().down = false;
        disarm(&mut carte);
        // Le transport revenu, elle s'y remet d'elle-même.
        render(&mut carte, &scene.frame()).unwrap();
        carte.pixels().unwrap();
    }
}

#[test]
fn an_upload_that_fails_leaves_no_surface_with_unknown_pixels() {
    for rank in 0..24 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        arm(&mut carte, rank);
        let outcome = carte.upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64]);
        disarm(&mut carte);
        if outcome.is_err() {
            // Pas de surface à moitié faite : la carte ne la connaît pas, et
            // une couche du système qui la montrerait serait noire.
            assert_eq!(carte.surface(SurfaceId(1)), None, "rang {rank}");
        }
        carte
            .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
            .unwrap();
        assert_eq!(carte.surface(SurfaceId(1)), Some((8, 8)));
        carte.close().unwrap();
        // L'image restée sans pixels a été rendue, sa mémoire aussi.
        for (made, destroyed) in [
            (
                VK_COMMAND_TYPE_vkCreateImage_EXT,
                VK_COMMAND_TYPE_vkDestroyImage_EXT,
            ),
            (
                VK_COMMAND_TYPE_vkAllocateMemory_EXT,
                VK_COMMAND_TYPE_vkFreeMemory_EXT,
            ),
            (
                VK_COMMAND_TYPE_vkCreateImageView_EXT,
                VK_COMMAND_TYPE_vkDestroyImageView_EXT,
            ),
        ] {
            assert_eq!(
                host.of(made, 0).len(),
                host.of(destroyed, 0).len(),
                "rang {rank}"
            );
        }
    }
}

#[test]
fn the_memory_budget_is_judged_before_anything_is_created() {
    // L'écran (32 × 32 × 4), son relais pour le flou (autant) et le tampon
    // de transfert ne tiennent pas.
    let mut host = Docile::new();
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, 2 * 4096 + 64 * 1024 - 1)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    assert!(host.log.is_empty(), "refusé avant toute commande");

    // Juste assez pour l'écran, son relais, le tampon et une surface de
    // 4096 octets.
    let mut host = Docile::new();
    let budget = 2 * 4096 + 64 * 1024 + 4096;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    assert_eq!(carte.used(), 2 * 4096 + 64 * 1024);
    carte.upload(SurfaceId(1), 8, 8, &[0; 64]).unwrap();
    assert_eq!(carte.used(), budget);
    drop(carte);
    let images = host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, 0).len();
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    carte.upload(SurfaceId(1), 8, 8, &[0; 64]).unwrap();
    // Une seconde surface ne tient plus : refusée avant toute création.
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(SurfaceId(2), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.transport().log.len(), since);
    // Remplacer une surface rend d'abord ce qu'elle tenait ; l'oublier aussi.
    carte.upload(SurfaceId(1), 4, 4, &[0; 16]).unwrap();
    carte.forget(SurfaceId(1));
    assert_eq!(carte.used(), 2 * 4096 + 64 * 1024);
    carte.upload(SurfaceId(2), 8, 8, &[0; 64]).unwrap();
    let _ = images;
}

#[test]
fn a_host_that_announces_a_huge_image_is_refused_and_the_image_destroyed() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    // 64 pixels, et l'hôte demande 1 Gio : hors budget.
    carte.transport().image_bytes = 1 << 30;
    let used = carte.used();
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(SurfaceId(1), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert_eq!((carte.used(), carte.surface(SurfaceId(1))), (used, None));
    drop(carte);
    assert!(
        host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, since)
            .is_empty()
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since).len(), 1);
    // À l'ouverture : l'écran lui-même.
    let mut host = Docile::new();
    host.image_bytes = 1 << 30;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    assert!(host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, 0).is_empty());
}

#[test]
fn the_largest_side_is_the_smaller_of_ours_and_the_card_s() {
    let mut host = Docile::new();
    host.max_side = 16;
    let fault = CarteVulkan::new(&mut host, 32, 16, STAGING, BUDGET)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Unsupported);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, 0).is_empty());
    let mut host = Docile::new();
    host.max_side = 32;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET).unwrap();
    assert_eq!(carte.max_side(), 32);
    assert_eq!(
        carte.upload(SurfaceId(1), 33, 1, &[0; 33]),
        Err(CarteError::Size)
    );
    carte.upload(SurfaceId(1), 32, 1, &[0; 32]).unwrap();
    // Une carte qui annonce plus que la borne d'Opale : la borne d'Opale.
    let mut host = Docile::new();
    host.max_side = 1 << 20;
    let carte = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET).unwrap();
    assert_eq!(carte.max_side(), opale_rendu::MAX_SIDE);
}

#[test]
fn draws_out_of_their_moment_are_refused_without_a_command() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(SurfaceId(1), 8, 8, &[0; 64]).unwrap();
    let since = carte.transport().log.len();
    let aplat = Tirage::Aplat {
        dst: Rect::new(0, 0, 4, 4),
        color: 0xFF00_0000,
    };
    assert_eq!(carte.draw(&aplat), Err(CarteError::Sequence));
    assert_eq!(carte.end(), Err(CarteError::Sequence));
    assert_eq!(carte.present(), Err(CarteError::Sequence));
    assert_eq!(
        carte.begin(Rect::new(0, 0, 33, 1), 0),
        Err(CarteError::Bounds)
    );
    assert_eq!(carte.transport().log.len(), since);
    carte.begin(Rect::new(0, 0, 8, 8), 0).unwrap();
    assert_eq!(
        carte.begin(Rect::new(0, 0, 8, 8), 0),
        Err(CarteError::Sequence)
    );
    assert_eq!(
        carte.upload(SurfaceId(2), 1, 1, &[0]),
        Err(CarteError::Sequence)
    );
    assert_eq!(
        carte.update(SurfaceId(1), Rect::new(0, 0, 1, 1), &[0]),
        Err(CarteError::Sequence)
    );
    let out = Tirage::Aplat {
        dst: Rect::new(4, 4, 8, 8),
        color: 0,
    };
    assert_eq!(carte.draw(&out), Err(CarteError::Bounds));
    let beyond = Tirage::Couche {
        dst: Rect::new(0, 0, 8, 8),
        surface: SurfaceId(1),
        x: 1,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    assert_eq!(carte.draw(&beyond), Err(CarteError::Bounds));
    carte.end().unwrap();
    carte.present().unwrap();
}

/// (ancienne, nouvelle) disposition d'une barrière d'image.
fn layouts(barrier: &[u8]) -> (u32, u32) {
    let all: Vec<u32> = (0..barrier.len() / 4).map(|i| word(barrier, i)).collect();
    // … oldLayout, newLayout, deux familles ignorées, l'image.
    let at = all.iter().rposition(|w| *w == u32::MAX).unwrap();
    (all[at - 3], all[at - 2])
}

#[test]
fn a_surface_given_again_at_the_same_size_keeps_its_image() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(SurfaceId(1), 8, 8, &[1; 64]).unwrap();
    let (since, used) = (carte.transport().log.len(), carte.used());
    carte.upload(SurfaceId(1), 8, 8, &[2; 64]).unwrap();
    assert_eq!(carte.used(), used);
    drop(carte);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).is_empty());
    assert!(
        host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since)
            .is_empty()
    );
    // L'image n'est pas jetée avant la copie : si celle-ci échoue, la
    // surface montre encore ses anciens pixels, pas n'importe quoi.
    let barriers = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, since);
    assert_eq!(layouts(barriers[0]), (5, 7));
    // La première fois, l'image est neuve : « indéfinie » (0).
    let first = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, 0);
    assert_eq!(layouts(first[0]), (0, 7));
}

#[test]
fn a_host_that_announces_less_memory_than_the_pixels_is_refused() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().image_bytes = 8 * 8 * 4 - 1;
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(SurfaceId(1), 8, 8, &[0; 64]),
        Err(CarteError::Device)
    );
    assert_eq!(carte.fault().map(|f| f.cause), Some(Cause::Bounds));
    assert_eq!(carte.surface(SurfaceId(1)), None);
    carte.transport().image_bytes = 4096;
    carte.upload(SurfaceId(1), 8, 8, &[0; 64]).unwrap();
    drop(carte);
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, since).len(),
        1
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).len(), 2);
    assert_eq!(host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since).len(), 1);
}

#[test]
fn the_background_of_a_pass_is_opaque_whatever_the_scene_says() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.begin(Rect::new(0, 0, 32, 32), 0x0010_2030).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    drop(carte);
    // Le bloc de constantes du fond finit par sa couleur : rouge, vert,
    // bleu, alpha.
    let push = host.of(VK_COMMAND_TYPE_vkCmdPushConstants_EXT, 0)[0];
    let colour: Vec<f32> = (push.len() / 4 - 4..push.len() / 4)
        .map(|i| f32::from_bits(word(push, i)))
        .collect();
    assert_eq!(colour, [16.0 / 255.0, 32.0 / 255.0, 48.0 / 255.0, 1.0]);
}

/// Les douze flottants du bloc de constantes d'un `vkCmdPushConstants`.
fn block(push: &[u8]) -> Vec<f32> {
    (push.len() / 4 - 12..push.len() / 4)
        .map(|i| f32::from_bits(word(push, i)))
        .collect()
}

fn last_handle(command: &[u8]) -> u64 {
    u64::from_le_bytes(command[command.len() - 8..].try_into().unwrap())
}

#[test]
fn a_blur_goes_through_the_relay_and_comes_back_to_the_screen() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte
        .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
        .unwrap();
    let since = carte.transport().log.len();
    let clip = Rect::new(2, 2, 24, 20);
    let dst = Rect::new(4, 8, 16, 8);
    carte.begin(clip, 0xFF00_0000).unwrap();
    let couche = Tirage::Couche {
        dst: Rect::new(4, 8, 8, 8),
        surface: SurfaceId(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    carte.draw(&couche).unwrap();
    carte.draw(&Tirage::Flou { dst }).unwrap();
    // La passe continue après le flou, sur l'écran.
    carte.draw(&couche).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    drop(carte);
    // Trois passes de rendu : l'écran, le relais, l'écran de nouveau ; et
    // l'hôte n'a vu aucun tirage lire l'image qu'il écrit (il paniquerait).
    let targets = &host.targets[host.targets.len() - 3..];
    assert_eq!(targets[0], targets[2]);
    assert_ne!(targets[0], targets[1]);
    // Le relais n'est écrit que dans le rectangle flouté ; l'écran retrouve
    // toute sa passe.
    let areas = &host.areas[host.areas.len() - 3..];
    assert_eq!(areas, [[2, 2, 24, 20], [4, 8, 16, 8], [2, 2, 24, 20]]);
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT, since)
            .len(),
        3
    );
    // Cinq tirages : fond, couche, flou des lignes, flou des colonnes,
    // couche.
    let pushes = host.of(VK_COMMAND_TYPE_vkCmdPushConstants_EXT, since);
    assert_eq!(pushes.len(), 5);
    let (rows, columns) = (block(pushes[2]), block(pushes[3]));
    // Le même quadrilatère et le même rectangle de texture pour les deux :
    // le flou lit là où il écrit, dans l'autre image.
    assert_eq!(rows[..8], columns[..8]);
    assert_eq!(
        rows[..4],
        [-0.75, -0.5, 1.0, 0.5],
        "(4, 8, 16, 8) sur 32 × 32"
    );
    assert_eq!(rows[4..8], [0.125, 0.25, 0.5, 0.25]);
    // Le pas d'un texel et les centres des texels de bord, le long des
    // lignes puis des colonnes.
    assert_eq!(rows[8..11], [1.0 / 32.0, 4.5 / 32.0, 19.5 / 32.0]);
    assert_eq!(columns[8..11], [1.0 / 32.0, 8.5 / 32.0, 15.5 / 32.0]);
    // Les deux passes du flou remplacent : pas de mélange, tout est écrit.
    let bound: Vec<u64> = host
        .of(VK_COMMAND_TYPE_vkCmdBindPipeline_EXT, since)
        .iter()
        .map(|c| last_handle(c))
        .collect();
    assert_eq!(bound.len(), 5);
    assert_ne!(bound[2], bound[3]);
    let pipelines = host.of(VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT, 0);
    for handle in [bound[2], bound[3]] {
        let made = pipelines.iter().find(|c| last_handle(c) == handle).unwrap();
        assert_eq!(blend_of(made), (0, 0xF));
    }
}

#[test]
fn a_blur_out_of_its_pass_is_refused_without_a_command() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let since = carte.transport().log.len();
    let blur = |x: i32, w: u32| Tirage::Flou {
        dst: Rect::new(x, 8, w, 4),
    };
    assert_eq!(carte.draw(&blur(8, 4)), Err(CarteError::Sequence));
    assert_eq!(carte.transport().log.len(), since);
    carte.begin(Rect::new(8, 8, 8, 8), 0).unwrap();
    let since = carte.transport().log.len();
    assert_eq!(carte.draw(&blur(6, 4)), Err(CarteError::Bounds));
    assert_eq!(carte.draw(&blur(8, 0)), Err(CarteError::Bounds));
    assert_eq!(carte.transport().log.len(), since);
    carte.draw(&blur(8, 8)).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
}

#[test]
fn a_frame_with_a_blur_that_fails_anywhere_is_abandoned_and_the_next_one_is_valid() {
    let mut scene = Scene::new(32, 32, 0xFF10_2030);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, 32, 32),
            Content::Surface(SurfaceId(1)),
            false,
        ))
        .unwrap();
    let mut glass = layer(
        2,
        Rect::new(8, 8, 16, 16),
        Content::Fill(0x4000_0000),
        false,
    );
    glass.material = Material::Blur;
    scene.push(glass).unwrap();
    let mut failed = 0;
    for rank in 0..64 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte
            .upload(SurfaceId(1), 8, 8, &[0xFF00_FF00; 64])
            .unwrap();
        arm(&mut carte, rank);
        if render(&mut carte, &scene.frame()).is_err() {
            failed += 1;
        }
        disarm(&mut carte);
        render(&mut carte, &scene.frame()).unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .pixels()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .close()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        assert!(
            !host.recording && !host.in_pass && !host.signaled,
            "rang {rank}"
        );
    }
    // Le flou ajoute une dizaine d'appels à l'image ; chacun a échoué une
    // fois.
    assert!((22..64).contains(&failed), "{failed} rangs d'échec");
}

#[test]
fn the_relay_of_the_blur_is_judged_against_what_the_screen_left_of_the_budget() {
    // L'hôte annonce 6 000 octets par image de 32 × 32 : l'écran tient, le
    // relais dépasse d'un octet ce qui reste.
    let mut host = Docile::new();
    host.image_bytes = 6000;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, 64 * 1024 + 2 * 6000 - 1)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    let mut host = Docile::new();
    host.image_bytes = 6000;
    let carte = CarteVulkan::new(&mut host, 32, 32, STAGING, 64 * 1024 + 2 * 6000).unwrap();
    assert_eq!(carte.used(), 64 * 1024 + 2 * 6000);
}

#[test]
fn the_shaders_and_the_reference_blur_with_the_same_weights() {
    assert_eq!(opale_nuanceur::nuanceurs::FLOU, opale_rendu::FLOU);
}
