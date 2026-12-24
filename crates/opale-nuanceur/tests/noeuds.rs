//! Chaque sorte de nœud, émise dans un nuanceur minimal et relue par un
//! lecteur indépendant (`naga`) : le module est valide, **et** le lecteur y
//! retrouve l'opération voulue, avec ses opérandes dans l'ordre. Un numéro
//! d'instruction faux, ou deux opérandes échangés, ne passent pas.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use naga::{BinaryOperator as B, Expression as E, MathFunction as M};
use opale_nuanceur::{Id, Node, Out, Shader, Stage, Ty, spirv};

/// Émet un nuanceur de fragments, le fait lire et valider, et rend toutes
/// les expressions que le lecteur y a trouvées.
fn read(name: &str, stage: Stage, nodes: &[Node], out: Out) -> Vec<(naga::Arena<E>, naga::Module)> {
    let shader = Shader {
        stage,
        nodes,
        outs: &[out],
    };
    shader
        .check()
        .unwrap_or_else(|e| panic!("{name} : description refusée : {e:?}"));
    let mut words = [0u32; 1024];
    let len = spirv::emit(&shader, &mut words)
        .unwrap_or_else(|e| panic!("{name} : émission refusée : {e:?}"));
    let bytes: Vec<u8> = words
        .iter()
        .take(len)
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let module = naga::front::spv::parse_u8_slice(&bytes, &naga::front::spv::Options::default())
        .unwrap_or_else(|e| panic!("{name} : lecture refusée : {e:?}"));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{name} : module invalide : {e:?}"));
    let mut arenas = Vec::new();
    for (_, function) in module.functions.iter() {
        arenas.push((function.expressions.clone(), module.clone()));
    }
    for entry in &module.entry_points {
        arenas.push((entry.function.expressions.clone(), module.clone()));
    }
    arenas
}

/// La composante du bloc de constantes dont vient cette expression : les
/// opérandes des essais sont les composantes 0, 1, 2 du même vecteur, ce qui
/// permet de juger leur ordre.
fn component(arena: &naga::Arena<E>, handle: naga::Handle<E>) -> Option<u32> {
    match arena[handle] {
        E::AccessIndex { index, .. } => Some(index),
        E::Load { pointer } => component(arena, pointer),
        _ => None,
    }
}

/// Trois scalaires distincts : les composantes 0, 1 et 2 du vecteur poussé.
const XYZ: [Node; 4] = [
    Node::Push(0, Ty::Vec4),
    Node::Extract(Id(0), 0),
    Node::Extract(Id(0), 1),
    Node::Extract(Id(0), 2),
];
const X: Id = Id(1);
const Y: Id = Id(2);
const Z: Id = Id(3);

/// Un nuanceur de fragments : `XYZ`, le nœud à l'essai (rang 4), puis de
/// quoi en faire une couleur.
fn fragment(name: &str, node: Node, scalar: bool) -> Vec<(naga::Arena<E>, naga::Module)> {
    let mut nodes = XYZ.to_vec();
    nodes.push(node);
    let out = if scalar {
        nodes.push(Node::Vec4(Id(4), Id(4), Id(4), Id(4)));
        Out::Color(Id(5))
    } else {
        Out::Color(Id(4))
    };
    read(name, Stage::Fragment, &nodes, out)
}

fn found(
    name: &str,
    arenas: &[(naga::Arena<E>, naga::Module)],
    wanted: impl Fn(&naga::Arena<E>, &E) -> bool,
) {
    let seen = arenas
        .iter()
        .any(|(arena, _)| arena.iter().any(|(_, e)| wanted(arena, e)));
    assert!(
        seen,
        "{name} : le lecteur ne retrouve pas l'opération, opérandes dans l'ordre ; il lit {:#?}",
        arenas.iter().map(|a| &a.0).collect::<Vec<_>>()
    );
}

fn binary(name: &str, node: Node, op: B) {
    let arenas = fragment(name, node, true);
    found(
        name,
        &arenas,
        |arena, e| matches!(*e, E::Binary { op: o, left, right } if o == op && component(arena, left) == Some(0) && component(arena, right) == Some(1)),
    );
}

fn math(name: &str, node: Node, fun: M, operands: usize) {
    let arenas = fragment(name, node, true);
    found(name, &arenas, |arena, e| match *e {
        E::Math {
            fun: f,
            arg,
            arg1,
            arg2,
            ..
        } if f == fun => {
            let got = [Some(arg), arg1, arg2].map(|h| h.and_then(|h| component(arena, h)));
            let expected =
                [Some(0), Some(1), Some(2)].map(|c| c.filter(|c| (*c as usize) < operands));
            got == expected
        }
        _ => false,
    });
}

