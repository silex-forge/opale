//! Émetteur SPIR-V 1.0 : d'une description jugée vers les mots d'un module.
//!
//! Les identifiants sont **fixes** : chaque type, chaque variable et chaque
//! nœud a le sien, connu d'avance, si bien que le module s'écrit section par
//! section sans table ni allocation. SPIR-V n'exige pas des identifiants
//! serrés, seulement une borne ; un type n'est déclaré que s'il sert.
//!
//! Sous-ensemble émis : `Shader` pour seule capacité, `GLSL.std.450` pour
//! seul jeu étendu, une fonction `main` en ligne droite. Les numéros
//! d'instructions sont ceux de la spécification SPIR-V (Khronos).

use crate::{Checked, Fault, Id, MAX_NODES, Node, Out, Shader, Stage, Ty};

/// Premier mot d'un module.
pub const MAGIC: u32 = 0x0723_0203;
/// SPIR-V 1.0, que Vulkan 1.0 et suivants acceptent.
pub const VERSION: u32 = 0x0001_0000;

// Identifiants fixes.
const EXT: u32 = 1;
const VOID: u32 = 2;
const FN_TYPE: u32 = 3;
const MAIN: u32 = 4;
const LABEL: u32 = 5;
/// Types : 6 + rang (`Bool`, `U32`, `F32`, `Vec2`, `Vec3`, `Vec4`).
const TYPE: u32 = 6;
const PTR_INPUT: u32 = 12;
const PTR_OUTPUT: u32 = 18;
const PTR_PUSH: u32 = 24;
const PUSH_STRUCT: u32 = 30;
const PTR_PUSH_STRUCT: u32 = 31;
const PUSH_VAR: u32 = 32;
const IMAGE: u32 = 33;
const SAMPLED_IMAGE: u32 = 34;
const PTR_IMAGE: u32 = 35;
const VERTEX_INDEX: u32 = 36;
const POSITION: u32 = 37;
const COLOR: u32 = 38;
const LOD_ZERO: u32 = 39;
const INPUT_VAR: u32 = 40;
const VARYING_VAR: u32 = 56;
const TEXTURE_VAR: u32 = 72;
const MEMBER_INDEX: u32 = 80;
const SAMPLER: u32 = 96;
const PTR_SAMPLER: u32 = 97;
const SAMPLER_VAR: u32 = 98;
/// Quatre identifiants par nœud : sa valeur, puis trois intermédiaires.
const NODE: u32 = 104;
const PER_NODE: u32 = 4;
// `MAX_NODES` vaut 128 : la conversion est exacte.
#[allow(clippy::cast_possible_truncation)]
const BOUND: u32 = NODE + PER_NODE * MAX_NODES as u32;

// Classes de stockage.
const UNIFORM_CONSTANT: u32 = 0;
const INPUT: u32 = 1;
const OUTPUT: u32 = 3;
const PUSH_CONSTANT: u32 = 9;

const fn rank(ty: Ty) -> u32 {
    match ty {
        Ty::Bool => 0,
        Ty::U32 => 1,
        Ty::F32 => 2,
        Ty::Vec2 => 3,
        Ty::Vec3 => 4,
        Ty::Vec4 => 5,
    }
}

const fn type_id(ty: Ty) -> u32 {
    TYPE.wrapping_add(rank(ty))
}

/// Identifiant de la valeur d'un nœud.
const fn value(id: Id) -> u32 {
    NODE.wrapping_add((id.0 as u32).wrapping_mul(PER_NODE))
}

/// Écrit des instructions à la suite.
struct Writer<'a> {
    out: &'a mut [u32],
    len: usize,
}

