//! Les nuanceurs du produit.
//!
//! Disposition commune du bloc de constantes poussées (std430), pour qu'un
//! même bloc serve aux deux étages d'un pipeline :
//!
//! | Décalage | Type | Sens |
//! |---|---|---|
//! | 0 | `Vec4` | rectangle du quadrilatère : `x, y, largeur, hauteur`, en coordonnées normalisées |
//! | 16 | `Vec4` | rectangle de texture : `u, v, largeur, hauteur` |
//! | 32 | `Vec4` | couleur prémultipliée (`Aplat`), ou opacité dans la première composante (`Couche`) |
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

/// Tous les nuanceurs du produit, avec le nom de leur module.
pub const TOUS: [(&str, Shader<'static>); 4] = [
    ("sommet-triangle", SOMMET_TRIANGLE),
    ("fragment-aplat", FRAGMENT_APLAT),
    ("sommet-quad", SOMMET_QUAD),
    ("fragment-couche", FRAGMENT_COUCHE),
];

/// Les pipelines du produit : nom, étage des sommets, étage des fragments.
/// Chacun est jugé par [`crate::link`].
pub const PIPELINES: [(&str, Shader<'static>, Shader<'static>); 3] = [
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
    struct World {
        vertex: u32,
        push: [f32; 12],
        input: [f32; 4],
        texel: [f32; 4],
    }

    type Value = [f32; 4];

    /// Évalue les nœuds ; les entiers et les booléens sont portés par des
    /// flottants exacts (petites valeurs seulement).
    fn run(shader: &Shader<'_>, world: &World) -> Vec<Value> {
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
                Node::Sample(_, _) => world.texel,
                Node::Floor(a) => v[a.0 as usize].map(f32::floor),
                ref other => panic!("nœud non interprété : {other:?}"),
            };
            v.push(value);
        }
        v
    }

    fn out(shader: &Shader<'_>, world: &World, which: usize) -> Value {
        let values = run(shader, world);
        match shader.outs[which] {
            Out::Position(id) | Out::Color(id) | Out::Varying(_, id) => values[id.0 as usize],
        }
    }

    fn world(vertex: u32) -> World {
        World {
            vertex,
            // Rectangle (−0,5 ; 0,25 ; 1 ; 0,5), texture (0 ; 0 ; 1 ; 1),
            // couleur (0,5 ; 0,25 ; 0,125 ; 0,5).
            push: [
                -0.5, 0.25, 1.0, 0.5, 0.0, 0.0, 1.0, 1.0, 0.5, 0.25, 0.125, 0.5,
            ],
            input: [0.0; 4],
            texel: [0.8, 0.4, 0.2, 1.0],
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
