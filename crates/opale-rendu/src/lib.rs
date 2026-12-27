//! `opale-rendu` : le planificateur de rendu, derrière le trait [`Carte`].
//!
//! Le planificateur ([`render`]) prend l'image que la scène a calculée
//! (`opale_scene::Frame`) et la joue sur une carte, avec une **liste fermée**
//! de tirages ([`Tirage`]). Il ne sait rien de Vulkan ; la carte ne sait rien
//! de la scène. Il ne croit pas la scène sur parole : tout ce qui sortirait
//! de l'écran, de la passe ou d'une surface est rogné ou refusé avant
//! d'atteindre la carte.
//!
//! [`FausseCarte`] est la carte logicielle de référence : elle compose en
//! entiers. Elle arrondit deux fois une couche translucide (texel fois
//! opacité, puis mélange) ; une carte réelle fait de même parce que le
//! nuanceur `fragment-couche` arrondit lui aussi son produit sur huit bits
//! avant le mélange. L'identité au pixel avec une carte réelle est jugée par
//! le banc (`opale-banc composition`), pas affirmée ici.
//!
//! Une image que la carte ne finit pas est abandonnée ([`Carte::abandon`]) :
//! l'appelant garde ses zones abîmées (`Scene::done` n'est appelé qu'après
//! un rendu réussi) et l'image suivante les recompose depuis le fond.
//!
//! Une image vide (rien n'a changé) ne donne **aucun** appel à la carte.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use opale_scene::{Draw, Frame, Reach, Rect, Source, SurfaceId};

/// Nombre maximal de surfaces qu'une carte garde (quota de la conception).
pub const MAX_SURFACES: usize = 64;
/// Parmi elles, celles que seules des surfaces du système peuvent occuper
/// ([`SurfaceId::is_system`]) : des applications ne peuvent pas en priver le
/// système.
pub const SYSTEM_SURFACES: usize = 8;
/// Une surface neuve a-t-elle sa place ? Les applications ne tiennent
/// jamais plus de [`MAX_SURFACES`] − [`SYSTEM_SURFACES`] surfaces, la carte
/// jamais plus de [`MAX_SURFACES`] : `apps` et `total` sont les comptes
/// d'avant. (Règle commune aux cartes.)
pub fn seat(id: SurfaceId, apps: usize, total: usize) -> Result<(), CarteError> {
    let full = total >= MAX_SURFACES
        || (!id.is_system() && apps >= MAX_SURFACES.saturating_sub(SYSTEM_SURFACES));
    if full {
        return Err(CarteError::TooManySurfaces);
    }
    Ok(())
}

/// Les octets de carte qu'une surface peut encore prendre : ce qui reste
/// du budget, moins — pour une application — ce que le système n'a pas
/// encore dépensé de sa réserve. (Règle commune aux cartes.)
#[must_use]
pub fn room(id: SurfaceId, budget: u64, used: u64, system_used: u64, reserve: u64) -> u64 {
    let kept = if id.is_system() {
        0
    } else {
        reserve.saturating_sub(system_used)
    };
    budget.saturating_sub(used).saturating_sub(kept)
}

/// La part du budget gardée d'office aux surfaces du système : un
/// huitième de ce que l'ouverture de la carte (`opened` octets : écran,
/// images de travail) laisse du budget — la même proportion que pour les
/// couches et les surfaces. (Règle commune aux cartes.)
#[must_use]
pub fn default_reserve(budget: u64, opened: u64) -> u64 {
    budget.saturating_sub(opened) / 8
}

/// Côté maximal d'une surface ou de l'écran, en pixels (celui de la
/// conception ; une carte applique en plus sa propre limite).
pub const MAX_SIDE: u32 = 16_384;
/// Budget par défaut de la mémoire de carte, en octets : écran et surfaces
/// compris.
pub const DEFAULT_BUDGET: u64 = 256 << 20;
/// Nombre maximal de passes d'une image.
pub const MAX_PASSES: usize = opale_scene::MAX_DAMAGE;
/// Nombre maximal de tirages d'une passe.
pub const MAX_DRAWS: usize = 6 * opale_scene::MAX_LAYERS;

/// Les poids du flou, en 255e : une gaussienne de neuf points dont la somme
/// est exactement 255, pour qu'une couleur unie reste elle-même. Le flou est
/// séparable : une passe le long des lignes, une le long des colonnes.
pub const FLOU: [u8; 9] = [1, 8, 28, 56, 69, 56, 28, 8, 1];

/// Les tours du flou d'un verre : l'écart, en pixels, entre deux des neuf
/// points de chaque tour. Le noyau d'un tour a pour variance `2 × pas²` et
/// les variances s'ajoutent : trois tours valent une gaussienne d'écart type
/// `√42`, 6,5 pixels, pour six passes de neuf lectures.
pub const PAS_DU_FLOU: [u32; 3] = [1, 2, 4];

/// Un tirage : la liste est fermée, une carte n'a rien d'autre à savoir
/// rendre à ce jalon. Les couleurs sont prémultipliées, le mélange est
/// « source par-dessus » (`ONE`, `ONE_MINUS_SRC_ALPHA`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tirage {
    /// `Aplat` : un rectangle d'une couleur.
    Aplat {
        /// Destination, dans la passe.
        dst: Rect,
        /// Couleur prémultipliée.
        color: u32,
    },
    /// `Couche` : un rectangle des pixels d'une surface, à l'échelle 1,
    /// fois une opacité.
    Couche {
        /// Destination, dans la passe.
        dst: Rect,
        /// La surface.
        surface: SurfaceId,
        /// Colonne, dans la surface, du coin haut gauche de la destination.
        x: u32,
        /// Ligne, dans la surface, du coin haut gauche de la destination.
        y: u32,
        /// Opacité : 255, opaque.
        opacity: u8,
        /// Tirage sans mélange, alpha de la cible gardé (opaque) : couche du
        /// système. Rien ne se voit à travers, même si la surface est
        /// transparente. L'opacité vaut alors 255.
        opaque: bool,
    },
    /// `Flou` : ce que l'écran porte dans le rectangle est remplacé par son
    /// flou gaussien de neuf points ([`FLOU`]), en deux passes : le long des
    /// lignes, puis le long des colonnes du résultat. Chaque passe arrondit
    /// au plus proche sur 8 bits (une somme de poids fois des octets, divisée
    /// par 255, ne tombe jamais sur un demi : l'arrondi ne dépend pas de la
    /// carte). Rien n'est lu hors du rectangle : ses bords sont prolongés.
    Flou {
        /// Le rectangle flouté, dans la passe.
        dst: Rect,
        /// L'écart entre deux des neuf points, en pixels.
        pas: u32,
    },
    /// `Ombre` : du noir, mélangé, dont l'alpha est `force × x × y`, où `x`
    /// et `y` valent [`degrade`] le long de chaque axe du rectangle porteur
    /// (arrondi au plus proche, demis vers le haut).
    Ombre {
        /// Destination, dans la passe.
        dst: Rect,
        /// Le rectangle qui porte l'ombre ; il peut dépasser de l'écran de
        /// [`Reach::MAX`] pixels.
        porteur: Rect,
        /// Largeur du dégradé, à cheval sur les bords du porteur.
        portee: Reach,
        /// Alpha au plus sombre.
        force: u8,
    },
}

