/* Flux de l'essai de référence, côté hôte : de quoi faire tourner les
 * encodeurs de réponses que vn_protocol.py engendre pour le serveur.
 * Écrit pour Opale ; une poignée y est son identifiant. */
#ifndef VKR_CS_H
#define VKR_CS_H
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>
typedef uint64_t vkr_object_id;
struct vkr_object { vkr_object_id id; union { uint64_t u64; void *pointer; } handle; };
struct vkr_cs_encoder { uint8_t buf[65536]; size_t len; };
struct vkr_cs_decoder { int unused; };
static inline bool vkr_cs_encoder_acquire(struct vkr_cs_encoder *enc) { (void)enc; return true; }
static inline void vkr_cs_encoder_release(struct vkr_cs_encoder *enc) { (void)enc; }
static inline void *vkr_cs_encoder_get_blob_storage(struct vkr_cs_encoder *enc, size_t offset, size_t size) { (void)enc; (void)offset; (void)size; return NULL; }
static inline void vkr_cs_encoder_write(struct vkr_cs_encoder *enc, size_t size, const void *val, size_t val_size)
{
    assert(enc->len + size <= sizeof(enc->buf));
    memset(enc->buf + enc->len, 0, size);
    memcpy(enc->buf + enc->len, val, val_size);
    enc->len += size;
}
static inline void vkr_cs_decoder_set_fatal(struct vkr_cs_decoder *dec) { (void)dec; }
static inline bool vkr_cs_decoder_get_fatal(const struct vkr_cs_decoder *dec) { (void)dec; return false; }
static inline void vkr_cs_decoder_reset_temp_pool(struct vkr_cs_decoder *dec) { (void)dec; }
static inline void vkr_cs_decoder_read(struct vkr_cs_decoder *dec, size_t size, void *val, size_t val_size) { (void)dec; (void)size; (void)val; (void)val_size; }
static inline void vkr_cs_decoder_peek(struct vkr_cs_decoder *dec, size_t size, void *val, size_t val_size) { (void)dec; (void)size; (void)val; (void)val_size; }
static inline struct vkr_object *vkr_cs_decoder_lookup_object(const struct vkr_cs_decoder *dec, vkr_object_id id, VkObjectType type) { (void)dec; (void)id; (void)type; return NULL; }
static inline const void *vkr_cs_decoder_get_blob_storage(struct vkr_cs_decoder *dec, size_t size) { (void)dec; (void)size; return NULL; }
static inline void *vkr_cs_decoder_alloc_temp(struct vkr_cs_decoder *dec, size_t size) { (void)dec; return malloc(size); }
static inline void *vkr_cs_decoder_alloc_temp_array(struct vkr_cs_decoder *dec, size_t size, size_t count) { (void)dec; return calloc(count, size); }
static inline bool vkr_cs_handle_indirect_id(VkObjectType type) { (void)type; return false; }
static inline vkr_object_id vkr_cs_handle_load_id(const void **handle, VkObjectType type) { (void)type; return (vkr_object_id)(uintptr_t)*handle; }
static inline void vkr_cs_handle_store_id(void **handle, vkr_object_id id, VkObjectType type) { (void)handle; (void)id; (void)type; }
#endif