impl Writer<'_> {
    fn word(&mut self, word: u32) -> Result<(), Fault> {
        *self.out.get_mut(self.len).ok_or(Fault::Full)? = word;
        self.len = self.len.wrapping_add(1);
        Ok(())
    }

    /// Une instruction : compte de mots et numéro, puis les opérandes.
    fn inst(&mut self, opcode: u32, operands: &[u32]) -> Result<(), Fault> {
        let count = u32::try_from(operands.len().wrapping_add(1)).map_err(|_| Fault::Full)?;
        if count > 0xFFFF {
            return Err(Fault::Full);
        }
        self.word(count.wrapping_shl(16) | opcode)?;
        for operand in operands {
            self.word(*operand)?;
        }
        Ok(())
    }
}

/// Une liste bornée d'opérandes.
struct Operands {
    words: [u32; 64],
    len: usize,
}

impl Operands {
    fn new(first: &[u32]) -> Result<Self, Fault> {
        let mut list = Self {
            words: [0; 64],
            len: 0,
        };
        for word in first {
            list.push(*word)?;
        }
        Ok(list)
    }

    fn push(&mut self, word: u32) -> Result<(), Fault> {
        *self.words.get_mut(self.len).ok_or(Fault::Full)? = word;
        self.len = self.len.wrapping_add(1);
        Ok(())
    }

    fn as_slice(&self) -> &[u32] {
        self.words.get(..self.len).unwrap_or(&[])
    }
}

/// Les types dont le module a besoin, par rang.
#[derive(Default, Clone, Copy)]
struct Used {
    value: [bool; 6],
    input: [bool; 6],
    output: [bool; 6],
    push: [bool; 6],
}

fn mark(set: &mut [bool; 6], ty: Ty) {
    if let Some(slot) = set.get_mut(rank(ty) as usize) {
        *slot = true;
    }
}

fn used(shader: &Shader<'_>, checked: &Checked) -> Used {
    let mut used = Used::default();
    // Les vecteurs s'appuient sur F32 ; la position et la couleur sur Vec4.
    mark(&mut used.value, Ty::F32);
    for ty in checked.types.iter().take(shader.nodes.len()) {
        mark(&mut used.value, *ty);
    }
    for ty in checked.inputs.iter().flatten() {
        mark(&mut used.value, *ty);
        mark(&mut used.input, *ty);
    }
    for ty in checked.varyings.iter().flatten() {
        mark(&mut used.value, *ty);
        mark(&mut used.output, *ty);
    }
    for member in checked.push.iter().flatten() {
        mark(&mut used.value, member.ty);
        mark(&mut used.push, member.ty);
    }
    mark(&mut used.value, Ty::Vec4);
    mark(&mut used.output, Ty::Vec4);
    if checked.vertex_index {
        mark(&mut used.value, Ty::U32);
        mark(&mut used.input, Ty::U32);
    }
    if checked.samplers.contains(&true) {
        mark(&mut used.value, Ty::Vec2);
    }
    // Les rangs des membres du bloc sont des constantes entières.
    if checked.push.iter().any(Option::is_some) {
        mark(&mut used.value, Ty::U32);
    }
    used
}

const TYPES: [Ty; 6] = [Ty::Bool, Ty::U32, Ty::F32, Ty::Vec2, Ty::Vec3, Ty::Vec4];

