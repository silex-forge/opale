//! `opale-scene` : la scène de composition retenue.
//!
//! L'écran est décrit comme des **couches** posées de l'arrière vers
//! l'avant ; chaque couche est un rectangle rempli d'un aplat ou des pixels
//! d'une surface, avec une opacité. La scène retient ce qui a changé (les
//! zones abîmées) et rend, par image, une **liste de passes et de tirages**
//! qui ne sait rien de la carte ([`Scene::frame`]).
//!
//! Au repos, rien n'est abîmé et l'image est vide : aucun rendu.
//!
//! Ce jalon ne porte que la composition **sans effet** : ni transition, ni
//! matériau, ni rognage à pans (ils viennent avec leurs jalons). La géométrie
//! entière est celle d'Opale : la crate ne dépend de rien.
//!
//! Pixels et couleurs : `0xAARRGGBB`, **prémultipliés** (chaque canal est
//! inférieur ou égal à l'alpha).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;

pub mod registre;

/// Nombre maximal de couches (quota de la conception).
pub const MAX_LAYERS: usize = 64;
/// Parmi elles, celles que seules des couches du système peuvent occuper :
/// les applications ne peuvent pas priver le système de ses couches.
pub const SYSTEM_LAYERS: usize = 8;
/// Nombre maximal de verres dépolis floutés par image (conception, § 3.5) :
/// les suivants, de l'arrière vers l'avant, sont tirés sans flou.
pub const MAX_BLURS: usize = 8;
/// Verres floutés par client, au plus : une application qui pose tous les
/// verres qu'elle peut ne prive pas les autres des leurs.
pub const MAX_BLURS_PER_CLIENT: usize = 2;
/// Nombre maximal de zones abîmées retenues ; au-delà, elles sont fondues
/// dans leur rectangle englobant.
pub const MAX_DAMAGE: usize = 16;

/// Le nombre de pixels d'un rectangle.
fn area(rect: &Rect) -> u64 {
    u64::from(rect.w).saturating_mul(u64::from(rect.h))
}

/// Ajoute une zone à une liste de zones : rien si elle y est déjà ; celles
/// qu'elle couvre partent ; au-delà de [`MAX_DAMAGE`], toutes sont fondues
/// dans leur rectangle englobant.
pub fn gather(zones: &mut Vec<Rect>, zone: Rect) {
    if zone.is_empty() || zones.iter().any(|z| z.contains(&zone)) {
        return;
    }
    zones.retain(|z| !zone.contains(z));
    if zones.len() >= MAX_DAMAGE {
        let all = zones.iter().fold(zone, |all, z| all.union(z));
        zones.clear();
        zones.push(all);
    } else {
        zones.push(zone);
    }
}

/// Un rectangle en pixels entiers ; `x` et `y` peuvent être négatifs (une
/// couche peut dépasser de l'écran).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Bord gauche.
    pub x: i32,
    /// Bord haut.
    pub y: i32,
    /// Largeur.
    pub w: u32,
    /// Hauteur.
    pub h: u32,
}

impl Rect {
    /// Un rectangle.
    #[must_use]
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    /// Sans surface.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    /// Bord droit, exclu (sur 64 bits : aucun débordement possible).
    #[must_use]
    pub fn right(&self) -> i64 {
        i64::from(self.x).saturating_add(i64::from(self.w))
    }

    /// Bord bas, exclu.
    #[must_use]
    pub fn bottom(&self) -> i64 {
        i64::from(self.y).saturating_add(i64::from(self.h))
    }

    /// Entre deux bords : le rectangle, vide si les bords se croisent ou
    /// sortent de ce qu'un rectangle sait dire.
    #[must_use]
    pub fn from_edges(left: i64, top: i64, right: i64, bottom: i64) -> Self {
        // Une étendue négative est vide ; une étendue trop grande est bornée.
        let size = |from: i64, to: i64| {
            u32::try_from(to.saturating_sub(from).clamp(0, i64::from(u32::MAX))).unwrap_or(0)
        };
        match (i32::try_from(left), i32::try_from(top)) {
            (Ok(x), Ok(y)) => Self {
                x,
                y,
                w: size(left, right),
                h: size(top, bottom),
            },
            _ => Self::default(),
        }
    }

    /// La partie commune ; vide s'il n'y en a pas.
    #[must_use]
    pub fn intersect(&self, other: &Rect) -> Rect {
        let rect = Self::from_edges(
            i64::from(self.x).max(i64::from(other.x)),
            i64::from(self.y).max(i64::from(other.y)),
            self.right().min(other.right()),
            self.bottom().min(other.bottom()),
        );
        if rect.is_empty() {
            Rect::default()
        } else {
            rect
        }
    }

    /// Le plus petit rectangle qui contient les deux ; un rectangle vide ne
    /// compte pas.
    #[must_use]
    pub fn union(&self, other: &Rect) -> Rect {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        Self::from_edges(
            i64::from(self.x).min(i64::from(other.x)),
            i64::from(self.y).min(i64::from(other.y)),
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        )
    }

    /// `other` est tout entier dans ce rectangle.
    #[must_use]
    pub fn contains(&self, other: &Rect) -> bool {
        other.is_empty() || self.intersect(other) == *other
    }
}

/// Identifiant d'une surface : des pixels que la carte garde en texture.
///
/// **Personne ne fabrique l'identifiant d'une surface d'application** : il
/// n'a pas de constructeur public. Seul le registre
/// ([`registre::Registre::open`]) en délivre, pour le client qui la
/// demande ; le système a sa moitié ([`SurfaceId::system`]). Une scène ne
/// se construit donc qu'à travers le registre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SurfaceId(u32);

impl SurfaceId {
    /// Le premier identifiant des surfaces du système : aucune application
    /// ne reçoit un identifiant de cette moitié.
    pub const SYSTEM: u32 = 0x8000_0000;

    /// La surface du système de ce rang.
    #[must_use]
    pub const fn system(rank: u32) -> Self {
        Self(Self::SYSTEM | rank)
    }

    /// Cette surface est-elle du système ?
    #[must_use]
    pub const fn is_system(self) -> bool {
        self.0 >= Self::SYSTEM
    }

