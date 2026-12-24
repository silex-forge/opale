/* Flux de l'essai de référence, côté pilote : écrit dans un tampon, poignée
 * = identifiant. Écrit pour Opale (MIT OR Apache-2.0) ; rien n'y est copié de
 * Mesa : seuls les noms de fonctions et de types sont ceux qu'attendent les
 * encodeurs engendrés par vn_protocol.py (interface, non code). */
#ifndef VN_CS_H
#define VN_CS_H
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>
typedef uint64_t vn_object_id;
struct vn_cs_encoder { uint8_t buf[65536]; size_t len; };
struct vn_cs_decoder { int unused; };
static inline bool vn_cs_renderer_protocol_has_api_version(uint32_t v) { return true; }
static inline bool vn_cs_renderer_protocol_has_extension(uint32_t n) { return true; }
static inline size_t vn_cs_encoder_get_len(const struct vn_cs_encoder *enc) { return enc->len; }
static inline bool vn_cs_encoder_reserve(struct vn_cs_encoder *cs, size_t size) { return true; }
static inline void vn_cs_encoder_write(struct vn_cs_encoder *cs, size_t size, const void *val, size_t val_size)
{
    assert(cs->len + size <= sizeof(cs->buf));
    memset(cs->buf + cs->len, 0, size);
    memcpy(cs->buf + cs->len, val, val_size);
    cs->len += size;
}
static inline void vn_cs_decoder_set_fatal(struct vn_cs_decoder *dec) {}
static inline void vn_cs_decoder_read(struct vn_cs_decoder *dec, size_t size, void *val, size_t val_size) {}
static inline void vn_cs_decoder_peek(struct vn_cs_decoder *dec, size_t size, void *val, size_t val_size) {}
static inline vn_object_id vn_cs_handle_load_id(const void **handle, VkObjectType type) { return (vn_object_id)(uintptr_t)*handle; }
static inline void vn_cs_handle_store_id(void **handle, vn_object_id id, VkObjectType type) {}
#endif
