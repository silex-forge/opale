// Engendré par `outils/opale-gen` : NE PAS MODIFIER À LA MAIN.
//
// Sources : `tiers/venus/vk.xml`, `VK_EXT_command_serialization.xml` et
// `VK_MESA_venus_protocol.xml`, copiés de venus-protocol à la révision
// c26b440a5fb6a861b7e38deeeb18aed786d3ae6b, et la liste blanche
// `outils/opale-gen/liste-blanche.txt`.
//
// Avis des sources (« SPDX-License-Identifier: Apache-2.0 OR MIT ») :
//   Copyright 2015-2026 The Khronos Group Inc. (vk.xml)
//   Copyright 2020 Google LLC (les deux registres de Venus)
// Textes des licences : `tiers/venus/`.

#![allow(non_upper_case_globals)]

use crate::cs::{DecodeError, Decoder, EncodeError, Encoder};

/// `VkAccessFlags`.
pub type VkAccessFlags = u32;

/// `VkAttachmentDescriptionFlags`.
pub type VkAttachmentDescriptionFlags = u32;

/// `VkAttachmentLoadOp`.
pub type VkAttachmentLoadOp = i32;

/// `VK_ATTACHMENT_LOAD_OP_LOAD`.
pub const VK_ATTACHMENT_LOAD_OP_LOAD: VkAttachmentLoadOp = 0;
/// `VK_ATTACHMENT_LOAD_OP_CLEAR`.
pub const VK_ATTACHMENT_LOAD_OP_CLEAR: VkAttachmentLoadOp = 1;
/// `VK_ATTACHMENT_LOAD_OP_DONT_CARE`.
pub const VK_ATTACHMENT_LOAD_OP_DONT_CARE: VkAttachmentLoadOp = 2;

/// `VkAttachmentStoreOp`.
pub type VkAttachmentStoreOp = i32;

/// `VK_ATTACHMENT_STORE_OP_STORE`.
pub const VK_ATTACHMENT_STORE_OP_STORE: VkAttachmentStoreOp = 0;
/// `VK_ATTACHMENT_STORE_OP_DONT_CARE`.
pub const VK_ATTACHMENT_STORE_OP_DONT_CARE: VkAttachmentStoreOp = 1;

/// `VkBlendFactor`.
pub type VkBlendFactor = i32;

/// `VK_BLEND_FACTOR_ZERO`.
pub const VK_BLEND_FACTOR_ZERO: VkBlendFactor = 0;
/// `VK_BLEND_FACTOR_ONE`.
pub const VK_BLEND_FACTOR_ONE: VkBlendFactor = 1;
/// `VK_BLEND_FACTOR_SRC_COLOR`.
pub const VK_BLEND_FACTOR_SRC_COLOR: VkBlendFactor = 2;
/// `VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR`.
pub const VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR: VkBlendFactor = 3;
/// `VK_BLEND_FACTOR_DST_COLOR`.
pub const VK_BLEND_FACTOR_DST_COLOR: VkBlendFactor = 4;
/// `VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR`.
pub const VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR: VkBlendFactor = 5;
/// `VK_BLEND_FACTOR_SRC_ALPHA`.
pub const VK_BLEND_FACTOR_SRC_ALPHA: VkBlendFactor = 6;
/// `VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA`.
pub const VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: VkBlendFactor = 7;
/// `VK_BLEND_FACTOR_DST_ALPHA`.
pub const VK_BLEND_FACTOR_DST_ALPHA: VkBlendFactor = 8;
/// `VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA`.
pub const VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA: VkBlendFactor = 9;
/// `VK_BLEND_FACTOR_CONSTANT_COLOR`.
pub const VK_BLEND_FACTOR_CONSTANT_COLOR: VkBlendFactor = 10;
/// `VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR`.
pub const VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR: VkBlendFactor = 11;
/// `VK_BLEND_FACTOR_CONSTANT_ALPHA`.
pub const VK_BLEND_FACTOR_CONSTANT_ALPHA: VkBlendFactor = 12;
/// `VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA`.
pub const VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA: VkBlendFactor = 13;
/// `VK_BLEND_FACTOR_SRC_ALPHA_SATURATE`.
pub const VK_BLEND_FACTOR_SRC_ALPHA_SATURATE: VkBlendFactor = 14;
/// `VK_BLEND_FACTOR_SRC1_COLOR`.
pub const VK_BLEND_FACTOR_SRC1_COLOR: VkBlendFactor = 15;
/// `VK_BLEND_FACTOR_ONE_MINUS_SRC1_COLOR`.
pub const VK_BLEND_FACTOR_ONE_MINUS_SRC1_COLOR: VkBlendFactor = 16;
/// `VK_BLEND_FACTOR_SRC1_ALPHA`.
pub const VK_BLEND_FACTOR_SRC1_ALPHA: VkBlendFactor = 17;
/// `VK_BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA`.
pub const VK_BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA: VkBlendFactor = 18;

/// `VkBlendOp`.
pub type VkBlendOp = i32;

/// `VK_BLEND_OP_ADD`.
pub const VK_BLEND_OP_ADD: VkBlendOp = 0;
/// `VK_BLEND_OP_SUBTRACT`.
pub const VK_BLEND_OP_SUBTRACT: VkBlendOp = 1;
/// `VK_BLEND_OP_REVERSE_SUBTRACT`.
pub const VK_BLEND_OP_REVERSE_SUBTRACT: VkBlendOp = 2;
/// `VK_BLEND_OP_MIN`.
pub const VK_BLEND_OP_MIN: VkBlendOp = 3;
/// `VK_BLEND_OP_MAX`.
pub const VK_BLEND_OP_MAX: VkBlendOp = 4;

/// `VkBool32`.
pub type VkBool32 = u32;

/// `VkBorderColor`.
pub type VkBorderColor = i32;

/// `VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK`.
pub const VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK: VkBorderColor = 0;
/// `VK_BORDER_COLOR_INT_TRANSPARENT_BLACK`.
pub const VK_BORDER_COLOR_INT_TRANSPARENT_BLACK: VkBorderColor = 1;
/// `VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK`.
pub const VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK: VkBorderColor = 2;
/// `VK_BORDER_COLOR_INT_OPAQUE_BLACK`.
pub const VK_BORDER_COLOR_INT_OPAQUE_BLACK: VkBorderColor = 3;
/// `VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE`.
pub const VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE: VkBorderColor = 4;
/// `VK_BORDER_COLOR_INT_OPAQUE_WHITE`.
pub const VK_BORDER_COLOR_INT_OPAQUE_WHITE: VkBorderColor = 5;

/// `VkBuffer` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkBuffer(pub u64);

/// `VkBufferCreateFlags`.
pub type VkBufferCreateFlags = u32;

/// `VkBufferUsageFlags`.
pub type VkBufferUsageFlags = u32;

/// `VkBufferView` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkBufferView(pub u64);

/// `VkColorComponentFlags`.
pub type VkColorComponentFlags = u32;

/// `VkCommandBuffer` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkCommandBuffer(pub u64);

/// `VkCommandBufferLevel`.
pub type VkCommandBufferLevel = i32;

/// `VK_COMMAND_BUFFER_LEVEL_PRIMARY`.
pub const VK_COMMAND_BUFFER_LEVEL_PRIMARY: VkCommandBufferLevel = 0;
/// `VK_COMMAND_BUFFER_LEVEL_SECONDARY`.
pub const VK_COMMAND_BUFFER_LEVEL_SECONDARY: VkCommandBufferLevel = 1;

/// `VkCommandBufferResetFlags`.
pub type VkCommandBufferResetFlags = u32;

/// `VkCommandBufferUsageFlags`.
pub type VkCommandBufferUsageFlags = u32;

/// `VkCommandPool` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkCommandPool(pub u64);

/// `VkCommandPoolCreateFlags`.
pub type VkCommandPoolCreateFlags = u32;

/// `VkCommandStreamExecutionFlagsMESA`.
pub type VkCommandStreamExecutionFlagsMESA = u32;

/// `VkCompareOp`.
pub type VkCompareOp = i32;

/// `VK_COMPARE_OP_NEVER`.
pub const VK_COMPARE_OP_NEVER: VkCompareOp = 0;
/// `VK_COMPARE_OP_LESS`.
pub const VK_COMPARE_OP_LESS: VkCompareOp = 1;
/// `VK_COMPARE_OP_EQUAL`.
pub const VK_COMPARE_OP_EQUAL: VkCompareOp = 2;
/// `VK_COMPARE_OP_LESS_OR_EQUAL`.
pub const VK_COMPARE_OP_LESS_OR_EQUAL: VkCompareOp = 3;
/// `VK_COMPARE_OP_GREATER`.
pub const VK_COMPARE_OP_GREATER: VkCompareOp = 4;
/// `VK_COMPARE_OP_NOT_EQUAL`.
pub const VK_COMPARE_OP_NOT_EQUAL: VkCompareOp = 5;
/// `VK_COMPARE_OP_GREATER_OR_EQUAL`.
pub const VK_COMPARE_OP_GREATER_OR_EQUAL: VkCompareOp = 6;
/// `VK_COMPARE_OP_ALWAYS`.
pub const VK_COMPARE_OP_ALWAYS: VkCompareOp = 7;

/// `VkComponentSwizzle`.
pub type VkComponentSwizzle = i32;

/// `VK_COMPONENT_SWIZZLE_IDENTITY`.
pub const VK_COMPONENT_SWIZZLE_IDENTITY: VkComponentSwizzle = 0;
/// `VK_COMPONENT_SWIZZLE_ZERO`.
pub const VK_COMPONENT_SWIZZLE_ZERO: VkComponentSwizzle = 1;
/// `VK_COMPONENT_SWIZZLE_ONE`.
pub const VK_COMPONENT_SWIZZLE_ONE: VkComponentSwizzle = 2;
/// `VK_COMPONENT_SWIZZLE_R`.
pub const VK_COMPONENT_SWIZZLE_R: VkComponentSwizzle = 3;
/// `VK_COMPONENT_SWIZZLE_G`.
pub const VK_COMPONENT_SWIZZLE_G: VkComponentSwizzle = 4;
/// `VK_COMPONENT_SWIZZLE_B`.
pub const VK_COMPONENT_SWIZZLE_B: VkComponentSwizzle = 5;
/// `VK_COMPONENT_SWIZZLE_A`.
pub const VK_COMPONENT_SWIZZLE_A: VkComponentSwizzle = 6;

/// `VkCullModeFlags`.
pub type VkCullModeFlags = u32;

/// `VkDependencyFlags`.
pub type VkDependencyFlags = u32;

/// `VkDescriptorPool` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDescriptorPool(pub u64);

/// `VkDescriptorPoolCreateFlags`.
pub type VkDescriptorPoolCreateFlags = u32;

/// `VkDescriptorSet` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDescriptorSet(pub u64);

/// `VkDescriptorSetLayout` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDescriptorSetLayout(pub u64);

/// `VkDescriptorSetLayoutCreateFlags`.
pub type VkDescriptorSetLayoutCreateFlags = u32;

/// `VkDescriptorType`.
pub type VkDescriptorType = i32;

/// `VK_DESCRIPTOR_TYPE_SAMPLER`.
pub const VK_DESCRIPTOR_TYPE_SAMPLER: VkDescriptorType = 0;
/// `VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER`.
pub const VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER: VkDescriptorType = 1;
/// `VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE`.
pub const VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE: VkDescriptorType = 2;
/// `VK_DESCRIPTOR_TYPE_STORAGE_IMAGE`.
pub const VK_DESCRIPTOR_TYPE_STORAGE_IMAGE: VkDescriptorType = 3;
/// `VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER`.
pub const VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER: VkDescriptorType = 4;
/// `VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER`.
pub const VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER: VkDescriptorType = 5;
/// `VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER`.
pub const VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER: VkDescriptorType = 6;
/// `VK_DESCRIPTOR_TYPE_STORAGE_BUFFER`.
pub const VK_DESCRIPTOR_TYPE_STORAGE_BUFFER: VkDescriptorType = 7;
/// `VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC`.
pub const VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC: VkDescriptorType = 8;
/// `VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC`.
pub const VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC: VkDescriptorType = 9;
/// `VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT`.
pub const VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT: VkDescriptorType = 10;

/// `VkDevice` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDevice(pub u64);

/// `VkDeviceCreateFlags`.
pub type VkDeviceCreateFlags = u32;

/// `VkDeviceMemory` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDeviceMemory(pub u64);

/// `VkDeviceQueueCreateFlags`.
pub type VkDeviceQueueCreateFlags = u32;

/// `VkDeviceSize`.
pub type VkDeviceSize = u64;

/// `VkDynamicState`.
pub type VkDynamicState = i32;

/// `VK_DYNAMIC_STATE_VIEWPORT`.
pub const VK_DYNAMIC_STATE_VIEWPORT: VkDynamicState = 0;
/// `VK_DYNAMIC_STATE_SCISSOR`.
pub const VK_DYNAMIC_STATE_SCISSOR: VkDynamicState = 1;
/// `VK_DYNAMIC_STATE_LINE_WIDTH`.
pub const VK_DYNAMIC_STATE_LINE_WIDTH: VkDynamicState = 2;
/// `VK_DYNAMIC_STATE_DEPTH_BIAS`.
pub const VK_DYNAMIC_STATE_DEPTH_BIAS: VkDynamicState = 3;
/// `VK_DYNAMIC_STATE_BLEND_CONSTANTS`.
pub const VK_DYNAMIC_STATE_BLEND_CONSTANTS: VkDynamicState = 4;
/// `VK_DYNAMIC_STATE_DEPTH_BOUNDS`.
pub const VK_DYNAMIC_STATE_DEPTH_BOUNDS: VkDynamicState = 5;
/// `VK_DYNAMIC_STATE_STENCIL_COMPARE_MASK`.
pub const VK_DYNAMIC_STATE_STENCIL_COMPARE_MASK: VkDynamicState = 6;
/// `VK_DYNAMIC_STATE_STENCIL_WRITE_MASK`.
pub const VK_DYNAMIC_STATE_STENCIL_WRITE_MASK: VkDynamicState = 7;
/// `VK_DYNAMIC_STATE_STENCIL_REFERENCE`.
pub const VK_DYNAMIC_STATE_STENCIL_REFERENCE: VkDynamicState = 8;

/// `VkExternalMemoryHandleTypeFlags`.
pub type VkExternalMemoryHandleTypeFlags = u32;

/// `VkFence` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkFence(pub u64);

/// `VkFenceCreateFlags`.
pub type VkFenceCreateFlags = u32;

/// `VkFilter`.
pub type VkFilter = i32;

/// `VK_FILTER_NEAREST`.
pub const VK_FILTER_NEAREST: VkFilter = 0;
/// `VK_FILTER_LINEAR`.
pub const VK_FILTER_LINEAR: VkFilter = 1;

/// `VkFormat`.
pub type VkFormat = i32;

