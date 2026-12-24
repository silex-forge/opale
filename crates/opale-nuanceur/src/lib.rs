//! `opale-nuanceur` : les nuanceurs d'Opale, décrits par une représentation
//! typée et bornée, et l'émetteur SPIR-V qui en tire des modules.
//!
//! Aucun compilateur dans la chaîne. Un nuanceur est une suite de nœuds, en
//! ligne droite : chaque nœud calcule une valeur à partir de nœuds **déjà
//! écrits** ([`Id`] est un rang dans la suite), puis des sorties désignent
//! les valeurs à écrire. Il n'y a ni boucle ni branche : le coût d'un
//! nuanceur ne dépend pas des valeurs qu'il traite.
//!
//! C'est la représentation qui se réutilise ([`Shader`]), pas le SPIR-V : un
//! second émetteur pourra en tirer le code d'une carte sans pilote Vulkan.
//!
//! - [`Shader::check`] juge une description : références, types, règles de
//!   l'étage, disposition du bloc de constantes poussées ;
//! - [`spirv::emit`] écrit le module dans une tranche bornée ;
//! - [`nuanceurs`] porte les nuanceurs du produit ; leurs modules commités
//!   sont dans `spv/`, et un essai refuse un module qui n'est pas celui que
//!   l'émetteur écrit.
//!
//! Rien n'alloue.
#![no_std]
#![forbid(unsafe_code)]

pub mod nuanceurs;
pub mod spirv;

/// Nombre maximal de nœuds d'un nuanceur.
pub const MAX_NODES: usize = 128;
/// Emplacements (`Location`) d'entrée ou de sortie : 0 à 15.
pub const MAX_LOCATIONS: usize = 16;
/// Liaisons de texture (`Binding`, ensemble 0) : 0 à 7.
pub const MAX_BINDINGS: usize = 8;
/// Membres du bloc de constantes poussées.
pub const MAX_PUSH_MEMBERS: usize = 16;
/// Taille maximale du bloc de constantes poussées, en octets (le minimum
/// que Vulkan garantit).
pub const MAX_PUSH_BYTES: u32 = 128;

/// L'étage du pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Nuanceur de sommets.
    Vertex,
    /// Nuanceur de fragments.
    Fragment,
}

/// Le type d'une valeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// Booléen (résultat d'une comparaison).
    Bool,
    /// Entier non signé de 32 bits.
    U32,
    /// Flottant de 32 bits.
    F32,
    /// Vecteur de deux flottants.
    Vec2,
    /// Vecteur de trois flottants.
    Vec3,
    /// Vecteur de quatre flottants.
    Vec4,
}

impl Ty {
    /// Nombre de composantes d'un vecteur ; 0 pour un scalaire.
    #[must_use]
    pub const fn components(self) -> u32 {
        match self {
            Ty::Vec2 => 2,
            Ty::Vec3 => 3,
            Ty::Vec4 => 4,
            Ty::Bool | Ty::U32 | Ty::F32 => 0,
        }
    }

    /// Flottant ou vecteur de flottants.
    #[must_use]
    pub const fn is_float(self) -> bool {
        matches!(self, Ty::F32 | Ty::Vec2 | Ty::Vec3 | Ty::Vec4)
    }

    /// Taille et alignement dans le bloc de constantes poussées (std430).
    const fn layout(self) -> (u32, u32) {
        match self {
            Ty::Bool | Ty::U32 | Ty::F32 => (4, 4),
            Ty::Vec2 => (8, 8),
            Ty::Vec3 => (12, 16),
            Ty::Vec4 => (16, 16),
        }
    }
}

/// Une valeur : le rang du nœud qui la calcule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Id(pub u8);