/// La part d'ombre, sur 256, d'un pixel à `at` du début d'un porteur long
/// de `length` : nulle à une demi-portée dehors, la moitié au bord, entière
/// à une demi-portée dedans, en transition lissée `t² (3 − 2t)`, arrondie
/// au plus proche (demis vers le haut). Exacte en entiers comme en
/// flottants : la portée est une puissance de deux.
#[must_use]
pub fn degrade(at: i64, length: u32, portee: Reach) -> u32 {
    let reach = i64::from(portee.pixels());
    // Du bord le plus proche, positif dedans.
    let inside = at.min(i64::from(length).saturating_sub(1).saturating_sub(at));
    let t = inside.saturating_add(reach / 2).clamp(0, reach);
    let cube = reach.saturating_pow(3);
    let smooth = t
        .saturating_pow(2)
        .saturating_mul(reach.saturating_mul(3).saturating_sub(t.saturating_mul(2)));
    let scaled = smooth.saturating_mul(256).saturating_add(cube / 2);
    u32::try_from(scaled.checked_div(cube).unwrap_or(0)).unwrap_or(0)
}

/// Refus d'une carte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarteError {
    /// Taille nulle, trop grande, ou qui ne correspond pas aux pixels donnés.
    Size,
    /// Plus de [`MAX_SURFACES`] surfaces.
    TooManySurfaces,
    /// Surface inconnue.
    UnknownSurface,
    /// Appel hors de son moment : tirage sans passe, passe dans une passe.
    Sequence,
    /// Rectangle qui sort de l'écran, de la passe ou de la surface.
    Bounds,
    /// La carte elle-même a échoué (carte réelle : hôte, pilote, mémoire).
    Device,
    /// Le budget de mémoire de carte est épuisé.
    Budget,
    /// La carte est perdue : une commande est restée sans réponse dans son
    /// délai, ou sa réponse était illisible ; l'état de la carte n'est plus
    /// connu. C'est définitif : plus aucune commande ne part, il faut
    /// détruire le contexte et en ouvrir un autre, ou se replier sur le
    /// rendu par le processeur.
    Lost,
}

/// Tampons d'une surface partagée : le client peint l'un pendant que la carte
/// lit l'autre.
pub const TAMPONS: u32 = 2;
/// Une ligne d'un tampon partagé commence à un multiple de ces octets : une
/// ligne de cache du processeur qui y peint.
pub const PAS_PARTAGE: u32 = 64;
/// Un tampon partagé commence à un multiple de ces octets : une page.
pub const PAGE_PARTAGE: u64 = 4096;

/// Une surface dont le client peint lui-même les pixels, dans une mémoire que
/// la carte lit. Rien n'y est lu avant [`Carte::absorb`], qui copie dans
/// l'image de la surface : c'est elle, et elle seule, qui est dessinée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Partagee {
    /// La mémoire, telle que le pilote la connaît.
    pub resource: u32,
    /// Octets d'une ligne à la suivante.
    pub stride: u32,
    /// Octets d'un tampon au suivant ; il y en a [`TAMPONS`].
    pub step: u64,
}

impl Partagee {
    /// Ce que demande une surface de cette taille ; rien si elle est vide ou
    /// démesurée. La ressource reste à dire.
    #[must_use]
    pub fn of(width: u32, height: u32) -> Option<Self> {
        let stride = width
            .checked_mul(4)?
            .checked_next_multiple_of(PAS_PARTAGE)?;
        let step = u64::from(stride)
            .checked_mul(u64::from(height))?
            .checked_next_multiple_of(PAGE_PARTAGE)?;
        (step != 0).then_some(Self {
            resource: 0,
            stride,
            step,
        })
    }

    /// Octets de tous les tampons.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.step.saturating_mul(u64::from(TAMPONS))
    }

    /// Où commence ce pixel de ce tampon ; rien si le tampon n'existe pas.
    #[must_use]
    pub fn at(&self, tampon: u32, x: u32, y: u32) -> Option<u64> {
        let row = u64::from(self.stride).checked_mul(u64::from(y))?;
        (tampon < TAMPONS).then_some(())?;
        self.step
            .checked_mul(u64::from(tampon))?
            .checked_add(row)?
            .checked_add(u64::from(x).checked_mul(4)?)
    }
}

/// Une zone d'une surface partagée que son client a repeinte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abime {
    /// La surface.
    pub surface: SurfaceId,
    /// Le tampon où elle est peinte.
    pub tampon: u32,
    /// La zone, dans le repère de la surface.
    pub zone: Rect,
}

impl Abime {
    /// Juge la zone, sa surface étant partagée et de cette taille, ou non
    /// (rien). (Règle commune aux cartes.)
    pub fn judge(&self, size: Option<(u32, u32)>) -> Result<(), CarteError> {
        let (width, height) = size.ok_or(CarteError::UnknownSurface)?;
        let inside = !self.zone.is_empty() && Rect::new(0, 0, width, height).contains(&self.zone);
        if inside && self.tampon < TAMPONS {
            Ok(())
        } else {
            Err(CarteError::Bounds)
        }
    }
}