/// `VK_FORMAT_UNDEFINED`.
pub const VK_FORMAT_UNDEFINED: VkFormat = 0;
/// `VK_FORMAT_R4G4_UNORM_PACK8`.
pub const VK_FORMAT_R4G4_UNORM_PACK8: VkFormat = 1;
/// `VK_FORMAT_R4G4B4A4_UNORM_PACK16`.
pub const VK_FORMAT_R4G4B4A4_UNORM_PACK16: VkFormat = 2;
/// `VK_FORMAT_B4G4R4A4_UNORM_PACK16`.
pub const VK_FORMAT_B4G4R4A4_UNORM_PACK16: VkFormat = 3;
/// `VK_FORMAT_R5G6B5_UNORM_PACK16`.
pub const VK_FORMAT_R5G6B5_UNORM_PACK16: VkFormat = 4;
/// `VK_FORMAT_B5G6R5_UNORM_PACK16`.
pub const VK_FORMAT_B5G6R5_UNORM_PACK16: VkFormat = 5;
/// `VK_FORMAT_R5G5B5A1_UNORM_PACK16`.
pub const VK_FORMAT_R5G5B5A1_UNORM_PACK16: VkFormat = 6;
/// `VK_FORMAT_B5G5R5A1_UNORM_PACK16`.
pub const VK_FORMAT_B5G5R5A1_UNORM_PACK16: VkFormat = 7;
/// `VK_FORMAT_A1R5G5B5_UNORM_PACK16`.
pub const VK_FORMAT_A1R5G5B5_UNORM_PACK16: VkFormat = 8;
/// `VK_FORMAT_R8_UNORM`.
pub const VK_FORMAT_R8_UNORM: VkFormat = 9;
/// `VK_FORMAT_R8_SNORM`.
pub const VK_FORMAT_R8_SNORM: VkFormat = 10;
/// `VK_FORMAT_R8_USCALED`.
pub const VK_FORMAT_R8_USCALED: VkFormat = 11;
/// `VK_FORMAT_R8_SSCALED`.
pub const VK_FORMAT_R8_SSCALED: VkFormat = 12;
/// `VK_FORMAT_R8_UINT`.
pub const VK_FORMAT_R8_UINT: VkFormat = 13;
/// `VK_FORMAT_R8_SINT`.
pub const VK_FORMAT_R8_SINT: VkFormat = 14;
/// `VK_FORMAT_R8_SRGB`.
pub const VK_FORMAT_R8_SRGB: VkFormat = 15;
/// `VK_FORMAT_R8G8_UNORM`.
pub const VK_FORMAT_R8G8_UNORM: VkFormat = 16;
/// `VK_FORMAT_R8G8_SNORM`.
pub const VK_FORMAT_R8G8_SNORM: VkFormat = 17;
/// `VK_FORMAT_R8G8_USCALED`.
pub const VK_FORMAT_R8G8_USCALED: VkFormat = 18;
/// `VK_FORMAT_R8G8_SSCALED`.
pub const VK_FORMAT_R8G8_SSCALED: VkFormat = 19;
/// `VK_FORMAT_R8G8_UINT`.
pub const VK_FORMAT_R8G8_UINT: VkFormat = 20;
/// `VK_FORMAT_R8G8_SINT`.
pub const VK_FORMAT_R8G8_SINT: VkFormat = 21;
/// `VK_FORMAT_R8G8_SRGB`.
pub const VK_FORMAT_R8G8_SRGB: VkFormat = 22;
/// `VK_FORMAT_R8G8B8_UNORM`.
pub const VK_FORMAT_R8G8B8_UNORM: VkFormat = 23;
/// `VK_FORMAT_R8G8B8_SNORM`.
pub const VK_FORMAT_R8G8B8_SNORM: VkFormat = 24;
/// `VK_FORMAT_R8G8B8_USCALED`.
pub const VK_FORMAT_R8G8B8_USCALED: VkFormat = 25;
/// `VK_FORMAT_R8G8B8_SSCALED`.
pub const VK_FORMAT_R8G8B8_SSCALED: VkFormat = 26;
/// `VK_FORMAT_R8G8B8_UINT`.
pub const VK_FORMAT_R8G8B8_UINT: VkFormat = 27;
/// `VK_FORMAT_R8G8B8_SINT`.
pub const VK_FORMAT_R8G8B8_SINT: VkFormat = 28;
/// `VK_FORMAT_R8G8B8_SRGB`.
pub const VK_FORMAT_R8G8B8_SRGB: VkFormat = 29;
/// `VK_FORMAT_B8G8R8_UNORM`.
pub const VK_FORMAT_B8G8R8_UNORM: VkFormat = 30;
/// `VK_FORMAT_B8G8R8_SNORM`.
pub const VK_FORMAT_B8G8R8_SNORM: VkFormat = 31;
/// `VK_FORMAT_B8G8R8_USCALED`.
pub const VK_FORMAT_B8G8R8_USCALED: VkFormat = 32;
/// `VK_FORMAT_B8G8R8_SSCALED`.
pub const VK_FORMAT_B8G8R8_SSCALED: VkFormat = 33;
/// `VK_FORMAT_B8G8R8_UINT`.
pub const VK_FORMAT_B8G8R8_UINT: VkFormat = 34;
/// `VK_FORMAT_B8G8R8_SINT`.
pub const VK_FORMAT_B8G8R8_SINT: VkFormat = 35;
/// `VK_FORMAT_B8G8R8_SRGB`.
pub const VK_FORMAT_B8G8R8_SRGB: VkFormat = 36;
/// `VK_FORMAT_R8G8B8A8_UNORM`.
pub const VK_FORMAT_R8G8B8A8_UNORM: VkFormat = 37;
/// `VK_FORMAT_R8G8B8A8_SNORM`.
pub const VK_FORMAT_R8G8B8A8_SNORM: VkFormat = 38;
/// `VK_FORMAT_R8G8B8A8_USCALED`.
pub const VK_FORMAT_R8G8B8A8_USCALED: VkFormat = 39;
/// `VK_FORMAT_R8G8B8A8_SSCALED`.
pub const VK_FORMAT_R8G8B8A8_SSCALED: VkFormat = 40;
/// `VK_FORMAT_R8G8B8A8_UINT`.
pub const VK_FORMAT_R8G8B8A8_UINT: VkFormat = 41;
/// `VK_FORMAT_R8G8B8A8_SINT`.
pub const VK_FORMAT_R8G8B8A8_SINT: VkFormat = 42;
/// `VK_FORMAT_R8G8B8A8_SRGB`.
pub const VK_FORMAT_R8G8B8A8_SRGB: VkFormat = 43;
/// `VK_FORMAT_B8G8R8A8_UNORM`.
pub const VK_FORMAT_B8G8R8A8_UNORM: VkFormat = 44;
/// `VK_FORMAT_B8G8R8A8_SNORM`.
pub const VK_FORMAT_B8G8R8A8_SNORM: VkFormat = 45;
/// `VK_FORMAT_B8G8R8A8_USCALED`.
pub const VK_FORMAT_B8G8R8A8_USCALED: VkFormat = 46;
/// `VK_FORMAT_B8G8R8A8_SSCALED`.
pub const VK_FORMAT_B8G8R8A8_SSCALED: VkFormat = 47;
/// `VK_FORMAT_B8G8R8A8_UINT`.
pub const VK_FORMAT_B8G8R8A8_UINT: VkFormat = 48;
/// `VK_FORMAT_B8G8R8A8_SINT`.
pub const VK_FORMAT_B8G8R8A8_SINT: VkFormat = 49;
/// `VK_FORMAT_B8G8R8A8_SRGB`.
pub const VK_FORMAT_B8G8R8A8_SRGB: VkFormat = 50;
/// `VK_FORMAT_A8B8G8R8_UNORM_PACK32`.
pub const VK_FORMAT_A8B8G8R8_UNORM_PACK32: VkFormat = 51;
/// `VK_FORMAT_A8B8G8R8_SNORM_PACK32`.
pub const VK_FORMAT_A8B8G8R8_SNORM_PACK32: VkFormat = 52;
/// `VK_FORMAT_A8B8G8R8_USCALED_PACK32`.
pub const VK_FORMAT_A8B8G8R8_USCALED_PACK32: VkFormat = 53;
/// `VK_FORMAT_A8B8G8R8_SSCALED_PACK32`.
pub const VK_FORMAT_A8B8G8R8_SSCALED_PACK32: VkFormat = 54;
/// `VK_FORMAT_A8B8G8R8_UINT_PACK32`.
pub const VK_FORMAT_A8B8G8R8_UINT_PACK32: VkFormat = 55;
/// `VK_FORMAT_A8B8G8R8_SINT_PACK32`.
pub const VK_FORMAT_A8B8G8R8_SINT_PACK32: VkFormat = 56;
/// `VK_FORMAT_A8B8G8R8_SRGB_PACK32`.
pub const VK_FORMAT_A8B8G8R8_SRGB_PACK32: VkFormat = 57;
/// `VK_FORMAT_A2R10G10B10_UNORM_PACK32`.
pub const VK_FORMAT_A2R10G10B10_UNORM_PACK32: VkFormat = 58;
/// `VK_FORMAT_A2R10G10B10_SNORM_PACK32`.
pub const VK_FORMAT_A2R10G10B10_SNORM_PACK32: VkFormat = 59;
/// `VK_FORMAT_A2R10G10B10_USCALED_PACK32`.
pub const VK_FORMAT_A2R10G10B10_USCALED_PACK32: VkFormat = 60;
/// `VK_FORMAT_A2R10G10B10_SSCALED_PACK32`.
pub const VK_FORMAT_A2R10G10B10_SSCALED_PACK32: VkFormat = 61;
/// `VK_FORMAT_A2R10G10B10_UINT_PACK32`.
pub const VK_FORMAT_A2R10G10B10_UINT_PACK32: VkFormat = 62;
/// `VK_FORMAT_A2R10G10B10_SINT_PACK32`.
pub const VK_FORMAT_A2R10G10B10_SINT_PACK32: VkFormat = 63;
/// `VK_FORMAT_A2B10G10R10_UNORM_PACK32`.
pub const VK_FORMAT_A2B10G10R10_UNORM_PACK32: VkFormat = 64;
/// `VK_FORMAT_A2B10G10R10_SNORM_PACK32`.
pub const VK_FORMAT_A2B10G10R10_SNORM_PACK32: VkFormat = 65;
/// `VK_FORMAT_A2B10G10R10_USCALED_PACK32`.
pub const VK_FORMAT_A2B10G10R10_USCALED_PACK32: VkFormat = 66;
/// `VK_FORMAT_A2B10G10R10_SSCALED_PACK32`.
pub const VK_FORMAT_A2B10G10R10_SSCALED_PACK32: VkFormat = 67;
/// `VK_FORMAT_A2B10G10R10_UINT_PACK32`.
pub const VK_FORMAT_A2B10G10R10_UINT_PACK32: VkFormat = 68;
/// `VK_FORMAT_A2B10G10R10_SINT_PACK32`.
pub const VK_FORMAT_A2B10G10R10_SINT_PACK32: VkFormat = 69;
/// `VK_FORMAT_R16_UNORM`.
pub const VK_FORMAT_R16_UNORM: VkFormat = 70;
/// `VK_FORMAT_R16_SNORM`.
pub const VK_FORMAT_R16_SNORM: VkFormat = 71;
/// `VK_FORMAT_R16_USCALED`.
pub const VK_FORMAT_R16_USCALED: VkFormat = 72;
/// `VK_FORMAT_R16_SSCALED`.
pub const VK_FORMAT_R16_SSCALED: VkFormat = 73;
/// `VK_FORMAT_R16_UINT`.
pub const VK_FORMAT_R16_UINT: VkFormat = 74;
/// `VK_FORMAT_R16_SINT`.
pub const VK_FORMAT_R16_SINT: VkFormat = 75;
/// `VK_FORMAT_R16_SFLOAT`.
pub const VK_FORMAT_R16_SFLOAT: VkFormat = 76;
/// `VK_FORMAT_R16G16_UNORM`.
pub const VK_FORMAT_R16G16_UNORM: VkFormat = 77;
/// `VK_FORMAT_R16G16_SNORM`.
pub const VK_FORMAT_R16G16_SNORM: VkFormat = 78;
/// `VK_FORMAT_R16G16_USCALED`.
pub const VK_FORMAT_R16G16_USCALED: VkFormat = 79;
/// `VK_FORMAT_R16G16_SSCALED`.
pub const VK_FORMAT_R16G16_SSCALED: VkFormat = 80;
/// `VK_FORMAT_R16G16_UINT`.
pub const VK_FORMAT_R16G16_UINT: VkFormat = 81;
/// `VK_FORMAT_R16G16_SINT`.
pub const VK_FORMAT_R16G16_SINT: VkFormat = 82;
/// `VK_FORMAT_R16G16_SFLOAT`.
pub const VK_FORMAT_R16G16_SFLOAT: VkFormat = 83;
/// `VK_FORMAT_R16G16B16_UNORM`.
pub const VK_FORMAT_R16G16B16_UNORM: VkFormat = 84;
/// `VK_FORMAT_R16G16B16_SNORM`.
pub const VK_FORMAT_R16G16B16_SNORM: VkFormat = 85;
/// `VK_FORMAT_R16G16B16_USCALED`.
pub const VK_FORMAT_R16G16B16_USCALED: VkFormat = 86;
/// `VK_FORMAT_R16G16B16_SSCALED`.
pub const VK_FORMAT_R16G16B16_SSCALED: VkFormat = 87;
/// `VK_FORMAT_R16G16B16_UINT`.
pub const VK_FORMAT_R16G16B16_UINT: VkFormat = 88;
/// `VK_FORMAT_R16G16B16_SINT`.
pub const VK_FORMAT_R16G16B16_SINT: VkFormat = 89;
/// `VK_FORMAT_R16G16B16_SFLOAT`.
pub const VK_FORMAT_R16G16B16_SFLOAT: VkFormat = 90;
/// `VK_FORMAT_R16G16B16A16_UNORM`.
pub const VK_FORMAT_R16G16B16A16_UNORM: VkFormat = 91;
/// `VK_FORMAT_R16G16B16A16_SNORM`.
pub const VK_FORMAT_R16G16B16A16_SNORM: VkFormat = 92;
/// `VK_FORMAT_R16G16B16A16_USCALED`.
pub const VK_FORMAT_R16G16B16A16_USCALED: VkFormat = 93;
/// `VK_FORMAT_R16G16B16A16_SSCALED`.
pub const VK_FORMAT_R16G16B16A16_SSCALED: VkFormat = 94;
/// `VK_FORMAT_R16G16B16A16_UINT`.
pub const VK_FORMAT_R16G16B16A16_UINT: VkFormat = 95;
/// `VK_FORMAT_R16G16B16A16_SINT`.
pub const VK_FORMAT_R16G16B16A16_SINT: VkFormat = 96;
/// `VK_FORMAT_R16G16B16A16_SFLOAT`.
pub const VK_FORMAT_R16G16B16A16_SFLOAT: VkFormat = 97;
/// `VK_FORMAT_R32_UINT`.
pub const VK_FORMAT_R32_UINT: VkFormat = 98;
/// `VK_FORMAT_R32_SINT`.
pub const VK_FORMAT_R32_SINT: VkFormat = 99;
/// `VK_FORMAT_R32_SFLOAT`.
pub const VK_FORMAT_R32_SFLOAT: VkFormat = 100;
/// `VK_FORMAT_R32G32_UINT`.
pub const VK_FORMAT_R32G32_UINT: VkFormat = 101;
/// `VK_FORMAT_R32G32_SINT`.
pub const VK_FORMAT_R32G32_SINT: VkFormat = 102;
/// `VK_FORMAT_R32G32_SFLOAT`.
pub const VK_FORMAT_R32G32_SFLOAT: VkFormat = 103;
/// `VK_FORMAT_R32G32B32_UINT`.
pub const VK_FORMAT_R32G32B32_UINT: VkFormat = 104;
/// `VK_FORMAT_R32G32B32_SINT`.
pub const VK_FORMAT_R32G32B32_SINT: VkFormat = 105;
/// `VK_FORMAT_R32G32B32_SFLOAT`.
pub const VK_FORMAT_R32G32B32_SFLOAT: VkFormat = 106;
/// `VK_FORMAT_R32G32B32A32_UINT`.
pub const VK_FORMAT_R32G32B32A32_UINT: VkFormat = 107;
/// `VK_FORMAT_R32G32B32A32_SINT`.
pub const VK_FORMAT_R32G32B32A32_SINT: VkFormat = 108;
/// `VK_FORMAT_R32G32B32A32_SFLOAT`.
pub const VK_FORMAT_R32G32B32A32_SFLOAT: VkFormat = 109;
/// `VK_FORMAT_R64_UINT`.
pub const VK_FORMAT_R64_UINT: VkFormat = 110;
/// `VK_FORMAT_R64_SINT`.
pub const VK_FORMAT_R64_SINT: VkFormat = 111;
/// `VK_FORMAT_R64_SFLOAT`.
pub const VK_FORMAT_R64_SFLOAT: VkFormat = 112;
/// `VK_FORMAT_R64G64_UINT`.
pub const VK_FORMAT_R64G64_UINT: VkFormat = 113;
/// `VK_FORMAT_R64G64_SINT`.
pub const VK_FORMAT_R64G64_SINT: VkFormat = 114;
/// `VK_FORMAT_R64G64_SFLOAT`.
pub const VK_FORMAT_R64G64_SFLOAT: VkFormat = 115;
/// `VK_FORMAT_R64G64B64_UINT`.
pub const VK_FORMAT_R64G64B64_UINT: VkFormat = 116;
/// `VK_FORMAT_R64G64B64_SINT`.
pub const VK_FORMAT_R64G64B64_SINT: VkFormat = 117;
/// `VK_FORMAT_R64G64B64_SFLOAT`.
pub const VK_FORMAT_R64G64B64_SFLOAT: VkFormat = 118;
/// `VK_FORMAT_R64G64B64A64_UINT`.
pub const VK_FORMAT_R64G64B64A64_UINT: VkFormat = 119;
/// `VK_FORMAT_R64G64B64A64_SINT`.
pub const VK_FORMAT_R64G64B64A64_SINT: VkFormat = 120;
/// `VK_FORMAT_R64G64B64A64_SFLOAT`.
pub const VK_FORMAT_R64G64B64A64_SFLOAT: VkFormat = 121;
/// `VK_FORMAT_B10G11R11_UFLOAT_PACK32`.
pub const VK_FORMAT_B10G11R11_UFLOAT_PACK32: VkFormat = 122;
/// `VK_FORMAT_E5B9G9R9_UFLOAT_PACK32`.
pub const VK_FORMAT_E5B9G9R9_UFLOAT_PACK32: VkFormat = 123;
/// `VK_FORMAT_D16_UNORM`.
pub const VK_FORMAT_D16_UNORM: VkFormat = 124;
/// `VK_FORMAT_X8_D24_UNORM_PACK32`.
pub const VK_FORMAT_X8_D24_UNORM_PACK32: VkFormat = 125;
/// `VK_FORMAT_D32_SFLOAT`.
pub const VK_FORMAT_D32_SFLOAT: VkFormat = 126;
/// `VK_FORMAT_S8_UINT`.
pub const VK_FORMAT_S8_UINT: VkFormat = 127;
/// `VK_FORMAT_D16_UNORM_S8_UINT`.
pub const VK_FORMAT_D16_UNORM_S8_UINT: VkFormat = 128;
/// `VK_FORMAT_D24_UNORM_S8_UINT`.
pub const VK_FORMAT_D24_UNORM_S8_UINT: VkFormat = 129;
/// `VK_FORMAT_D32_SFLOAT_S8_UINT`.
pub const VK_FORMAT_D32_SFLOAT_S8_UINT: VkFormat = 130;
/// `VK_FORMAT_BC1_RGB_UNORM_BLOCK`.
pub const VK_FORMAT_BC1_RGB_UNORM_BLOCK: VkFormat = 131;
/// `VK_FORMAT_BC1_RGB_SRGB_BLOCK`.
pub const VK_FORMAT_BC1_RGB_SRGB_BLOCK: VkFormat = 132;
/// `VK_FORMAT_BC1_RGBA_UNORM_BLOCK`.
pub const VK_FORMAT_BC1_RGBA_UNORM_BLOCK: VkFormat = 133;
/// `VK_FORMAT_BC1_RGBA_SRGB_BLOCK`.
pub const VK_FORMAT_BC1_RGBA_SRGB_BLOCK: VkFormat = 134;
/// `VK_FORMAT_BC2_UNORM_BLOCK`.
pub const VK_FORMAT_BC2_UNORM_BLOCK: VkFormat = 135;
/// `VK_FORMAT_BC2_SRGB_BLOCK`.
pub const VK_FORMAT_BC2_SRGB_BLOCK: VkFormat = 136;
/// `VK_FORMAT_BC3_UNORM_BLOCK`.
pub const VK_FORMAT_BC3_UNORM_BLOCK: VkFormat = 137;
/// `VK_FORMAT_BC3_SRGB_BLOCK`.
pub const VK_FORMAT_BC3_SRGB_BLOCK: VkFormat = 138;
/// `VK_FORMAT_BC4_UNORM_BLOCK`.
pub const VK_FORMAT_BC4_UNORM_BLOCK: VkFormat = 139;
/// `VK_FORMAT_BC4_SNORM_BLOCK`.
pub const VK_FORMAT_BC4_SNORM_BLOCK: VkFormat = 140;
/// `VK_FORMAT_BC5_UNORM_BLOCK`.
pub const VK_FORMAT_BC5_UNORM_BLOCK: VkFormat = 141;
/// `VK_FORMAT_BC5_SNORM_BLOCK`.
pub const VK_FORMAT_BC5_SNORM_BLOCK: VkFormat = 142;
/// `VK_FORMAT_BC6H_UFLOAT_BLOCK`.
pub const VK_FORMAT_BC6H_UFLOAT_BLOCK: VkFormat = 143;
/// `VK_FORMAT_BC6H_SFLOAT_BLOCK`.
pub const VK_FORMAT_BC6H_SFLOAT_BLOCK: VkFormat = 144;
/// `VK_FORMAT_BC7_UNORM_BLOCK`.
pub const VK_FORMAT_BC7_UNORM_BLOCK: VkFormat = 145;
/// `VK_FORMAT_BC7_SRGB_BLOCK`.
pub const VK_FORMAT_BC7_SRGB_BLOCK: VkFormat = 146;
/// `VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK: VkFormat = 147;
/// `VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK: VkFormat = 148;
/// `VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK: VkFormat = 149;
/// `VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK: VkFormat = 150;
/// `VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK: VkFormat = 151;
/// `VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK`.
pub const VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK: VkFormat = 152;
/// `VK_FORMAT_EAC_R11_UNORM_BLOCK`.
pub const VK_FORMAT_EAC_R11_UNORM_BLOCK: VkFormat = 153;
/// `VK_FORMAT_EAC_R11_SNORM_BLOCK`.
pub const VK_FORMAT_EAC_R11_SNORM_BLOCK: VkFormat = 154;
/// `VK_FORMAT_EAC_R11G11_UNORM_BLOCK`.
pub const VK_FORMAT_EAC_R11G11_UNORM_BLOCK: VkFormat = 155;
/// `VK_FORMAT_EAC_R11G11_SNORM_BLOCK`.
pub const VK_FORMAT_EAC_R11G11_SNORM_BLOCK: VkFormat = 156;
/// `VK_FORMAT_ASTC_4x4_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_4x4_UNORM_BLOCK: VkFormat = 157;
/// `VK_FORMAT_ASTC_4x4_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_4x4_SRGB_BLOCK: VkFormat = 158;
/// `VK_FORMAT_ASTC_5x4_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_5x4_UNORM_BLOCK: VkFormat = 159;
/// `VK_FORMAT_ASTC_5x4_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_5x4_SRGB_BLOCK: VkFormat = 160;
/// `VK_FORMAT_ASTC_5x5_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_5x5_UNORM_BLOCK: VkFormat = 161;
/// `VK_FORMAT_ASTC_5x5_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_5x5_SRGB_BLOCK: VkFormat = 162;
/// `VK_FORMAT_ASTC_6x5_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_6x5_UNORM_BLOCK: VkFormat = 163;
/// `VK_FORMAT_ASTC_6x5_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_6x5_SRGB_BLOCK: VkFormat = 164;
/// `VK_FORMAT_ASTC_6x6_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_6x6_UNORM_BLOCK: VkFormat = 165;
/// `VK_FORMAT_ASTC_6x6_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_6x6_SRGB_BLOCK: VkFormat = 166;
/// `VK_FORMAT_ASTC_8x5_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_8x5_UNORM_BLOCK: VkFormat = 167;
/// `VK_FORMAT_ASTC_8x5_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_8x5_SRGB_BLOCK: VkFormat = 168;
/// `VK_FORMAT_ASTC_8x6_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_8x6_UNORM_BLOCK: VkFormat = 169;
/// `VK_FORMAT_ASTC_8x6_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_8x6_SRGB_BLOCK: VkFormat = 170;
/// `VK_FORMAT_ASTC_8x8_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_8x8_UNORM_BLOCK: VkFormat = 171;
/// `VK_FORMAT_ASTC_8x8_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_8x8_SRGB_BLOCK: VkFormat = 172;
/// `VK_FORMAT_ASTC_10x5_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_10x5_UNORM_BLOCK: VkFormat = 173;
/// `VK_FORMAT_ASTC_10x5_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_10x5_SRGB_BLOCK: VkFormat = 174;
/// `VK_FORMAT_ASTC_10x6_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_10x6_UNORM_BLOCK: VkFormat = 175;
/// `VK_FORMAT_ASTC_10x6_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_10x6_SRGB_BLOCK: VkFormat = 176;
/// `VK_FORMAT_ASTC_10x8_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_10x8_UNORM_BLOCK: VkFormat = 177;
/// `VK_FORMAT_ASTC_10x8_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_10x8_SRGB_BLOCK: VkFormat = 178;
/// `VK_FORMAT_ASTC_10x10_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_10x10_UNORM_BLOCK: VkFormat = 179;
/// `VK_FORMAT_ASTC_10x10_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_10x10_SRGB_BLOCK: VkFormat = 180;
/// `VK_FORMAT_ASTC_12x10_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_12x10_UNORM_BLOCK: VkFormat = 181;
/// `VK_FORMAT_ASTC_12x10_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_12x10_SRGB_BLOCK: VkFormat = 182;
/// `VK_FORMAT_ASTC_12x12_UNORM_BLOCK`.
pub const VK_FORMAT_ASTC_12x12_UNORM_BLOCK: VkFormat = 183;
/// `VK_FORMAT_ASTC_12x12_SRGB_BLOCK`.
pub const VK_FORMAT_ASTC_12x12_SRGB_BLOCK: VkFormat = 184;
/// `VK_FORMAT_G8B8G8R8_422_UNORM`.
pub const VK_FORMAT_G8B8G8R8_422_UNORM: VkFormat = 1000156000;
/// `VK_FORMAT_B8G8R8G8_422_UNORM`.
pub const VK_FORMAT_B8G8R8G8_422_UNORM: VkFormat = 1000156001;
/// `VK_FORMAT_G8_B8_R8_3PLANE_420_UNORM`.
pub const VK_FORMAT_G8_B8_R8_3PLANE_420_UNORM: VkFormat = 1000156002;
/// `VK_FORMAT_G8_B8R8_2PLANE_420_UNORM`.
pub const VK_FORMAT_G8_B8R8_2PLANE_420_UNORM: VkFormat = 1000156003;
/// `VK_FORMAT_G8_B8_R8_3PLANE_422_UNORM`.
pub const VK_FORMAT_G8_B8_R8_3PLANE_422_UNORM: VkFormat = 1000156004;
/// `VK_FORMAT_G8_B8R8_2PLANE_422_UNORM`.
pub const VK_FORMAT_G8_B8R8_2PLANE_422_UNORM: VkFormat = 1000156005;
/// `VK_FORMAT_G8_B8_R8_3PLANE_444_UNORM`.
pub const VK_FORMAT_G8_B8_R8_3PLANE_444_UNORM: VkFormat = 1000156006;
/// `VK_FORMAT_R10X6_UNORM_PACK16`.
pub const VK_FORMAT_R10X6_UNORM_PACK16: VkFormat = 1000156007;
/// `VK_FORMAT_R10X6G10X6_UNORM_2PACK16`.
pub const VK_FORMAT_R10X6G10X6_UNORM_2PACK16: VkFormat = 1000156008;
/// `VK_FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16`.
pub const VK_FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16: VkFormat = 1000156009;
/// `VK_FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16`.
pub const VK_FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16: VkFormat = 1000156010;
/// `VK_FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16`.
pub const VK_FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16: VkFormat = 1000156011;
/// `VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16`.
pub const VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16: VkFormat = 1000156012;
/// `VK_FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16`.
pub const VK_FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16: VkFormat = 1000156013;
/// `VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16`.
pub const VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16: VkFormat = 1000156014;
/// `VK_FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16`.
pub const VK_FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16: VkFormat = 1000156015;
/// `VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16`.
pub const VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16: VkFormat = 1000156016;
/// `VK_FORMAT_R12X4_UNORM_PACK16`.
pub const VK_FORMAT_R12X4_UNORM_PACK16: VkFormat = 1000156017;
/// `VK_FORMAT_R12X4G12X4_UNORM_2PACK16`.
pub const VK_FORMAT_R12X4G12X4_UNORM_2PACK16: VkFormat = 1000156018;
/// `VK_FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16`.
pub const VK_FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16: VkFormat = 1000156019;
/// `VK_FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16`.
pub const VK_FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16: VkFormat = 1000156020;
/// `VK_FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16`.
pub const VK_FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16: VkFormat = 1000156021;
/// `VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16`.
pub const VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16: VkFormat = 1000156022;
/// `VK_FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16`.
pub const VK_FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16: VkFormat = 1000156023;
/// `VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16`.
pub const VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16: VkFormat = 1000156024;
/// `VK_FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16`.
pub const VK_FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16: VkFormat = 1000156025;
/// `VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16`.
pub const VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16: VkFormat = 1000156026;
/// `VK_FORMAT_G16B16G16R16_422_UNORM`.
pub const VK_FORMAT_G16B16G16R16_422_UNORM: VkFormat = 1000156027;
/// `VK_FORMAT_B16G16R16G16_422_UNORM`.
pub const VK_FORMAT_B16G16R16G16_422_UNORM: VkFormat = 1000156028;
/// `VK_FORMAT_G16_B16_R16_3PLANE_420_UNORM`.
pub const VK_FORMAT_G16_B16_R16_3PLANE_420_UNORM: VkFormat = 1000156029;
/// `VK_FORMAT_G16_B16R16_2PLANE_420_UNORM`.
pub const VK_FORMAT_G16_B16R16_2PLANE_420_UNORM: VkFormat = 1000156030;
/// `VK_FORMAT_G16_B16_R16_3PLANE_422_UNORM`.
pub const VK_FORMAT_G16_B16_R16_3PLANE_422_UNORM: VkFormat = 1000156031;
/// `VK_FORMAT_G16_B16R16_2PLANE_422_UNORM`.
pub const VK_FORMAT_G16_B16R16_2PLANE_422_UNORM: VkFormat = 1000156032;
/// `VK_FORMAT_G16_B16_R16_3PLANE_444_UNORM`.
pub const VK_FORMAT_G16_B16_R16_3PLANE_444_UNORM: VkFormat = 1000156033;

/// `VkFormatFeatureFlags`.
pub type VkFormatFeatureFlags = u32;

/// `VkFramebuffer` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkFramebuffer(pub u64);

/// `VkFramebufferCreateFlags`.
pub type VkFramebufferCreateFlags = u32;

/// `VkFrontFace`.
pub type VkFrontFace = i32;

/// `VK_FRONT_FACE_COUNTER_CLOCKWISE`.
pub const VK_FRONT_FACE_COUNTER_CLOCKWISE: VkFrontFace = 0;
/// `VK_FRONT_FACE_CLOCKWISE`.
pub const VK_FRONT_FACE_CLOCKWISE: VkFrontFace = 1;

/// `VkImage` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkImage(pub u64);

/// `VkImageAspectFlags`.
pub type VkImageAspectFlags = u32;

/// `VkImageCreateFlags`.
pub type VkImageCreateFlags = u32;

/// `VkImageLayout`.
pub type VkImageLayout = i32;

/// `VK_IMAGE_LAYOUT_UNDEFINED`.
pub const VK_IMAGE_LAYOUT_UNDEFINED: VkImageLayout = 0;
/// `VK_IMAGE_LAYOUT_GENERAL`.
pub const VK_IMAGE_LAYOUT_GENERAL: VkImageLayout = 1;
/// `VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: VkImageLayout = 2;
/// `VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL: VkImageLayout = 3;
/// `VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL: VkImageLayout = 4;
/// `VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL: VkImageLayout = 5;
/// `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: VkImageLayout = 6;
/// `VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: VkImageLayout = 7;
/// `VK_IMAGE_LAYOUT_PREINITIALIZED`.
pub const VK_IMAGE_LAYOUT_PREINITIALIZED: VkImageLayout = 8;
/// `VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL: VkImageLayout = 1000117000;
/// `VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL`.
pub const VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL: VkImageLayout = 1000117001;

/// `VkImageTiling`.
pub type VkImageTiling = i32;

/// `VK_IMAGE_TILING_OPTIMAL`.
pub const VK_IMAGE_TILING_OPTIMAL: VkImageTiling = 0;
/// `VK_IMAGE_TILING_LINEAR`.
pub const VK_IMAGE_TILING_LINEAR: VkImageTiling = 1;

/// `VkImageType`.
pub type VkImageType = i32;

/// `VK_IMAGE_TYPE_1D`.
pub const VK_IMAGE_TYPE_1D: VkImageType = 0;
/// `VK_IMAGE_TYPE_2D`.
pub const VK_IMAGE_TYPE_2D: VkImageType = 1;
/// `VK_IMAGE_TYPE_3D`.
pub const VK_IMAGE_TYPE_3D: VkImageType = 2;

/// `VkImageUsageFlags`.
pub type VkImageUsageFlags = u32;

/// `VkImageView` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkImageView(pub u64);

/// `VkImageViewCreateFlags`.
pub type VkImageViewCreateFlags = u32;

/// `VkImageViewType`.
pub type VkImageViewType = i32;

/// `VK_IMAGE_VIEW_TYPE_1D`.
pub const VK_IMAGE_VIEW_TYPE_1D: VkImageViewType = 0;
/// `VK_IMAGE_VIEW_TYPE_2D`.
pub const VK_IMAGE_VIEW_TYPE_2D: VkImageViewType = 1;
/// `VK_IMAGE_VIEW_TYPE_3D`.
pub const VK_IMAGE_VIEW_TYPE_3D: VkImageViewType = 2;
/// `VK_IMAGE_VIEW_TYPE_CUBE`.
pub const VK_IMAGE_VIEW_TYPE_CUBE: VkImageViewType = 3;
/// `VK_IMAGE_VIEW_TYPE_1D_ARRAY`.
pub const VK_IMAGE_VIEW_TYPE_1D_ARRAY: VkImageViewType = 4;
/// `VK_IMAGE_VIEW_TYPE_2D_ARRAY`.
pub const VK_IMAGE_VIEW_TYPE_2D_ARRAY: VkImageViewType = 5;
/// `VK_IMAGE_VIEW_TYPE_CUBE_ARRAY`.
pub const VK_IMAGE_VIEW_TYPE_CUBE_ARRAY: VkImageViewType = 6;

/// `VkInstance` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkInstance(pub u64);

/// `VkInstanceCreateFlags`.
pub type VkInstanceCreateFlags = u32;

/// `VkLogicOp`.
pub type VkLogicOp = i32;

/// `VK_LOGIC_OP_CLEAR`.
pub const VK_LOGIC_OP_CLEAR: VkLogicOp = 0;
/// `VK_LOGIC_OP_AND`.
pub const VK_LOGIC_OP_AND: VkLogicOp = 1;
/// `VK_LOGIC_OP_AND_REVERSE`.
pub const VK_LOGIC_OP_AND_REVERSE: VkLogicOp = 2;
/// `VK_LOGIC_OP_COPY`.
pub const VK_LOGIC_OP_COPY: VkLogicOp = 3;
/// `VK_LOGIC_OP_AND_INVERTED`.
pub const VK_LOGIC_OP_AND_INVERTED: VkLogicOp = 4;
/// `VK_LOGIC_OP_NO_OP`.
pub const VK_LOGIC_OP_NO_OP: VkLogicOp = 5;
/// `VK_LOGIC_OP_XOR`.
pub const VK_LOGIC_OP_XOR: VkLogicOp = 6;
/// `VK_LOGIC_OP_OR`.
pub const VK_LOGIC_OP_OR: VkLogicOp = 7;
/// `VK_LOGIC_OP_NOR`.
pub const VK_LOGIC_OP_NOR: VkLogicOp = 8;
/// `VK_LOGIC_OP_EQUIVALENT`.
pub const VK_LOGIC_OP_EQUIVALENT: VkLogicOp = 9;
/// `VK_LOGIC_OP_INVERT`.
pub const VK_LOGIC_OP_INVERT: VkLogicOp = 10;
/// `VK_LOGIC_OP_OR_REVERSE`.
pub const VK_LOGIC_OP_OR_REVERSE: VkLogicOp = 11;
/// `VK_LOGIC_OP_COPY_INVERTED`.
pub const VK_LOGIC_OP_COPY_INVERTED: VkLogicOp = 12;
/// `VK_LOGIC_OP_OR_INVERTED`.
pub const VK_LOGIC_OP_OR_INVERTED: VkLogicOp = 13;
/// `VK_LOGIC_OP_NAND`.
pub const VK_LOGIC_OP_NAND: VkLogicOp = 14;
/// `VK_LOGIC_OP_SET`.
pub const VK_LOGIC_OP_SET: VkLogicOp = 15;

/// `VkMemoryHeapFlags`.
pub type VkMemoryHeapFlags = u32;

/// `VkMemoryPropertyFlags`.
pub type VkMemoryPropertyFlags = u32;

/// `VkPhysicalDevice` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkPhysicalDevice(pub u64);

/// `VkPhysicalDeviceType`.
pub type VkPhysicalDeviceType = i32;

/// `VK_PHYSICAL_DEVICE_TYPE_OTHER`.
pub const VK_PHYSICAL_DEVICE_TYPE_OTHER: VkPhysicalDeviceType = 0;
/// `VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU`.
pub const VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU: VkPhysicalDeviceType = 1;
/// `VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU`.
pub const VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU: VkPhysicalDeviceType = 2;
/// `VK_PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU`.
pub const VK_PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU: VkPhysicalDeviceType = 3;
/// `VK_PHYSICAL_DEVICE_TYPE_CPU`.
pub const VK_PHYSICAL_DEVICE_TYPE_CPU: VkPhysicalDeviceType = 4;

/// `VkPipeline` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkPipeline(pub u64);

/// `VkPipelineBindPoint`.
pub type VkPipelineBindPoint = i32;

/// `VK_PIPELINE_BIND_POINT_GRAPHICS`.
pub const VK_PIPELINE_BIND_POINT_GRAPHICS: VkPipelineBindPoint = 0;
/// `VK_PIPELINE_BIND_POINT_COMPUTE`.
pub const VK_PIPELINE_BIND_POINT_COMPUTE: VkPipelineBindPoint = 1;

/// `VkPipelineCache` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkPipelineCache(pub u64);

/// `VkPipelineColorBlendStateCreateFlags`.
pub type VkPipelineColorBlendStateCreateFlags = u32;

/// `VkPipelineCreateFlags`.
pub type VkPipelineCreateFlags = u32;

/// `VkPipelineDepthStencilStateCreateFlags`.
pub type VkPipelineDepthStencilStateCreateFlags = u32;

/// `VkPipelineDynamicStateCreateFlags`.
pub type VkPipelineDynamicStateCreateFlags = u32;

/// `VkPipelineInputAssemblyStateCreateFlags`.
pub type VkPipelineInputAssemblyStateCreateFlags = u32;

/// `VkPipelineLayout` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkPipelineLayout(pub u64);

/// `VkPipelineLayoutCreateFlags`.
pub type VkPipelineLayoutCreateFlags = u32;

/// `VkPipelineMultisampleStateCreateFlags`.
pub type VkPipelineMultisampleStateCreateFlags = u32;

/// `VkPipelineRasterizationStateCreateFlags`.
pub type VkPipelineRasterizationStateCreateFlags = u32;

/// `VkPipelineShaderStageCreateFlags`.
pub type VkPipelineShaderStageCreateFlags = u32;

/// `VkPipelineStageFlags`.
pub type VkPipelineStageFlags = u32;

/// `VkPipelineTessellationStateCreateFlags`.
pub type VkPipelineTessellationStateCreateFlags = u32;

/// `VkPipelineVertexInputStateCreateFlags`.
pub type VkPipelineVertexInputStateCreateFlags = u32;

/// `VkPipelineViewportStateCreateFlags`.
pub type VkPipelineViewportStateCreateFlags = u32;

/// `VkPolygonMode`.
pub type VkPolygonMode = i32;

/// `VK_POLYGON_MODE_FILL`.
pub const VK_POLYGON_MODE_FILL: VkPolygonMode = 0;
/// `VK_POLYGON_MODE_LINE`.
pub const VK_POLYGON_MODE_LINE: VkPolygonMode = 1;
/// `VK_POLYGON_MODE_POINT`.
pub const VK_POLYGON_MODE_POINT: VkPolygonMode = 2;

/// `VkPrimitiveTopology`.
pub type VkPrimitiveTopology = i32;

/// `VK_PRIMITIVE_TOPOLOGY_POINT_LIST`.
pub const VK_PRIMITIVE_TOPOLOGY_POINT_LIST: VkPrimitiveTopology = 0;
/// `VK_PRIMITIVE_TOPOLOGY_LINE_LIST`.
pub const VK_PRIMITIVE_TOPOLOGY_LINE_LIST: VkPrimitiveTopology = 1;
/// `VK_PRIMITIVE_TOPOLOGY_LINE_STRIP`.
pub const VK_PRIMITIVE_TOPOLOGY_LINE_STRIP: VkPrimitiveTopology = 2;
/// `VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST`.
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: VkPrimitiveTopology = 3;
/// `VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP`.
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP: VkPrimitiveTopology = 4;
/// `VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN`.
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN: VkPrimitiveTopology = 5;
/// `VK_PRIMITIVE_TOPOLOGY_LINE_LIST_WITH_ADJACENCY`.
pub const VK_PRIMITIVE_TOPOLOGY_LINE_LIST_WITH_ADJACENCY: VkPrimitiveTopology = 6;
/// `VK_PRIMITIVE_TOPOLOGY_LINE_STRIP_WITH_ADJACENCY`.
pub const VK_PRIMITIVE_TOPOLOGY_LINE_STRIP_WITH_ADJACENCY: VkPrimitiveTopology = 7;
/// `VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST_WITH_ADJACENCY`.
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST_WITH_ADJACENCY: VkPrimitiveTopology = 8;
/// `VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP_WITH_ADJACENCY`.
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP_WITH_ADJACENCY: VkPrimitiveTopology = 9;
/// `VK_PRIMITIVE_TOPOLOGY_PATCH_LIST`.
pub const VK_PRIMITIVE_TOPOLOGY_PATCH_LIST: VkPrimitiveTopology = 10;

/// `VkQueryControlFlags`.
pub type VkQueryControlFlags = u32;

/// `VkQueryPipelineStatisticFlags`.
pub type VkQueryPipelineStatisticFlags = u32;

/// `VkQueue` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkQueue(pub u64);

/// `VkQueueFlags`.
pub type VkQueueFlags = u32;

/// `VkRenderPass` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkRenderPass(pub u64);

/// `VkRenderPassCreateFlags`.
pub type VkRenderPassCreateFlags = u32;

/// `VkResult`.
pub type VkResult = i32;

