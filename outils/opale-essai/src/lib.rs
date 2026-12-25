//! Scènes au hasard et composition de référence.
//!
//! Les mêmes scènes, tirées des mêmes graines, servent à juger la carte
//! logicielle (essais d'`opale-rendu`) et la carte réelle (banc) : après
//! chaque pas, l'écran de la carte est comparé à une composition simple de
//! toute la scène, écrite ici à part, sans rien reprendre du planificateur
//! ni d'une carte.

use opale_rendu::{Carte, render};
use opale_scene::registre::{Bornes, ClientId, Registre};
use opale_scene::{
    Content, Layer, LayerId, Material, Reach, Rect, Scene, Shadow, Source, SurfaceId,
};
use std::collections::BTreeMap;

/// Générateur déterministe (xorshift64*).
pub struct Rng(u64);

impl Rng {
    /// Un générateur de cette graine.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    #[allow(clippy::should_implement_trait)] // un tirage, pas un itérateur
    /// Le mot suivant.
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Un entier sous la borne.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    /// Un entier entre les deux bornes, comprises.
    pub fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.below((high - low + 1) as u64) as i32
    }
}

/// La graine de la scène de ce rang : les mêmes pour toutes les cartes.
#[must_use]
pub fn seed(rank: u64) -> u64 {
    0x9E37_79B9_7F4A_7C15u64.wrapping_mul(rank + 1)
}

/// Une couleur prémultipliée au hasard, souvent opaque ou transparente.
pub fn colour(rng: &mut Rng) -> u32 {
    let a = match rng.below(4) {
        0 => 255,
        1 => 0,
        _ => rng.below(256) as u32,
    };
    let mut channel = || (rng.below(256) as u32 * a + 127) / 255;
    a << 24 | channel() << 16 | channel() << 8 | channel()
}

/// Les surfaces données aux cartes : largeur, hauteur, pixels.
pub type Surfaces = BTreeMap<u32, (u32, u32, Vec<u32>)>;

/// « Source par-dessus », canal par canal, en entiers, écrit à part.
fn mix(src: u32, opacity: u8, dst: u32) -> u32 {
    let mut mixed = 0u32;
    let alpha = ((src >> 24) * u32::from(opacity) + 127) / 255;
    for shift in [0, 8, 16, 24] {
        let s = ((src >> shift & 0xFF) * u32::from(opacity) + 127) / 255;
        let d = dst >> shift & 0xFF;
        mixed |= (s + (d * (255 - alpha) + 127) / 255).min(255) << shift;
    }
    mixed
}

