//! Le bureau d'essai : une suite d'images composées par la même carte,
//! chacune ne refaisant que ce qui a changé depuis la précédente.
//!
//! La scène a ce qu'a un bureau, dans l'ordre de Jaspe : un fond, trois
//! fenêtres de trois applications (deux opaques, une translucide, une qui
//! sort de l'écran), puis le système devant tout : le panneau, et par
//! moments une invite. Les fenêtres et l'invite portent une ombre ; la
//! fenêtre translucide est un verre dépoli. D'une image à l'autre : une fenêtre se déplace, une
//! autre passe devant, une ligne change dans la troisième, l'invite
//! paraît, une fenêtre pâlit et passe devant les autres, **sous**
//! l'invite.
//!
//! La suite est la même partout : `opaled` la joue sur Silex, le banc de
//! l'hôte sur la carte de la machine, et la carte logicielle donne la
//! référence. Une image ne dépend que de son rang.

use alloc::vec::Vec;
use opale_rendu::{Carte, CarteError, RenduError, Stats, render};
use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{Content, Layer, LayerId, Material, Reach, Rect, Scene, Shadow, SurfaceId};

/// Images de la suite.
pub const IMAGES: u32 = 6;

/// Une image composée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image {
    /// Ce qu'elle a coûté.
    pub stats: Stats,
    /// Le rectangle qui contient tout ce qui a changé à l'écran.
    pub zone: Rect,
}

/// Ce qu'une surface montre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Wallpaper,
    Files,
    Notes,
    Terminal,
    Panel,
    Prompt,
}

/// Le fond et les fenêtres, dans l'ordre de leurs clients.
const APPS: [Look; 4] = [Look::Wallpaper, Look::Files, Look::Notes, Look::Terminal];
/// Les couches du système, dans l'ordre de leurs rangs.
const PANEL: u32 = 0;
const PROMPT: u32 = 1;

/// Le bureau d'essai, entre deux images.
pub struct Bureau {
    scene: Scene,
    /// Couche et surface de chacun d'[`APPS`].
    apps: [(LayerId, SurfaceId); 4],
    /// La ligne du terminal est allumée dans sa surface.
    lit: bool,
    next: u32,
}

/// L'ombre de cette couche : les fenêtres et l'invite en portent une, le
/// fond et le panneau non.
const fn shadow(look: Look) -> Option<Shadow> {
    let (strength, drop) = match look {
        Look::Wallpaper | Look::Panel => return None,
        Look::Files | Look::Notes | Look::Terminal => (120, 10),
        Look::Prompt => (170, 14),
    };
    Some(Shadow {
        strength,
        reach: Reach::Long,
        drop,
    })
}

/// Une couche refusée par la scène : le bureau est mal fait.
fn scene_error<E>(_: E) -> RenduError {
    RenduError::Carte(CarteError::Bounds)
}

/// Largeur du panneau, haut de la barre d'une fenêtre, haut d'une ligne.
const PANEL_WIDTH: u32 = 56;
const BAR: u32 = 28;
const ROW: u32 = 18;

/// Tant de millièmes d'une longueur.
const fn part(length: u32, thousandths: u32) -> u32 {
    length.saturating_mul(thousandths) / 1000
}

/// La ligne du terminal qui change, dans le repère de sa surface.
fn line(screen: Rect) -> Rect {
    let size = place(Look::Terminal, screen, 0);
    let top = i32::try_from(BAR.saturating_add(ROW * 2)).unwrap_or(0);
    let rect = Rect::new(0, top, size.w, ROW);
    rect.intersect(&Rect::new(0, 0, size.w, size.h))
}

