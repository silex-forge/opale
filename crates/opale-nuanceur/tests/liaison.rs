//! Les deux étages d'un pipeline s'accordent : un fragment ne lit que ce que
//! le sommet écrit, avec le même type, et les deux lisent le même bloc de
//! constantes.

// Fichier d'essais : paniquer est sa façon d'échouer.
#![allow(clippy::unwrap_used, clippy::panic)]

use opale_nuanceur::nuanceurs::{
    FRAGMENT_APLAT, FRAGMENT_COUCHE, PIPELINES, SOMMET_QUAD, SOMMET_TRIANGLE,
};
use opale_nuanceur::{Id, LinkFault, Node, Out, Shader, Stage, Ty, link};

#[test]
fn every_pipeline_of_the_product_links() {
    assert_eq!(PIPELINES.len(), 5);
    for (name, vertex, fragment) in PIPELINES {
        assert_eq!(link(&vertex, &fragment), Ok(()), "{name}");
    }
}

#[test]
fn a_fragment_cannot_read_what_the_vertex_does_not_write() {
    // `fragment-couche` lit les coordonnées de texture à l'emplacement 0 ;
    // `sommet-triangle` n'écrit aucune valeur interpolée.
    assert_eq!(
        link(&SOMMET_TRIANGLE, &FRAGMENT_COUCHE),
        Err(LinkFault::Unwritten(0))
    );
    // Le même emplacement, mais pas le même type.
    let wide = Shader {
        stage: Stage::Fragment,
        nodes: &[Node::Input(0, Ty::Vec4)],
        outs: &[Out::Color(Id(0))],
    };
    assert_eq!(link(&SOMMET_QUAD, &wide), Err(LinkFault::Type(0)));
}

#[test]
fn both_stages_must_read_the_same_push_block() {
    // Un fragment qui lit un flottant là où le sommet lit un vecteur.
    let odd = Shader {
        stage: Stage::Fragment,
        nodes: &[
            Node::Push(0, Ty::F32),
            Node::Vec4(Id(0), Id(0), Id(0), Id(0)),
        ],
        outs: &[Out::Color(Id(1))],
    };
    assert_eq!(link(&SOMMET_QUAD, &odd), Err(LinkFault::Push(0)));
    // Un membre qui en chevauche un autre de l'autre étage.
    let astride = Shader {
        stage: Stage::Fragment,
        nodes: &[
            Node::Push(8, Ty::Vec2),
            Node::Extract(Id(0), 0),
            Node::Vec4(Id(1), Id(1), Id(1), Id(1)),
        ],
        outs: &[Out::Color(Id(2))],
    };
    assert_eq!(link(&SOMMET_QUAD, &astride), Err(LinkFault::Push(8)));
}

#[test]
fn the_stages_must_be_given_in_order_and_be_valid() {
    assert_eq!(link(&FRAGMENT_APLAT, &SOMMET_QUAD), Err(LinkFault::Stage));
    let broken = Shader {
        stage: Stage::Fragment,
        nodes: &[],
        outs: &[],
    };
    assert!(matches!(
        link(&SOMMET_QUAD, &broken),
        Err(LinkFault::Fragment(_))
    ));
}
