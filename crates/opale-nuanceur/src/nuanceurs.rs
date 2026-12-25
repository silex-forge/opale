//! Les nuanceurs du produit.
//!
//! Disposition commune du bloc de constantes poussées (std430), pour qu'un
//! même bloc serve aux deux étages d'un pipeline :
//!
//! | Décalage | Type | Sens |
//! |---|---|---|
//! | 0 | `Vec4` | rectangle du quadrilatère : `x, y, largeur, hauteur`, en coordonnées normalisées |
//! | 16 | `Vec4` | rectangle de texture : `u, v, largeur, hauteur` |
//! | 32 | `Vec4` | couleur prémultipliée (`Aplat`), opacité dans la première composante (`Couche`), ou pas et bornes du flou : `pas, bas, haut` (`FlouLignes`, `FlouColonnes`), ou porteur de l'ombre : `largeur, hauteur, 1 / portée, force` (`Ombre`) |
//!
//! Chaque module commité (`spv/*.spv`) est exactement ce que
//! [`crate::spirv::emit`] écrit de la description : un essai le vérifie.

use crate::{Id, Node, Out, Shader, Stage, Ty};

/// Décalage du rectangle du quadrilatère dans le bloc.
pub const PUSH_RECT: u8 = 0;
/// Décalage du rectangle de texture.
pub const PUSH_UV: u8 = 16;
/// Décalage de la couleur ou de l'opacité.
pub const PUSH_COLOR: u8 = 32;
/// Taille du bloc, en octets.
pub const PUSH_SIZE: u32 = 48;

/// Les trois sommets du premier triangle, en coordonnées normalisées. Un
/// essai juge que [`SOMMET_TRIANGLE`] les calcule ; le banc en tire son
/// image de référence.
pub const TRIANGLE: [[f32; 2]; 3] = [[-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]];

/// Sommets du premier triangle, sans tampon de sommets : les trois
/// positions ([`TRIANGLE`]) sont choisies d'après le rang du sommet.
pub const SOMMET_TRIANGLE: Shader<'static> = Shader {
    stage: Stage::Vertex,
    nodes: &[
        Node::VertexIndex,                        // 0
        Node::U(0),                               // 1
        Node::U(1),                               // 2
        Node::Eq(Id(0), Id(1)),                   // 3 : sommet 0
        Node::Eq(Id(0), Id(2)),                   // 4 : sommet 1
        Node::F(-0.5),                            // 5
        Node::F(0.5),                             // 6
        Node::F(0.0),                             // 7
        Node::F(1.0),                             // 8
        Node::Select(Id(4), Id(6), Id(7)),        // 9 : x des sommets 1 et 2
        Node::Select(Id(3), Id(5), Id(9)),        // 10 : x
        Node::Select(Id(4), Id(5), Id(6)),        // 11 : y des sommets 1 et 2
        Node::Select(Id(3), Id(5), Id(11)),       // 12 : y
        Node::Vec4(Id(10), Id(12), Id(7), Id(8)), // 13
    ],
    outs: &[Out::Position(Id(13))],
};

/// `Aplat` : la couleur du bloc, telle quelle.
pub const FRAGMENT_APLAT: Shader<'static> = Shader {
    stage: Stage::Fragment,
    nodes: &[Node::Push(PUSH_COLOR, Ty::Vec4)],
    outs: &[Out::Color(Id(0))],
};

