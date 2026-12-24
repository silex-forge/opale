//! Le premier triangle : rendu par la carte de la machine à travers Venus,
//! relu, et comparé pixel par pixel à une image de référence calculée.

use crate::sys::Mapping;
use crate::venus::Session;
use crate::vtest::{BLOB_FLAG_MAPPABLE, BLOB_TYPE_HOST3D, Result};
use opale_nuanceur::nuanceurs::{FRAGMENT_APLAT_SPV, PUSH_COLOR, PUSH_SIZE, SOMMET_TRIANGLE_SPV};
use opale_venus::ring::Shared;
use opale_vk::*;

/// Côté de l'image, en pixels.
pub const SIDE: u32 = 256;
/// Couleur du fond, `0xAARRGGBB`.
pub const BACKGROUND: u32 = 0xFF33_6699;
/// Couleur du triangle, `0xAARRGGBB`.
pub const FILL: u32 = 0xFFFF_8000;

/// Bornes de ce que l'hôte peut annoncer.
const MAX_DEVICES: u32 = 8;
const MAX_FAMILIES: u32 = 16;
const MAX_ALLOCATION: u64 = 64 << 20;
/// Échéance de l'attente de la barrière, à l'horloge (au pire : elle, plus
/// la lecture en cours, elle-même bornée par le délai de la prise).
const FENCE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(30);

/// L'image de référence : le triangle dont les sommets sont ceux que le
/// nuanceur `sommet-triangle` calcule (`opale_nuanceur::nuanceurs::TRIANGLE`,
/// jugé là-bas contre le nuanceur) — (64 ; 64), (192 ; 64) et (128 ; 192) en
/// pixels sur une image de 256 —, échantillonné au centre de chaque pixel.
///
/// Aucun centre de pixel n'est sur une arête (un essai le vérifie) : la
/// règle de remplissage des arêtes ne joue pas, et l'image attendue d'une
/// carte conforme est celle-ci, exactement.
pub fn reference() -> Vec<u32> {
    let mut pixels = Vec::with_capacity((SIDE * SIDE) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            pixels.push(if edges(x, y).iter().all(|e| *e > 0) {
                FILL
            } else {
                BACKGROUND
            });
        }
    }
    pixels
}

/// Les trois fonctions d'arête au centre du pixel, à l'échelle 2 (les
/// centres sont alors des entiers impairs) ; toutes positives à l'intérieur.
fn edges(x: u32, y: u32) -> [i64; 3] {
    let (px, py) = (i64::from(2 * x + 1), i64::from(2 * y + 1));
    // Les sommets du nuanceur, des coordonnées normalisées aux demi-pixels :
    // (n + 1) × côté. Exact : le côté est une puissance de deux.
    let v = opale_nuanceur::nuanceurs::TRIANGLE.map(|[x, y]| {
        (
            ((x + 1.0) * SIDE as f32) as i64,
            ((y + 1.0) * SIDE as f32) as i64,
        )
    });
    [0, 1, 2].map(|i| {
        let (a, b) = (v[i], v[(i + 1) % 3]);
        (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0)
    })
}

/// Ce que le banc a observé.
pub struct Rendu {
    /// Nom de la carte, tel que l'hôte le donne (borné, assaini).
    pub carte: String,
    /// Sorte de carte (`VkPhysicalDeviceType`).
    pub sorte: i32,
    /// Version de Vulkan de l'instance de l'hôte.
    pub version: u32,
    /// Les pixels relus.
    pub pixels: Vec<u32>,
    /// Commandes Venus exécutées par l'hôte.
    pub commandes: u32,
}

/// Une carte matérielle, par opposition à un rendu logiciel de l'hôte.
pub fn is_hardware(sorte: i32) -> bool {
    [
        VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU,
        VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU,
    ]
    .contains(&sorte)
}

fn ok(what: &str, result: VkResult) -> Result<()> {
    if result == VK_SUCCESS {
        Ok(())
    } else {
        Err(format!("{what} : l'hôte répond {result} (VkResult)"))
    }
}

/// Une couleur `0xAARRGGBB` en flottants rouge, vert, bleu, alpha.
fn floats(color: u32) -> [f32; 4] {
    let [b, g, r, a] = color.to_le_bytes();
    [r, g, b, a].map(|c| f32::from(c) / 255.0)
}