/// `VK_SUCCESS`.
pub const VK_SUCCESS: VkResult = 0;
/// `VK_NOT_READY`.
pub const VK_NOT_READY: VkResult = 1;
/// `VK_TIMEOUT`.
pub const VK_TIMEOUT: VkResult = 2;
/// `VK_EVENT_SET`.
pub const VK_EVENT_SET: VkResult = 3;
/// `VK_EVENT_RESET`.
pub const VK_EVENT_RESET: VkResult = 4;
/// `VK_INCOMPLETE`.
pub const VK_INCOMPLETE: VkResult = 5;
/// `VK_ERROR_OUT_OF_HOST_MEMORY`.
pub const VK_ERROR_OUT_OF_HOST_MEMORY: VkResult = -1;
/// `VK_ERROR_OUT_OF_DEVICE_MEMORY`.
pub const VK_ERROR_OUT_OF_DEVICE_MEMORY: VkResult = -2;
/// `VK_ERROR_INITIALIZATION_FAILED`.
pub const VK_ERROR_INITIALIZATION_FAILED: VkResult = -3;
/// `VK_ERROR_DEVICE_LOST`.
pub const VK_ERROR_DEVICE_LOST: VkResult = -4;
/// `VK_ERROR_MEMORY_MAP_FAILED`.
pub const VK_ERROR_MEMORY_MAP_FAILED: VkResult = -5;
/// `VK_ERROR_LAYER_NOT_PRESENT`.
pub const VK_ERROR_LAYER_NOT_PRESENT: VkResult = -6;
/// `VK_ERROR_EXTENSION_NOT_PRESENT`.
pub const VK_ERROR_EXTENSION_NOT_PRESENT: VkResult = -7;
/// `VK_ERROR_FEATURE_NOT_PRESENT`.
pub const VK_ERROR_FEATURE_NOT_PRESENT: VkResult = -8;
/// `VK_ERROR_INCOMPATIBLE_DRIVER`.
pub const VK_ERROR_INCOMPATIBLE_DRIVER: VkResult = -9;
/// `VK_ERROR_TOO_MANY_OBJECTS`.
pub const VK_ERROR_TOO_MANY_OBJECTS: VkResult = -10;
/// `VK_ERROR_FORMAT_NOT_SUPPORTED`.
pub const VK_ERROR_FORMAT_NOT_SUPPORTED: VkResult = -11;
/// `VK_ERROR_FRAGMENTED_POOL`.
pub const VK_ERROR_FRAGMENTED_POOL: VkResult = -12;
/// `VK_ERROR_UNKNOWN`.
pub const VK_ERROR_UNKNOWN: VkResult = -13;
/// `VK_ERROR_VALIDATION_FAILED`.
pub const VK_ERROR_VALIDATION_FAILED: VkResult = -1000011001;
/// `VK_ERROR_OUT_OF_POOL_MEMORY`.
pub const VK_ERROR_OUT_OF_POOL_MEMORY: VkResult = -1000069000;
/// `VK_ERROR_INVALID_EXTERNAL_HANDLE`.
pub const VK_ERROR_INVALID_EXTERNAL_HANDLE: VkResult = -1000072003;

/// `VkRingCreateFlagsMESA`.
pub type VkRingCreateFlagsMESA = u32;

/// `VkRingNotifyFlagsMESA`.
pub type VkRingNotifyFlagsMESA = u32;

/// `VkSampleCountFlagBits` : un bit d'un masque.
pub type VkSampleCountFlagBits = u32;

/// `VkSampleCountFlags`.
pub type VkSampleCountFlags = u32;

/// `VkSampleMask`.
pub type VkSampleMask = u32;

/// `VkSampler` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkSampler(pub u64);

/// `VkSamplerAddressMode`.
pub type VkSamplerAddressMode = i32;

/// `VK_SAMPLER_ADDRESS_MODE_REPEAT`.
pub const VK_SAMPLER_ADDRESS_MODE_REPEAT: VkSamplerAddressMode = 0;
/// `VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT`.
pub const VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT: VkSamplerAddressMode = 1;
/// `VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE`.
pub const VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE: VkSamplerAddressMode = 2;
/// `VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER`.
pub const VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER: VkSamplerAddressMode = 3;

/// `VkSamplerCreateFlags`.
pub type VkSamplerCreateFlags = u32;

/// `VkSamplerMipmapMode`.
pub type VkSamplerMipmapMode = i32;

/// `VK_SAMPLER_MIPMAP_MODE_NEAREST`.
pub const VK_SAMPLER_MIPMAP_MODE_NEAREST: VkSamplerMipmapMode = 0;
/// `VK_SAMPLER_MIPMAP_MODE_LINEAR`.
pub const VK_SAMPLER_MIPMAP_MODE_LINEAR: VkSamplerMipmapMode = 1;

/// `VkSemaphore` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkSemaphore(pub u64);

/// `VkShaderModule` : l'identifiant de l'objet, choisi par l'invité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkShaderModule(pub u64);

/// `VkShaderModuleCreateFlags`.
pub type VkShaderModuleCreateFlags = u32;

/// `VkShaderStageFlagBits` : un bit d'un masque.
pub type VkShaderStageFlagBits = u32;

/// `VkShaderStageFlags`.
pub type VkShaderStageFlags = u32;

/// `VkSharingMode`.
pub type VkSharingMode = i32;

/// `VK_SHARING_MODE_EXCLUSIVE`.
pub const VK_SHARING_MODE_EXCLUSIVE: VkSharingMode = 0;
/// `VK_SHARING_MODE_CONCURRENT`.
pub const VK_SHARING_MODE_CONCURRENT: VkSharingMode = 1;

/// `VkStencilOp`.
pub type VkStencilOp = i32;

/// `VK_STENCIL_OP_KEEP`.
pub const VK_STENCIL_OP_KEEP: VkStencilOp = 0;
/// `VK_STENCIL_OP_ZERO`.
pub const VK_STENCIL_OP_ZERO: VkStencilOp = 1;
/// `VK_STENCIL_OP_REPLACE`.
pub const VK_STENCIL_OP_REPLACE: VkStencilOp = 2;
/// `VK_STENCIL_OP_INCREMENT_AND_CLAMP`.
pub const VK_STENCIL_OP_INCREMENT_AND_CLAMP: VkStencilOp = 3;
/// `VK_STENCIL_OP_DECREMENT_AND_CLAMP`.
pub const VK_STENCIL_OP_DECREMENT_AND_CLAMP: VkStencilOp = 4;
/// `VK_STENCIL_OP_INVERT`.
pub const VK_STENCIL_OP_INVERT: VkStencilOp = 5;
/// `VK_STENCIL_OP_INCREMENT_AND_WRAP`.
pub const VK_STENCIL_OP_INCREMENT_AND_WRAP: VkStencilOp = 6;
/// `VK_STENCIL_OP_DECREMENT_AND_WRAP`.
pub const VK_STENCIL_OP_DECREMENT_AND_WRAP: VkStencilOp = 7;

/// `VkStructureType`.
pub type VkStructureType = i32;

/// `VkSubpassContents`.
pub type VkSubpassContents = i32;

/// `VK_SUBPASS_CONTENTS_INLINE`.
pub const VK_SUBPASS_CONTENTS_INLINE: VkSubpassContents = 0;
/// `VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS`.
pub const VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS: VkSubpassContents = 1;

/// `VkSubpassDescriptionFlags`.
pub type VkSubpassDescriptionFlags = u32;

/// `VkVertexInputRate`.
pub type VkVertexInputRate = i32;

/// `VK_VERTEX_INPUT_RATE_VERTEX`.
pub const VK_VERTEX_INPUT_RATE_VERTEX: VkVertexInputRate = 0;
/// `VK_VERTEX_INPUT_RATE_INSTANCE`.
pub const VK_VERTEX_INPUT_RATE_INSTANCE: VkVertexInputRate = 1;

/// `VK_ACCESS_INDIRECT_COMMAND_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_INDIRECT_COMMAND_READ_BIT: u32 = 0x1;
/// `VK_ACCESS_INDEX_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_INDEX_READ_BIT: u32 = 0x2;
/// `VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT: u32 = 0x4;
/// `VK_ACCESS_UNIFORM_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_UNIFORM_READ_BIT: u32 = 0x8;
/// `VK_ACCESS_INPUT_ATTACHMENT_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_INPUT_ATTACHMENT_READ_BIT: u32 = 0x10;
/// `VK_ACCESS_SHADER_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_SHADER_READ_BIT: u32 = 0x20;
/// `VK_ACCESS_SHADER_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_SHADER_WRITE_BIT: u32 = 0x40;
/// `VK_ACCESS_COLOR_ATTACHMENT_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_COLOR_ATTACHMENT_READ_BIT: u32 = 0x80;
/// `VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT: u32 = 0x100;
/// `VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT: u32 = 0x200;
/// `VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: u32 = 0x400;
/// `VK_ACCESS_TRANSFER_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_TRANSFER_READ_BIT: u32 = 0x800;
/// `VK_ACCESS_TRANSFER_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_TRANSFER_WRITE_BIT: u32 = 0x1000;
/// `VK_ACCESS_HOST_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_HOST_READ_BIT: u32 = 0x2000;
/// `VK_ACCESS_HOST_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_HOST_WRITE_BIT: u32 = 0x4000;
/// `VK_ACCESS_MEMORY_READ_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_MEMORY_READ_BIT: u32 = 0x8000;
/// `VK_ACCESS_MEMORY_WRITE_BIT` (`VkAccessFlagBits`).
pub const VK_ACCESS_MEMORY_WRITE_BIT: u32 = 0x10000;

/// `VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT` (`VkAttachmentDescriptionFlagBits`).
pub const VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT: u32 = 0x1;

/// `VK_BUFFER_CREATE_SPARSE_BINDING_BIT` (`VkBufferCreateFlagBits`).
pub const VK_BUFFER_CREATE_SPARSE_BINDING_BIT: u32 = 0x1;
/// `VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT` (`VkBufferCreateFlagBits`).
pub const VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT: u32 = 0x2;
/// `VK_BUFFER_CREATE_SPARSE_ALIASED_BIT` (`VkBufferCreateFlagBits`).
pub const VK_BUFFER_CREATE_SPARSE_ALIASED_BIT: u32 = 0x4;
/// `VK_BUFFER_CREATE_PROTECTED_BIT` (`VkBufferCreateFlagBits`).
pub const VK_BUFFER_CREATE_PROTECTED_BIT: u32 = 0x8;

/// `VK_BUFFER_USAGE_TRANSFER_SRC_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_TRANSFER_SRC_BIT: u32 = 0x1;
/// `VK_BUFFER_USAGE_TRANSFER_DST_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_TRANSFER_DST_BIT: u32 = 0x2;
/// `VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT: u32 = 0x4;
/// `VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT: u32 = 0x8;
/// `VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT: u32 = 0x10;
/// `VK_BUFFER_USAGE_STORAGE_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_STORAGE_BUFFER_BIT: u32 = 0x20;
/// `VK_BUFFER_USAGE_INDEX_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_INDEX_BUFFER_BIT: u32 = 0x40;
/// `VK_BUFFER_USAGE_VERTEX_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_VERTEX_BUFFER_BIT: u32 = 0x80;
/// `VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT` (`VkBufferUsageFlagBits`).
pub const VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT: u32 = 0x100;

/// `VK_COLOR_COMPONENT_R_BIT` (`VkColorComponentFlagBits`).
pub const VK_COLOR_COMPONENT_R_BIT: u32 = 0x1;
/// `VK_COLOR_COMPONENT_G_BIT` (`VkColorComponentFlagBits`).
pub const VK_COLOR_COMPONENT_G_BIT: u32 = 0x2;
/// `VK_COLOR_COMPONENT_B_BIT` (`VkColorComponentFlagBits`).
pub const VK_COLOR_COMPONENT_B_BIT: u32 = 0x4;
/// `VK_COLOR_COMPONENT_A_BIT` (`VkColorComponentFlagBits`).
pub const VK_COLOR_COMPONENT_A_BIT: u32 = 0x8;

/// `VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT` (`VkCommandBufferResetFlagBits`).
pub const VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT: u32 = 0x1;

/// `VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT` (`VkCommandBufferUsageFlagBits`).
pub const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: u32 = 0x1;
/// `VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT` (`VkCommandBufferUsageFlagBits`).
pub const VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT: u32 = 0x2;
/// `VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT` (`VkCommandBufferUsageFlagBits`).
pub const VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT: u32 = 0x4;

/// `VK_COMMAND_POOL_CREATE_TRANSIENT_BIT` (`VkCommandPoolCreateFlagBits`).
pub const VK_COMMAND_POOL_CREATE_TRANSIENT_BIT: u32 = 0x1;
/// `VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT` (`VkCommandPoolCreateFlagBits`).
pub const VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT: u32 = 0x2;
/// `VK_COMMAND_POOL_CREATE_PROTECTED_BIT` (`VkCommandPoolCreateFlagBits`).
pub const VK_COMMAND_POOL_CREATE_PROTECTED_BIT: u32 = 0x4;

/// `VK_CULL_MODE_NONE` (`VkCullModeFlagBits`).
pub const VK_CULL_MODE_NONE: u32 = 0x0;
/// `VK_CULL_MODE_FRONT_BIT` (`VkCullModeFlagBits`).
pub const VK_CULL_MODE_FRONT_BIT: u32 = 0x1;
/// `VK_CULL_MODE_BACK_BIT` (`VkCullModeFlagBits`).
pub const VK_CULL_MODE_BACK_BIT: u32 = 0x2;
/// `VK_CULL_MODE_FRONT_AND_BACK` (`VkCullModeFlagBits`).
pub const VK_CULL_MODE_FRONT_AND_BACK: u32 = 0x3;

/// `VK_DEPENDENCY_BY_REGION_BIT` (`VkDependencyFlagBits`).
pub const VK_DEPENDENCY_BY_REGION_BIT: u32 = 0x1;
/// `VK_DEPENDENCY_DEVICE_GROUP_BIT` (`VkDependencyFlagBits`).
pub const VK_DEPENDENCY_DEVICE_GROUP_BIT: u32 = 0x4;
/// `VK_DEPENDENCY_VIEW_LOCAL_BIT` (`VkDependencyFlagBits`).
pub const VK_DEPENDENCY_VIEW_LOCAL_BIT: u32 = 0x2;

/// `VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT` (`VkDescriptorPoolCreateFlagBits`).
pub const VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT: u32 = 0x1;

/// `VK_DEVICE_QUEUE_CREATE_PROTECTED_BIT` (`VkDeviceQueueCreateFlagBits`).
pub const VK_DEVICE_QUEUE_CREATE_PROTECTED_BIT: u32 = 0x1;

/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT: u32 = 0x1;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT: u32 = 0x2;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT: u32 = 0x4;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_BIT: u32 = 0x8;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_KMT_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_KMT_BIT: u32 = 0x10;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP_BIT: u32 = 0x20;
/// `VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT` (`VkExternalMemoryHandleTypeFlagBits`).
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT: u32 = 0x40;

/// `VK_FENCE_CREATE_SIGNALED_BIT` (`VkFenceCreateFlagBits`).
pub const VK_FENCE_CREATE_SIGNALED_BIT: u32 = 0x1;

/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT: u32 = 0x1;
/// `VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT: u32 = 0x2;
/// `VK_FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC_BIT: u32 = 0x4;
/// `VK_FORMAT_FEATURE_UNIFORM_TEXEL_BUFFER_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_UNIFORM_TEXEL_BUFFER_BIT: u32 = 0x8;
/// `VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_BIT: u32 = 0x10;
/// `VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_ATOMIC_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_ATOMIC_BIT: u32 = 0x20;
/// `VK_FORMAT_FEATURE_VERTEX_BUFFER_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_VERTEX_BUFFER_BIT: u32 = 0x40;
/// `VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT: u32 = 0x80;
/// `VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BLEND_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BLEND_BIT: u32 = 0x100;
/// `VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT: u32 = 0x200;
/// `VK_FORMAT_FEATURE_BLIT_SRC_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_BLIT_SRC_BIT: u32 = 0x400;
/// `VK_FORMAT_FEATURE_BLIT_DST_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_BLIT_DST_BIT: u32 = 0x800;
/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT: u32 = 0x1000;
/// `VK_FORMAT_FEATURE_TRANSFER_SRC_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_TRANSFER_SRC_BIT: u32 = 0x4000;
/// `VK_FORMAT_FEATURE_TRANSFER_DST_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_TRANSFER_DST_BIT: u32 = 0x8000;
/// `VK_FORMAT_FEATURE_MIDPOINT_CHROMA_SAMPLES_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_MIDPOINT_CHROMA_SAMPLES_BIT: u32 = 0x20000;
/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT: u32 = 0x40000;
/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT: u32 = 0x80000;
/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT: u32 = 0x100000;
/// `VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT: u32 = 0x200000;
/// `VK_FORMAT_FEATURE_DISJOINT_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_DISJOINT_BIT: u32 = 0x400000;
/// `VK_FORMAT_FEATURE_COSITED_CHROMA_SAMPLES_BIT` (`VkFormatFeatureFlagBits`).
pub const VK_FORMAT_FEATURE_COSITED_CHROMA_SAMPLES_BIT: u32 = 0x800000;

/// `VK_IMAGE_ASPECT_COLOR_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_COLOR_BIT: u32 = 0x1;
/// `VK_IMAGE_ASPECT_DEPTH_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_DEPTH_BIT: u32 = 0x2;
/// `VK_IMAGE_ASPECT_STENCIL_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_STENCIL_BIT: u32 = 0x4;
/// `VK_IMAGE_ASPECT_METADATA_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_METADATA_BIT: u32 = 0x8;
/// `VK_IMAGE_ASPECT_PLANE_0_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_PLANE_0_BIT: u32 = 0x10;
/// `VK_IMAGE_ASPECT_PLANE_1_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_PLANE_1_BIT: u32 = 0x20;
/// `VK_IMAGE_ASPECT_PLANE_2_BIT` (`VkImageAspectFlagBits`).
pub const VK_IMAGE_ASPECT_PLANE_2_BIT: u32 = 0x40;

/// `VK_IMAGE_CREATE_SPARSE_BINDING_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_SPARSE_BINDING_BIT: u32 = 0x1;
/// `VK_IMAGE_CREATE_SPARSE_RESIDENCY_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_SPARSE_RESIDENCY_BIT: u32 = 0x2;
/// `VK_IMAGE_CREATE_SPARSE_ALIASED_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_SPARSE_ALIASED_BIT: u32 = 0x4;
/// `VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT: u32 = 0x8;
/// `VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT: u32 = 0x10;
/// `VK_IMAGE_CREATE_ALIAS_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_ALIAS_BIT: u32 = 0x400;
/// `VK_IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT: u32 = 0x40;
/// `VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT: u32 = 0x20;
/// `VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT: u32 = 0x80;
/// `VK_IMAGE_CREATE_EXTENDED_USAGE_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_EXTENDED_USAGE_BIT: u32 = 0x100;
/// `VK_IMAGE_CREATE_PROTECTED_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_PROTECTED_BIT: u32 = 0x800;
/// `VK_IMAGE_CREATE_DISJOINT_BIT` (`VkImageCreateFlagBits`).
pub const VK_IMAGE_CREATE_DISJOINT_BIT: u32 = 0x200;

/// `VK_IMAGE_USAGE_TRANSFER_SRC_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_TRANSFER_SRC_BIT: u32 = 0x1;
/// `VK_IMAGE_USAGE_TRANSFER_DST_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_TRANSFER_DST_BIT: u32 = 0x2;
/// `VK_IMAGE_USAGE_SAMPLED_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_SAMPLED_BIT: u32 = 0x4;
/// `VK_IMAGE_USAGE_STORAGE_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_STORAGE_BIT: u32 = 0x8;
/// `VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT: u32 = 0x10;
/// `VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT: u32 = 0x20;
/// `VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT: u32 = 0x40;
/// `VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT` (`VkImageUsageFlagBits`).
pub const VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT: u32 = 0x80;

/// `VK_MEMORY_HEAP_DEVICE_LOCAL_BIT` (`VkMemoryHeapFlagBits`).
pub const VK_MEMORY_HEAP_DEVICE_LOCAL_BIT: u32 = 0x1;
/// `VK_MEMORY_HEAP_MULTI_INSTANCE_BIT` (`VkMemoryHeapFlagBits`).
pub const VK_MEMORY_HEAP_MULTI_INSTANCE_BIT: u32 = 0x2;

/// `VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT: u32 = 0x1;
/// `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT: u32 = 0x2;
/// `VK_MEMORY_PROPERTY_HOST_COHERENT_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_HOST_COHERENT_BIT: u32 = 0x4;
/// `VK_MEMORY_PROPERTY_HOST_CACHED_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_HOST_CACHED_BIT: u32 = 0x8;
/// `VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT: u32 = 0x10;
/// `VK_MEMORY_PROPERTY_PROTECTED_BIT` (`VkMemoryPropertyFlagBits`).
pub const VK_MEMORY_PROPERTY_PROTECTED_BIT: u32 = 0x20;

/// `VK_PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT` (`VkPipelineCreateFlagBits`).
pub const VK_PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT: u32 = 0x1;
/// `VK_PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT` (`VkPipelineCreateFlagBits`).
pub const VK_PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT: u32 = 0x2;
/// `VK_PIPELINE_CREATE_DERIVATIVE_BIT` (`VkPipelineCreateFlagBits`).
pub const VK_PIPELINE_CREATE_DERIVATIVE_BIT: u32 = 0x4;
/// `VK_PIPELINE_CREATE_DISPATCH_BASE_BIT` (`VkPipelineCreateFlagBits`).
pub const VK_PIPELINE_CREATE_DISPATCH_BASE_BIT: u32 = 0x10;
/// `VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT` (`VkPipelineCreateFlagBits`).
pub const VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT: u32 = 0x8;

/// `VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT: u32 = 0x1;
/// `VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT: u32 = 0x2;
/// `VK_PIPELINE_STAGE_VERTEX_INPUT_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_VERTEX_INPUT_BIT: u32 = 0x4;
/// `VK_PIPELINE_STAGE_VERTEX_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_VERTEX_SHADER_BIT: u32 = 0x8;
/// `VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT: u32 = 0x10;
/// `VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT: u32 = 0x20;
/// `VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT: u32 = 0x40;
/// `VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT: u32 = 0x80;
/// `VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT: u32 = 0x100;
/// `VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT: u32 = 0x200;
/// `VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT: u32 = 0x400;
/// `VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT: u32 = 0x800;
/// `VK_PIPELINE_STAGE_TRANSFER_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_TRANSFER_BIT: u32 = 0x1000;
/// `VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT: u32 = 0x2000;
/// `VK_PIPELINE_STAGE_HOST_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_HOST_BIT: u32 = 0x4000;
/// `VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT: u32 = 0x8000;
/// `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` (`VkPipelineStageFlagBits`).
pub const VK_PIPELINE_STAGE_ALL_COMMANDS_BIT: u32 = 0x10000;

/// `VK_QUERY_CONTROL_PRECISE_BIT` (`VkQueryControlFlagBits`).
pub const VK_QUERY_CONTROL_PRECISE_BIT: u32 = 0x1;

/// `VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT: u32 = 0x1;
/// `VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT: u32 = 0x2;
/// `VK_QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT: u32 = 0x4;
/// `VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT: u32 = 0x8;
/// `VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT: u32 = 0x10;
/// `VK_QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT: u32 = 0x20;
/// `VK_QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT: u32 = 0x40;
/// `VK_QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT: u32 = 0x80;
/// `VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT: u32 = 0x100;
/// `VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT: u32 = 0x200;
/// `VK_QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT` (`VkQueryPipelineStatisticFlagBits`).
pub const VK_QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT: u32 = 0x400;

/// `VK_QUEUE_GRAPHICS_BIT` (`VkQueueFlagBits`).
pub const VK_QUEUE_GRAPHICS_BIT: u32 = 0x1;
/// `VK_QUEUE_COMPUTE_BIT` (`VkQueueFlagBits`).
pub const VK_QUEUE_COMPUTE_BIT: u32 = 0x2;
/// `VK_QUEUE_TRANSFER_BIT` (`VkQueueFlagBits`).
pub const VK_QUEUE_TRANSFER_BIT: u32 = 0x4;
/// `VK_QUEUE_SPARSE_BINDING_BIT` (`VkQueueFlagBits`).
pub const VK_QUEUE_SPARSE_BINDING_BIT: u32 = 0x8;
/// `VK_QUEUE_PROTECTED_BIT` (`VkQueueFlagBits`).
pub const VK_QUEUE_PROTECTED_BIT: u32 = 0x10;

/// `VK_SAMPLE_COUNT_1_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_1_BIT: u32 = 0x1;
/// `VK_SAMPLE_COUNT_2_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_2_BIT: u32 = 0x2;
/// `VK_SAMPLE_COUNT_4_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_4_BIT: u32 = 0x4;
/// `VK_SAMPLE_COUNT_8_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_8_BIT: u32 = 0x8;
/// `VK_SAMPLE_COUNT_16_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_16_BIT: u32 = 0x10;
/// `VK_SAMPLE_COUNT_32_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_32_BIT: u32 = 0x20;
/// `VK_SAMPLE_COUNT_64_BIT` (`VkSampleCountFlagBits`).
pub const VK_SAMPLE_COUNT_64_BIT: u32 = 0x40;

/// `VK_SHADER_STAGE_VERTEX_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_VERTEX_BIT: u32 = 0x1;
/// `VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT: u32 = 0x2;
/// `VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT: u32 = 0x4;
/// `VK_SHADER_STAGE_GEOMETRY_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_GEOMETRY_BIT: u32 = 0x8;
/// `VK_SHADER_STAGE_FRAGMENT_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_FRAGMENT_BIT: u32 = 0x10;
/// `VK_SHADER_STAGE_COMPUTE_BIT` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_COMPUTE_BIT: u32 = 0x20;
/// `VK_SHADER_STAGE_ALL_GRAPHICS` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_ALL_GRAPHICS: u32 = 0x1f;
/// `VK_SHADER_STAGE_ALL` (`VkShaderStageFlagBits`).
pub const VK_SHADER_STAGE_ALL: u32 = 0x7fffffff;

/// `sType` de `VkApplicationInfo`.
pub const VK_STRUCTURE_TYPE_APPLICATION_INFO: VkStructureType = 0;
/// `sType` de `VkBufferCreateInfo`.
pub const VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO: VkStructureType = 12;
/// `sType` de `VkBufferMemoryBarrier`.
pub const VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER: VkStructureType = 44;
/// `sType` de `VkCommandBufferAllocateInfo`.
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: VkStructureType = 40;
/// `sType` de `VkCommandBufferBeginInfo`.
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: VkStructureType = 42;
/// `sType` de `VkCommandBufferInheritanceInfo`.
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO: VkStructureType = 41;
/// `sType` de `VkCommandPoolCreateInfo`.
pub const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: VkStructureType = 39;
/// `sType` de `VkCopyDescriptorSet`.
pub const VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET: VkStructureType = 36;
/// `sType` de `VkDescriptorPoolCreateInfo`.
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO: VkStructureType = 33;
/// `sType` de `VkDescriptorSetAllocateInfo`.
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO: VkStructureType = 34;
/// `sType` de `VkDescriptorSetLayoutCreateInfo`.
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO: VkStructureType = 32;
/// `sType` de `VkDeviceCreateInfo`.
pub const VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO: VkStructureType = 3;
/// `sType` de `VkDeviceQueueCreateInfo`.
pub const VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: VkStructureType = 2;
/// `sType` de `VkDeviceQueueInfo2`.
pub const VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2: VkStructureType = 1000145003;
/// `sType` de `VkDeviceQueueTimelineInfoMESA`.
pub const VK_STRUCTURE_TYPE_DEVICE_QUEUE_TIMELINE_INFO_MESA: VkStructureType = 1000384005;
/// `sType` de `VkExportMemoryAllocateInfo`.
pub const VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO: VkStructureType = 1000072002;
/// `sType` de `VkFenceCreateInfo`.
pub const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: VkStructureType = 8;
/// `sType` de `VkFramebufferCreateInfo`.
pub const VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO: VkStructureType = 37;
/// `sType` de `VkGraphicsPipelineCreateInfo`.
pub const VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO: VkStructureType = 28;
/// `sType` de `VkImageCreateInfo`.
pub const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: VkStructureType = 14;
/// `sType` de `VkImageMemoryBarrier`.
pub const VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER: VkStructureType = 45;
/// `sType` de `VkImageViewCreateInfo`.
pub const VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO: VkStructureType = 15;
/// `sType` de `VkInstanceCreateInfo`.
pub const VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO: VkStructureType = 1;
/// `sType` de `VkMemoryAllocateInfo`.
pub const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: VkStructureType = 5;
/// `sType` de `VkMemoryBarrier`.
pub const VK_STRUCTURE_TYPE_MEMORY_BARRIER: VkStructureType = 46;
/// `sType` de `VkMemoryResourcePropertiesMESA`.
pub const VK_STRUCTURE_TYPE_MEMORY_RESOURCE_PROPERTIES_MESA: VkStructureType = 1000384001;
/// `sType` de `VkPipelineColorBlendStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO: VkStructureType = 26;
/// `sType` de `VkPipelineDepthStencilStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO: VkStructureType = 25;
/// `sType` de `VkPipelineDynamicStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO: VkStructureType = 27;
/// `sType` de `VkPipelineInputAssemblyStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO: VkStructureType = 20;
/// `sType` de `VkPipelineLayoutCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO: VkStructureType = 30;
/// `sType` de `VkPipelineMultisampleStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO: VkStructureType = 24;
/// `sType` de `VkPipelineRasterizationStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO: VkStructureType = 23;
/// `sType` de `VkPipelineShaderStageCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO: VkStructureType = 18;
/// `sType` de `VkPipelineTessellationStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO: VkStructureType = 21;
/// `sType` de `VkPipelineVertexInputStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO: VkStructureType = 19;
/// `sType` de `VkPipelineViewportStateCreateInfo`.
pub const VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO: VkStructureType = 22;
/// `sType` de `VkRenderPassBeginInfo`.
pub const VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO: VkStructureType = 43;
/// `sType` de `VkRenderPassCreateInfo`.
pub const VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO: VkStructureType = 38;
/// `sType` de `VkRingCreateInfoMESA`.
pub const VK_STRUCTURE_TYPE_RING_CREATE_INFO_MESA: VkStructureType = 1000384000;
/// `sType` de `VkSamplerCreateInfo`.
pub const VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO: VkStructureType = 31;
/// `sType` de `VkShaderModuleCreateInfo`.
pub const VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO: VkStructureType = 16;
/// `sType` de `VkSubmitInfo`.
pub const VK_STRUCTURE_TYPE_SUBMIT_INFO: VkStructureType = 4;
/// `sType` de `VkWriteDescriptorSet`.
pub const VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET: VkStructureType = 35;

