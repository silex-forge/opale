//! Les réponses : chaque décodeur de réponse d'`opale-vk` lit les octets
//! qu'écrit l'encodeur de réponse **du serveur de référence** (engendré par
//! `vn_protocol.py --renderer` à la révision épinglée ; harnais et procédure
//! dans `reference/`), puis est éprouvé en hostile : réponse coupée à chaque
//! longueur, réponse abîmée au hasard, octets au hasard. Jamais de panique,
//! jamais de lecture au-delà de la copie.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::type_complexity
)]

use opale_vk::*;

const REPLIES: &str = include_str!("reference/reponses.txt");

/// Les octets de la réponse de référence d'un nom.
fn reference(name: &str) -> Vec<u8> {
    let line = REPLIES
        .lines()
        .find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix(' ')))
        .unwrap_or_else(|| panic!("pas de réponse « {name} »"));
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        .collect()
}

/// Ce qu'un décodeur a lu, en texte, et ce qui reste à lire.
type Read = Result<(String, usize), DecodeError>;

/// Un décodeur de réponse, prêt à recevoir des octets quelconques : ses
/// sorties sont neuves à chaque appel, et les identifiants d'objets y sont
/// ceux que l'invité a choisis (ceux du harnais de référence).
struct Reply {
    /// Nom de la réponse de référence.
    name: &'static str,
    /// Nom de la fonction d'`opale-vk`.
    function: &'static str,
    decode: fn(&[u8]) -> Read,
    /// Ce que la réponse de référence doit donner ; `None` : jugé champ par
    /// champ dans un essai à part.
    expected: Option<&'static str>,
}

/// Une commande qui ne rend qu'un résultat.
macro_rules! result {
    ($name:literal, $function:ident, $expected:literal) => {
        Reply {
            name: $name,
            function: stringify!($function),
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let ret = $function(&mut dec)?;
                Ok((format!("{ret}"), dec.remaining()))
            },
            expected: Some($expected),
        }
    };
}

/// Une commande qui crée un objet : résultat, et l'identifiant redit.
macro_rules! create {
    ($name:literal, $function:ident, $handle:expr, $expected:literal) => {
        Reply {
            name: $name,
            function: stringify!($function),
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut object = $handle;
                let ret = $function(&mut dec, &mut object)?;
                assert_eq!(
                    object, $handle,
                    "l'identifiant de l'invité ne change jamais"
                );
                Ok((format!("{ret}"), dec.remaining()))
            },
            expected: Some($expected),
        }
    };
}

/// Une commande qui crée plusieurs objets.
macro_rules! create_many {
    ($name:literal, $function:ident, $handles:expr) => {
        Reply {
            name: $name,
            function: stringify!($function),
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut objects = $handles;
                let ret = $function(&mut dec, &mut objects)?;
                assert_eq!(objects, $handles);
                Ok((format!("{ret}"), dec.remaining()))
            },
            expected: Some("0"),
        }
    };
}

/// Une commande qui remplit une structure.
macro_rules! fill {
    ($name:literal, $function:ident, $out:ty) => {
        Reply {
            name: $name,
            function: stringify!($function),
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut out = <$out>::default();
                $function(&mut dec, &mut out)?;
                Ok((format!("{out:?}"), dec.remaining()))
            },
            expected: None,
        }
    };
}