/// Ce qu'Opale demande à une carte.
pub trait Carte {
    /// Taille de l'écran, en pixels.
    fn size(&self) -> (u32, u32);
    /// Donne ou remplace les pixels d'une surface (`0xAARRGGBB`
    /// prémultipliés, ligne par ligne).
    fn upload(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: &[u32],
    ) -> Result<(), CarteError>;
    /// Donne ou remplace une surface par une surface transparente de cette
    /// taille : rien de ce que la mémoire de la carte portait n'y paraît.
    fn blank(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<(), CarteError>;
    /// Oublie toutes les surfaces et efface tout ce qui en a porté les
    /// pixels : elles, l'écran, les images de travail, l'échange et les
    /// sorties, toutes rendues. Une erreur ne laisse que la fermeture : ce
    /// qui est effacé n'est plus connu.
    fn wipe(&mut self) -> Result<(), CarteError>;
    /// Remplace une zone d'une surface connue : `rect` est dans le repère de
    /// la surface, `pixels` en donne les lignes.
    fn update(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Result<(), CarteError>;
    /// Oublie une surface ; sans effet si elle est inconnue.
    fn forget(&mut self, id: SurfaceId);
    /// Taille d'une surface connue.
    fn surface(&self, id: SurfaceId) -> Option<(u32, u32)>;
    /// Ouvre à son client une mémoire où peindre cette surface d'application,
    /// une fois. L'oubli de la surface et [`Carte::wipe`] la reprennent : elle
    /// n'est alors plus projetée nulle part, et la carte l'a effacée. Un refus
    /// laisse la surface comme elle était. Une carte peut ne pas savoir le
    /// faire : [`CarteError::UnknownSurface`].
    fn share(&mut self, _id: SurfaceId) -> Result<Partagee, CarteError> {
        Err(CarteError::UnknownSurface)
    }
    /// Reprend la mémoire partagée de cette surface, dont l'image reste. De
    /// retour, plus personne ne la voit et la carte l'a effacée. Sans mémoire
    /// partagée : [`CarteError::UnknownSurface`].
    fn unshare(&mut self, _id: SurfaceId) -> Result<(), CarteError> {
        Err(CarteError::UnknownSurface)
    }
    /// Copie ces zones, dans l'ordre, des tampons partagés vers les images de
    /// leurs surfaces. Toutes sont jugées avant la première. La carte ne lit
    /// plus les tampons une fois finie l'image qui suit, ou dès le retour si
    /// `alone`, quand aucune ne suit.
    fn absorb(&mut self, zones: &[Abime], _alone: bool) -> Result<(), CarteError> {
        if zones.is_empty() {
            Ok(())
        } else {
            Err(CarteError::UnknownSurface)
        }
    }
    /// Ouvre une passe : la zone est remplie de `clear` rendu opaque, rien
    /// ne sera écrit en dehors.
    ///
    /// Une image ouverte se finit par [`Carte::present`] ou
    /// [`Carte::abandon`]. Une carte peut borner le temps qu'elle attend
    /// son hôte pendant l'image ; le temps que l'appelant laisse passer
    /// entre deux appels ne lui est pas compté.
    fn begin(&mut self, clip: Rect, clear: u32) -> Result<(), CarteError>;
    /// Un tirage dans la passe ouverte.
    fn draw(&mut self, tirage: &Tirage) -> Result<(), CarteError>;
    /// Ferme la passe.
    fn end(&mut self) -> Result<(), CarteError>;
    /// Montre l'image.
    fn present(&mut self) -> Result<(), CarteError>;
    /// Abandonne l'image en cours après une erreur : ferme la passe ouverte
    /// s'il y en a une, et remet la carte en état de commencer une image.
    /// Ce que l'écran porte dans les zones de l'image abandonnée n'est plus
    /// garanti jusqu'à la prochaine image réussie, qui les recompose.
    fn abandon(&mut self);
}

/// Refus du planificateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenduError {
    /// L'image dépasse [`MAX_PASSES`] ou [`MAX_DRAWS`].
    TooLarge,
    /// Une passe sort de l'écran, ou un tirage de sa passe.
    Bounds,
    /// La carte a refusé.
    Carte(CarteError),
}

impl From<CarteError> for RenduError {
    fn from(error: CarteError) -> Self {
        Self::Carte(error)
    }
}

/// Ce qu'une image a coûté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    /// Passes jouées.
    pub passes: u32,
    /// Tirages joués.
    pub draws: u32,
    /// Tirages laissés de côté : surface que la carte ne connaît pas (le
    /// client n'a encore rien donné), ou toute hors de la surface.
    pub skipped: u32,
    /// Pixels de l'écran recomposés (somme des zones des passes).
    pub pixels: u64,
}

/// Joue une image sur une carte. Une image vide ne touche pas à la carte.
///
/// Tout est jugé **avant** le premier appel à la carte : une image refusée
/// ne laisse pas l'écran à moitié rendu. Une image faite à la main, sans la
/// scène, garde aussi son quota de verres floutés, le tirage le plus cher :
/// [`opale_scene::MAX_BLURS`] en tout (la scène met chaque verre dans une
/// seule passe). Le quota par client reste à la scène : une image ne dit pas
/// à qui sont ses verres.
pub fn render(carte: &mut impl Carte, frame: &Frame) -> Result<Stats, RenduError> {
    if frame.passes.is_empty() {
        return Ok(Stats::default());
    }
    let (width, height) = carte.size();
    let screen = Rect::new(0, 0, width, height);
    if frame.passes.len() > MAX_PASSES {
        return Err(RenduError::TooLarge);
    }
    let mut blurs = 0_usize;
    for pass in &frame.passes {
        if pass.draws.len() > MAX_DRAWS {
            return Err(RenduError::TooLarge);
        }
        let own = pass.draws.iter().filter(|d| d.source == Source::Blur);
        blurs = blurs.saturating_add(own.count());
        if blurs > opale_scene::MAX_BLURS {
            return Err(RenduError::TooLarge);
        }
        if pass.clip.is_empty() || !screen.contains(&pass.clip) {
            return Err(RenduError::Bounds);
        }
        if pass
            .draws
            .iter()
            .any(|d| d.dst.is_empty() || !pass.clip.contains(&d.dst))
        {
            return Err(RenduError::Bounds);
        }
    }
    let played = play(carte, frame);
    if played.is_err() {
        carte.abandon();
    }
    played
}

