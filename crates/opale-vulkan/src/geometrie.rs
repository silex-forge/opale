//! La géométrie des tirages : des pixels entiers aux flottants que lisent
//! les nuanceurs. Fonctions pures.

use opale_scene::{Reach, Rect};

/// Un entier d'écran (au plus 16 384, `opale_rendu::MAX_SIDE`) en
/// flottant, exactement.
#[must_use]
pub fn small(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// Le rectangle d'un tirage en coordonnées normalisées de Vulkan
/// (`x, y, largeur, hauteur`, de −1 à 1, y vers le bas) sur un écran de
/// cette taille. Le rectangle est dans l'écran.
#[must_use]
pub fn quad(rect: Rect, width: u32, height: u32) -> [f32; 4] {
    let (w, h) = (small(width), small(height));
    let x = small(u32::try_from(rect.x).unwrap_or(0));
    let y = small(u32::try_from(rect.y).unwrap_or(0));
    [
        2.0 * x / w - 1.0,
        2.0 * y / h - 1.0,
        2.0 * small(rect.w) / w,
        2.0 * small(rect.h) / h,
    ]
}

/// La partie d'une surface que montre un tirage, en coordonnées de texture
/// (`u, v, largeur, hauteur`, de 0 à 1). À l'échelle 1, le centre de chaque
/// pixel du tirage tombe au centre d'un texel : l'échantillonnage au plus
/// proche rend ce texel, exactement.
#[must_use]
pub fn texels(x: u32, y: u32, w: u32, h: u32, surface_w: u32, surface_h: u32) -> [f32; 4] {
    let (sw, sh) = (small(surface_w), small(surface_h));
    [small(x) / sw, small(y) / sh, small(w) / sw, small(h) / sh]
}

/// Les paramètres d'une passe du flou le long d'un axe de `size` texels,
/// pour un rectangle qui y va de `from` sur `length` texels : le pas d'un
/// texel, puis les centres du premier et du dernier texel du rectangle,
/// entre lesquels les échantillons sont bornés.
#[must_use]
pub fn taps(from: u32, length: u32, size: u32, step: u32) -> [f32; 4] {
    let size = small(size);
    let end = small(from.saturating_add(length));
    [
        small(step) / size,
        (small(from) + 0.5) / size,
        (end - 0.5) / size,
        0.0,
    ]
}

/// Le rectangle d'un tirage, en pixels depuis le coin de `corner`
/// (`x, y, largeur, hauteur`) : le centre d'un pixel tombe à son rang plus
/// un demi. Les écarts sont ceux d'un porteur rogné autour de l'écran : ils
/// tiennent dans un flottant.
#[must_use]
pub fn since(dst: Rect, corner: Rect) -> [f32; 4] {
    let gap = |to: i32, from: i32| {
        let gap = i64::from(to).saturating_sub(i64::from(from));
        let size = small(u32::try_from(gap.unsigned_abs()).unwrap_or(u32::MAX));
        if gap < 0 { -size } else { size }
    };
    [
        gap(dst.x, corner.x),
        gap(dst.y, corner.y),
        small(dst.w),
        small(dst.h),
    ]
}

/// Les paramètres d'une ombre : taille du porteur, inverse de la portée,
/// force.
#[must_use]
pub fn shadow(caster: Rect, reach: Reach, strength: u8) -> [f32; 4] {
    [
        small(caster.w),
        small(caster.h),
        1.0 / small(reach.pixels()),
        f32::from(strength),
    ]
}

/// Une couleur `0xAARRGGBB` en flottants rouge, vert, bleu, alpha.
#[must_use]
pub fn colour(color: u32) -> [f32; 4] {
    let [b, g, r, a] = color.to_le_bytes();
    [r, g, b, a].map(|c| f32::from(c) / 255.0)
}

/// Le bloc de constantes poussées : rectangle, rectangle de texture,
/// couleur ou opacité (disposition d'`opale_nuanceur::nuanceurs`).
#[must_use]
pub fn push(rect: [f32; 4], uv: [f32; 4], color: [f32; 4]) -> [u8; 48] {
    let mut block = [0u8; 48];
    let values = rect.iter().chain(&uv).chain(&color);
    for (chunk, value) in block.chunks_exact_mut(4).zip(values) {
        chunk.copy_from_slice(&value.to_le_bytes());
    }
    block
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_counts_its_pixels_from_its_caster() {
        let caster = Rect::new(-64, 20, 300, 40);
        assert_eq!(
            since(Rect::new(10, 5, 7, 9), caster),
            [74.0, -15.0, 7.0, 9.0]
        );
        assert_eq!(
            shadow(caster, Reach::Medium, 77),
            [300.0, 40.0, 0.03125, 77.0]
        );
    }
}
