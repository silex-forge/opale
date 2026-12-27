//! Flux de référence : l'encodage d'`opale-vk` comparé **octet par octet** à
//! celui des encodeurs que le générateur de référence de venus-protocol
//! (`vn_protocol.py`, révision des XML épinglés) produit pour le pilote.
//!
//! `reference/vecteurs.txt` est écrit par ces encodeurs C appliqués aux
//! valeurs que chaque essai reconstruit ici : `reference/harnais/vecteurs.c`,
//! rejoué par `reference/regenerer.sh` (hors de la porte : il lui faut le
//! générateur de référence et un compilateur C). Chaque commande de la liste
//! blanche y a son flux.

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

/// Le nom des commandes de la liste blanche.
fn whitelist() -> Vec<&'static str> {
    include_str!("../../../outils/opale-gen/liste-blanche.txt")
        .lines()
        .filter_map(|l| l.strip_prefix("commande "))
        .map(str::trim)
        .collect()
}

#[test]
fn every_whitelisted_command_has_a_reference_stream() {
    // Une commande n'entre dans la liste blanche qu'avec son flux.
    // (le flux peut porter une variante : `vkX.compte`).
    let names: Vec<&str> = VECTORS
        .lines()
        .filter_map(|l| l.split(' ').next())
        .collect();
    let commands: Vec<&str> = names.iter().filter_map(|n| n.split('.').next()).collect();
    assert_eq!(whitelist().len(), 64);
    for command in whitelist() {
        assert!(
            commands.contains(&command),
            "{command} est dans la liste blanche sans flux de référence"
        );
    }
    // Et un flux ne sert qu'une commande de la liste.
    for name in &names {
        let command = name.split('.').next().unwrap();
        assert!(
            whitelist().contains(&command),
            "le flux « {name} » n'est celui d'aucune commande de la liste blanche"
        );
    }
}

