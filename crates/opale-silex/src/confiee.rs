//! La scène que le détenteur de l'écran confie à `opaled` : ses surfaces,
//! dont il copie les zones changées par une mémoire de transfert, et ses
//! couches, remplacées d'un bloc.
//!
//! Il les nomme par des **numéros** à lui ; les identifiants de la carte ne
//! sortent jamais d'ici. Tout ce qu'il dit est jugé avant tout effet : un
//! [`Echec::Refus`] n'a rien changé et la séance continue, un
//! [`Echec::Carte`] la finit. Ce qui est dans la mémoire de transfert est
//! copié **une fois**, puis jugé : l'autre côté peut l'écrire au même
//! instant.
//!
//! Ces copies passent par le tas, et ne sont pas effacées ici : celui
//! d'`opaled` met à zéro tout bloc qu'on lui rend (`opale-memoire`), une
//! bande agrandie ou abandonnée sur une erreur comprise.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use opale_rendu::{Abime, Carte, CarteError, Partagee, RenduError, SYSTEM_SURFACES, render};
use opale_scene::registre::{Bornes, ClientId, Registre, RegistreError};
use opale_scene::{
    Content, Layer, LayerId, MAX_LAYERS, Material, Reach, Rect, Rejet, SYSTEM_LAYERS, Scene,
    SceneError, Shadow, SurfaceId,
};

use crate::image::{
    Demande, MAX_SIDE, MOTIF_BUDGET, MOTIF_COUCHE, MOTIF_FORME, MOTIF_MONTREE, MOTIF_NUMERO,
    MOTIF_PARTAGE, MOTIF_PLACES, MOTIF_PROTEGEE, MOTIF_TAILLE, MOTIF_TRANSFERT, unzone,
};

/// Le propriétaire « système ».
pub const SYSTEM: u32 = 0;
/// Octets d'une couche dans la mémoire de transfert.
pub const LAYER_BYTES: usize = 40;
/// Pixels copiés à la fois : ce qu'`opaled` tient d'une surface.
pub const BAND_PIXELS: u32 = 1 << 18;
/// Surfaces partagées à la fois, au plus.
pub const PARTAGES: usize = 16;
/// Zones repeintes qui attendent l'image suivante, au plus.
pub const ABIMES: usize = 64;

/// Ce que la carte peut tenir pour un écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Octets d'une surface, au plus.
    pub surface: u64,
    /// Octets du tampon d'échange : de quoi en copier une, en pages entières.
    pub staging: usize,
    /// Octets que l'ouverture peut prendre : l'écran, son relais, l'échange,
    /// les sorties et l'arrondi de l'hôte.
    pub work: u64,
    /// Octets des surfaces, toutes ensemble, en plus de ce que l'ouverture a
    /// pris.
    pub surfaces: u64,
}

impl Budget {
    /// Pour un écran de cette taille et tant de sorties.
    #[must_use]
    pub fn of(width: u32, height: u32, outputs: u32) -> Self {
        const FLOOR: u64 = 64 << 20;
        const CEILING: u64 = 256 << 20;
        let screen = crate::image::bytes(width, height);
        let surface = screen.max(8 << 20);
        let staging = surface.next_multiple_of(4096);
        let surfaces = screen.saturating_mul(8).clamp(FLOOR, CEILING);
        // Une ligne d'une sortie est arrondie à 256 octets ; chaque image de
        // travail, à ce que l'hôte veut : un seizième de marge.
        let output = u64::from(height).saturating_mul(
            u64::from(width)
                .saturating_mul(4)
                .next_multiple_of(u64::from(opale_vulkan::STRIDE_ALIGN)),
        );
        let work = screen
            .saturating_mul(2)
            .saturating_add(staging)
            .saturating_add(output.saturating_mul(u64::from(outputs)));
        let margin = (work / 16).max(1 << 20);
        Self {
            surface,
            staging: usize::try_from(staging).unwrap_or(usize::MAX),
            work: work.saturating_add(margin),
            surfaces,
        }
    }
}

/// Une mémoire qu'on ne fait que lire, et que l'autre côté peut écrire.
pub trait Lecture {
    /// Sa taille.
    fn bytes(&self) -> u64;
    /// Copie ces octets ; rien s'ils n'y sont pas tous.
    fn read(&self, offset: u64, out: &mut [u8]) -> Option<()>;
}