    /// Le nombre sous l'identifiant (clé de table, journal). On ne refait
    /// pas un identifiant à partir de lui.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Réservé au registre.
    pub(crate) const fn application(raw: u32) -> Self {
        Self(raw)
    }
}

/// Identifiant d'une couche, avec son propriétaire.
///
/// Comme pour les surfaces, **personne ne fabrique l'identifiant d'une
/// couche d'application** : le registre le délivre
/// ([`registre::Registre::open_layer`]) et y inscrit le client. Une
/// application ne peut donc ni nommer la couche d'une autre ou du système
/// (le registre ne traduit que ses propres numéros), ni occuper d'avance
/// un identifiant. Le système a sa moitié ([`LayerId::system`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayerId {
    raw: u32,
    /// Le client propriétaire ; sans objet pour une couche du système.
    client: u32,
}

impl LayerId {
    /// Le premier identifiant des couches du système.
    pub const SYSTEM: u32 = 0x8000_0000;

    /// La couche du système de ce rang.
    #[must_use]
    pub const fn system(rank: u32) -> Self {
        Self {
            raw: Self::SYSTEM | rank,
            client: u32::MAX,
        }
    }

    /// Cette couche est-elle du système ?
    #[must_use]
    pub const fn is_system(self) -> bool {
        self.raw >= Self::SYSTEM
    }

    /// Le nombre sous l'identifiant (journal). On ne refait pas un
    /// identifiant à partir de lui.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Le client à qui est cette couche ; `None` pour une couche du
    /// système.
    #[must_use]
    pub const fn owner(self) -> Option<registre::ClientId> {
        if self.is_system() {
            None
        } else {
            Some(registre::ClientId(self.client))
        }
    }

    /// Réservé au registre.
    pub(crate) const fn application(raw: u32, client: registre::ClientId) -> Self {
        Self {
            raw,
            client: client.0,
        }
    }
}

/// Ce qui remplit une couche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content {
    /// Une couleur prémultipliée.
    Fill(u32),
    /// Les pixels d'une surface, son coin haut gauche posé sur celui de la
    /// couche, à l'échelle 1.
    Surface(SurfaceId),
}

/// Ce qu'une couche fait de ce qui est derrière elle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Material {
    /// Rien : elle est posée par-dessus.
    #[default]
    None,
    /// Verre dépoli : ce que l'écran porte sous la couche, dans son
    /// rectangle, est flouté avant qu'elle soit posée. Le flou ne lit que
    /// dans ce rectangle (ses bords sont prolongés) et ne suit pas l'opacité
    /// de la couche ; une couche d'opacité nulle ne floute rien.
    Blur,
}

/// Largeur du dégradé d'une ombre : à cheval sur le bord de ce qui la
/// porte, moitié dehors, moitié dedans. Des puissances de deux seulement :
/// les calculs du nuanceur sont alors exacts, et l'image la même sur toute
/// carte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// 16 pixels.
    Short,
    /// 32 pixels.
    Medium,
    /// 64 pixels.
    Long,
}

impl Reach {
    /// La plus grande largeur, en pixels.
    pub const MAX: u32 = 64;

    /// La largeur du dégradé, en pixels.
    #[must_use]
    pub const fn pixels(self) -> u32 {
        match self {
            Self::Short => 16,
            Self::Medium => 32,
            Self::Long => Self::MAX,
        }
    }
}

/// L'ombre portée d'une couche : noire, de la forme de son rectangle,
/// tirée juste derrière elle et **seulement hors de son rectangle** — une
/// couche translucide ne s'assombrit pas de sa propre ombre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shadow {
    /// Force au plus sombre, sur 255 ; multipliée par l'opacité de la
    /// couche.
    pub strength: u8,
    /// Largeur du dégradé.
    pub reach: Reach,
    /// De combien de pixels elle est plus bas que la couche.
    pub drop: u8,
}

/// Une couche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layer {
    /// Son identifiant, unique dans la scène.
    pub id: LayerId,
    /// Où elle est posée à l'écran.
    pub rect: Rect,
    /// Ce qui la remplit.
    pub content: Content,
    /// Opacité : 255, opaque.
    pub opacity: u8,
    /// Couche du système : toujours opaque et toujours devant les couches
    /// des applications (exigence OJ-7). Une application ne recouvre jamais
    /// une fenêtre du système, et ne se voit jamais à travers elle.
    pub system: bool,
    /// Son matériau ; une couche du système n'en a pas.
    pub material: Material,
    /// Son ombre portée. Celle d'une application n'assombrit jamais une
    /// couche du système ni la bande de confiance.
    pub shadow: Option<Shadow>,
}

impl Layer {
    /// Le rectangle qui porte l'ombre : celui de la couche, descendu.
    fn caster(&self, shadow: Shadow) -> Rect {
        Rect {
            y: self.rect.y.saturating_add(i32::from(shadow.drop)),
            ..self.rect
        }
    }

    /// Jusqu'où va son ombre ; vide si elle n'en a pas.
    fn halo(&self) -> Rect {
        let Some(shadow) = self.shadow else {
            return Rect::default();
        };
        if self.rect.is_empty() || self.opacity == 0 || shadow.strength == 0 {
            return Rect::default();
        }
        let caster = self.caster(shadow);
        let half = i64::from(shadow.reach.pixels() / 2);
        // Un bord qui sort des nombres est ramené au premier : il est hors
        // de tout écran, et l'autre bord garde son ombre.
        let from = |edge: i32| {
            i64::from(edge)
                .saturating_sub(half)
                .max(i64::from(i32::MIN))
        };
        Rect::from_edges(
            from(caster.x),
            from(caster.y),
            caster.right().saturating_add(half),
            caster.bottom().saturating_add(half),
        )
    }

    /// Tout ce qu'elle peut changer à l'écran : elle et son ombre.
    fn footprint(&self) -> Rect {
        self.rect.union(&self.halo())
    }

