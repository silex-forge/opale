//! L'hôte d'essai docile, partagé par les essais d'`opale-vulkan` : il
//! répond ce qu'un hôte Venus répondrait (réponses de référence
//! d'`opale-vk`, identifiants redits), garde chaque commande, et juge leur
//! ordre et leur synchronisation comme Vulkan le demande.
// Module d'essai partagé : chaque fichier d'essais n'en emploie qu'une
// partie ; les graines de bruit sont tronquées exprès.
#![allow(dead_code, unreachable_pub, clippy::cast_possible_truncation)]

use std::cell::RefCell;
use std::rc::Rc;

use opale_venus::ring::Shared;
use opale_vk::*;
use opale_vulkan::{Transport, TransportError};

pub const REPLIES: &str = include_str!("../../../opale-vk/tests/reference/reponses.txt");

/// Une réponse de référence d'`opale-vk`.
pub fn reference(name: &str) -> Vec<u8> {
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
pub fn pair(pairs: &[(u64, u64)], key: u64) -> Option<u64> {
    pairs.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

pub fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|w| w.to_le_bytes()).collect()
}

pub fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}

/// Une mémoire projetée, que l'hôte d'essai voit aussi.
pub struct Memory(pub Rc<RefCell<Vec<u8>>>);

impl Shared for Memory {
    fn load(&self, _: usize) -> Option<u32> {
        None
    }
    fn store(&mut self, _: usize, _: u32) -> Option<()> {
        None
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        self.0
            .borrow_mut()
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        let held = self.0.borrow();
        out.copy_from_slice(held.get(offset..offset.checked_add(out.len())?)?);
        Some(())
    }
}

/// Comment l'hôte fait défaut à l'appel armé.
/// `VK_ERROR_DEVICE_LOST`.
pub const VK_ERROR_DEVICE_LOST: i32 = -4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panne {
    /// Délai dépassé, rien n'est exécuté.
    Avant,
    /// La commande est **exécutée**, mais sa réponse se perd : délai dépassé.
    Apres,
    /// L'hôte répond ce `VkResult` d'échec à la première commande à
    /// résultat venue à partir du rang armé, sans l'exécuter.
    Vk(i32),
    /// La réponse est abîmée : ce sel choisit les octets retournés.
    Bruit(u64),
}

/// Les commandes dont la réponse commence par un `VkResult`.
#[allow(non_upper_case_globals)]
fn has_result(kind: i32) -> bool {
    matches!(
        kind,
        VK_COMMAND_TYPE_vkEnumerateInstanceVersion_EXT
            | VK_COMMAND_TYPE_vkCreateInstance_EXT
            | VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT
            | VK_COMMAND_TYPE_vkCreateDevice_EXT
            | VK_COMMAND_TYPE_vkCreateImage_EXT
            | VK_COMMAND_TYPE_vkAllocateMemory_EXT
            | VK_COMMAND_TYPE_vkBindImageMemory_EXT
            | VK_COMMAND_TYPE_vkBindBufferMemory_EXT
            | VK_COMMAND_TYPE_vkCreateImageView_EXT
            | VK_COMMAND_TYPE_vkCreateRenderPass_EXT
            | VK_COMMAND_TYPE_vkCreateFramebuffer_EXT
            | VK_COMMAND_TYPE_vkCreateSampler_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT
            | VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT
            | VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT
            | VK_COMMAND_TYPE_vkCreateShaderModule_EXT
            | VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT
            | VK_COMMAND_TYPE_vkCreateBuffer_EXT
            | VK_COMMAND_TYPE_vkCreateCommandPool_EXT
            | VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT
            | VK_COMMAND_TYPE_vkCreateFence_EXT
            | VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT
            | VK_COMMAND_TYPE_vkEndCommandBuffer_EXT
            | VK_COMMAND_TYPE_vkQueueSubmit_EXT
            | VK_COMMAND_TYPE_vkGetFenceStatus_EXT
            | VK_COMMAND_TYPE_vkResetFences_EXT
    )
}