#[test]
fn arithmetic_nodes_are_the_operations_they_name() {
    binary("Add", Node::Add(X, Y), B::Add);
    binary("Sub", Node::Sub(X, Y), B::Subtract);
    binary("Mul", Node::Mul(X, Y), B::Multiply);
    binary("Div", Node::Div(X, Y), B::Divide);
}

#[test]
fn comparison_and_choice_keep_their_operands_in_order() {
    // `x < y`, puis le choix : `y` si vrai, sinon `z`.
    let mut nodes = XYZ.to_vec();
    nodes.extend([
        Node::Less(X, Y),
        Node::Select(Id(4), Y, Z),
        Node::Vec4(Id(5), Id(5), Id(5), Id(5)),
    ]);
    let arenas = read("Less, Select", Stage::Fragment, &nodes, Out::Color(Id(6)));
    found(
        "Less",
        &arenas,
        |arena, e| matches!(*e, E::Binary { op: B::Less, left, right } if component(arena, left) == Some(0) && component(arena, right) == Some(1)),
    );
    found(
        "Select",
        &arenas,
        |arena, e| matches!(*e, E::Select { accept, reject, .. } if component(arena, accept) == Some(1) && component(arena, reject) == Some(2)),
    );
}

#[test]
fn extended_instructions_are_the_functions_they_name() {
    math("Abs", Node::Abs(X), M::Abs, 1);
    math("Floor", Node::Floor(X), M::Floor, 1);
    math("Min", Node::Min(X, Y), M::Min, 2);
    math("Max", Node::Max(X, Y), M::Max, 2);
    math("Clamp", Node::Clamp(X, Y, Z), M::Clamp, 3);
    math("Mix", Node::Mix(X, Y, Z), M::Mix, 3);
    math("SmoothStep", Node::SmoothStep(X, Y, Z), M::SmoothStep, 3);
}

#[test]
fn vector_nodes_build_what_they_say() {
    // Un vecteur de trois composantes, dans l'ordre z, x, y.
    let mut nodes = XYZ.to_vec();
    nodes.extend([
        Node::Vec3(Z, X, Y),
        Node::Extract(Id(4), 0),
        Node::Vec4(Id(5), Id(5), Id(5), Id(5)),
    ]);
    let arenas = read("Vec3", Stage::Fragment, &nodes, Out::Color(Id(6)));
    found("Vec3", &arenas, |arena, e| match e {
        E::Compose { components, .. } => {
            components
                .iter()
                .map(|c| component(arena, *c))
                .collect::<Vec<_>>()
                == [Some(2), Some(0), Some(1)]
        }
        _ => false,
    });
    // Le produit scalaire de deux vecteurs, et un vecteur fois un scalaire.
    let nodes = [
        Node::Push(0, Ty::Vec4),
        Node::Push(16, Ty::Vec4),
        Node::Dot(Id(0), Id(1)),
        Node::Scale(Id(0), Id(2)),
    ];
    let arenas = read("Dot, Scale", Stage::Fragment, &nodes, Out::Color(Id(3)));
    found("Dot", &arenas, |_, e| {
        matches!(
            e,
            E::Math {
                fun: M::Dot,
                arg1: Some(_),
                arg2: None,
                ..
            }
        )
    });
    found(
        "Scale",
        &arenas,
        |arena, e| matches!(*e, E::Binary { op: B::Multiply, left, right } if matches!(arena[right], E::Math { fun: M::Dot, .. }) && !matches!(arena[left], E::Math { .. })),
    );
}

#[test]
fn integer_nodes_are_the_operations_they_name() {
    // Étage des sommets : le rang du sommet, masqué, décalé, comparé,
    // converti.
    let nodes = [
        Node::VertexIndex,
        Node::U(3),
        Node::And(Id(0), Id(1)),
        Node::Shr(Id(0), Id(1)),
        Node::Eq(Id(2), Id(3)),
        Node::ToF(Id(3)),
        Node::F(1.0),
        Node::Select(Id(4), Id(5), Id(6)),
        Node::Vec4(Id(7), Id(7), Id(7), Id(6)),
    ];
    let arenas = read(
        "And, Shr, Eq, ToF",
        Stage::Vertex,
        &nodes,
        Out::Position(Id(8)),
    );
    found("And", &arenas, |_, e| {
        matches!(e, E::Binary { op: B::And, .. })
    });
    found("Shr", &arenas, |_, e| {
        matches!(
            e,
            E::Binary {
                op: B::ShiftRight,
                ..
            }
        )
    });
    found(
        "Eq",
        &arenas,
        |arena, e| matches!(*e, E::Binary { op: B::Equal, left, right } if matches!(arena[left], E::Binary { op: B::And, .. }) && matches!(arena[right], E::Binary { op: B::ShiftRight, .. })),
    );
    found("ToF", &arenas, |_, e| {
        matches!(
            e,
            E::As {
                target: naga::Scalar {
                    kind: naga::ScalarKind::Float,
                    ..
                },
                ..
            }
        )
    });
}
