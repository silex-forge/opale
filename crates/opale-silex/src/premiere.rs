//! La première image : une surface, posée au milieu de l'écran sur un fond
//! uni, composée par le planificateur. Sans effet : une couche opaque.
//!
//! [`compose`] la fait rendre par une carte ; [`reference()`] la calcule
//! pixel par pixel, sans carte ni scène, pour juger ce qu'une carte a
//! rendu.

use alloc::vec::Vec;
use opale_rendu::{Carte, RenduError, Stats, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

/// Largeur de la surface, en pixels.
pub const WIDTH: u32 = 256;
/// Hauteur de la surface, en pixels.
pub const HEIGHT: u32 = 160;
/// Le fond de l'écran.
pub const BACKGROUND: u32 = 0xFF18_2430;
/// Épaisseur du cadre blanc de la surface.
const FRAME: u32 = 4;

/// Le pixel `(x, y)` de la surface (`0xAARRGGBB`, opaque) : un cadre
/// blanc, puis le rouge qui croît vers la droite, le vert vers le bas, et
/// le bleu en damier de 16 pixels.
#[must_use]
pub const fn texel(x: u32, y: u32) -> u32 {
    if x < FRAME
        || y < FRAME
        || x >= WIDTH.saturating_sub(FRAME)
        || y >= HEIGHT.saturating_sub(FRAME)
    {
        return 0xFFFF_FFFF;
    }
    let red = x & 0xFF;
    let green = (y.saturating_mul(255) / (HEIGHT - 1)) & 0xFF;
    let blue = if ((x >> 4) ^ (y >> 4)) & 1 == 1 {
        0xE0
    } else {
        0x40
    };
    0xFF00_0000 | red << 16 | green << 8 | blue
}

/// Où la surface est posée sur un écran de cette taille : au milieu.
fn place(width: u32, height: u32) -> Rect {
    let middle = |screen: u32, side: u32| {
        let gap = (i64::from(screen).saturating_sub(i64::from(side))).div_euclid(2);
        i32::try_from(gap).unwrap_or(0)
    };
    Rect::new(middle(width, WIDTH), middle(height, HEIGHT), WIDTH, HEIGHT)
}

/// Les pixels de la surface, ligne par ligne.
#[must_use]
pub fn pixels() -> Vec<u32> {
    (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| texel(x, y)))
        .collect()
}

/// Fait composer la première image par cette carte, sur tout son écran.
///
/// # Errors
///
/// Celles de la carte et du planificateur.
pub fn compose(carte: &mut impl Carte) -> Result<Stats, RenduError> {
    let (width, height) = carte.size();
    let surface = SurfaceId::system(0);
    carte.upload(surface, WIDTH, HEIGHT, &pixels())?;
    let mut scene = Scene::new(width, height, BACKGROUND);
    scene
        .push(Layer {
            id: LayerId::system(0),
            rect: place(width, height),
            content: Content::Surface(surface),
            opacity: 255,
            system: true,
            material: Material::None,
            shadow: None,
        })
        .map_err(|_| RenduError::Carte(opale_rendu::CarteError::Bounds))?;
    let stats = render(carte, &scene.frame())?;
    scene.done();
    Ok(stats)
}

/// La première image d'un écran de cette taille, calculée directement.
#[must_use]
pub fn reference(width: u32, height: u32) -> Vec<u32> {
    let rect = place(width, height);
    let mut image = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (sx, sy) = (
                i64::from(x).saturating_sub(i64::from(rect.x)),
                i64::from(y).saturating_sub(i64::from(rect.y)),
            );
            let inside =
                (0..i64::from(WIDTH)).contains(&sx) && (0..i64::from(HEIGHT)).contains(&sy);
            image.push(match (inside, u32::try_from(sx), u32::try_from(sy)) {
                (true, Ok(sx), Ok(sy)) => texel(sx, sy),
                _ => BACKGROUND,
            });
        }
    }
    image
}