/// Les appels à la carte d'une image déjà jugée.
fn play(carte: &mut impl Carte, frame: &Frame) -> Result<Stats, RenduError> {
    let mut stats = Stats::default();
    for pass in &frame.passes {
        carte.begin(pass.clip, pass.clear | 0xFF00_0000)?;
        for draw in &pass.draws {
            let tirages = plan(carte, draw);
            for tirage in tirages.iter().flatten() {
                carte.draw(tirage)?;
                stats.draws = stats.draws.saturating_add(1);
            }
            if let [.., None] = tirages {
                stats.skipped = stats.skipped.saturating_add(1);
            }
        }
        carte.end()?;
        stats.passes = stats.passes.saturating_add(1);
        stats.pixels = stats
            .pixels
            .saturating_add(u64::from(pass.clip.w).saturating_mul(u64::from(pass.clip.h)));
    }
    carte.present()?;
    Ok(stats)
}

/// Noir opaque : ce qu'une couche du système montre là où elle n'a pas de
/// pixels.
const SYSTEM_VOID: u32 = 0xFF00_0000;

/// Les tirages d'une source : un fond éventuel, puis le tirage lui-même
/// (`None` s'il n'y a rien à tirer). Une surface plus petite que sa couche
/// ne couvre que ce qu'elle a : le reste laisse voir ce qui est derrière,
/// jamais des pixels pris hors de la surface.
///
/// Sauf pour une couche du système : rien ne se voit à travers elle. Là où
/// sa surface ne couvre pas tout son rectangle (surface plus petite, ou que
/// la carte n'a pas), un noir opaque est tiré d'abord ; et ses pixels sont
/// tirés sans mélange.
fn plan(carte: &impl Carte, draw: &Draw) -> [Option<Tirage>; 3] {
    let dst = draw.dst;
    match draw.source {
        Source::Blur => PAS_DU_FLOU.map(|pas| Some(Tirage::Flou { dst, pas })),
        Source::Shadow {
            caster,
            reach,
            strength,
        } => {
            // Un porteur bien plus grand que l'écran donne la même ombre
            // une fois rogné à une portée des bords : les nombres restent
            // petits, et exacts dans le nuanceur.
            let (width, height) = carte.size();
            let around = |side: u32| side.saturating_add(Reach::MAX.saturating_mul(2));
            let edge = i32::try_from(Reach::MAX).map_or(0, i32::saturating_neg);
            let porteur = caster.intersect(&Rect::new(edge, edge, around(width), around(height)));
            let tirage = (!porteur.is_empty()).then_some(Tirage::Ombre {
                dst,
                porteur,
                portee: reach,
                force: strength,
            });
            [None, None, tirage]
        }
        Source::Fill(color) => [
            None,
            None,
            Some(Tirage::Aplat {
                dst,
                color: if draw.system {
                    color | SYSTEM_VOID
                } else {
                    color
                },
            }),
        ],
        Source::Surface { id, x, y, opacity } => {
            let covered = carte.surface(id).and_then(|(width, height)| {
                let w = dst.w.min(width.checked_sub(x)?);
                let h = dst.h.min(height.checked_sub(y)?);
                let covered = Rect::new(dst.x, dst.y, w, h);
                (!covered.is_empty()).then_some(covered)
            });
            let tirage = covered.map(|dst| Tirage::Couche {
                dst,
                surface: id,
                x,
                y,
                opacity: if draw.system { u8::MAX } else { opacity },
                opaque: draw.system,
            });
            let under = (draw.system && covered != Some(dst)).then_some(Tirage::Aplat {
                dst,
                color: SYSTEM_VOID,
            });
            [None, under, tirage]
        }
    }
}

/// Mélange « source par-dessus » de deux couleurs prémultipliées, en
/// entiers, arrondi au plus proche : `src + dst × (255 − alpha(src)) / 255`,
/// borné à 255 par canal.
#[must_use]
pub fn over(src: u32, dst: u32) -> u32 {
    let keep = u32::from(u8::MAX).saturating_sub(src >> 24);
    let mut out = [0u8; 4];
    for ((o, s), d) in out.iter_mut().zip(src.to_le_bytes()).zip(dst.to_le_bytes()) {
        let kept = u32::from(d)
            .saturating_mul(keep)
            .saturating_add(127)
            .checked_div(255)
            .unwrap_or(0);
        *o = u8::try_from(u32::from(s).saturating_add(kept)).unwrap_or(u8::MAX);
    }
    u32::from_le_bytes(out)
}

struct Texture {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
}

/// Ce que la carte logicielle a compté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counters {
    /// Passes ouvertes.
    pub passes: u32,
    /// Tirages reçus.
    pub draws: u32,
    /// Images montrées.
    pub presents: u32,
}

/// La carte logicielle de référence. Stricte : elle refuse tout appel hors
/// de son moment et tout rectangle hors bornes, au lieu de rogner — c'est
/// le planificateur qu'elle sert à juger.
pub struct FausseCarte {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
    textures: BTreeMap<u32, Texture>,
    pass: Option<Rect>,
    counters: Counters,
    budget: u64,
    used: u64,
    /// La part du budget gardée au système, et ce qu'il en tient.
    reserve: u64,
    system_used: u64,
    /// Les surfaces partagées : leur mémoire, au client.
    partages: BTreeMap<u32, (Partagee, Vec<u32>)>,
    /// Numéros de ressource déjà donnés.
    resources: u32,
}

/// Octets de carte d'une image de ce nombre de pixels.
fn bytes(pixels: usize) -> u64 {
    u64::try_from(pixels).unwrap_or(u64::MAX).saturating_mul(4)
}

fn area(width: u32, height: u32) -> Result<usize, CarteError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(CarteError::Size);
    }
    usize::try_from(u64::from(width).saturating_mul(u64::from(height)))
        .map_err(|_| CarteError::Size)
}