/// Pourquoi une demande n'est pas faite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Echec {
    /// Refusée, sans effet : un motif du protocole, et le rang de la couche
    /// fautive (0 sinon).
    Refus(u64, u32),
    /// La carte a refusé : la séance finit.
    Carte,
}

const fn refus<T>(motif: u64) -> Result<T, Echec> {
    Err(Echec::Refus(motif, 0))
}

/// Une surface de l'appelant.
#[derive(Debug, Clone, Copy)]
struct Tenue {
    id: SurfaceId,
    owner: u32,
    size: (u32, u32),
    /// Ne se partage jamais.
    protegee: bool,
    /// Peinte par l'appelant lui-même.
    partagee: bool,
}

/// Une couche telle qu'elle est dite.
#[derive(Debug, Clone, Copy)]
struct Dite {
    number: u32,
    owner: u32,
    rect: Rect,
    content: Content,
    opacity: u8,
    material: Material,
    shadow: Option<Shadow>,
}

/// La scène confiée.
pub struct Confiee {
    /// Octets d'une surface, au plus.
    most: u64,
    scene: Scene,
    registre: Registre,
    surfaces: BTreeMap<u32, Tenue>,
    layers: BTreeMap<u32, (u32, LayerId)>,
    /// Les zones repeintes depuis la dernière image, dans l'ordre.
    abimes: Vec<Abime>,
}

impl Confiee {
    /// Rien n'est encore confié ; tout l'écran est à rendre.
    #[must_use]
    pub fn new(width: u32, height: u32, most: u64) -> Self {
        let surfaces = opale_rendu::MAX_SURFACES.saturating_sub(SYSTEM_SURFACES);
        // Le temps d'un remplacement, les couches des deux scènes.
        let layers = MAX_LAYERS.saturating_sub(SYSTEM_LAYERS).saturating_mul(2);
        Self {
            most,
            scene: Scene::new(width, height, 0),
            registre: Registre::new(Bornes {
                surfaces,
                surfaces_per_client: surfaces,
                layers,
                layers_per_client: layers,
            }),
            surfaces: BTreeMap::new(),
            layers: BTreeMap::new(),
            abimes: Vec::new(),
        }
    }

    /// La scène à rendre.
    #[must_use]
    pub const fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Juge cette demande sans rien lire du transfert, de `lent` octets s'il y
    /// en a un, ni rien changer : tout refus qui ne dépend ni du contenu ni de
    /// la carte est ici, et peut donc être dit aussitôt.
    ///
    /// # Errors
    ///
    /// Le motif du refus.
    pub fn juger(&self, lent: Option<u64>, asks: &Demande) -> Result<(), u64> {
        let held = |number| self.surfaces.get(&number).ok_or(MOTIF_NUMERO);
        match *asks {
            Demande::Surface { number, size, .. } => {
                if self.surfaces.contains_key(&number) {
                    return Err(MOTIF_NUMERO);
                }
                if crate::image::bytes(size.0, size.1) > self.most {
                    return Err(MOTIF_TAILLE);
                }
            }
            Demande::Departager(number) => {
                if !held(number)?.partagee {
                    return Err(MOTIF_PARTAGE);
                }
            }
            Demande::Partager(number) => {
                let held = held(number)?;
                if held.protegee {
                    return Err(MOTIF_PROTEGEE);
                }
                if held.partagee {
                    return Err(MOTIF_PARTAGE);
                }
                if self.surfaces.values().filter(|s| s.partagee).count() >= PARTAGES {
                    return Err(MOTIF_PLACES);
                }
            }
            Demande::Update {
                number,
                stride,
                zone,
                offset,
            } => {
                let (held, zone) = (held(number)?, unzone(zone));
                if held.partagee {
                    return Err(MOTIF_PARTAGE);
                }
                if zone.is_empty() || !Rect::new(0, 0, held.size.0, held.size.1).contains(&zone) {
                    return Err(MOTIF_TAILLE);
                }
                let line = u64::from(zone.w).saturating_mul(4);
                if u64::from(stride) < line || !stride.is_multiple_of(4) {
                    return Err(MOTIF_FORME);
                }
                let last = u64::from(stride).saturating_mul(u64::from(zone.h.saturating_sub(1)));
                inside(lent, offset, last.saturating_add(line))?;
            }
            Demande::Forget(number) => {
                let shown = Content::Surface(held(number)?.id);
                if self.scene.layers().iter().any(|l| l.content == shown) {
                    return Err(MOTIF_MONTREE);
                }
            }
            Demande::Scene {
                count,
                band,
                background,
                offset,
            } => {
                let many = usize::try_from(count).unwrap_or(usize::MAX) > MAX_LAYERS;
                let look = band > self.scene.screen().h || background >> 24 != 0xFF;
                if many || look || (count == 0 && offset != 0) {
                    return Err(MOTIF_FORME);
                }
                if count != 0 {
                    let layer = u64::try_from(LAYER_BYTES).unwrap_or(u64::MAX);
                    inside(lent, offset, u64::from(count).saturating_mul(layer))?;
                }
            }
            Demande::Transfer(_) | Demande::Rendre | Demande::Wipe => {}
        }
        Ok(())
    }

