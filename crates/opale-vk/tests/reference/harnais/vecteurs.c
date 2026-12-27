/* Flux de référence : les encodeurs engendrés par venus-protocol (vn_protocol.py,
 * révision c26b440a) appliqués à des valeurs fixes. Sortie : « nom hexadécimal ». */
#include <stdio.h>
#include "vn_protocol_driver.h"

#define H(T, id) ((T)(uintptr_t)(id))
static struct vn_cs_encoder enc;
static void dump(const char *name)
{
    printf("%s ", name);
    for (size_t i = 0; i < enc.len; i++) printf("%02x", enc.buf[i]);
    printf("\n");
    enc.len = 0;
}

int main(void)
{
    {
        const VkApplicationInfo app = { .sType = VK_STRUCTURE_TYPE_APPLICATION_INFO, .pApplicationName = "opale",
            .applicationVersion = 1, .apiVersion = VK_API_VERSION_1_1 };
        const VkInstanceCreateInfo info = { .sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, .pApplicationInfo = &app };
        VkInstance instance = H(VkInstance, 1);
        vn_encode_vkCreateInstance(&enc, 1, &info, NULL, &instance);
        dump("vkCreateInstance");
    }
    {
        uint32_t count = 2;
        VkPhysicalDevice devices[2] = { H(VkPhysicalDevice, 2), H(VkPhysicalDevice, 3) };
        vn_encode_vkEnumeratePhysicalDevices(&enc, 1, H(VkInstance, 1), &count, devices);
        dump("vkEnumeratePhysicalDevices");
        vn_encode_vkEnumeratePhysicalDevices(&enc, 1, H(VkInstance, 1), &count, NULL);
        dump("vkEnumeratePhysicalDevices.compte");
    }
    {
        VkPhysicalDeviceMemoryProperties props = { 0 };
        vn_encode_vkGetPhysicalDeviceMemoryProperties(&enc, 1, H(VkPhysicalDevice, 2), &props);
        dump("vkGetPhysicalDeviceMemoryProperties");
        VkPhysicalDeviceProperties p = { 0 };
        vn_encode_vkGetPhysicalDeviceProperties(&enc, 1, H(VkPhysicalDevice, 2), &p);
        dump("vkGetPhysicalDeviceProperties");
        uint32_t version = 0;
        vn_encode_vkEnumerateInstanceVersion(&enc, 1, &version);
        dump("vkEnumerateInstanceVersion");
    }
    {
        const float priority = 1.0f;
        const VkDeviceQueueCreateInfo queue = { .sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
            .queueFamilyIndex = 0, .queueCount = 1, .pQueuePriorities = &priority };
        const char *extensions[] = { "VK_KHR_a", "VK_EXT_bcd" };
        const VkDeviceCreateInfo info = { .sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, .queueCreateInfoCount = 1,
            .pQueueCreateInfos = &queue, .enabledExtensionCount = 2, .ppEnabledExtensionNames = extensions };
        VkDevice device = H(VkDevice, 4);
        vn_encode_vkCreateDevice(&enc, 1, H(VkPhysicalDevice, 2), &info, NULL, &device);
        dump("vkCreateDevice");
    }
    {
        const VkExportMemoryAllocateInfo export = { .sType = VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO,
            .handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_DMA_BUF_BIT_EXT };
        const VkMemoryAllocateInfo info = { .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, .pNext = &export,
            .allocationSize = 0x100000, .memoryTypeIndex = 3 };
        VkDeviceMemory memory = H(VkDeviceMemory, 9);
        vn_encode_vkAllocateMemory(&enc, 1, H(VkDevice, 4), &info, NULL, &memory);
        dump("vkAllocateMemory.export");
    }
    {
        const VkImageCreateInfo info = { .sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO, .imageType = VK_IMAGE_TYPE_2D,
            .format = VK_FORMAT_B8G8R8A8_UNORM, .extent = { 256, 256, 1 }, .mipLevels = 1, .arrayLayers = 1,
            .samples = VK_SAMPLE_COUNT_1_BIT, .tiling = VK_IMAGE_TILING_OPTIMAL,
            .usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
            .sharingMode = VK_SHARING_MODE_EXCLUSIVE, .initialLayout = VK_IMAGE_LAYOUT_UNDEFINED };
        VkImage image = H(VkImage, 10);
        vn_encode_vkCreateImage(&enc, 1, H(VkDevice, 4), &info, NULL, &image);
        dump("vkCreateImage");
    }
    {
        const uint32_t code[3] = { 0x07230203, 0x00010000, 0xdeadbeef };
        const VkShaderModuleCreateInfo info = { .sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
            .codeSize = sizeof(code), .pCode = code };
        VkShaderModule module = H(VkShaderModule, 11);
        vn_encode_vkCreateShaderModule(&enc, 1, H(VkDevice, 4), &info, NULL, &module);
        dump("vkCreateShaderModule");
    }
    {
        const VkAttachmentDescription attachment = { .format = VK_FORMAT_B8G8R8A8_UNORM, .samples = VK_SAMPLE_COUNT_1_BIT,
            .loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR, .storeOp = VK_ATTACHMENT_STORE_OP_STORE,
            .stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE, .stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE,
            .initialLayout = VK_IMAGE_LAYOUT_UNDEFINED, .finalLayout = VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL };
        const VkAttachmentReference color = { 0, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL };
        const VkSubpassDescription subpass = { .pipelineBindPoint = VK_PIPELINE_BIND_POINT_GRAPHICS,
            .colorAttachmentCount = 1, .pColorAttachments = &color };
        const VkRenderPassCreateInfo info = { .sType = VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO, .attachmentCount = 1,
            .pAttachments = &attachment, .subpassCount = 1, .pSubpasses = &subpass };
        VkRenderPass pass = H(VkRenderPass, 12);
        vn_encode_vkCreateRenderPass(&enc, 1, H(VkDevice, 4), &info, NULL, &pass);
        dump("vkCreateRenderPass");
    }
    {
        const VkPipelineShaderStageCreateInfo stages[2] = {
            { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_VERTEX_BIT,
              .module = H(VkShaderModule, 11), .pName = "main" },
            { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_FRAGMENT_BIT,
              .module = H(VkShaderModule, 13), .pName = "main" },
        };
        const VkPipelineVertexInputStateCreateInfo vertex = { .sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO };
        const VkPipelineInputAssemblyStateCreateInfo assembly = { .sType = VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO,
            .topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST };
        const VkViewport viewport = { 0.0f, 0.0f, 256.0f, 256.0f, 0.0f, 1.0f };
        const VkRect2D scissor = { { 0, 0 }, { 256, 256 } };
        const VkPipelineViewportStateCreateInfo viewports = { .sType = VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            .viewportCount = 1, .pViewports = &viewport, .scissorCount = 1, .pScissors = &scissor };
        const VkPipelineRasterizationStateCreateInfo raster = { .sType = VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO,
            .polygonMode = VK_POLYGON_MODE_FILL, .cullMode = VK_CULL_MODE_NONE, .frontFace = VK_FRONT_FACE_CLOCKWISE, .lineWidth = 1.0f };
        const VkPipelineMultisampleStateCreateInfo multisample = { .sType = VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
            .rasterizationSamples = VK_SAMPLE_COUNT_1_BIT };
        const VkPipelineColorBlendAttachmentState attachment = { .blendEnable = VK_TRUE,
            .srcColorBlendFactor = VK_BLEND_FACTOR_ONE, .dstColorBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            .colorBlendOp = VK_BLEND_OP_ADD, .srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE,
            .dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, .alphaBlendOp = VK_BLEND_OP_ADD, .colorWriteMask = 0xf };
        const VkPipelineColorBlendStateCreateInfo blend = { .sType = VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,
            .attachmentCount = 1, .pAttachments = &attachment, .blendConstants = { 0.25f, 0.5f, 0.75f, 1.0f } };
        const VkGraphicsPipelineCreateInfo info = { .sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO,
            .stageCount = 2, .pStages = stages, .pVertexInputState = &vertex, .pInputAssemblyState = &assembly,
            .pViewportState = &viewports, .pRasterizationState = &raster, .pMultisampleState = &multisample,
            .pColorBlendState = &blend, .layout = H(VkPipelineLayout, 14), .renderPass = H(VkRenderPass, 12),
            .basePipelineIndex = -1 };
        VkPipeline pipeline = H(VkPipeline, 15);
        vn_encode_vkCreateGraphicsPipelines(&enc, 1, H(VkDevice, 4), VK_NULL_HANDLE, 1, &info, NULL, &pipeline);
        dump("vkCreateGraphicsPipelines");
    }
    {
        VkClearValue clear;
        clear.color.float32[0] = 0.0f; clear.color.float32[1] = 0.125f; clear.color.float32[2] = 0.25f; clear.color.float32[3] = 1.0f;
        const VkRenderPassBeginInfo info = { .sType = VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO, .renderPass = H(VkRenderPass, 12),
            .framebuffer = H(VkFramebuffer, 16), .renderArea = { { 0, 0 }, { 256, 256 } }, .clearValueCount = 1, .pClearValues = &clear };
        vn_encode_vkCmdBeginRenderPass(&enc, 0, H(VkCommandBuffer, 17), &info, VK_SUBPASS_CONTENTS_INLINE);
        dump("vkCmdBeginRenderPass");
    }
    {
        const VkRingCreateInfoMESA info = { .sType = VK_STRUCTURE_TYPE_RING_CREATE_INFO_MESA, .resourceId = 5, .offset = 0,
            .size = 65536 + 196, .idleTimeout = 50000, .headOffset = 0, .tailOffset = 64, .statusOffset = 128,
            .bufferOffset = 192, .bufferSize = 65536, .extraOffset = 192 + 65536, .extraSize = 4 };
        vn_encode_vkCreateRingMESA(&enc, 0, 1, &info);
        dump("vkCreateRingMESA");
        const VkCommandStreamDescriptionMESA stream = { .resourceId = 6, .offset = 0, .size = 4096 };
        vn_encode_vkSetReplyCommandStreamMESA(&enc, 0, &stream);
        dump("vkSetReplyCommandStreamMESA");
        vn_encode_vkNotifyRingMESA(&enc, 0, 1, 42, 0);
        dump("vkNotifyRingMESA");
    }
    {
        VkCommandBuffer buffer = H(VkCommandBuffer, 17);
        const VkSubmitInfo submit = { .sType = VK_STRUCTURE_TYPE_SUBMIT_INFO, .commandBufferCount = 1, .pCommandBuffers = &buffer };
        vn_encode_vkQueueSubmit(&enc, 1, H(VkQueue, 18), 1, &submit, H(VkFence, 19));
        dump("vkQueueSubmit");
        const VkCommandBufferAllocateInfo allocate = { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
            .commandPool = H(VkCommandPool, 20), .level = VK_COMMAND_BUFFER_LEVEL_PRIMARY, .commandBufferCount = 1 };
        vn_encode_vkAllocateCommandBuffers(&enc, 1, H(VkDevice, 4), &allocate, &buffer);
        dump("vkAllocateCommandBuffers");
        const uint8_t values[8] = { 1, 2, 3, 4, 5, 6, 7, 8 };
        vn_encode_vkCmdPushConstants(&enc, 0, buffer, H(VkPipelineLayout, 14), VK_SHADER_STAGE_FRAGMENT_BIT, 0, 8, values);
        dump("vkCmdPushConstants");
        const VkBufferImageCopy region = { .bufferOffset = 0, .bufferRowLength = 0, .bufferImageHeight = 0,
            .imageSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 }, .imageOffset = { 0, 0, 0 }, .imageExtent = { 256, 256, 1 } };
        vn_encode_vkCmdCopyImageToBuffer(&enc, 0, buffer, H(VkImage, 10), VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, H(VkBuffer, 21), 1, &region);
        dump("vkCmdCopyImageToBuffer");
        vn_encode_vkCmdFillBuffer(&enc, 0, buffer, H(VkBuffer, 21), 4096, 8192, 0xA1B2C3D4);
        dump("vkCmdFillBuffer");
        const VkImageMemoryBarrier barrier = { .sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER, .srcAccessMask = 0,
            .dstAccessMask = VK_ACCESS_TRANSFER_WRITE_BIT, .oldLayout = VK_IMAGE_LAYOUT_UNDEFINED,
            .newLayout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, .srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED,
            .dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .image = H(VkImage, 10),
            .subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
        vn_encode_vkCmdPipelineBarrier(&enc, 0, buffer, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0,
            0, NULL, 0, NULL, 1, &barrier);
        dump("vkCmdPipelineBarrier");
    }
    {
        const VkDescriptorImageInfo image = { H(VkSampler, 22), H(VkImageView, 23), VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL };
        const VkWriteDescriptorSet write = { .sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .dstSet = H(VkDescriptorSet, 24),
            .dstBinding = 0, .descriptorCount = 1, .descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, .pImageInfo = &image };
        vn_encode_vkUpdateDescriptorSets(&enc, 0, H(VkDevice, 4), 1, &write, 0, NULL);
        dump("vkUpdateDescriptorSets");
        const VkDeviceQueueTimelineInfoMESA timeline = { .sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_TIMELINE_INFO_MESA, .ringIdx = 1 };
        const VkDeviceQueueInfo2 info = { .sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2, .pNext = &timeline, .queueFamilyIndex = 0, .queueIndex = 0 };
        VkQueue queue = H(VkQueue, 18);
        vn_encode_vkGetDeviceQueue2(&enc, 1, H(VkDevice, 4), &info, &queue);
        dump("vkGetDeviceQueue2");
    }
    /* --- Suite : une commande de la liste blanche, un flux. --- */
    {
        vn_encode_vkDestroyInstance(&enc, 0, H(VkInstance, 1), NULL);
        dump("vkDestroyInstance");
        uint32_t count = 3;
        VkQueueFamilyProperties families[3] = { 0 };
        vn_encode_vkGetPhysicalDeviceQueueFamilyProperties(&enc, 1, H(VkPhysicalDevice, 2), &count, families);
        dump("vkGetPhysicalDeviceQueueFamilyProperties");
        vn_encode_vkGetPhysicalDeviceQueueFamilyProperties(&enc, 1, H(VkPhysicalDevice, 2), &count, NULL);
        dump("vkGetPhysicalDeviceQueueFamilyProperties.compte");
        vn_encode_vkDestroyDevice(&enc, 0, H(VkDevice, 4), NULL);
        dump("vkDestroyDevice");
        vn_encode_vkFreeMemory(&enc, 0, H(VkDevice, 4), H(VkDeviceMemory, 9), NULL);
        dump("vkFreeMemory");
    }
    {
        const VkBufferCreateInfo info = { .sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, .size = 65536,
            .usage = VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT, .sharingMode = VK_SHARING_MODE_EXCLUSIVE };
        VkBuffer buffer = H(VkBuffer, 21);
        vn_encode_vkCreateBuffer(&enc, 1, H(VkDevice, 4), &info, NULL, &buffer);
        dump("vkCreateBuffer");
        vn_encode_vkDestroyBuffer(&enc, 0, H(VkDevice, 4), buffer, NULL);
        dump("vkDestroyBuffer");
        VkMemoryRequirements requirements = { 0 };
        vn_encode_vkGetBufferMemoryRequirements(&enc, 1, H(VkDevice, 4), buffer, &requirements);
        dump("vkGetBufferMemoryRequirements");
        vn_encode_vkBindBufferMemory(&enc, 1, H(VkDevice, 4), buffer, H(VkDeviceMemory, 9), 4096);
        dump("vkBindBufferMemory");
        vn_encode_vkDestroyImage(&enc, 0, H(VkDevice, 4), H(VkImage, 10), NULL);
        dump("vkDestroyImage");
        vn_encode_vkGetImageMemoryRequirements(&enc, 1, H(VkDevice, 4), H(VkImage, 10), &requirements);
        dump("vkGetImageMemoryRequirements");
        vn_encode_vkBindImageMemory(&enc, 1, H(VkDevice, 4), H(VkImage, 10), H(VkDeviceMemory, 9), 8192);
        dump("vkBindImageMemory");
    }
    {
        const VkImageViewCreateInfo info = { .sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO, .image = H(VkImage, 10),
            .viewType = VK_IMAGE_VIEW_TYPE_2D, .format = VK_FORMAT_B8G8R8A8_UNORM,
            .components = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_G, VK_COMPONENT_SWIZZLE_B, VK_COMPONENT_SWIZZLE_A },
            .subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
        VkImageView view = H(VkImageView, 23);
        vn_encode_vkCreateImageView(&enc, 1, H(VkDevice, 4), &info, NULL, &view);
        dump("vkCreateImageView");
        vn_encode_vkDestroyImageView(&enc, 0, H(VkDevice, 4), view, NULL);
        dump("vkDestroyImageView");
        const VkSamplerCreateInfo sampler_info = { .sType = VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO,
            .magFilter = VK_FILTER_NEAREST, .minFilter = VK_FILTER_LINEAR, .mipmapMode = VK_SAMPLER_MIPMAP_MODE_NEAREST,
            .addressModeU = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE, .addressModeV = VK_SAMPLER_ADDRESS_MODE_REPEAT,
            .addressModeW = VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT, .mipLodBias = 0.5f, .anisotropyEnable = VK_FALSE,
            .maxAnisotropy = 1.0f, .compareEnable = VK_FALSE, .compareOp = VK_COMPARE_OP_ALWAYS, .minLod = 0.25f, .maxLod = 8.0f,
            .borderColor = VK_BORDER_COLOR_INT_OPAQUE_BLACK, .unnormalizedCoordinates = VK_FALSE };
        VkSampler sampler = H(VkSampler, 22);
        vn_encode_vkCreateSampler(&enc, 1, H(VkDevice, 4), &sampler_info, NULL, &sampler);
        dump("vkCreateSampler");
        vn_encode_vkDestroySampler(&enc, 0, H(VkDevice, 4), sampler, NULL);
        dump("vkDestroySampler");
        vn_encode_vkDestroyShaderModule(&enc, 0, H(VkDevice, 4), H(VkShaderModule, 11), NULL);
        dump("vkDestroyShaderModule");
        vn_encode_vkDestroyRenderPass(&enc, 0, H(VkDevice, 4), H(VkRenderPass, 12), NULL);
        dump("vkDestroyRenderPass");
        const VkFramebufferCreateInfo fb_info = { .sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO, .renderPass = H(VkRenderPass, 12),
            .attachmentCount = 1, .pAttachments = &view, .width = 256, .height = 128, .layers = 1 };
        VkFramebuffer framebuffer = H(VkFramebuffer, 16);
        vn_encode_vkCreateFramebuffer(&enc, 1, H(VkDevice, 4), &fb_info, NULL, &framebuffer);
        dump("vkCreateFramebuffer");
        vn_encode_vkDestroyFramebuffer(&enc, 0, H(VkDevice, 4), framebuffer, NULL);
        dump("vkDestroyFramebuffer");
    }
    {
        const VkDescriptorSetLayoutBinding bindings[2] = {
            { .binding = 0, .descriptorType = VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, .descriptorCount = 1, .stageFlags = VK_SHADER_STAGE_FRAGMENT_BIT },
            { .binding = 1, .descriptorType = VK_DESCRIPTOR_TYPE_SAMPLER, .descriptorCount = 1, .stageFlags = VK_SHADER_STAGE_FRAGMENT_BIT },
        };
        const VkDescriptorSetLayoutCreateInfo info = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,
            .bindingCount = 2, .pBindings = bindings };
        VkDescriptorSetLayout layouts[2] = { H(VkDescriptorSetLayout, 25), H(VkDescriptorSetLayout, 26) };
        vn_encode_vkCreateDescriptorSetLayout(&enc, 1, H(VkDevice, 4), &info, NULL, &layouts[0]);
        dump("vkCreateDescriptorSetLayout");
        vn_encode_vkDestroyDescriptorSetLayout(&enc, 0, H(VkDevice, 4), layouts[0], NULL);
        dump("vkDestroyDescriptorSetLayout");
        const VkPushConstantRange range = { VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT, 0, 48 };
        const VkPipelineLayoutCreateInfo layout_info = { .sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
            .setLayoutCount = 2, .pSetLayouts = layouts, .pushConstantRangeCount = 1, .pPushConstantRanges = &range };
        VkPipelineLayout layout = H(VkPipelineLayout, 14);
        vn_encode_vkCreatePipelineLayout(&enc, 1, H(VkDevice, 4), &layout_info, NULL, &layout);
        dump("vkCreatePipelineLayout");
        vn_encode_vkDestroyPipelineLayout(&enc, 0, H(VkDevice, 4), layout, NULL);
        dump("vkDestroyPipelineLayout");
        vn_encode_vkDestroyPipeline(&enc, 0, H(VkDevice, 4), H(VkPipeline, 15), NULL);
        dump("vkDestroyPipeline");
        const VkDescriptorPoolSize sizes[2] = { { VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, 66 }, { VK_DESCRIPTOR_TYPE_SAMPLER, 1 } };
        const VkDescriptorPoolCreateInfo pool_info = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO, .maxSets = 67,
            .poolSizeCount = 2, .pPoolSizes = sizes };
        VkDescriptorPool pool = H(VkDescriptorPool, 27);
        vn_encode_vkCreateDescriptorPool(&enc, 1, H(VkDevice, 4), &pool_info, NULL, &pool);
        dump("vkCreateDescriptorPool");
        vn_encode_vkDestroyDescriptorPool(&enc, 0, H(VkDevice, 4), pool, NULL);
        dump("vkDestroyDescriptorPool");
        const VkDescriptorSetAllocateInfo allocate = { .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,
            .descriptorPool = pool, .descriptorSetCount = 2, .pSetLayouts = layouts };
        VkDescriptorSet sets[2] = { H(VkDescriptorSet, 24), H(VkDescriptorSet, 28) };
        vn_encode_vkAllocateDescriptorSets(&enc, 1, H(VkDevice, 4), &allocate, sets);
        dump("vkAllocateDescriptorSets");
        vn_encode_vkCmdBindDescriptorSets(&enc, 0, H(VkCommandBuffer, 17), VK_PIPELINE_BIND_POINT_GRAPHICS, layout, 0, 2, sets, 0, NULL);
        dump("vkCmdBindDescriptorSets");
    }
    {
        VkCommandBuffer buffer = H(VkCommandBuffer, 17);
        const VkCommandPoolCreateInfo pool_info = { .sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
            .flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT, .queueFamilyIndex = 3 };
        VkCommandPool pool = H(VkCommandPool, 20);
        vn_encode_vkCreateCommandPool(&enc, 1, H(VkDevice, 4), &pool_info, NULL, &pool);
        dump("vkCreateCommandPool");
        vn_encode_vkDestroyCommandPool(&enc, 0, H(VkDevice, 4), pool, NULL);
        dump("vkDestroyCommandPool");
        const VkCommandBufferBeginInfo begin = { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
            .flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT };
        vn_encode_vkBeginCommandBuffer(&enc, 1, buffer, &begin);
        dump("vkBeginCommandBuffer");
        vn_encode_vkCmdBindPipeline(&enc, 0, buffer, VK_PIPELINE_BIND_POINT_GRAPHICS, H(VkPipeline, 15));
        dump("vkCmdBindPipeline");
        vn_encode_vkCmdDraw(&enc, 0, buffer, 4, 1, 2, 3);
        dump("vkCmdDraw");
        vn_encode_vkCmdEndRenderPass(&enc, 0, buffer);
        dump("vkCmdEndRenderPass");
        const VkBufferImageCopy region = { .bufferOffset = 16, .bufferRowLength = 32, .bufferImageHeight = 8,
            .imageSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 }, .imageOffset = { 1, 2, 0 }, .imageExtent = { 30, 6, 1 } };
        vn_encode_vkCmdCopyBufferToImage(&enc, 0, buffer, H(VkBuffer, 21), H(VkImage, 10), VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &region);
        dump("vkCmdCopyBufferToImage");
        vn_encode_vkEndCommandBuffer(&enc, 1, buffer);
        dump("vkEndCommandBuffer");
    }
    {
        const VkFenceCreateInfo info = { .sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO, .flags = VK_FENCE_CREATE_SIGNALED_BIT };
        VkFence fence = H(VkFence, 19);
        vn_encode_vkCreateFence(&enc, 1, H(VkDevice, 4), &info, NULL, &fence);
        dump("vkCreateFence");
        vn_encode_vkDestroyFence(&enc, 0, H(VkDevice, 4), fence, NULL);
        dump("vkDestroyFence");
        vn_encode_vkResetFences(&enc, 1, H(VkDevice, 4), 1, &fence);
        dump("vkResetFences");
        vn_encode_vkGetFenceStatus(&enc, 1, H(VkDevice, 4), fence);
        dump("vkGetFenceStatus");
        vn_encode_vkSeekReplyCommandStreamMESA(&enc, 0, 0x1234);
        dump("vkSeekReplyCommandStreamMESA");
    }
    return 0;
}