/// La composition simple de toute la scène : le fond, puis chaque couche de
/// l'arrière vers l'avant, sur tout l'écran.
#[must_use]
pub fn reference(scene: &Scene, surfaces: &Surfaces) -> Vec<u32> {
    let screen = scene.screen();
    let (w, h) = (i64::from(screen.w), i64::from(screen.h));
    let mut out = vec![scene.background(); (w * h) as usize];
    // La bande de confiance : les lignes du haut, où rien d'une application
    // ne se voit. Écrit à part de la scène, d'après la seule hauteur.
    let band = i64::from(scene.trust_band().h);
    // Les verres floutés : ceux qui se voient, deux au plus par client et
    // huit en tout. Recompté ici sans rien demander à la scène.
    let mut owners: Vec<Option<ClientId>> = Vec::new();
    // Ce qui se voit d'une couche, en coordonnées closes ; `None` si rien.
    let seen = |layer: &Layer| {
        let top = if layer.system { 0 } else { band };
        let (x0, y0) = (
            i64::from(layer.rect.x).max(0),
            i64::from(layer.rect.y).max(top),
        );
        let x1 = (i64::from(layer.rect.x) + i64::from(layer.rect.w)).min(w);
        let y1 = (i64::from(layer.rect.y) + i64::from(layer.rect.h)).min(h);
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    };
    for (rank, layer) in scene.layers().iter().enumerate() {
        let top = if layer.system { 0 } else { band };
        shade(&mut out, (w, h), top, layer);
        if layer.material == Material::Blur && layer.opacity != 0 {
            // Ce qui se voit du verre : dans l'écran, sous la bande.
            if let Some((x0, y0, x1, y1)) = seen(layer) {
                // Caché : une couche devant lui, un aplat opaque à pleine
                // opacité, le recouvre en entier.
                let hidden = scene.layers().iter().skip(rank + 1).any(|above| {
                    above.opacity == 255
                        && matches!(above.content, Content::Fill(c) if c >> 24 == 0xFF)
                        && seen(above).is_some_and(|(a0, b0, a1, b1)| {
                            a0 <= x0 && b0 <= y0 && a1 >= x1 && b1 >= y1
                        })
                });
                let owner = layer.id.owner();
                let held = owners.iter().filter(|o| **o == owner).count();
                if !hidden && held < 2 && owners.len() < 8 {
                    owners.push(owner);
                    frost(&mut out, screen, (x0, y0, x1 - 1, y1 - 1));
                }
            }
        }
        for y in top..h {
            for x in 0..w {
                let (lx, ly) = (x - i64::from(layer.rect.x), y - i64::from(layer.rect.y));
                if lx < 0
                    || ly < 0
                    || lx >= i64::from(layer.rect.w)
                    || ly >= i64::from(layer.rect.h)
                {
                    continue;
                }
                let texel = match layer.content {
                    Content::Fill(color) => Some(color),
                    Content::Surface(id) => match surfaces.get(&id.raw()) {
                        Some((sw, sh, pixels)) if lx < i64::from(*sw) && ly < i64::from(*sh) => {
                            Some(pixels[(ly * i64::from(*sw) + lx) as usize])
                        }
                        _ => None,
                    },
                };
                let at = (y * w + x) as usize;
                out[at] = match (layer.system, texel) {
                    // Rien ne se voit à travers une couche du système : sa
                    // couleur sans son alpha, ou du noir là où elle n'a rien.
                    (true, texel) => texel.unwrap_or(0) | 0xFF00_0000,
                    (false, Some(src)) => mix(src, layer.opacity, out[at]),
                    (false, None) => continue,
                };
            }
        }
    }
    out
}

/// L'ombre d'une couche, écrite à part, en flottants : du noir partout hors
/// du rectangle de la couche, sous la ligne `top`.
fn shade(out: &mut [u32], (w, h): (i64, i64), top: i64, layer: &Layer) {
    let Some(shadow) = layer.shadow else { return };
    if layer.rect.w == 0 || layer.rect.h == 0 {
        return;
    }
    let reach = match shadow.reach {
        Reach::Short => 16.0,
        Reach::Medium => 32.0,
        Reach::Long => 64.0,
    };
    let strength = (f64::from(shadow.strength) * f64::from(layer.opacity) / 255.0).round();
    // Distance signée au bord le plus proche, en portées, de −1/2 à 1/2.
    let soft = |at: i64, size: u32| {
        let near = at.min(i64::from(size) - 1 - at) as f64;
        let t = (near / reach + 0.5).clamp(0.0, 1.0);
        (t * t * (3.0 - 2.0 * t) * 256.0 + 0.5).floor() / 256.0
    };
    for y in top..h {
        let own_y = y - i64::from(layer.rect.y);
        for x in 0..w {
            let own_x = x - i64::from(layer.rect.x);
            let inside = (0..i64::from(layer.rect.w)).contains(&own_x)
                && (0..i64::from(layer.rect.h)).contains(&own_y);
            if inside {
                continue;
            }
            let dark =
                soft(own_x, layer.rect.w) * soft(own_y - i64::from(shadow.drop), layer.rect.h);
            let alpha = (strength * dark + 0.5).floor() as u32;
            let at = (y * w + x) as usize;
            out[at] = mix(alpha << 24, 255, out[at]);
        }
    }
}

/// Une ombre au hasard ; une fois sur deux, aucune.
fn shadow(rng: &mut Rng) -> Option<Shadow> {
    let reach = match rng.below(6) {
        0 => Reach::Short,
        1 => Reach::Medium,
        2 => Reach::Long,
        _ => return None,
    };
    Some(Shadow {
        strength: rng.below(256) as u8,
        reach,
        drop: rng.below(20) as u8,
    })
}