/// Rang du pixel (`x`, `y`) dans une image de cette largeur.
fn at(width: u32, x: u32, y: u32) -> Option<usize> {
    usize::try_from(
        u64::from(y)
            .checked_mul(u64::from(width))?
            .checked_add(u64::from(x))?,
    )
    .ok()
}

/// Comment un pixel est écrit.
#[derive(Clone, Copy)]
enum Ink {
    /// Tel quel.
    Replace,
    /// « Source par-dessus ».
    Blend,
    /// Couleur telle quelle, alpha de la cible gardé.
    Opaque,
}

impl FausseCarte {
    /// Une carte dont l'écran, noir et transparent, a cette taille, avec le
    /// budget de mémoire par défaut ([`DEFAULT_BUDGET`]).
    pub fn new(width: u32, height: u32) -> Result<Self, CarteError> {
        Self::with_budget(width, height, DEFAULT_BUDGET)
    }

    /// Une carte dont l'écran et les surfaces tiennent ensemble dans
    /// `budget` octets. Ce qui ne tient pas est refusé
    /// ([`CarteError::Budget`]) avant toute allocation.
    pub fn with_budget(width: u32, height: u32, budget: u64) -> Result<Self, CarteError> {
        let count = area(width, height)?;
        if bytes(count) > budget {
            return Err(CarteError::Budget);
        }
        Ok(Self {
            width,
            height,
            pixels: alloc::vec![0; count],
            textures: BTreeMap::new(),
            pass: None,
            counters: Counters::default(),
            budget,
            used: bytes(count),
            reserve: default_reserve(budget, bytes(count)),
            system_used: 0,
            partages: BTreeMap::new(),
            resources: 0,
        })
    }

    /// La mémoire partagée de cette ressource, telle que son client la voit ;
    /// rien si elle a été reprise.
    pub fn lent(&mut self, resource: u32) -> Option<&mut [u32]> {
        let mut held = self.partages.values_mut();
        let found = held.find(|(shared, _)| shared.resource == resource)?;
        Some(found.1.as_mut_slice())
    }

    /// Reprend la mémoire partagée de cette surface, s'il y en a une.
    fn recall(&mut self, id: u32) {
        if let Some((shared, _)) = self.partages.remove(&id) {
            self.used = self.used.saturating_sub(shared.bytes());
        }
    }

    /// Les pixels de cette zone, lus où son client les a peints.
    fn painted(&self, abime: &Abime) -> Option<Vec<u32>> {
        let (shared, memory) = self.partages.get(&abime.surface.raw())?;
        let zone = abime.zone;
        let (x, y) = (u32::try_from(zone.x).ok()?, u32::try_from(zone.y).ok()?);
        let mut pixels = Vec::new();
        for row in 0..zone.h {
            let at = shared.at(abime.tampon, x, y.checked_add(row)?)?;
            let start = usize::try_from(at / 4).ok()?;
            let end = start.checked_add(usize::try_from(zone.w).ok()?)?;
            pixels.extend_from_slice(memory.get(start..end)?);
        }
        Some(pixels)
    }

    /// La part du budget gardée aux surfaces du système, en octets.
    #[must_use]
    pub fn system_reserve(&self) -> u64 {
        self.reserve
    }

    /// Change la part du budget gardée aux surfaces du système
    /// ([`SurfaceId::is_system`]), que les surfaces d'applications ne
    /// peuvent pas entamer ; par défaut [`default_reserve`]. À faire avant
    /// la première surface : une réserve agrandie après coup ne reprend
    /// rien aux applications, elle les empêche seulement d'aller plus loin.
    pub fn set_system_reserve(&mut self, bytes: u64) {
        self.reserve = bytes;
    }

    /// Octets de carte tenus : écran et surfaces.
    #[must_use]
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Les pixels de l'écran, ligne par ligne.
    #[must_use]
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Ce qui a été compté depuis la création.
    #[must_use]
    pub fn counters(&self) -> Counters {
        self.counters
    }

    /// Le rectangle, s'il est dans la passe ouverte, en coordonnées non
    /// signées (une passe est dans l'écran).
    fn inside(&self, dst: &Rect) -> Result<(u32, u32), CarteError> {
        let clip = self.pass.ok_or(CarteError::Sequence)?;
        if dst.is_empty() || !clip.contains(dst) {
            return Err(CarteError::Bounds);
        }
        match (u32::try_from(dst.x), u32::try_from(dst.y)) {
            (Ok(x), Ok(y)) => Ok((x, y)),
            _ => Err(CarteError::Bounds),
        }
    }

    /// Écrit `color(colonne, ligne)` sur chaque pixel du rectangle, mélangé
    /// ou non à ce qui s'y trouve.
    fn fill(
        &mut self,
        (left, top): (u32, u32),
        (w, h): (u32, u32),
        ink: Ink,
        color: impl Fn(u32, u32) -> Option<u32>,
    ) -> Result<(), CarteError> {
        for row in 0..h {
            for col in 0..w {
                let x = left.checked_add(col).ok_or(CarteError::Bounds)?;
                let y = top.checked_add(row).ok_or(CarteError::Bounds)?;
                let src = color(col, row).ok_or(CarteError::Bounds)?;
                let slot = at(self.width, x, y)
                    .and_then(|i| self.pixels.get_mut(i))
                    .ok_or(CarteError::Bounds)?;
                *slot = match ink {
                    Ink::Replace => src,
                    Ink::Blend => over(src, *slot),
                    Ink::Opaque => src & 0x00FF_FFFF | *slot & 0xFF00_0000,
                };
            }
        }
        Ok(())
    }
}