    /// Crée la surface `number`, transparente ; `protegee`, ou du système, elle
    /// ne se partagera jamais.
    ///
    /// # Errors
    ///
    /// [`Echec`].
    pub fn create(
        &mut self,
        carte: &mut impl Carte,
        (number, owner): (u32, u32),
        size: (u32, u32),
        protegee: bool,
    ) -> Result<(), Echec> {
        self.juger(
            None,
            &Demande::Surface {
                number,
                owner,
                size,
                protegee,
            },
        )
        .or_else(refus)?;
        let opened = if owner == SYSTEM {
            self.registre.system()
        } else {
            self.registre.open(ClientId(owner), number)
        };
        let id = opened.map_err(|error| match error {
            RegistreError::Exhausted => Echec::Carte,
            _ => Echec::Refus(MOTIF_PLACES, 0),
        })?;
        if let Err(error) = carte.blank(id, size.0, size.1) {
            self.registre.close(ClientId(owner), number);
            return match error {
                CarteError::Size => refus(MOTIF_TAILLE),
                CarteError::TooManySurfaces => refus(MOTIF_PLACES),
                CarteError::Budget => refus(MOTIF_BUDGET),
                _ => Err(Echec::Carte),
            };
        }
        let held = Tenue {
            id,
            owner,
            size,
            protegee: protegee || owner == SYSTEM,
            partagee: false,
        };
        self.surfaces.insert(number, held);
        Ok(())
    }

    /// Ouvre à l'appelant une mémoire où peindre la surface `number`. Un refus
    /// la laisse comme elle était.
    ///
    /// # Errors
    ///
    /// [`Echec`].
    pub fn share(&mut self, carte: &mut impl Carte, number: u32) -> Result<Partagee, Echec> {
        self.juger(None, &Demande::Partager(number))
            .or_else(refus)?;
        let Some(held) = self.surfaces.get_mut(&number) else {
            return refus(MOTIF_NUMERO);
        };
        match carte.share(held.id) {
            Ok(place) => {
                held.partagee = true;
                Ok(place)
            }
            Err(CarteError::Budget | CarteError::Size | CarteError::UnknownSurface) => {
                refus(MOTIF_BUDGET)
            }
            Err(_) => Err(Echec::Carte),
        }
    }

    /// Reprend à l'appelant la mémoire où il peint la surface `number`. Les
    /// zones déjà dites sont prises d'abord ; l'image reste, et se change de
    /// nouveau par copie.
    ///
    /// # Errors
    ///
    /// [`Echec`].
    pub fn unshare(&mut self, carte: &mut impl Carte, number: u32) -> Result<(), Echec> {
        self.juger(None, &Demande::Departager(number))
            .or_else(refus)?;
        let Some(held) = self.surfaces.get_mut(&number) else {
            return refus(MOTIF_NUMERO);
        };
        let id = held.id;
        held.partagee = false;
        let (said, others) = self.abimes.drain(..).partition(|abime| abime.surface == id);
        self.abimes = others;
        let said: Vec<Abime> = said;
        let done = carte.absorb(&said, true).and_then(|()| carte.unshare(id));
        done.map_err(|_| Echec::Carte)
    }