    /// Les morceaux de son ombre : au-dessus d'elle, au-dessous, à gauche,
    /// à droite. L'ombre déborde toujours à gauche, à droite et en bas ; très
    /// descendue, elle peut commencer plus bas que le haut de la couche, et
    /// même plus bas que son bas.
    fn halo_pieces(&self) -> [Rect; 4] {
        let (halo, own) = (self.halo(), self.rect);
        if halo.is_empty() {
            return [Rect::default(); 4];
        }
        let (left, top) = (i64::from(halo.x), i64::from(halo.y));
        let (right, bottom) = (halo.right(), halo.bottom());
        let (own_left, own_top) = (i64::from(own.x), i64::from(own.y));
        let (from, to) = (top.max(own_top), own.bottom());
        [
            Rect::from_edges(left, top, right, own_top),
            Rect::from_edges(left, top.max(own.bottom()), right, bottom),
            Rect::from_edges(left, from, own_left, to),
            Rect::from_edges(own.right(), from, right, to),
        ]
    }
}

/// Refus de la scène.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneError {
    /// Plus de [`MAX_LAYERS`] couches.
    TooManyLayers,
    /// Une couche porte déjà cet identifiant.
    DuplicateLayer,
    /// Aucune couche de cet identifiant.
    UnknownLayer,
    /// Une couche du système ne peut pas être translucide.
    SystemLayerMustBeOpaque,
    /// Une couche d'application ne montre pas une surface du système, ni
    /// une couche du système une surface d'application.
    ForeignSurface,
    /// La marque « du système » d'une couche et son identifiant se
    /// contredisent : une couche du système porte un identifiant du système
    /// ([`LayerId::system`]), une couche d'application un identifiant du
    /// registre.
    ForeignLayer,
    /// La bande de confiance dépasse de l'écran.
    OutOfScreen,
    /// Une couleur dont un canal dépasse l'alpha.
    NotPremultiplied,
    /// Une couche d'application donnée devant une couche du système.
    BehindSystem,
}

/// Le refus d'une scène entière ([`Scene::replace`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejet {
    /// Le rang de la couche fautive ; aucun si ce n'est pas une couche.
    pub rank: Option<usize>,
    /// Ce qui ne va pas.
    pub error: SceneError,
}

/// Une couleur prémultipliée fois une opacité, arrondie au plus proche.
#[must_use]
pub fn scale(color: u32, opacity: u8) -> u32 {
    let mut out = [0u8; 4];
    for (o, c) in out.iter_mut().zip(color.to_le_bytes()) {
        *o = faded(c, opacity);
    }
    u32::from_le_bytes(out)
}

/// Un canal fois une opacité, arrondi au plus proche.
fn faded(channel: u8, opacity: u8) -> u8 {
    let product = u32::from(channel)
        .saturating_mul(u32::from(opacity))
        .saturating_add(127);
    u8::try_from(product.checked_div(255).unwrap_or(0)).unwrap_or(u8::MAX)
}

fn premultiplied(color: u32) -> bool {
    let [b, g, r, a] = color.to_le_bytes();
    b <= a && g <= a && r <= a
}

/// D'où viennent les pixels d'un tirage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Une couleur prémultipliée, opacité de la couche déjà appliquée.
    Fill(u32),
    /// Une surface : le pixel (`x`, `y`) de la surface va au coin haut gauche
    /// du rectangle de destination.
    Surface {
        /// La surface.
        id: SurfaceId,
        /// Colonne de départ dans la surface.
        x: u32,
        /// Ligne de départ dans la surface.
        y: u32,
        /// Opacité de la couche.
        opacity: u8,
    },
    /// Le flou de ce que l'écran porte déjà dans le rectangle de
    /// destination, qui est le rectangle visible entier d'une couche de
    /// matériau [`Material::Blur`].
    Blur,
    /// L'ombre d'un rectangle, là où la destination la montre.
    Shadow {
        /// Le rectangle qui la porte, à l'écran.
        caster: Rect,
        /// Largeur du dégradé.
        reach: Reach,
        /// Force, opacité de la couche déjà appliquée.
        strength: u8,
    },
}

/// Un tirage : un rectangle de l'écran, déjà rogné à sa passe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Draw {
    /// Destination à l'écran.
    pub dst: Rect,
    /// Source des pixels.
    pub source: Source,
    /// Tirage d'une couche du système : rien ne doit se voir à travers lui,
    /// même là où sa surface est transparente ou absente.
    pub system: bool,
}

/// Une passe : une zone de l'écran recomposée depuis le fond.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    /// La zone ; rien n'est écrit en dehors.
    pub clip: Rect,
    /// Couleur opaque dont la zone est d'abord remplie.
    pub clear: u32,
    /// Les tirages, de l'arrière vers l'avant.
    pub draws: Vec<Draw>,
}

/// Une image à rendre. Sans passe : rien n'a changé, rien n'est à rendre.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frame {
    /// Les passes ; leurs zones peuvent se recouvrir sans dommage, chacune
    /// repartant du fond.
    pub passes: Vec<Pass>,
}

/// La scène.
#[derive(Debug, Clone)]
pub struct Scene {
    screen: Rect,
    /// Là où les couches d'applications se voient : l'écran moins la bande
    /// de confiance.
    app_area: Rect,
    background: u32,
    layers: Vec<Layer>,
    damage: Vec<Rect>,
    /// Compte des dégâts marqués, et sa valeur à la dernière image
    /// demandée : `done` ne vide que si rien n'a été abîmé depuis.
    epoch: u64,
    framed: core::cell::Cell<Option<u64>>,
}

impl Scene {
    /// Une scène vide sur un écran de cette taille ; `background` est rendu
    /// opaque (son alpha est forcé). Tout l'écran est à rendre.
    #[must_use]
    pub fn new(width: u32, height: u32, background: u32) -> Self {
        let screen = Rect::new(0, 0, width, height);
        let mut scene = Self {
            screen,
            app_area: screen,
            background: background | 0xFF00_0000,
            layers: Vec::new(),
            damage: Vec::new(),
            epoch: 0,
            framed: core::cell::Cell::new(None),
        };
        scene.mark(screen);
        scene
    }

    /// L'écran.
    #[must_use]
    pub fn screen(&self) -> Rect {
        self.screen
    }

    /// La couleur du fond.
    #[must_use]
    pub fn background(&self) -> u32 {
        self.background
    }