impl FausseCarte {
    /// Une passe du flou sur un rectangle de l'écran : le long des lignes
    /// si `along_rows`, sinon le long des colonnes. Les voisins hors du
    /// rectangle sont ceux de son bord.
    fn blur(
        &mut self,
        (left, top): (u32, u32),
        (w, h): (u32, u32),
        pas: u32,
        along_rows: bool,
    ) -> Result<(), CarteError> {
        let before = self.pixels.clone();
        let width = self.width;
        let length = if along_rows { w } else { h };
        let last = length.checked_sub(1).ok_or(CarteError::Bounds)?;
        self.fill((left, top), (w, h), Ink::Replace, |col, row| {
            let along = if along_rows { col } else { row };
            let mut sums = [0u32; 4];
            for (shift, weight) in (0u32..).zip(FLOU) {
                // Le voisin de rang `along + (shift − 4) × pas`, ramené dans
                // le rectangle.
                let neighbour = along
                    .saturating_add(shift.saturating_mul(pas))
                    .saturating_sub(pas.saturating_mul(4))
                    .min(last);
                let (x, y) = if along_rows {
                    (left.checked_add(neighbour)?, top.checked_add(row)?)
                } else {
                    (left.checked_add(col)?, top.checked_add(neighbour)?)
                };
                let texel = at(width, x, y).and_then(|i| before.get(i))?;
                for (sum, byte) in sums.iter_mut().zip(texel.to_le_bytes()) {
                    *sum = sum.saturating_add(u32::from(weight).saturating_mul(u32::from(byte)));
                }
            }
            let bytes = sums.map(|sum| {
                u8::try_from(sum.saturating_add(127).checked_div(255).unwrap_or(0))
                    .unwrap_or(u8::MAX)
            });
            Some(u32::from_le_bytes(bytes))
        })
    }
}

impl Carte for FausseCarte {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn upload(
        &mut self,
        id: SurfaceId,
        width: u32,
        height: u32,
        pixels: &[u32],
    ) -> Result<(), CarteError> {
        if area(width, height)? != pixels.len() {
            return Err(CarteError::Size);
        }
        let old = self.textures.get(&id.raw()).map(|t| bytes(t.pixels.len()));
        if old.is_none() {
            let apps = self
                .textures
                .keys()
                .filter(|k| **k < SurfaceId::SYSTEM)
                .count();
            seat(id, apps, self.textures.len())?;
        }
        // Remplacer une surface rend d'abord ce qu'elle tenait.
        let (freed, new) = (old.unwrap_or(0), bytes(pixels.len()));
        let system = if id.is_system() { freed } else { 0 };
        let left = room(
            id,
            self.budget,
            self.used.saturating_sub(freed),
            self.system_used.saturating_sub(system),
            self.reserve,
        );
        if new > left {
            return Err(CarteError::Budget);
        }
        self.used = self.used.saturating_sub(freed).saturating_add(new);
        if id.is_system() {
            self.system_used = self.system_used.saturating_sub(freed).saturating_add(new);
        }
        if self.surface(id) != Some((width, height)) {
            self.recall(id.raw());
        }
        self.textures.insert(
            id.raw(),
            Texture {
                width,
                height,
                pixels: pixels.to_vec(),
            },
        );
        Ok(())
    }

    fn blank(&mut self, id: SurfaceId, width: u32, height: u32) -> Result<(), CarteError> {
        let count = area(width, height)?;
        // Jugé avant d'allouer quoi que ce soit.
        if bytes(count) > self.budget {
            return Err(CarteError::Budget);
        }
        self.upload(id, width, height, &alloc::vec![0; count])
    }

    fn wipe(&mut self) -> Result<(), CarteError> {
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        for texture in core::mem::take(&mut self.textures).into_values() {
            self.used = self.used.saturating_sub(bytes(texture.pixels.len()));
        }
        let shared: Vec<u32> = self.partages.keys().copied().collect();
        for id in shared {
            self.recall(id);
        }
        self.system_used = 0;
        self.pixels.fill(0);
        Ok(())
    }

    fn update(&mut self, id: SurfaceId, rect: Rect, pixels: &[u32]) -> Result<(), CarteError> {
        let texture = self
            .textures
            .get_mut(&id.raw())
            .ok_or(CarteError::UnknownSurface)?;
        if rect.is_empty() || !Rect::new(0, 0, texture.width, texture.height).contains(&rect) {
            return Err(CarteError::Bounds);
        }
        if area(rect.w, rect.h)? != pixels.len() {
            return Err(CarteError::Size);
        }
        let (left, top) = (
            u32::try_from(rect.x).map_err(|_| CarteError::Bounds)?,
            u32::try_from(rect.y).map_err(|_| CarteError::Bounds)?,
        );
        let width = usize::try_from(rect.w).map_err(|_| CarteError::Bounds)?;
        for (row, line) in (0..rect.h).zip(pixels.chunks_exact(width)) {
            let start =
                at(texture.width, left, top.saturating_add(row)).ok_or(CarteError::Bounds)?;
            let end = start.checked_add(width).ok_or(CarteError::Bounds)?;
            texture
                .pixels
                .get_mut(start..end)
                .ok_or(CarteError::Bounds)?
                .copy_from_slice(line);
        }
        Ok(())
    }

    fn share(&mut self, id: SurfaceId) -> Result<Partagee, CarteError> {
        let Some((width, height)) = self.surface(id).filter(|_| !id.is_system()) else {
            return Err(CarteError::UnknownSurface);
        };
        if self.pass.is_some() || self.partages.contains_key(&id.raw()) {
            return Err(CarteError::Sequence);
        }
        let shared = Partagee::of(width, height).ok_or(CarteError::Size)?;
        let left = room(id, self.budget, self.used, self.system_used, self.reserve);
        if shared.bytes() > left {
            return Err(CarteError::Budget);
        }
        self.resources = self.resources.saturating_add(1);
        let resource = self.resources;
        let shared = Partagee { resource, ..shared };
        let words = usize::try_from(shared.bytes() / 4).map_err(|_| CarteError::Size)?;
        self.used = self.used.saturating_add(shared.bytes());
        self.partages
            .insert(id.raw(), (shared, alloc::vec![0; words]));
        Ok(shared)
    }

    fn unshare(&mut self, id: SurfaceId) -> Result<(), CarteError> {
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        if !self.partages.contains_key(&id.raw()) {
            return Err(CarteError::UnknownSurface);
        }
        self.recall(id.raw());
        Ok(())
    }