/// Un nœud : une valeur calculée à partir de nœuds précédents.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Node {
    /// Constante flottante.
    F(f32),
    /// Constante entière.
    U(u32),
    /// Rang du sommet (`U32`), étage des sommets seulement.
    VertexIndex,
    /// Entrée à l'emplacement donné : attribut de sommet ou valeur interpolée.
    Input(u8, Ty),
    /// Membre du bloc de constantes poussées, à ce décalage en octets.
    Push(u8, Ty),
    /// Vecteur de deux flottants.
    Vec2(Id, Id),
    /// Vecteur de trois flottants.
    Vec3(Id, Id, Id),
    /// Vecteur de quatre flottants.
    Vec4(Id, Id, Id, Id),
    /// Composante d'un vecteur.
    Extract(Id, u8),
    /// Somme, composante par composante.
    Add(Id, Id),
    /// Différence.
    Sub(Id, Id),
    /// Produit, composante par composante.
    Mul(Id, Id),
    /// Quotient.
    Div(Id, Id),
    /// Vecteur multiplié par un flottant.
    Scale(Id, Id),
    /// Produit scalaire de deux vecteurs.
    Dot(Id, Id),
    /// Et bit à bit de deux entiers.
    And(Id, Id),
    /// Décalage logique à droite d'un entier.
    Shr(Id, Id),
    /// Égalité de deux entiers (`Bool`).
    Eq(Id, Id),
    /// Entier converti en flottant.
    ToF(Id),
    /// `a < b` sur deux flottants (`Bool`).
    Less(Id, Id),
    /// Choix sans branche : le deuxième si la condition est vraie, sinon le
    /// troisième (scalaires de même type).
    Select(Id, Id, Id),
    /// Valeur absolue.
    Abs(Id),
    /// Partie entière par défaut, composante par composante.
    Floor(Id),
    /// Minimum.
    Min(Id, Id),
    /// Maximum.
    Max(Id, Id),
    /// Valeur bornée : `(x, bas, haut)`.
    Clamp(Id, Id, Id),
    /// Mélange linéaire : `(a, b, t)`.
    Mix(Id, Id, Id),
    /// Transition lissée : `(bord0, bord1, x)`.
    SmoothStep(Id, Id, Id),
    /// Échantillon de la texture 2D liée à cette liaison (ensemble 0), aux
    /// coordonnées données (`Vec2`), au niveau 0 : un `Vec4`. L'échantillonneur
    /// est celui de la passe (ensemble 1, liaison 0) : au plus proche ou
    /// bilinéaire, choisi par le rendu. Étage des fragments seulement.
    Sample(u8, Id),
}

/// Une sortie du nuanceur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Out {
    /// Position du sommet (`Vec4`) ; une et une seule, étage des sommets.
    Position(Id),
    /// Valeur interpolée vers les fragments, à l'emplacement donné.
    Varying(u8, Id),
    /// Couleur écrite dans la cible 0 (`Vec4`) ; une et une seule, étage des
    /// fragments.
    Color(Id),
}

/// Un nuanceur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shader<'a> {
    /// L'étage.
    pub stage: Stage,
    /// Les nœuds, chacun ne citant que des nœuds précédents.
    pub nodes: &'a [Node],
    /// Les sorties.
    pub outs: &'a [Out],
}

/// Pourquoi une description est refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Trop de nœuds.
    TooManyNodes,
    /// Le nœud de ce rang cite un nœud qui ne le précède pas.
    Forward(usize),
    /// Le nœud de ce rang a un opérande du mauvais type.
    Type(usize),
    /// Le nœud de ce rang n'existe pas à cet étage.
    Stage(usize),
    /// Emplacement, liaison ou composante hors borne, au nœud de ce rang.
    Range(usize),
    /// Deux entrées de même emplacement et de types différents.
    InputClash(usize),
    /// Bloc de constantes poussées : membre mal aligné, qui en recouvre un
    /// autre, hors du bloc, ou trop de membres ; au nœud de ce rang.
    PushLayout(usize),
    /// La sortie de ce rang est invalide (type, étage, doublon, référence).
    Out(usize),
    /// Il manque la position (sommets) ou la couleur (fragments).
    MissingOut,
    /// La tranche de sortie est trop courte pour le module.
    Full,
}