/// Le verre dépoli, écrit à part : ce que l'image porte dans la partie
/// visible du rectangle (bords compris, donnés par l'appelant) est flouté en trois tours, points écartés de 1, 2 puis 4 pixels, de deux passes de neuf points (le long
/// des lignes, puis des colonnes), chacune arrondie au plus proche ; les
/// voisins hors du rectangle visible sont ceux de son bord.
fn frost(out: &mut [u32], screen: Rect, (left, top, right, bottom): (i64, i64, i64, i64)) {
    const WEIGHTS: [u32; 9] = [1, 8, 28, 56, 69, 56, 28, 8, 1];
    let rounds = [1, 2, 4].map(|spread| [(spread, true), (spread, false)]);
    for (spread, rows) in rounds.into_iter().flatten() {
        let before = out.to_vec();
        for y in top..=bottom {
            for x in left..=right {
                let mut pixel = 0u32;
                for shift in [0, 8, 16, 24] {
                    let mut sum = 0u32;
                    for (k, weight) in (-4i64..).zip(WEIGHTS) {
                        let (sx, sy) = if rows {
                            ((x + k * spread).clamp(left, right), y)
                        } else {
                            (x, (y + k * spread).clamp(top, bottom))
                        };
                        sum += weight
                            * (before[(sy * i64::from(screen.w) + sx) as usize] >> shift & 0xFF);
                    }
                    pixel |= ((sum + 127) / 255) << shift;
                }
                out[(y * i64::from(screen.w) + x) as usize] = pixel;
            }
        }
    }
}

fn rect(rng: &mut Rng, screen: Rect) -> Rect {
    Rect::new(
        rng.between(-8, screen.w as i32 + 4),
        rng.between(-8, screen.h as i32 + 4),
        rng.below(u64::from(screen.w) + 8) as u32,
        rng.below(u64::from(screen.h) + 8) as u32,
    )
}

/// Une scène au hasard qui évolue pas à pas.
pub struct Campagne {
    rng: Rng,
    /// La scène.
    pub scene: Scene,
    /// Les surfaces données à la carte.
    pub surfaces: Surfaces,
    next: u32,
    /// Rang de la prochaine surface du système.
    system: u32,
    /// La seule fabrique des identifiants d'application.
    registre: Registre,
    /// Une surface d'application que personne ne montre : ce qu'une couche
    /// du système tente parfois d'afficher.
    foreign: SurfaceId,
}