    fn absorb(&mut self, zones: &[Abime], _alone: bool) -> Result<(), CarteError> {
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        for abime in zones {
            let shared = self.partages.contains_key(&abime.surface.raw());
            let size = self.surface(abime.surface).filter(|_| shared);
            abime.judge(size)?;
        }
        for abime in zones {
            let pixels = self.painted(abime).ok_or(CarteError::Bounds)?;
            self.update(abime.surface, abime.zone, &pixels)?;
        }
        Ok(())
    }

    fn forget(&mut self, id: SurfaceId) {
        self.recall(id.raw());
        if let Some(texture) = self.textures.remove(&id.raw()) {
            let freed = bytes(texture.pixels.len());
            self.used = self.used.saturating_sub(freed);
            if id.is_system() {
                self.system_used = self.system_used.saturating_sub(freed);
            }
        }
    }

    fn surface(&self, id: SurfaceId) -> Option<(u32, u32)> {
        self.textures.get(&id.raw()).map(|t| (t.width, t.height))
    }

    fn begin(&mut self, clip: Rect, clear: u32) -> Result<(), CarteError> {
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        if clip.is_empty() || !Rect::new(0, 0, self.width, self.height).contains(&clip) {
            return Err(CarteError::Bounds);
        }
        self.pass = Some(clip);
        self.counters.passes = self.counters.passes.saturating_add(1);
        let origin = self.inside(&clip)?;
        self.fill(origin, (clip.w, clip.h), Ink::Replace, |_, _| {
            Some(clear | 0xFF00_0000)
        })
    }

    fn draw(&mut self, tirage: &Tirage) -> Result<(), CarteError> {
        self.counters.draws = self.counters.draws.saturating_add(1);
        match *tirage {
            Tirage::Aplat { dst, color } => {
                let origin = self.inside(&dst)?;
                self.fill(origin, (dst.w, dst.h), Ink::Blend, |_, _| Some(color))
            }
            Tirage::Couche {
                dst,
                surface,
                x,
                y,
                opacity,
                opaque,
            } => {
                let origin = self.inside(&dst)?;
                // La texture sort de la carte le temps du tirage : l'écran
                // et elle ne s'empruntent pas en même temps.
                let texture = self
                    .textures
                    .remove(&surface.raw())
                    .ok_or(CarteError::UnknownSurface)?;
                let texel = |col: u32, row: u32| {
                    let (sx, sy) = (x.checked_add(col)?, y.checked_add(row)?);
                    if sx >= texture.width || sy >= texture.height {
                        return None;
                    }
                    let pixel = at(texture.width, sx, sy).and_then(|i| texture.pixels.get(i))?;
                    Some(opale_scene::scale(*pixel, opacity))
                };
                let ink = if opaque { Ink::Opaque } else { Ink::Blend };
                let done = self.fill(origin, (dst.w, dst.h), ink, texel);
                self.textures.insert(surface.raw(), texture);
                done
            }
            Tirage::Ombre {
                dst,
                porteur,
                portee,
                force,
            } => {
                let origin = self.inside(&dst)?;
                let from = |at: i32, start: i32, step: u32| {
                    i64::from(at)
                        .saturating_sub(i64::from(start))
                        .saturating_add(i64::from(step))
                };
                self.fill(origin, (dst.w, dst.h), Ink::Blend, |col, row| {
                    let x = degrade(from(dst.x, porteur.x, col), porteur.w, portee);
                    let y = degrade(from(dst.y, porteur.y, row), porteur.h, portee);
                    let alpha = u32::from(force)
                        .saturating_mul(x)
                        .saturating_mul(y)
                        .saturating_add(1 << 15)
                        >> 16;
                    Some(alpha << 24)
                })
            }
            Tirage::Flou { dst, pas } => {
                let origin = self.inside(&dst)?;
                self.blur(origin, (dst.w, dst.h), pas, true)?;
                self.blur(origin, (dst.w, dst.h), pas, false)
            }
        }
    }

    fn end(&mut self) -> Result<(), CarteError> {
        self.pass.take().map(|_| ()).ok_or(CarteError::Sequence)
    }

    fn abandon(&mut self) {
        self.pass = None;
    }