/// Sommets d'un quadrilatère en bande de quatre sommets : le coin vient du
/// rang du sommet (bit 0 : à droite, bit 1 : en bas), le rectangle et le
/// rectangle de texture viennent du bloc.
pub const SOMMET_QUAD: Shader<'static> = Shader {
    stage: Stage::Vertex,
    nodes: &[
        Node::VertexIndex,                          // 0
        Node::U(1),                                 // 1
        Node::And(Id(0), Id(1)),                    // 2 : à droite
        Node::Shr(Id(0), Id(1)),                    // 3
        Node::And(Id(3), Id(1)),                    // 4 : en bas
        Node::ToF(Id(2)),                           // 5
        Node::ToF(Id(4)),                           // 6
        Node::Push(PUSH_RECT, Ty::Vec4),            // 7
        Node::Extract(Id(7), 0),                    // 8
        Node::Extract(Id(7), 1),                    // 9
        Node::Extract(Id(7), 2),                    // 10
        Node::Extract(Id(7), 3),                    // 11
        Node::Mul(Id(5), Id(10)),                   // 12
        Node::Add(Id(8), Id(12)),                   // 13 : x
        Node::Mul(Id(6), Id(11)),                   // 14
        Node::Add(Id(9), Id(14)),                   // 15 : y
        Node::F(0.0),                               // 16
        Node::F(1.0),                               // 17
        Node::Vec4(Id(13), Id(15), Id(16), Id(17)), // 18
        Node::Push(PUSH_UV, Ty::Vec4),              // 19
        Node::Extract(Id(19), 0),                   // 20
        Node::Extract(Id(19), 1),                   // 21
        Node::Extract(Id(19), 2),                   // 22
        Node::Extract(Id(19), 3),                   // 23
        Node::Mul(Id(5), Id(22)),                   // 24
        Node::Add(Id(20), Id(24)),                  // 25 : u
        Node::Mul(Id(6), Id(23)),                   // 26
        Node::Add(Id(21), Id(26)),                  // 27 : v
        Node::Vec2(Id(25), Id(27)),                 // 28
    ],
    outs: &[Out::Position(Id(18)), Out::Varying(0, Id(28))],
};

/// `Couche` : la texture de la couche (prémultipliée) fois l'opacité,
/// **arrondie au plus proche sur 8 bits dans le nuanceur** : la carte
/// mélange alors exactement les octets que mélange la composition de
/// référence. Le produit de deux octets divisé par 255 n'est jamais à
/// mi-chemin de deux entiers : l'arrondi ne dépend pas de la carte.
pub const FRAGMENT_COUCHE: Shader<'static> = Shader {
    stage: Stage::Fragment,
    nodes: &[
        Node::Input(0, Ty::Vec2),               // 0 : coordonnées de texture
        Node::Sample(0, Id(0)),                 // 1
        Node::Push(PUSH_COLOR, Ty::Vec4),       // 2
        Node::Extract(Id(2), 0),                // 3 : opacité
        Node::Scale(Id(1), Id(3)),              // 4
        Node::F(255.0),                         // 5
        Node::Scale(Id(4), Id(5)),              // 6 : en octets, non arrondi
        Node::F(0.5),                           // 7
        Node::Vec4(Id(7), Id(7), Id(7), Id(7)), // 8
        Node::Add(Id(6), Id(8)),                // 9
        Node::Floor(Id(9)),                     // 10 : en octets, arrondi
        Node::F(1.0 / 255.0),                   // 11
        Node::Scale(Id(10), Id(11)),            // 12
    ],
    outs: &[Out::Color(Id(12))],
};

