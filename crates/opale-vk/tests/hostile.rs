//! Ce qu'un hôte menteur ou un appelant incohérent ne peuvent pas obtenir :
//! un identifiant d'objet remplacé, un compte sans borne, un tableau dont la
//! longueur contredit ce que la commande en dit.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use opale_vk::*;

fn words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

#[test]
fn the_host_cannot_rename_an_object() {
    // Réponse à vkCreateBuffer : type, VK_SUCCESS, pointeur présent, poignée.
    let reply = |id: u32| {
        words(&[
            VK_COMMAND_TYPE_vkCreateBuffer_EXT.cast_unsigned(),
            0,
            1,
            0,
            id,
            0,
        ])
    };
    let mut buffer = VkBuffer(7);
    assert_eq!(
        vk_create_buffer_reply(&mut Decoder::new(&reply(7)), &mut buffer),
        Ok(VK_SUCCESS)
    );
    // L'hôte rend un autre identifiant : refusé, et le nôtre n'a pas bougé.
    assert_eq!(
        vk_create_buffer_reply(&mut Decoder::new(&reply(8)), &mut buffer),
        Err(DecodeError::Handle)
    );
    assert_eq!(buffer, VkBuffer(7));
}

#[test]
fn the_host_cannot_rename_an_object_of_an_array() {
    let reply = |second: u32| {
        words(&[
            VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT.cast_unsigned(),
            0,
            1,
            0,
            2,
            2,
            0,
            2,
            0,
            second,
            0,
        ])
    };
    let mut count = 0;
    let mut devices = [VkPhysicalDevice(2), VkPhysicalDevice(3)];
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply(3)), &mut count, &mut devices),
        Ok(VK_SUCCESS)
    );
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply(9)), &mut count, &mut devices),
        Err(DecodeError::Handle)
    );
    assert_eq!(devices, [VkPhysicalDevice(2), VkPhysicalDevice(3)]);
}

#[test]
fn a_count_from_the_host_is_bounded_even_without_an_array() {
    // Demande du seul compte : pas de tableau dans la réponse.
    let reply = |count: u32| {
        words(&[
            VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT.cast_unsigned(),
            0,
            1,
            0,
            count,
            0,
            0,
        ])
    };
    let mut count = 0;
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply(3)), &mut count, &mut []),
        Ok(VK_SUCCESS)
    );
    assert_eq!(count, 3);
    let most = u32::try_from(MAX_REPLY_COUNT).unwrap();
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply(most)), &mut count, &mut []),
        Ok(VK_SUCCESS)
    );
    for lie in [most + 1, 1 << 20, u32::MAX] {
        assert_eq!(
            vk_enumerate_physical_devices_reply(
                &mut Decoder::new(&reply(lie)),
                &mut count,
                &mut []
            ),
            Err(DecodeError::Count),
            "{lie}"
        );
    }
}

fn encode(
    write: impl FnOnce(&mut Encoder<'_>) -> Result<(), EncodeError>,
) -> Result<(), EncodeError> {
    let mut buffer = [0u8; 1024];
    write(&mut Encoder::new(&mut buffer))
}

#[test]
fn a_shader_module_has_the_size_of_its_code() {
    let code = [1u32, 2, 3];
    let module = VkShaderModule(5);
    let info = |code_size| VkShaderModuleCreateInfo {
        flags: 0,
        code_size,
        p_code: &code,
    };
    assert_eq!(
        encode(|e| vk_create_shader_module(e, 0, VkDevice(4), &info(12), &module)),
        Ok(())
    );
    for wrong in [0, 3, 11, 13, 16] {
        assert_eq!(
            encode(|e| vk_create_shader_module(e, 0, VkDevice(4), &info(wrong), &module)),
            Err(EncodeError::Count),
            "{wrong}"
        );
    }
}

#[test]
fn allocations_have_the_count_their_info_gives() {
    let buffers = [VkCommandBuffer(1), VkCommandBuffer(2)];
    let info = |command_buffer_count| VkCommandBufferAllocateInfo {
        command_pool: VkCommandPool(9),
        level: 0,
        command_buffer_count,
    };
    assert_eq!(
        encode(|e| vk_allocate_command_buffers(e, 0, VkDevice(4), &info(2), &buffers)),
        Ok(())
    );
    assert_eq!(
        encode(|e| vk_allocate_command_buffers(e, 0, VkDevice(4), &info(3), &buffers)),
        Err(EncodeError::Count)
    );

    let layouts = [VkDescriptorSetLayout(6)];
    let sets = [VkDescriptorSet(1), VkDescriptorSet(2)];
    let info = |descriptor_set_count| VkDescriptorSetAllocateInfo {
        descriptor_pool: VkDescriptorPool(9),
        descriptor_set_count,
        p_set_layouts: &layouts,
    };
    assert_eq!(
        encode(|e| vk_allocate_descriptor_sets(e, 0, VkDevice(4), &info(1), &sets)),
        Err(EncodeError::Count)
    );
    assert_eq!(
        encode(|e| vk_allocate_descriptor_sets(e, 0, VkDevice(4), &info(2), &sets)),
        Err(EncodeError::Count),
        "les dispositions aussi sont comptées"
    );
    assert_eq!(
        encode(|e| vk_allocate_descriptor_sets(e, 0, VkDevice(4), &info(1), &sets[..1])),
        Ok(())
    );
}

#[test]
fn a_sample_mask_has_one_word_per_32_samples() {
    let state = |samples, mask: &'static [u32]| {
        let state = VkPipelineMultisampleStateCreateInfo {
            rasterization_samples: samples,
            p_sample_mask: mask,
            ..Default::default()
        };
        encode(|e| state.encode(e))
    };
    // Absent, ou de la bonne taille.
    assert_eq!(state(1, &[]), Ok(()));
    assert_eq!(state(1, &[1]), Ok(()));
    assert_eq!(state(64, &[1, 2]), Ok(()));
    assert_eq!(state(1, &[1, 2]), Err(EncodeError::Count));
    assert_eq!(state(64, &[1]), Err(EncodeError::Count));
}

