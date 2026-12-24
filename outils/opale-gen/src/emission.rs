//! Écrit le Rust d'`opale-vk` : pour chaque commande de la liste blanche, une
//! fonction d'encodage et, s'il y a une réponse, une fonction de décodage ;
//! et les seuls types qu'elles atteignent.
//!
//! Les règles sont celles de `VK_EXT_command_serialization` telles que le
//! serveur de rendu les applique (elles ont été comparées au code produit
//! par le générateur de référence de venus-protocol, voir le README) :
//!
//! - entrée (pointeur `const`) : la valeur entière ;
//! - sortie (pointeur non `const`) : à l'aller, seulement `sType`, `pNext`,
//!   les poignées et les comptes (forme « partielle ») ; au retour, tout ;
//! - une forme que le générateur ne connaît pas est une **erreur** : rien
//!   n'est deviné.

use crate::registre::{Registry, TypeDef, Var};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// La liste blanche.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Whitelist {
    /// Commandes à écrire.
    pub commands: Vec<String>,
    /// Structures admises dans une chaîne `pNext`.
    pub chains: Vec<String>,
}

/// Lit la liste blanche : `commande <nom>` ou `chaine <nom>` par ligne, `#`
/// ouvre un commentaire.
pub fn parse_whitelist(text: &str) -> Result<Whitelist, String> {
    let mut list = Whitelist::default();
    for (index, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (kind, name) = line
            .split_once(' ')
            .map_or((line, ""), |(k, n)| (k, n.trim()));
        let target = match kind {
            "commande" if !name.is_empty() => &mut list.commands,
            "chaine" if !name.is_empty() => &mut list.chains,
            _ => return Err(format!("liste blanche, ligne {} : « {line} »", index + 1)),
        };
        let name = name.to_string();
        if target.contains(&name) {
            return Err(format!("liste blanche : « {name} » deux fois"));
        }
        target.push(name);
    }
    Ok(list)
}

/// `pCreateInfo` → `p_create_info`, `pipelineCacheUUID` → `pipeline_cache_uuid`.
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            let previous = chars.get(i - 1).copied().unwrap_or('_');
            let next = chars.get(i + 1).copied();
            if previous.is_ascii_lowercase()
                || (previous.is_ascii_uppercase() && next.is_some_and(|n| n.is_ascii_lowercase()))
            {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    if out == "type" {
        "r#type".to_string()
    } else {
        out
    }
}

fn camel(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

/// Ce qu'une valeur est sur le fil.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Wire {
    /// Scalaire, énuméré, masque : la méthode du flux qui le porte.
    Prim(&'static str),
    Handle,
    Struct,
    Union,
}

/// La forme d'une variable.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    Value,
    Fixed(u64),
    Str,
    StrArray(String),
    Blob(String),
    Array(String),
    Single,
    Next,
    Allocator,
}

#[derive(Debug, Default, Clone, Copy)]
struct Use {
    input: bool,
    output: bool,
}

struct Gen<'r> {
    reg: &'r Registry,
    chains: &'r [String],
    /// Structures et unions atteintes, et dans quel sens.
    uses: BTreeMap<String, Use>,
    /// Tout type nommé atteint (nom résolu).
    reached: BTreeSet<String>,
}

type Res<T> = Result<T, String>;

impl<'r> Gen<'r> {
    fn wire(&self, ty: &str) -> Res<(String, Wire)> {
        let (name, def) = self.reg.resolve(ty)?;
        let wire = match def {
            TypeDef::Scalar(s) => Wire::Prim(s),
            TypeDef::Enum if name.contains("FlagBits") => Wire::Prim("u32"),
            TypeDef::Enum => Wire::Prim("i32"),
            TypeDef::Bitmask { wide: true, .. } => Wire::Prim("u64"),
            TypeDef::Bitmask { wide: false, .. } => Wire::Prim("u32"),
            TypeDef::Handle => Wire::Handle,
            TypeDef::Struct { .. } => Wire::Struct,
            TypeDef::Union { .. } => Wire::Union,
            TypeDef::Alias(_) | TypeDef::Other => {
                return Err(format!("type « {name} » non sérialisable"));
            }
        };
        Ok((name.to_string(), wire))
    }

    fn shape(&self, var: &Var, in_struct: bool) -> Res<Shape> {
        if let Some(reason) = &var.refused {
            return Err(reason.clone());
        }
        if var.name == "pNext" && var.ty == "void" && var.ptr == 1 {
            return Ok(Shape::Next);
        }
        if var.ty == "VkAllocationCallbacks" && !in_struct && var.ptr == 1 {
            return Ok(Shape::Allocator);
        }
        if in_struct && var.ptr > 0 && !var.is_const {
            return Err("pointeur de sortie dans une structure".to_string());
        }
        let len: Vec<&str> = var.len.iter().map(String::as_str).collect();
        match (var.ptr, var.dim, var.ty.as_str(), len.as_slice()) {
            (0, None, _, []) => Ok(Shape::Value),
            // Un tableau de taille fixe garde sa taille, quoi que dise `len`.
            (0, Some(n), _, _) => Ok(Shape::Fixed(n)),
            (1, None, "char", ["null-terminated"]) if var.is_const => Ok(Shape::Str),
            (2, None, "char", [count, "null-terminated"]) if var.is_const => {
                Ok(Shape::StrArray((*count).to_string()))
            }
            (1, None, "void", [size]) if var.is_const => Ok(Shape::Blob((*size).to_string())),
            (1, None, ty, []) if ty != "void" && ty != "char" => Ok(Shape::Single),
            (1, None, ty, [count]) if ty != "void" && *count != "null-terminated" => {
                Ok(Shape::Array((*count).to_string()))
            }
            _ => Err("forme de pointeur ou de tableau inconnue du générateur".to_string()),
        }
    }