/// Où est cette couche à cette image. Sa taille ne change jamais.
fn place(look: Look, screen: Rect, rank: u32) -> Rect {
    let (x, y, w, h) = match look {
        Look::Wallpaper => (0, 0, 1000, 1000),
        Look::Panel => return Rect::new(0, 0, PANEL_WIDTH.min(screen.w), screen.h),
        Look::Prompt => (330, 340, 340, 300),
        Look::Files => (110, 90, 440, 560),
        Look::Notes if rank == 0 => (480, 170, 380, 460),
        Look::Notes => (380, 300, 380, 460),
        // Il dépasse à droite et en bas ; à la dernière image, il passe
        // sous l'invite.
        Look::Terminal if rank == 5 => (600, 520, 420, 600),
        Look::Terminal => (770, 520, 420, 600),
    };
    let at = |length, thousandths| i32::try_from(part(length, thousandths)).unwrap_or(0);
    Rect::new(
        at(screen.w, x),
        at(screen.h, y),
        part(screen.w, w).max(1),
        part(screen.h, h).max(1),
    )
}

/// Les fenêtres à cette image, de l'arrière vers l'avant (rangs dans
/// [`APPS`], sans le fond).
const fn order(rank: u32) -> [usize; 3] {
    match rank {
        0 | 1 => [3, 1, 2],
        2..=4 => [3, 2, 1],
        _ => [2, 1, 3],
    }
}

/// L'opacité de cette couche à cette image.
fn opacity(look: Look, rank: u32) -> u8 {
    if look == Look::Terminal && rank == 5 {
        170
    } else {
        255
    }
}

/// `from` vers `to`, `step` sur 255, canal par canal ; opaque.
fn blend(from: u32, to: u32, step: u32) -> u32 {
    let step = step.min(255);
    let mut out = [0_u8; 4];
    let ends = from.to_le_bytes().into_iter().zip(to.to_le_bytes());
    for (slot, (a, b)) in out.iter_mut().zip(ends) {
        let sum = u32::from(a)
            .saturating_mul(255_u32.saturating_sub(step))
            .saturating_add(u32::from(b).saturating_mul(step));
        *slot = u8::try_from(sum / 255).unwrap_or(u8::MAX);
    }
    u32::from_le_bytes(out) | 0xFF00_0000
}

/// Le fond : un dégradé en biais, et de larges facettes.
fn wallpaper(size: Rect, x: u32, y: u32) -> u32 {
    let whole = size.w.saturating_add(size.h).max(1);
    let along = x.saturating_add(y).saturating_mul(255);
    let along = along.checked_div(whole).unwrap_or(0);
    let base = blend(0xFF2B_5876, 0xFFE8_A87C, along);
    let facet = (x.saturating_add(y.saturating_mul(2)) / 160) % 3;
    blend(base, 0xFFFF_FFFF, facet.saturating_mul(14))
}

/// Une ligne de « texte » : des mots de longueurs inégales.
fn written(x: u32, y: u32, width: u32) -> bool {
    let (row, inside) = (y / ROW, y % ROW);
    let word = x / 8;
    let end = 12_u32.saturating_add(row.saturating_mul(37) % 23);
    (6..12).contains(&inside)
        && x >= 16
        && x < width.saturating_sub(16)
        && word < end
        && word.saturating_mul(7).saturating_add(row.saturating_mul(5)) % 6 != 0
}

/// Le pixel `(x, y)` d'une fenêtre : cadre, barre et ses trois pastilles,
/// corps et lignes ; `alpha` est celui du corps.
fn window(size: Rect, x: u32, y: u32, [bar, body, ink]: [u32; 3], alpha: u8) -> u32 {
    let edge = x == 0 || y == 0 || x.saturating_add(1) == size.w || y.saturating_add(1) == size.h;
    if edge {
        return blend(bar, 0xFFFF_FFFF, 60);
    }
    if y < BAR {
        let right = size.w.saturating_sub(x);
        let dot = (9..19).contains(&y) && right < 70 && (right % 20) < 10 && right >= 10;
        return if dot { ink } else { bar };
    }
    if written(x, y.saturating_sub(BAR), size.w) {
        return ink;
    }
    opale_scene::scale(body, alpha)
}