/// `Ombre` : du noir dont l'alpha est `force × x × y`. La coordonnée
/// interpolée est ici **en pixels depuis le coin du porteur** : sa partie
/// entière est le rang du pixel. Tout se calcule sur des fractions de
/// puissances de deux qui tiennent dans un flottant, sans arrondi avant les
/// deux `Floor` : l'image est celle des entiers (`opale_rendu::degrade`),
/// sur toute carte.
pub const FRAGMENT_OMBRE: Shader<'static> = Shader {
    stage: Stage::Fragment,
    nodes: &[
        Node::Input(0, Ty::Vec2),                   // 0
        Node::Extract(Id(0), 0),                    // 1
        Node::Extract(Id(0), 1),                    // 2
        Node::Floor(Id(1)),                         // 3 : colonne depuis la gauche
        Node::Floor(Id(2)),                         // 4 : ligne depuis le haut
        Node::Push(PUSH_COLOR, Ty::Vec4),           // 5
        Node::Extract(Id(5), 0),                    // 6 : largeur
        Node::Extract(Id(5), 1),                    // 7 : hauteur
        Node::Extract(Id(5), 2),                    // 8 : 1 / portée
        Node::Extract(Id(5), 3),                    // 9 : force, de 0 à 255
        Node::F(1.0),                               // 10
        Node::Sub(Id(6), Id(3)),                    // 11
        Node::Sub(Id(11), Id(10)),                  // 12 : colonne depuis la droite
        Node::Sub(Id(7), Id(4)),                    // 13
        Node::Sub(Id(13), Id(10)),                  // 14 : ligne depuis le bas
        Node::Min(Id(3), Id(12)),                   // 15
        Node::Min(Id(4), Id(14)),                   // 16
        Node::F(0.5),                               // 17
        Node::F(0.0),                               // 18
        Node::Mul(Id(15), Id(8)),                   // 19
        Node::Add(Id(19), Id(17)),                  // 20
        Node::Clamp(Id(20), Id(18), Id(10)),        // 21 : t en largeur
        Node::Mul(Id(16), Id(8)),                   // 22
        Node::Add(Id(22), Id(17)),                  // 23
        Node::Clamp(Id(23), Id(18), Id(10)),        // 24 : t en hauteur
        Node::F(3.0),                               // 25
        Node::F(2.0),                               // 26
        Node::F(256.0),                             // 27
        Node::Mul(Id(21), Id(21)),                  // 28
        Node::Mul(Id(26), Id(21)),                  // 29
        Node::Sub(Id(25), Id(29)),                  // 30
        Node::Mul(Id(28), Id(30)),                  // 31
        Node::Mul(Id(31), Id(27)),                  // 32
        Node::Add(Id(32), Id(17)),                  // 33
        Node::Floor(Id(33)),                        // 34 : x, sur 256
        Node::Mul(Id(24), Id(24)),                  // 35
        Node::Mul(Id(26), Id(24)),                  // 36
        Node::Sub(Id(25), Id(36)),                  // 37
        Node::Mul(Id(35), Id(37)),                  // 38
        Node::Mul(Id(38), Id(27)),                  // 39
        Node::Add(Id(39), Id(17)),                  // 40
        Node::Floor(Id(40)),                        // 41 : y, sur 256
        Node::Mul(Id(34), Id(41)),                  // 42
        Node::Mul(Id(42), Id(9)),                   // 43
        Node::F(1.0 / 65536.0),                     // 44
        Node::Mul(Id(43), Id(44)),                  // 45
        Node::Add(Id(45), Id(17)),                  // 46
        Node::Floor(Id(46)),                        // 47 : alpha, en octets
        Node::F(1.0 / 255.0),                       // 48
        Node::Mul(Id(47), Id(48)),                  // 49
        Node::Vec4(Id(18), Id(18), Id(18), Id(49)), // 50
    ],
    outs: &[Out::Color(Id(50))],
};

/// Les poids du flou, en 255e : une gaussienne de neuf points de somme 255
/// (ceux d'`opale_rendu::FLOU` ; un essai d'`opale-vulkan` les compare).
pub const FLOU: [u8; 9] = [1, 8, 28, 56, 69, 56, 28, 8, 1];

/// Nombre de nœuds d'un nuanceur de flou.
const FLOU_NODES: usize = 96;

/// Le nœud de rang `base + offset`.
// Évaluée à la compilation seulement (constantes ci-dessous) : un rang hors
// du tableau ou un débordement y arrête la construction, pas le programme.
#[allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
const fn at(base: usize, offset: usize) -> Id {
    // Les rangs tiennent dans un octet : il y a moins de 128 nœuds.
    Id((base + offset) as u8)
}