/// Les indices qui suivent, bornés par la taille des tables de `Checked`,
/// tiennent tous dans un `u32`.
fn index(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

/// Écrit le module du nuanceur dans `out` et rend le nombre de mots écrits.
///
/// La description est d'abord jugée ([`Shader::check`]) : rien n'est écrit
/// d'un nuanceur refusé.
pub fn emit(shader: &Shader<'_>, out: &mut [u32]) -> Result<usize, Fault> {
    let checked = shader.check()?;
    let used = used(shader, &checked);
    let has_push = checked.push.iter().any(Option::is_some);
    let has_sampler = checked.samplers.contains(&true);
    let mut w = Writer { out, len: 0 };

    // En-tête : mot magique, version, générateur (0 : aucun numéro
    // enregistré), borne des identifiants, schéma.
    for word in [MAGIC, VERSION, 0, BOUND, 0] {
        w.word(word)?;
    }
    w.inst(17, &[1])?; // OpCapability Shader
    // OpExtInstImport « GLSL.std.450 »
    w.inst(11, &[EXT, 0x4C53_4C47, 0x6474_732E, 0x3035_342E, 0])?;
    w.inst(14, &[0, 1])?; // OpMemoryModel Logical GLSL450

    // OpEntryPoint : modèle, fonction, « main », puis l'interface.
    let model = match shader.stage {
        Stage::Vertex => 0,
        Stage::Fragment => 4,
    };
    let mut entry = Operands::new(&[model, MAIN, 0x6E69_616D, 0])?;
    if checked.vertex_index {
        entry.push(VERTEX_INDEX)?;
    }
    for (location, _) in checked
        .inputs
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.is_some())
    {
        entry.push(INPUT_VAR.wrapping_add(index(location)))?;
    }
    for (location, _) in checked
        .varyings
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.is_some())
    {
        entry.push(VARYING_VAR.wrapping_add(index(location)))?;
    }
    entry.push(match shader.stage {
        Stage::Vertex => POSITION,
        Stage::Fragment => COLOR,
    })?;
    w.inst(15, entry.as_slice())?;
    if shader.stage == Stage::Fragment {
        w.inst(16, &[MAIN, 7])?; // OpExecutionMode OriginUpperLeft
    }

    // Décorations (OpDecorate 71, OpMemberDecorate 72) : BuiltIn 11,
    // Location 30, Binding 33, DescriptorSet 34, Offset 35, Block 2.
    if checked.vertex_index {
        w.inst(71, &[VERTEX_INDEX, 11, 42])?; // BuiltIn VertexIndex
    }
    match shader.stage {
        Stage::Vertex => w.inst(71, &[POSITION, 11, 0])?, // BuiltIn Position
        Stage::Fragment => w.inst(71, &[COLOR, 30, 0])?,
    }
    for (location, _) in checked
        .inputs
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.is_some())
    {
        w.inst(
            71,
            &[INPUT_VAR.wrapping_add(index(location)), 30, index(location)],
        )?;
    }
    for (location, _) in checked
        .varyings
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.is_some())
    {
        w.inst(
            71,
            &[
                VARYING_VAR.wrapping_add(index(location)),
                30,
                index(location),
            ],
        )?;
    }
    // Les textures : ensemble 0, une liaison chacune. L'échantillonneur de
    // la passe : ensemble 1, liaison 0 (au plus proche ou bilinéaire, choisi
    // par le rendu sans toucher aux textures).
    for (binding, _) in checked.samplers.iter().enumerate().filter(|(_, on)| **on) {
        let variable = TEXTURE_VAR.wrapping_add(index(binding));
        w.inst(71, &[variable, 34, 0])?;
        w.inst(71, &[variable, 33, index(binding)])?;
    }
    if has_sampler {
        w.inst(71, &[SAMPLER_VAR, 34, 1])?;
        w.inst(71, &[SAMPLER_VAR, 33, 0])?;
    }
    if has_push {
        w.inst(71, &[PUSH_STRUCT, 2])?;
        for (member, m) in checked.push.iter().flatten().enumerate() {
            w.inst(72, &[PUSH_STRUCT, index(member), 35, m.offset])?;
        }
    }

    // Types.
    w.inst(19, &[VOID])?; // OpTypeVoid
    w.inst(33, &[FN_TYPE, VOID])?; // OpTypeFunction
    for ty in TYPES {
        if !used.value.get(rank(ty) as usize).copied().unwrap_or(false) {
            continue;
        }
        match ty {
            Ty::Bool => w.inst(20, &[type_id(ty)])?,
            Ty::U32 => w.inst(21, &[type_id(ty), 32, 0])?,
            Ty::F32 => w.inst(22, &[type_id(ty), 32])?,
            Ty::Vec2 | Ty::Vec3 | Ty::Vec4 => {
                w.inst(23, &[type_id(ty), type_id(Ty::F32), ty.components()])?;
            }
        }
    }
    // OpTypePointer, par classe de stockage.
    for (base, class, set) in [
        (PTR_INPUT, INPUT, &used.input),
        (PTR_OUTPUT, OUTPUT, &used.output),
        (PTR_PUSH, PUSH_CONSTANT, &used.push),
    ] {
        for ty in TYPES {
            if set.get(rank(ty) as usize).copied().unwrap_or(false) {
                w.inst(32, &[base.wrapping_add(rank(ty)), class, type_id(ty)])?;
            }
        }
    }
    if has_push {
        let mut members = Operands::new(&[PUSH_STRUCT])?;
        for m in checked.push.iter().flatten() {
            members.push(type_id(m.ty))?;
        }
        w.inst(30, members.as_slice())?; // OpTypeStruct
        w.inst(32, &[PTR_PUSH_STRUCT, PUSH_CONSTANT, PUSH_STRUCT])?;
    }
    if has_sampler {
        // OpTypeImage : flottant, 2D, sans profondeur, sans tableau, un
        // échantillon, échantillonnée, format inconnu.
        w.inst(25, &[IMAGE, type_id(Ty::F32), 1, 0, 0, 0, 1, 0])?;
        w.inst(27, &[SAMPLED_IMAGE, IMAGE])?; // OpTypeSampledImage
        w.inst(32, &[PTR_IMAGE, UNIFORM_CONSTANT, IMAGE])?;
        w.inst(26, &[SAMPLER])?; // OpTypeSampler
        w.inst(32, &[PTR_SAMPLER, UNIFORM_CONSTANT, SAMPLER])?;
    }

    // Constantes (OpConstant 43).
    for (rank, node) in shader.nodes.iter().enumerate() {
        let id = NODE.wrapping_add(index(rank).wrapping_mul(PER_NODE));
        match *node {
            Node::F(v) => w.inst(43, &[type_id(Ty::F32), id, v.to_bits()])?,
            Node::U(v) => w.inst(43, &[type_id(Ty::U32), id, v])?,
            _ => {}
        }
    }
    if has_push {
        for (member, _) in checked.push.iter().flatten().enumerate() {
            let id = MEMBER_INDEX.wrapping_add(index(member));
            w.inst(43, &[type_id(Ty::U32), id, index(member)])?;
        }
    }
    if has_sampler {
        w.inst(43, &[type_id(Ty::F32), LOD_ZERO, 0])?;
    }

    // Variables (OpVariable 59).
    if checked.vertex_index {
        w.inst(
            59,
            &[PTR_INPUT.wrapping_add(rank(Ty::U32)), VERTEX_INDEX, INPUT],
        )?;
    }
    for (location, ty) in checked.inputs.iter().enumerate() {
        if let Some(ty) = ty {
            let pointer = PTR_INPUT.wrapping_add(rank(*ty));
            w.inst(
                59,
                &[pointer, INPUT_VAR.wrapping_add(index(location)), INPUT],
            )?;
        }
    }
    for (location, ty) in checked.varyings.iter().enumerate() {
        if let Some(ty) = ty {
            let pointer = PTR_OUTPUT.wrapping_add(rank(*ty));
            w.inst(
                59,
                &[pointer, VARYING_VAR.wrapping_add(index(location)), OUTPUT],
            )?;
        }
    }
    let target = match shader.stage {
        Stage::Vertex => POSITION,
        Stage::Fragment => COLOR,
    };
    w.inst(
        59,
        &[PTR_OUTPUT.wrapping_add(rank(Ty::Vec4)), target, OUTPUT],
    )?;
    if has_push {
        w.inst(59, &[PTR_PUSH_STRUCT, PUSH_VAR, PUSH_CONSTANT])?;
    }
    for (binding, _) in checked.samplers.iter().enumerate().filter(|(_, on)| **on) {
        let variable = TEXTURE_VAR.wrapping_add(index(binding));
        w.inst(59, &[PTR_IMAGE, variable, UNIFORM_CONSTANT])?;
    }
    if has_sampler {
        w.inst(59, &[PTR_SAMPLER, SAMPLER_VAR, UNIFORM_CONSTANT])?;
    }

    // La fonction.
    w.inst(54, &[VOID, MAIN, 0, FN_TYPE])?; // OpFunction
    w.inst(248, &[LABEL])?; // OpLabel
    for (rank, node) in shader.nodes.iter().enumerate() {
        let ty = checked
            .types
            .get(rank)
            .copied()
            .ok_or(Fault::TooManyNodes)?;
        body(&mut w, &checked, index(rank), node, ty)?;
    }
    for out in shader.outs {
        match *out {
            Out::Position(id) => w.inst(62, &[POSITION, value(id)])?, // OpStore
            Out::Color(id) => w.inst(62, &[COLOR, value(id)])?,
            Out::Varying(location, id) => {
                w.inst(
                    62,
                    &[VARYING_VAR.wrapping_add(u32::from(location)), value(id)],
                )?;
            }
        }
    }
    w.inst(253, &[])?; // OpReturn
    w.inst(56, &[])?; // OpFunctionEnd
    Ok(w.len)
}

