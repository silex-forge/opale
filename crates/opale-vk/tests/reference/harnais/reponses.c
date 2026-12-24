/* Réponses de référence : les encodeurs de réponses engendrés par
 * venus-protocol pour le serveur (vn_protocol.py --renderer, révision
 * c26b440a) appliqués à des valeurs fixes. Sortie : « nom hexadécimal ».
 * Ce sont les octets qu'un hôte honnête écrit ; opale-vk doit les lire. */
#include <stdio.h>
#include "vn_protocol_renderer.h"

#define H(T, id) ((T)(uintptr_t)(id))
static struct vkr_cs_encoder storage;
static struct vn_cs_encoder *enc = (struct vn_cs_encoder *)&storage;
static void dump(const char *name)
{
    printf("%s ", name);
    for (size_t i = 0; i < storage.len; i++) printf("%02x", storage.buf[i]);
    printf("\n");
    storage.len = 0;
}

/* Une commande qui ne rend qu'un résultat. */
#define RESULT(name, value) { struct vn_command_##name args = { .ret = (value) }; vn_encode_##name##_reply(enc, &args); dump(#name); }
/* Une commande qui crée un objet : résultat et poignée. */
#define CREATE(name, T, field, id, value) { T object = H(T, id); struct vn_command_##name args = { .ret = (value), .field = &object }; \
    vn_encode_##name##_reply(enc, &args); dump(#name); }