/// Le pixel `(x, y)` de cette surface (`0xAARRGGBB` prémultiplié).
fn texel(look: Look, size: Rect, (x, y): (u32, u32), lit: bool) -> u32 {
    match look {
        Look::Wallpaper => wallpaper(size, x, y),
        Look::Files => window(size, x, y, [0xFF3A_4A5C, 0xFFF2_F4F7, 0xFF5B_6B7D], 255),
        Look::Notes => window(size, x, y, [0xFF6B_4E71, 0xFFFF_F6E5, 0xFF4A_3550], 150),
        Look::Terminal => {
            let body = if lit { 0xFF2E_7D5B } else { 0xFF14_1B22 };
            window(size, x, y, [0xFF26_323E, body, 0xFF9A_E6B4], 255)
        }
        Look::Panel => {
            let button = (12..44).contains(&x) && y % 48 >= 12 && y % 48 < 44 && y / 48 < 6;
            if button { 0xFF8F_B8C9 } else { 0xFF1C_2630 }
        }
        Look::Prompt => window(size, x, y, [0xFFB5_4A3A, 0xFFFF_FFFF, 0xFF8A_2F22], 255),
    }
}

/// Les pixels de `zone` de cette surface, ligne par ligne.
fn paint(look: Look, size: Rect, zone: Rect, lit: bool) -> Vec<u32> {
    let (left, top) = (zone.x.unsigned_abs(), zone.y.unsigned_abs());
    (top..top.saturating_add(zone.h))
        .flat_map(|y| (left..left.saturating_add(zone.w)).map(move |x| (x, y)))
        .map(|at| texel(look, size, at, lit))
        .collect()
}

impl Bureau {
    /// Pose le bureau sur cette carte : ses surfaces y sont téléversées.
    ///
    /// # Errors
    ///
    /// Celles de la carte et du planificateur.
    pub fn new(carte: &mut impl Carte) -> Result<Self, RenduError> {
        let (width, height) = carte.size();
        // Un registre de surfaces et de couches, comme en tiendra le
        // service : un client par fenêtre, et le fond à celui du bureau.
        let mut registre = Registre::new(Bornes {
            surfaces: APPS.len(),
            surfaces_per_client: 1,
            layers: APPS.len(),
            layers_per_client: 1,
        });
        let mut apps = [(LayerId::system(0), SurfaceId::system(0)); 4];
        for (client, slot) in (0..).map(ClientId).zip(&mut apps) {
            *slot = (
                registre.open_layer(client, 0).map_err(scene_error)?,
                registre.open(client, 0).map_err(scene_error)?,
            );
        }
        let mut bureau = Self {
            scene: Scene::new(width, height, 0),
            apps,
            lit: false,
            next: 0,
        };
        bureau.upload(carte)?;
        for (look, (id, surface)) in APPS.into_iter().zip(apps) {
            bureau.push(id, surface, look)?;
        }
        bureau.push_system(PANEL, Look::Panel)?;
        Ok(bureau)
    }

    /// Pose une couche opaque, sa surface dedans.
    fn push(&mut self, id: LayerId, surface: SurfaceId, look: Look) -> Result<(), RenduError> {
        let rect = place(look, self.scene.screen(), 0);
        self.scene
            .push(Layer {
                id,
                rect,
                content: Content::Surface(surface),
                opacity: 255,
                system: id.is_system(),
                material: if look == Look::Notes {
                    Material::Blur
                } else {
                    Material::None
                },
                shadow: shadow(look),
            })
            .map_err(scene_error)
    }

    fn push_system(&mut self, rank: u32, look: Look) -> Result<(), RenduError> {
        self.push(LayerId::system(rank), SurfaceId::system(rank), look)
    }

    /// Donne les surfaces à la carte.
    fn upload(&self, carte: &mut impl Carte) -> Result<(), RenduError> {
        let apps = APPS.into_iter().zip(self.apps.map(|(_, surface)| surface));
        let system = [
            (Look::Panel, SurfaceId::system(PANEL)),
            (Look::Prompt, SurfaceId::system(PROMPT)),
        ];
        for (look, surface) in apps.chain(system) {
            let size = place(look, self.scene.screen(), 0);
            let whole = Rect::new(0, 0, size.w, size.h);
            let mut pixels = paint(look, size, whole, false);
            if look == Look::Terminal && self.lit {
                pixels = self.terminal(whole);
            }
            carte.upload(surface, size.w, size.h, &pixels)?;
        }
        Ok(())
    }