    fn present(&mut self) -> Result<(), CarteError> {
        if self.pass.is_some() {
            return Err(CarteError::Sequence);
        }
        self.counters.presents = self.counters.presents.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use opale_scene::{Draw, Pass};

    fn sid(n: u32) -> SurfaceId {
        let mut registre = opale_scene::registre::Registre::new(opale_scene::registre::Bornes {
            surfaces: usize::MAX,
            surfaces_per_client: usize::MAX,
            layers: usize::MAX,
            layers_per_client: usize::MAX,
        });
        let client = opale_scene::registre::ClientId(0);
        (0..=n)
            .map(|i| registre.open(client, i).unwrap())
            .last()
            .unwrap()
    }

    #[test]
    fn over_is_exact_at_the_ends_and_rounds_in_between() {
        assert_eq!(
            over(0xFF11_2233, 0xFF99_8877),
            0xFF11_2233,
            "opaque : la source"
        );
        assert_eq!(over(0, 0xFF99_8877), 0xFF99_8877, "transparente : le fond");
        // Alpha 128 : le fond compte pour 127 / 255. Alpha : 128 + 127 = 255 ;
        // rouge : 64 + (153 × 127 + 127) / 255 = 64 + 76 = 140 = 0x8C.
        assert_eq!(over(0x8040_0000, 0xFF99_0000), 0xFF8C_0000);
        // Source non prémultipliée d'un client hostile : borné, pas de débordement.
        assert_eq!(over(0x00FF_FFFF, 0xFFFF_FFFF), 0xFFFF_FFFF);
    }

    #[test]
    fn the_card_refuses_what_is_out_of_sequence_or_out_of_bounds() {
        assert_eq!(FausseCarte::new(0, 4).err(), Some(CarteError::Size));
        assert_eq!(
            FausseCarte::new(MAX_SIDE + 1, 4).err(),
            Some(CarteError::Size)
        );
        let mut carte = FausseCarte::new(4, 4).unwrap();
        let aplat = Tirage::Aplat {
            dst: Rect::new(0, 0, 1, 1),
            color: 0xFF00_0000,
        };
        assert_eq!(carte.draw(&aplat), Err(CarteError::Sequence));
        assert_eq!(carte.end(), Err(CarteError::Sequence));
        assert_eq!(
            carte.begin(Rect::new(2, 2, 3, 1), 0),
            Err(CarteError::Bounds)
        );
        assert_eq!(
            carte.begin(Rect::new(-1, 0, 2, 1), 0),
            Err(CarteError::Bounds)
        );
        carte.begin(Rect::new(1, 1, 2, 2), 0xFF00_0000).unwrap();
        assert_eq!(
            carte.begin(Rect::new(0, 0, 1, 1), 0),
            Err(CarteError::Sequence)
        );
        assert_eq!(carte.present(), Err(CarteError::Sequence));
        // Hors de la passe, quoique dans l'écran.
        assert_eq!(carte.draw(&aplat), Err(CarteError::Bounds));
        let couche = |x| Tirage::Couche {
            dst: Rect::new(1, 1, 2, 1),
            surface: sid(1),
            x,
            y: 0,
            opacity: 255,
            opaque: false,
        };
        assert_eq!(carte.draw(&couche(0)), Err(CarteError::UnknownSurface));
        assert_eq!(carte.upload(sid(1), 2, 1, &[0; 3]), Err(CarteError::Size));
        carte.upload(sid(1), 2, 1, &[0xFF00_00FF; 2]).unwrap();
        // Un pixel de trop à droite de la surface.
        assert_eq!(carte.draw(&couche(1)), Err(CarteError::Bounds));
        assert_eq!(
            carte.surface(sid(1)),
            Some((2, 1)),
            "la surface survit au refus"
        );
        carte.draw(&couche(0)).unwrap();
        carte.end().unwrap();
        carte.present().unwrap();
        // Rien n'a été écrit hors de la passe.
        let o = 0xFF00_0000;
        let b = 0xFF00_00FF;
        assert_eq!(
            carte.pixels(),
            [0, 0, 0, 0, 0, b, b, 0, 0, o, o, 0, 0, 0, 0, 0]
        );
        carte.forget(sid(1));
        assert_eq!(carte.surface(sid(1)), None);
    }

    #[test]
    fn the_card_keeps_a_bounded_number_of_surfaces() {
        let mut carte = FausseCarte::new(1, 1).unwrap();
        for i in 0..u32::try_from(MAX_SURFACES - SYSTEM_SURFACES).unwrap() {
            carte.upload(sid(i), 1, 1, &[0]).unwrap();
        }
        assert_eq!(
            carte.upload(sid(1000), 1, 1, &[0]),
            Err(CarteError::TooManySurfaces)
        );
        // Remplacer une surface connue reste permis.
        carte.upload(sid(3), 1, 1, &[1]).unwrap();
    }

    fn pass(clip: Rect, draws: Vec<Draw>) -> Frame {
        Frame {
            passes: vec![Pass {
                clip,
                clear: 0,
                draws,
            }],
        }
    }

    #[test]
    fn an_empty_frame_never_reaches_the_card() {
        let mut carte = FausseCarte::new(4, 4).unwrap();
        assert_eq!(render(&mut carte, &Frame::default()), Ok(Stats::default()));
        assert_eq!(carte.counters(), Counters::default());
    }

    #[test]
    fn a_frame_out_of_bounds_is_refused_before_anything_is_drawn() {
        let mut carte = FausseCarte::new(4, 4).unwrap();
        let fill = |dst| Draw {
            dst,
            source: Source::Fill(0xFFFF_FFFF),
            system: false,
        };
        let good = Pass {
            clip: Rect::new(0, 0, 2, 2),
            clear: 0,
            draws: vec![fill(Rect::new(0, 0, 2, 2))],
        };
        for bad in [
            pass(Rect::new(0, 0, 5, 1), vec![]),
            pass(Rect::new(0, 0, 0, 1), vec![]),
            pass(Rect::new(0, 0, 2, 2), vec![fill(Rect::new(1, 1, 2, 2))]),
            pass(Rect::new(0, 0, 2, 2), vec![fill(Rect::new(1, 1, 0, 1))]),
        ] {
            // La passe fautive vient après une passe saine : rien ne doit
            // avoir été rendu pour autant.
            let frame = Frame {
                passes: vec![good.clone(), bad.passes[0].clone()],
            };
            assert_eq!(render(&mut carte, &frame), Err(RenduError::Bounds));
        }
        let many = Frame {
            passes: vec![good.clone(); MAX_PASSES + 1],
        };
        assert_eq!(render(&mut carte, &many), Err(RenduError::TooLarge));
        let crowded = pass(
            Rect::new(0, 0, 2, 2),
            vec![fill(Rect::new(0, 0, 1, 1)); MAX_DRAWS + 1],
        );
        assert_eq!(render(&mut carte, &crowded), Err(RenduError::TooLarge));
        assert_eq!(carte.counters(), Counters::default());
        assert!(carte.pixels().iter().all(|p| *p == 0));
    }

    #[test]
    fn a_surface_covers_only_what_it_has() {
        let mut carte = FausseCarte::new(4, 2).unwrap();
        carte
            .upload(sid(1), 2, 1, &[0xFF00_00AA, 0xFF00_00BB])
            .unwrap();
        let surface = |id, x, y| Draw {
            dst: Rect::new(0, 0, 4, 2),
            source: Source::Surface {
                id: sid(id),
                x,
                y,
                opacity: 255,
            },
            system: false,
        };
        // Surface de 2×1 sur une destination de 4×2, lue à partir de sa
        // colonne 1 ; puis toute hors de la surface ; puis inconnue.
        let frame = pass(
            Rect::new(0, 0, 4, 2),
            vec![
                surface(1, 1, 0),
                surface(1, 2, 0),
                surface(1, 0, 1),
                surface(9, 0, 0),
            ],
        );
        let stats = render(&mut carte, &frame).unwrap();
        assert_eq!(
            stats,
            Stats {
                passes: 1,
                draws: 1,
                skipped: 3,
                pixels: 8
            }
        );
        let o = 0xFF00_0000;
        assert_eq!(carte.pixels(), [0xFF00_00BB, o, o, o, o, o, o, o]);
        assert_eq!(
            carte.counters(),
            Counters {
                passes: 1,
                draws: 1,
                presents: 1
            }
        );
    }
}