/// Un membre du bloc de constantes poussées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PushMember {
    /// Décalage en octets.
    pub offset: u32,
    /// Type.
    pub ty: Ty,
}

/// Pourquoi deux étages ne font pas un pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkFault {
    /// Le premier n'est pas un étage de sommets, ou le second de fragments.
    Stage,
    /// L'étage des sommets est refusé.
    Vertex(Fault),
    /// L'étage des fragments est refusé.
    Fragment(Fault),
    /// Le fragment lit cet emplacement, que le sommet n'écrit pas.
    Unwritten(usize),
    /// L'emplacement n'a pas le même type des deux côtés.
    Type(usize),
    /// Le membre du bloc de constantes à ce décalage (côté fragment) n'a pas
    /// le même type côté sommet, ou y chevauche un autre membre.
    Push(u32),
}

/// Juge que deux étages font un pipeline : le fragment ne lit que des
/// emplacements que le sommet écrit, avec le même type, et les deux étages
/// lisent le même bloc de constantes poussées (un membre présent des deux
/// côtés a le même décalage et le même type ; aucun n'en chevauche un autre).
pub fn link(vertex: &Shader<'_>, fragment: &Shader<'_>) -> Result<(), LinkFault> {
    if (vertex.stage, fragment.stage) != (Stage::Vertex, Stage::Fragment) {
        return Err(LinkFault::Stage);
    }
    let written = vertex.check().map_err(LinkFault::Vertex)?;
    let read = fragment.check().map_err(LinkFault::Fragment)?;
    for (location, (input, varying)) in read.inputs.iter().zip(&written.varyings).enumerate() {
        match (input, varying) {
            (Some(_), None) => return Err(LinkFault::Unwritten(location)),
            (Some(a), Some(b)) if a != b => return Err(LinkFault::Type(location)),
            _ => {}
        }
    }
    for member in read.push.iter().flatten() {
        let end = member.offset.saturating_add(member.ty.layout().0);
        for other in written.push.iter().flatten() {
            let other_end = other.offset.saturating_add(other.ty.layout().0);
            let overlap = member.offset < other_end && other.offset < end;
            if overlap && member != other {
                return Err(LinkFault::Push(member.offset));
            }
        }
    }
    Ok(())
}

/// Ce que [`Shader::check`] a établi : de quoi émettre sans rien rejuger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    /// Type de chaque nœud.
    pub types: [Ty; MAX_NODES],
    /// Type de l'entrée de chaque emplacement utilisé.
    pub inputs: [Option<Ty>; MAX_LOCATIONS],
    /// Type de la valeur interpolée écrite à chaque emplacement.
    pub varyings: [Option<Ty>; MAX_LOCATIONS],
    /// Liaisons de texture utilisées.
    pub samplers: [bool; MAX_BINDINGS],
    /// Membres du bloc de constantes poussées, par décalage croissant.
    pub push: [Option<PushMember>; MAX_PUSH_MEMBERS],
    /// Le rang du sommet est lu.
    pub vertex_index: bool,
}

impl Checked {
    /// Rang d'un membre du bloc de constantes poussées.
    #[must_use]
    pub fn push_index(&self, offset: u32) -> Option<u32> {
        let index = self
            .push
            .iter()
            .position(|m| m.is_some_and(|m| m.offset == offset))?;
        u32::try_from(index).ok()
    }

    /// Taille du bloc de constantes poussées, en octets.
    #[must_use]
    pub fn push_size(&self) -> u32 {
        self.push
            .iter()
            .flatten()
            .map(|m| m.offset.saturating_add(m.ty.layout().0))
            .max()
            .unwrap_or(0)
    }
}