/// Les commandes d'un appel : une, ou l'un des deux groupes de la carte.
fn group(command: &[u8]) -> Vec<&[u8]> {
    const RESET: usize = 36;
    const STATUS: usize = 24;
    let kind = |bytes: &[u8]| word(bytes, 0).cast_signed();
    let cut = if kind(command) == VK_COMMAND_TYPE_vkResetFences_EXT && command.len() > RESET {
        RESET
    } else if kind(command) == VK_COMMAND_TYPE_vkQueueSubmit_EXT
        && kind(&command[command.len() - STATUS..]) == VK_COMMAND_TYPE_vkGetFenceStatus_EXT
    {
        command.len() - STATUS
    } else {
        return vec![command];
    };
    let (first, second) = command.split_at(cut);
    vec![first, second]
}

/// L'hôte docile.
#[derive(Clone)]
pub struct Docile {
    /// Chaque commande reçue.
    pub log: Vec<Vec<u8>>,
    pub next: u64,
    /// Le transport échoue (délai dépassé, rien n'est exécuté) à l'appel de
    /// ce rang, compté depuis l'armement.
    pub fail_at: Option<u32>,
    /// La façon de faire défaut.
    pub panne: Panne,
    /// Ce que répond la commande à résultat qui suit celle refusée.
    pub then: Option<i32>,
    /// Rang du journal à chaque barrière vue levée.
    pub raised: Vec<usize>,
    /// Pannes survenues, et commandes reçues après un délai dépassé.
    pub failed: u32,
    /// Appels reçus du transport (commandes et projections).
    pub calls: u32,
    /// Les commandes que l'hôte a refusées (non exécutées, hors du journal).
    pub refused: Vec<Vec<u8>>,
    pub after_timeout: u32,
    timed_out: bool,
    /// L'horloge (microsecondes), ce que chaque appel lui ajoute, et la
    /// barrière qui ne se lève jamais.
    pub clock: u64,
    pub tick: u64,
    pub stuck: bool,
    /// L'horloge ne bouge pas pendant les pauses ; pauses comptées.
    pub frozen: bool,
    pub waits: u64,
    /// Rang du journal à chaque effacement des commandes, et sa réponse.
    pub scrubs: Vec<usize>,
    pub scrub_answer: Result<(), TransportError>,
    /// Les mémoires projetées, dans l'ordre.
    pub mapped: Vec<Rc<RefCell<Vec<u8>>>>,
    /// Ce que l'hôte annonce de plus que demandé pour un tampon.
    pub buffer_extra: u64,
    /// Octets que l'hôte annonce en moins pour chaque tampon.
    pub buffer_missing: u64,
    /// Les mémoires exportées, et le numéro que toutes reçoivent (sinon,
    /// des numéros distincts).
    pub exported: Vec<(u64, u64)>,
    pub same_resource: Option<u32>,
    /// Les mémoires prêtées à un client, tant qu'elles ne sont pas reprises,
    /// et ce que répondent le prêt et la reprise.
    pub lent: Vec<(u32, u64, u64)>,
    pub lend_answer: Result<(), TransportError>,
    pub recall_answer: Result<(), TransportError>,
    /// La mémoire de chaque tampon.
    backed: Vec<(u64, u64)>,
    /// Passes de rendu : (poignée, garde le contenu, dépendance externe
    /// écriture de cible → lecture et écriture de cible).
    passes: Vec<(u64, bool, bool)>,
    /// La passe ouverte ; la passe de création de chaque tampon d'image et
    /// de chaque pipeline.
    pass: u64,
    framebuffer_pass: Vec<(u64, u64)>,
    pipeline_pass: Vec<(u64, u64)>,
    /// Images écrites par une passe, et à quels accès une barrière a rendu
    /// ces écritures visibles depuis.
    written: Vec<(u64, u32)>,
    /// Une copie vers le tampon attend la barrière qui la rend lisible à
    /// l'hôte.
    copied: bool,
    /// Vues lues par le travail enregistré ou soumis, non encore fini.
    in_use: Vec<u64>,
    /// Le travail soumis n'est pas encore vu fini, l'heure de sa soumission,
    /// et ce qu'il prend à la carte (microsecondes).
    pub running: bool,
    submitted: u64,
    pub work: u64,
    /// Allers-retours : appels à réponse, quel que soit ce qu'ils groupent.
    pub trips: u32,
    /// Le transport échoue à tous les appels.
    pub down: bool,
    /// Ce que l'hôte annonce pour la mémoire d'une image.
    pub image_bytes: u64,
    /// Ce que l'hôte annonce comme plus grand côté d'image.
    pub max_side: u32,
    // L'état que Vulkan impose.
    pub recording: bool,
    pub executable: bool,
    pub in_pass: bool,
    pub signaled: bool,
    /// La vue d'image de chaque tampon d'image, et celle de chaque jeu de
    /// descripteurs.
    pub attachments: Vec<(u64, u64)>,
    pub sampled: Vec<(u64, u64)>,
    pub views: Vec<u64>,
    /// Le tampon d'image de la passe ouverte, et le jeu de texture lié
    /// depuis le dernier changement de pipeline.
    pub target: u64,
    pub bound: Option<u64>,
    /// Les tampons d'image des passes ouvertes, dans l'ordre, et leurs
    /// zones de rendu (x, y, largeur, hauteur).
    pub targets: Vec<u64>,
    pub areas: Vec<[u32; 4]>,
    /// L'image de chaque vue, et les images écrites par une passe que nulle
    /// barrière n'a encore rendues lisibles.
    pub images: Vec<(u64, u64)>,
}