fn words(spv: &[u8]) -> Vec<u32> {
    spv.chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

/// Le premier type de mémoire admis par `bits` qui a toutes les propriétés
/// voulues.
fn memory_type(memory: &VkPhysicalDeviceMemoryProperties, bits: u32, wanted: u32) -> Option<u32> {
    (0..memory.memory_type_count.min(32)).find(|i| {
        bits & (1 << i) != 0 && memory.memory_types[*i as usize].property_flags & wanted == wanted
    })
}

/// Rend le triangle et relit l'image.
#[allow(clippy::too_many_lines)]
pub fn render(s: &mut Session) -> Result<Rendu> {
    // --- Instance et carte.
    let mut version = 0u32;
    let result = s.call(
        "vkEnumerateInstanceVersion",
        |e, f| vk_enumerate_instance_version(e, f, &0),
        |d| vk_enumerate_instance_version_reply(d, &mut version),
    )?;
    ok("vkEnumerateInstanceVersion", result)?;
    if version < (1 << 22 | 1 << 12) {
        return Err(format!(
            "l'hôte n'offre que Vulkan {}.{} : 1.1 au moins est demandé",
            version >> 22,
            version >> 12 & 0x3FF
        ));
    }

    let instance = VkInstance(s.id());
    let app = VkApplicationInfo {
        p_application_name: Some("opale-banc"),
        api_version: 1 << 22 | 1 << 12,
        ..Default::default()
    };
    let info = VkInstanceCreateInfo {
        p_application_info: Some(&app),
        ..Default::default()
    };
    let mut made = instance;
    let result = s.call(
        "vkCreateInstance",
        |e, f| vk_create_instance(e, f, &info, &instance),
        |d| vk_create_instance_reply(d, &mut made),
    )?;
    ok("vkCreateInstance", result)?;

    let mut count = 0u32;
    let result = s.call(
        "vkEnumeratePhysicalDevices (compte)",
        |e, f| vk_enumerate_physical_devices(e, f, instance, &0, &[]),
        |d| vk_enumerate_physical_devices_reply(d, &mut count, &mut []),
    )?;
    ok("vkEnumeratePhysicalDevices (compte)", result)?;
    if count == 0 || count > MAX_DEVICES {
        return Err(format!(
            "l'hôte annonce {count} carte(s) : de 1 à {MAX_DEVICES} attendues"
        ));
    }
    let devices: Vec<VkPhysicalDevice> = (0..count).map(|_| VkPhysicalDevice(s.id())).collect();
    let mut listed = devices.clone();
    let mut got = 0u32;
    let result = s.call(
        "vkEnumeratePhysicalDevices",
        |e, f| vk_enumerate_physical_devices(e, f, instance, &count, &devices),
        |d| vk_enumerate_physical_devices_reply(d, &mut got, &mut listed),
    )?;
    ok("vkEnumeratePhysicalDevices", result)?;
    if got != count {
        return Err(format!(
            "l'hôte annonçait {count} carte(s) et en donne {got}"
        ));
    }

    // La première carte matérielle ; à défaut la première tout court, et
    // l'appelant dit alors que ce n'est pas la carte de la machine.
    let mut found = Vec::new();
    for device in &devices {
        let mut properties = VkPhysicalDeviceProperties::default();
        s.call(
            "vkGetPhysicalDeviceProperties",
            |e, f| {
                vk_get_physical_device_properties(
                    e,
                    f,
                    *device,
                    &VkPhysicalDeviceProperties::default(),
                )
            },
            |d| vk_get_physical_device_properties_reply(d, &mut properties),
        )?;
        let name: String = properties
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
        found.push((*device, name, properties.device_type));
    }
    let pick = found
        .iter()
        .position(|(_, _, sorte)| is_hardware(*sorte))
        .unwrap_or(0);
    let (physical, carte, sorte) = found.swap_remove(pick);

    let mut families = 0u32;
    s.call(
        "vkGetPhysicalDeviceQueueFamilyProperties (compte)",
        |e, f| vk_get_physical_device_queue_family_properties(e, f, physical, &0, &[]),
        |d| vk_get_physical_device_queue_family_properties_reply(d, &mut families, &mut []),
    )?;
    if families == 0 || families > MAX_FAMILIES {
        return Err(format!(
            "l'hôte annonce {families} famille(s) de files : de 1 à {MAX_FAMILIES} attendues"
        ));
    }
    let mut list = vec![VkQueueFamilyProperties::default(); families as usize];
    let blank = list.clone();
    let mut got = 0u32;
    s.call(
        "vkGetPhysicalDeviceQueueFamilyProperties",
        |e, f| vk_get_physical_device_queue_family_properties(e, f, physical, &families, &blank),
        |d| vk_get_physical_device_queue_family_properties_reply(d, &mut got, &mut list),
    )?;
    let family = list
        .iter()
        .take(got.min(families) as usize)
        .position(|q| q.queue_flags & VK_QUEUE_GRAPHICS_BIT != 0 && q.queue_count > 0)
        .ok_or("aucune famille de files graphique")?;
    let family = u32::try_from(family).map_err(|e| e.to_string())?;

    let mut memory = VkPhysicalDeviceMemoryProperties::default();
    s.call(
        "vkGetPhysicalDeviceMemoryProperties",
        |e, f| {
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
    let device = VkDevice(s.id());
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
    let result = s.call(
        "vkCreateDevice",
        |e, f| vk_create_device(e, f, physical, &info, &device),
        |d| vk_create_device_reply(d, &mut made),
    )?;
    ok("vkCreateDevice", result)?;

    let queue = VkQueue(s.id());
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
    s.call(
        "vkGetDeviceQueue2",
        |e, f| vk_get_device_queue2(e, f, device, &info, &queue),
        |d| vk_get_device_queue2_reply(d, &mut made),
    )?;

    // --- Image de rendu.
    let image = VkImage(s.id());
    let info = VkImageCreateInfo {
        image_type: VK_IMAGE_TYPE_2D,
        format: VK_FORMAT_B8G8R8A8_UNORM,
        extent: VkExtent3D {
            width: SIDE,
            height: SIDE,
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
    let mut made = image;
    let result = s.call(
        "vkCreateImage",
        |e, f| vk_create_image(e, f, device, &info, &image),
        |d| vk_create_image_reply(d, &mut made),
    )?;
    ok("vkCreateImage", result)?;
    let mut needs = VkMemoryRequirements::default();
    s.call(
        "vkGetImageMemoryRequirements",
        |e, f| {
            vk_get_image_memory_requirements(e, f, device, image, &VkMemoryRequirements::default())
        },
        |d| vk_get_image_memory_requirements_reply(d, &mut needs),
    )?;
    if needs.size == 0 || needs.size > MAX_ALLOCATION {
        return Err(format!(
            "l'hôte demande {} octets pour l'image : hors bornes",
            needs.size
        ));
    }
    let kind = memory_type(
        &memory,
        needs.memory_type_bits,
        VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
    )
    .or_else(|| memory_type(&memory, needs.memory_type_bits, 0))
    .ok_or("aucun type de mémoire pour l'image")?;
    let image_memory = VkDeviceMemory(s.id());
    let info = VkMemoryAllocateInfo {
        p_next: None,
        allocation_size: needs.size,
        memory_type_index: kind,
    };
    let mut made = image_memory;
    let result = s.call(
        "vkAllocateMemory (image)",
        |e, f| vk_allocate_memory(e, f, device, &info, &image_memory),
        |d| vk_allocate_memory_reply(d, &mut made),
    )?;
    ok("vkAllocateMemory (image)", result)?;
    let result = s.call(
        "vkBindImageMemory",
        |e, f| vk_bind_image_memory(e, f, device, image, image_memory, 0),
        vk_bind_image_memory_reply,
    )?;
    ok("vkBindImageMemory", result)?;

    let view = VkImageView(s.id());
    let info = VkImageViewCreateInfo {
        image,
        view_type: VK_IMAGE_VIEW_TYPE_2D,
        format: VK_FORMAT_B8G8R8A8_UNORM,
        subresource_range: VkImageSubresourceRange {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..Default::default()
    };
    let mut made = view;
    let result = s.call(
        "vkCreateImageView",
        |e, f| vk_create_image_view(e, f, device, &info, &view),
        |d| vk_create_image_view_reply(d, &mut made),
    )?;
    ok("vkCreateImageView", result)?;

    // --- Passe de rendu : efface, garde, laisse l'image prête à être lue.
    let render_pass = VkRenderPass(s.id());
    let attachments = [VkAttachmentDescription {
        format: VK_FORMAT_B8G8R8A8_UNORM,
        samples: VK_SAMPLE_COUNT_1_BIT,
        load_op: VK_ATTACHMENT_LOAD_OP_CLEAR,
        store_op: VK_ATTACHMENT_STORE_OP_STORE,
        stencil_load_op: 2,  // VK_ATTACHMENT_LOAD_OP_DONT_CARE
        stencil_store_op: 1, // VK_ATTACHMENT_STORE_OP_DONT_CARE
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
    let mut made = render_pass;
    let result = s.call(
        "vkCreateRenderPass",
        |e, f| vk_create_render_pass(e, f, device, &info, &render_pass),
        |d| vk_create_render_pass_reply(d, &mut made),
    )?;
    ok("vkCreateRenderPass", result)?;

    let framebuffer = VkFramebuffer(s.id());
    let views = [view];
    let info = VkFramebufferCreateInfo {
        render_pass,
        attachment_count: 1,
        p_attachments: &views,
        width: SIDE,
        height: SIDE,
        layers: 1,
        ..Default::default()
    };
    let mut made = framebuffer;
    let result = s.call(
        "vkCreateFramebuffer",
        |e, f| vk_create_framebuffer(e, f, device, &info, &framebuffer),
        |d| vk_create_framebuffer_reply(d, &mut made),
    )?;
    ok("vkCreateFramebuffer", result)?;

    // --- Nuanceurs d'Opale et pipeline.
    let mut modules = [VkShaderModule(0); 2];
    for (module, (name, spv)) in modules.iter_mut().zip([
        ("sommet-triangle", SOMMET_TRIANGLE_SPV),
        ("fragment-aplat", FRAGMENT_APLAT_SPV),
    ]) {
        *module = VkShaderModule(s.id());
        let code = words(spv);
        let info = VkShaderModuleCreateInfo {
            flags: 0,
            code_size: spv.len() as u64,
            p_code: &code,
        };
        let what = format!("vkCreateShaderModule ({name})");
        let mut made = *module;
        let result = s.call(
            &what,
            |e, f| vk_create_shader_module(e, f, device, &info, module),
            |d| vk_create_shader_module_reply(d, &mut made),
        )?;
        ok(&what, result)?;
    }

    let layout = VkPipelineLayout(s.id());
    let ranges = [VkPushConstantRange {
        stage_flags: VK_SHADER_STAGE_FRAGMENT_BIT,
        offset: 0,
        size: PUSH_SIZE,
    }];
    let info = VkPipelineLayoutCreateInfo {
        push_constant_range_count: 1,
        p_push_constant_ranges: &ranges,
        ..Default::default()
    };
    let mut made = layout;
    let result = s.call(
        "vkCreatePipelineLayout",
        |e, f| vk_create_pipeline_layout(e, f, device, &info, &layout),
        |d| vk_create_pipeline_layout_reply(d, &mut made),
    )?;
    ok("vkCreatePipelineLayout", result)?;

    let pipeline = VkPipeline(s.id());
    let stages = [
        VkPipelineShaderStageCreateInfo {
            stage: VK_SHADER_STAGE_VERTEX_BIT,
            module: modules[0],
            p_name: Some("main"),
            ..Default::default()
        },
        VkPipelineShaderStageCreateInfo {
            stage: VK_SHADER_STAGE_FRAGMENT_BIT,
            module: modules[1],
            p_name: Some("main"),
            ..Default::default()
        },
    ];
    let vertex_input = VkPipelineVertexInputStateCreateInfo::default();
    let assembly = VkPipelineInputAssemblyStateCreateInfo {
        topology: VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
        ..Default::default()
    };
    let area = VkRect2D {
        offset: VkOffset2D { x: 0, y: 0 },
        extent: VkExtent2D {
            width: SIDE,
            height: SIDE,
        },
    };
    let viewports = [VkViewport {
        x: 0.0,
        y: 0.0,
        width: SIDE as f32,
        height: SIDE as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let scissors = [area];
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
    // Le mélange d'Opale : couleurs prémultipliées, « source par-dessus ».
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
        p_color_blend_state: Some(&blend),
        layout,
        render_pass,
        subpass: 0,
        base_pipeline_index: -1,
        ..Default::default()
    }];
    let mut made = [pipeline];
    let result = s.call(
        "vkCreateGraphicsPipelines",
        |e, f| {
            vk_create_graphics_pipelines(e, f, device, VkPipelineCache(0), 1, &infos, &[pipeline])
        },
        |d| vk_create_graphics_pipelines_reply(d, &mut made),
    )?;
    ok("vkCreateGraphicsPipelines", result)?;

    // --- Tampon de relecture, dans une mémoire que l'outil peut projeter.
    let bytes = u64::from(SIDE) * u64::from(SIDE) * 4;
    let buffer = VkBuffer(s.id());
    let info = VkBufferCreateInfo {
        size: bytes,
        usage: VK_BUFFER_USAGE_TRANSFER_DST_BIT,
        sharing_mode: VK_SHARING_MODE_EXCLUSIVE,
        ..Default::default()
    };
    let mut made = buffer;
    let result = s.call(
        "vkCreateBuffer",
        |e, f| vk_create_buffer(e, f, device, &info, &buffer),
        |d| vk_create_buffer_reply(d, &mut made),
    )?;
    ok("vkCreateBuffer", result)?;
    let mut needs = VkMemoryRequirements::default();
    s.call(
        "vkGetBufferMemoryRequirements",
        |e, f| {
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
    if needs.size < bytes || needs.size > MAX_ALLOCATION {
        return Err(format!(
            "l'hôte demande {} octets pour un tampon de {bytes} : hors bornes",
            needs.size
        ));
    }
    let visible = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
    let kind = memory_type(&memory, needs.memory_type_bits, visible)
        .ok_or("aucun type de mémoire visible et cohérent pour la relecture")?;
    let buffer_memory = VkDeviceMemory(s.id());
    let info = VkMemoryAllocateInfo {
        p_next: None,
        allocation_size: needs.size,
        memory_type_index: kind,
    };
    let mut made = buffer_memory;
    let result = s.call(
        "vkAllocateMemory (relecture)",
        |e, f| vk_allocate_memory(e, f, device, &info, &buffer_memory),
        |d| vk_allocate_memory_reply(d, &mut made),
    )?;
    ok("vkAllocateMemory (relecture)", result)?;
    let result = s.call(
        "vkBindBufferMemory",
        |e, f| vk_bind_buffer_memory(e, f, device, buffer, buffer_memory, 0),
        vk_bind_buffer_memory_reply,
    )?;
    ok("vkBindBufferMemory", result)?;
    let (_, fd) = s.vtest().create_blob(
        BLOB_TYPE_HOST3D,
        BLOB_FLAG_MAPPABLE,
        needs.size,
        buffer_memory.0,
    )?;
    let size = usize::try_from(needs.size).map_err(|e| e.to_string())?;
    let mut readback =
        Mapping::card(&fd, size).map_err(|e| format!("mémoire de relecture : {e}"))?;
    // Un motif que ni le fond ni le triangle ne peuvent donner : si la carte
    // n'écrit rien, l'image relue ne peut pas passer pour bonne.
    readback
        .write(0, &vec![0x5A; bytes as usize])
        .ok_or("mémoire de relecture trop petite")?;

    // --- Enregistrement : efface, dessine, copie vers le tampon.
    let pool = VkCommandPool(s.id());
    let info = VkCommandPoolCreateInfo {
        flags: 0,
        queue_family_index: family,
    };
    let mut made = pool;
    let result = s.call(
        "vkCreateCommandPool",
        |e, f| vk_create_command_pool(e, f, device, &info, &pool),
        |d| vk_create_command_pool_reply(d, &mut made),
    )?;
    ok("vkCreateCommandPool", result)?;
    let commands = VkCommandBuffer(s.id());
    let info = VkCommandBufferAllocateInfo {
        command_pool: pool,
        level: VK_COMMAND_BUFFER_LEVEL_PRIMARY,
        command_buffer_count: 1,
    };
    let mut made = [commands];
    let result = s.call(
        "vkAllocateCommandBuffers",
        |e, f| vk_allocate_command_buffers(e, f, device, &info, &[commands]),
        |d| vk_allocate_command_buffers_reply(d, &mut made),
    )?;
    ok("vkAllocateCommandBuffers", result)?;

    let info = VkCommandBufferBeginInfo::default();
    let result = s.call(
        "vkBeginCommandBuffer",
        |e, f| vk_begin_command_buffer(e, f, commands, &info),
        vk_begin_command_buffer_reply,
    )?;
    ok("vkBeginCommandBuffer", result)?;
    let clears = [VkClearValue::Color(VkClearColorValue::Float32(floats(
        BACKGROUND,
    )))];
    let info = VkRenderPassBeginInfo {
        render_pass,
        framebuffer,
        render_area: area,
        clear_value_count: 1,
        p_clear_values: &clears,
    };
    s.run("vkCmdBeginRenderPass", |e, f| {
        vk_cmd_begin_render_pass(e, f, commands, &info, VK_SUBPASS_CONTENTS_INLINE)
    })?;
    s.run("vkCmdBindPipeline", |e, f| {
        vk_cmd_bind_pipeline(e, f, commands, VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline)
    })?;
    let mut push = vec![0u8; PUSH_SIZE as usize];
    let color: Vec<u8> = floats(FILL).iter().flat_map(|c| c.to_le_bytes()).collect();
    push[usize::from(PUSH_COLOR)..usize::from(PUSH_COLOR) + 16].copy_from_slice(&color);
    s.run("vkCmdPushConstants", |e, f| {
        vk_cmd_push_constants(
            e,
            f,
            commands,
            layout,
            VK_SHADER_STAGE_FRAGMENT_BIT,
            0,
            PUSH_SIZE,
            &push,
        )
    })?;
    s.run("vkCmdDraw", |e, f| vk_cmd_draw(e, f, commands, 3, 1, 0, 0))?;
    s.run("vkCmdEndRenderPass", |e, f| {
        vk_cmd_end_render_pass(e, f, commands)
    })?;
    let regions = [VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers {
            aspect_mask: VK_IMAGE_ASPECT_COLOR_BIT,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_extent: VkExtent3D {
            width: SIDE,
            height: SIDE,
            depth: 1,
        },
        ..Default::default()
    }];
    s.run("vkCmdCopyImageToBuffer", |e, f| {
        vk_cmd_copy_image_to_buffer(
            e,
            f,
            commands,
            image,
            VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            buffer,
            1,
            &regions,
        )
    })?;
    // La barrière levée ne rend pas les écritures de la carte visibles à
    // l'hôte (spécification Vulkan, « Fences », note) : une barrière de
    // mémoire vers la lecture par l'hôte le fait.
    let barriers = [VkBufferMemoryBarrier {
        src_access_mask: VK_ACCESS_TRANSFER_WRITE_BIT,
        dst_access_mask: VK_ACCESS_HOST_READ_BIT,
        src_queue_family_index: u32::MAX,
        dst_queue_family_index: u32::MAX,
        buffer,
        offset: 0,
        size: u64::MAX,
    }];
    s.run("vkCmdPipelineBarrier", |e, f| {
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
    })?;
    let result = s.call(
        "vkEndCommandBuffer",
        |e, f| vk_end_command_buffer(e, f, commands),
        vk_end_command_buffer_reply,
    )?;
    ok("vkEndCommandBuffer", result)?;

    // --- Soumission, puis attente bornée par la barrière.
    let fence = VkFence(s.id());
    let info = VkFenceCreateInfo::default();
    let mut made = fence;
    let result = s.call(
        "vkCreateFence",
        |e, f| vk_create_fence(e, f, device, &info, &fence),
        |d| vk_create_fence_reply(d, &mut made),
    )?;
    ok("vkCreateFence", result)?;
    let buffers = [commands];
    let submits = [VkSubmitInfo {
        command_buffer_count: 1,
        p_command_buffers: &buffers,
        ..Default::default()
    }];
    let result = s.call(
        "vkQueueSubmit",
        |e, f| vk_queue_submit(e, f, queue, 1, &submits, fence),
        vk_queue_submit_reply,
    )?;
    ok("vkQueueSubmit", result)?;
    // L'échéance est à l'horloge : compter les essais ne bornerait rien,
    // chaque lecture de la barrière pouvant elle-même durer.
    let start = std::time::Instant::now();
    loop {
        let status = s.call(
            "vkGetFenceStatus",
            |e, f| vk_get_fence_status(e, f, device, fence),
            vk_get_fence_status_reply,
        )?;
        if status == VK_SUCCESS {
            break;
        }
        if status != VK_NOT_READY {
            return Err(format!(
                "vkGetFenceStatus : l'hôte répond {status} (VkResult)"
            ));
        }
        if start.elapsed() > FENCE_DEADLINE {
            return Err(format!(
                "la carte n'a pas fini le rendu en {FENCE_DEADLINE:?}"
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    // --- Relecture : une copie, hors de la mémoire partagée.
    let mut raw = vec![0u8; bytes as usize];
    readback
        .read(0, &mut raw)
        .ok_or("mémoire de relecture trop petite")?;
    let pixels = raw
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    Ok(Rendu {
        carte,
        sorte,
        version,
        pixels,
        commandes: s.commands(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_pixel_centre_lies_on_an_edge() {
        for y in 0..SIDE {
            for x in 0..SIDE {
                assert!(edges(x, y).iter().all(|e| *e != 0), "({x}, {y})");
            }
        }
    }

    #[test]
    fn the_reference_is_the_triangle_of_the_shader() {
        let image = reference();
        let at = |x: u32, y: u32| image[(y * SIDE + x) as usize];
        assert_eq!(image.len(), 65_536);
        // Les sommets viennent du nuanceur : (64 ; 64), (192 ; 64),
        // (128 ; 192) en pixels, soit le double en demi-pixels.
        assert_eq!(edges(0, 0).len(), 3);
        assert_eq!(
            opale_nuanceur::nuanceurs::TRIANGLE
                .map(|[x, y]| ((x + 1.0) * 128.0, (y + 1.0) * 128.0)),
            [(64.0, 64.0), (192.0, 64.0), (128.0, 192.0)]
        );
        // L'aire du triangle : base 128, hauteur 128.
        assert_eq!(image.iter().filter(|p| **p == FILL).count(), 8192);
        assert_eq!(
            image.iter().filter(|p| **p == BACKGROUND).count(),
            65_536 - 8192
        );
        // La base est en haut (y vers le bas), la pointe en bas.
        assert_eq!(
            (at(63, 64), at(64, 64), at(191, 64), at(192, 64)),
            (BACKGROUND, FILL, FILL, BACKGROUND)
        );
        assert_eq!(at(64, 63), BACKGROUND);
        // L'avant-dernière ligne du triangle n'a plus que deux pixels ; la
        // dernière (y = 191) n'en a aucun : son centre est sous les arêtes.
        assert_eq!(
            (at(126, 190), at(127, 190), at(128, 190), at(129, 190)),
            (BACKGROUND, FILL, FILL, BACKGROUND)
        );
        assert!((0..SIDE).all(|x| at(x, 191) == BACKGROUND));
        // Symétrique autour de la colonne du milieu.
        for y in 0..SIDE {
            for x in 0..SIDE {
                assert_eq!(at(x, y), at(SIDE - 1 - x, y));
            }
        }
    }

    #[test]
    fn colours_are_exact_in_eight_bits() {
        // Chaque composante envoyée à la carte, remise sur 8 bits, redonne
        // l'octet de départ : la comparaison exacte est légitime.
        for color in [BACKGROUND, FILL] {
            let [r, g, b, a] = floats(color).map(|c| (c * 255.0).round() as u32);
            assert_eq!(a << 24 | r << 16 | g << 8 | b, color);
            for c in floats(color) {
                let scaled = c * 255.0;
                assert!(
                    (scaled - scaled.round()).abs() < 0.01,
                    "pas près d'une demi-valeur"
                );
            }
        }
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn memory_types_are_picked_among_the_allowed_ones() {
        let mut memory = VkPhysicalDeviceMemoryProperties::default();
        memory.memory_type_count = 3;
        memory.memory_types[0].property_flags = 1;
        memory.memory_types[1].property_flags = 2 | 4;
        memory.memory_types[2].property_flags = 1 | 2 | 4;
        assert_eq!(memory_type(&memory, 0b111, 2 | 4), Some(1));
        assert_eq!(memory_type(&memory, 0b100, 2 | 4), Some(2));
        assert_eq!(memory_type(&memory, 0b001, 2 | 4), None);
        // Un hôte qui annonce plus de types que la structure n'en porte.
        memory.memory_type_count = u32::MAX;
        assert_eq!(memory_type(&memory, u32::MAX, 8), None);
    }
}