impl Shader<'_> {
    /// Juge la description. Rien n'est émis d'un nuanceur refusé.
    pub fn check(&self) -> Result<Checked, Fault> {
        if self.nodes.len() > MAX_NODES {
            return Err(Fault::TooManyNodes);
        }
        let mut checked = Checked {
            types: [Ty::F32; MAX_NODES],
            inputs: [None; MAX_LOCATIONS],
            varyings: [None; MAX_LOCATIONS],
            samplers: [false; MAX_BINDINGS],
            push: [None; MAX_PUSH_MEMBERS],
            vertex_index: false,
        };
        for (rank, node) in self.nodes.iter().enumerate() {
            let ty = self.node_type(rank, node, &mut checked)?;
            *checked.types.get_mut(rank).ok_or(Fault::TooManyNodes)? = ty;
        }
        let (mut position, mut color) = (false, false);
        for (rank, out) in self.outs.iter().enumerate() {
            let value = |id: Id| {
                if usize::from(id.0) < self.nodes.len() {
                    checked
                        .types
                        .get(usize::from(id.0))
                        .copied()
                        .ok_or(Fault::Out(rank))
                } else {
                    Err(Fault::Out(rank))
                }
            };
            match (*out, self.stage) {
                (Out::Position(id), Stage::Vertex) if !position && value(id)? == Ty::Vec4 => {
                    position = true;
                }
                (Out::Color(id), Stage::Fragment) if !color && value(id)? == Ty::Vec4 => {
                    color = true;
                }
                (Out::Varying(location, id), Stage::Vertex) if value(id)?.is_float() => {
                    let ty = value(id)?;
                    let slot = checked
                        .varyings
                        .get_mut(usize::from(location))
                        .filter(|slot| slot.is_none())
                        .ok_or(Fault::Out(rank))?;
                    *slot = Some(ty);
                }
                _ => return Err(Fault::Out(rank)),
            }
        }
        match self.stage {
            Stage::Vertex if position => Ok(checked),
            Stage::Fragment if color => Ok(checked),
            _ => Err(Fault::MissingOut),
        }
    }

    fn node_type(&self, rank: usize, node: &Node, checked: &mut Checked) -> Result<Ty, Fault> {
        // Le type d'un opérande : il doit précéder le nœud.
        let of = |id: Id| {
            if usize::from(id.0) < rank {
                checked
                    .types
                    .get(usize::from(id.0))
                    .copied()
                    .ok_or(Fault::Forward(rank))
            } else {
                Err(Fault::Forward(rank))
            }
        };
        let same = |a: Id, b: Id, accept: fn(Ty) -> bool| {
            let ty = of(a)?;
            if of(b)? == ty && accept(ty) {
                Ok(ty)
            } else {
                Err(Fault::Type(rank))
            }
        };
        let all = |ids: &[Id], wanted: Ty, result: Ty| {
            for id in ids {
                if of(*id)? != wanted {
                    return Err(Fault::Type(rank));
                }
            }
            Ok(result)
        };
        let is_vector = |ty: Ty| ty.components() > 0;
        match *node {
            Node::F(_) => Ok(Ty::F32),
            Node::U(_) => Ok(Ty::U32),
            Node::VertexIndex => {
                if self.stage != Stage::Vertex {
                    return Err(Fault::Stage(rank));
                }
                checked.vertex_index = true;
                Ok(Ty::U32)
            }
            Node::Input(location, ty) => {
                if !ty.is_float() {
                    return Err(Fault::Type(rank));
                }
                let slot = checked
                    .inputs
                    .get_mut(usize::from(location))
                    .ok_or(Fault::Range(rank))?;
                match *slot {
                    Some(previous) if previous != ty => Err(Fault::InputClash(rank)),
                    _ => {
                        *slot = Some(ty);
                        Ok(ty)
                    }
                }
            }
            Node::Push(offset, ty) => {
                if !ty.is_float() {
                    return Err(Fault::Type(rank));
                }
                insert_push(
                    &mut checked.push,
                    PushMember {
                        offset: u32::from(offset),
                        ty,
                    },
                )
                .ok_or(Fault::PushLayout(rank))?;
                Ok(ty)
            }
            Node::Vec2(a, b) => all(&[a, b], Ty::F32, Ty::Vec2),
            Node::Vec3(a, b, c) => all(&[a, b, c], Ty::F32, Ty::Vec3),
            Node::Vec4(a, b, c, d) => all(&[a, b, c, d], Ty::F32, Ty::Vec4),
            Node::Extract(vector, component) => {
                let ty = of(vector)?;
                if !is_vector(ty) {
                    return Err(Fault::Type(rank));
                }
                if u32::from(component) >= ty.components() {
                    return Err(Fault::Range(rank));
                }
                Ok(Ty::F32)
            }
            Node::Add(a, b) | Node::Sub(a, b) | Node::Mul(a, b) | Node::Div(a, b) => {
                same(a, b, Ty::is_float)
            }
            Node::Min(a, b) | Node::Max(a, b) => same(a, b, Ty::is_float),
            Node::Scale(vector, factor) => {
                let ty = of(vector)?;
                if is_vector(ty) && of(factor)? == Ty::F32 {
                    Ok(ty)
                } else {
                    Err(Fault::Type(rank))
                }
            }
            Node::Dot(a, b) => same(a, b, is_vector).map(|_| Ty::F32),
            Node::And(a, b) | Node::Shr(a, b) => all(&[a, b], Ty::U32, Ty::U32),
            Node::Eq(a, b) => all(&[a, b], Ty::U32, Ty::Bool),
            Node::ToF(a) => all(&[a], Ty::U32, Ty::F32),
            Node::Less(a, b) => all(&[a, b], Ty::F32, Ty::Bool),
            Node::Select(condition, a, b) => {
                if of(condition)? != Ty::Bool {
                    return Err(Fault::Type(rank));
                }
                same(a, b, |ty| matches!(ty, Ty::F32 | Ty::U32))
            }
            Node::Abs(a) | Node::Floor(a) => same(a, a, Ty::is_float),
            Node::Clamp(a, b, c) | Node::Mix(a, b, c) | Node::SmoothStep(a, b, c) => {
                same(a, b, Ty::is_float)?;
                same(b, c, Ty::is_float)
            }
            Node::Sample(binding, uv) => {
                if self.stage != Stage::Fragment {
                    return Err(Fault::Stage(rank));
                }
                if of(uv)? != Ty::Vec2 {
                    return Err(Fault::Type(rank));
                }
                *checked
                    .samplers
                    .get_mut(usize::from(binding))
                    .ok_or(Fault::Range(rank))? = true;
                Ok(Ty::Vec4)
            }
        }
    }
}