    /// Les couches, de l'arrière vers l'avant.
    #[must_use]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// La bande de confiance : les lignes du haut de l'écran où **rien
    /// d'une application n'est jamais dessiné** — ni couche, ni verre. Seuls
    /// le fond et les couches du système s'y voient. C'est là que le
    /// système montre ce qu'aucune application ne peut imiter (par exemple
    /// la marque qui accompagne une vraie invite de phrase secrète).
    #[must_use]
    pub fn trust_band(&self) -> Rect {
        let rows = u32::try_from(i64::from(self.app_area.y)).unwrap_or(0);
        Rect::new(0, 0, self.screen.w, rows)
    }

    /// Pose la bande de confiance : `rows` lignes en haut de l'écran (0 :
    /// pas de bande). Tout l'écran est à recomposer.
    pub fn set_trust_band(&mut self, rows: u32) -> Result<(), SceneError> {
        let top = i32::try_from(rows).map_err(|_| SceneError::OutOfScreen)?;
        let rest = self
            .screen
            .h
            .checked_sub(rows)
            .ok_or(SceneError::OutOfScreen)?;
        self.app_area = Rect::new(0, top, self.screen.w, rest);
        self.mark(self.screen);
        Ok(())
    }

    /// Là où cette couche se voit : dans l'écran ; hors de la bande de
    /// confiance si elle est d'une application.
    fn seen(&self, layer: &Layer) -> Rect {
        layer.rect.intersect(&self.area(layer))
    }

    /// Là où cette couche a le droit de paraître, elle et son ombre.
    fn area(&self, layer: &Layer) -> Rect {
        if layer.system {
            self.screen
        } else {
            self.app_area
        }
    }

    /// Cette couche est-elle un aplat opaque qui recouvre toute cette zone ?
    /// Une surface n'est jamais tenue pour opaque : la scène ne connaît pas
    /// ses pixels.
    fn hides(&self, layer: &Layer, zone: &Rect) -> bool {
        layer.opacity == u8::MAX
            && matches!(layer.content, Content::Fill(c) if c >= 0xFF00_0000)
            && self.seen(layer).contains(zone)
    }

    /// Les verres floutés, de l'arrière vers l'avant : les verres qui se
    /// voient, [`MAX_BLURS_PER_CLIENT`] au plus par client et [`MAX_BLURS`]
    /// en tout. Les autres sont tirés sans flou : le coût d'une image ne
    /// croît pas avec le nombre de verres posés, et un client ne prend pas
    /// la part des autres.
    ///
    /// Un verre qu'une seule couche devant lui recouvre en entier d'un
    /// aplat opaque ne se voit pas et ne compte pas. (Un verre caché par
    /// plusieurs couches réunies compte encore : leur union n'est pas
    /// calculée.)
    fn frosted(&self) -> Vec<LayerId> {
        let mut chosen: Vec<LayerId> = Vec::new();
        for (rank, layer) in self.layers.iter().enumerate() {
            if chosen.len() >= MAX_BLURS {
                break;
            }
            let seen = self.seen(layer);
            if layer.material != Material::Blur || layer.opacity == 0 || seen.is_empty() {
                continue;
            }
            let hidden = self
                .layers
                .iter()
                .skip(rank.saturating_add(1))
                .any(|above| self.hides(above, &seen));
            let owner = layer.id.owner();
            let held = chosen.iter().filter(|id| id.owner() == owner).count();
            if !hidden && held < MAX_BLURS_PER_CLIENT {
                chosen.push(layer.id);
            }
        }
        chosen
    }

    /// Cette couche est-elle un verre flouté ?
    #[must_use]
    pub fn is_frosted(&self, id: LayerId) -> bool {
        self.frosted().contains(&id)
    }

    /// Après un changement : les verres qui ont gagné ou perdu leur flou
    /// sont à refaire, même si rien n'a changé chez eux.
    fn refrost(&mut self, before: &[LayerId]) {
        let after = self.frosted();
        let changed: Vec<Rect> = self
            .layers
            .iter()
            .filter(|l| before.contains(&l.id) != after.contains(&l.id))
            .map(|l| self.seen(l))
            .collect();
        for rect in changed {
            self.mark(rect);
        }
    }

    /// Quelque chose est à rendre.
    #[must_use]
    pub fn is_damaged(&self) -> bool {
        !self.damage.is_empty()
    }

    /// Tout l'écran est à recomposer : ce que la carte en portait est perdu.
    pub fn repaint(&mut self) {
        self.mark(self.screen);
    }

    /// Cette zone de l'écran est à recomposer.
    pub fn refresh(&mut self, zone: Rect) {
        self.mark(zone);
    }

    /// Retient une zone abîmée (rognée à l'écran).
    fn mark(&mut self, rect: Rect) {
        let rect = rect.intersect(&self.screen);
        if rect.is_empty() {
            return;
        }
        // Compté avant de regarder si la zone est déjà abîmée : un dégât
        // contenu dans une zone qu'une image partie est en train de rendre
        // n'est pas dans cette image, et `done` ne doit pas l'effacer.
        self.epoch = self.epoch.wrapping_add(1);
        gather(&mut self.damage, rect);
    }

    fn check(layer: &Layer) -> Result<(), SceneError> {
        if let Content::Fill(color) = layer.content
            && !premultiplied(color)
        {
            return Err(SceneError::NotPremultiplied);
        }
        if let Content::Surface(id) = layer.content
            && id.is_system() != layer.system
        {
            return Err(SceneError::ForeignSurface);
        }
        let translucent_fill = matches!(layer.content, Content::Fill(c) if c < 0xFF00_0000);
        if layer.system
            && (layer.opacity != u8::MAX || translucent_fill || layer.material != Material::None)
        {
            return Err(SceneError::SystemLayerMustBeOpaque);
        }
        Ok(())
    }

    fn position(&self, id: LayerId) -> Result<usize, SceneError> {
        self.layers
            .iter()
            .position(|l| l.id == id)
            .ok_or(SceneError::UnknownLayer)
    }

    /// Nombre de couches d'applications : elles sont toutes derrière les
    /// couches du système.
    fn applications(&self) -> usize {
        self.layers.iter().take_while(|l| !l.system).count()
    }