    /// L'appelant a repeint cette zone de la surface `number`, dans ce tampon :
    /// elle sera prise au début de l'image suivante. Ne demande rien à la
    /// carte.
    ///
    /// # Errors
    ///
    /// Le motif du refus, qui ne change rien.
    pub fn repeint(&mut self, number: u32, tampon: u32, zone: Rect) -> Result<(), u64> {
        let held = *self.surfaces.get(&number).ok_or(MOTIF_NUMERO)?;
        if !held.partagee {
            return Err(MOTIF_PARTAGE);
        }
        let abime = Abime {
            surface: held.id,
            tampon,
            zone,
        };
        abime.judge(Some(held.size)).map_err(|_| MOTIF_TAILLE)?;
        if self.abimes.len() >= ABIMES {
            return Err(MOTIF_PLACES);
        }
        self.spoil(held.id, zone).map_err(|_| MOTIF_FORME)?;
        self.abimes.push(abime);
        Ok(())
    }

    /// Les couches qui montrent cette zone de cette surface sont à refaire.
    fn spoil(&mut self, id: SurfaceId, zone: Rect) -> Result<(), SceneError> {
        let shown = Content::Surface(id);
        let layers = self.scene.layers().iter();
        let showing: Vec<LayerId> = layers
            .filter(|layer| layer.content == shown)
            .map(|layer| layer.id)
            .collect();
        showing
            .into_iter()
            .try_for_each(|layer| self.scene.damage(layer, zone))
    }

    /// Copie une zone de la surface `number` depuis le transfert, ligne par
    /// ligne de `stride` octets à partir d'`offset`, par bandes. Les couches
    /// qui la montrent sont à refaire. `continuer` est demandé entre deux
    /// bandes : s'il refuse, la zone reste à moitié copiée et la séance finit.
    ///
    /// # Errors
    ///
    /// [`Echec`].
    pub fn update(
        &mut self,
        carte: &mut impl Carte,
        source: Option<&impl Lecture>,
        (number, zone): (u32, Rect),
        (offset, stride): (u64, u32),
        mut continuer: impl FnMut() -> bool,
    ) -> Result<(), Echec> {
        let asks = Demande::Update {
            number,
            stride,
            zone: crate::image::zone(zone).ok_or(Echec::Refus(MOTIF_TAILLE, 0))?,
            offset,
        };
        let lent = source.map(Lecture::bytes);
        self.juger(lent, &asks).or_else(refus)?;
        let (Some(held), Some(source)) = (self.surfaces.get(&number).copied(), source) else {
            return refus(MOTIF_TRANSFERT);
        };
        let line = u64::from(zone.w).saturating_mul(4);
        let rows = BAND_PIXELS.checked_div(zone.w).unwrap_or(1).max(1);
        let band = usize::try_from(u64::from(zone.w).saturating_mul(u64::from(zone.h.min(rows))));
        let mut pixels = Vec::with_capacity(band.map_err(|_| Echec::Carte)?);
        let mut raw = vec![0_u8; usize::try_from(line).map_err(|_| Echec::Carte)?];
        let mut done = 0;
        let mut sent = Ok(());
        while sent.is_ok() && done < zone.h {
            if done != 0 && !continuer() {
                return Err(Echec::Carte);
            }
            let height = rows.min(zone.h.saturating_sub(done));
            pixels.clear();
            for row in done..done.saturating_add(height) {
                let at = u64::from(stride).saturating_mul(u64::from(row));
                // Jugé ci-dessus : une lecture qui manque ici est une faute
                // de la mémoire elle-même.
                source
                    .read(offset.saturating_add(at), &mut raw)
                    .ok_or(Echec::Carte)?;
                pixels.extend(raw.as_chunks().0.iter().map(|p| u32::from_le_bytes(*p)));
            }
            let top = zone.y.saturating_add_unsigned(done);
            let band = Rect::new(zone.x, top, zone.w, height);
            sent = carte.update(held.id, band, &pixels);
            done = done.saturating_add(height);
        }
        sent.map_err(|_| Echec::Carte)?;
        self.spoil(held.id, zone).map_err(|_| Echec::Carte)
    }