impl Campagne {
    /// La scène de cette graine ; la taille de l'écran en découle (de 1 à
    /// 48 pixels de côté, une fois sur quatre jusqu'à 160).
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let side = if rng.below(4) == 0 { 160 } else { 48 };
        let (w, h) = (1 + rng.below(side) as u32, 1 + rng.below(side) as u32);
        let mut scene = Scene::new(w, h, colour(&mut rng));
        // Une scène sur deux a d'emblée une bande de confiance.
        if rng.below(2) == 0 {
            let rows = rng.below(u64::from(h).min(12) + 1) as u32;
            // Dans l'écran par construction.
            let _ = scene.set_trust_band(rows);
        }
        let mut registre = Registre::new(Bornes {
            surfaces: usize::MAX,
            surfaces_per_client: usize::MAX,
            layers: usize::MAX,
            layers_per_client: usize::MAX,
        });
        // Un registre neuf ne refuse pas sa première surface ; à défaut, la
        // surface du système de rang le plus haut, que rien n'emploie.
        let foreign = registre
            .open(ClientId(u32::MAX), 0)
            .unwrap_or(SurfaceId::system(u32::MAX));
        Self {
            rng,
            scene,
            surfaces: Surfaces::new(),
            next: 0,
            system: 0,
            registre,
            foreign,
        }
    }

    /// Donne à la carte et au témoin une surface neuve, de taille au hasard
    /// (parfois plus petite que sa couche). Une fois sur huit ses pixels ne
    /// sont pas prémultipliés : un client n'est pas cru sur parole.
    fn upload(&mut self, carte: &mut impl Carte, id: SurfaceId) -> Result<(), String> {
        let (w, h) = (1 + self.rng.below(40) as u32, 1 + self.rng.below(40) as u32);
        let raw = self.rng.below(8) == 0;
        let pixels: Vec<u32> = (0..w * h)
            .map(|_| {
                if raw {
                    self.rng.next() as u32
                } else {
                    colour(&mut self.rng)
                }
            })
            .collect();
        carte
            .upload(id, w, h, &pixels)
            .map_err(|e| format!("téléversement refusé : {e:?}"))?;
        self.surfaces.insert(id.raw(), (w, h, pixels));
        Ok(())
    }

    /// Un pas : la scène change (ou non), la carte reçoit les surfaces
    /// neuves. Rien n'est encore rendu.
    pub fn step(&mut self, carte: &mut impl Carte) -> Result<(), String> {
        let scene_error = |e| format!("la scène refuse un pas : {e:?}");
        let ids: Vec<LayerId> = self.scene.layers().iter().map(|l| l.id).collect();
        let pick = |rng: &mut Rng| ids[rng.below(ids.len() as u64) as usize];
        match self.rng.below(if ids.is_empty() { 1 } else { 10 }) {
            0 | 1 => {
                self.next += 1;
                // Une fois sur six, une couche du système : opaque, et ses
                // surfaces sont du système (les huit premières seulement :
                // la carte n'en garde pas plus). Sinon la couche est à l'un
                // de six clients, et ses identifiants viennent du
                // registre.
                let system = self.rng.below(6) == 0;
                // Une couche d'application sur cinq est un verre dépoli ;
                // les verres sont à deux clients seulement, pour que leur
                // part de flou soit souvent dépassée.
                let glass = !system && self.rng.below(5) == 0;
                let client = ClientId(self.rng.below(if glass { 2 } else { 6 }) as u32);
                let registre_error = |e| format!("le registre refuse : {e:?}");
                let id = if system {
                    LayerId::system(self.next)
                } else {
                    self.registre
                        .open_layer(client, self.next)
                        .map_err(registre_error)?
                };
                let content = if self.rng.below(2) == 0 {
                    let color = colour(&mut self.rng);
                    Content::Fill(if system { color | 0xFF00_0000 } else { color })
                } else {
                    let surface = if system {
                        let surface = SurfaceId::system(self.system % 8);
                        self.system += 1;
                        surface
                    } else {
                        self.registre
                            .open(client, self.next)
                            .map_err(registre_error)?
                    };
                    // Une fois sur huit, une surface que la carte n'a pas.
                    if self.rng.below(8) != 0 {
                        self.upload(carte, surface)?;
                    }
                    Content::Surface(surface)
                };
                let opacity = if system || self.rng.below(2) == 0 {
                    255
                } else {
                    self.rng.below(256) as u8
                };
                let rect = rect(&mut self.rng, self.scene.screen());
                let material = if glass {
                    Material::Blur
                } else {
                    Material::None
                };
                // Une fois sur six, s'il y a un verre : la couche neuve est
                // un aplat opaque posé exactement sur lui. Le verre caché
                // sort du compte des flous, un autre peut prendre sa part.
                let shadow = shadow(&mut self.rng);
                let glasses: Vec<Rect> = self
                    .scene
                    .layers()
                    .iter()
                    .filter(|l| l.material == Material::Blur)
                    .map(|l| l.rect)
                    .collect();
                let cover = if !glasses.is_empty() && self.rng.below(6) == 0 {
                    Some(glasses[self.rng.below(glasses.len() as u64) as usize])
                } else {
                    None
                };
                let layer = match cover {
                    Some(rect) => Layer {
                        id,
                        rect,
                        content: Content::Fill(colour(&mut self.rng) | 0xFF00_0000),
                        opacity: 255,
                        system,
                        material: Material::None,
                        shadow,
                    },
                    None => Layer {
                        id,
                        rect,
                        content,
                        opacity,
                        system,
                        material,
                        shadow,
                    },
                };
                // Une fois sur huit, d'abord la même couche avec la marque
                // inverse de son identifiant : toujours refusée.
                if self.rng.below(8) == 0 {
                    let forged = Layer {
                        system: !system,
                        material: Material::None,
                        opacity: 255,
                        content: Content::Fill(0xFF00_0000),
                        ..layer
                    };
                    match self.scene.push(forged) {
                        Err(opale_scene::SceneError::ForeignLayer) => {}
                        other => return Err(format!("couche étrangère admise : {other:?}")),
                    }
                }
                self.scene.push(layer).map_err(scene_error)
            }
            2 => {
                let (id, rect) = (
                    pick(&mut self.rng),
                    rect(&mut self.rng, self.scene.screen()),
                );
                self.scene.set_rect(id, rect).map_err(scene_error)
            }
            3 => {
                let (id, opacity) = (pick(&mut self.rng), self.rng.below(256) as u8);
                // Refusé pour une couche du système : rien ne change alors.
                match self.scene.set_opacity(id, opacity) {
                    Ok(()) | Err(opale_scene::SceneError::SystemLayerMustBeOpaque) => Ok(()),
                    Err(e) => Err(scene_error(e)),
                }
            }
            4 => self.scene.raise(pick(&mut self.rng)).map_err(scene_error),
            5 => self
                .scene
                .remove(pick(&mut self.rng))
                .map(|_| ())
                .map_err(scene_error),
            6 => {
                let (id, fill) = (pick(&mut self.rng), Content::Fill(colour(&mut self.rng)));
                // Une fois sur quatre, une application tente de montrer une
                // surface du système (ou le système une surface
                // d'application) : toujours refusé, rien ne change.
                if self.rng.below(4) == 0 {
                    let system = self.scene.layers().iter().any(|l| l.id == id && l.system);
                    let foreign = if system {
                        self.foreign
                    } else {
                        SurfaceId::system(0)
                    };
                    return match self.scene.set_content(id, Content::Surface(foreign)) {
                        Err(opale_scene::SceneError::ForeignSurface) => Ok(()),
                        other => Err(format!("surface étrangère admise : {other:?}")),
                    };
                }
                // Refusé si la couche est du système et l'aplat translucide.
                match self.scene.set_content(id, fill) {
                    Ok(()) | Err(opale_scene::SceneError::SystemLayerMustBeOpaque) => Ok(()),
                    Err(e) => Err(scene_error(e)),
                }
            }
            7 => {
                // Le client redessine sa surface : nouveaux pixels, et la
                // couche entière abîmée.
                let id = pick(&mut self.rng);
                let layer = *self
                    .scene
                    .layers()
                    .iter()
                    .find(|l| l.id == id)
                    .ok_or("couche perdue")?;
                let Content::Surface(surface) = layer.content else {
                    return Ok(());
                };
                let known = self.surfaces.get(&surface.raw()).map(|(w, h, _)| (*w, *h));
                match known {
                    // Une fois sur deux, seule une zone de la surface
                    // change : elle seule est donnée à la carte, et abîmée.
                    Some((w, h)) if self.rng.below(2) == 0 => {
                        let x = self.rng.below(u64::from(w)) as u32;
                        let y = self.rng.below(u64::from(h)) as u32;
                        let pw = 1 + self.rng.below(u64::from(w - x)) as u32;
                        let ph = 1 + self.rng.below(u64::from(h - y)) as u32;
                        let part: Vec<u32> = (0..pw * ph).map(|_| colour(&mut self.rng)).collect();
                        let zone = Rect::new(x as i32, y as i32, pw, ph);
                        carte
                            .update(surface, zone, &part)
                            .map_err(|e| format!("mise à jour refusée : {e:?}"))?;
                        if let Some((_, _, pixels)) = self.surfaces.get_mut(&surface.raw()) {
                            for (i, value) in part.iter().enumerate() {
                                let (col, row) = (i as u32 % pw, i as u32 / pw);
                                pixels[((y + row) * w + x + col) as usize] = *value;
                            }
                        }
                        self.scene.damage(id, zone).map_err(scene_error)?;
                    }
                    _ => {
                        self.upload(carte, surface)?;
                        self.scene
                            .damage(id, Rect::new(0, 0, layer.rect.w, layer.rect.h))
                            .map_err(scene_error)?;
                    }
                }
                Ok(())
            }
            8 if self.rng.below(3) == 0 => {
                let (id, shadow) = (pick(&mut self.rng), shadow(&mut self.rng));
                self.scene.set_shadow(id, shadow).map_err(scene_error)
            }
            8 => {
                // Le matériau change ; refusé pour une couche du système.
                let id = pick(&mut self.rng);
                let material = if self.rng.below(2) == 0 {
                    Material::Blur
                } else {
                    Material::None
                };
                match self.scene.set_material(id, material) {
                    Ok(()) | Err(opale_scene::SceneError::SystemLayerMustBeOpaque) => Ok(()),
                    Err(e) => Err(scene_error(e)),
                }
            }
            // Une fois sur deux, la bande de confiance change (une fois sur
            // trois elle disparaît) ; sinon rien ne change, et l'image doit
            // être vide.
            _ if self.rng.below(2) == 0 => {
                let rows = match self.rng.below(3) {
                    0 => 0,
                    _ => self.rng.below(u64::from(self.scene.screen().h) + 1) as u32,
                };
                self.scene.set_trust_band(rows).map_err(scene_error)
            }
            _ => Ok(()),
        }
    }
}