fn replies() -> Vec<Reply> {
    vec![
        result!("vkBeginCommandBuffer", vk_begin_command_buffer_reply, "-1"),
        result!("vkBindBufferMemory", vk_bind_buffer_memory_reply, "-2"),
        result!("vkBindImageMemory", vk_bind_image_memory_reply, "0"),
        result!("vkEndCommandBuffer", vk_end_command_buffer_reply, "-1"),
        result!("vkGetFenceStatus", vk_get_fence_status_reply, "1"),
        result!("vkQueueSubmit", vk_queue_submit_reply, "-4"),
        result!("vkResetFences", vk_reset_fences_reply, "-2"),
        create!(
            "vkAllocateMemory",
            vk_allocate_memory_reply,
            VkDeviceMemory(9),
            "0"
        ),
        create!("vkCreateBuffer", vk_create_buffer_reply, VkBuffer(21), "0"),
        create!(
            "vkCreateCommandPool",
            vk_create_command_pool_reply,
            VkCommandPool(20),
            "0"
        ),
        create!(
            "vkCreateDescriptorPool",
            vk_create_descriptor_pool_reply,
            VkDescriptorPool(27),
            "0"
        ),
        create!(
            "vkCreateDescriptorSetLayout",
            vk_create_descriptor_set_layout_reply,
            VkDescriptorSetLayout(25),
            "0"
        ),
        create!("vkCreateDevice", vk_create_device_reply, VkDevice(4), "-8"),
        create!("vkCreateFence", vk_create_fence_reply, VkFence(19), "0"),
        create!(
            "vkCreateFramebuffer",
            vk_create_framebuffer_reply,
            VkFramebuffer(16),
            "0"
        ),
        create!("vkCreateImage", vk_create_image_reply, VkImage(10), "-2"),
        create!(
            "vkCreateImageView",
            vk_create_image_view_reply,
            VkImageView(23),
            "0"
        ),
        create!(
            "vkCreateInstance",
            vk_create_instance_reply,
            VkInstance(1),
            "-9"
        ),
        create!(
            "vkCreatePipelineLayout",
            vk_create_pipeline_layout_reply,
            VkPipelineLayout(14),
            "0"
        ),
        create!(
            "vkCreateRenderPass",
            vk_create_render_pass_reply,
            VkRenderPass(12),
            "0"
        ),
        create!(
            "vkCreateSampler",
            vk_create_sampler_reply,
            VkSampler(22),
            "0"
        ),
        create!(
            "vkCreateShaderModule",
            vk_create_shader_module_reply,
            VkShaderModule(11),
            "0"
        ),
        Reply {
            name: "vkGetDeviceQueue2",
            function: "vk_get_device_queue2_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut queue = VkQueue(18);
                vk_get_device_queue2_reply(&mut dec, &mut queue)?;
                assert_eq!(queue, VkQueue(18));
                Ok((String::new(), dec.remaining()))
            },
            expected: Some(""),
        },
        create_many!(
            "vkAllocateCommandBuffers",
            vk_allocate_command_buffers_reply,
            [VkCommandBuffer(17), VkCommandBuffer(29)]
        ),
        create_many!(
            "vkAllocateDescriptorSets",
            vk_allocate_descriptor_sets_reply,
            [VkDescriptorSet(24), VkDescriptorSet(28)]
        ),
        create_many!(
            "vkCreateGraphicsPipelines",
            vk_create_graphics_pipelines_reply,
            [VkPipeline(15), VkPipeline(30)]
        ),
        Reply {
            name: "vkEnumerateInstanceVersion",
            function: "vk_enumerate_instance_version_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut version = 0;
                let ret = vk_enumerate_instance_version_reply(&mut dec, &mut version)?;
                Ok((format!("{ret} {version:#x}"), dec.remaining()))
            },
            // Vulkan 1.3.7.
            expected: Some("0 0x403007"),
        },
        Reply {
            name: "vkEnumeratePhysicalDevices",
            function: "vk_enumerate_physical_devices_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut count = 0;
                let mut devices = [VkPhysicalDevice(2), VkPhysicalDevice(3)];
                let ret = vk_enumerate_physical_devices_reply(&mut dec, &mut count, &mut devices)?;
                assert_eq!(devices, [VkPhysicalDevice(2), VkPhysicalDevice(3)]);
                Ok((format!("{ret} {count}"), dec.remaining()))
            },
            // VK_INCOMPLETE, deux cartes.
            expected: Some("5 2"),
        },
        Reply {
            name: "vkEnumeratePhysicalDevices.compte",
            function: "vk_enumerate_physical_devices_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut count = 0;
                let ret = vk_enumerate_physical_devices_reply(&mut dec, &mut count, &mut [])?;
                Ok((format!("{ret} {count}"), dec.remaining()))
            },
            expected: Some("0 2"),
        },
        fill!(
            "vkGetBufferMemoryRequirements",
            vk_get_buffer_memory_requirements_reply,
            VkMemoryRequirements
        ),
        fill!(
            "vkGetImageMemoryRequirements",
            vk_get_image_memory_requirements_reply,
            VkMemoryRequirements
        ),
        fill!(
            "vkGetPhysicalDeviceMemoryProperties",
            vk_get_physical_device_memory_properties_reply,
            VkPhysicalDeviceMemoryProperties
        ),
        fill!(
            "vkGetPhysicalDeviceProperties",
            vk_get_physical_device_properties_reply,
            VkPhysicalDeviceProperties
        ),
        Reply {
            name: "vkGetPhysicalDeviceQueueFamilyProperties",
            function: "vk_get_physical_device_queue_family_properties_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut count = 0;
                let mut families = [VkQueueFamilyProperties::default(); 2];
                vk_get_physical_device_queue_family_properties_reply(
                    &mut dec,
                    &mut count,
                    &mut families,
                )?;
                Ok((format!("{count} {families:?}"), dec.remaining()))
            },
            expected: None,
        },
        Reply {
            name: "vkGetPhysicalDeviceQueueFamilyProperties.compte",
            function: "vk_get_physical_device_queue_family_properties_reply",
            decode: |bytes| {
                let mut dec = Decoder::new(bytes);
                let mut count = 0;
                vk_get_physical_device_queue_family_properties_reply(
                    &mut dec,
                    &mut count,
                    &mut [],
                )?;
                Ok((format!("{count}"), dec.remaining()))
            },
            expected: Some("2"),
        },
    ]
}