int main(void)
{
    RESULT(vkBeginCommandBuffer, VK_ERROR_OUT_OF_HOST_MEMORY)
    RESULT(vkBindBufferMemory, VK_ERROR_OUT_OF_DEVICE_MEMORY)
    RESULT(vkBindImageMemory, VK_SUCCESS)
    RESULT(vkEndCommandBuffer, VK_ERROR_OUT_OF_HOST_MEMORY)
    RESULT(vkGetFenceStatus, VK_NOT_READY)
    RESULT(vkQueueSubmit, VK_ERROR_DEVICE_LOST)
    RESULT(vkResetFences, VK_ERROR_OUT_OF_DEVICE_MEMORY)

    CREATE(vkAllocateMemory, VkDeviceMemory, pMemory, 9, VK_SUCCESS)
    CREATE(vkCreateBuffer, VkBuffer, pBuffer, 21, VK_SUCCESS)
    CREATE(vkCreateCommandPool, VkCommandPool, pCommandPool, 20, VK_SUCCESS)
    CREATE(vkCreateDescriptorPool, VkDescriptorPool, pDescriptorPool, 27, VK_SUCCESS)
    CREATE(vkCreateDescriptorSetLayout, VkDescriptorSetLayout, pSetLayout, 25, VK_SUCCESS)
    CREATE(vkCreateDevice, VkDevice, pDevice, 4, VK_ERROR_FEATURE_NOT_PRESENT)
    CREATE(vkCreateFence, VkFence, pFence, 19, VK_SUCCESS)
    CREATE(vkCreateFramebuffer, VkFramebuffer, pFramebuffer, 16, VK_SUCCESS)
    CREATE(vkCreateImage, VkImage, pImage, 10, VK_ERROR_OUT_OF_DEVICE_MEMORY)
    CREATE(vkCreateImageView, VkImageView, pView, 23, VK_SUCCESS)
    CREATE(vkCreateInstance, VkInstance, pInstance, 1, VK_ERROR_INCOMPATIBLE_DRIVER)
    CREATE(vkCreatePipelineLayout, VkPipelineLayout, pPipelineLayout, 14, VK_SUCCESS)
    CREATE(vkCreateRenderPass, VkRenderPass, pRenderPass, 12, VK_SUCCESS)
    CREATE(vkCreateSampler, VkSampler, pSampler, 22, VK_SUCCESS)
    CREATE(vkCreateShaderModule, VkShaderModule, pShaderModule, 11, VK_SUCCESS)
    {
        VkQueue queue = H(VkQueue, 18);
        struct vn_command_vkGetDeviceQueue2 args = { .pQueue = &queue };
        vn_encode_vkGetDeviceQueue2_reply(enc, &args);
        dump("vkGetDeviceQueue2");
    }
    {
        VkCommandBuffer buffers[2] = { H(VkCommandBuffer, 17), H(VkCommandBuffer, 29) };
        const VkCommandBufferAllocateInfo info = { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, .commandBufferCount = 2 };
        struct vn_command_vkAllocateCommandBuffers args = { .ret = VK_SUCCESS, .pAllocateInfo = &info, .pCommandBuffers = buffers };
        vn_encode_vkAllocateCommandBuffers_reply(enc, &args);
        dump("vkAllocateCommandBuffers");
    }
    {
        VkDescriptorSet sets[2] = { H(VkDescriptorSet, 24), H(VkDescriptorSet, 28) };
        const VkDescriptorSetAllocateInfo info = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO, .descriptorSetCount = 2 };
        struct vn_command_vkAllocateDescriptorSets args = { .ret = VK_SUCCESS, .pAllocateInfo = &info, .pDescriptorSets = sets };
        vn_encode_vkAllocateDescriptorSets_reply(enc, &args);
        dump("vkAllocateDescriptorSets");
    }
    {
        VkPipeline pipelines[2] = { H(VkPipeline, 15), H(VkPipeline, 30) };
        struct vn_command_vkCreateGraphicsPipelines args = { .ret = VK_SUCCESS, .createInfoCount = 2, .pPipelines = pipelines };
        vn_encode_vkCreateGraphicsPipelines_reply(enc, &args);
        dump("vkCreateGraphicsPipelines");
    }
    {
        uint32_t version = VK_MAKE_API_VERSION(0, 1, 3, 7);
        struct vn_command_vkEnumerateInstanceVersion args = { .ret = VK_SUCCESS, .pApiVersion = &version };
        vn_encode_vkEnumerateInstanceVersion_reply(enc, &args);
        dump("vkEnumerateInstanceVersion");
    }
    {
        uint32_t count = 2;
        VkPhysicalDevice devices[2] = { H(VkPhysicalDevice, 2), H(VkPhysicalDevice, 3) };
        struct vn_command_vkEnumeratePhysicalDevices args = { .ret = VK_INCOMPLETE, .pPhysicalDeviceCount = &count, .pPhysicalDevices = devices };
        vn_encode_vkEnumeratePhysicalDevices_reply(enc, &args);
        dump("vkEnumeratePhysicalDevices");
        args.pPhysicalDevices = NULL;
        args.ret = VK_SUCCESS;
        vn_encode_vkEnumeratePhysicalDevices_reply(enc, &args);
        dump("vkEnumeratePhysicalDevices.compte");
    }
    {
        VkMemoryRequirements requirements = { .size = 0x12345, .alignment = 4096, .memoryTypeBits = 0x8a };
        struct vn_command_vkGetBufferMemoryRequirements buffer = { .pMemoryRequirements = &requirements };
        vn_encode_vkGetBufferMemoryRequirements_reply(enc, &buffer);
        dump("vkGetBufferMemoryRequirements");
        requirements.size = 0x400000; requirements.alignment = 65536; requirements.memoryTypeBits = 0x3;
        struct vn_command_vkGetImageMemoryRequirements image = { .pMemoryRequirements = &requirements };
        vn_encode_vkGetImageMemoryRequirements_reply(enc, &image);
        dump("vkGetImageMemoryRequirements");
    }
    {
        VkPhysicalDeviceMemoryProperties properties = { .memoryTypeCount = 2, .memoryHeapCount = 2 };
        properties.memoryTypes[0] = (VkMemoryType){ 0x7, 1 };
        properties.memoryTypes[1] = (VkMemoryType){ 0x1, 0 };
        properties.memoryHeaps[0] = (VkMemoryHeap){ 0x100000000ull, 1 };
        properties.memoryHeaps[1] = (VkMemoryHeap){ 0x10000000ull, 0 };
        struct vn_command_vkGetPhysicalDeviceMemoryProperties args = { .pMemoryProperties = &properties };
        vn_encode_vkGetPhysicalDeviceMemoryProperties_reply(enc, &args);
        dump("vkGetPhysicalDeviceMemoryProperties");
    }
    {
        VkPhysicalDeviceProperties properties = { .apiVersion = VK_MAKE_API_VERSION(0, 1, 3, 7), .driverVersion = 0x11,
            .vendorID = 0x8086, .deviceID = 0x7d51, .deviceType = VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU,
            .deviceName = "carte d'essai" };
        for (int i = 0; i < VK_UUID_SIZE; i++) properties.pipelineCacheUUID[i] = (uint8_t)(0xa0 + i);
        properties.limits.maxImageDimension2D = 16384;
        properties.limits.maxPushConstantsSize = 256;
        properties.limits.maxSamplerAnisotropy = 16.0f;
        properties.limits.maxViewportDimensions[0] = 16384; properties.limits.maxViewportDimensions[1] = 8192;
        properties.limits.pointSizeRange[0] = 0.125f; properties.limits.pointSizeRange[1] = 255.875f;
        properties.limits.nonCoherentAtomSize = 64;
        properties.sparseProperties.residencyNonResidentStrict = VK_TRUE;
        struct vn_command_vkGetPhysicalDeviceProperties args = { .pProperties = &properties };
        vn_encode_vkGetPhysicalDeviceProperties_reply(enc, &args);
        dump("vkGetPhysicalDeviceProperties");
    }
    {
        uint32_t count = 2;
        VkQueueFamilyProperties families[2] = { { 0xf, 1, 36, { 1, 1, 1 } }, { 0x4, 2, 0, { 8, 8, 8 } } };
        struct vn_command_vkGetPhysicalDeviceQueueFamilyProperties args = { .pQueueFamilyPropertyCount = &count, .pQueueFamilyProperties = families };
        vn_encode_vkGetPhysicalDeviceQueueFamilyProperties_reply(enc, &args);
        dump("vkGetPhysicalDeviceQueueFamilyProperties");
        args.pQueueFamilyProperties = NULL;
        vn_encode_vkGetPhysicalDeviceQueueFamilyProperties_reply(enc, &args);
        dump("vkGetPhysicalDeviceQueueFamilyProperties.compte");
    }
    return 0;
}