impl Docile {
    pub fn new() -> Self {
        Self {
            log: Vec::new(),
            next: 100,
            fail_at: None,
            panne: Panne::Avant,
            then: None,
            raised: Vec::new(),
            failed: 0,
            calls: 0,
            refused: Vec::new(),
            after_timeout: 0,
            timed_out: false,
            clock: 0,
            tick: 0,
            stuck: false,
            frozen: false,
            waits: 0,
            mapped: Vec::new(),
            scrubs: Vec::new(),
            scrub_answer: Ok(()),
            buffer_extra: 0,
            buffer_missing: 0,
            exported: Vec::new(),
            same_resource: None,
            lent: Vec::new(),
            lend_answer: Ok(()),
            recall_answer: Ok(()),
            backed: Vec::new(),
            passes: Vec::new(),
            pass: 0,
            framebuffer_pass: Vec::new(),
            pipeline_pass: Vec::new(),
            written: Vec::new(),
            copied: false,
            in_use: Vec::new(),
            running: false,
            submitted: 0,
            work: 0,
            trips: 0,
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
        }
    }

    /// Les commandes de ce type reçues depuis ce rang du journal.
    pub fn of(&self, kind: i32, since: usize) -> Vec<&[u8]> {
        self.log[since..]
            .iter()
            .filter(|c| word(c, 0) == kind.cast_unsigned())
            .map(Vec::as_slice)
            .collect()
    }

    /// Deux passes sont-elles compatibles ? Ici : mêmes dépendances (les
    /// passes de la carte ne diffèrent par ailleurs que par l'opération de
    /// chargement et les dispositions, qui sont exceptées).
    ///
    /// Non jugé ici : l'ordre lecture par nuanceur → écriture de cible que
    /// la dépendance exprime ; seule la carte réelle (et les couches de
    /// validation, quand elles tournent) le voit.
    fn compatible(&self, a: u64, b: u64) -> bool {
        let dependency = |pass: u64| {
            self.passes
                .iter()
                .find(|(p, _, _)| *p == pass)
                .map(|(_, _, d)| *d)
                .expect("passe de rendu inconnue")
        };
        dependency(a) == dependency(b)
    }

