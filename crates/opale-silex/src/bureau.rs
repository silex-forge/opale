//! Le bureau d'essai : une suite d'images composées par la même carte,
//! chacune ne refaisant que ce qui a changé depuis la précédente.
//!
//! La suite est la même partout : `opaled` la joue sur Silex, le banc de
//! l'hôte sur la carte de la machine, et la carte logicielle donne la
//! référence. Une image ne dépend que de son rang.

use alloc::vec::Vec;
use opale_rendu::{Carte, CarteError, RenduError, Stats, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};

use crate::premiere;

/// Images de la suite.
pub const IMAGES: u32 = 4;

/// Une image composée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image {
    /// Ce qu'elle a coûté.
    pub stats: Stats,
    /// Le rectangle qui contient tout ce qui a changé à l'écran.
    pub zone: Rect,
}

/// Le bureau d'essai, entre deux images.
pub struct Bureau {
    scene: Scene,
    next: u32,
}

/// Une couche refusée par la scène : le bureau est mal fait.
fn scene_error<E>(_: E) -> RenduError {
    RenduError::Carte(CarteError::Bounds)
}

/// La fenêtre du bureau.
const WINDOW: LayerId = LayerId::system(0);

/// Où est la fenêtre à cette image : elle descend l'écran en diagonale.
fn place(screen: Rect, rank: u32) -> Rect {
    let along = |room: u32| {
        let at = room.saturating_mul(rank) / IMAGES;
        i32::try_from(at).unwrap_or(0)
    };
    Rect::new(
        along(screen.w.saturating_sub(premiere::WIDTH)),
        along(screen.h.saturating_sub(premiere::HEIGHT)),
        premiere::WIDTH,
        premiere::HEIGHT,
    )
}

impl Bureau {
    /// Pose le bureau sur cette carte : ses surfaces y sont téléversées.
    ///
    /// # Errors
    ///
    /// Celles de la carte et du planificateur.
    pub fn new(carte: &mut impl Carte) -> Result<Self, RenduError> {
        let (width, height) = carte.size();
        let surface = SurfaceId::system(0);
        Self::upload(carte)?;
        let mut scene = Scene::new(width, height, premiere::BACKGROUND);
        scene
            .push(Layer {
                id: WINDOW,
                rect: place(scene.screen(), 0),
                content: Content::Surface(surface),
                opacity: 255,
                system: true,
                material: Material::None,
            })
            .map_err(scene_error)?;
        Ok(Self { scene, next: 0 })
    }

    /// Donne les surfaces à la carte.
    fn upload(carte: &mut impl Carte) -> Result<(), RenduError> {
        carte.upload(
            SurfaceId::system(0),
            premiere::WIDTH,
            premiere::HEIGHT,
            &premiere::pixels(),
        )?;
        Ok(())
    }

    /// Passe sur une carte neuve de même taille (la précédente est perdue) :
    /// ses surfaces y sont téléversées, et l'image suivante refait tout
    /// l'écran.
    ///
    /// # Errors
    ///
    /// Celles de la carte.
    pub fn repaint(&mut self, carte: &mut impl Carte) -> Result<(), RenduError> {
        Self::upload(carte)?;
        self.scene.repaint();
        Ok(())
    }

    /// Le rang de la prochaine image ; la suite recommence après la
    /// dernière.
    #[must_use]
    pub const fn next(&self) -> u32 {
        self.next
    }

    /// Compose l'image suivante. Refusée, elle reste la suivante.
    ///
    /// # Errors
    ///
    /// Celles de la carte et du planificateur.
    pub fn draw(&mut self, carte: &mut impl Carte) -> Result<Image, RenduError> {
        self.arrange().map_err(scene_error)?;
        let frame = self.scene.frame();
        let stats = render(carte, &frame)?;
        self.scene.done();
        self.next = self.next.saturating_add(1) % IMAGES;
        let zones: Vec<Rect> = frame.passes.iter().map(|pass| pass.clip).collect();
        let zone = zones.iter().fold(Rect::default(), |all, z| all.union(z));
        Ok(Image { stats, zone })
    }

    /// Met les couches où l'image suivante les veut.
    fn arrange(&mut self) -> Result<(), opale_scene::SceneError> {
        self.scene
            .set_rect(WINDOW, place(self.scene.screen(), self.next))
    }
}