/// Ce qu'une scène a coûté.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bilan {
    /// Pas joués.
    pub steps: u32,
    /// Pas sans rien à rendre.
    pub idle: u32,
    /// Pixels recomposés par la carte.
    pub drawn: u64,
    /// Pixels qu'aurait coûté un rendu de tout l'écran à chaque pas.
    pub full: u64,
    /// Plus grand écart d'un canal à la référence (0 : identique).
    pub worst: u32,
    /// Flous joués.
    pub blurs: u64,
    /// Pixels floutés.
    pub blurred: u64,
    /// Tirages d'ombre joués.
    pub shadows: u64,
    /// Tirages translucides joués (opacité entre 1 et 254, ou aplat
    /// translucide).
    pub translucent: u64,
}

/// Joue une scène de `steps` pas sur une carte et compare, après chaque pas,
/// les pixels de la carte (`pixels`) à la composition de référence. Un
/// canal qui s'écarte de plus de `tolerance` arrête la scène.
pub fn play<C: Carte>(
    seed: u64,
    steps: u32,
    tolerance: u32,
    make: impl FnOnce(u32, u32) -> Result<C, String>,
    mut pixels: impl FnMut(&mut C) -> Result<Vec<u32>, String>,
) -> Result<(Bilan, C), String> {
    let mut campagne = Campagne::new(seed);
    let screen = campagne.scene.screen();
    let mut carte = make(screen.w, screen.h)?;
    let mut bilan = Bilan::default();
    for step in 0..steps {
        let context = |e: String| format!("graine {seed}, pas {step} : {e}");
        campagne.step(&mut carte).map_err(context)?;
        let damaged = campagne.scene.is_damaged();
        let frame = campagne.scene.frame();
        let stats =
            render(&mut carte, &frame).map_err(|e| context(format!("rendu refusé : {e:?}")))?;
        if !damaged && stats != opale_rendu::Stats::default() {
            return Err(context("la carte a été touchée au repos".to_owned()));
        }
        campagne.scene.done();
        bilan.steps += 1;
        bilan.idle += u32::from(!damaged);
        bilan.full += u64::from(screen.w) * u64::from(screen.h);
        bilan.drawn += stats.pixels;
        for draw in frame.passes.iter().flat_map(|p| &p.draws) {
            match draw.source {
                Source::Blur => {
                    bilan.blurs += 1;
                    bilan.blurred += u64::from(draw.dst.w) * u64::from(draw.dst.h);
                }
                Source::Shadow { .. } => bilan.shadows += 1,
                Source::Surface { opacity, .. } if (1..255).contains(&opacity) => {
                    bilan.translucent += 1;
                }
                Source::Fill(color) if (1..255).contains(&(color >> 24)) => {
                    bilan.translucent += 1;
                }
                _ => {}
            }
        }
        let got = pixels(&mut carte).map_err(context)?;
        let expected = reference(&campagne.scene, &campagne.surfaces);
        if got.len() != expected.len() {
            return Err(context(format!(
                "{} pixels relus pour {} attendus",
                got.len(),
                expected.len()
            )));
        }
        for (at, (a, b)) in got.iter().zip(&expected).enumerate() {
            let gap = (0..4)
                .map(|c| (a >> (8 * c) & 0xFF).abs_diff(b >> (8 * c) & 0xFF))
                .max()
                .unwrap_or(0);
            bilan.worst = bilan.worst.max(gap);
            if gap > tolerance {
                let (x, y) = (at as u32 % screen.w, at as u32 / screen.w);
                return Err(context(format!(
                    "pixel ({x}, {y}) rendu {a:08x}, attendu {b:08x} ; image demandée : {frame:?}"
                )));
            }
        }
    }
    Ok((bilan, carte))
}