    /// Parcourt un type atteint ; `out` : dans une position de sortie.
    fn reach(&mut self, ty: &str, out: bool) -> Res<()> {
        let (name, wire) = self.wire(ty)?;
        self.reached.insert(name.clone());
        if !matches!(wire, Wire::Struct | Wire::Union) {
            return Ok(());
        }
        let entry = self.uses.entry(name.clone()).or_default();
        if (out && entry.output) || (!out && entry.input) {
            return Ok(());
        }
        if out {
            entry.output = true;
        } else {
            entry.input = true;
        }
        if out && wire == Wire::Union {
            return Err(format!("{name} : union en sortie"));
        }
        for member in self.members(&name)?.to_vec() {
            let shape = self
                .shape(&member, true)
                .map_err(|e| format!("{name}.{} : {e}", member.name))?;
            match shape {
                Shape::Next => {}
                Shape::Value | Shape::Fixed(_) => self.reach(&member.ty, out)?,
                _ if out => {
                    return Err(format!("{name}.{} : pointeur dans une sortie", member.name));
                }
                Shape::Str | Shape::StrArray(_) | Shape::Blob(_) => {}
                _ => self.reach(&member.ty, false)?,
            }
        }
        if !out {
            for chain in self.allowed_chains(&name)? {
                self.reach(&chain, false)?;
            }
        }
        Ok(())
    }

    fn members(&self, name: &str) -> Res<&'r [Var]> {
        match self.reg.types.get(name) {
            Some(TypeDef::Struct { members, .. } | TypeDef::Union { members }) => Ok(members),
            _ => Err(format!("{name} : ni structure ni union")),
        }
    }

    /// Structures de la liste blanche qui peuvent étendre `base`.
    fn allowed_chains(&self, base: &str) -> Res<Vec<String>> {
        let mut out = Vec::new();
        for chain in self.chains {
            match self.reg.types.get(chain) {
                Some(TypeDef::Struct { extends, .. }) => {
                    if extends.iter().any(|e| e == base) {
                        out.push(chain.clone());
                    }
                }
                _ => return Err(format!("chaine {chain} : pas une structure du registre")),
            }
        }
        Ok(out)
    }

    fn has_next_field(&self, name: &str) -> Res<bool> {
        Ok(self.chains.iter().any(|c| c == name) || !self.allowed_chains(name)?.is_empty())
    }

    fn lifetime(&self, name: &str) -> Res<bool> {
        if self.has_next_field(name)? {
            return Ok(true);
        }
        for member in self.members(name)? {
            match self.shape(member, true)? {
                Shape::Next => {}
                Shape::Value | Shape::Fixed(_) => {
                    let (inner, wire) = self.wire(&member.ty)?;
                    if matches!(wire, Wire::Struct | Wire::Union) && self.lifetime(&inner)? {
                        return Ok(true);
                    }
                }
                _ => return Ok(true),
            }
        }
        Ok(false)
    }

    /// Le type Rust d'un élément ; `lt` : le nom de la durée de vie à écrire.
    fn rust(&self, ty: &str, lt: &str) -> Res<String> {
        let (name, wire) = self.wire(ty)?;
        Ok(match (&wire, self.reg.types.get(ty)) {
            // Un scalaire C nu s'écrit par son type Rust.
            (Wire::Prim(p), Some(TypeDef::Scalar(_))) if !ty.starts_with("Vk") => (*p).to_string(),
            (Wire::Struct | Wire::Union, _) if self.lifetime(&name)? => format!("{name}<{lt}>"),
            _ => name,
        })
    }

    fn stype(&self, name: &str) -> Res<Option<(String, i64)>> {
        let Some(first) = self.members(name)?.first() else {
            return Ok(None);
        };
        let Some(value) = first.values.as_ref().filter(|_| first.name == "sType") else {
            return Ok(None);
        };
        let number = self
            .reg
            .all_values
            .get(value)
            .ok_or_else(|| format!("{name} : « {value} » sans valeur"))?;
        Ok(Some((value.clone(), *number)))
    }
}

/// Écrit l'encodage complet d'une valeur `value` de type `ty`.
fn put(wire: &Wire, value: &str) -> String {
    match wire {
        Wire::Prim(p) => format!("enc.{p}({value})?;"),
        Wire::Handle => format!("enc.u64({value}.0)?;"),
        Wire::Struct | Wire::Union => format!("{value}.encode(enc)?;"),
    }
}

/// Écrit la forme partielle (sortie) ; `None` : rien ne part.
fn put_partial(wire: &Wire, value: &str) -> Option<String> {
    match wire {
        Wire::Prim(_) | Wire::Union => None,
        Wire::Handle => Some(format!("enc.u64({value}.0)?;")),
        Wire::Struct => Some(format!("{value}.encode_partial(enc)?;")),
    }
}

/// Écrit la lecture vers la place `place`.
fn get(name: &str, wire: &Wire, place: &str) -> String {
    match wire {
        Wire::Prim(p) => format!("{place} = dec.{p}()?;"),
        // L'identifiant d'un objet est choisi par l'invité : l'hôte ne peut
        // que le redire. Comme le pilote de référence, on refuse qu'il en
        // donne un autre, au lieu de le laisser écraser le nôtre.
        Wire::Handle => {
            let _ = name;
            let place = place.strip_prefix('*').unwrap_or(place);
            format!("if dec.u64()? != {place}.0 {{ return Err(DecodeError::Handle); }}")
        }
        Wire::Struct | Wire::Union => format!("{place}.decode(dec)?;"),
    }
}