/// Un maillon d'une chaîne `pNext`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VkChain<'a> {
    /// `VkExportMemoryAllocateInfo`.
    VkExportMemoryAllocateInfo(VkExportMemoryAllocateInfo<'a>),
    /// `VkDeviceQueueTimelineInfoMESA`.
    VkDeviceQueueTimelineInfoMESA(VkDeviceQueueTimelineInfoMESA<'a>),
}

/// `VkApplicationInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkApplicationInfo<'a> {
    /// `pApplicationName`.
    pub p_application_name: Option<&'a str>,
    /// `applicationVersion`.
    pub application_version: u32,
    /// `pEngineName`.
    pub p_engine_name: Option<&'a str>,
    /// `engineVersion`.
    pub engine_version: u32,
    /// `apiVersion`.
    pub api_version: u32,
}

impl VkApplicationInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_APPLICATION_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        match self.p_application_name { Some(text) => enc.string(text)?, None => enc.array_size(0)? }
        enc.u32(self.application_version)?;
        match self.p_engine_name { Some(text) => enc.string(text)?, None => enc.array_size(0)? }
        enc.u32(self.engine_version)?;
        enc.u32(self.api_version)?;
        Ok(())
    }

}

/// `VkAttachmentDescription`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkAttachmentDescription {
    /// `flags`.
    pub flags: VkAttachmentDescriptionFlags,
    /// `format`.
    pub format: VkFormat,
    /// `samples`.
    pub samples: VkSampleCountFlagBits,
    /// `loadOp`.
    pub load_op: VkAttachmentLoadOp,
    /// `storeOp`.
    pub store_op: VkAttachmentStoreOp,
    /// `stencilLoadOp`.
    pub stencil_load_op: VkAttachmentLoadOp,
    /// `stencilStoreOp`.
    pub stencil_store_op: VkAttachmentStoreOp,
    /// `initialLayout`.
    pub initial_layout: VkImageLayout,
    /// `finalLayout`.
    pub final_layout: VkImageLayout,
}

impl VkAttachmentDescription {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.i32(self.format)?;
        enc.u32(self.samples)?;
        enc.i32(self.load_op)?;
        enc.i32(self.store_op)?;
        enc.i32(self.stencil_load_op)?;
        enc.i32(self.stencil_store_op)?;
        enc.i32(self.initial_layout)?;
        enc.i32(self.final_layout)?;
        Ok(())
    }

}

/// `VkAttachmentReference`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkAttachmentReference {
    /// `attachment`.
    pub attachment: u32,
    /// `layout`.
    pub layout: VkImageLayout,
}

impl VkAttachmentReference {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.attachment)?;
        enc.i32(self.layout)?;
        Ok(())
    }

}

/// `VkBufferCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkBufferCreateInfo<'a> {
    /// `flags`.
    pub flags: VkBufferCreateFlags,
    /// `size`.
    pub size: VkDeviceSize,
    /// `usage`.
    pub usage: VkBufferUsageFlags,
    /// `sharingMode`.
    pub sharing_mode: VkSharingMode,
    /// `queueFamilyIndexCount`.
    pub queue_family_index_count: u32,
    /// `pQueueFamilyIndices`.
    pub p_queue_family_indices: &'a [u32],
}

impl VkBufferCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u64(self.size)?;
        enc.u32(self.usage)?;
        enc.i32(self.sharing_mode)?;
        enc.u32(self.queue_family_index_count)?;
        if !self.p_queue_family_indices.is_empty() && u64::try_from(self.p_queue_family_indices.len()) != Ok(u64::from(self.queue_family_index_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_queue_family_indices.len())?;
        for value in self.p_queue_family_indices { enc.u32(*value)?; }
        Ok(())
    }

}

/// `VkBufferImageCopy`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkBufferImageCopy {
    /// `bufferOffset`.
    pub buffer_offset: VkDeviceSize,
    /// `bufferRowLength`.
    pub buffer_row_length: u32,
    /// `bufferImageHeight`.
    pub buffer_image_height: u32,
    /// `imageSubresource`.
    pub image_subresource: VkImageSubresourceLayers,
    /// `imageOffset`.
    pub image_offset: VkOffset3D,
    /// `imageExtent`.
    pub image_extent: VkExtent3D,
}

impl VkBufferImageCopy {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.buffer_offset)?;
        enc.u32(self.buffer_row_length)?;
        enc.u32(self.buffer_image_height)?;
        self.image_subresource.encode(enc)?;
        self.image_offset.encode(enc)?;
        self.image_extent.encode(enc)?;
        Ok(())
    }

}

/// `VkBufferMemoryBarrier`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkBufferMemoryBarrier {
    /// `srcAccessMask`.
    pub src_access_mask: VkAccessFlags,
    /// `dstAccessMask`.
    pub dst_access_mask: VkAccessFlags,
    /// `srcQueueFamilyIndex`.
    pub src_queue_family_index: u32,
    /// `dstQueueFamilyIndex`.
    pub dst_queue_family_index: u32,
    /// `buffer`.
    pub buffer: VkBuffer,
    /// `offset`.
    pub offset: VkDeviceSize,
    /// `size`.
    pub size: VkDeviceSize,
}

impl VkBufferMemoryBarrier {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.src_access_mask)?;
        enc.u32(self.dst_access_mask)?;
        enc.u32(self.src_queue_family_index)?;
        enc.u32(self.dst_queue_family_index)?;
        enc.u64(self.buffer.0)?;
        enc.u64(self.offset)?;
        enc.u64(self.size)?;
        Ok(())
    }

}

/// `VkClearColorValue` : le rang du membre est son étiquette sur le fil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VkClearColorValue {
    /// `float32`.
    Float32([f32; 4]),
    /// `int32`.
    Int32([i32; 4]),
    /// `uint32`.
    Uint32([u32; 4]),
}

impl Default for VkClearColorValue {
    fn default() -> Self {
        Self::Float32(Default::default())
    }
}

impl VkClearColorValue {
    /// Écrit l'étiquette puis le membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        match *self {
            Self::Float32(value) => {
                enc.u32(0)?;
                enc.array_size(4)?;
                for value in value { enc.f32(value)?; }
            }
            Self::Int32(value) => {
                enc.u32(1)?;
                enc.array_size(4)?;
                for value in value { enc.i32(value)?; }
            }
            Self::Uint32(value) => {
                enc.u32(2)?;
                enc.array_size(4)?;
                for value in value { enc.u32(value)?; }
            }
        }
        Ok(())
    }
}

/// `VkClearDepthStencilValue`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkClearDepthStencilValue {
    /// `depth`.
    pub depth: f32,
    /// `stencil`.
    pub stencil: u32,
}

impl VkClearDepthStencilValue {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.f32(self.depth)?;
        enc.u32(self.stencil)?;
        Ok(())
    }

}

/// `VkClearValue` : le rang du membre est son étiquette sur le fil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VkClearValue {
    /// `color`.
    Color(VkClearColorValue),
    /// `depthStencil`.
    DepthStencil(VkClearDepthStencilValue),
}

impl Default for VkClearValue {
    fn default() -> Self {
        Self::Color(Default::default())
    }
}

impl VkClearValue {
    /// Écrit l'étiquette puis le membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        match *self {
            Self::Color(value) => {
                enc.u32(0)?;
                value.encode(enc)?;
            }
            Self::DepthStencil(value) => {
                enc.u32(1)?;
                value.encode(enc)?;
            }
        }
        Ok(())
    }
}

/// `VkCommandBufferAllocateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandBufferAllocateInfo {
    /// `commandPool`.
    pub command_pool: VkCommandPool,
    /// `level`.
    pub level: VkCommandBufferLevel,
    /// `commandBufferCount`.
    pub command_buffer_count: u32,
}

impl VkCommandBufferAllocateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.command_pool.0)?;
        enc.i32(self.level)?;
        enc.u32(self.command_buffer_count)?;
        Ok(())
    }

}

/// `VkCommandBufferBeginInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandBufferBeginInfo<'a> {
    /// `flags`.
    pub flags: VkCommandBufferUsageFlags,
    /// `pInheritanceInfo`.
    pub p_inheritance_info: Option<&'a VkCommandBufferInheritanceInfo>,
}

impl VkCommandBufferBeginInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.simple_pointer(self.p_inheritance_info.is_some())?;
        if let Some(value) = self.p_inheritance_info { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkCommandBufferInheritanceInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandBufferInheritanceInfo {
    /// `renderPass`.
    pub render_pass: VkRenderPass,
    /// `subpass`.
    pub subpass: u32,
    /// `framebuffer`.
    pub framebuffer: VkFramebuffer,
    /// `occlusionQueryEnable`.
    pub occlusion_query_enable: VkBool32,
    /// `queryFlags`.
    pub query_flags: VkQueryControlFlags,
    /// `pipelineStatistics`.
    pub pipeline_statistics: VkQueryPipelineStatisticFlags,
}

impl VkCommandBufferInheritanceInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.render_pass.0)?;
        enc.u32(self.subpass)?;
        enc.u64(self.framebuffer.0)?;
        enc.u32(self.occlusion_query_enable)?;
        enc.u32(self.query_flags)?;
        enc.u32(self.pipeline_statistics)?;
        Ok(())
    }

}

/// `VkCommandPoolCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandPoolCreateInfo {
    /// `flags`.
    pub flags: VkCommandPoolCreateFlags,
    /// `queueFamilyIndex`.
    pub queue_family_index: u32,
}

impl VkCommandPoolCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.queue_family_index)?;
        Ok(())
    }

}

/// `VkCommandStreamDependencyMESA`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandStreamDependencyMESA {
    /// `srcCommandStream`.
    pub src_command_stream: u32,
    /// `dstCommandStream`.
    pub dst_command_stream: u32,
}

impl VkCommandStreamDependencyMESA {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.src_command_stream)?;
        enc.u32(self.dst_command_stream)?;
        Ok(())
    }

}

/// `VkCommandStreamDescriptionMESA`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCommandStreamDescriptionMESA {
    /// `resourceId`.
    pub resource_id: u32,
    /// `offset`.
    pub offset: u64,
    /// `size`.
    pub size: u64,
}

impl VkCommandStreamDescriptionMESA {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.resource_id)?;
        enc.u64(self.offset)?;
        enc.u64(self.size)?;
        Ok(())
    }

}

/// `VkComponentMapping`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkComponentMapping {
    /// `r`.
    pub r: VkComponentSwizzle,
    /// `g`.
    pub g: VkComponentSwizzle,
    /// `b`.
    pub b: VkComponentSwizzle,
    /// `a`.
    pub a: VkComponentSwizzle,
}

impl VkComponentMapping {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(self.r)?;
        enc.i32(self.g)?;
        enc.i32(self.b)?;
        enc.i32(self.a)?;
        Ok(())
    }

}

/// `VkCopyDescriptorSet`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkCopyDescriptorSet {
    /// `srcSet`.
    pub src_set: VkDescriptorSet,
    /// `srcBinding`.
    pub src_binding: u32,
    /// `srcArrayElement`.
    pub src_array_element: u32,
    /// `dstSet`.
    pub dst_set: VkDescriptorSet,
    /// `dstBinding`.
    pub dst_binding: u32,
    /// `dstArrayElement`.
    pub dst_array_element: u32,
    /// `descriptorCount`.
    pub descriptor_count: u32,
}

impl VkCopyDescriptorSet {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.src_set.0)?;
        enc.u32(self.src_binding)?;
        enc.u32(self.src_array_element)?;
        enc.u64(self.dst_set.0)?;
        enc.u32(self.dst_binding)?;
        enc.u32(self.dst_array_element)?;
        enc.u32(self.descriptor_count)?;
        Ok(())
    }

}

/// `VkDescriptorBufferInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorBufferInfo {
    /// `buffer`.
    pub buffer: VkBuffer,
    /// `offset`.
    pub offset: VkDeviceSize,
    /// `range`.
    pub range: VkDeviceSize,
}

impl VkDescriptorBufferInfo {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.buffer.0)?;
        enc.u64(self.offset)?;
        enc.u64(self.range)?;
        Ok(())
    }

}

/// `VkDescriptorImageInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorImageInfo {
    /// `sampler`.
    pub sampler: VkSampler,
    /// `imageView`.
    pub image_view: VkImageView,
    /// `imageLayout`.
    pub image_layout: VkImageLayout,
}

impl VkDescriptorImageInfo {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.sampler.0)?;
        enc.u64(self.image_view.0)?;
        enc.i32(self.image_layout)?;
        Ok(())
    }

}

/// `VkDescriptorPoolCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorPoolCreateInfo<'a> {
    /// `flags`.
    pub flags: VkDescriptorPoolCreateFlags,
    /// `maxSets`.
    pub max_sets: u32,
    /// `poolSizeCount`.
    pub pool_size_count: u32,
    /// `pPoolSizes`.
    pub p_pool_sizes: &'a [VkDescriptorPoolSize],
}

impl VkDescriptorPoolCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.max_sets)?;
        enc.u32(self.pool_size_count)?;
        if !self.p_pool_sizes.is_empty() && u64::try_from(self.p_pool_sizes.len()) != Ok(u64::from(self.pool_size_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_pool_sizes.len())?;
        for value in self.p_pool_sizes { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkDescriptorPoolSize`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorPoolSize {
    /// `type`.
    pub r#type: VkDescriptorType,
    /// `descriptorCount`.
    pub descriptor_count: u32,
}

impl VkDescriptorPoolSize {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(self.r#type)?;
        enc.u32(self.descriptor_count)?;
        Ok(())
    }

}

/// `VkDescriptorSetAllocateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorSetAllocateInfo<'a> {
    /// `descriptorPool`.
    pub descriptor_pool: VkDescriptorPool,
    /// `descriptorSetCount`.
    pub descriptor_set_count: u32,
    /// `pSetLayouts`.
    pub p_set_layouts: &'a [VkDescriptorSetLayout],
}

impl VkDescriptorSetAllocateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.descriptor_pool.0)?;
        enc.u32(self.descriptor_set_count)?;
        if !self.p_set_layouts.is_empty() && u64::try_from(self.p_set_layouts.len()) != Ok(u64::from(self.descriptor_set_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_set_layouts.len())?;
        for value in self.p_set_layouts { enc.u64(value.0)?; }
        Ok(())
    }

}

/// `VkDescriptorSetLayoutBinding`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorSetLayoutBinding<'a> {
    /// `binding`.
    pub binding: u32,
    /// `descriptorType`.
    pub descriptor_type: VkDescriptorType,
    /// `descriptorCount`.
    pub descriptor_count: u32,
    /// `stageFlags`.
    pub stage_flags: VkShaderStageFlags,
    /// `pImmutableSamplers`.
    pub p_immutable_samplers: &'a [VkSampler],
}

impl VkDescriptorSetLayoutBinding<'_> {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.binding)?;
        enc.i32(self.descriptor_type)?;
        enc.u32(self.descriptor_count)?;
        enc.u32(self.stage_flags)?;
        if !self.p_immutable_samplers.is_empty() && u64::try_from(self.p_immutable_samplers.len()) != Ok(u64::from(self.descriptor_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_immutable_samplers.len())?;
        for value in self.p_immutable_samplers { enc.u64(value.0)?; }
        Ok(())
    }

}

/// `VkDescriptorSetLayoutCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDescriptorSetLayoutCreateInfo<'a> {
    /// `flags`.
    pub flags: VkDescriptorSetLayoutCreateFlags,
    /// `bindingCount`.
    pub binding_count: u32,
    /// `pBindings`.
    pub p_bindings: &'a [VkDescriptorSetLayoutBinding<'a>],
}

impl VkDescriptorSetLayoutCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.binding_count)?;
        if !self.p_bindings.is_empty() && u64::try_from(self.p_bindings.len()) != Ok(u64::from(self.binding_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_bindings.len())?;
        for value in self.p_bindings { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkDeviceCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDeviceCreateInfo<'a> {
    /// `flags`.
    pub flags: VkDeviceCreateFlags,
    /// `queueCreateInfoCount`.
    pub queue_create_info_count: u32,
    /// `pQueueCreateInfos`.
    pub p_queue_create_infos: &'a [VkDeviceQueueCreateInfo<'a>],
    /// `enabledLayerCount`.
    pub enabled_layer_count: u32,
    /// `ppEnabledLayerNames`.
    pub pp_enabled_layer_names: &'a [&'a str],
    /// `enabledExtensionCount`.
    pub enabled_extension_count: u32,
    /// `ppEnabledExtensionNames`.
    pub pp_enabled_extension_names: &'a [&'a str],
    /// `pEnabledFeatures`.
    pub p_enabled_features: Option<&'a VkPhysicalDeviceFeatures>,
}

impl VkDeviceCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.queue_create_info_count)?;
        if !self.p_queue_create_infos.is_empty() && u64::try_from(self.p_queue_create_infos.len()) != Ok(u64::from(self.queue_create_info_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_queue_create_infos.len())?;
        for value in self.p_queue_create_infos { value.encode(enc)?; }
        enc.u32(self.enabled_layer_count)?;
        if !self.pp_enabled_layer_names.is_empty() && u64::try_from(self.pp_enabled_layer_names.len()) != Ok(u64::from(self.enabled_layer_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.pp_enabled_layer_names.len())?;
        for text in self.pp_enabled_layer_names { enc.string(text)?; }
        enc.u32(self.enabled_extension_count)?;
        if !self.pp_enabled_extension_names.is_empty() && u64::try_from(self.pp_enabled_extension_names.len()) != Ok(u64::from(self.enabled_extension_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.pp_enabled_extension_names.len())?;
        for text in self.pp_enabled_extension_names { enc.string(text)?; }
        enc.simple_pointer(self.p_enabled_features.is_some())?;
        if let Some(value) = self.p_enabled_features { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkDeviceQueueCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDeviceQueueCreateInfo<'a> {
    /// `flags`.
    pub flags: VkDeviceQueueCreateFlags,
    /// `queueFamilyIndex`.
    pub queue_family_index: u32,
    /// `queueCount`.
    pub queue_count: u32,
    /// `pQueuePriorities`.
    pub p_queue_priorities: &'a [f32],
}

impl VkDeviceQueueCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.queue_family_index)?;
        enc.u32(self.queue_count)?;
        if !self.p_queue_priorities.is_empty() && u64::try_from(self.p_queue_priorities.len()) != Ok(u64::from(self.queue_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_queue_priorities.len())?;
        for value in self.p_queue_priorities { enc.f32(*value)?; }
        Ok(())
    }

}

/// `VkDeviceQueueInfo2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDeviceQueueInfo2<'a> {
    /// Suite de la chaîne `pNext`.
    pub p_next: Option<&'a VkChain<'a>>,
    /// `flags`.
    pub flags: VkDeviceQueueCreateFlags,
    /// `queueFamilyIndex`.
    pub queue_family_index: u32,
    /// `queueIndex`.
    pub queue_index: u32,
}

impl VkDeviceQueueInfo2<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2)?;
        chain_vk_device_queue_info2(self.p_next, enc)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.queue_family_index)?;
        enc.u32(self.queue_index)?;
        Ok(())
    }

}

/// Écrit la chaîne `pNext` de `VkDeviceQueueInfo2`.
fn chain_vk_device_queue_info2(next: Option<&VkChain<'_>>, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
    match next {
        None => enc.simple_pointer(false),
        Some(VkChain::VkDeviceQueueTimelineInfoMESA(s)) => {
            enc.simple_pointer(true)?;
            enc.i32(VK_STRUCTURE_TYPE_DEVICE_QUEUE_TIMELINE_INFO_MESA)?;
            chain_vk_device_queue_info2(s.p_next, enc)?;
            s.encode_self(enc)
        }
        Some(_) => Err(EncodeError::Chain),
    }
}

/// `VkDeviceQueueTimelineInfoMESA`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkDeviceQueueTimelineInfoMESA<'a> {
    /// Suite de la chaîne `pNext`.
    pub p_next: Option<&'a VkChain<'a>>,
    /// `ringIdx`.
    pub ring_idx: u32,
}

impl VkDeviceQueueTimelineInfoMESA<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_DEVICE_QUEUE_TIMELINE_INFO_MESA)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.ring_idx)?;
        Ok(())
    }

}

/// `VkExportMemoryAllocateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkExportMemoryAllocateInfo<'a> {
    /// Suite de la chaîne `pNext`.
    pub p_next: Option<&'a VkChain<'a>>,
    /// `handleTypes`.
    pub handle_types: VkExternalMemoryHandleTypeFlags,
}

impl VkExportMemoryAllocateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.handle_types)?;
        Ok(())
    }

}

/// `VkExtensionProperties`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VkExtensionProperties {
    /// `extensionName`.
    pub extension_name: [u8; 256],
    /// `specVersion`.
    pub spec_version: u32,
}

impl Default for VkExtensionProperties {
    fn default() -> Self {
        Self {
            extension_name: [Default::default(); 256],
            spec_version: Default::default(),
        }
    }
}

impl VkExtensionProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        if dec.array_size(256)? != 256 { return Err(DecodeError::Count); }
        dec.blob(&mut self.extension_name)?;
        if let Some(last) = self.extension_name.last_mut() { *last = 0; }
        self.spec_version = dec.u32()?;
        Ok(())
    }

}

/// `VkExtent2D`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkExtent2D {
    /// `width`.
    pub width: u32,
    /// `height`.
    pub height: u32,
}

impl VkExtent2D {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.width)?;
        enc.u32(self.height)?;
        Ok(())
    }

}

/// `VkExtent3D`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkExtent3D {
    /// `width`.
    pub width: u32,
    /// `height`.
    pub height: u32,
    /// `depth`.
    pub depth: u32,
}

impl VkExtent3D {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.width)?;
        enc.u32(self.height)?;
        enc.u32(self.depth)?;
        Ok(())
    }

    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.width = dec.u32()?;
        self.height = dec.u32()?;
        self.depth = dec.u32()?;
        Ok(())
    }

}

/// `VkFenceCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkFenceCreateInfo {
    /// `flags`.
    pub flags: VkFenceCreateFlags,
}

impl VkFenceCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_FENCE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        Ok(())
    }

}

/// `VkFormatProperties`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkFormatProperties {
    /// `linearTilingFeatures`.
    pub linear_tiling_features: VkFormatFeatureFlags,
    /// `optimalTilingFeatures`.
    pub optimal_tiling_features: VkFormatFeatureFlags,
    /// `bufferFeatures`.
    pub buffer_features: VkFormatFeatureFlags,
}

impl VkFormatProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.linear_tiling_features = dec.u32()?;
        self.optimal_tiling_features = dec.u32()?;
        self.buffer_features = dec.u32()?;
        Ok(())
    }

}

/// `VkFramebufferCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkFramebufferCreateInfo<'a> {
    /// `flags`.
    pub flags: VkFramebufferCreateFlags,
    /// `renderPass`.
    pub render_pass: VkRenderPass,
    /// `attachmentCount`.
    pub attachment_count: u32,
    /// `pAttachments`.
    pub p_attachments: &'a [VkImageView],
    /// `width`.
    pub width: u32,
    /// `height`.
    pub height: u32,
    /// `layers`.
    pub layers: u32,
}

impl VkFramebufferCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u64(self.render_pass.0)?;
        enc.u32(self.attachment_count)?;
        if !self.p_attachments.is_empty() && u64::try_from(self.p_attachments.len()) != Ok(u64::from(self.attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_attachments.len())?;
        for value in self.p_attachments { enc.u64(value.0)?; }
        enc.u32(self.width)?;
        enc.u32(self.height)?;
        enc.u32(self.layers)?;
        Ok(())
    }

}

/// `VkGraphicsPipelineCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkGraphicsPipelineCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineCreateFlags,
    /// `stageCount`.
    pub stage_count: u32,
    /// `pStages`.
    pub p_stages: &'a [VkPipelineShaderStageCreateInfo<'a>],
    /// `pVertexInputState`.
    pub p_vertex_input_state: Option<&'a VkPipelineVertexInputStateCreateInfo<'a>>,
    /// `pInputAssemblyState`.
    pub p_input_assembly_state: Option<&'a VkPipelineInputAssemblyStateCreateInfo>,
    /// `pTessellationState`.
    pub p_tessellation_state: Option<&'a VkPipelineTessellationStateCreateInfo>,
    /// `pViewportState`.
    pub p_viewport_state: Option<&'a VkPipelineViewportStateCreateInfo<'a>>,
    /// `pRasterizationState`.
    pub p_rasterization_state: Option<&'a VkPipelineRasterizationStateCreateInfo>,
    /// `pMultisampleState`.
    pub p_multisample_state: Option<&'a VkPipelineMultisampleStateCreateInfo<'a>>,
    /// `pDepthStencilState`.
    pub p_depth_stencil_state: Option<&'a VkPipelineDepthStencilStateCreateInfo>,
    /// `pColorBlendState`.
    pub p_color_blend_state: Option<&'a VkPipelineColorBlendStateCreateInfo<'a>>,
    /// `pDynamicState`.
    pub p_dynamic_state: Option<&'a VkPipelineDynamicStateCreateInfo<'a>>,
    /// `layout`.
    pub layout: VkPipelineLayout,
    /// `renderPass`.
    pub render_pass: VkRenderPass,
    /// `subpass`.
    pub subpass: u32,
    /// `basePipelineHandle`.
    pub base_pipeline_handle: VkPipeline,
    /// `basePipelineIndex`.
    pub base_pipeline_index: i32,
}

impl VkGraphicsPipelineCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.stage_count)?;
        if !self.p_stages.is_empty() && u64::try_from(self.p_stages.len()) != Ok(u64::from(self.stage_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_stages.len())?;
        for value in self.p_stages { value.encode(enc)?; }
        enc.simple_pointer(self.p_vertex_input_state.is_some())?;
        if let Some(value) = self.p_vertex_input_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_input_assembly_state.is_some())?;
        if let Some(value) = self.p_input_assembly_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_tessellation_state.is_some())?;
        if let Some(value) = self.p_tessellation_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_viewport_state.is_some())?;
        if let Some(value) = self.p_viewport_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_rasterization_state.is_some())?;
        if let Some(value) = self.p_rasterization_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_multisample_state.is_some())?;
        if let Some(value) = self.p_multisample_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_depth_stencil_state.is_some())?;
        if let Some(value) = self.p_depth_stencil_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_color_blend_state.is_some())?;
        if let Some(value) = self.p_color_blend_state { value.encode(enc)?; }
        enc.simple_pointer(self.p_dynamic_state.is_some())?;
        if let Some(value) = self.p_dynamic_state { value.encode(enc)?; }
        enc.u64(self.layout.0)?;
        enc.u64(self.render_pass.0)?;
        enc.u32(self.subpass)?;
        enc.u64(self.base_pipeline_handle.0)?;
        enc.i32(self.base_pipeline_index)?;
        Ok(())
    }

}

/// `VkImageCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageCreateInfo<'a> {
    /// `flags`.
    pub flags: VkImageCreateFlags,
    /// `imageType`.
    pub image_type: VkImageType,
    /// `format`.
    pub format: VkFormat,
    /// `extent`.
    pub extent: VkExtent3D,
    /// `mipLevels`.
    pub mip_levels: u32,
    /// `arrayLayers`.
    pub array_layers: u32,
    /// `samples`.
    pub samples: VkSampleCountFlagBits,
    /// `tiling`.
    pub tiling: VkImageTiling,
    /// `usage`.
    pub usage: VkImageUsageFlags,
    /// `sharingMode`.
    pub sharing_mode: VkSharingMode,
    /// `queueFamilyIndexCount`.
    pub queue_family_index_count: u32,
    /// `pQueueFamilyIndices`.
    pub p_queue_family_indices: &'a [u32],
    /// `initialLayout`.
    pub initial_layout: VkImageLayout,
}