#[test]
fn every_reply_decoder_has_its_reference_reply() {
    let table = replies();
    // Chaque décodeur engendré est dans la table…
    let generated = include_str!("../src/genere.rs");
    let mut decoders = 0;
    for line in generated.lines() {
        let Some(function) = line
            .strip_prefix("pub fn ")
            .and_then(|l| l.split('(').next())
            .filter(|f| f.ends_with("_reply"))
        else {
            continue;
        };
        decoders += 1;
        assert!(
            table.iter().any(|r| r.function == function),
            "{function} n'a pas de réponse de référence"
        );
    }
    assert_eq!(decoders, 33);
    // … et chaque réponse du fichier est lue par la table, une fois.
    for name in REPLIES.lines().filter_map(|l| l.split(' ').next()) {
        assert_eq!(
            table.iter().filter(|r| r.name == name).count(),
            1,
            "réponse « {name} »"
        );
    }
    assert_eq!(REPLIES.lines().count(), table.len());
}

#[test]
fn every_decoder_reads_what_the_reference_server_writes() {
    for reply in replies() {
        let bytes = reference(reply.name);
        let (read, remaining) = (reply.decode)(&bytes)
            .unwrap_or_else(|e| panic!("{} : réponse de référence refusée ({e:?})", reply.name));
        assert_eq!(
            remaining, 0,
            "{} : la réponse n'est pas lue en entier",
            reply.name
        );
        if let Some(expected) = reply.expected {
            assert_eq!(read, expected, "{}", reply.name);
        }
    }
}

#[test]
fn structures_are_read_field_by_field() {
    let mut requirements = VkMemoryRequirements::default();
    vk_get_buffer_memory_requirements_reply(
        &mut Decoder::new(&reference("vkGetBufferMemoryRequirements")),
        &mut requirements,
    )
    .unwrap();
    assert_eq!(
        requirements,
        VkMemoryRequirements {
            size: 0x12345,
            alignment: 4096,
            memory_type_bits: 0x8A
        }
    );
    vk_get_image_memory_requirements_reply(
        &mut Decoder::new(&reference("vkGetImageMemoryRequirements")),
        &mut requirements,
    )
    .unwrap();
    assert_eq!(
        requirements,
        VkMemoryRequirements {
            size: 0x40_0000,
            alignment: 65536,
            memory_type_bits: 3
        }
    );

    let mut memory = VkPhysicalDeviceMemoryProperties::default();
    vk_get_physical_device_memory_properties_reply(
        &mut Decoder::new(&reference("vkGetPhysicalDeviceMemoryProperties")),
        &mut memory,
    )
    .unwrap();
    let mut expected = VkPhysicalDeviceMemoryProperties {
        memory_type_count: 2,
        memory_heap_count: 2,
        ..Default::default()
    };
    expected.memory_types[0] = VkMemoryType {
        property_flags: 7,
        heap_index: 1,
    };
    expected.memory_types[1] = VkMemoryType {
        property_flags: 1,
        heap_index: 0,
    };
    expected.memory_heaps[0] = VkMemoryHeap {
        size: 1 << 32,
        flags: 1,
    };
    expected.memory_heaps[1] = VkMemoryHeap {
        size: 1 << 28,
        flags: 0,
    };
    assert_eq!(memory, expected);

    let mut properties = VkPhysicalDeviceProperties::default();
    vk_get_physical_device_properties_reply(
        &mut Decoder::new(&reference("vkGetPhysicalDeviceProperties")),
        &mut properties,
    )
    .unwrap();
    let mut expected = VkPhysicalDeviceProperties {
        api_version: 0x0040_3007,
        driver_version: 0x11,
        vendor_id: 0x8086,
        device_id: 0x7D51,
        device_type: VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU,
        ..Default::default()
    };
    expected.device_name[..13].copy_from_slice(b"carte d'essai");
    for (i, byte) in expected.pipeline_cache_uuid.iter_mut().enumerate() {
        *byte = 0xA0 + i as u8;
    }
    expected.limits.max_image_dimension2d = 16384;
    expected.limits.max_push_constants_size = 256;
    expected.limits.max_sampler_anisotropy = 16.0;
    expected.limits.max_viewport_dimensions = [16384, 8192];
    expected.limits.point_size_range = [0.125, 255.875];
    expected.limits.non_coherent_atom_size = 64;
    expected.sparse_properties.residency_non_resident_strict = 1;
    assert_eq!(properties, expected);

    let mut count = 0;
    let mut families = [VkQueueFamilyProperties::default(); 2];
    vk_get_physical_device_queue_family_properties_reply(
        &mut Decoder::new(&reference("vkGetPhysicalDeviceQueueFamilyProperties")),
        &mut count,
        &mut families,
    )
    .unwrap();
    let family = |queue_flags, queue_count, timestamp_valid_bits, g| VkQueueFamilyProperties {
        queue_flags,
        queue_count,
        timestamp_valid_bits,
        min_image_transfer_granularity: VkExtent3D {
            width: g,
            height: g,
            depth: g,
        },
    };
    assert_eq!(
        (count, families),
        (2, [family(0xF, 1, 36, 1), family(4, 2, 0, 8)])
    );
}