/// Contrôle qu'une tranche non vide a la longueur que dit son compte.
fn count_check(slice: &str, count: &str, prim: &str, error: &str) -> String {
    let wide = if prim == "u64" {
        count.to_string()
    } else {
        format!("u64::from({count})")
    };
    format!(
        "if !{slice}.is_empty() && u64::try_from({slice}.len()) != Ok({wide}) {{ return Err({error}::Count); }}"
    )
}

impl Gen<'_> {
    /// Le compte nommé par `len`, s'il désigne une variable sœur entière :
    /// son expression Rust et son type.
    fn sibling_count(
        &self,
        len: &str,
        siblings: &[Var],
        prefix: &str,
    ) -> Option<(String, &'static str)> {
        let sibling = siblings.iter().find(|s| s.name == len)?;
        let (_, wire) = self.wire(&sibling.ty).ok()?;
        let Wire::Prim(prim @ ("u32" | "u64")) = wire else {
            return None;
        };
        match (sibling.ptr, sibling.dim) {
            (0, None) => Some((format!("{prefix}{}", snake(len)), prim)),
            (1, None) if prefix.is_empty() => Some((format!("*{}", snake(len)), prim)),
            _ => None,
        }
    }

    /// L'expression, sur 64 bits, d'une variable sœur entière.
    fn wide(&self, name: &str, siblings: &[Var], prefix: &str) -> Option<String> {
        let (value, prim) = self.sibling_count(name, siblings, prefix)?;
        Some(if prim == "u64" {
            value
        } else {
            format!("u64::from({value})")
        })
    }

    /// Le contrôle de la longueur d'une tranche contre ce que le registre en
    /// dit (`len`) : un compte frère, un membre d'une structure sœur
    /// (`pInfo->count`), ou l'une des deux expressions du registre
    /// (`taille / n`, `(bits + a) / n`). `None` : `len` ne se contrôle pas
    /// (chaîne terminée par zéro).
    fn length_check(
        &self,
        len: &str,
        siblings: &[Var],
        prefix: &str,
        place: &str,
    ) -> Option<String> {
        if let Some((count, prim)) = self.sibling_count(len, siblings, prefix) {
            return Some(count_check(place, &count, prim, "EncodeError"));
        }
        let name = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric());
        // `pInfo->count` : le compte est un membre d'une structure sœur.
        if let Some((owner, member)) = len.split_once("->")
            && name(owner)
            && name(member)
            && siblings.iter().any(|s| s.name == owner)
        {
            let count = format!("{prefix}{}.{}", snake(owner), snake(member));
            return Some(count_check(place, &count, "u32", "EncodeError"));
        }
        // `taille / n` : la tranche a exactement `taille / n` éléments, et
        // `taille` est un multiple de `n`.
        if let Some((size, unit)) = len.split_once(" / ")
            && name(size)
            && unit.parse::<u64>().is_ok()
            && siblings.iter().any(|s| s.name == size)
        {
            let wide = self.wide(size, siblings, prefix)?;
            return Some(format!(
                "if u64::try_from({place}.len()).ok().and_then(|n| n.checked_mul({unit})) != Some({wide}) {{ return Err(EncodeError::Count); }}"
            ));
        }
        // `(bits + a) / n` : une tranche non vide a ce nombre de mots.
        if let Some((sum, unit)) = len.split_once(") / ")
            && let Some((bits, add)) = sum.strip_prefix('(').and_then(|s| s.split_once(" + "))
            && name(bits)
            && add.parse::<u64>().is_ok()
            && unit.parse::<u64>().is_ok()
            && siblings.iter().any(|s| s.name == bits)
        {
            // Les deux formes du registre arrondissent au mot supérieur.
            if add.parse::<u64>().ok().and_then(|a| a.checked_add(1)) != unit.parse::<u64>().ok() {
                return None;
            }
            let wide = self.wide(bits, siblings, prefix)?;
            return Some(format!(
                "if !{place}.is_empty() && u64::try_from({place}.len()) != Ok({wide}.div_ceil({unit})) {{ return Err(EncodeError::Count); }}"
            ));
        }
        None
    }

    /// Lignes d'encodage d'un membre ou d'un paramètre d'entrée. `place` :
    /// l'expression de la valeur ; `prefix` : devant le nom d'un compte.
    fn encode_var(
        &self,
        var: &Var,
        siblings: &[Var],
        place: &str,
        prefix: &str,
        in_struct: bool,
    ) -> Res<Vec<String>> {
        let mut out = Vec::new();
        let check = |len: &str| self.length_check(len, siblings, prefix, place);
        match self.shape(var, in_struct)? {
            Shape::Next => {}
            Shape::Allocator => out.push("enc.simple_pointer(false)?;".to_string()),
            Shape::Str => out.push(format!(
                "match {place} {{ Some(text) => enc.string(text)?, None => enc.array_size(0)? }}"
            )),
            Shape::StrArray(len) => {
                out.extend(check(&len));
                out.push(format!("enc.array_size({place}.len())?;"));
                out.push(format!("for text in {place} {{ enc.string(text)?; }}"));
            }
            Shape::Blob(len) => {
                out.extend(check(&len));
                out.push(format!("enc.array_size({place}.len())?;"));
                out.push(format!("enc.blob({place})?;"));
            }
            Shape::Value => out.push(put(&self.wire(&var.ty)?.1, place)),
            Shape::Fixed(n) => {
                let (_, wire) = self.wire(&var.ty)?;
                out.push(format!("enc.array_size({n})?;"));
                out.push(if wire == Wire::Prim("u8") {
                    format!("enc.blob(&{place})?;")
                } else {
                    format!("for value in {place} {{ {} }}", put(&wire, "value"))
                });
            }
            Shape::Array(len) => {
                let (_, wire) = self.wire(&var.ty)?;
                out.extend(check(&len));
                out.push(format!("enc.array_size({place}.len())?;"));
                out.push(if wire == Wire::Prim("u8") {
                    format!("enc.blob({place})?;")
                } else {
                    let value = if matches!(wire, Wire::Prim(_)) {
                        "*value"
                    } else {
                        "value"
                    };
                    format!("for value in {place} {{ {} }}", put(&wire, value))
                });
            }
            Shape::Single => {
                let (_, wire) = self.wire(&var.ty)?;
                let value = if matches!(wire, Wire::Prim(_)) {
                    "*value"
                } else {
                    "value"
                };
                if in_struct || var.optional {
                    out.push(format!("enc.simple_pointer({place}.is_some())?;"));
                    out.push(format!(
                        "if let Some(value) = {place} {{ {} }}",
                        put(&wire, value)
                    ));
                } else {
                    out.push("enc.simple_pointer(true)?;".to_string());
                    let value = if matches!(wire, Wire::Prim(_)) {
                        format!("*{place}")
                    } else {
                        place.to_string()
                    };
                    out.push(put(&wire, &value));
                }
            }
        }
        Ok(out)
    }

    /// Le type Rust d'un champ ou d'un paramètre d'entrée.
    fn field_type(&self, var: &Var, lt: &str, in_struct: bool) -> Res<String> {
        let amp = if lt == "'_" {
            "&".to_string()
        } else {
            format!("&{lt} ")
        };
        Ok(match self.shape(var, in_struct)? {
            Shape::Next | Shape::Allocator => String::new(),
            Shape::Value => self.rust(&var.ty, lt)?,
            Shape::Fixed(n) => format!("[{}; {n}]", self.rust(&var.ty, lt)?),
            Shape::Str => format!("Option<{amp}str>"),
            Shape::StrArray(_) => format!("{amp}[{amp}str]"),
            Shape::Blob(_) => format!("{amp}[u8]"),
            Shape::Array(_) => format!("{amp}[{}]", self.rust(&var.ty, lt)?),
            Shape::Single if in_struct || var.optional => {
                format!("Option<{amp}{}>", self.rust(&var.ty, lt)?)
            }
            Shape::Single => format!("{amp}{}", self.rust(&var.ty, lt)?),
        })
    }

    fn emit_struct(&self, name: &str, usage: Use, out: &mut String) -> Res<()> {
        let members = self.members(name)?;
        let lifetime = self.lifetime(name)?;
        let (decl, anon) = if lifetime { ("<'a>", "<'_>") } else { ("", "") };
        let stype = self.stype(name)?;
        let next_field = self.has_next_field(name)?;
        let fields: Vec<&Var> = members
            .iter()
            .filter(|m| !(m.name == "sType" && stype.is_some()) && m.name != "pNext")
            .collect();
        let big = fields.iter().any(|m| m.dim.is_some_and(|n| n > 32));

        let _ = writeln!(out, "/// `{name}`.");
        let derive = if big {
            "Clone, Copy, Debug, PartialEq"
        } else {
            "Clone, Copy, Debug, Default, PartialEq"
        };
        let _ = writeln!(out, "#[derive({derive})]\npub struct {name}{decl} {{");
        if next_field {
            let _ = writeln!(
                out,
                "    /// Suite de la chaîne `pNext`.\n    pub p_next: Option<&'a VkChain<'a>>,"
            );
        }
        for m in &fields {
            let _ = writeln!(
                out,
                "    /// `{}`.\n    pub {}: {},",
                m.name,
                snake(&m.name),
                self.field_type(m, "'a", true)?
            );
        }
        let _ = writeln!(out, "}}\n");
        if big {
            let _ = writeln!(
                out,
                "impl Default for {name}{anon} {{\n    fn default() -> Self {{\n        Self {{"
            );
            for m in &fields {
                let value = match m.dim {
                    Some(n) => format!("[Default::default(); {n}]"),
                    None => "Default::default()".to_string(),
                };
                let _ = writeln!(out, "            {}: {value},", snake(&m.name));
            }
            let _ = writeln!(out, "        }}\n    }}\n}}\n");
        }

        let _ = writeln!(out, "impl {name}{anon} {{");
        if usage.input {
            if let Some((constant, _)) = &stype {
                let _ = writeln!(
                    out,
                    "    /// Écrit la structure : `sType`, la chaîne, puis les membres."
                );
                let _ = writeln!(
                    out,
                    "    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{"
                );
                let _ = writeln!(out, "        enc.i32({constant})?;");
                if self.allowed_chains(name)?.is_empty() {
                    let _ = writeln!(out, "        enc.simple_pointer(false)?;");
                } else {
                    let _ = writeln!(out, "        chain_{}(self.p_next, enc)?;", snake(name));
                }
                let _ = writeln!(out, "        self.encode_self(enc)\n    }}\n");
                let _ = writeln!(out, "    /// Écrit les membres qui suivent `pNext`.");
                let _ = writeln!(
                    out,
                    "    pub fn encode_self(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{"
                );
            } else {
                let _ = writeln!(out, "    /// Écrit la structure, membre après membre.");
                let _ = writeln!(
                    out,
                    "    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{"
                );
            }
            let mut lines = Vec::new();
            for m in &fields {
                let place = format!("self.{}", snake(&m.name));
                lines.extend(
                    self.encode_var(m, members, &place, "self.", true)
                        .map_err(|e| format!("{name}.{} : {e}", m.name))?,
                );
            }
            body(out, &lines, "enc", "    ");
        }
        if usage.output {
            let _ = writeln!(
                out,
                "    /// Écrit la forme partielle d'une sortie : `sType`, `pNext`, poignées."
            );
            let _ = writeln!(
                out,
                "    pub fn encode_partial(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{"
            );
            let mut lines = Vec::new();
            if let Some((constant, _)) = &stype {
                lines.push(format!("enc.i32({constant})?;"));
                lines.push("enc.simple_pointer(false)?;".to_string());
            }
            for m in &fields {
                let place = format!("self.{}", snake(&m.name));
                let (_, wire) = self.wire(&m.ty)?;
                match m.dim {
                    None => lines.extend(put_partial(&wire, &place)),
                    Some(n) => {
                        if let Some(line) = put_partial(&wire, "value") {
                            lines.push(format!("enc.array_size({n})?;"));
                            lines.push(format!("for value in {place} {{ {line} }}"));
                        }
                    }
                }
            }
            body(out, &lines, "enc", "    ");

            let _ = writeln!(out, "    /// Lit la structure depuis une réponse.");
            let _ = writeln!(
                out,
                "    pub fn decode(&mut self, dec: &mut Decoder<'_>) -> Result<(), DecodeError> {{"
            );
            let mut lines = Vec::new();
            if let Some((constant, _)) = &stype {
                lines.push(format!(
                    "if dec.i32()? != {constant} {{ return Err(DecodeError::Type); }}"
                ));
                lines.push(
                    "if dec.simple_pointer()? { return Err(DecodeError::Pointer); }".to_string(),
                );
            }
            for m in &fields {
                let place = format!("self.{}", snake(&m.name));
                let (inner, wire) = self.wire(&m.ty)?;
                match m.dim {
                    None => lines.push(get(&inner, &wire, &place)),
                    Some(n) => {
                        lines.push(format!(
                            "if dec.array_size({n})? != {n} {{ return Err(DecodeError::Count); }}"
                        ));
                        if wire == Wire::Prim("u8") {
                            lines.push(format!("dec.blob(&mut {place})?;"));
                            if m.ty == "char" {
                                // Comme le pilote de référence : la chaîne finit toujours.
                                lines.push(format!(
                                    "if let Some(last) = {place}.last_mut() {{ *last = 0; }}"
                                ));
                            }
                        } else {
                            lines.push(format!(
                                "for value in &mut {place} {{ {} }}",
                                get(&inner, &wire, "*value")
                                    .replace("*value.decode", "value.decode")
                            ));
                        }
                    }
                }
            }
            body(out, &lines, "dec", "    ");
        }
        let _ = writeln!(out, "}}\n");
        Ok(())
    }

    fn emit_union(&self, name: &str, out: &mut String) -> Res<()> {
        let members = self.members(name)?;
        if self.lifetime(name)? {
            return Err(format!("{name} : union à pointeur"));
        }
        let _ = writeln!(
            out,
            "/// `{name}` : le rang du membre est son étiquette sur le fil."
        );
        let _ = writeln!(
            out,
            "#[derive(Clone, Copy, Debug, PartialEq)]\npub enum {name} {{"
        );
        for m in members {
            let _ = writeln!(
                out,
                "    /// `{}`.\n    {}({}),",
                m.name,
                camel(&m.name),
                self.field_type(m, "'_", true)?
            );
        }
        let _ = writeln!(out, "}}\n");
        let first = members
            .first()
            .ok_or_else(|| format!("{name} : union vide"))?;
        let _ = writeln!(
            out,
            "impl Default for {name} {{\n    fn default() -> Self {{\n        Self::{}(Default::default())\n    }}\n}}\n",
            camel(&first.name)
        );
        let _ = writeln!(
            out,
            "impl {name} {{\n    /// Écrit l'étiquette puis le membre."
        );
        let _ = writeln!(
            out,
            "    pub fn encode(&self, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n        match *self {{"
        );
        for (tag, m) in members.iter().enumerate() {
            let lines = self
                .encode_var(m, members, "value", "", true)
                .map_err(|e| format!("{name}.{} : {e}", m.name))?;
            let _ = writeln!(
                out,
                "            Self::{}(value) => {{\n                enc.u32({tag})?;",
                camel(&m.name)
            );
            for line in lines {
                let _ = writeln!(out, "                {line}");
            }
            let _ = writeln!(out, "            }}");
        }
        let _ = writeln!(out, "        }}\n        Ok(())\n    }}\n}}\n");
        Ok(())
    }

    fn emit_chain(&self, base: &str, out: &mut String) -> Res<()> {
        let allowed = self.allowed_chains(base)?;
        if allowed.is_empty() {
            return Ok(());
        }
        let _ = writeln!(out, "/// Écrit la chaîne `pNext` de `{base}`.");
        let _ = writeln!(
            out,
            "fn chain_{}(next: Option<&VkChain<'_>>, enc: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n    match next {{\n        None => enc.simple_pointer(false),",
            snake(base)
        );
        for chain in &allowed {
            let (constant, _) = self
                .stype(chain)?
                .ok_or_else(|| format!("chaine {chain} : sans sType"))?;
            let _ = writeln!(
                out,
                "        Some(VkChain::{chain}(s)) => {{\n            enc.simple_pointer(true)?;\n            enc.i32({constant})?;\n            chain_{}(s.p_next, enc)?;\n            s.encode_self(enc)\n        }}",
                snake(base)
            );
        }
        if allowed.len() < self.chains.len() {
            let _ = writeln!(out, "        Some(_) => Err(EncodeError::Chain),");
        }
        let _ = writeln!(out, "    }}\n}}\n");
        Ok(())
    }

    fn emit_command(&self, name: &str, out: &mut String) -> Res<()> {
        let command = self
            .reg
            .commands
            .get(name)
            .ok_or_else(|| format!("commande « {name} » inconnue du registre"))?;
        let params = &command.params;
        let constant = format!("VK_COMMAND_TYPE_{name}_EXT");
        let number = self
            .reg
            .all_values
            .get(&constant)
            .ok_or_else(|| format!("{name} : sans numéro de commande"))?;
        let _ = writeln!(
            out,
            "/// Numéro de `{name}`.\npub const {constant}: i32 = {number};\n"
        );

        // Les comptes : paramètres que la longueur d'un autre nomme.
        let is_count = |p: &Var| params.iter().any(|q| q.len.contains(&p.name));
        let mut args = String::new();
        let mut lines = vec![
            format!("enc.i32({constant})?;"),
            "enc.u32(cmd_flags)?;".to_string(),
        ];
        let mut reply_args = String::new();
        let mut reply_lines = Vec::new();
        for p in params {
            let shape = self
                .shape(p, false)
                .map_err(|e| format!("{name}, {} : {e}", p.name))?;
            let ident = snake(&p.name);
            let output = p.ptr > 0 && !p.is_const;
            if !output {
                if shape != Shape::Allocator {
                    let _ = write!(args, ", {ident}: {}", self.field_type(p, "'_", false)?);
                }
                lines.extend(
                    self.encode_var(p, params, &ident, "", false)
                        .map_err(|e| format!("{name}, {} : {e}", p.name))?,
                );
                continue;
            }
            let (inner, wire) = self.wire(&p.ty)?;
            let rust = self.rust(&p.ty, "'_")?;
            match shape {
                Shape::Single => {
                    let _ = write!(args, ", {ident}: &{rust}");
                    lines.push("enc.simple_pointer(true)?;".to_string());
                    if is_count(p) {
                        lines.push(put(&wire, &format!("*{ident}")));
                    } else {
                        // Une sortie sans poignée ni compte : rien ne part.
                        lines.push(
                            put_partial(&wire, &ident).unwrap_or(format!("let _ = {ident};")),
                        );
                    }
                    let _ = write!(reply_args, ", {ident}: &mut {rust}");
                    reply_lines.push(
                        "if !dec.simple_pointer()? { return Err(DecodeError::Pointer); }"
                            .to_string(),
                    );
                    if is_count(p) {
                        // Un compte dit par l'hôte : borné, même quand
                        // aucun tableau ne le contredit.
                        reply_lines.push(get(&inner, &wire, &format!("*{ident}")));
                        reply_lines.push(format!(
                            "if u64::from(*{ident}) > MAX_REPLY_COUNT {{ return Err(DecodeError::Count); }}"
                        ));
                        continue;
                    }
                    reply_lines.push(match wire {
                        Wire::Struct => format!("{ident}.decode(dec)?;"),
                        _ => get(&inner, &wire, &format!("*{ident}")),
                    });
                }
                Shape::Array(len) => {
                    let _ = write!(args, ", {ident}: &[{rust}]");
                    lines.extend(self.length_check(&len, params, "", &ident));
                    lines.push(format!("enc.array_size({ident}.len())?;"));
                    if let Some(line) = put_partial(&wire, "value") {
                        lines.push(format!("for value in {ident} {{ {line} }}"));
                    }
                    let _ = write!(reply_args, ", {ident}: &mut [{rust}]");
                    reply_lines.push(format!("let count = dec.array_size({ident}.len())?;"));
                    // L'hôte ne donne pas moins d'entrées qu'il n'en
                    // annonce à qui les attend : avec un compte voisin,
                    // autant que ce compte (seul qui n'a demandé que le
                    // compte, tableau vide, n'en reçoit aucune) ; sans
                    // compte voisin, autant que demandé.
                    if let Some((count, prim)) = self
                        .sibling_count(&len, params, "")
                        .filter(|(c, _)| c.starts_with('*'))
                    {
                        let wide = if prim == "u64" {
                            count
                        } else {
                            format!("u64::from({count})")
                        };
                        reply_lines.push(format!("if !{ident}.is_empty() && u64::try_from(count) != Ok({wide}) {{ return Err(DecodeError::Count); }}"));
                    } else {
                        reply_lines.push(format!(
                            "if count != {ident}.len() {{ return Err(DecodeError::Count); }}"
                        ));
                    }
                    let item = match wire {
                        Wire::Struct => "value.decode(dec)?;".to_string(),
                        _ => get(&inner, &wire, "*value"),
                    };
                    reply_lines.push(format!(
                        "for value in {ident}.iter_mut().take(count) {{ {item} }}"
                    ));
                }
                _ => return Err(format!("{name}, {} : sortie de forme inconnue", p.name)),
            }
        }

        let _ = writeln!(out, "/// Écrit `{name}`.");
        let _ = writeln!(
            out,
            "#[allow(clippy::too_many_arguments)]\npub fn {}(enc: &mut Encoder<'_>, cmd_flags: u32{args}) -> Result<(), EncodeError> {{",
            snake(name)
        );
        body(out, &lines, "enc", "");

        let ret = match command.ret.as_str() {
            "void" => None,
            ty => Some(self.wire(ty)?),
        };
        if ret.is_none() && reply_lines.is_empty() {
            return Ok(());
        }
        let (ret_type, ret_line, ret_value) = match &ret {
            None => ("()".to_string(), None, "()".to_string()),
            Some((ty, Wire::Prim(prim))) => (
                ty.clone(),
                Some(format!("let ret = dec.{prim}()?;")),
                "ret".to_string(),
            ),
            Some((ty, _)) => return Err(format!("{name} : retour {ty} non scalaire")),
        };
        let _ = writeln!(out, "/// Lit la réponse à `{name}`.");
        let _ = writeln!(
            out,
            "#[allow(clippy::too_many_arguments)]\npub fn {}_reply(dec: &mut Decoder<'_>{reply_args}) -> Result<{ret_type}, DecodeError> {{",
            snake(name)
        );
        let _ = writeln!(
            out,
            "    if dec.i32()? != {constant} {{\n        return Err(DecodeError::Type);\n    }}"
        );
        for line in ret_line.iter().chain(&reply_lines) {
            let _ = writeln!(out, "    {line}");
        }
        let _ = writeln!(out, "    Ok({ret_value})\n}}\n");
        Ok(())
    }
}