    /// Range une couche devant celles de sa sorte : devant tout pour une
    /// couche du système, devant les applications et derrière le système
    /// pour les autres.
    fn place(&mut self, layer: Layer) {
        let position = if layer.system {
            self.layers.len()
        } else {
            self.applications()
        };
        self.layers.insert(position, layer);
    }

    /// Pose une couche devant les autres couches de sa sorte ; une couche
    /// d'application reste derrière toutes celles du système.
    pub fn push(&mut self, layer: Layer) -> Result<(), SceneError> {
        // Jugé à la pose seulement : aucun changement ne touche ensuite à
        // l'identifiant ni à la marque d'une couche.
        if layer.id.is_system() != layer.system {
            return Err(SceneError::ForeignLayer);
        }
        Self::check(&layer)?;
        // Une part des couches n'est qu'au système.
        let apps = self.layers.iter().filter(|l| !l.system).count();
        let full = self.layers.len() >= MAX_LAYERS
            || (!layer.system && apps >= MAX_LAYERS.saturating_sub(SYSTEM_LAYERS));
        if full {
            return Err(SceneError::TooManyLayers);
        }
        if self.layers.iter().any(|l| l.id == layer.id) {
            return Err(SceneError::DuplicateLayer);
        }
        // Une couche neuve peut changer le flou des autres : un aplat
        // opaque qui cache un verre le sort du compte, et le verre suivant
        // (du même client, ou le neuvième) prend sa part. Celui-là est à
        // refaire, même si la couche neuve ne le touche pas.
        let frosted = self.frosted();
        self.place(layer);
        self.mark(layer.footprint());
        self.refrost(&frosted);
        Ok(())
    }

    /// Juge une scène entière, sans rien changer.
    fn judge(&self, layers: &[Layer], rows: u32) -> Result<(), Rejet> {
        if rows > self.screen.h || i32::try_from(rows).is_err() {
            return Err(Rejet {
                rank: None,
                error: SceneError::OutOfScreen,
            });
        }
        let mut apps = 0_usize;
        for (rank, layer) in layers.iter().enumerate() {
            let refused = |error| {
                Err(Rejet {
                    rank: Some(rank),
                    error,
                })
            };
            if layer.id.is_system() != layer.system {
                return refused(SceneError::ForeignLayer);
            }
            if let Err(error) = Self::check(layer) {
                return refused(error);
            }
            if !layer.system {
                if apps != rank {
                    return refused(SceneError::BehindSystem);
                }
                apps = apps.saturating_add(1);
            }
            if rank >= MAX_LAYERS || apps > MAX_LAYERS.saturating_sub(SYSTEM_LAYERS) {
                return refused(SceneError::TooManyLayers);
            }
            let mut before = layers.iter().take(rank);
            if before.any(|l| l.id == layer.id) {
                return refused(SceneError::DuplicateLayer);
            }
        }
        Ok(())
    }

    /// Remplace toute la scène : les couches, de l'arrière vers l'avant, la
    /// couleur du fond (rendue opaque) et la bande de confiance (`rows`
    /// lignes). Tout est jugé d'abord ; prise, seules les différences avec
    /// l'ancienne sont abîmées : une couche neuve, partie ou changée, ou qui a
    /// changé de place parmi celles qui restent.
    ///
    /// # Errors
    ///
    /// [`Rejet`] ; la scène est alors telle qu'avant.
    pub fn replace(&mut self, layers: &[Layer], background: u32, rows: u32) -> Result<(), Rejet> {
        self.judge(layers, rows)?;
        let background = background | 0xFF00_0000;
        let frosted = self.frosted();
        let old = core::mem::replace(&mut self.layers, layers.to_vec());
        if rows != self.trust_band().h {
            // Jugée ci-dessus : elle tient dans l'écran.
            let _ = self.set_trust_band(rows);
        }
        if background != self.background {
            self.background = background;
            self.mark(self.screen);
        }
        for (from, to) in [(old.as_slice(), layers), (layers, old.as_slice())] {
            for layer in from.iter().filter(|layer| !to.contains(layer)) {
                self.mark(layer.footprint());
            }
        }
        // Celles des deux scènes, chacune dans son ordre : deux couches qui se
        // sont croisées ne sont pas toutes deux restées à leur rang.
        let held = |among: &'_ [Layer], layer: &Layer| among.iter().any(|l| l.id == layer.id);
        let before = old.iter().filter(|l| held(layers, l));
        let after = layers.iter().filter(|l| held(&old, l));
        for (was, is) in before.zip(after) {
            if was.id != is.id {
                self.mark(was.footprint());
                self.mark(is.footprint());
            }
        }
        self.refrost(&frosted);
        Ok(())
    }

    /// Retire une couche.
    pub fn remove(&mut self, id: LayerId) -> Result<Layer, SceneError> {
        let frosted = self.frosted();
        let layer = self.layers.remove(self.position(id)?);
        self.mark(layer.footprint());
        self.refrost(&frosted);
        Ok(layer)
    }

    /// Change une couche en place ; rend l'ancienne. La zone d'avant et la
    /// zone d'après sont abîmées si quelque chose a changé.
    fn update(
        &mut self,
        id: LayerId,
        change: impl FnOnce(&mut Layer),
    ) -> Result<Layer, SceneError> {
        let position = self.position(id)?;
        let frosted = self.frosted();
        let slot = self
            .layers
            .get_mut(position)
            .ok_or(SceneError::UnknownLayer)?;
        let before = *slot;
        let mut after = before;
        change(&mut after);
        Self::check(&after)?;
        *slot = after;
        if after != before {
            self.mark(before.footprint());
            self.mark(after.footprint());
            self.refrost(&frosted);
        }
        Ok(before)
    }

    /// Déplace ou redimensionne une couche.
    pub fn set_rect(&mut self, id: LayerId, rect: Rect) -> Result<(), SceneError> {
        self.update(id, |layer| layer.rect = rect).map(|_| ())
    }

    /// Change l'opacité d'une couche ; refusé pour une couche du système.
    pub fn set_opacity(&mut self, id: LayerId, opacity: u8) -> Result<(), SceneError> {
        self.update(id, |layer| layer.opacity = opacity).map(|_| ())
    }