impl VkImageCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.i32(self.image_type)?;
        enc.i32(self.format)?;
        self.extent.encode(enc)?;
        enc.u32(self.mip_levels)?;
        enc.u32(self.array_layers)?;
        enc.u32(self.samples)?;
        enc.i32(self.tiling)?;
        enc.u32(self.usage)?;
        enc.i32(self.sharing_mode)?;
        enc.u32(self.queue_family_index_count)?;
        if !self.p_queue_family_indices.is_empty() && u64::try_from(self.p_queue_family_indices.len()) != Ok(u64::from(self.queue_family_index_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_queue_family_indices.len())?;
        for value in self.p_queue_family_indices { enc.u32(*value)?; }
        enc.i32(self.initial_layout)?;
        Ok(())
    }

}

/// `VkImageFormatProperties`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageFormatProperties {
    /// `maxExtent`.
    pub max_extent: VkExtent3D,
    /// `maxMipLevels`.
    pub max_mip_levels: u32,
    /// `maxArrayLayers`.
    pub max_array_layers: u32,
    /// `sampleCounts`.
    pub sample_counts: VkSampleCountFlags,
    /// `maxResourceSize`.
    pub max_resource_size: VkDeviceSize,
}

impl VkImageFormatProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        self.max_extent.encode_partial(enc)?;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.max_extent.decode(dec)?;
        self.max_mip_levels = dec.u32()?;
        self.max_array_layers = dec.u32()?;
        self.sample_counts = dec.u32()?;
        self.max_resource_size = dec.u64()?;
        Ok(())
    }

}

/// `VkImageMemoryBarrier`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageMemoryBarrier {
    /// `srcAccessMask`.
    pub src_access_mask: VkAccessFlags,
    /// `dstAccessMask`.
    pub dst_access_mask: VkAccessFlags,
    /// `oldLayout`.
    pub old_layout: VkImageLayout,
    /// `newLayout`.
    pub new_layout: VkImageLayout,
    /// `srcQueueFamilyIndex`.
    pub src_queue_family_index: u32,
    /// `dstQueueFamilyIndex`.
    pub dst_queue_family_index: u32,
    /// `image`.
    pub image: VkImage,
    /// `subresourceRange`.
    pub subresource_range: VkImageSubresourceRange,
}

impl VkImageMemoryBarrier {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.src_access_mask)?;
        enc.u32(self.dst_access_mask)?;
        enc.i32(self.old_layout)?;
        enc.i32(self.new_layout)?;
        enc.u32(self.src_queue_family_index)?;
        enc.u32(self.dst_queue_family_index)?;
        enc.u64(self.image.0)?;
        self.subresource_range.encode(enc)?;
        Ok(())
    }

}

/// `VkImageSubresource`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageSubresource {
    /// `aspectMask`.
    pub aspect_mask: VkImageAspectFlags,
    /// `mipLevel`.
    pub mip_level: u32,
    /// `arrayLayer`.
    pub array_layer: u32,
}

impl VkImageSubresource {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.aspect_mask)?;
        enc.u32(self.mip_level)?;
        enc.u32(self.array_layer)?;
        Ok(())
    }

}

/// `VkImageSubresourceLayers`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageSubresourceLayers {
    /// `aspectMask`.
    pub aspect_mask: VkImageAspectFlags,
    /// `mipLevel`.
    pub mip_level: u32,
    /// `baseArrayLayer`.
    pub base_array_layer: u32,
    /// `layerCount`.
    pub layer_count: u32,
}

impl VkImageSubresourceLayers {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.aspect_mask)?;
        enc.u32(self.mip_level)?;
        enc.u32(self.base_array_layer)?;
        enc.u32(self.layer_count)?;
        Ok(())
    }

}

/// `VkImageSubresourceRange`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageSubresourceRange {
    /// `aspectMask`.
    pub aspect_mask: VkImageAspectFlags,
    /// `baseMipLevel`.
    pub base_mip_level: u32,
    /// `levelCount`.
    pub level_count: u32,
    /// `baseArrayLayer`.
    pub base_array_layer: u32,
    /// `layerCount`.
    pub layer_count: u32,
}

impl VkImageSubresourceRange {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.aspect_mask)?;
        enc.u32(self.base_mip_level)?;
        enc.u32(self.level_count)?;
        enc.u32(self.base_array_layer)?;
        enc.u32(self.layer_count)?;
        Ok(())
    }

}

/// `VkImageViewCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkImageViewCreateInfo {
    /// `flags`.
    pub flags: VkImageViewCreateFlags,
    /// `image`.
    pub image: VkImage,
    /// `viewType`.
    pub view_type: VkImageViewType,
    /// `format`.
    pub format: VkFormat,
    /// `components`.
    pub components: VkComponentMapping,
    /// `subresourceRange`.
    pub subresource_range: VkImageSubresourceRange,
}

impl VkImageViewCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u64(self.image.0)?;
        enc.i32(self.view_type)?;
        enc.i32(self.format)?;
        self.components.encode(enc)?;
        self.subresource_range.encode(enc)?;
        Ok(())
    }

}

/// `VkInstanceCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkInstanceCreateInfo<'a> {
    /// `flags`.
    pub flags: VkInstanceCreateFlags,
    /// `pApplicationInfo`.
    pub p_application_info: Option<&'a VkApplicationInfo<'a>>,
    /// `enabledLayerCount`.
    pub enabled_layer_count: u32,
    /// `ppEnabledLayerNames`.
    pub pp_enabled_layer_names: &'a [&'a str],
    /// `enabledExtensionCount`.
    pub enabled_extension_count: u32,
    /// `ppEnabledExtensionNames`.
    pub pp_enabled_extension_names: &'a [&'a str],
}

impl VkInstanceCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.simple_pointer(self.p_application_info.is_some())?;
        if let Some(value) = self.p_application_info { value.encode(enc)?; }
        enc.u32(self.enabled_layer_count)?;
        if !self.pp_enabled_layer_names.is_empty() && u64::try_from(self.pp_enabled_layer_names.len()) != Ok(u64::from(self.enabled_layer_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.pp_enabled_layer_names.len())?;
        for text in self.pp_enabled_layer_names { enc.string(text)?; }
        enc.u32(self.enabled_extension_count)?;
        if !self.pp_enabled_extension_names.is_empty() && u64::try_from(self.pp_enabled_extension_names.len()) != Ok(u64::from(self.enabled_extension_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.pp_enabled_extension_names.len())?;
        for text in self.pp_enabled_extension_names { enc.string(text)?; }
        Ok(())
    }

}

/// `VkMemoryAllocateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryAllocateInfo<'a> {
    /// Suite de la chaîne `pNext`.
    pub p_next: Option<&'a VkChain<'a>>,
    /// `allocationSize`.
    pub allocation_size: VkDeviceSize,
    /// `memoryTypeIndex`.
    pub memory_type_index: u32,
}

impl VkMemoryAllocateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO)?;
        chain_vk_memory_allocate_info(self.p_next, enc)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.allocation_size)?;
        enc.u32(self.memory_type_index)?;
        Ok(())
    }

}

/// Écrit la chaîne `pNext` de `VkMemoryAllocateInfo`.
fn chain_vk_memory_allocate_info(next: Option<&VkChain<'_>>, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
    match next {
        None => enc.simple_pointer(false),
        Some(VkChain::VkExportMemoryAllocateInfo(s)) => {
            enc.simple_pointer(true)?;
            enc.i32(VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO)?;
            chain_vk_memory_allocate_info(s.p_next, enc)?;
            s.encode_self(enc)
        }
        Some(_) => Err(EncodeError::Chain),
    }
}

/// `VkMemoryBarrier`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryBarrier {
    /// `srcAccessMask`.
    pub src_access_mask: VkAccessFlags,
    /// `dstAccessMask`.
    pub dst_access_mask: VkAccessFlags,
}

impl VkMemoryBarrier {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_MEMORY_BARRIER)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.src_access_mask)?;
        enc.u32(self.dst_access_mask)?;
        Ok(())
    }

}

/// `VkMemoryHeap`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryHeap {
    /// `size`.
    pub size: VkDeviceSize,
    /// `flags`.
    pub flags: VkMemoryHeapFlags,
}

impl VkMemoryHeap {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.size = dec.u64()?;
        self.flags = dec.u32()?;
        Ok(())
    }

}

/// `VkMemoryRequirements`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryRequirements {
    /// `size`.
    pub size: VkDeviceSize,
    /// `alignment`.
    pub alignment: VkDeviceSize,
    /// `memoryTypeBits`.
    pub memory_type_bits: u32,
}

impl VkMemoryRequirements {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.size = dec.u64()?;
        self.alignment = dec.u64()?;
        self.memory_type_bits = dec.u32()?;
        Ok(())
    }

}

/// `VkMemoryResourcePropertiesMESA`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryResourcePropertiesMESA {
    /// `memoryTypeBits`.
    pub memory_type_bits: u32,
}

impl VkMemoryResourcePropertiesMESA {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_MEMORY_RESOURCE_PROPERTIES_MESA)?;
        enc.simple_pointer(false)?;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        if dec.i32()? != VK_STRUCTURE_TYPE_MEMORY_RESOURCE_PROPERTIES_MESA { return Err(DecodeError::Type); }
        if dec.simple_pointer()? { return Err(DecodeError::Pointer); }
        self.memory_type_bits = dec.u32()?;
        Ok(())
    }

}

/// `VkMemoryType`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkMemoryType {
    /// `propertyFlags`.
    pub property_flags: VkMemoryPropertyFlags,
    /// `heapIndex`.
    pub heap_index: u32,
}

impl VkMemoryType {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.property_flags = dec.u32()?;
        self.heap_index = dec.u32()?;
        Ok(())
    }

}

/// `VkOffset2D`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkOffset2D {
    /// `x`.
    pub x: i32,
    /// `y`.
    pub y: i32,
}

impl VkOffset2D {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(self.x)?;
        enc.i32(self.y)?;
        Ok(())
    }

}

/// `VkOffset3D`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkOffset3D {
    /// `x`.
    pub x: i32,
    /// `y`.
    pub y: i32,
    /// `z`.
    pub z: i32,
}

impl VkOffset3D {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(self.x)?;
        enc.i32(self.y)?;
        enc.i32(self.z)?;
        Ok(())
    }

}

/// `VkPhysicalDeviceFeatures`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPhysicalDeviceFeatures {
    /// `robustBufferAccess`.
    pub robust_buffer_access: VkBool32,
    /// `fullDrawIndexUint32`.
    pub full_draw_index_uint32: VkBool32,
    /// `imageCubeArray`.
    pub image_cube_array: VkBool32,
    /// `independentBlend`.
    pub independent_blend: VkBool32,
    /// `geometryShader`.
    pub geometry_shader: VkBool32,
    /// `tessellationShader`.
    pub tessellation_shader: VkBool32,
    /// `sampleRateShading`.
    pub sample_rate_shading: VkBool32,
    /// `dualSrcBlend`.
    pub dual_src_blend: VkBool32,
    /// `logicOp`.
    pub logic_op: VkBool32,
    /// `multiDrawIndirect`.
    pub multi_draw_indirect: VkBool32,
    /// `drawIndirectFirstInstance`.
    pub draw_indirect_first_instance: VkBool32,
    /// `depthClamp`.
    pub depth_clamp: VkBool32,
    /// `depthBiasClamp`.
    pub depth_bias_clamp: VkBool32,
    /// `fillModeNonSolid`.
    pub fill_mode_non_solid: VkBool32,
    /// `depthBounds`.
    pub depth_bounds: VkBool32,
    /// `wideLines`.
    pub wide_lines: VkBool32,
    /// `largePoints`.
    pub large_points: VkBool32,
    /// `alphaToOne`.
    pub alpha_to_one: VkBool32,
    /// `multiViewport`.
    pub multi_viewport: VkBool32,
    /// `samplerAnisotropy`.
    pub sampler_anisotropy: VkBool32,
    /// `textureCompressionETC2`.
    pub texture_compression_etc2: VkBool32,
    /// `textureCompressionASTC_LDR`.
    pub texture_compression_astc_ldr: VkBool32,
    /// `textureCompressionBC`.
    pub texture_compression_bc: VkBool32,
    /// `occlusionQueryPrecise`.
    pub occlusion_query_precise: VkBool32,
    /// `pipelineStatisticsQuery`.
    pub pipeline_statistics_query: VkBool32,
    /// `vertexPipelineStoresAndAtomics`.
    pub vertex_pipeline_stores_and_atomics: VkBool32,
    /// `fragmentStoresAndAtomics`.
    pub fragment_stores_and_atomics: VkBool32,
    /// `shaderTessellationAndGeometryPointSize`.
    pub shader_tessellation_and_geometry_point_size: VkBool32,
    /// `shaderImageGatherExtended`.
    pub shader_image_gather_extended: VkBool32,
    /// `shaderStorageImageExtendedFormats`.
    pub shader_storage_image_extended_formats: VkBool32,
    /// `shaderStorageImageMultisample`.
    pub shader_storage_image_multisample: VkBool32,
    /// `shaderStorageImageReadWithoutFormat`.
    pub shader_storage_image_read_without_format: VkBool32,
    /// `shaderStorageImageWriteWithoutFormat`.
    pub shader_storage_image_write_without_format: VkBool32,
    /// `shaderUniformBufferArrayDynamicIndexing`.
    pub shader_uniform_buffer_array_dynamic_indexing: VkBool32,
    /// `shaderSampledImageArrayDynamicIndexing`.
    pub shader_sampled_image_array_dynamic_indexing: VkBool32,
    /// `shaderStorageBufferArrayDynamicIndexing`.
    pub shader_storage_buffer_array_dynamic_indexing: VkBool32,
    /// `shaderStorageImageArrayDynamicIndexing`.
    pub shader_storage_image_array_dynamic_indexing: VkBool32,
    /// `shaderClipDistance`.
    pub shader_clip_distance: VkBool32,
    /// `shaderCullDistance`.
    pub shader_cull_distance: VkBool32,
    /// `shaderFloat64`.
    pub shader_float64: VkBool32,
    /// `shaderInt64`.
    pub shader_int64: VkBool32,
    /// `shaderInt16`.
    pub shader_int16: VkBool32,
    /// `shaderResourceResidency`.
    pub shader_resource_residency: VkBool32,
    /// `shaderResourceMinLod`.
    pub shader_resource_min_lod: VkBool32,
    /// `sparseBinding`.
    pub sparse_binding: VkBool32,
    /// `sparseResidencyBuffer`.
    pub sparse_residency_buffer: VkBool32,
    /// `sparseResidencyImage2D`.
    pub sparse_residency_image2d: VkBool32,
    /// `sparseResidencyImage3D`.
    pub sparse_residency_image3d: VkBool32,
    /// `sparseResidency2Samples`.
    pub sparse_residency2samples: VkBool32,
    /// `sparseResidency4Samples`.
    pub sparse_residency4samples: VkBool32,
    /// `sparseResidency8Samples`.
    pub sparse_residency8samples: VkBool32,
    /// `sparseResidency16Samples`.
    pub sparse_residency16samples: VkBool32,
    /// `sparseResidencyAliased`.
    pub sparse_residency_aliased: VkBool32,
    /// `variableMultisampleRate`.
    pub variable_multisample_rate: VkBool32,
    /// `inheritedQueries`.
    pub inherited_queries: VkBool32,
}

impl VkPhysicalDeviceFeatures {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.robust_buffer_access)?;
        enc.u32(self.full_draw_index_uint32)?;
        enc.u32(self.image_cube_array)?;
        enc.u32(self.independent_blend)?;
        enc.u32(self.geometry_shader)?;
        enc.u32(self.tessellation_shader)?;
        enc.u32(self.sample_rate_shading)?;
        enc.u32(self.dual_src_blend)?;
        enc.u32(self.logic_op)?;
        enc.u32(self.multi_draw_indirect)?;
        enc.u32(self.draw_indirect_first_instance)?;
        enc.u32(self.depth_clamp)?;
        enc.u32(self.depth_bias_clamp)?;
        enc.u32(self.fill_mode_non_solid)?;
        enc.u32(self.depth_bounds)?;
        enc.u32(self.wide_lines)?;
        enc.u32(self.large_points)?;
        enc.u32(self.alpha_to_one)?;
        enc.u32(self.multi_viewport)?;
        enc.u32(self.sampler_anisotropy)?;
        enc.u32(self.texture_compression_etc2)?;
        enc.u32(self.texture_compression_astc_ldr)?;
        enc.u32(self.texture_compression_bc)?;
        enc.u32(self.occlusion_query_precise)?;
        enc.u32(self.pipeline_statistics_query)?;
        enc.u32(self.vertex_pipeline_stores_and_atomics)?;
        enc.u32(self.fragment_stores_and_atomics)?;
        enc.u32(self.shader_tessellation_and_geometry_point_size)?;
        enc.u32(self.shader_image_gather_extended)?;
        enc.u32(self.shader_storage_image_extended_formats)?;
        enc.u32(self.shader_storage_image_multisample)?;
        enc.u32(self.shader_storage_image_read_without_format)?;
        enc.u32(self.shader_storage_image_write_without_format)?;
        enc.u32(self.shader_uniform_buffer_array_dynamic_indexing)?;
        enc.u32(self.shader_sampled_image_array_dynamic_indexing)?;
        enc.u32(self.shader_storage_buffer_array_dynamic_indexing)?;
        enc.u32(self.shader_storage_image_array_dynamic_indexing)?;
        enc.u32(self.shader_clip_distance)?;
        enc.u32(self.shader_cull_distance)?;
        enc.u32(self.shader_float64)?;
        enc.u32(self.shader_int64)?;
        enc.u32(self.shader_int16)?;
        enc.u32(self.shader_resource_residency)?;
        enc.u32(self.shader_resource_min_lod)?;
        enc.u32(self.sparse_binding)?;
        enc.u32(self.sparse_residency_buffer)?;
        enc.u32(self.sparse_residency_image2d)?;
        enc.u32(self.sparse_residency_image3d)?;
        enc.u32(self.sparse_residency2samples)?;
        enc.u32(self.sparse_residency4samples)?;
        enc.u32(self.sparse_residency8samples)?;
        enc.u32(self.sparse_residency16samples)?;
        enc.u32(self.sparse_residency_aliased)?;
        enc.u32(self.variable_multisample_rate)?;
        enc.u32(self.inherited_queries)?;
        Ok(())
    }

}

/// `VkPhysicalDeviceLimits`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPhysicalDeviceLimits {
    /// `maxImageDimension1D`.
    pub max_image_dimension1d: u32,
    /// `maxImageDimension2D`.
    pub max_image_dimension2d: u32,
    /// `maxImageDimension3D`.
    pub max_image_dimension3d: u32,
    /// `maxImageDimensionCube`.
    pub max_image_dimension_cube: u32,
    /// `maxImageArrayLayers`.
    pub max_image_array_layers: u32,
    /// `maxTexelBufferElements`.
    pub max_texel_buffer_elements: u32,
    /// `maxUniformBufferRange`.
    pub max_uniform_buffer_range: u32,
    /// `maxStorageBufferRange`.
    pub max_storage_buffer_range: u32,
    /// `maxPushConstantsSize`.
    pub max_push_constants_size: u32,
    /// `maxMemoryAllocationCount`.
    pub max_memory_allocation_count: u32,
    /// `maxSamplerAllocationCount`.
    pub max_sampler_allocation_count: u32,
    /// `bufferImageGranularity`.
    pub buffer_image_granularity: VkDeviceSize,
    /// `sparseAddressSpaceSize`.
    pub sparse_address_space_size: VkDeviceSize,
    /// `maxBoundDescriptorSets`.
    pub max_bound_descriptor_sets: u32,
    /// `maxPerStageDescriptorSamplers`.
    pub max_per_stage_descriptor_samplers: u32,
    /// `maxPerStageDescriptorUniformBuffers`.
    pub max_per_stage_descriptor_uniform_buffers: u32,
    /// `maxPerStageDescriptorStorageBuffers`.
    pub max_per_stage_descriptor_storage_buffers: u32,
    /// `maxPerStageDescriptorSampledImages`.
    pub max_per_stage_descriptor_sampled_images: u32,
    /// `maxPerStageDescriptorStorageImages`.
    pub max_per_stage_descriptor_storage_images: u32,
    /// `maxPerStageDescriptorInputAttachments`.
    pub max_per_stage_descriptor_input_attachments: u32,
    /// `maxPerStageResources`.
    pub max_per_stage_resources: u32,
    /// `maxDescriptorSetSamplers`.
    pub max_descriptor_set_samplers: u32,
    /// `maxDescriptorSetUniformBuffers`.
    pub max_descriptor_set_uniform_buffers: u32,
    /// `maxDescriptorSetUniformBuffersDynamic`.
    pub max_descriptor_set_uniform_buffers_dynamic: u32,
    /// `maxDescriptorSetStorageBuffers`.
    pub max_descriptor_set_storage_buffers: u32,
    /// `maxDescriptorSetStorageBuffersDynamic`.
    pub max_descriptor_set_storage_buffers_dynamic: u32,
    /// `maxDescriptorSetSampledImages`.
    pub max_descriptor_set_sampled_images: u32,
    /// `maxDescriptorSetStorageImages`.
    pub max_descriptor_set_storage_images: u32,
    /// `maxDescriptorSetInputAttachments`.
    pub max_descriptor_set_input_attachments: u32,
    /// `maxVertexInputAttributes`.
    pub max_vertex_input_attributes: u32,
    /// `maxVertexInputBindings`.
    pub max_vertex_input_bindings: u32,
    /// `maxVertexInputAttributeOffset`.
    pub max_vertex_input_attribute_offset: u32,
    /// `maxVertexInputBindingStride`.
    pub max_vertex_input_binding_stride: u32,
    /// `maxVertexOutputComponents`.
    pub max_vertex_output_components: u32,
    /// `maxTessellationGenerationLevel`.
    pub max_tessellation_generation_level: u32,
    /// `maxTessellationPatchSize`.
    pub max_tessellation_patch_size: u32,
    /// `maxTessellationControlPerVertexInputComponents`.
    pub max_tessellation_control_per_vertex_input_components: u32,
    /// `maxTessellationControlPerVertexOutputComponents`.
    pub max_tessellation_control_per_vertex_output_components: u32,
    /// `maxTessellationControlPerPatchOutputComponents`.
    pub max_tessellation_control_per_patch_output_components: u32,
    /// `maxTessellationControlTotalOutputComponents`.
    pub max_tessellation_control_total_output_components: u32,
    /// `maxTessellationEvaluationInputComponents`.
    pub max_tessellation_evaluation_input_components: u32,
    /// `maxTessellationEvaluationOutputComponents`.
    pub max_tessellation_evaluation_output_components: u32,
    /// `maxGeometryShaderInvocations`.
    pub max_geometry_shader_invocations: u32,
    /// `maxGeometryInputComponents`.
    pub max_geometry_input_components: u32,
    /// `maxGeometryOutputComponents`.
    pub max_geometry_output_components: u32,
    /// `maxGeometryOutputVertices`.
    pub max_geometry_output_vertices: u32,
    /// `maxGeometryTotalOutputComponents`.
    pub max_geometry_total_output_components: u32,
    /// `maxFragmentInputComponents`.
    pub max_fragment_input_components: u32,
    /// `maxFragmentOutputAttachments`.
    pub max_fragment_output_attachments: u32,
    /// `maxFragmentDualSrcAttachments`.
    pub max_fragment_dual_src_attachments: u32,
    /// `maxFragmentCombinedOutputResources`.
    pub max_fragment_combined_output_resources: u32,
    /// `maxComputeSharedMemorySize`.
    pub max_compute_shared_memory_size: u32,
    /// `maxComputeWorkGroupCount`.
    pub max_compute_work_group_count: [u32; 3],
    /// `maxComputeWorkGroupInvocations`.
    pub max_compute_work_group_invocations: u32,
    /// `maxComputeWorkGroupSize`.
    pub max_compute_work_group_size: [u32; 3],
    /// `subPixelPrecisionBits`.
    pub sub_pixel_precision_bits: u32,
    /// `subTexelPrecisionBits`.
    pub sub_texel_precision_bits: u32,
    /// `mipmapPrecisionBits`.
    pub mipmap_precision_bits: u32,
    /// `maxDrawIndexedIndexValue`.
    pub max_draw_indexed_index_value: u32,
    /// `maxDrawIndirectCount`.
    pub max_draw_indirect_count: u32,
    /// `maxSamplerLodBias`.
    pub max_sampler_lod_bias: f32,
    /// `maxSamplerAnisotropy`.
    pub max_sampler_anisotropy: f32,
    /// `maxViewports`.
    pub max_viewports: u32,
    /// `maxViewportDimensions`.
    pub max_viewport_dimensions: [u32; 2],
    /// `viewportBoundsRange`.
    pub viewport_bounds_range: [f32; 2],
    /// `viewportSubPixelBits`.
    pub viewport_sub_pixel_bits: u32,
    /// `minMemoryMapAlignment`.
    pub min_memory_map_alignment: u64,
    /// `minTexelBufferOffsetAlignment`.
    pub min_texel_buffer_offset_alignment: VkDeviceSize,
    /// `minUniformBufferOffsetAlignment`.
    pub min_uniform_buffer_offset_alignment: VkDeviceSize,
    /// `minStorageBufferOffsetAlignment`.
    pub min_storage_buffer_offset_alignment: VkDeviceSize,
    /// `minTexelOffset`.
    pub min_texel_offset: i32,
    /// `maxTexelOffset`.
    pub max_texel_offset: u32,
    /// `minTexelGatherOffset`.
    pub min_texel_gather_offset: i32,
    /// `maxTexelGatherOffset`.
    pub max_texel_gather_offset: u32,
    /// `minInterpolationOffset`.
    pub min_interpolation_offset: f32,
    /// `maxInterpolationOffset`.
    pub max_interpolation_offset: f32,
    /// `subPixelInterpolationOffsetBits`.
    pub sub_pixel_interpolation_offset_bits: u32,
    /// `maxFramebufferWidth`.
    pub max_framebuffer_width: u32,
    /// `maxFramebufferHeight`.
    pub max_framebuffer_height: u32,
    /// `maxFramebufferLayers`.
    pub max_framebuffer_layers: u32,
    /// `framebufferColorSampleCounts`.
    pub framebuffer_color_sample_counts: VkSampleCountFlags,
    /// `framebufferDepthSampleCounts`.
    pub framebuffer_depth_sample_counts: VkSampleCountFlags,
    /// `framebufferStencilSampleCounts`.
    pub framebuffer_stencil_sample_counts: VkSampleCountFlags,
    /// `framebufferNoAttachmentsSampleCounts`.
    pub framebuffer_no_attachments_sample_counts: VkSampleCountFlags,
    /// `maxColorAttachments`.
    pub max_color_attachments: u32,
    /// `sampledImageColorSampleCounts`.
    pub sampled_image_color_sample_counts: VkSampleCountFlags,
    /// `sampledImageIntegerSampleCounts`.
    pub sampled_image_integer_sample_counts: VkSampleCountFlags,
    /// `sampledImageDepthSampleCounts`.
    pub sampled_image_depth_sample_counts: VkSampleCountFlags,
    /// `sampledImageStencilSampleCounts`.
    pub sampled_image_stencil_sample_counts: VkSampleCountFlags,
    /// `storageImageSampleCounts`.
    pub storage_image_sample_counts: VkSampleCountFlags,
    /// `maxSampleMaskWords`.
    pub max_sample_mask_words: u32,
    /// `timestampComputeAndGraphics`.
    pub timestamp_compute_and_graphics: VkBool32,
    /// `timestampPeriod`.
    pub timestamp_period: f32,
    /// `maxClipDistances`.
    pub max_clip_distances: u32,
    /// `maxCullDistances`.
    pub max_cull_distances: u32,
    /// `maxCombinedClipAndCullDistances`.
    pub max_combined_clip_and_cull_distances: u32,
    /// `discreteQueuePriorities`.
    pub discrete_queue_priorities: u32,
    /// `pointSizeRange`.
    pub point_size_range: [f32; 2],
    /// `lineWidthRange`.
    pub line_width_range: [f32; 2],
    /// `pointSizeGranularity`.
    pub point_size_granularity: f32,
    /// `lineWidthGranularity`.
    pub line_width_granularity: f32,
    /// `strictLines`.
    pub strict_lines: VkBool32,
    /// `standardSampleLocations`.
    pub standard_sample_locations: VkBool32,
    /// `optimalBufferCopyOffsetAlignment`.
    pub optimal_buffer_copy_offset_alignment: VkDeviceSize,
    /// `optimalBufferCopyRowPitchAlignment`.
    pub optimal_buffer_copy_row_pitch_alignment: VkDeviceSize,
    /// `nonCoherentAtomSize`.
    pub non_coherent_atom_size: VkDeviceSize,
}