    /// Oublie la surface `number`, que la scène ne montre plus.
    ///
    /// # Errors
    ///
    /// [`Echec`].
    pub fn forget(&mut self, carte: &mut impl Carte, number: u32) -> Result<(), Echec> {
        self.juger(None, &Demande::Forget(number)).or_else(refus)?;
        let Some(held) = self.surfaces.remove(&number) else {
            return refus(MOTIF_NUMERO);
        };
        self.abimes.retain(|abime| abime.surface != held.id);
        carte.forget(held.id);
        self.registre.close(ClientId(held.owner), number);
        Ok(())
    }

    /// Remplace toute la scène par les `count` couches lues à `offset`.
    ///
    /// # Errors
    ///
    /// [`Echec::Refus`] : l'ancienne scène reste entière.
    pub fn replace(
        &mut self,
        source: Option<&impl Lecture>,
        (count, offset): (u32, u64),
        (background, band): (u32, u32),
    ) -> Result<(), Echec> {
        let asks = Demande::Scene {
            count,
            band,
            background,
            offset,
        };
        let lent = source.map(Lecture::bytes);
        self.juger(lent, &asks).or_else(refus)?;
        let count = usize::try_from(count).unwrap_or(0);
        let mut raw = vec![0_u8; count.saturating_mul(LAYER_BYTES)];
        if let Some(source) = source {
            source
                .read(offset, &mut raw)
                .ok_or(Echec::Refus(MOTIF_TRANSFERT, 0))?;
        }
        let mut said: Vec<Dite> = Vec::new();
        for (rank, bytes) in (0_u32..).zip(raw.chunks_exact(LAYER_BYTES)) {
            let layer = self.say(bytes).filter(|layer| {
                let twice = said.iter().any(|before| before.number == layer.number);
                let known = self.layers.get(&layer.number);
                !twice && known.is_none_or(|(owner, _)| *owner == layer.owner)
            });
            let Some(layer) = layer else {
                return Err(Echec::Refus(MOTIF_COUCHE, rank));
            };
            said.push(layer);
        }
        // Les compter avant d'ouvrir le moindre identifiant.
        let system = said.iter().filter(|layer| layer.owner == SYSTEM).count();
        if said.len().saturating_sub(system) > MAX_LAYERS.saturating_sub(SYSTEM_LAYERS) {
            return refus(MOTIF_FORME);
        }
        let mut named = BTreeMap::new();
        let mut layers = Vec::new();
        for layer in &said {
            let id = match self.layers.get(&layer.number) {
                Some((_, id)) => Ok(*id),
                None if layer.owner == SYSTEM => self.registre.system_layer(),
                None => self
                    .registre
                    .open_layer(ClientId(layer.owner), layer.number),
            };
            // Compté plus haut : seule la fin des nombres peut refuser.
            let id = id.map_err(|_| Echec::Carte)?;
            named.insert(layer.number, (layer.owner, id));
            layers.push(Layer {
                id,
                rect: layer.rect,
                content: layer.content,
                opacity: layer.opacity,
                system: layer.owner == SYSTEM,
                material: layer.material,
                shadow: layer.shadow,
            });
        }
        let replaced = self.scene.replace(&layers, background, band);
        // Prise, l'ancienne s'en va ; refusée, la neuve.
        let (kept, gone) = if replaced.is_ok() {
            let old = core::mem::replace(&mut self.layers, named);
            (&self.layers, old)
        } else {
            (&self.layers, named)
        };
        for (number, (owner, _)) in &gone {
            if !kept.contains_key(number) {
                self.registre.close_layer(ClientId(*owner), *number);
            }
        }
        replaced.map_err(|Rejet { rank, error }| match (rank, error) {
            (Some(rank), error) if error != SceneError::TooManyLayers => {
                Echec::Refus(MOTIF_COUCHE, u32::try_from(rank).unwrap_or(0))
            }
            _ => Echec::Refus(MOTIF_FORME, 0),
        })
    }

