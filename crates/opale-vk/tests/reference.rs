//! Flux de référence : l'encodage d'`opale-vk` comparé **octet par octet** à
//! celui des encodeurs que le générateur de référence de venus-protocol
//! (`vn_protocol.py`, révision des XML épinglés) produit pour le pilote.
//!
//! `reference/vecteurs.txt` a été écrit sur l'hôte par ces encodeurs C
//! appliqués aux valeurs que chaque essai reconstruit ici (procédure : README,
//! « Flux de référence »). Le fichier n'est pas régénéré par la porte.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing
)]

use opale_vk::*;

const VECTORS: &str = include_str!("reference/vecteurs.txt");

/// Les octets de référence d'un nom.
fn reference(name: &str) -> Vec<u8> {
    let line = VECTORS
        .lines()
        .find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix(' ')))
        .unwrap_or_else(|| panic!("pas de vecteur « {name} »"));
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        .collect()
}

/// Encode par `write` et compare au vecteur `name`.
fn check(name: &str, write: impl FnOnce(&mut Encoder<'_>) -> Result<(), EncodeError>) {
    let mut buffer = [0u8; 4096];
    let mut enc = Encoder::new(&mut buffer);
    write(&mut enc).unwrap();
    let expected = reference(name);
    assert!(
        enc.bytes() == expected.as_slice(),
        "{name} :\n  opale     {:02x?}\n  référence {:02x?}",
        enc.bytes(),
        expected
    );
}

const DEVICE: VkDevice = VkDevice(4);
const BUFFER: VkCommandBuffer = VkCommandBuffer(17);

#[test]
fn every_vector_has_its_test() {
    // Un vecteur ajouté au fichier sans essai ici passerait inaperçu.
    assert_eq!(VECTORS.lines().count(), 23);
}

#[test]
fn opening_commands() {
    let app = VkApplicationInfo {
        p_application_name: Some("opale"),
        application_version: 1,
        api_version: 0x0040_1000,
        ..Default::default()
    };
    let info = VkInstanceCreateInfo {
        p_application_info: Some(&app),
        ..Default::default()
    };
    check("vkCreateInstance", |e| {
        vk_create_instance(e, 1, &info, &VkInstance(1))
    });

    let devices = [VkPhysicalDevice(2), VkPhysicalDevice(3)];
    check("vkEnumeratePhysicalDevices", |e| {
        vk_enumerate_physical_devices(e, 1, VkInstance(1), &2, &devices)
    });
    check("vkEnumeratePhysicalDevices.compte", |e| {
        vk_enumerate_physical_devices(e, 1, VkInstance(1), &2, &[])
    });
    check("vkGetPhysicalDeviceMemoryProperties", |e| {
        vk_get_physical_device_memory_properties(e, 1, VkPhysicalDevice(2), &Default::default())
    });
    check("vkGetPhysicalDeviceProperties", |e| {
        vk_get_physical_device_properties(e, 1, VkPhysicalDevice(2), &Default::default())
    });
    check("vkEnumerateInstanceVersion", |e| {
        vk_enumerate_instance_version(e, 1, &0)
    });

    let priorities = [1.0f32];
    let queues = [VkDeviceQueueCreateInfo {
        queue_family_index: 0,
        queue_count: 1,
        p_queue_priorities: &priorities,
        ..Default::default()
    }];
    let info = VkDeviceCreateInfo {
        queue_create_info_count: 1,
        p_queue_create_infos: &queues,
        enabled_extension_count: 2,
        pp_enabled_extension_names: &["VK_KHR_a", "VK_EXT_bcd"],
        ..Default::default()
    };
    check("vkCreateDevice", |e| {
        vk_create_device(e, 1, VkPhysicalDevice(2), &info, &DEVICE)
    });

    let timeline = VkChain::VkDeviceQueueTimelineInfoMESA(VkDeviceQueueTimelineInfoMESA {
        p_next: None,
        ring_idx: 1,
    });
    let info = VkDeviceQueueInfo2 {
        p_next: Some(&timeline),
        ..Default::default()
    };
    check("vkGetDeviceQueue2", |e| {
        vk_get_device_queue2(e, 1, DEVICE, &info, &VkQueue(18))
    });
}

#[test]
fn memory_and_resources() {
    let export = VkChain::VkExportMemoryAllocateInfo(VkExportMemoryAllocateInfo {
        p_next: None,
        // VK_EXTERNAL_MEMORY_HANDLE_TYPE_DMA_BUF_BIT_EXT : valeur d'extension,
        // hors des constantes écrites (cœur 1.0 et 1.1 seulement).
        handle_types: 0x200,
    });
    let info = VkMemoryAllocateInfo {
        p_next: Some(&export),
        allocation_size: 0x10_0000,
        memory_type_index: 3,
    };
    check("vkAllocateMemory.export", |e| {
        vk_allocate_memory(e, 1, DEVICE, &info, &VkDeviceMemory(9))
    });

    let info = VkImageCreateInfo {
        image_type: VK_IMAGE_TYPE_2D,
        format: VK_FORMAT_B8G8R8A8_UNORM,
        extent: VkExtent3D {
            width: 256,
            height: 256,
            depth: 1,
        },
        mip_levels: 1,
        array_layers: 1,
        samples: VK_SAMPLE_COUNT_1_BIT,
        tiling: VK_IMAGE_TILING_OPTIMAL,
        usage: VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
        sharing_mode: VK_SHARING_MODE_EXCLUSIVE,
        initial_layout: VK_IMAGE_LAYOUT_UNDEFINED,
        ..Default::default()
    };
    check("vkCreateImage", |e| {
        vk_create_image(e, 1, DEVICE, &info, &VkImage(10))
    });

    let code = [0x0723_0203u32, 0x0001_0000, 0xdead_beef];
    let info = VkShaderModuleCreateInfo {
        code_size: 12,
        p_code: &code,
        ..Default::default()
    };
    check("vkCreateShaderModule", |e| {
        vk_create_shader_module(e, 1, DEVICE, &info, &VkShaderModule(11))
    });
}

#[test]
fn a_chain_that_does_not_extend_the_structure_is_refused() {
    let timeline = VkChain::VkDeviceQueueTimelineInfoMESA(VkDeviceQueueTimelineInfoMESA {
        p_next: None,
        ring_idx: 1,
    });
    let info = VkMemoryAllocateInfo {
        p_next: Some(&timeline),
        ..Default::default()
    };
    let mut buffer = [0u8; 256];
    let mut enc = Encoder::new(&mut buffer);
    assert_eq!(
        vk_allocate_memory(&mut enc, 0, DEVICE, &info, &VkDeviceMemory(9)),
        Err(EncodeError::Chain)
    );
}

#[test]
fn a_slice_that_disagrees_with_its_count_is_refused() {
    let info = VkShaderModuleCreateInfo {
        code_size: 8,
        p_code: &[1, 2, 3],
        ..Default::default()
    };
    let mut buffer = [0u8; 256];
    let mut enc = Encoder::new(&mut buffer);
    // `codeSize / 4` n'est pas un simple compte : la longueur de la tranche
    // fait foi, rien n'est refusé ici.
    assert_eq!(
        vk_create_shader_module(&mut enc, 0, DEVICE, &info, &VkShaderModule(1)),
        Ok(())
    );
    let queues = [VkDeviceQueueCreateInfo::default()];
    let info = VkDeviceCreateInfo {
        queue_create_info_count: 2,
        p_queue_create_infos: &queues,
        ..Default::default()
    };
    let mut enc = Encoder::new(&mut buffer);
    assert_eq!(
        vk_create_device(&mut enc, 0, VkPhysicalDevice(2), &info, &DEVICE),
        Err(EncodeError::Count)
    );
}

#[test]
fn render_pass_and_pipeline() {
    let attachments = [VkAttachmentDescription {
        format: VK_FORMAT_B8G8R8A8_UNORM,
        samples: VK_SAMPLE_COUNT_1_BIT,
        load_op: VK_ATTACHMENT_LOAD_OP_CLEAR,
        store_op: VK_ATTACHMENT_STORE_OP_STORE,
        stencil_load_op: VK_ATTACHMENT_LOAD_OP_DONT_CARE,
        stencil_store_op: VK_ATTACHMENT_STORE_OP_DONT_CARE,
        initial_layout: VK_IMAGE_LAYOUT_UNDEFINED,
        final_layout: VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        ..Default::default()
    }];
    let colors = [VkAttachmentReference {
        attachment: 0,
        layout: VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
    }];
    let subpasses = [VkSubpassDescription {
        pipeline_bind_point: VK_PIPELINE_BIND_POINT_GRAPHICS,
        color_attachment_count: 1,
        p_color_attachments: &colors,
        ..Default::default()
    }];
    let info = VkRenderPassCreateInfo {
        attachment_count: 1,
        p_attachments: &attachments,
        subpass_count: 1,
        p_subpasses: &subpasses,
        ..Default::default()
    };
    check("vkCreateRenderPass", |e| {
        vk_create_render_pass(e, 1, DEVICE, &info, &VkRenderPass(12))
    });

    let stages = [
        VkPipelineShaderStageCreateInfo {
            stage: VK_SHADER_STAGE_VERTEX_BIT,
            module: VkShaderModule(11),
            p_name: Some("main"),
            ..Default::default()
        },
        VkPipelineShaderStageCreateInfo {
            stage: VK_SHADER_STAGE_FRAGMENT_BIT,
            module: VkShaderModule(13),
            p_name: Some("main"),
            ..Default::default()
        },
    ];
    let vertex = VkPipelineVertexInputStateCreateInfo::default();
    let assembly = VkPipelineInputAssemblyStateCreateInfo {
        topology: VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
        ..Default::default()
    };
    let viewport = [VkViewport {
        x: 0.0,
        y: 0.0,
        width: 256.0,
        height: 256.0,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let scissor = [VkRect2D {
        offset: VkOffset2D { x: 0, y: 0 },
        extent: VkExtent2D {
            width: 256,
            height: 256,
        },
    }];
    let viewports = VkPipelineViewportStateCreateInfo {
        viewport_count: 1,
        p_viewports: &viewport,
        scissor_count: 1,
        p_scissors: &scissor,
        ..Default::default()
    };
    let raster = VkPipelineRasterizationStateCreateInfo {
        polygon_mode: VK_POLYGON_MODE_FILL,
        cull_mode: VK_CULL_MODE_NONE,
        front_face: VK_FRONT_FACE_CLOCKWISE,
        line_width: 1.0,
        ..Default::default()
    };
    let multisample = VkPipelineMultisampleStateCreateInfo {
        rasterization_samples: VK_SAMPLE_COUNT_1_BIT,
        ..Default::default()
    };
    let blends = [VkPipelineColorBlendAttachmentState {
        blend_enable: 1,
        src_color_blend_factor: VK_BLEND_FACTOR_ONE,
        dst_color_blend_factor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
        color_blend_op: VK_BLEND_OP_ADD,
        src_alpha_blend_factor: VK_BLEND_FACTOR_ONE,
        dst_alpha_blend_factor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
        alpha_blend_op: VK_BLEND_OP_ADD,
        color_write_mask: 0xF,
    }];
    let blend = VkPipelineColorBlendStateCreateInfo {
        attachment_count: 1,
        p_attachments: &blends,
        blend_constants: [0.25, 0.5, 0.75, 1.0],
        ..Default::default()
    };
    let infos = [VkGraphicsPipelineCreateInfo {
        stage_count: 2,
        p_stages: &stages,
        p_vertex_input_state: Some(&vertex),
        p_input_assembly_state: Some(&assembly),
        p_viewport_state: Some(&viewports),
        p_rasterization_state: Some(&raster),
        p_multisample_state: Some(&multisample),
        p_color_blend_state: Some(&blend),
        layout: VkPipelineLayout(14),
        render_pass: VkRenderPass(12),
        base_pipeline_index: -1,
        ..Default::default()
    }];
    check("vkCreateGraphicsPipelines", |e| {
        vk_create_graphics_pipelines(
            e,
            1,
            DEVICE,
            VkPipelineCache(0),
            1,
            &infos,
            &[VkPipeline(15)],
        )
    });

    // Le pilote de référence écrit toujours la couleur par son membre
    // `uint32` (étiquette 2) : les bits des flottants, tels quels.
    let clears = [VkClearValue::Color(VkClearColorValue::Uint32([
        0.0f32.to_bits(),
        0.125f32.to_bits(),
        0.25f32.to_bits(),
        1.0f32.to_bits(),
    ]))];
    let info = VkRenderPassBeginInfo {
        render_pass: VkRenderPass(12),
        framebuffer: VkFramebuffer(16),
        render_area: scissor[0],
        clear_value_count: 1,
        p_clear_values: &clears,
    };
    check("vkCmdBeginRenderPass", |e| {
        vk_cmd_begin_render_pass(e, 0, BUFFER, &info, VK_SUBPASS_CONTENTS_INLINE)
    });
}

#[test]
fn transport_commands() {
    let info = VkRingCreateInfoMESA {
        resource_id: 5,
        offset: 0,
        size: 65536 + 196,
        idle_timeout: 50000,
        head_offset: 0,
        tail_offset: 64,
        status_offset: 128,
        buffer_offset: 192,
        buffer_size: 65536,
        extra_offset: 192 + 65536,
        extra_size: 4,
        ..Default::default()
    };
    check("vkCreateRingMESA", |e| vk_create_ring_mesa(e, 0, 1, &info));
    let stream = VkCommandStreamDescriptionMESA {
        resource_id: 6,
        offset: 0,
        size: 4096,
    };
    check("vkSetReplyCommandStreamMESA", |e| {
        vk_set_reply_command_stream_mesa(e, 0, &stream)
    });
    check("vkNotifyRingMESA", |e| vk_notify_ring_mesa(e, 0, 1, 42, 0));
}

#[test]
fn recording_and_submission() {
    let buffers = [BUFFER];
    let submits = [VkSubmitInfo {
        command_buffer_count: 1,
        p_command_buffers: &buffers,
        ..Default::default()
    }];
    check("vkQueueSubmit", |e| {
        vk_queue_submit(e, 1, VkQueue(18), 1, &submits, VkFence(19))
    });

    let allocate = VkCommandBufferAllocateInfo {
        command_pool: VkCommandPool(20),
        level: VK_COMMAND_BUFFER_LEVEL_PRIMARY,
        command_buffer_count: 1,
    };
    check("vkAllocateCommandBuffers", |e| {
        vk_allocate_command_buffers(e, 1, DEVICE, &allocate, &buffers)
    });
    check("vkCmdPushConstants", |e| {
        vk_cmd_push_constants(
            e,
            0,
            BUFFER,
            VkPipelineLayout(14),
            VK_SHADER_STAGE_FRAGMENT_BIT,
            0,
            8,
            &[1, 2, 3, 4, 5, 6, 7, 8],
        )
    });

    let regions = [VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_extent: VkExtent3D {
            width: 256,
            height: 256,
            depth: 1,
        },
        ..Default::default()
    }];
    check("vkCmdCopyImageToBuffer", |e| {
        vk_cmd_copy_image_to_buffer(
            e,
            0,
            BUFFER,
            VkImage(10),
            VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            VkBuffer(21),
            1,
            &regions,
        )
    });

    let barriers = [VkImageMemoryBarrier {
        src_access_mask: 0,
        dst_access_mask: VK_ACCESS_TRANSFER_WRITE_BIT,
        old_layout: VK_IMAGE_LAYOUT_UNDEFINED,
        new_layout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        src_queue_family_index: u32::MAX,
        dst_queue_family_index: u32::MAX,
        image: VkImage(10),
        subresource_range: VkImageSubresourceRange {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
    }];
    check("vkCmdPipelineBarrier", |e| {
        vk_cmd_pipeline_barrier(
            e,
            0,
            BUFFER,
            VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
            VK_PIPELINE_STAGE_TRANSFER_BIT,
            0,
            0,
            &[],
            0,
            &[],
            1,
            &barriers,
        )
    });

    let images = [VkDescriptorImageInfo {
        sampler: VkSampler(22),
        image_view: VkImageView(23),
        image_layout: VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
    }];
    let writes = [VkWriteDescriptorSet {
        dst_set: VkDescriptorSet(24),
        dst_binding: 0,
        descriptor_count: 1,
        descriptor_type: VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
        p_image_info: &images,
        ..Default::default()
    }];
    check("vkUpdateDescriptorSets", |e| {
        vk_update_descriptor_sets(e, 0, DEVICE, 1, &writes, 0, &[])
    });
}

#[test]
fn replies_are_decoded_and_hostile_ones_refused() {
    // Réponse à vkEnumeratePhysicalDevices : type, VK_SUCCESS, compte 2,
    // tableau de deux poignées.
    let mut reply = Vec::new();
    for word in [2u32, 0, 1, 0, 2, 2, 0, 2, 0, 3, 0] {
        reply.extend_from_slice(&word.to_le_bytes());
    }
    let mut count = 0;
    let mut devices = [VkPhysicalDevice(0); 2];
    let mut dec = Decoder::new(&reply);
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut dec, &mut count, &mut devices),
        Ok(VK_SUCCESS)
    );
    assert_eq!(
        (count, devices),
        (2, [VkPhysicalDevice(2), VkPhysicalDevice(3)])
    );
    assert_eq!(dec.remaining(), 0);

    // L'hôte annonce plus que ce que l'appelant peut recevoir.
    let mut one = [VkPhysicalDevice(0); 1];
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply), &mut count, &mut one),
        Err(DecodeError::Count)
    );
    // Le compte et le tableau se contredisent.
    let mut lying = reply.clone();
    lying[16] = 1;
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&lying), &mut count, &mut devices),
        Err(DecodeError::Count)
    );
    // Réponse à une autre commande.
    let mut other = reply.clone();
    other[0] = 3;
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&other), &mut count, &mut devices),
        Err(DecodeError::Type)
    );
    // Réponse coupée, à chaque longueur.
    for cut in 0..reply.len() {
        assert_eq!(
            vk_enumerate_physical_devices_reply(
                &mut Decoder::new(&reply[..cut]),
                &mut count,
                &mut devices
            ),
            Err(DecodeError::Short),
            "coupée à {cut}"
        );
    }
}