impl VkPhysicalDeviceLimits {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.max_image_dimension1d = dec.u32()?;
        self.max_image_dimension2d = dec.u32()?;
        self.max_image_dimension3d = dec.u32()?;
        self.max_image_dimension_cube = dec.u32()?;
        self.max_image_array_layers = dec.u32()?;
        self.max_texel_buffer_elements = dec.u32()?;
        self.max_uniform_buffer_range = dec.u32()?;
        self.max_storage_buffer_range = dec.u32()?;
        self.max_push_constants_size = dec.u32()?;
        self.max_memory_allocation_count = dec.u32()?;
        self.max_sampler_allocation_count = dec.u32()?;
        self.buffer_image_granularity = dec.u64()?;
        self.sparse_address_space_size = dec.u64()?;
        self.max_bound_descriptor_sets = dec.u32()?;
        self.max_per_stage_descriptor_samplers = dec.u32()?;
        self.max_per_stage_descriptor_uniform_buffers = dec.u32()?;
        self.max_per_stage_descriptor_storage_buffers = dec.u32()?;
        self.max_per_stage_descriptor_sampled_images = dec.u32()?;
        self.max_per_stage_descriptor_storage_images = dec.u32()?;
        self.max_per_stage_descriptor_input_attachments = dec.u32()?;
        self.max_per_stage_resources = dec.u32()?;
        self.max_descriptor_set_samplers = dec.u32()?;
        self.max_descriptor_set_uniform_buffers = dec.u32()?;
        self.max_descriptor_set_uniform_buffers_dynamic = dec.u32()?;
        self.max_descriptor_set_storage_buffers = dec.u32()?;
        self.max_descriptor_set_storage_buffers_dynamic = dec.u32()?;
        self.max_descriptor_set_sampled_images = dec.u32()?;
        self.max_descriptor_set_storage_images = dec.u32()?;
        self.max_descriptor_set_input_attachments = dec.u32()?;
        self.max_vertex_input_attributes = dec.u32()?;
        self.max_vertex_input_bindings = dec.u32()?;
        self.max_vertex_input_attribute_offset = dec.u32()?;
        self.max_vertex_input_binding_stride = dec.u32()?;
        self.max_vertex_output_components = dec.u32()?;
        self.max_tessellation_generation_level = dec.u32()?;
        self.max_tessellation_patch_size = dec.u32()?;
        self.max_tessellation_control_per_vertex_input_components = dec.u32()?;
        self.max_tessellation_control_per_vertex_output_components = dec.u32()?;
        self.max_tessellation_control_per_patch_output_components = dec.u32()?;
        self.max_tessellation_control_total_output_components = dec.u32()?;
        self.max_tessellation_evaluation_input_components = dec.u32()?;
        self.max_tessellation_evaluation_output_components = dec.u32()?;
        self.max_geometry_shader_invocations = dec.u32()?;
        self.max_geometry_input_components = dec.u32()?;
        self.max_geometry_output_components = dec.u32()?;
        self.max_geometry_output_vertices = dec.u32()?;
        self.max_geometry_total_output_components = dec.u32()?;
        self.max_fragment_input_components = dec.u32()?;
        self.max_fragment_output_attachments = dec.u32()?;
        self.max_fragment_dual_src_attachments = dec.u32()?;
        self.max_fragment_combined_output_resources = dec.u32()?;
        self.max_compute_shared_memory_size = dec.u32()?;
        if dec.array_size(3)? != 3 { return Err(DecodeError::Count); }
        for value in &mut self.max_compute_work_group_count { *value = dec.u32()?; }
        self.max_compute_work_group_invocations = dec.u32()?;
        if dec.array_size(3)? != 3 { return Err(DecodeError::Count); }
        for value in &mut self.max_compute_work_group_size { *value = dec.u32()?; }
        self.sub_pixel_precision_bits = dec.u32()?;
        self.sub_texel_precision_bits = dec.u32()?;
        self.mipmap_precision_bits = dec.u32()?;
        self.max_draw_indexed_index_value = dec.u32()?;
        self.max_draw_indirect_count = dec.u32()?;
        self.max_sampler_lod_bias = dec.f32()?;
        self.max_sampler_anisotropy = dec.f32()?;
        self.max_viewports = dec.u32()?;
        if dec.array_size(2)? != 2 { return Err(DecodeError::Count); }
        for value in &mut self.max_viewport_dimensions { *value = dec.u32()?; }
        if dec.array_size(2)? != 2 { return Err(DecodeError::Count); }
        for value in &mut self.viewport_bounds_range { *value = dec.f32()?; }
        self.viewport_sub_pixel_bits = dec.u32()?;
        self.min_memory_map_alignment = dec.u64()?;
        self.min_texel_buffer_offset_alignment = dec.u64()?;
        self.min_uniform_buffer_offset_alignment = dec.u64()?;
        self.min_storage_buffer_offset_alignment = dec.u64()?;
        self.min_texel_offset = dec.i32()?;
        self.max_texel_offset = dec.u32()?;
        self.min_texel_gather_offset = dec.i32()?;
        self.max_texel_gather_offset = dec.u32()?;
        self.min_interpolation_offset = dec.f32()?;
        self.max_interpolation_offset = dec.f32()?;
        self.sub_pixel_interpolation_offset_bits = dec.u32()?;
        self.max_framebuffer_width = dec.u32()?;
        self.max_framebuffer_height = dec.u32()?;
        self.max_framebuffer_layers = dec.u32()?;
        self.framebuffer_color_sample_counts = dec.u32()?;
        self.framebuffer_depth_sample_counts = dec.u32()?;
        self.framebuffer_stencil_sample_counts = dec.u32()?;
        self.framebuffer_no_attachments_sample_counts = dec.u32()?;
        self.max_color_attachments = dec.u32()?;
        self.sampled_image_color_sample_counts = dec.u32()?;
        self.sampled_image_integer_sample_counts = dec.u32()?;
        self.sampled_image_depth_sample_counts = dec.u32()?;
        self.sampled_image_stencil_sample_counts = dec.u32()?;
        self.storage_image_sample_counts = dec.u32()?;
        self.max_sample_mask_words = dec.u32()?;
        self.timestamp_compute_and_graphics = dec.u32()?;
        self.timestamp_period = dec.f32()?;
        self.max_clip_distances = dec.u32()?;
        self.max_cull_distances = dec.u32()?;
        self.max_combined_clip_and_cull_distances = dec.u32()?;
        self.discrete_queue_priorities = dec.u32()?;
        if dec.array_size(2)? != 2 { return Err(DecodeError::Count); }
        for value in &mut self.point_size_range { *value = dec.f32()?; }
        if dec.array_size(2)? != 2 { return Err(DecodeError::Count); }
        for value in &mut self.line_width_range { *value = dec.f32()?; }
        self.point_size_granularity = dec.f32()?;
        self.line_width_granularity = dec.f32()?;
        self.strict_lines = dec.u32()?;
        self.standard_sample_locations = dec.u32()?;
        self.optimal_buffer_copy_offset_alignment = dec.u64()?;
        self.optimal_buffer_copy_row_pitch_alignment = dec.u64()?;
        self.non_coherent_atom_size = dec.u64()?;
        Ok(())
    }

}

/// `VkPhysicalDeviceMemoryProperties`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPhysicalDeviceMemoryProperties {
    /// `memoryTypeCount`.
    pub memory_type_count: u32,
    /// `memoryTypes`.
    pub memory_types: [VkMemoryType; 32],
    /// `memoryHeapCount`.
    pub memory_heap_count: u32,
    /// `memoryHeaps`.
    pub memory_heaps: [VkMemoryHeap; 16],
}

impl VkPhysicalDeviceMemoryProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.array_size(32)?;
        for value in self.memory_types { value.encode_partial(enc)?; }
        enc.array_size(16)?;
        for value in self.memory_heaps { value.encode_partial(enc)?; }
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.memory_type_count = dec.u32()?;
        if dec.array_size(32)? != 32 { return Err(DecodeError::Count); }
        for value in &mut self.memory_types { value.decode(dec)?; }
        self.memory_heap_count = dec.u32()?;
        if dec.array_size(16)? != 16 { return Err(DecodeError::Count); }
        for value in &mut self.memory_heaps { value.decode(dec)?; }
        Ok(())
    }

}

/// `VkPhysicalDeviceProperties`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VkPhysicalDeviceProperties {
    /// `apiVersion`.
    pub api_version: u32,
    /// `driverVersion`.
    pub driver_version: u32,
    /// `vendorID`.
    pub vendor_id: u32,
    /// `deviceID`.
    pub device_id: u32,
    /// `deviceType`.
    pub device_type: VkPhysicalDeviceType,
    /// `deviceName`.
    pub device_name: [u8; 256],
    /// `pipelineCacheUUID`.
    pub pipeline_cache_uuid: [u8; 16],
    /// `limits`.
    pub limits: VkPhysicalDeviceLimits,
    /// `sparseProperties`.
    pub sparse_properties: VkPhysicalDeviceSparseProperties,
}

impl Default for VkPhysicalDeviceProperties {
    fn default() -> Self {
        Self {
            api_version: Default::default(),
            driver_version: Default::default(),
            vendor_id: Default::default(),
            device_id: Default::default(),
            device_type: Default::default(),
            device_name: [Default::default(); 256],
            pipeline_cache_uuid: [Default::default(); 16],
            limits: Default::default(),
            sparse_properties: Default::default(),
        }
    }
}

impl VkPhysicalDeviceProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        self.limits.encode_partial(enc)?;
        self.sparse_properties.encode_partial(enc)?;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.api_version = dec.u32()?;
        self.driver_version = dec.u32()?;
        self.vendor_id = dec.u32()?;
        self.device_id = dec.u32()?;
        self.device_type = dec.i32()?;
        if dec.array_size(256)? != 256 { return Err(DecodeError::Count); }
        dec.blob(&mut self.device_name)?;
        if let Some(last) = self.device_name.last_mut() { *last = 0; }
        if dec.array_size(16)? != 16 { return Err(DecodeError::Count); }
        dec.blob(&mut self.pipeline_cache_uuid)?;
        self.limits.decode(dec)?;
        self.sparse_properties.decode(dec)?;
        Ok(())
    }

}

/// `VkPhysicalDeviceSparseProperties`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPhysicalDeviceSparseProperties {
    /// `residencyStandard2DBlockShape`.
    pub residency_standard2d_block_shape: VkBool32,
    /// `residencyStandard2DMultisampleBlockShape`.
    pub residency_standard2d_multisample_block_shape: VkBool32,
    /// `residencyStandard3DBlockShape`.
    pub residency_standard3d_block_shape: VkBool32,
    /// `residencyAlignedMipSize`.
    pub residency_aligned_mip_size: VkBool32,
    /// `residencyNonResidentStrict`.
    pub residency_non_resident_strict: VkBool32,
}

impl VkPhysicalDeviceSparseProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.residency_standard2d_block_shape = dec.u32()?;
        self.residency_standard2d_multisample_block_shape = dec.u32()?;
        self.residency_standard3d_block_shape = dec.u32()?;
        self.residency_aligned_mip_size = dec.u32()?;
        self.residency_non_resident_strict = dec.u32()?;
        Ok(())
    }

}

/// `VkPipelineColorBlendAttachmentState`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineColorBlendAttachmentState {
    /// `blendEnable`.
    pub blend_enable: VkBool32,
    /// `srcColorBlendFactor`.
    pub src_color_blend_factor: VkBlendFactor,
    /// `dstColorBlendFactor`.
    pub dst_color_blend_factor: VkBlendFactor,
    /// `colorBlendOp`.
    pub color_blend_op: VkBlendOp,
    /// `srcAlphaBlendFactor`.
    pub src_alpha_blend_factor: VkBlendFactor,
    /// `dstAlphaBlendFactor`.
    pub dst_alpha_blend_factor: VkBlendFactor,
    /// `alphaBlendOp`.
    pub alpha_blend_op: VkBlendOp,
    /// `colorWriteMask`.
    pub color_write_mask: VkColorComponentFlags,
}

impl VkPipelineColorBlendAttachmentState {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.blend_enable)?;
        enc.i32(self.src_color_blend_factor)?;
        enc.i32(self.dst_color_blend_factor)?;
        enc.i32(self.color_blend_op)?;
        enc.i32(self.src_alpha_blend_factor)?;
        enc.i32(self.dst_alpha_blend_factor)?;
        enc.i32(self.alpha_blend_op)?;
        enc.u32(self.color_write_mask)?;
        Ok(())
    }

}

/// `VkPipelineColorBlendStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineColorBlendStateCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineColorBlendStateCreateFlags,
    /// `logicOpEnable`.
    pub logic_op_enable: VkBool32,
    /// `logicOp`.
    pub logic_op: VkLogicOp,
    /// `attachmentCount`.
    pub attachment_count: u32,
    /// `pAttachments`.
    pub p_attachments: &'a [VkPipelineColorBlendAttachmentState],
    /// `blendConstants`.
    pub blend_constants: [f32; 4],
}

impl VkPipelineColorBlendStateCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.logic_op_enable)?;
        enc.i32(self.logic_op)?;
        enc.u32(self.attachment_count)?;
        if !self.p_attachments.is_empty() && u64::try_from(self.p_attachments.len()) != Ok(u64::from(self.attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_attachments.len())?;
        for value in self.p_attachments { value.encode(enc)?; }
        enc.array_size(4)?;
        for value in self.blend_constants { enc.f32(value)?; }
        Ok(())
    }

}

/// `VkPipelineDepthStencilStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineDepthStencilStateCreateInfo {
    /// `flags`.
    pub flags: VkPipelineDepthStencilStateCreateFlags,
    /// `depthTestEnable`.
    pub depth_test_enable: VkBool32,
    /// `depthWriteEnable`.
    pub depth_write_enable: VkBool32,
    /// `depthCompareOp`.
    pub depth_compare_op: VkCompareOp,
    /// `depthBoundsTestEnable`.
    pub depth_bounds_test_enable: VkBool32,
    /// `stencilTestEnable`.
    pub stencil_test_enable: VkBool32,
    /// `front`.
    pub front: VkStencilOpState,
    /// `back`.
    pub back: VkStencilOpState,
    /// `minDepthBounds`.
    pub min_depth_bounds: f32,
    /// `maxDepthBounds`.
    pub max_depth_bounds: f32,
}

impl VkPipelineDepthStencilStateCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.depth_test_enable)?;
        enc.u32(self.depth_write_enable)?;
        enc.i32(self.depth_compare_op)?;
        enc.u32(self.depth_bounds_test_enable)?;
        enc.u32(self.stencil_test_enable)?;
        self.front.encode(enc)?;
        self.back.encode(enc)?;
        enc.f32(self.min_depth_bounds)?;
        enc.f32(self.max_depth_bounds)?;
        Ok(())
    }

}

/// `VkPipelineDynamicStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineDynamicStateCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineDynamicStateCreateFlags,
    /// `dynamicStateCount`.
    pub dynamic_state_count: u32,
    /// `pDynamicStates`.
    pub p_dynamic_states: &'a [VkDynamicState],
}

impl VkPipelineDynamicStateCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.dynamic_state_count)?;
        if !self.p_dynamic_states.is_empty() && u64::try_from(self.p_dynamic_states.len()) != Ok(u64::from(self.dynamic_state_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_dynamic_states.len())?;
        for value in self.p_dynamic_states { enc.i32(*value)?; }
        Ok(())
    }

}

/// `VkPipelineInputAssemblyStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineInputAssemblyStateCreateInfo {
    /// `flags`.
    pub flags: VkPipelineInputAssemblyStateCreateFlags,
    /// `topology`.
    pub topology: VkPrimitiveTopology,
    /// `primitiveRestartEnable`.
    pub primitive_restart_enable: VkBool32,
}

impl VkPipelineInputAssemblyStateCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.i32(self.topology)?;
        enc.u32(self.primitive_restart_enable)?;
        Ok(())
    }

}

/// `VkPipelineLayoutCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineLayoutCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineLayoutCreateFlags,
    /// `setLayoutCount`.
    pub set_layout_count: u32,
    /// `pSetLayouts`.
    pub p_set_layouts: &'a [VkDescriptorSetLayout],
    /// `pushConstantRangeCount`.
    pub push_constant_range_count: u32,
    /// `pPushConstantRanges`.
    pub p_push_constant_ranges: &'a [VkPushConstantRange],
}

impl VkPipelineLayoutCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.set_layout_count)?;
        if !self.p_set_layouts.is_empty() && u64::try_from(self.p_set_layouts.len()) != Ok(u64::from(self.set_layout_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_set_layouts.len())?;
        for value in self.p_set_layouts { enc.u64(value.0)?; }
        enc.u32(self.push_constant_range_count)?;
        if !self.p_push_constant_ranges.is_empty() && u64::try_from(self.p_push_constant_ranges.len()) != Ok(u64::from(self.push_constant_range_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_push_constant_ranges.len())?;
        for value in self.p_push_constant_ranges { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkPipelineMultisampleStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineMultisampleStateCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineMultisampleStateCreateFlags,
    /// `rasterizationSamples`.
    pub rasterization_samples: VkSampleCountFlagBits,
    /// `sampleShadingEnable`.
    pub sample_shading_enable: VkBool32,
    /// `minSampleShading`.
    pub min_sample_shading: f32,
    /// `pSampleMask`.
    pub p_sample_mask: &'a [VkSampleMask],
    /// `alphaToCoverageEnable`.
    pub alpha_to_coverage_enable: VkBool32,
    /// `alphaToOneEnable`.
    pub alpha_to_one_enable: VkBool32,
}

impl VkPipelineMultisampleStateCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.rasterization_samples)?;
        enc.u32(self.sample_shading_enable)?;
        enc.f32(self.min_sample_shading)?;
        enc.array_size(self.p_sample_mask.len())?;
        for value in self.p_sample_mask { enc.u32(*value)?; }
        enc.u32(self.alpha_to_coverage_enable)?;
        enc.u32(self.alpha_to_one_enable)?;
        Ok(())
    }

}

/// `VkPipelineRasterizationStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineRasterizationStateCreateInfo {
    /// `flags`.
    pub flags: VkPipelineRasterizationStateCreateFlags,
    /// `depthClampEnable`.
    pub depth_clamp_enable: VkBool32,
    /// `rasterizerDiscardEnable`.
    pub rasterizer_discard_enable: VkBool32,
    /// `polygonMode`.
    pub polygon_mode: VkPolygonMode,
    /// `cullMode`.
    pub cull_mode: VkCullModeFlags,
    /// `frontFace`.
    pub front_face: VkFrontFace,
    /// `depthBiasEnable`.
    pub depth_bias_enable: VkBool32,
    /// `depthBiasConstantFactor`.
    pub depth_bias_constant_factor: f32,
    /// `depthBiasClamp`.
    pub depth_bias_clamp: f32,
    /// `depthBiasSlopeFactor`.
    pub depth_bias_slope_factor: f32,
    /// `lineWidth`.
    pub line_width: f32,
}

impl VkPipelineRasterizationStateCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.depth_clamp_enable)?;
        enc.u32(self.rasterizer_discard_enable)?;
        enc.i32(self.polygon_mode)?;
        enc.u32(self.cull_mode)?;
        enc.i32(self.front_face)?;
        enc.u32(self.depth_bias_enable)?;
        enc.f32(self.depth_bias_constant_factor)?;
        enc.f32(self.depth_bias_clamp)?;
        enc.f32(self.depth_bias_slope_factor)?;
        enc.f32(self.line_width)?;
        Ok(())
    }

}

/// `VkPipelineShaderStageCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineShaderStageCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineShaderStageCreateFlags,
    /// `stage`.
    pub stage: VkShaderStageFlagBits,
    /// `module`.
    pub module: VkShaderModule,
    /// `pName`.
    pub p_name: Option<&'a str>,
    /// `pSpecializationInfo`.
    pub p_specialization_info: Option<&'a VkSpecializationInfo<'a>>,
}

impl VkPipelineShaderStageCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.stage)?;
        enc.u64(self.module.0)?;
        match self.p_name { Some(text) => enc.string(text)?, None => enc.array_size(0)? }
        enc.simple_pointer(self.p_specialization_info.is_some())?;
        if let Some(value) = self.p_specialization_info { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkPipelineTessellationStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineTessellationStateCreateInfo {
    /// `flags`.
    pub flags: VkPipelineTessellationStateCreateFlags,
    /// `patchControlPoints`.
    pub patch_control_points: u32,
}

impl VkPipelineTessellationStateCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.patch_control_points)?;
        Ok(())
    }

}

/// `VkPipelineVertexInputStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineVertexInputStateCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineVertexInputStateCreateFlags,
    /// `vertexBindingDescriptionCount`.
    pub vertex_binding_description_count: u32,
    /// `pVertexBindingDescriptions`.
    pub p_vertex_binding_descriptions: &'a [VkVertexInputBindingDescription],
    /// `vertexAttributeDescriptionCount`.
    pub vertex_attribute_description_count: u32,
    /// `pVertexAttributeDescriptions`.
    pub p_vertex_attribute_descriptions: &'a [VkVertexInputAttributeDescription],
}

impl VkPipelineVertexInputStateCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.vertex_binding_description_count)?;
        if !self.p_vertex_binding_descriptions.is_empty() && u64::try_from(self.p_vertex_binding_descriptions.len()) != Ok(u64::from(self.vertex_binding_description_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_vertex_binding_descriptions.len())?;
        for value in self.p_vertex_binding_descriptions { value.encode(enc)?; }
        enc.u32(self.vertex_attribute_description_count)?;
        if !self.p_vertex_attribute_descriptions.is_empty() && u64::try_from(self.p_vertex_attribute_descriptions.len()) != Ok(u64::from(self.vertex_attribute_description_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_vertex_attribute_descriptions.len())?;
        for value in self.p_vertex_attribute_descriptions { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkPipelineViewportStateCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPipelineViewportStateCreateInfo<'a> {
    /// `flags`.
    pub flags: VkPipelineViewportStateCreateFlags,
    /// `viewportCount`.
    pub viewport_count: u32,
    /// `pViewports`.
    pub p_viewports: &'a [VkViewport],
    /// `scissorCount`.
    pub scissor_count: u32,
    /// `pScissors`.
    pub p_scissors: &'a [VkRect2D],
}

impl VkPipelineViewportStateCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.viewport_count)?;
        if !self.p_viewports.is_empty() && u64::try_from(self.p_viewports.len()) != Ok(u64::from(self.viewport_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_viewports.len())?;
        for value in self.p_viewports { value.encode(enc)?; }
        enc.u32(self.scissor_count)?;
        if !self.p_scissors.is_empty() && u64::try_from(self.p_scissors.len()) != Ok(u64::from(self.scissor_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_scissors.len())?;
        for value in self.p_scissors { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkPushConstantRange`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkPushConstantRange {
    /// `stageFlags`.
    pub stage_flags: VkShaderStageFlags,
    /// `offset`.
    pub offset: u32,
    /// `size`.
    pub size: u32,
}

impl VkPushConstantRange {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.stage_flags)?;
        enc.u32(self.offset)?;
        enc.u32(self.size)?;
        Ok(())
    }

}

/// `VkQueueFamilyProperties`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkQueueFamilyProperties {
    /// `queueFlags`.
    pub queue_flags: VkQueueFlags,
    /// `queueCount`.
    pub queue_count: u32,
    /// `timestampValidBits`.
    pub timestamp_valid_bits: u32,
    /// `minImageTransferGranularity`.
    pub min_image_transfer_granularity: VkExtent3D,
}

impl VkQueueFamilyProperties {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        self.min_image_transfer_granularity.encode_partial(enc)?;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.queue_flags = dec.u32()?;
        self.queue_count = dec.u32()?;
        self.timestamp_valid_bits = dec.u32()?;
        self.min_image_transfer_granularity.decode(dec)?;
        Ok(())
    }

}

/// `VkRect2D`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkRect2D {
    /// `offset`.
    pub offset: VkOffset2D,
    /// `extent`.
    pub extent: VkExtent2D,
}

impl VkRect2D {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        self.offset.encode(enc)?;
        self.extent.encode(enc)?;
        Ok(())
    }

}

/// `VkRenderPassBeginInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkRenderPassBeginInfo<'a> {
    /// `renderPass`.
    pub render_pass: VkRenderPass,
    /// `framebuffer`.
    pub framebuffer: VkFramebuffer,
    /// `renderArea`.
    pub render_area: VkRect2D,
    /// `clearValueCount`.
    pub clear_value_count: u32,
    /// `pClearValues`.
    pub p_clear_values: &'a [VkClearValue],
}

impl VkRenderPassBeginInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.render_pass.0)?;
        enc.u64(self.framebuffer.0)?;
        self.render_area.encode(enc)?;
        enc.u32(self.clear_value_count)?;
        if !self.p_clear_values.is_empty() && u64::try_from(self.p_clear_values.len()) != Ok(u64::from(self.clear_value_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_clear_values.len())?;
        for value in self.p_clear_values { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkRenderPassCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkRenderPassCreateInfo<'a> {
    /// `flags`.
    pub flags: VkRenderPassCreateFlags,
    /// `attachmentCount`.
    pub attachment_count: u32,
    /// `pAttachments`.
    pub p_attachments: &'a [VkAttachmentDescription],
    /// `subpassCount`.
    pub subpass_count: u32,
    /// `pSubpasses`.
    pub p_subpasses: &'a [VkSubpassDescription<'a>],
    /// `dependencyCount`.
    pub dependency_count: u32,
    /// `pDependencies`.
    pub p_dependencies: &'a [VkSubpassDependency],
}

impl VkRenderPassCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.attachment_count)?;
        if !self.p_attachments.is_empty() && u64::try_from(self.p_attachments.len()) != Ok(u64::from(self.attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_attachments.len())?;
        for value in self.p_attachments { value.encode(enc)?; }
        enc.u32(self.subpass_count)?;
        if !self.p_subpasses.is_empty() && u64::try_from(self.p_subpasses.len()) != Ok(u64::from(self.subpass_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_subpasses.len())?;
        for value in self.p_subpasses { value.encode(enc)?; }
        enc.u32(self.dependency_count)?;
        if !self.p_dependencies.is_empty() && u64::try_from(self.p_dependencies.len()) != Ok(u64::from(self.dependency_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_dependencies.len())?;
        for value in self.p_dependencies { value.encode(enc)?; }
        Ok(())
    }

}

/// `VkRingCreateInfoMESA`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkRingCreateInfoMESA {
    /// `flags`.
    pub flags: VkRingCreateFlagsMESA,
    /// `resourceId`.
    pub resource_id: u32,
    /// `offset`.
    pub offset: u64,
    /// `size`.
    pub size: u64,
    /// `idleTimeout`.
    pub idle_timeout: u64,
    /// `headOffset`.
    pub head_offset: u64,
    /// `tailOffset`.
    pub tail_offset: u64,
    /// `statusOffset`.
    pub status_offset: u64,
    /// `bufferOffset`.
    pub buffer_offset: u64,
    /// `bufferSize`.
    pub buffer_size: u64,
    /// `extraOffset`.
    pub extra_offset: u64,
    /// `extraSize`.
    pub extra_size: u64,
}

impl VkRingCreateInfoMESA {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_RING_CREATE_INFO_MESA)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u32(self.resource_id)?;
        enc.u64(self.offset)?;
        enc.u64(self.size)?;
        enc.u64(self.idle_timeout)?;
        enc.u64(self.head_offset)?;
        enc.u64(self.tail_offset)?;
        enc.u64(self.status_offset)?;
        enc.u64(self.buffer_offset)?;
        enc.u64(self.buffer_size)?;
        enc.u64(self.extra_offset)?;
        enc.u64(self.extra_size)?;
        Ok(())
    }

}

/// `VkSamplerCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSamplerCreateInfo {
    /// `flags`.
    pub flags: VkSamplerCreateFlags,
    /// `magFilter`.
    pub mag_filter: VkFilter,
    /// `minFilter`.
    pub min_filter: VkFilter,
    /// `mipmapMode`.
    pub mipmap_mode: VkSamplerMipmapMode,
    /// `addressModeU`.
    pub address_mode_u: VkSamplerAddressMode,
    /// `addressModeV`.
    pub address_mode_v: VkSamplerAddressMode,
    /// `addressModeW`.
    pub address_mode_w: VkSamplerAddressMode,
    /// `mipLodBias`.
    pub mip_lod_bias: f32,
    /// `anisotropyEnable`.
    pub anisotropy_enable: VkBool32,
    /// `maxAnisotropy`.
    pub max_anisotropy: f32,
    /// `compareEnable`.
    pub compare_enable: VkBool32,
    /// `compareOp`.
    pub compare_op: VkCompareOp,
    /// `minLod`.
    pub min_lod: f32,
    /// `maxLod`.
    pub max_lod: f32,
    /// `borderColor`.
    pub border_color: VkBorderColor,
    /// `unnormalizedCoordinates`.
    pub unnormalized_coordinates: VkBool32,
}

impl VkSamplerCreateInfo {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.i32(self.mag_filter)?;
        enc.i32(self.min_filter)?;
        enc.i32(self.mipmap_mode)?;
        enc.i32(self.address_mode_u)?;
        enc.i32(self.address_mode_v)?;
        enc.i32(self.address_mode_w)?;
        enc.f32(self.mip_lod_bias)?;
        enc.u32(self.anisotropy_enable)?;
        enc.f32(self.max_anisotropy)?;
        enc.u32(self.compare_enable)?;
        enc.i32(self.compare_op)?;
        enc.f32(self.min_lod)?;
        enc.f32(self.max_lod)?;
        enc.i32(self.border_color)?;
        enc.u32(self.unnormalized_coordinates)?;
        Ok(())
    }

}

/// `VkShaderModuleCreateInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkShaderModuleCreateInfo<'a> {
    /// `flags`.
    pub flags: VkShaderModuleCreateFlags,
    /// `codeSize`.
    pub code_size: u64,
    /// `pCode`.
    pub p_code: &'a [u32],
}

impl VkShaderModuleCreateInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.u64(self.code_size)?;
        enc.array_size(self.p_code.len())?;
        for value in self.p_code { enc.u32(*value)?; }
        Ok(())
    }

}