    /// Un client voit-il encore cette mémoire ?
    fn sees(&self, memory: u64) -> bool {
        self.lent.iter().any(|(_, m, _)| *m == memory)
    }

    /// L'appel armé est-il celui-ci ? Compte à rebours.
    fn due(&mut self) -> bool {
        match &mut self.fail_at {
            Some(0) => true,
            Some(rank) => {
                *rank -= 1;
                false
            }
            None => false,
        }
    }

    /// Un échange : la commande, et sa réponse si elle en attend une.
    fn exchange(&mut self, command: &[u8], reply: Option<&mut [u8]>) -> Result<(), TransportError> {
        self.clock += self.tick;
        self.calls += 1;
        if self.timed_out {
            // La carte est perdue : plus rien ne doit arriver.
            self.after_timeout += 1;
        }
        if self.down {
            self.timed_out = true;
            return Err(TransportError::Timeout);
        }
        let kind = word(command, 0).cast_signed();
        let mut noise = None;
        if self.due() {
            match self.panne {
                Panne::Avant => {
                    self.fail_at = None;
                    self.failed += 1;
                    self.timed_out = true;
                    return Err(TransportError::Timeout);
                }
                Panne::Apres => {
                    self.fail_at = None;
                    self.failed += 1;
                    self.timed_out = true;
                    let _ = self.receive(command);
                    return Err(TransportError::Timeout);
                }
                Panne::Vk(error) if has_result(kind) && reply.is_some() => {
                    self.fail_at = None;
                    if let Some(next) = self.then.take() {
                        (self.panne, self.fail_at) = (Panne::Vk(next), Some(0));
                    }
                    self.failed += 1;
                    // La réponse d'un hôte qui aurait réussi, sur une copie
                    // de son état : la commande n'est pas exécutée.
                    let mut answer = self.clone().receive(command);
                    answer[4..8].copy_from_slice(&error.to_le_bytes());
                    self.refused.push(command.to_vec());
                    if error == VK_ERROR_DEVICE_LOST {
                        // Le périphérique est perdu pour de bon : plus
                        // rien ne doit arriver.
                        self.timed_out = true;
                    }
                    #[allow(non_upper_case_globals)]
                    if kind == VK_COMMAND_TYPE_vkEndCommandBuffer_EXT {
                        // Vulkan : un enregistrement qui échoue à se clore
                        // laisse le tampon invalide, plus en enregistrement.
                        assert!(self.recording, "vkEndCommandBuffer sans enregistrement");
                        self.recording = false;
                    }
                    if let Some(reply) = reply {
                        reply[..answer.len()].copy_from_slice(&answer);
                    }
                    return Ok(());
                }
                // Pas une commande à résultat : la panne attend la suivante.
                Panne::Vk(_) => {}
                Panne::Bruit(salt) if reply.is_some() => {
                    self.fail_at = None;
                    self.failed += 1;
                    noise = Some(salt);
                }
                Panne::Bruit(_) => {}
            }
        }
        let answer = self.receive(command);
        match reply {
            None => assert!(answer.is_empty(), "commande à réponse passée sans réponse"),
            Some(reply) => {
                assert_eq!(
                    word(command, 1),
                    1,
                    "commande à réponse sans le bit de réponse"
                );
                assert!(
                    !answer.is_empty(),
                    "commande {} sans réponse connue",
                    word(command, 0)
                );
                reply[..answer.len()].copy_from_slice(&answer);
                if let Some(mut salt) = noise {
                    // Quelques octets de la réponse retournés, après le type.
                    for _ in 0..=salt % 4 {
                        salt ^= salt << 13;
                        salt ^= salt >> 7;
                        salt ^= salt << 17;
                        let at = 4 + (salt as usize >> 8) % (answer.len().max(8) + 8 - 4);
                        if let Some(byte) = reply.get_mut(at) {
                            *byte ^= (salt as u8) | 1;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Les accès auxquels les écritures de cible de cette image sont
    /// visibles ; `None` si aucune passe ne l'a écrite.
    fn visible(&self, image: u64) -> Option<u32> {
        self.written
            .iter()
            .find(|(i, _)| *i == image)
            .map(|(_, m)| *m)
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
                reply.extend(
                    (create.next_multiple_of(4096) + self.buffer_extra)
                        .saturating_sub(self.buffer_missing)
                        .to_le_bytes(),
                );
                reply.extend(4096u64.to_le_bytes());
                reply.extend(words(&[1]));
                reply
            }
            VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT
            | VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT
            | VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT => {
                if kind == VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT {
                    // La passe du pipeline (`renderPass` de sa création) ;
                    // sa poignée ferme la commande.
                    let pass = wide(584);
                    assert!(
                        self.passes.iter().any(|(p, _, _)| *p == pass),
                        "pipeline créé pour une passe inconnue"
                    );
                    self.pipeline_pass.push((wide(command.len() - 8), pass));
                }
                listed()
            }
            VK_COMMAND_TYPE_vkCreateInstance_EXT
            | VK_COMMAND_TYPE_vkCreateDevice_EXT
            | VK_COMMAND_TYPE_vkCreateImage_EXT
            | VK_COMMAND_TYPE_vkAllocateMemory_EXT
            | VK_COMMAND_TYPE_vkCreateSampler_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT
            | VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT
            | VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT
            | VK_COMMAND_TYPE_vkCreateShaderModule_EXT
            | VK_COMMAND_TYPE_vkCreateBuffer_EXT
            | VK_COMMAND_TYPE_vkCreateCommandPool_EXT
            | VK_COMMAND_TYPE_vkCreateFence_EXT => {
                if kind == VK_COMMAND_TYPE_vkCreateFence_EXT {
                    // Neuve, donc baissée : celle d'une autre carte.
                    self.signaled = false;
                }
                created()
            }
            VK_COMMAND_TYPE_vkBindBufferMemory_EXT => {
                self.backed.push((wide(16), wide(24)));
                result(0)
            }
            VK_COMMAND_TYPE_vkBindImageMemory_EXT => result(0),
            VK_COMMAND_TYPE_vkCmdFillBuffer_EXT => {
                assert!(self.recording && !self.in_pass, "remplissage mal placé");
                let memory = pair(&self.backed, wide(16)).expect("tampon sans mémoire");
                assert!(
                    !self.sees(memory),
                    "mémoire effacée sous les yeux d'un client"
                );
                Vec::new()
            }
            VK_COMMAND_TYPE_vkFreeMemory_EXT => {
                assert!(
                    !self.sees(wide(16)),
                    "mémoire rendue sous les yeux d'un client"
                );
                assert!(!self.running, "mémoire rendue pendant le travail soumis");
                Vec::new()
            }
            VK_COMMAND_TYPE_vkDestroyBuffer_EXT => {
                assert!(!self.running, "tampon détruit pendant le travail soumis");
                Vec::new()
            }
            VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT => {
                assert!(
                    !self.recording,
                    "vkBeginCommandBuffer pendant un enregistrement"
                );
                assert!(
                    !self.running,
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
                self.pass = wide(36);
                // Un tampon d'image ne sert qu'à une passe compatible avec
                // celle de sa création (spécification Vulkan, « Render
                // Pass Compatibility » : identiques hors dispositions et
                // opérations de chargement et de stockage — les
                // dépendances n'en sont pas exceptées).
                let made_for = pair(&self.framebuffer_pass, self.target).unwrap();
                assert!(
                    self.compatible(made_for, self.pass),
                    "passe incompatible avec celle du tampon d'image (dépendances)"
                );
                // Garder le contenu d'une image qu'une passe a écrite : ces
                // écritures doivent être visibles à la lecture et à
                // l'écriture de cible, par une dépendance de la passe ou
                // une barrière (spécification Vulkan, « Render Pass Load
                // Operations » et `VkSubpassDependency`).
                let (_, load, dependency) = *self
                    .passes
                    .iter()
                    .find(|(pass, _, _)| *pass == wide(36))
                    .expect("passe de rendu inconnue");
                if load {
                    let view = pair(&self.attachments, self.target).unwrap();
                    let image = pair(&self.images, view).unwrap();
                    if let Some(mask) = self.visible(image) {
                        assert!(
                            dependency || mask & 0x180 == 0x180,
                            "passe qui garde une image écrite sans dépendance vers la lecture de cible"
                        );
                    }
                }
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
                let made_for = pair(&self.pipeline_pass, wide(20)).expect("pipeline inconnu");
                assert!(
                    self.compatible(made_for, self.pass),
                    "pipeline lié dans une passe incompatible avec la sienne (dépendances)"
                );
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
                            self.visible(image).is_none_or(|mask| mask & 0x20 != 0),
                            "tirage qui lit une image écrite sans barrière"
                        );
                    }
                    self.in_use.push(read);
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
            VK_COMMAND_TYPE_vkCreateRenderPass_EXT => {
                let all: Vec<u32> = (0..command.len() / 4).map(|i| word(command, i)).collect();
                // L'attache : format B8G8R8A8_UNORM (44), un échantillon,
                // puis l'opération de chargement (0 : garder).
                let load = all.windows(3).any(|w| w == [44, 1, 0]);
                // La dépendance externe vers la sous-passe 0 : écritures de
                // cible (0x100, étape 0x400) visibles à la lecture et à
                // l'écriture de cible (0x180, étape 0x400).
                let dependency = all
                    .windows(6)
                    .any(|w| w == [u32::MAX, 0, 0x400, 0x400, 0x100, 0x180]);
                self.passes
                    .push((wide(command.len() - 8), load, dependency));
                created()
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
                self.framebuffer_pass
                    .push((wide(command.len() - 8), wide(40)));
                created()
            }
            VK_COMMAND_TYPE_vkCmdEndRenderPass_EXT => {
                assert!(self.in_pass, "vkCmdEndRenderPass sans passe");
                self.in_pass = false;
                // Ce que la passe a écrit n'est encore visible à rien.
                let view = pair(&self.attachments, self.target).unwrap();
                let image = pair(&self.images, view).unwrap();
                self.written.retain(|(i, _)| *i != image);
                self.written.push((image, 0));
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
                // Une barrière d'image seule fait 32 mots : écritures de
                // cible (0x100) rendues visibles aux accès de destination.
                if command.len() == 128 && word(command, 19) & 0x100 != 0 {
                    let image = wide(100);
                    for (i, mask) in &mut self.written {
                        if *i == image {
                            *mask |= word(command, 20);
                        }
                    }
                }
                // Écriture de transfert (0x1000) rendue lisible à l'hôte
                // (0x2000), où que soit la barrière dans la commande.
                let all: Vec<u32> = (0..command.len() / 4).map(|i| word(command, i)).collect();
                if all.windows(2).any(|w| w == [0x1000, 0x2000]) {
                    self.copied = false;
                }
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT => {
                assert!(self.recording && !self.in_pass, "copie mal placée");
                Vec::new()
            }
            VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT => {
                assert!(self.recording && !self.in_pass, "copie mal placée");
                // Les écritures de cible doivent être visibles à la lecture
                // de transfert (0x800).
                assert!(
                    self.visible(wide(16)).is_none_or(|mask| mask & 0x800 != 0),
                    "copie d'une image écrite sans barrière vers la lecture de transfert"
                );
                self.copied = true;
                Vec::new()
            }
            VK_COMMAND_TYPE_vkDestroyImageView_EXT => {
                assert!(
                    !self.in_use.contains(&wide(16)),
                    "vue détruite pendant que la carte s'en sert"
                );
                Vec::new()
            }
            VK_COMMAND_TYPE_vkQueueSubmit_EXT => {
                assert!(self.executable, "vkQueueSubmit d'un tampon non fini");
                assert!(!self.signaled, "vkQueueSubmit avec une barrière déjà levée");
                // Spécification Vulkan, « Fences » : la barrière levée ne
                // rend pas les écritures visibles à l'hôte.
                assert!(
                    !self.copied,
                    "copie vers l'hôte soumise sans barrière vers la lecture par l'hôte"
                );
                self.executable = false;
                self.signaled = true;
                self.running = true;
                self.submitted = self.clock;
                result(0)
            }
            VK_COMMAND_TYPE_vkGetFenceStatus_EXT => {
                let done = self.clock >= self.submitted + self.work;
                if self.signaled && !self.stuck && done {
                    // Le travail soumis est fini : plus rien n'est en usage.
                    self.in_use.clear();
                    self.running = false;
                    self.raised.push(self.log.len());
                    result(VK_SUCCESS)
                } else {
                    result(VK_NOT_READY)
                }
            }
            VK_COMMAND_TYPE_vkResetFences_EXT => {
                assert!(!self.running, "vkResetFences pendant le travail soumis");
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
        self.exchange(command, None)
    }
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        self.trips += 1;
        let (late, after) = (self.timed_out, self.after_timeout);
        let mut at = 0;
        // Un groupe : chaque commande a son rang et sa réponse, à la suite ;
        // l'échange ne coûte qu'une fois.
        for part in group(command) {
            if at > 0 {
                self.clock -= self.tick;
            }
            let done = self.exchange(part, Some(&mut reply[at..]));
            // Déjà envoyée quand la précédente a fait défaut.
            if !late {
                self.after_timeout = after;
            }
            done?;
            at += 8;
        }
        Ok(())
    }
    fn map(&mut self, _: u64, size: u64) -> Result<Memory, TransportError> {
        self.clock += self.tick;
        self.calls += 1;
        if self.timed_out {
            self.after_timeout += 1;
        }
        if self.down || (self.due() && matches!(self.panne, Panne::Avant | Panne::Apres)) {
            self.fail_at = None;
            self.failed += 1;
            self.timed_out = true;
            return Err(TransportError::Timeout);
        }
        let bytes = Rc::new(RefCell::new(vec![0; usize::try_from(size).unwrap()]));
        self.mapped.push(Rc::clone(&bytes));
        Ok(Memory(bytes))
    }
    fn export(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        self.map(memory, size)?;
        assert!(
            self.exported.iter().all(|(m, _)| *m != memory),
            "mémoire exportée deux fois"
        );
        self.exported.push((memory, size));
        let rank = u32::try_from(self.exported.len()).unwrap();
        Ok(self.same_resource.unwrap_or(0x100 + rank))
    }
    fn lend(&mut self, memory: u64, size: u64) -> Result<u32, TransportError> {
        self.calls += 1;
        assert!(!self.running && !self.recording, "mémoire prêtée trop tôt");
        self.lend_answer?;
        let resource = 0x200 + self.calls;
        self.lent.push((resource, memory, size));
        Ok(resource)
    }

    fn recall(&mut self, resource: u32) -> Result<(), TransportError> {
        self.calls += 1;
        if self.timed_out {
            self.after_timeout += 1;
        }
        self.recall_answer.inspect_err(|_| self.timed_out = true)?;
        let held = self.lent.iter().position(|(r, _, _)| *r == resource);
        self.lent
            .remove(held.expect("mémoire reprise deux fois, ou jamais prêtée"));
        Ok(())
    }

    fn now(&mut self) -> u64 {
        self.clock
    }
    fn scrub(&mut self) -> Result<(), TransportError> {
        self.scrubs.push(self.log.len());
        self.scrub_answer
    }
    fn wait(&mut self, micros: u32) {
        self.waits += 1;
        if !self.frozen {
            self.clock += u64::from(micros);
        }
    }
}