/// Les nœuds d'une passe du flou, le long des lignes (`rows`) ou des
/// colonnes : neuf échantillons de la texture, déroulés, pris au plus proche
/// à `coordonnée + k × pas` bornée à `[bas, haut]` (les centres des texels
/// de bord du rectangle : rien n'est lu en dehors), pondérés, sommés, puis
/// **arrondis au plus proche sur 8 bits dans le nuanceur**. La somme des
/// poids fois des octets, divisée par 255, n'est jamais à mi-chemin de deux
/// entiers : l'arrondi ne dépend pas de la carte.
// Évaluée à la compilation seulement (constantes ci-dessous) : un rang hors
// du tableau ou un débordement y arrête la construction, pas le programme.
#[allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
const fn flou(rows: bool) -> [Node; FLOU_NODES] {
    let mut nodes = [Node::F(0.0); FLOU_NODES];
    nodes[0] = Node::Input(0, Ty::Vec2); // coordonnées de texture
    nodes[1] = Node::Extract(Id(0), 0); // u
    nodes[2] = Node::Extract(Id(0), 1); // v
    nodes[3] = Node::Push(PUSH_COLOR, Ty::Vec4);
    nodes[4] = Node::Extract(Id(3), 0); // pas
    nodes[5] = Node::Extract(Id(3), 1); // bas
    nodes[6] = Node::Extract(Id(3), 2); // haut
    // 7 : zéro ; 8 : la somme, d'abord nulle.
    nodes[8] = Node::Vec4(Id(7), Id(7), Id(7), Id(7));
    let along = if rows { Id(1) } else { Id(2) };
    let mut tap = 0;
    while tap < FLOU.len() {
        // Neuf nœuds par échantillon.
        let base = 9 + tap * 9;
        nodes[base] = Node::F(tap as f32 - 4.0);
        nodes[base + 1] = Node::Mul(at(base, 0), Id(4));
        nodes[base + 2] = Node::Add(along, at(base, 1));
        nodes[base + 3] = Node::Clamp(at(base, 2), Id(5), Id(6));
        nodes[base + 4] = if rows {
            Node::Vec2(at(base, 3), Id(2))
        } else {
            Node::Vec2(Id(1), at(base, 3))
        };
        nodes[base + 5] = Node::Sample(0, at(base, 4));
        // Le poids en 255e fois un texel en [0, 1] : la somme est en octets.
        nodes[base + 6] = Node::F(FLOU[tap] as f32);
        nodes[base + 7] = Node::Scale(at(base, 5), at(base, 6));
        nodes[base + 8] = Node::Add(Id((base - 1) as u8), at(base, 7));
        tap += 1;
    }
    // 89 : la somme, en octets, non arrondie.
    nodes[90] = Node::F(0.5);
    nodes[91] = Node::Vec4(Id(90), Id(90), Id(90), Id(90));
    nodes[92] = Node::Add(Id(89), Id(91));
    nodes[93] = Node::Floor(Id(92));
    nodes[94] = Node::F(1.0 / 255.0);
    nodes[95] = Node::Scale(Id(93), Id(94));
    nodes
}

const FLOU_LIGNES: [Node; FLOU_NODES] = flou(true);
const FLOU_COLONNES: [Node; FLOU_NODES] = flou(false);

/// `FlouLignes` : première passe du flou, le long des lignes.
pub const FRAGMENT_FLOU_LIGNES: Shader<'static> = Shader {
    stage: Stage::Fragment,
    nodes: &FLOU_LIGNES,
    outs: &[Out::Color(Id(95))],
};

/// `FlouColonnes` : seconde passe du flou, le long des colonnes.
pub const FRAGMENT_FLOU_COLONNES: Shader<'static> = Shader {
    stage: Stage::Fragment,
    nodes: &FLOU_COLONNES,
    outs: &[Out::Color(Id(95))],
};