/// `VkSpecializationInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSpecializationInfo<'a> {
    /// `mapEntryCount`.
    pub map_entry_count: u32,
    /// `pMapEntries`.
    pub p_map_entries: &'a [VkSpecializationMapEntry],
    /// `dataSize`.
    pub data_size: u64,
    /// `pData`.
    pub p_data: &'a [u8],
}

impl VkSpecializationInfo<'_> {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.map_entry_count)?;
        if !self.p_map_entries.is_empty() && u64::try_from(self.p_map_entries.len()) != Ok(u64::from(self.map_entry_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_map_entries.len())?;
        for value in self.p_map_entries { value.encode(enc)?; }
        enc.u64(self.data_size)?;
        if !self.p_data.is_empty() && u64::try_from(self.p_data.len()) != Ok(self.data_size) { return Err(EncodeError::Count); }
        enc.array_size(self.p_data.len())?;
        enc.blob(self.p_data)?;
        Ok(())
    }

}

/// `VkSpecializationMapEntry`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSpecializationMapEntry {
    /// `constantID`.
    pub constant_id: u32,
    /// `offset`.
    pub offset: u32,
    /// `size`.
    pub size: u64,
}

impl VkSpecializationMapEntry {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.constant_id)?;
        enc.u32(self.offset)?;
        enc.u64(self.size)?;
        Ok(())
    }

}

/// `VkStencilOpState`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkStencilOpState {
    /// `failOp`.
    pub fail_op: VkStencilOp,
    /// `passOp`.
    pub pass_op: VkStencilOp,
    /// `depthFailOp`.
    pub depth_fail_op: VkStencilOp,
    /// `compareOp`.
    pub compare_op: VkCompareOp,
    /// `compareMask`.
    pub compare_mask: u32,
    /// `writeMask`.
    pub write_mask: u32,
    /// `reference`.
    pub reference: u32,
}

impl VkStencilOpState {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(self.fail_op)?;
        enc.i32(self.pass_op)?;
        enc.i32(self.depth_fail_op)?;
        enc.i32(self.compare_op)?;
        enc.u32(self.compare_mask)?;
        enc.u32(self.write_mask)?;
        enc.u32(self.reference)?;
        Ok(())
    }

}

/// `VkSubmitInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSubmitInfo<'a> {
    /// `waitSemaphoreCount`.
    pub wait_semaphore_count: u32,
    /// `pWaitSemaphores`.
    pub p_wait_semaphores: &'a [VkSemaphore],
    /// `pWaitDstStageMask`.
    pub p_wait_dst_stage_mask: &'a [VkPipelineStageFlags],
    /// `commandBufferCount`.
    pub command_buffer_count: u32,
    /// `pCommandBuffers`.
    pub p_command_buffers: &'a [VkCommandBuffer],
    /// `signalSemaphoreCount`.
    pub signal_semaphore_count: u32,
    /// `pSignalSemaphores`.
    pub p_signal_semaphores: &'a [VkSemaphore],
}

impl VkSubmitInfo<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_SUBMIT_INFO)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.wait_semaphore_count)?;
        if !self.p_wait_semaphores.is_empty() && u64::try_from(self.p_wait_semaphores.len()) != Ok(u64::from(self.wait_semaphore_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_wait_semaphores.len())?;
        for value in self.p_wait_semaphores { enc.u64(value.0)?; }
        if !self.p_wait_dst_stage_mask.is_empty() && u64::try_from(self.p_wait_dst_stage_mask.len()) != Ok(u64::from(self.wait_semaphore_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_wait_dst_stage_mask.len())?;
        for value in self.p_wait_dst_stage_mask { enc.u32(*value)?; }
        enc.u32(self.command_buffer_count)?;
        if !self.p_command_buffers.is_empty() && u64::try_from(self.p_command_buffers.len()) != Ok(u64::from(self.command_buffer_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_command_buffers.len())?;
        for value in self.p_command_buffers { enc.u64(value.0)?; }
        enc.u32(self.signal_semaphore_count)?;
        if !self.p_signal_semaphores.is_empty() && u64::try_from(self.p_signal_semaphores.len()) != Ok(u64::from(self.signal_semaphore_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_signal_semaphores.len())?;
        for value in self.p_signal_semaphores { enc.u64(value.0)?; }
        Ok(())
    }

}

/// `VkSubpassDependency`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSubpassDependency {
    /// `srcSubpass`.
    pub src_subpass: u32,
    /// `dstSubpass`.
    pub dst_subpass: u32,
    /// `srcStageMask`.
    pub src_stage_mask: VkPipelineStageFlags,
    /// `dstStageMask`.
    pub dst_stage_mask: VkPipelineStageFlags,
    /// `srcAccessMask`.
    pub src_access_mask: VkAccessFlags,
    /// `dstAccessMask`.
    pub dst_access_mask: VkAccessFlags,
    /// `dependencyFlags`.
    pub dependency_flags: VkDependencyFlags,
}

impl VkSubpassDependency {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.src_subpass)?;
        enc.u32(self.dst_subpass)?;
        enc.u32(self.src_stage_mask)?;
        enc.u32(self.dst_stage_mask)?;
        enc.u32(self.src_access_mask)?;
        enc.u32(self.dst_access_mask)?;
        enc.u32(self.dependency_flags)?;
        Ok(())
    }

}

/// `VkSubpassDescription`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSubpassDescription<'a> {
    /// `flags`.
    pub flags: VkSubpassDescriptionFlags,
    /// `pipelineBindPoint`.
    pub pipeline_bind_point: VkPipelineBindPoint,
    /// `inputAttachmentCount`.
    pub input_attachment_count: u32,
    /// `pInputAttachments`.
    pub p_input_attachments: &'a [VkAttachmentReference],
    /// `colorAttachmentCount`.
    pub color_attachment_count: u32,
    /// `pColorAttachments`.
    pub p_color_attachments: &'a [VkAttachmentReference],
    /// `pResolveAttachments`.
    pub p_resolve_attachments: &'a [VkAttachmentReference],
    /// `pDepthStencilAttachment`.
    pub p_depth_stencil_attachment: Option<&'a VkAttachmentReference>,
    /// `preserveAttachmentCount`.
    pub preserve_attachment_count: u32,
    /// `pPreserveAttachments`.
    pub p_preserve_attachments: &'a [u32],
}

impl VkSubpassDescription<'_> {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.flags)?;
        enc.i32(self.pipeline_bind_point)?;
        enc.u32(self.input_attachment_count)?;
        if !self.p_input_attachments.is_empty() && u64::try_from(self.p_input_attachments.len()) != Ok(u64::from(self.input_attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_input_attachments.len())?;
        for value in self.p_input_attachments { value.encode(enc)?; }
        enc.u32(self.color_attachment_count)?;
        if !self.p_color_attachments.is_empty() && u64::try_from(self.p_color_attachments.len()) != Ok(u64::from(self.color_attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_color_attachments.len())?;
        for value in self.p_color_attachments { value.encode(enc)?; }
        if !self.p_resolve_attachments.is_empty() && u64::try_from(self.p_resolve_attachments.len()) != Ok(u64::from(self.color_attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_resolve_attachments.len())?;
        for value in self.p_resolve_attachments { value.encode(enc)?; }
        enc.simple_pointer(self.p_depth_stencil_attachment.is_some())?;
        if let Some(value) = self.p_depth_stencil_attachment { value.encode(enc)?; }
        enc.u32(self.preserve_attachment_count)?;
        if !self.p_preserve_attachments.is_empty() && u64::try_from(self.p_preserve_attachments.len()) != Ok(u64::from(self.preserve_attachment_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_preserve_attachments.len())?;
        for value in self.p_preserve_attachments { enc.u32(*value)?; }
        Ok(())
    }

}

/// `VkSubresourceLayout`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkSubresourceLayout {
    /// `offset`.
    pub offset: VkDeviceSize,
    /// `size`.
    pub size: VkDeviceSize,
    /// `rowPitch`.
    pub row_pitch: VkDeviceSize,
    /// `arrayPitch`.
    pub array_pitch: VkDeviceSize,
    /// `depthPitch`.
    pub depth_pitch: VkDeviceSize,
}

impl VkSubresourceLayout {
    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées.
    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        let _ = enc;
        Ok(())
    }

    /// Lit la structure depuis une réponse.
    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {
        self.offset = dec.u64()?;
        self.size = dec.u64()?;
        self.row_pitch = dec.u64()?;
        self.array_pitch = dec.u64()?;
        self.depth_pitch = dec.u64()?;
        Ok(())
    }

}

/// `VkVertexInputAttributeDescription`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkVertexInputAttributeDescription {
    /// `location`.
    pub location: u32,
    /// `binding`.
    pub binding: u32,
    /// `format`.
    pub format: VkFormat,
    /// `offset`.
    pub offset: u32,
}

impl VkVertexInputAttributeDescription {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.location)?;
        enc.u32(self.binding)?;
        enc.i32(self.format)?;
        enc.u32(self.offset)?;
        Ok(())
    }

}

/// `VkVertexInputBindingDescription`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkVertexInputBindingDescription {
    /// `binding`.
    pub binding: u32,
    /// `stride`.
    pub stride: u32,
    /// `inputRate`.
    pub input_rate: VkVertexInputRate,
}

impl VkVertexInputBindingDescription {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u32(self.binding)?;
        enc.u32(self.stride)?;
        enc.i32(self.input_rate)?;
        Ok(())
    }

}

/// `VkViewport`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkViewport {
    /// `x`.
    pub x: f32,
    /// `y`.
    pub y: f32,
    /// `width`.
    pub width: f32,
    /// `height`.
    pub height: f32,
    /// `minDepth`.
    pub min_depth: f32,
    /// `maxDepth`.
    pub max_depth: f32,
}

impl VkViewport {
    /// Écrit la structure, membre après membre.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.f32(self.x)?;
        enc.f32(self.y)?;
        enc.f32(self.width)?;
        enc.f32(self.height)?;
        enc.f32(self.min_depth)?;
        enc.f32(self.max_depth)?;
        Ok(())
    }

}

/// `VkWriteDescriptorSet`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkWriteDescriptorSet<'a> {
    /// `dstSet`.
    pub dst_set: VkDescriptorSet,
    /// `dstBinding`.
    pub dst_binding: u32,
    /// `dstArrayElement`.
    pub dst_array_element: u32,
    /// `descriptorCount`.
    pub descriptor_count: u32,
    /// `descriptorType`.
    pub descriptor_type: VkDescriptorType,
    /// `pImageInfo`.
    pub p_image_info: &'a [VkDescriptorImageInfo],
    /// `pBufferInfo`.
    pub p_buffer_info: &'a [VkDescriptorBufferInfo],
    /// `pTexelBufferView`.
    pub p_texel_buffer_view: &'a [VkBufferView],
}

impl VkWriteDescriptorSet<'_> {
    /// Écrit la structure : `sType`, la chaîne, puis les membres.
    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.i32(VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET)?;
        enc.simple_pointer(false)?;
        self.encode_self(enc)
    }

    /// Écrit les membres qui suivent `pNext`.
    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {
        enc.u64(self.dst_set.0)?;
        enc.u32(self.dst_binding)?;
        enc.u32(self.dst_array_element)?;
        enc.u32(self.descriptor_count)?;
        enc.i32(self.descriptor_type)?;
        if !self.p_image_info.is_empty() && u64::try_from(self.p_image_info.len()) != Ok(u64::from(self.descriptor_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_image_info.len())?;
        for value in self.p_image_info { value.encode(enc)?; }
        if !self.p_buffer_info.is_empty() && u64::try_from(self.p_buffer_info.len()) != Ok(u64::from(self.descriptor_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_buffer_info.len())?;
        for value in self.p_buffer_info { value.encode(enc)?; }
        if !self.p_texel_buffer_view.is_empty() && u64::try_from(self.p_texel_buffer_view.len()) != Ok(u64::from(self.descriptor_count)) { return Err(EncodeError::Count); }
        enc.array_size(self.p_texel_buffer_view.len())?;
        for value in self.p_texel_buffer_view { enc.u64(value.0)?; }
        Ok(())
    }

}

/// Numéro de `vkAllocateCommandBuffers`.
pub const VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT: i32 = 88;

/// Écrit `vkAllocateCommandBuffers`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_command_buffers(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_allocate_info: &VkCommandBufferAllocateInfo, p_command_buffers: &[VkCommandBuffer]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_allocate_info.encode(enc)?;
    enc.array_size(p_command_buffers.len())?;
    for value in p_command_buffers { enc.u64(value.0)?; }
    Ok(())
}

/// Lit la réponse à `vkAllocateCommandBuffers`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_command_buffers_reply(dec: &mut Decoder<'_>, p_command_buffers: &mut [VkCommandBuffer]) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkAllocateCommandBuffers_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    let count = dec.array_size(p_command_buffers.len())?;
    for value in p_command_buffers.iter_mut().take(count) { *value = VkCommandBuffer(dec.u64()?); }
    Ok(ret)
}

/// Numéro de `vkAllocateDescriptorSets`.
pub const VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT: i32 = 77;

/// Écrit `vkAllocateDescriptorSets`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_descriptor_sets(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_allocate_info: &VkDescriptorSetAllocateInfo<'_>, p_descriptor_sets: &[VkDescriptorSet]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_allocate_info.encode(enc)?;
    enc.array_size(p_descriptor_sets.len())?;
    for value in p_descriptor_sets { enc.u64(value.0)?; }
    Ok(())
}

/// Lit la réponse à `vkAllocateDescriptorSets`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_descriptor_sets_reply(dec: &mut Decoder<'_>, p_descriptor_sets: &mut [VkDescriptorSet]) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkAllocateDescriptorSets_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    let count = dec.array_size(p_descriptor_sets.len())?;
    for value in p_descriptor_sets.iter_mut().take(count) { *value = VkDescriptorSet(dec.u64()?); }
    Ok(ret)
}

/// Numéro de `vkAllocateMemory`.
pub const VK_COMMAND_TYPE_vkAllocateMemory_EXT: i32 = 21;

/// Écrit `vkAllocateMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_memory(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_allocate_info: &VkMemoryAllocateInfo<'_>, p_memory: &VkDeviceMemory) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkAllocateMemory_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_allocate_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_memory.0)?;
    Ok(())
}

/// Lit la réponse à `vkAllocateMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_allocate_memory_reply(dec: &mut Decoder<'_>, p_memory: &mut VkDeviceMemory) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkAllocateMemory_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_memory = VkDeviceMemory(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkBeginCommandBuffer`.
pub const VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT: i32 = 90;

/// Écrit `vkBeginCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_begin_command_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, p_begin_info: &VkCommandBufferBeginInfo<'_>) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.simple_pointer(true)?;
    p_begin_info.encode(enc)?;
    Ok(())
}

/// Lit la réponse à `vkBeginCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_begin_command_buffer_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkBindBufferMemory`.
pub const VK_COMMAND_TYPE_vkBindBufferMemory_EXT: i32 = 28;

/// Écrit `vkBindBufferMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_bind_buffer_memory(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, buffer: VkBuffer, memory: VkDeviceMemory, memory_offset: VkDeviceSize) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkBindBufferMemory_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(buffer.0)?;
    enc.u64(memory.0)?;
    enc.u64(memory_offset)?;
    Ok(())
}

/// Lit la réponse à `vkBindBufferMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_bind_buffer_memory_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkBindBufferMemory_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkBindImageMemory`.
pub const VK_COMMAND_TYPE_vkBindImageMemory_EXT: i32 = 29;

/// Écrit `vkBindImageMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_bind_image_memory(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, image: VkImage, memory: VkDeviceMemory, memory_offset: VkDeviceSize) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkBindImageMemory_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(image.0)?;
    enc.u64(memory.0)?;
    enc.u64(memory_offset)?;
    Ok(())
}

/// Lit la réponse à `vkBindImageMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_bind_image_memory_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkBindImageMemory_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkCmdBeginRenderPass`.
pub const VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT: i32 = 133;

/// Écrit `vkCmdBeginRenderPass`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_begin_render_pass(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, p_render_pass_begin: &VkRenderPassBeginInfo<'_>, contents: VkSubpassContents) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.simple_pointer(true)?;
    p_render_pass_begin.encode(enc)?;
    enc.i32(contents)?;
    Ok(())
}

/// Numéro de `vkCmdBindDescriptorSets`.
pub const VK_COMMAND_TYPE_vkCmdBindDescriptorSets_EXT: i32 = 103;

/// Écrit `vkCmdBindDescriptorSets`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_bind_descriptor_sets(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, pipeline_bind_point: VkPipelineBindPoint, layout: VkPipelineLayout, first_set: u32, descriptor_set_count: u32, p_descriptor_sets: &[VkDescriptorSet], dynamic_offset_count: u32, p_dynamic_offsets: &[u32]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdBindDescriptorSets_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.i32(pipeline_bind_point)?;
    enc.u64(layout.0)?;
    enc.u32(first_set)?;
    enc.u32(descriptor_set_count)?;
    if !p_descriptor_sets.is_empty() && u64::try_from(p_descriptor_sets.len()) != Ok(u64::from(descriptor_set_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_descriptor_sets.len())?;
    for value in p_descriptor_sets { enc.u64(value.0)?; }
    enc.u32(dynamic_offset_count)?;
    if !p_dynamic_offsets.is_empty() && u64::try_from(p_dynamic_offsets.len()) != Ok(u64::from(dynamic_offset_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_dynamic_offsets.len())?;
    for value in p_dynamic_offsets { enc.u32(*value)?; }
    Ok(())
}

/// Numéro de `vkCmdBindPipeline`.
pub const VK_COMMAND_TYPE_vkCmdBindPipeline_EXT: i32 = 93;

/// Écrit `vkCmdBindPipeline`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_bind_pipeline(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, pipeline_bind_point: VkPipelineBindPoint, pipeline: VkPipeline) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdBindPipeline_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.i32(pipeline_bind_point)?;
    enc.u64(pipeline.0)?;
    Ok(())
}

/// Numéro de `vkCmdBindVertexBuffers`.
pub const VK_COMMAND_TYPE_vkCmdBindVertexBuffers_EXT: i32 = 105;

/// Écrit `vkCmdBindVertexBuffers`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_bind_vertex_buffers(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, first_binding: u32, binding_count: u32, p_buffers: &[VkBuffer], p_offsets: &[VkDeviceSize]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdBindVertexBuffers_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(first_binding)?;
    enc.u32(binding_count)?;
    if !p_buffers.is_empty() && u64::try_from(p_buffers.len()) != Ok(u64::from(binding_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_buffers.len())?;
    for value in p_buffers { enc.u64(value.0)?; }
    if !p_offsets.is_empty() && u64::try_from(p_offsets.len()) != Ok(u64::from(binding_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_offsets.len())?;
    for value in p_offsets { enc.u64(*value)?; }
    Ok(())
}

/// Numéro de `vkCmdCopyBufferToImage`.
pub const VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT: i32 = 115;

/// Écrit `vkCmdCopyBufferToImage`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_copy_buffer_to_image(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, src_buffer: VkBuffer, dst_image: VkImage, dst_image_layout: VkImageLayout, region_count: u32, p_regions: &[VkBufferImageCopy]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u64(src_buffer.0)?;
    enc.u64(dst_image.0)?;
    enc.i32(dst_image_layout)?;
    enc.u32(region_count)?;
    if !p_regions.is_empty() && u64::try_from(p_regions.len()) != Ok(u64::from(region_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_regions.len())?;
    for value in p_regions { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkCmdCopyImageToBuffer`.
pub const VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT: i32 = 116;

/// Écrit `vkCmdCopyImageToBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_copy_image_to_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, src_image: VkImage, src_image_layout: VkImageLayout, dst_buffer: VkBuffer, region_count: u32, p_regions: &[VkBufferImageCopy]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u64(src_image.0)?;
    enc.i32(src_image_layout)?;
    enc.u64(dst_buffer.0)?;
    enc.u32(region_count)?;
    if !p_regions.is_empty() && u64::try_from(p_regions.len()) != Ok(u64::from(region_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_regions.len())?;
    for value in p_regions { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkCmdDraw`.
pub const VK_COMMAND_TYPE_vkCmdDraw_EXT: i32 = 106;

/// Écrit `vkCmdDraw`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_draw(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdDraw_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(vertex_count)?;
    enc.u32(instance_count)?;
    enc.u32(first_vertex)?;
    enc.u32(first_instance)?;
    Ok(())
}

/// Numéro de `vkCmdEndRenderPass`.
pub const VK_COMMAND_TYPE_vkCmdEndRenderPass_EXT: i32 = 135;

/// Écrit `vkCmdEndRenderPass`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_end_render_pass(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdEndRenderPass_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    Ok(())
}

/// Numéro de `vkCmdPipelineBarrier`.
pub const VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT: i32 = 126;

/// Écrit `vkCmdPipelineBarrier`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_pipeline_barrier(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, src_stage_mask: VkPipelineStageFlags, dst_stage_mask: VkPipelineStageFlags, dependency_flags: VkDependencyFlags, memory_barrier_count: u32, p_memory_barriers: &[VkMemoryBarrier], buffer_memory_barrier_count: u32, p_buffer_memory_barriers: &[VkBufferMemoryBarrier], image_memory_barrier_count: u32, p_image_memory_barriers: &[VkImageMemoryBarrier]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(src_stage_mask)?;
    enc.u32(dst_stage_mask)?;
    enc.u32(dependency_flags)?;
    enc.u32(memory_barrier_count)?;
    if !p_memory_barriers.is_empty() && u64::try_from(p_memory_barriers.len()) != Ok(u64::from(memory_barrier_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_memory_barriers.len())?;
    for value in p_memory_barriers { value.encode(enc)?; }
    enc.u32(buffer_memory_barrier_count)?;
    if !p_buffer_memory_barriers.is_empty() && u64::try_from(p_buffer_memory_barriers.len()) != Ok(u64::from(buffer_memory_barrier_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_buffer_memory_barriers.len())?;
    for value in p_buffer_memory_barriers { value.encode(enc)?; }
    enc.u32(image_memory_barrier_count)?;
    if !p_image_memory_barriers.is_empty() && u64::try_from(p_image_memory_barriers.len()) != Ok(u64::from(image_memory_barrier_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_image_memory_barriers.len())?;
    for value in p_image_memory_barriers { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkCmdPushConstants`.
pub const VK_COMMAND_TYPE_vkCmdPushConstants_EXT: i32 = 132;

/// Écrit `vkCmdPushConstants`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_push_constants(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, layout: VkPipelineLayout, stage_flags: VkShaderStageFlags, offset: u32, size: u32, p_values: &[u8]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdPushConstants_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u64(layout.0)?;
    enc.u32(stage_flags)?;
    enc.u32(offset)?;
    enc.u32(size)?;
    if !p_values.is_empty() && u64::try_from(p_values.len()) != Ok(u64::from(size)) { return Err(EncodeError::Count); }
    enc.array_size(p_values.len())?;
    enc.blob(p_values)?;
    Ok(())
}

/// Numéro de `vkCmdSetScissor`.
pub const VK_COMMAND_TYPE_vkCmdSetScissor_EXT: i32 = 95;

/// Écrit `vkCmdSetScissor`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_set_scissor(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, first_scissor: u32, scissor_count: u32, p_scissors: &[VkRect2D]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdSetScissor_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(first_scissor)?;
    enc.u32(scissor_count)?;
    if !p_scissors.is_empty() && u64::try_from(p_scissors.len()) != Ok(u64::from(scissor_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_scissors.len())?;
    for value in p_scissors { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkCmdSetViewport`.
pub const VK_COMMAND_TYPE_vkCmdSetViewport_EXT: i32 = 94;

/// Écrit `vkCmdSetViewport`.
#[allow(clippy::too_many_arguments)]
pub fn vk_cmd_set_viewport(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, first_viewport: u32, viewport_count: u32, p_viewports: &[VkViewport]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCmdSetViewport_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(first_viewport)?;
    enc.u32(viewport_count)?;
    if !p_viewports.is_empty() && u64::try_from(p_viewports.len()) != Ok(u64::from(viewport_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_viewports.len())?;
    for value in p_viewports { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkCreateBuffer`.
pub const VK_COMMAND_TYPE_vkCreateBuffer_EXT: i32 = 50;

/// Écrit `vkCreateBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkBufferCreateInfo<'_>, p_buffer: &VkBuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_buffer.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_buffer_reply(dec: &mut Decoder<'_>, p_buffer: &mut VkBuffer) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateBuffer_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_buffer = VkBuffer(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateCommandPool`.
pub const VK_COMMAND_TYPE_vkCreateCommandPool_EXT: i32 = 85;

/// Écrit `vkCreateCommandPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_command_pool(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkCommandPoolCreateInfo, p_command_pool: &VkCommandPool) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateCommandPool_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_command_pool.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateCommandPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_command_pool_reply(dec: &mut Decoder<'_>, p_command_pool: &mut VkCommandPool) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateCommandPool_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_command_pool = VkCommandPool(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateDescriptorPool`.
pub const VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT: i32 = 74;

/// Écrit `vkCreateDescriptorPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_descriptor_pool(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkDescriptorPoolCreateInfo<'_>, p_descriptor_pool: &VkDescriptorPool) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_descriptor_pool.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateDescriptorPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_descriptor_pool_reply(dec: &mut Decoder<'_>, p_descriptor_pool: &mut VkDescriptorPool) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateDescriptorPool_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_descriptor_pool = VkDescriptorPool(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateDescriptorSetLayout`.
pub const VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT: i32 = 72;

/// Écrit `vkCreateDescriptorSetLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_descriptor_set_layout(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkDescriptorSetLayoutCreateInfo<'_>, p_set_layout: &VkDescriptorSetLayout) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_set_layout.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateDescriptorSetLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_descriptor_set_layout_reply(dec: &mut Decoder<'_>, p_set_layout: &mut VkDescriptorSetLayout) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateDescriptorSetLayout_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_set_layout = VkDescriptorSetLayout(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateDevice`.
pub const VK_COMMAND_TYPE_vkCreateDevice_EXT: i32 = 11;

/// Écrit `vkCreateDevice`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_device(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, p_create_info: &VkDeviceCreateInfo<'_>, p_device: &VkDevice) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateDevice_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_device.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateDevice`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_device_reply(dec: &mut Decoder<'_>, p_device: &mut VkDevice) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateDevice_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_device = VkDevice(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateFence`.
pub const VK_COMMAND_TYPE_vkCreateFence_EXT: i32 = 35;

/// Écrit `vkCreateFence`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_fence(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkFenceCreateInfo, p_fence: &VkFence) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateFence_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_fence.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateFence`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_fence_reply(dec: &mut Decoder<'_>, p_fence: &mut VkFence) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateFence_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_fence = VkFence(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateFramebuffer`.
pub const VK_COMMAND_TYPE_vkCreateFramebuffer_EXT: i32 = 80;

/// Écrit `vkCreateFramebuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_framebuffer(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkFramebufferCreateInfo<'_>, p_framebuffer: &VkFramebuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateFramebuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_framebuffer.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateFramebuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_framebuffer_reply(dec: &mut Decoder<'_>, p_framebuffer: &mut VkFramebuffer) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateFramebuffer_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_framebuffer = VkFramebuffer(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateGraphicsPipelines`.
pub const VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT: i32 = 65;

/// Écrit `vkCreateGraphicsPipelines`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_graphics_pipelines(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, pipeline_cache: VkPipelineCache, create_info_count: u32, p_create_infos: &[VkGraphicsPipelineCreateInfo<'_>], p_pipelines: &[VkPipeline]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(pipeline_cache.0)?;
    enc.u32(create_info_count)?;
    if !p_create_infos.is_empty() && u64::try_from(p_create_infos.len()) != Ok(u64::from(create_info_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_create_infos.len())?;
    for value in p_create_infos { value.encode(enc)?; }
    enc.simple_pointer(false)?;
    if !p_pipelines.is_empty() && u64::try_from(p_pipelines.len()) != Ok(u64::from(create_info_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_pipelines.len())?;
    for value in p_pipelines { enc.u64(value.0)?; }
    Ok(())
}

/// Lit la réponse à `vkCreateGraphicsPipelines`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_graphics_pipelines_reply(dec: &mut Decoder<'_>, p_pipelines: &mut [VkPipeline]) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    let count = dec.array_size(p_pipelines.len())?;
    for value in p_pipelines.iter_mut().take(count) { *value = VkPipeline(dec.u64()?); }
    Ok(ret)
}

/// Numéro de `vkCreateImage`.
pub const VK_COMMAND_TYPE_vkCreateImage_EXT: i32 = 54;

/// Écrit `vkCreateImage`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_image(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkImageCreateInfo<'_>, p_image: &VkImage) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateImage_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_image.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateImage`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_image_reply(dec: &mut Decoder<'_>, p_image: &mut VkImage) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateImage_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_image = VkImage(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateImageView`.
pub const VK_COMMAND_TYPE_vkCreateImageView_EXT: i32 = 57;

/// Écrit `vkCreateImageView`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_image_view(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkImageViewCreateInfo, p_view: &VkImageView) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateImageView_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_view.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateImageView`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_image_view_reply(dec: &mut Decoder<'_>, p_view: &mut VkImageView) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateImageView_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_view = VkImageView(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateInstance`.
pub const VK_COMMAND_TYPE_vkCreateInstance_EXT: i32 = 0;

/// Écrit `vkCreateInstance`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_instance(enc: &mut Encoder<'_>, cmd_flags: u32, p_create_info: &VkInstanceCreateInfo<'_>, p_instance: &VkInstance) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateInstance_EXT)?;
    enc.u32(cmd_flags)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_instance.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateInstance`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_instance_reply(dec: &mut Decoder<'_>, p_instance: &mut VkInstance) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateInstance_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_instance = VkInstance(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreatePipelineLayout`.
pub const VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT: i32 = 68;

/// Écrit `vkCreatePipelineLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_pipeline_layout(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkPipelineLayoutCreateInfo<'_>, p_pipeline_layout: &VkPipelineLayout) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_pipeline_layout.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreatePipelineLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_pipeline_layout_reply(dec: &mut Decoder<'_>, p_pipeline_layout: &mut VkPipelineLayout) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreatePipelineLayout_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_pipeline_layout = VkPipelineLayout(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateRenderPass`.
pub const VK_COMMAND_TYPE_vkCreateRenderPass_EXT: i32 = 82;

/// Écrit `vkCreateRenderPass`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_render_pass(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkRenderPassCreateInfo<'_>, p_render_pass: &VkRenderPass) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateRenderPass_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_render_pass.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateRenderPass`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_render_pass_reply(dec: &mut Decoder<'_>, p_render_pass: &mut VkRenderPass) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateRenderPass_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_render_pass = VkRenderPass(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateRingMESA`.
pub const VK_COMMAND_TYPE_vkCreateRingMESA_EXT: i32 = 188;

/// Écrit `vkCreateRingMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_ring_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64, p_create_info: &VkRingCreateInfoMESA) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateRingMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    Ok(())
}

/// Numéro de `vkCreateSampler`.
pub const VK_COMMAND_TYPE_vkCreateSampler_EXT: i32 = 70;

/// Écrit `vkCreateSampler`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_sampler(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkSamplerCreateInfo, p_sampler: &VkSampler) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateSampler_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_sampler.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateSampler`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_sampler_reply(dec: &mut Decoder<'_>, p_sampler: &mut VkSampler) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateSampler_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_sampler = VkSampler(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkCreateShaderModule`.
pub const VK_COMMAND_TYPE_vkCreateShaderModule_EXT: i32 = 59;

/// Écrit `vkCreateShaderModule`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_shader_module(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_create_info: &VkShaderModuleCreateInfo<'_>, p_shader_module: &VkShaderModule) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkCreateShaderModule_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_create_info.encode(enc)?;
    enc.simple_pointer(false)?;
    enc.simple_pointer(true)?;
    enc.u64(p_shader_module.0)?;
    Ok(())
}

/// Lit la réponse à `vkCreateShaderModule`.
#[allow(clippy::too_many_arguments)]
pub fn vk_create_shader_module_reply(dec: &mut Decoder<'_>, p_shader_module: &mut VkShaderModule) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkCreateShaderModule_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_shader_module = VkShaderModule(dec.u64()?);
    Ok(ret)
}

/// Numéro de `vkDestroyBuffer`.
pub const VK_COMMAND_TYPE_vkDestroyBuffer_EXT: i32 = 51;

/// Écrit `vkDestroyBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, buffer: VkBuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(buffer.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyCommandPool`.
pub const VK_COMMAND_TYPE_vkDestroyCommandPool_EXT: i32 = 86;

/// Écrit `vkDestroyCommandPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_command_pool(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, command_pool: VkCommandPool) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyCommandPool_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(command_pool.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyDescriptorPool`.
pub const VK_COMMAND_TYPE_vkDestroyDescriptorPool_EXT: i32 = 75;

/// Écrit `vkDestroyDescriptorPool`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_descriptor_pool(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, descriptor_pool: VkDescriptorPool) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyDescriptorPool_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(descriptor_pool.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyDescriptorSetLayout`.
pub const VK_COMMAND_TYPE_vkDestroyDescriptorSetLayout_EXT: i32 = 73;

/// Écrit `vkDestroyDescriptorSetLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_descriptor_set_layout(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, descriptor_set_layout: VkDescriptorSetLayout) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyDescriptorSetLayout_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(descriptor_set_layout.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyDevice`.
pub const VK_COMMAND_TYPE_vkDestroyDevice_EXT: i32 = 12;

/// Écrit `vkDestroyDevice`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_device(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyDevice_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyFence`.
pub const VK_COMMAND_TYPE_vkDestroyFence_EXT: i32 = 36;

/// Écrit `vkDestroyFence`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_fence(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, fence: VkFence) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyFence_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(fence.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyFramebuffer`.
pub const VK_COMMAND_TYPE_vkDestroyFramebuffer_EXT: i32 = 81;

/// Écrit `vkDestroyFramebuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_framebuffer(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, framebuffer: VkFramebuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyFramebuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(framebuffer.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyImage`.
pub const VK_COMMAND_TYPE_vkDestroyImage_EXT: i32 = 55;

/// Écrit `vkDestroyImage`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_image(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, image: VkImage) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyImage_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(image.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyImageView`.
pub const VK_COMMAND_TYPE_vkDestroyImageView_EXT: i32 = 58;

/// Écrit `vkDestroyImageView`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_image_view(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, image_view: VkImageView) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyImageView_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(image_view.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyInstance`.
pub const VK_COMMAND_TYPE_vkDestroyInstance_EXT: i32 = 1;

/// Écrit `vkDestroyInstance`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_instance(enc: &mut Encoder<'_>, cmd_flags: u32, instance: VkInstance) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyInstance_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(instance.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyPipeline`.
pub const VK_COMMAND_TYPE_vkDestroyPipeline_EXT: i32 = 67;

/// Écrit `vkDestroyPipeline`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_pipeline(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, pipeline: VkPipeline) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyPipeline_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(pipeline.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyPipelineLayout`.
pub const VK_COMMAND_TYPE_vkDestroyPipelineLayout_EXT: i32 = 69;

/// Écrit `vkDestroyPipelineLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_pipeline_layout(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, pipeline_layout: VkPipelineLayout) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyPipelineLayout_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(pipeline_layout.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyRenderPass`.
pub const VK_COMMAND_TYPE_vkDestroyRenderPass_EXT: i32 = 83;

/// Écrit `vkDestroyRenderPass`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_render_pass(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, render_pass: VkRenderPass) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyRenderPass_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(render_pass.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyRingMESA`.
pub const VK_COMMAND_TYPE_vkDestroyRingMESA_EXT: i32 = 189;

/// Écrit `vkDestroyRingMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_ring_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyRingMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    Ok(())
}

/// Numéro de `vkDestroySampler`.
pub const VK_COMMAND_TYPE_vkDestroySampler_EXT: i32 = 71;

/// Écrit `vkDestroySampler`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_sampler(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, sampler: VkSampler) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroySampler_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(sampler.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkDestroyShaderModule`.
pub const VK_COMMAND_TYPE_vkDestroyShaderModule_EXT: i32 = 60;

/// Écrit `vkDestroyShaderModule`.
#[allow(clippy::too_many_arguments)]
pub fn vk_destroy_shader_module(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, shader_module: VkShaderModule) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkDestroyShaderModule_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(shader_module.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkEndCommandBuffer`.
pub const VK_COMMAND_TYPE_vkEndCommandBuffer_EXT: i32 = 91;

/// Écrit `vkEndCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_end_command_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkEndCommandBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    Ok(())
}

/// Lit la réponse à `vkEndCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_end_command_buffer_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkEndCommandBuffer_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkEnumerateDeviceExtensionProperties`.
pub const VK_COMMAND_TYPE_vkEnumerateDeviceExtensionProperties_EXT: i32 = 14;

/// Écrit `vkEnumerateDeviceExtensionProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_device_extension_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, p_layer_name: Option<&str>, p_property_count: &u32, p_properties: &[VkExtensionProperties]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkEnumerateDeviceExtensionProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    match p_layer_name { Some(text) => enc.string(text)?, None => enc.array_size(0)? }
    enc.simple_pointer(true)?;
    enc.u32(*p_property_count)?;
    if !p_properties.is_empty() && u64::try_from(p_properties.len()) != Ok(u64::from(*p_property_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_properties.len())?;
    for value in p_properties { value.encode_partial(enc)?; }
    Ok(())
}

/// Lit la réponse à `vkEnumerateDeviceExtensionProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_device_extension_properties_reply(dec: &mut Decoder<'_>, p_property_count: &mut u32, p_properties: &mut [VkExtensionProperties]) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkEnumerateDeviceExtensionProperties_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_property_count = dec.u32()?;
    let count = dec.array_size(p_properties.len())?;
    if count != 0 && u64::try_from(count) != Ok(u64::from(*p_property_count)) { return Err(DecodeError::Count); }
    for value in p_properties.iter_mut().take(count) { value.decode(dec)?; }
    Ok(ret)
}

/// Numéro de `vkEnumerateInstanceVersion`.
pub const VK_COMMAND_TYPE_vkEnumerateInstanceVersion_EXT: i32 = 137;

/// Écrit `vkEnumerateInstanceVersion`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_instance_version(enc: &mut Encoder<'_>, cmd_flags: u32, p_api_version: &u32) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkEnumerateInstanceVersion_EXT)?;
    enc.u32(cmd_flags)?;
    enc.simple_pointer(true)?;
    let _ = p_api_version;
    Ok(())
}

/// Lit la réponse à `vkEnumerateInstanceVersion`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_instance_version_reply(dec: &mut Decoder<'_>, p_api_version: &mut u32) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkEnumerateInstanceVersion_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_api_version = dec.u32()?;
    Ok(ret)
}