/// Écrit les instructions d'un nœud.
fn body(
    w: &mut Writer<'_>,
    checked: &Checked,
    rank: u32,
    node: &Node,
    ty: Ty,
) -> Result<(), Fault> {
    let id = NODE.wrapping_add(rank.wrapping_mul(PER_NODE));
    let spare = id.wrapping_add(1);
    let t = type_id(ty);
    // Instruction de GLSL.std.450 (OpExtInst 12).
    let ext = |w: &mut Writer<'_>, number: u32, operands: &[Id]| {
        let mut list = Operands::new(&[t, id, EXT, number])?;
        for operand in operands {
            list.push(value(*operand))?;
        }
        w.inst(12, list.as_slice())
    };
    match *node {
        // Écrites avec les constantes.
        Node::F(_) | Node::U(_) => Ok(()),
        Node::VertexIndex => w.inst(61, &[t, id, VERTEX_INDEX]), // OpLoad
        Node::Input(location, _) => {
            w.inst(61, &[t, id, INPUT_VAR.wrapping_add(u32::from(location))])
        }
        Node::Push(offset, member) => {
            let index = checked
                .push_index(u32::from(offset))
                .ok_or(Fault::PushLayout(rank as usize))?;
            let pointer = PTR_PUSH.wrapping_add(self::rank(member));
            // OpAccessChain puis OpLoad.
            w.inst(
                65,
                &[pointer, spare, PUSH_VAR, MEMBER_INDEX.wrapping_add(index)],
            )?;
            w.inst(61, &[t, id, spare])
        }
        Node::Vec2(a, b) => w.inst(80, &[t, id, value(a), value(b)]), // OpCompositeConstruct
        Node::Vec3(a, b, c) => w.inst(80, &[t, id, value(a), value(b), value(c)]),
        Node::Vec4(a, b, c, d) => w.inst(80, &[t, id, value(a), value(b), value(c), value(d)]),
        Node::Extract(vector, component) => {
            w.inst(81, &[t, id, value(vector), u32::from(component)])
        }
        Node::Add(a, b) => w.inst(129, &[t, id, value(a), value(b)]), // OpFAdd
        Node::Sub(a, b) => w.inst(131, &[t, id, value(a), value(b)]), // OpFSub
        Node::Mul(a, b) => w.inst(133, &[t, id, value(a), value(b)]), // OpFMul
        Node::Div(a, b) => w.inst(136, &[t, id, value(a), value(b)]), // OpFDiv
        Node::Scale(vector, factor) => w.inst(142, &[t, id, value(vector), value(factor)]), // OpVectorTimesScalar
        Node::Dot(a, b) => w.inst(148, &[t, id, value(a), value(b)]),                       // OpDot
        Node::And(a, b) => w.inst(199, &[t, id, value(a), value(b)]), // OpBitwiseAnd
        Node::Shr(a, b) => w.inst(194, &[t, id, value(a), value(b)]), // OpShiftRightLogical
        Node::Eq(a, b) => w.inst(170, &[t, id, value(a), value(b)]),  // OpIEqual
        Node::ToF(a) => w.inst(112, &[t, id, value(a)]),              // OpConvertUToF
        Node::Less(a, b) => w.inst(184, &[t, id, value(a), value(b)]), // OpFOrdLessThan
        Node::Select(condition, a, b) => {
            w.inst(169, &[t, id, value(condition), value(a), value(b)])
        }
        Node::Floor(a) => ext(w, 8, &[a]),              // Floor
        Node::Abs(a) => ext(w, 4, &[a]),                // FAbs
        Node::Min(a, b) => ext(w, 37, &[a, b]),         // FMin
        Node::Max(a, b) => ext(w, 40, &[a, b]),         // FMax
        Node::Clamp(a, b, c) => ext(w, 43, &[a, b, c]), // FClamp
        Node::Mix(a, b, c) => ext(w, 46, &[a, b, c]),   // FMix
        Node::SmoothStep(a, b, c) => ext(w, 49, &[a, b, c]), // SmoothStep
        Node::Sample(binding, uv) => {
            let (sampler, sampled) = (id.wrapping_add(2), id.wrapping_add(3));
            w.inst(
                61,
                &[IMAGE, spare, TEXTURE_VAR.wrapping_add(u32::from(binding))],
            )?;
            w.inst(61, &[SAMPLER, sampler, SAMPLER_VAR])?;
            w.inst(86, &[SAMPLED_IMAGE, sampled, spare, sampler])?; // OpSampledImage
            // OpImageSampleExplicitLod, opérande d'image « Lod » (2).
            w.inst(88, &[t, id, sampled, value(uv), 2, LOD_ZERO])
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    #[test]
    fn the_header_and_the_first_instructions_are_those_of_the_specification() {
        let nodes = [Node::F(1.0), Node::Vec4(Id(0), Id(0), Id(0), Id(0))];
        let shader = Shader {
            stage: Stage::Fragment,
            nodes: &nodes,
            outs: &[Out::Color(Id(1))],
        };
        let mut words = [0u32; 128];
        let len = emit(&shader, &mut words).unwrap();
        assert_eq!(words[..5], [0x0723_0203, 0x0001_0000, 0, 616, 0]);
        // OpCapability Shader : deux mots, numéro 17.
        assert_eq!(words[5..7], [(2 << 16) | 17, 1]);
        // OpExtInstImport %1 « GLSL.std.450 » : les octets de la chaîne.
        assert_eq!(words[7], (6 << 16) | 11);
        let name: Vec<u8> = words[9..13].iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(&name, b"GLSL.std.450\0\0\0\0");
        // Le module finit par OpReturn puis OpFunctionEnd.
        assert_eq!(words[len - 2..len], [(1 << 16) | 253, (1 << 16) | 56]);
        // Chaque instruction annonce sa longueur : la somme retombe juste.
        let mut at = 5;
        while at < len {
            let count = (words[at] >> 16) as usize;
            assert!(count > 0);
            at += count;
        }
        assert_eq!(at, len);
    }

    #[test]
    fn a_refused_shader_writes_nothing_and_a_short_slice_is_refused() {
        let nodes = [Node::F(1.0)];
        let shader = Shader {
            stage: Stage::Fragment,
            nodes: &nodes,
            outs: &[Out::Color(Id(0))],
        };
        let mut words = [0u32; 128];
        assert_eq!(emit(&shader, &mut words), Err(Fault::Out(0)));
        assert_eq!(words, [0u32; 128]);
        let nodes = [Node::F(1.0), Node::Vec4(Id(0), Id(0), Id(0), Id(0))];
        let shader = Shader {
            stage: Stage::Fragment,
            nodes: &nodes,
            outs: &[Out::Color(Id(1))],
        };
        let len = emit(&shader, &mut words).unwrap();
        for short in 0..len {
            assert_eq!(
                emit(&shader, &mut words[..short]),
                Err(Fault::Full),
                "{short} mots"
            );
        }
    }
}