/// Tous les nuanceurs du produit, avec le nom de leur module.
pub const TOUS: [(&str, Shader<'static>); 7] = [
    ("fragment-ombre", FRAGMENT_OMBRE),
    ("fragment-flou-lignes", FRAGMENT_FLOU_LIGNES),
    ("fragment-flou-colonnes", FRAGMENT_FLOU_COLONNES),
    ("sommet-triangle", SOMMET_TRIANGLE),
    ("fragment-aplat", FRAGMENT_APLAT),
    ("sommet-quad", SOMMET_QUAD),
    ("fragment-couche", FRAGMENT_COUCHE),
];

/// Les pipelines du produit : nom, étage des sommets, étage des fragments.
/// Chacun est jugé par [`crate::link`].
pub const PIPELINES: [(&str, Shader<'static>, Shader<'static>); 6] = [
    ("ombre", SOMMET_QUAD, FRAGMENT_OMBRE),
    ("flou-lignes", SOMMET_QUAD, FRAGMENT_FLOU_LIGNES),
    ("flou-colonnes", SOMMET_QUAD, FRAGMENT_FLOU_COLONNES),
    ("triangle", SOMMET_TRIANGLE, FRAGMENT_APLAT),
    ("aplat", SOMMET_QUAD, FRAGMENT_APLAT),
    ("couche", SOMMET_QUAD, FRAGMENT_COUCHE),
];

/// Module SPIR-V commité de [`SOMMET_TRIANGLE`].
pub const SOMMET_TRIANGLE_SPV: &[u8] = include_bytes!("../spv/sommet-triangle.spv");
/// Module SPIR-V commité de [`FRAGMENT_APLAT`].
pub const FRAGMENT_APLAT_SPV: &[u8] = include_bytes!("../spv/fragment-aplat.spv");
/// Module SPIR-V commité de [`SOMMET_QUAD`].
pub const SOMMET_QUAD_SPV: &[u8] = include_bytes!("../spv/sommet-quad.spv");
/// Module SPIR-V commité de [`FRAGMENT_FLOU_LIGNES`].
pub const FRAGMENT_FLOU_LIGNES_SPV: &[u8] = include_bytes!("../spv/fragment-flou-lignes.spv");
/// Module SPIR-V commité de [`FRAGMENT_FLOU_COLONNES`].
pub const FRAGMENT_FLOU_COLONNES_SPV: &[u8] = include_bytes!("../spv/fragment-flou-colonnes.spv");
/// Module SPIR-V commité de [`FRAGMENT_OMBRE`].
pub const FRAGMENT_OMBRE_SPV: &[u8] = include_bytes!("../spv/fragment-ombre.spv");
/// Module SPIR-V commité de [`FRAGMENT_COUCHE`].
pub const FRAGMENT_COUCHE_SPV: &[u8] = include_bytes!("../spv/fragment-couche.spv");

#[cfg(test)]
mod tests {
    //! Ce que les nuanceurs **calculent**, jugé par un petit interprète de
    //! la représentation : le validateur SPIR-V dit qu'un module est bien
    //! formé, pas qu'il fait ce qu'on veut.
    #![allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::arithmetic_side_effects
    )]
    extern crate std;
    use super::*;
    use std::vec::Vec;

    /// Ce qu'un nuanceur reçoit.
    struct World<'a> {
        vertex: u32,
        push: [f32; 12],
        input: [f32; 4],
        texel: [f32; 4],
        /// La texture, si elle dépend des coordonnées.
        texture: Option<&'a dyn Fn(f32, f32) -> [f32; 4]>,
    }

    type Value = [f32; 4];

    /// Évalue les nœuds ; les entiers et les booléens sont portés par des
    /// flottants exacts (petites valeurs seulement).
    fn run(shader: &Shader<'_>, world: &World<'_>) -> Vec<Value> {
        let checked = shader.check().unwrap();
        let mut v: Vec<Value> = Vec::new();
        for (rank, node) in shader.nodes.iter().enumerate() {
            let n = checked.types[rank].components().max(1) as usize;
            let map2 = |a: Id, b: Id, f: fn(f32, f32) -> f32| {
                let mut out = [0.0; 4];
                for i in 0..n {
                    out[i] = f(v[a.0 as usize][i], v[b.0 as usize][i]);
                }
                out
            };
            let x = |id: Id| v[id.0 as usize][0];
            let value = match *node {
                Node::F(c) => [c, 0.0, 0.0, 0.0],
                Node::U(c) => [c as f32, 0.0, 0.0, 0.0],
                Node::VertexIndex => [world.vertex as f32, 0.0, 0.0, 0.0],
                Node::Input(_, _) => world.input,
                Node::Push(offset, _) => {
                    let at = usize::from(offset) / 4;
                    let mut out = [0.0; 4];
                    out[..n].copy_from_slice(&world.push[at..at + n]);
                    out
                }
                Node::Vec2(a, b) => [x(a), x(b), 0.0, 0.0],
                Node::Vec3(a, b, c) => [x(a), x(b), x(c), 0.0],
                Node::Vec4(a, b, c, d) => [x(a), x(b), x(c), x(d)],
                Node::Extract(a, i) => [v[a.0 as usize][usize::from(i)], 0.0, 0.0, 0.0],
                Node::Add(a, b) => map2(a, b, |p, q| p + q),
                Node::Sub(a, b) => map2(a, b, |p, q| p - q),
                Node::Mul(a, b) => map2(a, b, |p, q| p * q),
                Node::Div(a, b) => map2(a, b, |p, q| p / q),
                Node::Scale(a, s) => v[a.0 as usize].map(|c| c * x(s)),
                Node::And(a, b) => [((x(a) as u32) & (x(b) as u32)) as f32, 0.0, 0.0, 0.0],
                Node::Shr(a, b) => [((x(a) as u32) >> (x(b) as u32)) as f32, 0.0, 0.0, 0.0],
                Node::Eq(a, b) => [f32::from(u8::from(x(a) == x(b))), 0.0, 0.0, 0.0],
                Node::ToF(a) => [x(a), 0.0, 0.0, 0.0],
                Node::Less(a, b) => [f32::from(u8::from(x(a) < x(b))), 0.0, 0.0, 0.0],
                Node::Select(c, a, b) => [if x(c) != 0.0 { x(a) } else { x(b) }, 0.0, 0.0, 0.0],
                Node::Sample(_, uv) => match world.texture {
                    Some(texture) => texture(v[uv.0 as usize][0], v[uv.0 as usize][1]),
                    None => world.texel,
                },
                Node::Min(a, b) => map2(a, b, f32::min),
                Node::Clamp(a, lo, hi) => [x(a).max(x(lo)).min(x(hi)), 0.0, 0.0, 0.0],
                Node::Floor(a) => v[a.0 as usize].map(f32::floor),
                ref other => panic!("nœud non interprété : {other:?}"),
            };
            v.push(value);
        }
        v
    }

    fn out(shader: &Shader<'_>, world: &World<'_>, which: usize) -> Value {
        let values = run(shader, world);
        match shader.outs[which] {
            Out::Position(id) | Out::Color(id) | Out::Varying(_, id) => values[id.0 as usize],
        }
    }

    fn world(vertex: u32) -> World<'static> {
        World {
            vertex,
            // Rectangle (−0,5 ; 0,25 ; 1 ; 0,5), texture (0 ; 0 ; 1 ; 1),
            // couleur (0,5 ; 0,25 ; 0,125 ; 0,5).
            push: [
                -0.5, 0.25, 1.0, 0.5, 0.0, 0.0, 1.0, 1.0, 0.5, 0.25, 0.125, 0.5,
            ],
            input: [0.0; 4],
            texel: [0.8, 0.4, 0.2, 1.0],
            texture: None,
        }
    }

    #[test]
    fn the_triangle_has_its_three_corners() {
        let corners: Vec<Value> = (0..3)
            .map(|i| out(&SOMMET_TRIANGLE, &world(i), 0))
            .collect();
        assert_eq!(corners, TRIANGLE.map(|[x, y]| [x, y, 0.0, 1.0]));
        assert_eq!(TRIANGLE, [[-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]]);
    }

    #[test]
    fn the_quad_spans_its_rectangle_and_its_texture_rectangle() {
        let corners: Vec<Value> = (0..4).map(|i| out(&SOMMET_QUAD, &world(i), 0)).collect();
        assert_eq!(
            corners,
            [
                [-0.5, 0.25, 0.0, 1.0],
                [0.5, 0.25, 0.0, 1.0],
                [-0.5, 0.75, 0.0, 1.0],
                [0.5, 0.75, 0.0, 1.0]
            ]
        );
        let uv: Vec<Value> = (0..4).map(|i| out(&SOMMET_QUAD, &world(i), 1)).collect();
        assert_eq!(
            uv,
            [
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0, 0.0]
            ]
        );
    }

    #[test]
    fn the_fill_is_its_colour_and_the_layer_its_texel_times_its_opacity() {
        assert_eq!(out(&FRAGMENT_APLAT, &world(0), 0), [0.5, 0.25, 0.125, 0.5]);
        // Opacité : première composante du membre de couleur, ici 0,5 ;
        // le produit sort en octets entiers (204, 102, 51, 255 → 102, 51, 26, 128).
        let layer = out(&FRAGMENT_COUCHE, &world(0), 0).map(|c| (c * 255.0).round());
        assert_eq!(layer, [102.0, 51.0, 26.0, 128.0]);
    }

    /// La couche rend un multiple exact de 1/255 : le produit texel ×
    /// opacité est arrondi au plus proche **dans le nuanceur**, comme le fait
    /// la composition de référence, et non laissé au mélange de la carte.
    #[test]
    fn the_layer_rounds_its_product_to_eight_bits() {
        let mut w = world(0);
        // 3 × 128 / 255 = 1,506 → 2 ; 255 × 128 / 255 = 128 ; 100 × 128 / 255 = 50,2 → 50.
        w.texel = [3.0 / 255.0, 1.0, 100.0 / 255.0, 1.0];
        w.push[8] = 128.0 / 255.0;
        let out = out(&FRAGMENT_COUCHE, &w, 0).map(|c| c * 255.0);
        for (got, wanted) in out.iter().zip([2.0, 128.0, 50.0, 128.0]) {
            assert!((got - wanted).abs() < 1e-3, "{out:?}");
        }
    }

    /// L'alpha de l'ombre, en entiers, écrit d'après la seule définition.
    fn shaded(at: [i32; 2], size: [i32; 2], reach: i32, strength: i32) -> i32 {
        let axis = |at: i32, size: i32| {
            let t = i64::from((at.min(size - 1 - at) + reach / 2).clamp(0, reach));
            let reach = i64::from(reach);
            let cube = reach * reach * reach;
            (t * t * (3 * reach - 2 * t) * 256 + cube / 2) / cube
        };
        let product = i64::from(strength) * axis(at[0], size[0]) * axis(at[1], size[1]);
        i32::try_from((product + 32768) >> 16).unwrap()
    }

    #[test]
    fn the_shadow_is_the_exact_integer_one_at_every_pixel() {
        for reach in [16, 32, 64] {
            for size in [[200, 90], [7, 40], [1, 1]] {
                for strength in [1, 77, 128, 255] {
                    for y in (-40..size[1] + 40).step_by(3) {
                        for x in -40..size[0] + 40 {
                            let mut w = world(0);
                            w.input = [x as f32 + 0.5, y as f32 + 0.5, 0.0, 0.0];
                            w.push[8..12].copy_from_slice(&[
                                size[0] as f32,
                                size[1] as f32,
                                1.0 / reach as f32,
                                strength as f32,
                            ]);
                            // Le nœud 47 : l'alpha en octets, exact.
                            let got = run(&FRAGMENT_OMBRE, &w);
                            let wanted = shaded([x, y], size, reach, strength);
                            assert_eq!(got[47][0], wanted as f32, "({x}, {y}) {size:?}");
                            let [r, g, b, a] = out(&FRAGMENT_OMBRE, &w, 0);
                            assert_eq!([r, g, b], [0.0; 3]);
                            assert!((a * 255.0 - wanted as f32).abs() < 1e-3);
                        }
                    }
                }
            }
        }
    }

    /// Une image d'essai de 16 × 8 octets au hasard, lue au plus proche.
    fn image() -> Vec<[u8; 4]> {
        let mut state = 0x0F10_u64;
        (0..16 * 8)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state as u32).to_le_bytes()
            })
            .collect()
    }

    /// Ce que le flou doit donner au texel (`x`, `y`), le long des lignes ou
    /// des colonnes, borné à `[lo, hi]` : en entiers, arrondi au plus proche.
    fn blurred(image: &[[u8; 4]], x: i32, y: i32, rows: bool, lo: i32, hi: i32) -> [f32; 4] {
        let mut out = [0.0; 4];
        for (channel, value) in out.iter_mut().enumerate() {
            let mut sum = 0u32;
            for (shift, weight) in (-4..).zip(FLOU) {
                let (sx, sy) = if rows {
                    ((x + shift).clamp(lo, hi), y)
                } else {
                    (x, (y + shift).clamp(lo, hi))
                };
                sum += u32::from(weight) * u32::from(image[(sy * 16 + sx) as usize][channel]);
            }
            *value = ((sum + 127) / 255) as f32;
        }
        out
    }

    #[test]
    fn the_weights_of_the_blur_sum_to_255() {
        assert_eq!(FLOU.iter().map(|w| u32::from(*w)).sum::<u32>(), 255);
        assert!((0..4).all(|i| FLOU[i] == FLOU[8 - i]), "noyau symétrique");
    }

    #[test]
    fn each_pass_of_the_blur_computes_the_rounded_weighted_sum_inside_its_bounds() {
        let image = image();
        let texture = |u: f32, v: f32| {
            // Au plus proche, comme l'échantillonneur de la carte.
            let (x, y) = ((u * 16.0).floor() as usize, (v * 8.0).floor() as usize);
            assert!(x < 16 && y < 8, "échantillon hors de l'image : ({u}, {v})");
            image[y * 16 + x].map(|b| f32::from(b) / 255.0)
        };
        for (shader, rows) in [
            (FRAGMENT_FLOU_LIGNES, true),
            (FRAGMENT_FLOU_COLONNES, false),
        ] {
            // Le rectangle flouté : colonnes 3 à 12, lignes 1 à 6.
            let (size, lo, hi) = if rows { (16.0, 3, 12) } else { (8.0, 1, 6) };
            for y in 1..=6 {
                for x in 3..=12 {
                    let mut w = world(0);
                    w.texture = Some(&texture);
                    w.input = [(x as f32 + 0.5) / 16.0, (y as f32 + 0.5) / 8.0, 0.0, 0.0];
                    w.push[8] = 1.0 / size;
                    w.push[9] = (lo as f32 + 0.5) / size;
                    w.push[10] = (hi as f32 + 0.5) / size;
                    let got = out(&shader, &w, 0).map(|c| c * 255.0);
                    let wanted = blurred(&image, x, y, rows, lo, hi);
                    for (g, e) in got.iter().zip(wanted) {
                        assert!(
                            (g - e).abs() < 1e-3,
                            "({x}, {y}) lignes {rows} : {got:?} pour {wanted:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_sum_of_the_blur_stays_far_from_a_half() {
        // La somme des poids fois des octets, divisée par 255, n'est jamais
        // à moins de 1/510 d'un demi : l'erreur des flottants (ici mesurée)
        // en est très loin, l'arrondi du nuanceur est donc celui des entiers.
        let image = image();
        let texture = |u: f32, v: f32| {
            image[(v * 8.0).floor() as usize * 16 + (u * 16.0).floor() as usize]
                .map(|b| f32::from(b) / 255.0)
        };
        let mut worst = 0.0f32;
        for y in 0..8 {
            for x in 0..16 {
                let mut w = world(0);
                w.texture = Some(&texture);
                w.input = [(x as f32 + 0.5) / 16.0, (y as f32 + 0.5) / 8.0, 0.0, 0.0];
                w.push[8] = 1.0 / 16.0;
                w.push[9] = 0.5 / 16.0;
                w.push[10] = 15.5 / 16.0;
                // Le nœud 89 : la somme avant l'arrondi.
                let sum = run(&FRAGMENT_FLOU_LIGNES, &w)[89];
                for (channel, value) in sum.iter().enumerate() {
                    let exact: u32 = (-4..)
                        .zip(FLOU)
                        .map(|(shift, weight): (i32, u8)| {
                            u32::from(weight)
                                * u32::from(
                                    image[y * 16 + (x + shift).clamp(0, 15) as usize][channel],
                                )
                        })
                        .sum();
                    worst = worst.max((value - exact as f32 / 255.0).abs());
                }
            }
        }
        assert!(worst < 1.0 / 5100.0, "erreur des flottants : {worst}");
    }

    #[test]
    fn every_shader_reads_only_the_three_members_of_the_block() {
        for (_, shader) in TOUS {
            let checked = shader.check().unwrap();
            assert!(checked.push_size() <= PUSH_SIZE);
            for member in checked.push.iter().flatten() {
                assert!(
                    [PUSH_RECT, PUSH_UV, PUSH_COLOR]
                        .map(u32::from)
                        .contains(&member.offset)
                );
                assert_eq!(member.ty, Ty::Vec4);
            }
        }
    }
}