#[test]
fn every_reference_stream_is_compared() {
    // Un flux du fichier que cet essai ne comparerait pas passerait
    // inaperçu : chaque nom doit être demandé, tel quel, par un `check`.
    let source = include_str!("reference.rs");
    for name in VECTORS.lines().filter_map(|l| l.split(' ').next()) {
        assert!(
            source.contains(&format!("check(\"{name}\""))
                || source.contains(&format!("check(\n        \"{name}\"")),
            "le flux « {name} » n'est comparé par aucun essai"
        );
    }
    // Aucun nom en double.
    let mut names: Vec<&str> = VECTORS
        .lines()
        .filter_map(|l| l.split(' ').next())
        .collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before);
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
    // `codeSize / 4` : trois mots ne font pas huit octets.
    assert_eq!(
        vk_create_shader_module(&mut enc, 0, DEVICE, &info, &VkShaderModule(1)),
        Err(EncodeError::Count)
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

    check("vkCmdFillBuffer", |e| {
        vk_cmd_fill_buffer(e, 0, BUFFER, VkBuffer(21), 4096, 8192, 0xA1B2_C3D4)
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
fn destructions_and_simple_calls() {
    check("vkDestroyInstance", |e| {
        vk_destroy_instance(e, 0, VkInstance(1))
    });
    check("vkDestroyDevice", |e| vk_destroy_device(e, 0, DEVICE));
    check("vkFreeMemory", |e| {
        vk_free_memory(e, 0, DEVICE, VkDeviceMemory(9))
    });
    check("vkDestroyBuffer", |e| {
        vk_destroy_buffer(e, 0, DEVICE, VkBuffer(21))
    });
    check("vkDestroyImage", |e| {
        vk_destroy_image(e, 0, DEVICE, VkImage(10))
    });
    check("vkDestroyImageView", |e| {
        vk_destroy_image_view(e, 0, DEVICE, VkImageView(23))
    });
    check("vkDestroySampler", |e| {
        vk_destroy_sampler(e, 0, DEVICE, VkSampler(22))
    });
    check("vkDestroyShaderModule", |e| {
        vk_destroy_shader_module(e, 0, DEVICE, VkShaderModule(11))
    });
    check("vkDestroyRenderPass", |e| {
        vk_destroy_render_pass(e, 0, DEVICE, VkRenderPass(12))
    });
    check("vkDestroyFramebuffer", |e| {
        vk_destroy_framebuffer(e, 0, DEVICE, VkFramebuffer(16))
    });
    check("vkDestroyDescriptorSetLayout", |e| {
        vk_destroy_descriptor_set_layout(e, 0, DEVICE, VkDescriptorSetLayout(25))
    });
    check("vkDestroyPipelineLayout", |e| {
        vk_destroy_pipeline_layout(e, 0, DEVICE, VkPipelineLayout(14))
    });
    check("vkDestroyPipeline", |e| {
        vk_destroy_pipeline(e, 0, DEVICE, VkPipeline(15))
    });
    check("vkDestroyDescriptorPool", |e| {
        vk_destroy_descriptor_pool(e, 0, DEVICE, VkDescriptorPool(27))
    });
    check("vkDestroyCommandPool", |e| {
        vk_destroy_command_pool(e, 0, DEVICE, VkCommandPool(20))
    });
    check("vkDestroyFence", |e| {
        vk_destroy_fence(e, 0, DEVICE, VkFence(19))
    });
    check("vkBindBufferMemory", |e| {
        vk_bind_buffer_memory(e, 1, DEVICE, VkBuffer(21), VkDeviceMemory(9), 4096)
    });
    check("vkBindImageMemory", |e| {
        vk_bind_image_memory(e, 1, DEVICE, VkImage(10), VkDeviceMemory(9), 8192)
    });
    check("vkResetFences", |e| {
        vk_reset_fences(e, 1, DEVICE, 1, &[VkFence(19)])
    });
    check("vkGetFenceStatus", |e| {
        vk_get_fence_status(e, 1, DEVICE, VkFence(19))
    });
    check("vkSeekReplyCommandStreamMESA", |e| {
        vk_seek_reply_command_stream_mesa(e, 0, 0x1234)
    });
}

#[test]
fn queries() {
    let blank = [VkQueueFamilyProperties::default(); 3];
    check("vkGetPhysicalDeviceQueueFamilyProperties", |e| {
        vk_get_physical_device_queue_family_properties(e, 1, VkPhysicalDevice(2), &3, &blank)
    });
    check("vkGetPhysicalDeviceQueueFamilyProperties.compte", |e| {
        vk_get_physical_device_queue_family_properties(e, 1, VkPhysicalDevice(2), &3, &[])
    });
    let requirements = VkMemoryRequirements::default();
    check("vkGetBufferMemoryRequirements", |e| {
        vk_get_buffer_memory_requirements(e, 1, DEVICE, VkBuffer(21), &requirements)
    });
    check("vkGetImageMemoryRequirements", |e| {
        vk_get_image_memory_requirements(e, 1, DEVICE, VkImage(10), &requirements)
    });
}

#[test]
fn buffers_views_samplers_and_framebuffers() {
    let info = VkBufferCreateInfo {
        size: 65536,
        usage: VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT,
        sharing_mode: VK_SHARING_MODE_EXCLUSIVE,
        ..Default::default()
    };
    check("vkCreateBuffer", |e| {
        vk_create_buffer(e, 1, DEVICE, &info, &VkBuffer(21))
    });
    let info = VkImageViewCreateInfo {
        flags: 0,
        image: VkImage(10),
        view_type: VK_IMAGE_VIEW_TYPE_2D,
        format: VK_FORMAT_B8G8R8A8_UNORM,
        components: VkComponentMapping {
            r: VK_COMPONENT_SWIZZLE_R,
            g: VK_COMPONENT_SWIZZLE_G,
            b: VK_COMPONENT_SWIZZLE_B,
            a: VK_COMPONENT_SWIZZLE_A,
        },
        subresource_range: VkImageSubresourceRange {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
    };
    check("vkCreateImageView", |e| {
        vk_create_image_view(e, 1, DEVICE, &info, &VkImageView(23))
    });
    let info = VkSamplerCreateInfo {
        flags: 0,
        mag_filter: VK_FILTER_NEAREST,
        min_filter: VK_FILTER_LINEAR,
        mipmap_mode: VK_SAMPLER_MIPMAP_MODE_NEAREST,
        address_mode_u: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
        address_mode_v: VK_SAMPLER_ADDRESS_MODE_REPEAT,
        address_mode_w: VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT,
        mip_lod_bias: 0.5,
        anisotropy_enable: 0,
        max_anisotropy: 1.0,
        compare_enable: 0,
        compare_op: VK_COMPARE_OP_ALWAYS,
        min_lod: 0.25,
        max_lod: 8.0,
        border_color: VK_BORDER_COLOR_INT_OPAQUE_BLACK,
        unnormalized_coordinates: 0,
    };
    check("vkCreateSampler", |e| {
        vk_create_sampler(e, 1, DEVICE, &info, &VkSampler(22))
    });
    let views = [VkImageView(23)];
    let info = VkFramebufferCreateInfo {
        flags: 0,
        render_pass: VkRenderPass(12),
        attachment_count: 1,
        p_attachments: &views,
        width: 256,
        height: 128,
        layers: 1,
    };
    check("vkCreateFramebuffer", |e| {
        vk_create_framebuffer(e, 1, DEVICE, &info, &VkFramebuffer(16))
    });
}

#[test]
fn descriptors_and_layouts() {
    let binding = |binding, descriptor_type| VkDescriptorSetLayoutBinding {
        binding,
        descriptor_type,
        descriptor_count: 1,
        stage_flags: VK_SHADER_STAGE_FRAGMENT_BIT,
        p_immutable_samplers: &[],
    };
    let bindings = [
        binding(0, VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE),
        binding(1, VK_DESCRIPTOR_TYPE_SAMPLER),
    ];
    let info = VkDescriptorSetLayoutCreateInfo {
        flags: 0,
        binding_count: 2,
        p_bindings: &bindings,
    };
    let layouts = [VkDescriptorSetLayout(25), VkDescriptorSetLayout(26)];
    check("vkCreateDescriptorSetLayout", |e| {
        vk_create_descriptor_set_layout(e, 1, DEVICE, &info, &layouts[0])
    });
    let ranges = [VkPushConstantRange {
        stage_flags: VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT,
        offset: 0,
        size: 48,
    }];
    let info = VkPipelineLayoutCreateInfo {
        flags: 0,
        set_layout_count: 2,
        p_set_layouts: &layouts,
        push_constant_range_count: 1,
        p_push_constant_ranges: &ranges,
    };
    check("vkCreatePipelineLayout", |e| {
        vk_create_pipeline_layout(e, 1, DEVICE, &info, &VkPipelineLayout(14))
    });
    let sizes = [
        VkDescriptorPoolSize {
            r#type: VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE,
            descriptor_count: 66,
        },
        VkDescriptorPoolSize {
            r#type: VK_DESCRIPTOR_TYPE_SAMPLER,
            descriptor_count: 1,
        },
    ];
    let info = VkDescriptorPoolCreateInfo {
        flags: 0,
        max_sets: 67,
        pool_size_count: 2,
        p_pool_sizes: &sizes,
    };
    check("vkCreateDescriptorPool", |e| {
        vk_create_descriptor_pool(e, 1, DEVICE, &info, &VkDescriptorPool(27))
    });
    let info = VkDescriptorSetAllocateInfo {
        descriptor_pool: VkDescriptorPool(27),
        descriptor_set_count: 2,
        p_set_layouts: &layouts,
    };
    let sets = [VkDescriptorSet(24), VkDescriptorSet(28)];
    check("vkAllocateDescriptorSets", |e| {
        vk_allocate_descriptor_sets(e, 1, DEVICE, &info, &sets)
    });
    check("vkCmdBindDescriptorSets", |e| {
        vk_cmd_bind_descriptor_sets(
            e,
            0,
            BUFFER,
            VK_PIPELINE_BIND_POINT_GRAPHICS,
            VkPipelineLayout(14),
            0,
            2,
            &sets,
            0,
            &[],
        )
    });
}

#[test]
fn pools_recording_and_fences() {
    let info = VkCommandPoolCreateInfo {
        flags: VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
        queue_family_index: 3,
    };
    check("vkCreateCommandPool", |e| {
        vk_create_command_pool(e, 1, DEVICE, &info, &VkCommandPool(20))
    });
    let info = VkCommandBufferBeginInfo {
        flags: VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT,
        p_inheritance_info: None,
    };
    check("vkBeginCommandBuffer", |e| {
        vk_begin_command_buffer(e, 1, BUFFER, &info)
    });
    check("vkCmdBindPipeline", |e| {
        vk_cmd_bind_pipeline(
            e,
            0,
            BUFFER,
            VK_PIPELINE_BIND_POINT_GRAPHICS,
            VkPipeline(15),
        )
    });
    check("vkCmdDraw", |e| vk_cmd_draw(e, 0, BUFFER, 4, 1, 2, 3));
    check("vkCmdEndRenderPass", |e| {
        vk_cmd_end_render_pass(e, 0, BUFFER)
    });
    let regions = [VkBufferImageCopy {
        buffer_offset: 16,
        buffer_row_length: 32,
        buffer_image_height: 8,
        image_subresource: VkImageSubresourceLayers {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_offset: VkOffset3D { x: 1, y: 2, z: 0 },
        image_extent: VkExtent3D {
            width: 30,
            height: 6,
            depth: 1,
        },
    }];
    check("vkCmdCopyBufferToImage", |e| {
        vk_cmd_copy_buffer_to_image(
            e,
            0,
            BUFFER,
            VkBuffer(21),
            VkImage(10),
            VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            1,
            &regions,
        )
    });
    check("vkEndCommandBuffer", |e| {
        vk_end_command_buffer(e, 1, BUFFER)
    });
    let info = VkFenceCreateInfo {
        flags: VK_FENCE_CREATE_SIGNALED_BIT,
    };
    check("vkCreateFence", |e| {
        vk_create_fence(e, 1, DEVICE, &info, &VkFence(19))
    });
}