    /// Change le matériau d'une couche ; refusé pour une couche du système.
    pub fn set_material(&mut self, id: LayerId, material: Material) -> Result<(), SceneError> {
        self.update(id, |layer| layer.material = material)
            .map(|_| ())
    }

    /// Donne ou retire son ombre à une couche.
    pub fn set_shadow(&mut self, id: LayerId, shadow: Option<Shadow>) -> Result<(), SceneError> {
        self.update(id, |layer| layer.shadow = shadow).map(|_| ())
    }

    /// Change ce qui remplit une couche.
    pub fn set_content(&mut self, id: LayerId, content: Content) -> Result<(), SceneError> {
        self.update(id, |layer| layer.content = content).map(|_| ())
    }

    /// Passe une couche devant les autres couches de sa sorte. Une couche
    /// d'application ne passe jamais devant une couche du système.
    pub fn raise(&mut self, id: LayerId) -> Result<(), SceneError> {
        let position = self.position(id)?;
        let frosted = self.frosted();
        let layer = self.layers.remove(position);
        self.place(layer);
        if self.layers.get(position).map(|l| l.id) != Some(id) {
            self.mark(layer.footprint());
            self.refrost(&frosted);
        }
        Ok(())
    }

    /// Les pixels d'une couche ont changé dans `rect`, donné dans le repère
    /// de la couche.
    pub fn damage(&mut self, id: LayerId, rect: Rect) -> Result<(), SceneError> {
        let layer = *self
            .layers
            .get(self.position(id)?)
            .ok_or(SceneError::UnknownLayer)?;
        let moved = Rect::from_edges(
            i64::from(layer.rect.x).saturating_add(i64::from(rect.x)),
            i64::from(layer.rect.y).saturating_add(i64::from(rect.y)),
            i64::from(layer.rect.x).saturating_add(rect.right()),
            i64::from(layer.rect.y).saturating_add(rect.bottom()),
        );
        self.mark(moved.intersect(&layer.rect));
        Ok(())
    }

    /// L'image à rendre : une passe par zone abîmée. Sans zone abîmée,
    /// l'image est vide.
    ///
    /// Les zones restent abîmées jusqu'à [`Scene::done`] : une image que la
    /// carte n'a pas pu rendre est redonnée telle quelle, rien n'est perdu.
    #[must_use]
    pub fn frame(&self) -> Frame {
        self.framed.set(Some(self.epoch));
        let passes = self
            .zones()
            .iter()
            .map(|clip| Pass {
                clip: *clip,
                clear: self.background,
                draws: self.draws(clip),
            })
            .collect();
        Frame { passes }
    }

    /// L'image a été rendue et montrée : plus rien n'est abîmé.
    pub fn done(&mut self) {
        // Un dégât marqué depuis la dernière image demandée n'est dans
        // aucune image rendue : tout est gardé (l'image suivante refera
        // aussi les anciennes zones, ce qui est sans dommage). Sans image
        // demandée, rien n'a pu être rendu non plus.
        if self.framed.take() == Some(self.epoch) {
            self.damage.clear();
        }
    }

    /// Les zones à recomposer : les zones abîmées, élargies pour qu'un verre
    /// dépoli touché soit tout entier dans une seule passe. Le flou d'un
    /// pixel dépend de ses voisins dans le verre : il se refait en entier ou
    /// pas du tout, et jamais deux fois dans une image (la seconde passe
    /// lirait des pixels déjà floutés).
    fn zones(&self) -> Vec<Rect> {
        let mut zones = self.damage.clone();
        let frosted = self.frosted();
        let glasses: Vec<Rect> = self
            .layers
            .iter()
            .filter(|l| frosted.contains(&l.id))
            .map(|l| self.seen(l))
            .collect();
        // Chaque tour fond des zones ou en agrandit une, dans l'écran : la
        // boucle finit.
        loop {
            let mut changed = false;
            for glass in &glasses {
                let touching: Vec<usize> = zones
                    .iter()
                    .enumerate()
                    .filter(|(_, zone)| !zone.intersect(glass).is_empty())
                    .map(|(i, _)| i)
                    .collect();
                let Some(first) = touching.first().copied() else {
                    continue;
                };
                let merged = touching
                    .iter()
                    .filter_map(|i| zones.get(*i))
                    .fold(*glass, |all, zone| all.union(zone));
                if touching.len() == 1 && zones.get(first) == Some(&merged) {
                    continue;
                }
                for i in touching.iter().rev() {
                    zones.remove(*i);
                }
                zones.insert(first, merged);
                changed = true;
            }
            // Deux zones dont le rectangle englobant ne coûte pas plus de
            // pixels qu'elles deux n'en font qu'une : rien n'est recomposé
            // deux fois pour rien, et c'est une passe de moins.
            let worth = zones.iter().enumerate().find_map(|(i, a)| {
                let rest = zones.iter().enumerate().skip(i.saturating_add(1));
                rest.into_iter()
                    .find(|(_, b)| area(&a.union(b)) <= area(a).saturating_add(area(b)))
                    .map(|(j, b)| (i, j, a.union(b)))
            });
            if let Some((i, j, merged)) = worth {
                zones.remove(j);
                if let Some(zone) = zones.get_mut(i) {
                    *zone = merged;
                }
                changed = true;
            }
            if !changed {
                return zones;
            }
        }
    }