    /// Les pixels du terminal dans `zone`, sa ligne allumée ou non.
    fn terminal(&self, zone: Rect) -> Vec<u32> {
        let screen = self.scene.screen();
        let size = place(Look::Terminal, screen, 0);
        let line = line(screen);
        let mut pixels = Vec::new();
        for y in zone.y..zone.y.saturating_add_unsigned(zone.h) {
            let row = Rect::new(zone.x, y, zone.w, 1);
            let lit = self.lit && line.contains(&row);
            pixels.extend(paint(Look::Terminal, size, row, lit));
        }
        pixels
    }

    /// Passe sur une carte neuve de même taille (la précédente est perdue) :
    /// ses surfaces y sont téléversées, et l'image suivante refait tout
    /// l'écran.
    ///
    /// # Errors
    ///
    /// Celles de la carte.
    pub fn repaint(&mut self, carte: &mut impl Carte) -> Result<(), RenduError> {
        self.upload(carte)?;
        self.scene.repaint();
        Ok(())
    }

    /// Le rang de la prochaine image ; la suite recommence après la
    /// dernière.
    #[must_use]
    pub const fn next(&self) -> u32 {
        self.next
    }

    /// La scène, telle que la dernière image l'a laissée.
    #[must_use]
    pub const fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Compose l'image suivante. Refusée, elle reste la suivante. Pareille à
    /// la précédente, elle est composée quand même, d'un pixel : sans passe,
    /// la carte ne changerait pas de sortie, et une même sortie porterait deux
    /// images.
    ///
    /// # Errors
    ///
    /// Celles de la carte et du planificateur.
    pub fn draw(&mut self, carte: &mut impl Carte) -> Result<Image, RenduError> {
        self.arrange(carte)?;
        let mut frame = self.scene.frame();
        if frame.passes.is_empty() {
            let [(back, _), ..] = self.apps;
            self.scene
                .damage(back, Rect::new(0, 0, 1, 1))
                .map_err(scene_error)?;
            frame = self.scene.frame();
        }
        let stats = render(carte, &frame)?;
        self.scene.done();
        self.next = self.next.saturating_add(1) % IMAGES;
        let zone = frame
            .passes
            .iter()
            .fold(Rect::default(), |all, pass| all.union(&pass.clip));
        Ok(Image { stats, zone })
    }

    /// Met les couches où l'image suivante les veut.
    fn arrange(&mut self, carte: &mut impl Carte) -> Result<(), RenduError> {
        let (rank, screen) = (self.next, self.scene.screen());
        for (look, (id, _)) in APPS.into_iter().zip(self.apps) {
            self.scene
                .set_rect(id, place(look, screen, rank))
                .and_then(|()| self.scene.set_opacity(id, opacity(look, rank)))
                .map_err(scene_error)?;
        }
        let wanted = order(rank).map(|app| self.apps.get(app).map(|(id, _)| *id));
        let mut windows = self.scene.layers().iter().skip(1).map(|l| Some(l.id));
        if !wanted.iter().all(|id| windows.next() == Some(*id)) {
            for id in wanted.into_iter().flatten() {
                self.scene.raise(id).map_err(scene_error)?;
            }
        }
        // La ligne du terminal s'allume à la quatrième image.
        if self.lit != (rank >= 3) {
            let [.., (layer, surface)] = self.apps;
            let line = line(screen);
            self.lit = rank >= 3;
            // Sur un écran très bas, elle ne tient pas dans la fenêtre.
            if !line.is_empty() {
                let sent = carte.update(surface, line, &self.terminal(line));
                if let Err(refused) = sent {
                    self.lit = !self.lit;
                    return Err(refused.into());
                }
                self.scene.damage(layer, line).map_err(scene_error)?;
            }
        }
        let prompt = LayerId::system(PROMPT);
        let shown = self.scene.layers().iter().any(|l| l.id == prompt);
        match (shown, rank >= 4) {
            (false, true) => self.push_system(PROMPT, Look::Prompt),
            (true, false) => self.scene.remove(prompt).map(|_| ()).map_err(scene_error),
            _ => Ok(()),
        }
    }
}