#[test]
fn a_reply_cut_short_is_refused_at_every_length() {
    for reply in replies() {
        let bytes = reference(reply.name);
        for cut in 0..bytes.len() {
            assert_eq!(
                (reply.decode)(&bytes[..cut]).err(),
                Some(DecodeError::Short),
                "{} coupée à {cut} sur {}",
                reply.name,
                bytes.len()
            );
        }
    }
}

#[test]
fn a_reply_for_another_command_is_refused() {
    for reply in replies() {
        let mut bytes = reference(reply.name);
        bytes[0] ^= 0x40;
        assert_eq!(
            (reply.decode)(&bytes).err(),
            Some(DecodeError::Type),
            "{}",
            reply.name
        );
    }
}

/// Un générateur de hasard déterministe (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[test]
fn hostile_replies_never_panic_and_never_rename_an_object() {
    // Pour chaque décodeur : la réponse de référence abîmée (un mot remplacé
    // par une valeur extrême ou au hasard, octets changés, longueur
    // changée), puis des octets tout à fait au hasard. Les identifiants
    // d'objets sont vérifiés dans chaque décodeur de la table : aucune
    // réponse, acceptée ou non, ne les change.
    let mut rng = Rng(0x0BA1E);
    let (mut accepted, mut refused) = (0u32, 0u32);
    for reply in replies() {
        let sound = reference(reply.name);
        for round in 0..3000 {
            let mut bytes = sound.clone();
            if round % 3 == 0 {
                // Du hasard pur, d'une longueur quelconque.
                bytes = (0..rng.below(sound.len() + 32))
                    .map(|_| rng.next() as u8)
                    .collect();
                // Le bon type de commande, une fois sur deux, pour aller
                // plus loin que le premier contrôle.
                if rng.below(2) == 0 && bytes.len() >= 4 {
                    bytes[..4].copy_from_slice(&sound[..4]);
                }
            } else {
                for _ in 0..=rng.below(3) {
                    let at = rng.below(bytes.len() / 4) * 4;
                    let word = match rng.below(6) {
                        0 => 0,
                        1 => u32::MAX,
                        2 => 1,
                        3 => 0x7FFF_FFFF,
                        4 => 1025,
                        _ => rng.next() as u32,
                    };
                    bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
                }
                if rng.below(4) == 0 {
                    bytes.truncate(rng.below(bytes.len() + 1));
                }
                if rng.below(8) == 0 {
                    bytes.extend((0..rng.below(64)).map(|_| rng.next() as u8));
                }
            }
            match (reply.decode)(&bytes) {
                Ok(_) => accepted += 1,
                Err(_) => refused += 1,
            }
        }
    }
    // La campagne a bien exercé les deux issues.
    assert!(
        accepted > 1000 && refused > 10_000,
        "{accepted} acceptées, {refused} refusées"
    );
}