/// Numéro de `vkEnumeratePhysicalDevices`.
pub const VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT: i32 = 2;

/// Écrit `vkEnumeratePhysicalDevices`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_physical_devices(enc: &mut Encoder<'_>, cmd_flags: u32, instance: VkInstance, p_physical_device_count: &u32, p_physical_devices: &[VkPhysicalDevice]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(instance.0)?;
    enc.simple_pointer(true)?;
    enc.u32(*p_physical_device_count)?;
    if !p_physical_devices.is_empty() && u64::try_from(p_physical_devices.len()) != Ok(u64::from(*p_physical_device_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_physical_devices.len())?;
    for value in p_physical_devices { enc.u64(value.0)?; }
    Ok(())
}

/// Lit la réponse à `vkEnumeratePhysicalDevices`.
#[allow(clippy::too_many_arguments)]
pub fn vk_enumerate_physical_devices_reply(dec: &mut Decoder<'_>, p_physical_device_count: &mut u32, p_physical_devices: &mut [VkPhysicalDevice]) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkEnumeratePhysicalDevices_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_physical_device_count = dec.u32()?;
    let count = dec.array_size(p_physical_devices.len())?;
    if count != 0 && u64::try_from(count) != Ok(u64::from(*p_physical_device_count)) { return Err(DecodeError::Count); }
    for value in p_physical_devices.iter_mut().take(count) { *value = VkPhysicalDevice(dec.u64()?); }
    Ok(ret)
}

/// Numéro de `vkExecuteCommandStreamsMESA`.
pub const VK_COMMAND_TYPE_vkExecuteCommandStreamsMESA_EXT: i32 = 180;

/// Écrit `vkExecuteCommandStreamsMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_execute_command_streams_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, stream_count: u32, p_streams: &[VkCommandStreamDescriptionMESA], p_reply_positions: &[u64], dependency_count: u32, p_dependencies: &[VkCommandStreamDependencyMESA], flags: VkCommandStreamExecutionFlagsMESA) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkExecuteCommandStreamsMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u32(stream_count)?;
    if !p_streams.is_empty() && u64::try_from(p_streams.len()) != Ok(u64::from(stream_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_streams.len())?;
    for value in p_streams { value.encode(enc)?; }
    if !p_reply_positions.is_empty() && u64::try_from(p_reply_positions.len()) != Ok(u64::from(stream_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_reply_positions.len())?;
    for value in p_reply_positions { enc.u64(*value)?; }
    enc.u32(dependency_count)?;
    if !p_dependencies.is_empty() && u64::try_from(p_dependencies.len()) != Ok(u64::from(dependency_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_dependencies.len())?;
    for value in p_dependencies { value.encode(enc)?; }
    enc.u32(flags)?;
    Ok(())
}

/// Numéro de `vkFreeMemory`.
pub const VK_COMMAND_TYPE_vkFreeMemory_EXT: i32 = 22;

/// Écrit `vkFreeMemory`.
#[allow(clippy::too_many_arguments)]
pub fn vk_free_memory(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, memory: VkDeviceMemory) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkFreeMemory_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(memory.0)?;
    enc.simple_pointer(false)?;
    Ok(())
}

/// Numéro de `vkGetBufferMemoryRequirements`.
pub const VK_COMMAND_TYPE_vkGetBufferMemoryRequirements_EXT: i32 = 30;

/// Écrit `vkGetBufferMemoryRequirements`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_buffer_memory_requirements(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, buffer: VkBuffer, p_memory_requirements: &VkMemoryRequirements) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetBufferMemoryRequirements_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(buffer.0)?;
    enc.simple_pointer(true)?;
    p_memory_requirements.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetBufferMemoryRequirements`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_buffer_memory_requirements_reply(dec: &mut Decoder<'_>, p_memory_requirements: &mut VkMemoryRequirements) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetBufferMemoryRequirements_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_memory_requirements.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetDeviceQueue2`.
pub const VK_COMMAND_TYPE_vkGetDeviceQueue2_EXT: i32 = 155;

/// Écrit `vkGetDeviceQueue2`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_device_queue2(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, p_queue_info: &VkDeviceQueueInfo2<'_>, p_queue: &VkQueue) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetDeviceQueue2_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.simple_pointer(true)?;
    p_queue_info.encode(enc)?;
    enc.simple_pointer(true)?;
    enc.u64(p_queue.0)?;
    Ok(())
}

/// Lit la réponse à `vkGetDeviceQueue2`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_device_queue2_reply(dec: &mut Decoder<'_>, p_queue: &mut VkQueue) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetDeviceQueue2_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_queue = VkQueue(dec.u64()?);
    Ok(())
}

/// Numéro de `vkGetFenceStatus`.
pub const VK_COMMAND_TYPE_vkGetFenceStatus_EXT: i32 = 38;

/// Écrit `vkGetFenceStatus`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_fence_status(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, fence: VkFence) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetFenceStatus_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(fence.0)?;
    Ok(())
}

/// Lit la réponse à `vkGetFenceStatus`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_fence_status_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetFenceStatus_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkGetImageMemoryRequirements`.
pub const VK_COMMAND_TYPE_vkGetImageMemoryRequirements_EXT: i32 = 31;

/// Écrit `vkGetImageMemoryRequirements`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_image_memory_requirements(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, image: VkImage, p_memory_requirements: &VkMemoryRequirements) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetImageMemoryRequirements_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(image.0)?;
    enc.simple_pointer(true)?;
    p_memory_requirements.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetImageMemoryRequirements`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_image_memory_requirements_reply(dec: &mut Decoder<'_>, p_memory_requirements: &mut VkMemoryRequirements) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetImageMemoryRequirements_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_memory_requirements.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetImageSubresourceLayout`.
pub const VK_COMMAND_TYPE_vkGetImageSubresourceLayout_EXT: i32 = 56;

/// Écrit `vkGetImageSubresourceLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_image_subresource_layout(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, image: VkImage, p_subresource: &VkImageSubresource, p_layout: &VkSubresourceLayout) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetImageSubresourceLayout_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u64(image.0)?;
    enc.simple_pointer(true)?;
    p_subresource.encode(enc)?;
    enc.simple_pointer(true)?;
    p_layout.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetImageSubresourceLayout`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_image_subresource_layout_reply(dec: &mut Decoder<'_>, p_layout: &mut VkSubresourceLayout) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetImageSubresourceLayout_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_layout.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetMemoryResourcePropertiesMESA`.
pub const VK_COMMAND_TYPE_vkGetMemoryResourcePropertiesMESA_EXT: i32 = 192;

/// Écrit `vkGetMemoryResourcePropertiesMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_memory_resource_properties_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, resource_id: u32, p_memory_resource_properties: &VkMemoryResourcePropertiesMESA) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetMemoryResourcePropertiesMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u32(resource_id)?;
    enc.simple_pointer(true)?;
    p_memory_resource_properties.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetMemoryResourcePropertiesMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_memory_resource_properties_mesa_reply(dec: &mut Decoder<'_>, p_memory_resource_properties: &mut VkMemoryResourcePropertiesMESA) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetMemoryResourcePropertiesMESA_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_memory_resource_properties.decode(dec)?;
    Ok(ret)
}

/// Numéro de `vkGetPhysicalDeviceFormatProperties`.
pub const VK_COMMAND_TYPE_vkGetPhysicalDeviceFormatProperties_EXT: i32 = 4;

/// Écrit `vkGetPhysicalDeviceFormatProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_format_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, format: VkFormat, p_format_properties: &VkFormatProperties) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetPhysicalDeviceFormatProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.i32(format)?;
    enc.simple_pointer(true)?;
    p_format_properties.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetPhysicalDeviceFormatProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_format_properties_reply(dec: &mut Decoder<'_>, p_format_properties: &mut VkFormatProperties) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetPhysicalDeviceFormatProperties_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_format_properties.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetPhysicalDeviceImageFormatProperties`.
pub const VK_COMMAND_TYPE_vkGetPhysicalDeviceImageFormatProperties_EXT: i32 = 5;

/// Écrit `vkGetPhysicalDeviceImageFormatProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_image_format_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, format: VkFormat, r#type: VkImageType, tiling: VkImageTiling, usage: VkImageUsageFlags, flags: VkImageCreateFlags, p_image_format_properties: &VkImageFormatProperties) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetPhysicalDeviceImageFormatProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.i32(format)?;
    enc.i32(r#type)?;
    enc.i32(tiling)?;
    enc.u32(usage)?;
    enc.u32(flags)?;
    enc.simple_pointer(true)?;
    p_image_format_properties.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetPhysicalDeviceImageFormatProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_image_format_properties_reply(dec: &mut Decoder<'_>, p_image_format_properties: &mut VkImageFormatProperties) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetPhysicalDeviceImageFormatProperties_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_image_format_properties.decode(dec)?;
    Ok(ret)
}

/// Numéro de `vkGetPhysicalDeviceMemoryProperties`.
pub const VK_COMMAND_TYPE_vkGetPhysicalDeviceMemoryProperties_EXT: i32 = 8;

/// Écrit `vkGetPhysicalDeviceMemoryProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_memory_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, p_memory_properties: &VkPhysicalDeviceMemoryProperties) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetPhysicalDeviceMemoryProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.simple_pointer(true)?;
    p_memory_properties.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetPhysicalDeviceMemoryProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_memory_properties_reply(dec: &mut Decoder<'_>, p_memory_properties: &mut VkPhysicalDeviceMemoryProperties) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetPhysicalDeviceMemoryProperties_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_memory_properties.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetPhysicalDeviceProperties`.
pub const VK_COMMAND_TYPE_vkGetPhysicalDeviceProperties_EXT: i32 = 6;

/// Écrit `vkGetPhysicalDeviceProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, p_properties: &VkPhysicalDeviceProperties) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetPhysicalDeviceProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.simple_pointer(true)?;
    p_properties.encode_partial(enc)?;
    Ok(())
}

/// Lit la réponse à `vkGetPhysicalDeviceProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_properties_reply(dec: &mut Decoder<'_>, p_properties: &mut VkPhysicalDeviceProperties) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetPhysicalDeviceProperties_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    p_properties.decode(dec)?;
    Ok(())
}

/// Numéro de `vkGetPhysicalDeviceQueueFamilyProperties`.
pub const VK_COMMAND_TYPE_vkGetPhysicalDeviceQueueFamilyProperties_EXT: i32 = 7;

/// Écrit `vkGetPhysicalDeviceQueueFamilyProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_queue_family_properties(enc: &mut Encoder<'_>, cmd_flags: u32, physical_device: VkPhysicalDevice, p_queue_family_property_count: &u32, p_queue_family_properties: &[VkQueueFamilyProperties]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkGetPhysicalDeviceQueueFamilyProperties_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(physical_device.0)?;
    enc.simple_pointer(true)?;
    enc.u32(*p_queue_family_property_count)?;
    if !p_queue_family_properties.is_empty() && u64::try_from(p_queue_family_properties.len()) != Ok(u64::from(*p_queue_family_property_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_queue_family_properties.len())?;
    for value in p_queue_family_properties { value.encode_partial(enc)?; }
    Ok(())
}

/// Lit la réponse à `vkGetPhysicalDeviceQueueFamilyProperties`.
#[allow(clippy::too_many_arguments)]
pub fn vk_get_physical_device_queue_family_properties_reply(dec: &mut Decoder<'_>, p_queue_family_property_count: &mut u32, p_queue_family_properties: &mut [VkQueueFamilyProperties]) -> Result<(), DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkGetPhysicalDeviceQueueFamilyProperties_EXT {
        return Err(DecodeError::Type);
    }
    if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }
    *p_queue_family_property_count = dec.u32()?;
    let count = dec.array_size(p_queue_family_properties.len())?;
    if count != 0 && u64::try_from(count) != Ok(u64::from(*p_queue_family_property_count)) { return Err(DecodeError::Count); }
    for value in p_queue_family_properties.iter_mut().take(count) { value.decode(dec)?; }
    Ok(())
}

/// Numéro de `vkNotifyRingMESA`.
pub const VK_COMMAND_TYPE_vkNotifyRingMESA_EXT: i32 = 190;

/// Écrit `vkNotifyRingMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_notify_ring_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64, seqno: u32, flags: VkRingNotifyFlagsMESA) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkNotifyRingMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    enc.u32(seqno)?;
    enc.u32(flags)?;
    Ok(())
}

/// Numéro de `vkQueueSubmit`.
pub const VK_COMMAND_TYPE_vkQueueSubmit_EXT: i32 = 18;

/// Écrit `vkQueueSubmit`.
#[allow(clippy::too_many_arguments)]
pub fn vk_queue_submit(enc: &mut Encoder<'_>, cmd_flags: u32, queue: VkQueue, submit_count: u32, p_submits: &[VkSubmitInfo<'_>], fence: VkFence) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkQueueSubmit_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(queue.0)?;
    enc.u32(submit_count)?;
    if !p_submits.is_empty() && u64::try_from(p_submits.len()) != Ok(u64::from(submit_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_submits.len())?;
    for value in p_submits { value.encode(enc)?; }
    enc.u64(fence.0)?;
    Ok(())
}

/// Lit la réponse à `vkQueueSubmit`.
#[allow(clippy::too_many_arguments)]
pub fn vk_queue_submit_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkQueueSubmit_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkQueueWaitIdle`.
pub const VK_COMMAND_TYPE_vkQueueWaitIdle_EXT: i32 = 19;

/// Écrit `vkQueueWaitIdle`.
#[allow(clippy::too_many_arguments)]
pub fn vk_queue_wait_idle(enc: &mut Encoder<'_>, cmd_flags: u32, queue: VkQueue) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkQueueWaitIdle_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(queue.0)?;
    Ok(())
}

/// Lit la réponse à `vkQueueWaitIdle`.
#[allow(clippy::too_many_arguments)]
pub fn vk_queue_wait_idle_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkQueueWaitIdle_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkResetCommandBuffer`.
pub const VK_COMMAND_TYPE_vkResetCommandBuffer_EXT: i32 = 92;

/// Écrit `vkResetCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_reset_command_buffer(enc: &mut Encoder<'_>, cmd_flags: u32, command_buffer: VkCommandBuffer, flags: VkCommandBufferResetFlags) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkResetCommandBuffer_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(command_buffer.0)?;
    enc.u32(flags)?;
    Ok(())
}

/// Lit la réponse à `vkResetCommandBuffer`.
#[allow(clippy::too_many_arguments)]
pub fn vk_reset_command_buffer_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkResetCommandBuffer_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkResetFences`.
pub const VK_COMMAND_TYPE_vkResetFences_EXT: i32 = 37;

/// Écrit `vkResetFences`.
#[allow(clippy::too_many_arguments)]
pub fn vk_reset_fences(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, fence_count: u32, p_fences: &[VkFence]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkResetFences_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u32(fence_count)?;
    if !p_fences.is_empty() && u64::try_from(p_fences.len()) != Ok(u64::from(fence_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_fences.len())?;
    for value in p_fences { enc.u64(value.0)?; }
    Ok(())
}

/// Lit la réponse à `vkResetFences`.
#[allow(clippy::too_many_arguments)]
pub fn vk_reset_fences_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkResetFences_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkSeekReplyCommandStreamMESA`.
pub const VK_COMMAND_TYPE_vkSeekReplyCommandStreamMESA_EXT: i32 = 179;

/// Écrit `vkSeekReplyCommandStreamMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_seek_reply_command_stream_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, position: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkSeekReplyCommandStreamMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(position)?;
    Ok(())
}

/// Numéro de `vkSetReplyCommandStreamMESA`.
pub const VK_COMMAND_TYPE_vkSetReplyCommandStreamMESA_EXT: i32 = 178;

/// Écrit `vkSetReplyCommandStreamMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_set_reply_command_stream_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, p_stream: &VkCommandStreamDescriptionMESA) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkSetReplyCommandStreamMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.simple_pointer(true)?;
    p_stream.encode(enc)?;
    Ok(())
}

/// Numéro de `vkSubmitVirtqueueSeqnoMESA`.
pub const VK_COMMAND_TYPE_vkSubmitVirtqueueSeqnoMESA_EXT: i32 = 251;

/// Écrit `vkSubmitVirtqueueSeqnoMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_submit_virtqueue_seqno_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64, seqno: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkSubmitVirtqueueSeqnoMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    enc.u64(seqno)?;
    Ok(())
}

/// Numéro de `vkUpdateDescriptorSets`.
pub const VK_COMMAND_TYPE_vkUpdateDescriptorSets_EXT: i32 = 79;

/// Écrit `vkUpdateDescriptorSets`.
#[allow(clippy::too_many_arguments)]
pub fn vk_update_descriptor_sets(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, descriptor_write_count: u32, p_descriptor_writes: &[VkWriteDescriptorSet<'_>], descriptor_copy_count: u32, p_descriptor_copies: &[VkCopyDescriptorSet]) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkUpdateDescriptorSets_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u32(descriptor_write_count)?;
    if !p_descriptor_writes.is_empty() && u64::try_from(p_descriptor_writes.len()) != Ok(u64::from(descriptor_write_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_descriptor_writes.len())?;
    for value in p_descriptor_writes { value.encode(enc)?; }
    enc.u32(descriptor_copy_count)?;
    if !p_descriptor_copies.is_empty() && u64::try_from(p_descriptor_copies.len()) != Ok(u64::from(descriptor_copy_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_descriptor_copies.len())?;
    for value in p_descriptor_copies { value.encode(enc)?; }
    Ok(())
}

/// Numéro de `vkWaitForFences`.
pub const VK_COMMAND_TYPE_vkWaitForFences_EXT: i32 = 39;

/// Écrit `vkWaitForFences`.
#[allow(clippy::too_many_arguments)]
pub fn vk_wait_for_fences(enc: &mut Encoder<'_>, cmd_flags: u32, device: VkDevice, fence_count: u32, p_fences: &[VkFence], wait_all: VkBool32, timeout: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkWaitForFences_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(device.0)?;
    enc.u32(fence_count)?;
    if !p_fences.is_empty() && u64::try_from(p_fences.len()) != Ok(u64::from(fence_count)) { return Err(EncodeError::Count); }
    enc.array_size(p_fences.len())?;
    for value in p_fences { enc.u64(value.0)?; }
    enc.u32(wait_all)?;
    enc.u64(timeout)?;
    Ok(())
}

/// Lit la réponse à `vkWaitForFences`.
#[allow(clippy::too_many_arguments)]
pub fn vk_wait_for_fences_reply(dec: &mut Decoder<'_>) -> Result<VkResult, DecodeError> {
    if dec.i32()? != VK_COMMAND_TYPE_vkWaitForFences_EXT {
        return Err(DecodeError::Type);
    }
    let ret = dec.i32()?;
    Ok(ret)
}

/// Numéro de `vkWaitRingSeqnoMESA`.
pub const VK_COMMAND_TYPE_vkWaitRingSeqnoMESA_EXT: i32 = 253;

/// Écrit `vkWaitRingSeqnoMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_wait_ring_seqno_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64, seqno: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkWaitRingSeqnoMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    enc.u64(seqno)?;
    Ok(())
}

/// Numéro de `vkWaitVirtqueueSeqnoMESA`.
pub const VK_COMMAND_TYPE_vkWaitVirtqueueSeqnoMESA_EXT: i32 = 252;

/// Écrit `vkWaitVirtqueueSeqnoMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_wait_virtqueue_seqno_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, seqno: u64) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkWaitVirtqueueSeqnoMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(seqno)?;
    Ok(())
}

/// Numéro de `vkWriteRingExtraMESA`.
pub const VK_COMMAND_TYPE_vkWriteRingExtraMESA_EXT: i32 = 191;

/// Écrit `vkWriteRingExtraMESA`.
#[allow(clippy::too_many_arguments)]
pub fn vk_write_ring_extra_mesa(enc: &mut Encoder<'_>, cmd_flags: u32, ring: u64, offset: u64, value: u32) -> Result<(), EncodeError> {
    enc.i32(VK_COMMAND_TYPE_vkWriteRingExtraMESA_EXT)?;
    enc.u32(cmd_flags)?;
    enc.u64(ring)?;
    enc.u64(offset)?;
    enc.u32(value)?;
    Ok(())
}