    /// La couche que disent ces octets ; rien si un champ n'est pas du
    /// protocole, ou si elle montre une surface qui n'est pas à elle.
    fn say(&self, bytes: &[u8]) -> Option<Dite> {
        let mut words = [0_u32; LAYER_BYTES / 4];
        for (slot, bytes) in words.iter_mut().zip(bytes.chunks_exact(4)) {
            *slot = word(bytes);
        }
        let [number, owner, x, y, w, h, kind, value, look, shadow] = words;
        let side = |side: u32| (1..=MAX_SIDE).contains(&side);
        if number == 0 || !side(w) || !side(h) {
            return None;
        }
        let content = match kind {
            0 => Content::Fill(value),
            1 => {
                let held = self.surfaces.get(&value)?;
                (held.owner == owner && held.size == (w, h)).then_some(Content::Surface(held.id))?
            }
            _ => return None,
        };
        let [opacity, glass, 0, 0] = look.to_le_bytes() else {
            return None;
        };
        let material = match glass {
            0 => Material::None,
            1 => Material::Blur,
            _ => return None,
        };
        let shadow = match shadow.to_le_bytes() {
            [0, 0, 0, 0] => None,
            [strength, reach, drop, 0] if strength != 0 => Some(Shadow {
                strength,
                reach: match reach {
                    16 => Reach::Short,
                    32 => Reach::Medium,
                    64 => Reach::Long,
                    _ => return None,
                },
                drop,
            }),
            _ => return None,
        };
        Some(Dite {
            number,
            owner,
            rect: Rect::new(x.cast_signed(), y.cast_signed(), w, h),
            content,
            opacity,
            material,
            shadow,
        })
    }

    /// Compose ce qui a changé, et rend sa zone ; rien si l'écran montre déjà
    /// la scène. `missed` : ce qui a changé depuis la dernière image
    /// montrée. Une image laissée est refaite.
    ///
    /// # Errors
    ///
    /// Celles de la carte et du planificateur ; la séance finit.
    pub fn draw(
        &mut self,
        carte: &mut impl Carte,
        missed: Rect,
    ) -> Result<Option<Rect>, RenduError> {
        if !self.scene.is_damaged() {
            self.scene.refresh(missed);
        }
        let frame = self.scene.frame();
        // Prises même si rien n'est à montrer : leurs tampons sont rendus avec
        // l'issue de cette demande.
        let still = frame.passes.is_empty();
        let abimes = core::mem::take(&mut self.abimes);
        if let Err(error) = carte.absorb(&abimes, still) {
            carte.abandon();
            return Err(error.into());
        }
        if still {
            return Ok(None);
        }
        render(carte, &frame)?;
        self.scene.done();
        let zones = frame.passes.iter().map(|pass| pass.clip);
        Ok(Some(
            zones.fold(Rect::default(), |all, zone| all.union(&zone)),
        ))
    }

    /// La même, neuve : de l'ancienne, rien que deux nombres.
    #[must_use]
    pub fn vierge(&self) -> Self {
        let screen = self.scene.screen();
        Self::new(screen.w, screen.h, self.most)
    }

    /// Oublie tout ce qui a été confié, et fait effacer à la carte tout ce
    /// qui en portait les pixels. Les sorties ont été reprises. Les numéros
    /// sont tous libres, tout l'écran est à rendre.
    ///
    /// # Errors
    ///
    /// Celles de la carte ; la séance finit, et son contexte est détruit.
    pub fn wipe(&mut self, carte: &mut impl Carte) -> Result<(), Echec> {
        *self = self.vierge();
        carte.wipe().map_err(|_| Echec::Carte)
    }
}

/// Ces octets sont-ils tous dans un transfert de `lent` octets, à un décalage
/// de mot ?
fn inside(lent: Option<u64>, offset: u64, bytes: u64) -> Result<(), u64> {
    let end = offset.checked_add(bytes).filter(|end| Some(*end) <= lent);
    let whole = offset.is_multiple_of(4) && end.is_some();
    whole.then_some(()).ok_or(MOTIF_TRANSFERT)
}

fn word(bytes: &[u8]) -> u32 {
    let mut word = [0; 4];
    for (slot, byte) in word.iter_mut().zip(bytes) {
        *slot = *byte;
    }
    u32::from_le_bytes(word)
}