/// Range un membre dans le bloc, par décalage croissant. `None` : mal
/// aligné, hors du bloc, recouvre un voisin d'un autre type, ou bloc plein.
fn insert_push(
    table: &mut [Option<PushMember>; MAX_PUSH_MEMBERS],
    member: PushMember,
) -> Option<()> {
    let (size, align) = member.ty.layout();
    let end = member.offset.checked_add(size)?;
    if !member.offset.is_multiple_of(align) || end > MAX_PUSH_BYTES {
        return None;
    }
    let mut at = 0usize;
    for (rank, slot) in table.iter().enumerate() {
        let Some(other) = slot else { break };
        if *other == member {
            return Some(());
        }
        let other_end = other.offset.saturating_add(other.ty.layout().0);
        if member.offset < other_end && other.offset < end {
            return None;
        }
        if other.offset < member.offset {
            at = rank.checked_add(1)?;
        }
    }
    // Décale la fin d'un cran ; le dernier doit être libre.
    if table.last()?.is_some() {
        return None;
    }
    table.get_mut(at..)?.rotate_right(1);
    *table.get_mut(at)? = Some(member);
    Some(())
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn fragment<'a>(nodes: &'a [Node], outs: &'a [Out]) -> Shader<'a> {
        Shader {
            stage: Stage::Fragment,
            nodes,
            outs,
        }
    }

    const ONE: [Node; 2] = [Node::F(1.0), Node::Vec4(Id(0), Id(0), Id(0), Id(0))];

    #[test]
    fn a_minimal_fragment_shader_is_accepted_with_its_types() {
        let checked = fragment(&ONE, &[Out::Color(Id(1))]).check().unwrap();
        assert_eq!(checked.types[..2], [Ty::F32, Ty::Vec4]);
        assert_eq!(checked.push_size(), 0);
        assert!(!checked.vertex_index);
    }

    #[test]
    fn a_node_only_cites_nodes_before_it() {
        let nodes = [Node::Vec2(Id(0), Id(1)), Node::F(0.0)];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::Forward(0)));
        let nodes = [Node::F(0.0), Node::Abs(Id(1))];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::Forward(1)));
        let nodes = [Node::F(0.0), Node::Abs(Id(200))];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::Forward(1)));
    }

    #[test]
    fn operand_types_are_judged() {
        let bad: [&[Node]; 9] = [
            &[Node::U(1), Node::Vec2(Id(0), Id(0))],
            &[Node::F(1.0), Node::Extract(Id(0), 0)],
            &[Node::F(1.0), Node::U(1), Node::Add(Id(0), Id(1))],
            &[Node::F(1.0), Node::And(Id(0), Id(0))],
            &[Node::F(1.0), Node::Select(Id(0), Id(0), Id(0))],
            &[Node::F(1.0), Node::Dot(Id(0), Id(0))],
            &[Node::F(1.0), Node::Scale(Id(0), Id(0))],
            &[Node::F(1.0), Node::Sample(0, Id(0))],
            &[Node::Input(0, Ty::U32)],
        ];
        for nodes in bad {
            let last = nodes.len() - 1;
            assert_eq!(
                fragment(nodes, &[]).check(),
                Err(Fault::Type(last)),
                "{nodes:?}"
            );
        }
        let nodes = [
            Node::F(1.0),
            Node::Vec2(Id(0), Id(0)),
            Node::Extract(Id(1), 2),
        ];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::Range(2)));
    }

    #[test]
    fn each_stage_has_its_nodes_and_its_outputs() {
        assert_eq!(
            fragment(&[Node::VertexIndex], &[]).check(),
            Err(Fault::Stage(0))
        );
        let nodes = [
            Node::F(0.0),
            Node::Vec2(Id(0), Id(0)),
            Node::Sample(0, Id(1)),
        ];
        let vertex = Shader {
            stage: Stage::Vertex,
            nodes: &nodes,
            outs: &[],
        };
        assert_eq!(vertex.check(), Err(Fault::Stage(2)));
        // La position est aux sommets, la couleur aux fragments, une fois.
        assert_eq!(
            fragment(&ONE, &[Out::Position(Id(1))]).check(),
            Err(Fault::Out(0))
        );
        assert_eq!(fragment(&ONE, &[]).check(), Err(Fault::MissingOut));
        assert_eq!(
            fragment(&ONE, &[Out::Color(Id(0))]).check(),
            Err(Fault::Out(0))
        );
        assert_eq!(
            fragment(&ONE, &[Out::Color(Id(9))]).check(),
            Err(Fault::Out(0))
        );
        assert_eq!(
            fragment(&ONE, &[Out::Color(Id(1)), Out::Color(Id(1))]).check(),
            Err(Fault::Out(1))
        );
        let vertex = |outs| {
            Shader {
                stage: Stage::Vertex,
                nodes: &ONE,
                outs,
            }
            .check()
        };
        assert_eq!(vertex(&[Out::Varying(0, Id(1))]), Err(Fault::MissingOut));
        assert_eq!(
            vertex(&[
                Out::Position(Id(1)),
                Out::Varying(3, Id(0)),
                Out::Varying(3, Id(1))
            ]),
            Err(Fault::Out(2))
        );
        assert_eq!(
            vertex(&[Out::Position(Id(1)), Out::Varying(16, Id(0))]),
            Err(Fault::Out(1))
        );
        let ok = vertex(&[Out::Position(Id(1)), Out::Varying(3, Id(0))]).unwrap();
        assert_eq!(ok.varyings[3], Some(Ty::F32));
    }

    #[test]
    fn inputs_and_bindings_are_bounded() {
        assert_eq!(
            fragment(&[Node::Input(16, Ty::F32)], &[]).check(),
            Err(Fault::Range(0))
        );
        let nodes = [Node::Input(1, Ty::Vec2), Node::Sample(8, Id(0))];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::Range(1)));
        let nodes = [Node::Input(1, Ty::Vec2), Node::Input(1, Ty::Vec3)];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::InputClash(1)));
    }

    #[test]
    fn the_push_constant_block_is_laid_out_in_order_and_judged() {
        let nodes = [
            Node::Push(16, Ty::Vec4),
            Node::Push(0, Ty::Vec2),
            Node::Push(8, Ty::F32),
            Node::Push(16, Ty::Vec4),
            Node::Vec4(Id(2), Id(2), Id(2), Id(2)),
        ];
        let checked = fragment(&nodes, &[Out::Color(Id(4))]).check().unwrap();
        let offsets: Vec<u32> = checked.push.iter().flatten().map(|m| m.offset).collect();
        assert_eq!(offsets, [0, 8, 16]);
        assert_eq!(checked.push_index(8), Some(1));
        assert_eq!(checked.push_index(4), None);
        assert_eq!(checked.push_size(), 32);
        for (bad, rank) in [
            (&[Node::Push(4, Ty::Vec2)][..], 0), // mal aligné
            (&[Node::Push(0, Ty::Vec4), Node::Push(8, Ty::F32)][..], 1), // recouvre
            (&[Node::Push(0, Ty::F32), Node::Push(0, Ty::Vec2)][..], 1), // même place, autre type
            (&[Node::Push(124, Ty::Vec2)][..], 0), // mal aligné et hors bloc
            (&[Node::Push(128, Ty::F32)][..], 0), // hors bloc
        ] {
            assert_eq!(
                fragment(bad, &[]).check(),
                Err(Fault::PushLayout(rank)),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn too_many_nodes_or_members_are_refused() {
        let nodes = [Node::F(0.0); MAX_NODES + 1];
        assert_eq!(fragment(&nodes, &[]).check(), Err(Fault::TooManyNodes));
        let mut nodes = [Node::F(0.0); MAX_PUSH_MEMBERS + 1];
        for (i, node) in nodes.iter_mut().enumerate() {
            *node = Node::Push(u8::try_from(i * 4).unwrap(), Ty::F32);
        }
        assert_eq!(
            fragment(&nodes, &[]).check(),
            Err(Fault::PushLayout(MAX_PUSH_MEMBERS))
        );
    }
    #[test]
    fn floor_takes_a_float_and_keeps_its_type() {
        let nodes = [Node::Push(0, Ty::Vec4), Node::Floor(Id(0))];
        let shader = Shader {
            stage: Stage::Fragment,
            nodes: &nodes,
            outs: &[Out::Color(Id(1))],
        };
        assert_eq!(shader.check().unwrap().types[1], Ty::Vec4);
        let nodes = [Node::U(1), Node::Floor(Id(0))];
        let shader = Shader {
            stage: Stage::Fragment,
            nodes: &nodes,
            outs: &[],
        };
        assert_eq!(shader.check().err(), Some(Fault::Type(1)));
    }
}