    fn draws(&self, clip: &Rect) -> Vec<Draw> {
        let mut draws = Vec::new();
        // La couche la plus haute qui recouvre toute la zone d'un aplat
        // opaque : rien de ce qui est dessous ne se verrait, ni son propre
        // flou. Une surface n'est jamais tenue pour opaque : la scène ne
        // connaît pas ses pixels.
        let cover = self.layers.iter().rposition(|l| self.hides(l, clip));
        let frosted = self.frosted();
        for (rank, layer) in self.layers.iter().enumerate() {
            if cover.is_some_and(|cover| rank < cover) {
                continue;
            }
            if let Some(shadow) = layer.shadow {
                let open = self.area(layer).intersect(clip);
                let pieces = layer.halo_pieces().map(|piece| piece.intersect(&open));
                draws.extend(pieces.iter().filter(|p| !p.is_empty()).map(|dst| Draw {
                    dst: *dst,
                    source: Source::Shadow {
                        caster: layer.caster(shadow),
                        reach: shadow.reach,
                        strength: faded(shadow.strength, layer.opacity),
                    },
                    system: layer.system,
                }));
            }
            let seen = self.seen(layer);
            let dst = seen.intersect(clip);
            if dst.is_empty() || layer.opacity == 0 {
                continue;
            }
            if frosted.contains(&layer.id) && cover != Some(rank) {
                // La passe contient tout le verre ([`Scene::zones`]) ; le
                // verre d'une application ne lit ni n'écrit la bande de
                // confiance.
                draws.push(Draw {
                    dst: seen,
                    source: Source::Blur,
                    system: false,
                });
            }
            // Le rectangle rogné est dans la couche : les écarts sont positifs.
            let offset = |from: i32, to: i32| {
                u32::try_from(i64::from(to).saturating_sub(i64::from(from))).unwrap_or(0)
            };
            let source = match layer.content {
                Content::Fill(color) => Source::Fill(scale(color, layer.opacity)),
                Content::Surface(id) => Source::Surface {
                    id,
                    x: offset(layer.rect.x, dst.x),
                    y: offset(layer.rect.y, dst.y),
                    opacity: layer.opacity,
                },
            };
            draws.push(Draw {
                dst,
                source,
                system: layer.system,
            });
        }
        draws
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sid(n: u32) -> SurfaceId {
        SurfaceId::application(n)
    }

    fn lid(n: u32) -> LayerId {
        LayerId::application(n, crate::registre::ClientId(0))
    }

    /// L'image, rendue sans encombre : plus rien n'est abîmé ensuite.
    fn take(scene: &mut Scene) -> Frame {
        let frame = scene.frame();
        scene.done();
        frame
    }
    use alloc::vec;

    fn fill(id: u32, rect: Rect, color: u32) -> Layer {
        Layer {
            id: lid(id),
            rect,
            content: Content::Fill(color),
            opacity: 255,
            system: false,
            material: Material::None,
            shadow: None,
        }
    }

    #[test]
    fn rectangles_intersect_and_unite_without_overflow() {
        let a = Rect::new(-5, -5, 10, 10);
        let b = Rect::new(0, 0, 10, 10);
        assert_eq!(a.intersect(&b), Rect::new(0, 0, 5, 5));
        assert_eq!(a.union(&b), Rect::new(-5, -5, 15, 15));
        assert_eq!(a.intersect(&Rect::new(5, 0, 3, 3)), Rect::default());
        assert_eq!(a.union(&Rect::default()), a);
        assert_eq!(Rect::default().union(&a), a);
        assert!(b.contains(&Rect::new(2, 2, 8, 8)) && !b.contains(&Rect::new(2, 2, 9, 8)));
        // Aux bords de ce que les entiers savent dire.
        let far = Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX);
        assert_eq!(far.right(), i64::from(i32::MAX) + i64::from(u32::MAX));
        assert_eq!(
            far.intersect(&Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX)),
            Rect::default()
        );
        assert_eq!(far.intersect(&far), far);
        let wide = Rect::new(i32::MIN, 0, u32::MAX, 1).union(&Rect::new(i32::MAX, 0, 1, 1));
        assert_eq!((wide.x, wide.w), (i32::MIN, u32::MAX));
    }

    #[test]
    fn colours_scale_with_rounding() {
        assert_eq!(scale(0xFF80_4020, 255), 0xFF80_4020);
        assert_eq!(scale(0xFF80_4020, 0), 0);
        // 255 × 128 / 255 = 128 ; 0x80 × 128 / 255 = 64,25 → 64 ; 0x40 → 32,1 → 32 ; 0x20 → 16,06 → 16.
        assert_eq!(scale(0xFF80_4020, 128), 0x8040_2010);
        // 3 × 128 / 255 = 1,506 → 2 : arrondi au plus proche, pas tronqué.
        assert_eq!(scale(0x0000_0003, 128), 0x0000_0002);
    }

    #[test]
    fn a_new_scene_is_wholly_damaged_then_at_rest() {
        let mut scene = Scene::new(100, 50, 0x0012_3456);
        assert_eq!(scene.background(), 0xFF12_3456);
        assert!(scene.is_damaged());
        let frame = take(&mut scene);
        assert_eq!(
            frame.passes,
            vec![Pass {
                clip: Rect::new(0, 0, 100, 50),
                clear: 0xFF12_3456,
                draws: vec![]
            }]
        );
        // Au repos : une image vide, donc aucun rendu.
        assert!(!scene.is_damaged());
        assert_eq!(take(&mut scene), Frame::default());
    }

    #[test]
    fn draws_are_clipped_to_their_pass_and_ordered_back_to_front() {
        let mut scene = Scene::new(100, 100, 0);
        take(&mut scene);
        scene
            .push(fill(1, Rect::new(10, 10, 30, 30), 0xFF00_00FF))
            .unwrap();
        scene
            .push(Layer {
                id: lid(2),
                rect: Rect::new(-10, 20, 30, 200),
                content: Content::Surface(sid(7)),
                opacity: 128,
                system: false,
                material: Material::None,
                shadow: None,
            })
            .unwrap();
        let frame = take(&mut scene);
        // Deux zones : la première couche, puis la seconde rognée à l'écran.
        assert_eq!(frame.passes.len(), 2);
        let second = &frame.passes[1];
        assert_eq!(second.clip, Rect::new(0, 20, 20, 80));
        assert_eq!(
            second.draws,
            vec![
                Draw {
                    dst: Rect::new(10, 20, 10, 20),
                    source: Source::Fill(0xFF00_00FF),
                    system: false
                },
                Draw {
                    dst: Rect::new(0, 20, 20, 80),
                    // La couche commence à −10 : son pixel 10 est au bord de l'écran.
                    source: Source::Surface {
                        id: sid(7),
                        x: 10,
                        y: 0,
                        opacity: 128
                    },
                    system: false
                },
            ]
        );
    }

    #[test]
    fn moving_a_layer_damages_where_it_was_and_where_it_is() {
        let mut scene = Scene::new(100, 100, 0);
        scene
            .push(fill(1, Rect::new(0, 0, 10, 10), 0xFF11_1111))
            .unwrap();
        take(&mut scene);
        scene.set_rect(lid(1), Rect::new(50, 50, 10, 10)).unwrap();
        let clips: Vec<Rect> = take(&mut scene).passes.iter().map(|p| p.clip).collect();
        assert_eq!(clips, [Rect::new(0, 0, 10, 10), Rect::new(50, 50, 10, 10)]);
        // Le même rectangle : rien n'a changé, rien n'est abîmé.
        scene.set_rect(lid(1), Rect::new(50, 50, 10, 10)).unwrap();
        assert!(!scene.is_damaged());
        // Une zone de la couche, dans son repère, rognée à la couche.
        scene.damage(lid(1), Rect::new(8, -4, 10, 10)).unwrap();
        assert_eq!(take(&mut scene).passes[0].clip, Rect::new(58, 50, 2, 6));
        // Hors de l'écran : rien.
        scene.set_rect(lid(1), Rect::new(500, 500, 10, 10)).unwrap();
        take(&mut scene);
        scene.damage(lid(1), Rect::new(0, 0, 10, 10)).unwrap();
        assert!(!scene.is_damaged());
    }

    #[test]
    fn order_changes_damage_and_removal_too() {
        let mut scene = Scene::new(100, 100, 0);
        scene
            .push(fill(1, Rect::new(0, 0, 10, 10), 0xFF11_1111))
            .unwrap();
        scene
            .push(fill(2, Rect::new(5, 5, 10, 10), 0xFF22_2222))
            .unwrap();
        take(&mut scene);
        scene.raise(lid(2)).unwrap();
        assert!(!scene.is_damaged(), "déjà devant");
        scene.raise(lid(1)).unwrap();
        assert_eq!(scene.layers().last().unwrap().id, lid(1));
        assert_eq!(take(&mut scene).passes[0].clip, Rect::new(0, 0, 10, 10));
        assert_eq!(scene.remove(lid(2)).unwrap().id, lid(2));
        assert_eq!(take(&mut scene).passes[0].clip, Rect::new(5, 5, 10, 10));
        assert_eq!(scene.remove(lid(2)), Err(SceneError::UnknownLayer));
        assert_eq!(scene.raise(lid(9)), Err(SceneError::UnknownLayer));
        assert_eq!(scene.set_opacity(lid(9), 1), Err(SceneError::UnknownLayer));
        assert_eq!(
            scene.damage(lid(9), Rect::default()),
            Err(SceneError::UnknownLayer)
        );
    }

    #[test]
    fn many_damaged_zones_collapse_into_their_bounding_box() {
        let mut scene = Scene::new(1000, 10, 0);
        take(&mut scene);
        for i in 0..=MAX_DAMAGE {
            let x = i32::try_from(i).unwrap() * 20;
            scene
                .push(fill(
                    u32::try_from(i).unwrap(),
                    Rect::new(x, 0, 5, 5),
                    0xFF00_0000,
                ))
                .unwrap();
        }
        let frame = take(&mut scene);
        assert_eq!(frame.passes.len(), 1);
        assert_eq!(frame.passes[0].clip, Rect::new(0, 0, 325, 5));
        assert_eq!(frame.passes[0].draws.len(), MAX_DAMAGE + 1);
        // Une zone déjà couverte n'est pas retenue deux fois ; une zone qui
        // en couvre d'autres les remplace.
        scene.set_opacity(lid(0), 200).unwrap();
        scene.set_opacity(lid(0), 100).unwrap();
        assert_eq!(take(&mut scene).passes.len(), 1);
        scene.set_opacity(lid(0), 50).unwrap();
        scene.set_rect(lid(1), Rect::new(0, 0, 900, 9)).unwrap();
        assert_eq!(take(&mut scene).passes.len(), 1);
    }

    #[test]
    fn the_rules_of_the_scene_are_enforced() {
        let mut scene = Scene::new(10, 10, 0);
        let rect = Rect::new(0, 0, 1, 1);
        // Couleur non prémultipliée : un canal dépasse l'alpha.
        assert_eq!(
            scene.push(fill(1, rect, 0x80FF_0000)),
            Err(SceneError::NotPremultiplied)
        );
        // Couche du système : ni opacité réduite, ni aplat translucide.
        let system = Layer {
            id: LayerId::system(1),
            system: true,
            ..fill(1, rect, 0xFF00_0000)
        };
        assert_eq!(
            scene.push(Layer {
                opacity: 254,
                ..system
            }),
            Err(SceneError::SystemLayerMustBeOpaque)
        );
        assert_eq!(
            scene.push(Layer {
                content: Content::Fill(0x8000_0000),
                ..system
            }),
            Err(SceneError::SystemLayerMustBeOpaque)
        );
        scene.push(system).unwrap();
        take(&mut scene);
        assert_eq!(
            scene.set_opacity(LayerId::system(1), 10),
            Err(SceneError::SystemLayerMustBeOpaque)
        );
        assert_eq!(
            scene.set_content(LayerId::system(1), Content::Fill(0x1000_0000)),
            Err(SceneError::SystemLayerMustBeOpaque)
        );
        // Un changement refusé ne change rien et n'abîme rien.
        assert_eq!(scene.layers()[0], system);
        assert!(!scene.is_damaged());
        assert_eq!(scene.push(system), Err(SceneError::DuplicateLayer));
        // Les applications n'ont pas la part du système.
        for i in 2..=u32::try_from(MAX_LAYERS - SYSTEM_LAYERS + 1).unwrap() {
            scene.push(fill(i, rect, 0xFF00_0000)).unwrap();
        }
        assert_eq!(
            scene.push(fill(999, rect, 0xFF00_0000)),
            Err(SceneError::TooManyLayers)
        );
        // Une couche d'opacité nulle ne donne aucun tirage.
        let mut scene = Scene::new(10, 10, 0);
        scene
            .push(Layer {
                opacity: 0,
                ..fill(1, rect, 0xFF00_0000)
            })
            .unwrap();
        assert!(take(&mut scene).passes[0].draws.is_empty());
    }
}