#[test]
fn the_host_cannot_announce_more_than_the_caller_can_receive() {
    // Deux cartes dans la réponse, une seule place chez l'appelant.
    let reply = words(&[
        VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT.cast_unsigned(),
        0,
        1,
        0,
        2,
        2,
        0,
        2,
        0,
        3,
        0,
    ]);
    let mut count = 0;
    let mut one = [VkPhysicalDevice(2)];
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply), &mut count, &mut one),
        Err(DecodeError::Count)
    );
    // Le compte et le tableau se contredisent.
    let mut lying = reply.clone();
    lying[16] = 1;
    let mut two = [VkPhysicalDevice(2), VkPhysicalDevice(3)];
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&lying), &mut count, &mut two),
        Err(DecodeError::Count)
    );
    // Un tableau annoncé immense : refusé sans rien lire de plus.
    let huge = words(&[
        VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT.cast_unsigned(),
        0,
        u32::MAX,
        u32::MAX,
        17,
        0,
    ]);
    let mut buffers = [VkCommandBuffer(17)];
    assert_eq!(
        vk_allocate_command_buffers_reply(&mut Decoder::new(&huge), &mut buffers),
        Err(DecodeError::Count)
    );
}

#[test]
fn a_fixed_array_has_its_exact_size() {
    // VkPhysicalDeviceMemoryProperties : 32 types de mémoire, ni plus ni
    // moins, quoi qu'en dise l'hôte.
    let mut reply = words(&[
        VK_COMMAND_TYPE_vkGetPhysicalDeviceMemoryProperties_EXT.cast_unsigned(),
        1,
        0,
        2,
    ]);
    let sound = reply.len();
    reply.extend(words(&[32, 0]));
    reply.extend([0u8; 32 * 8]);
    // Un tas annoncé, le tableau des 16 tas, dont il manque la fin.
    reply.extend(words(&[1, 16, 0]));
    reply.extend([0u8; 16 * 12 - 4]);
    let mut properties = VkPhysicalDeviceMemoryProperties::default();
    assert_eq!(
        vk_get_physical_device_memory_properties_reply(&mut Decoder::new(&reply), &mut properties),
        Err(DecodeError::Short),
        "les tas manquent encore"
    );
    for lie in [0u32, 31, 33, u32::MAX] {
        reply[sound..sound + 4].copy_from_slice(&lie.to_le_bytes());
        assert_eq!(
            vk_get_physical_device_memory_properties_reply(
                &mut Decoder::new(&reply),
                &mut properties
            ),
            Err(DecodeError::Count),
            "{lie}"
        );
    }
}

#[test]
fn the_host_cannot_announce_entries_and_send_none_to_a_caller_who_asked_for_them() {
    // Compte annoncé : 2 ; tableau : absent. Admis pour qui n'a demandé que
    // le compte (premier appel), refusé pour qui attend les entrées : sinon
    // l'appelant croirait confirmées des entrées que l'hôte n'a pas données.
    let reply = words(&[
        VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT.cast_unsigned(),
        0,
        1,
        0,
        2,
        0,
        0,
    ]);
    let mut count = 0;
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply), &mut count, &mut []),
        Ok(VK_SUCCESS)
    );
    let mut devices = [VkPhysicalDevice(2), VkPhysicalDevice(3)];
    assert_eq!(
        vk_enumerate_physical_devices_reply(&mut Decoder::new(&reply), &mut count, &mut devices),
        Err(DecodeError::Count)
    );
    // Un tableau sans compte voisin (poignées créées) : toutes, ou refus.
    let reply = words(&[
        VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT.cast_unsigned(),
        0,
        0,
        0,
    ]);
    let mut sets = [VkDescriptorSet(7)];
    assert_eq!(
        vk_allocate_descriptor_sets_reply(&mut Decoder::new(&reply), &mut sets),
        Err(DecodeError::Count)
    );
}