/// Écrit un corps et sa fin, au retrait `indent` ; `stream` nomme l'argument
/// à marquer comme inutilisé quand le corps est vide.
fn body(out: &mut String, lines: &[String], stream: &str, indent: &str) {
    if lines.is_empty() {
        let _ = writeln!(out, "{indent}    let _ = {stream};");
    }
    for line in lines {
        let _ = writeln!(out, "{indent}    {line}");
    }
    let _ = writeln!(out, "{indent}    Ok(())\n{indent}}}\n");
}

/// Produit le source d'`opale-vk`.
pub fn generate(reg: &Registry, list: &Whitelist, banner: &str) -> Result<String, String> {
    let mut g = Gen {
        reg,
        chains: &list.chains,
        uses: BTreeMap::new(),
        reached: BTreeSet::new(),
    };
    for name in &list.commands {
        let command = reg
            .commands
            .get(name)
            .ok_or_else(|| format!("commande « {name} » inconnue du registre"))?;
        if command.ret != "void" {
            g.reach(&command.ret, true)?;
        }
        for p in &command.params {
            match g
                .shape(p, false)
                .map_err(|e| format!("{name}, {} : {e}", p.name))?
            {
                Shape::Allocator | Shape::Str | Shape::StrArray(_) | Shape::Blob(_) => {}
                _ => g
                    .reach(&p.ty, p.ptr > 0 && !p.is_const)
                    .map_err(|e| format!("{name} : {e}"))?,
            }
        }
    }
    for chain in &list.chains {
        if !g.uses.contains_key(chain) {
            return Err(format!(
                "chaine {chain} : n'étend aucune structure atteinte"
            ));
        }
    }

    let mut out = String::new();
    let _ = writeln!(out, "{banner}");
    // Les noms des constantes sont ceux de Vulkan (`VK_FORMAT_ASTC_4x4_…`,
    // `VK_COMMAND_TYPE_vkCreateInstance_EXT`).
    let _ = writeln!(out, "#![allow(non_upper_case_globals)]\n");
    let _ = writeln!(
        out,
        "use crate::cs::{{DecodeError, Decoder, EncodeError, Encoder, MAX_REPLY_COUNT}};\n"
    );

    // Types simples.
    let mut bit_enums = BTreeSet::new();
    for name in &g.reached {
        match reg.types.get(name) {
            Some(TypeDef::Scalar(s)) if name.starts_with("Vk") => {
                let _ = writeln!(out, "/// `{name}`.\npub type {name} = {s};\n");
            }
            Some(TypeDef::Enum) if name.contains("FlagBits") => {
                let _ = writeln!(
                    out,
                    "/// `{name}` : un bit d'un masque.\npub type {name} = u32;\n"
                );
                bit_enums.insert(name.clone());
            }
            Some(TypeDef::Enum) => {
                let _ = writeln!(out, "/// `{name}`.\npub type {name} = i32;\n");
                if name == "VkStructureType" || name == "VkCommandTypeEXT" {
                    continue;
                }
                for (constant, value) in reg.enum_values.get(name).map_or(&[][..], Vec::as_slice) {
                    let _ = writeln!(
                        out,
                        "/// `{constant}`.\npub const {constant}: {name} = {value};"
                    );
                }
                let _ = writeln!(out);
            }
            Some(TypeDef::Bitmask { wide, bits }) => {
                let _ = writeln!(
                    out,
                    "/// `{name}`.\npub type {name} = {};\n",
                    if *wide { "u64" } else { "u32" }
                );
                bit_enums.extend(bits.clone());
            }
            Some(TypeDef::Handle) => {
                let _ = writeln!(
                    out,
                    "/// `{name}` : l'identifiant de l'objet, choisi par l'invité.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct {name}(pub u64);\n"
                );
            }
            _ => {}
        }
    }
    for name in &bit_enums {
        let wide = reg.types.iter().any(
            |(_, def)| matches!(def, TypeDef::Bitmask { wide: true, bits: Some(b) } if b == name),
        );
        let values = reg.enum_values.get(name).map_or(&[][..], Vec::as_slice);
        for (constant, value) in values {
            let bits = u64::from_ne_bytes(value.to_ne_bytes());
            let _ = writeln!(
                out,
                "/// `{constant}` (`{name}`).\npub const {constant}: {} = {bits:#x};",
                if wide { "u64" } else { "u32" }
            );
        }
        if !values.is_empty() {
            let _ = writeln!(out);
        }
    }

    // `sType` des structures atteintes.
    for name in g.uses.keys() {
        if matches!(reg.types.get(name), Some(TypeDef::Struct { .. }))
            && let Some((constant, value)) = g.stype(name)?
        {
            let _ = writeln!(
                out,
                "/// `sType` de `{name}`.\npub const {constant}: VkStructureType = {value};"
            );
        }
    }
    let _ = writeln!(out);

    if !list.chains.is_empty() {
        let _ = writeln!(
            out,
            "/// Un maillon d'une chaîne `pNext`.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub enum VkChain<'a> {{"
        );
        for chain in &list.chains {
            let _ = writeln!(out, "    /// `{chain}`.\n    {chain}({chain}<'a>),");
        }
        let _ = writeln!(out, "}}\n");
    }

    for (name, usage) in &g.uses {
        match reg.types.get(name) {
            Some(TypeDef::Union { .. }) => g.emit_union(name, &mut out)?,
            _ => {
                g.emit_struct(name, *usage, &mut out)?;
                if usage.input {
                    g.emit_chain(name, &mut out)?;
                }
            }
        }
    }
    let mut commands = list.commands.clone();
    commands.sort();
    for name in &commands {
        g.emit_command(name, &mut out)?;
    }
    Ok(out.trim_end().to_string() + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::parse;

    #[test]
    fn names_become_snake_case() {
        for (c, rust) in [
            ("pCreateInfo", "p_create_info"),
            ("ppEnabledLayerNames", "pp_enabled_layer_names"),
            ("pipelineCacheUUID", "pipeline_cache_uuid"),
            ("vendorID", "vendor_id"),
            ("maxImageDimension2D", "max_image_dimension2d"),
            ("vkCreateRingMESA", "vk_create_ring_mesa"),
            ("vkGetDeviceQueue2", "vk_get_device_queue2"),
            ("type", "r#type"),
            ("x", "x"),
        ] {
            assert_eq!(snake(c), rust);
        }
    }

    #[test]
    fn the_whitelist_is_read_and_its_faults_refused() {
        let list =
            parse_whitelist("# titre\ncommande vkA # pourquoi\n\nchaine VkB\ncommande vkC\n")
                .unwrap();
        assert_eq!(list.commands, ["vkA", "vkC"]);
        assert_eq!(list.chains, ["VkB"]);
        assert!(parse_whitelist("commande vkA\ncommande vkA\n").is_err());
        assert!(parse_whitelist("vkA\n").is_err());
        assert!(parse_whitelist("commande\n").is_err());
        assert!(parse_whitelist("ordre vkA\n").is_err());
    }

    fn registry(types: &str, command: &str) -> Registry {
        let text = format!(
            "<registry><types><type name=\"uint32_t\"/><type name=\"void\"/>\
             <type category=\"handle\"><type>VK_DEFINE_HANDLE</type>(<name>VkDevice</name>)</type>{types}</types>\
             <enums name=\"VkCommandTypeEXT\" type=\"enum\"><enum value=\"7\" name=\"VK_COMMAND_TYPE_vkX_EXT\"/></enums>\
             <commands><command><proto><type>void</type> <name>vkX</name></proto>{command}</command></commands></registry>"
        );
        let mut r = Registry::default();
        r.load(&parse(&text).unwrap(), true).unwrap();
        r
    }

    fn list() -> Whitelist {
        Whitelist {
            commands: vec!["vkX".to_string()],
            chains: Vec::new(),
        }
    }

    #[test]
    fn a_command_is_written_with_its_number_and_its_parameters_in_order() {
        let r = registry(
            "",
            "<param><type>VkDevice</type> <name>device</name></param><param><type>uint32_t</type> <name>firstThing</name></param>",
        );
        let source = generate(&r, &list(), "// b").unwrap();
        assert!(source.contains("pub const VK_COMMAND_TYPE_vkX_EXT: i32 = 7;"));
        let at = |needle: &str| {
            source
                .find(needle)
                .unwrap_or_else(|| panic!("{needle} absent"))
        };
        assert!(at("enc.i32(VK_COMMAND_TYPE_vkX_EXT)?;") < at("enc.u32(cmd_flags)?;"));
        assert!(at("enc.u32(cmd_flags)?;") < at("enc.u64(device.0)?;"));
        assert!(at("enc.u64(device.0)?;") < at("enc.u32(first_thing)?;"));
        // Ni retour ni sortie : pas de fonction de réponse.
        assert!(!source.contains("vk_x_reply"));
    }

    #[test]
    fn what_the_generator_does_not_know_is_an_error_not_a_guess() {
        // Pointeur de pointeur qui n'est pas un tableau de chaînes.
        let r = registry(
            "",
            "<param len=\"n\">const <type>uint32_t</type>* const* <name>pp</name></param>",
        );
        assert!(generate(&r, &list(), "").unwrap_err().contains("forme"));
        // Champ de bits dans une structure atteinte.
        let r = registry(
            "<type category=\"struct\" name=\"S\"><member><type>uint32_t</type> <name>a</name>:8</member></type>",
            "<param>const <type>S</type>* <name>pS</name></param>",
        );
        assert!(
            generate(&r, &list(), "")
                .unwrap_err()
                .contains("champ de bits")
        );
        // Structure de sortie qui porte un pointeur.
        let r = registry(
            "<type category=\"struct\" name=\"S\"><member len=\"n\">const <type>uint32_t</type>* <name>p</name></member></type>",
            "<param><type>S</type>* <name>pS</name></param>",
        );
        assert!(generate(&r, &list(), "").unwrap_err().contains("sortie"));
        // Commande absente du registre, chaîne qui n'étend rien.
        let r = registry("", "");
        let unknown = Whitelist {
            commands: vec!["vkY".to_string()],
            chains: Vec::new(),
        };
        assert!(generate(&r, &unknown, "").unwrap_err().contains("inconnue"));
        let chained = Whitelist {
            commands: vec!["vkX".to_string()],
            chains: vec!["VkNope".to_string()],
        };
        assert!(generate(&r, &chained, "").is_err());
    }
}
