//! Le registre : ce que les trois XML disent des types, des énumérés et des
//! commandes, réduit à ce dont l'encodage a besoin.

use crate::xml::Element;
use std::collections::BTreeMap;

/// Une variable C : membre de structure ou paramètre de commande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Var {
    /// Nom C (`pCreateInfo`).
    pub name: String,
    /// Nom du type C, sans `const` ni `*`.
    pub ty: String,
    /// Niveaux de pointeur.
    pub ptr: usize,
    /// Le pointé est `const` (donc une entrée).
    pub is_const: bool,
    /// Taille d'un tableau de taille fixe, résolue.
    pub dim: Option<u64>,
    /// Attribut `altlen`, sinon `len`, coupé aux virgules.
    pub len: Vec<String>,
    /// Premier terme de l'attribut `optional`.
    pub optional: bool,
    /// Attribut `values` (le `sType` d'une structure).
    pub values: Option<String>,
    /// Raison pour laquelle cette variable ne s'encode pas, s'il y en a une.
    pub refused: Option<String>,
}

/// Ce qu'est un type nommé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeDef {
    /// Un autre nom du même type.
    Alias(String),
    /// Scalaire : le type Rust qui le porte.
    Scalar(&'static str),
    /// Énuméré (`int32_t` sur le fil).
    Enum,
    /// Masque de bits ; `bits` nomme l'énuméré de ses bits.
    Bitmask {
        /// Sur 64 bits (`VkFlags64`).
        wide: bool,
        /// Énuméré des bits, s'il existe.
        bits: Option<String>,
    },
    /// Poignée d'objet (`uint64_t` sur le fil).
    Handle,
    /// Structure.
    Struct {
        /// Membres, dans l'ordre.
        members: Vec<Var>,
        /// Structures que celle-ci peut étendre par `pNext`.
        extends: Vec<String>,
    },
    /// Union.
    Union {
        /// Membres, dans l'ordre (le rang est l'étiquette sur le fil).
        members: Vec<Var>,
    },
    /// Connu du registre, non sérialisable (pointeur de fonction…).
    Other,
}

/// Une commande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Type de retour C.
    pub ret: String,
    /// Paramètres, dans l'ordre.
    pub params: Vec<Var>,
}

/// Les trois XML fondus.
#[derive(Debug, Default)]
pub struct Registry {
    /// Types par nom.
    pub types: BTreeMap<String, TypeDef>,
    /// Valeurs à écrire, par énuméré : cœur 1.0 et 1.1, et extensions de Venus.
    pub enum_values: BTreeMap<String, Vec<(String, i64)>>,
    /// Toute valeur d'énuméré connue, par nom (pour retrouver un `sType`).
    pub all_values: BTreeMap<String, i64>,
    /// Constantes de l'API (tailles de tableaux).
    pub constants: BTreeMap<String, u64>,
    /// Commandes par nom.
    pub commands: BTreeMap<String, Command>,
}

fn for_vulkan(e: &Element) -> bool {
    e.attr("api")
        .is_none_or(|a| a.split(',').any(|x| x == "vulkan"))
}

fn scalar(name: &str) -> Option<&'static str> {
    Some(match name {
        "char" | "uint8_t" => "u8",
        "uint16_t" => "u16",
        "uint32_t" => "u32",
        "uint64_t" | "size_t" => "u64",
        "int32_t" | "int" => "i32",
        "int64_t" => "i64",
        "float" => "f32",
        "double" => "f64",
        _ => return None,
    })
}

fn parse_int(text: &str) -> Option<i64> {
    let t = text.trim();
    if let Some(hex) = t.strip_prefix("0x") {
        return i64::from_str_radix(hex, 16).ok();
    }
    t.parse().ok()
}

impl Registry {
    /// Ajoute un document. `emit_all` : toutes ses valeurs d'énumérés sont à
    /// écrire (les XML de Venus) ; sinon seulement le cœur 1.0 et 1.1.
    pub fn load(&mut self, root: &Element, emit_all: bool) -> Result<(), String> {
        if root.name != "registry" {
            return Err(format!("racine <{}> au lieu de <registry>", root.name));
        }
        // Les constantes d'abord : les tailles de tableaux en dépendent.
        for enums in root.named("enums") {
            self.load_enums(enums)?;
        }
        for types in root.named("types") {
            for ty in types.named("type").filter(|t| for_vulkan(t)) {
                self.load_type(ty)?;
            }
        }
        for commands in root.named("commands") {
            for command in commands.named("command").filter(|c| for_vulkan(c)) {
                self.load_command(command)?;
            }
        }
        for feature in root.named("feature").filter(|f| for_vulkan(f)) {
            let emit = emit_all || matches!(feature.attr("number"), Some("1.0" | "1.1"));
            self.load_requires(feature, None, emit)?;
        }
        for extensions in root.named("extensions") {
            for extension in extensions.named("extension") {
                let number = extension.attr("number").and_then(parse_int);
                self.load_requires(extension, number, emit_all)?;
            }
        }
        Ok(())
    }

    fn load_enums(&mut self, enums: &Element) -> Result<(), String> {
        let Some(owner) = enums.attr("name") else {
            return Ok(());
        };
        if owner == "API Constants" {
            for e in enums.named("enum") {
                if let (Some(name), Some(value)) = (e.attr("name"), e.attr("value"))
                    && let Ok(v) = value.trim().parse::<u64>()
                {
                    self.constants.insert(name.to_string(), v);
                }
            }
            return Ok(());
        }
        let list = self.enum_values.entry(owner.to_string()).or_default();
        for e in enums.named("enum").filter(|e| for_vulkan(e)) {
            let Some(name) = e.attr("name") else { continue };
            if e.attr("alias").is_some() {
                continue;
            }
            let value =
                enum_value(e, None)?.ok_or_else(|| format!("énuméré « {name} » sans valeur"))?;
            list.push((name.to_string(), value));
            self.all_values.insert(name.to_string(), value);
        }
        Ok(())
    }

    fn load_requires(
        &mut self,
        block: &Element,
        number: Option<i64>,
        emit: bool,
    ) -> Result<(), String> {
        for require in block.named("require") {
            for e in require.named("enum").filter(|e| for_vulkan(e)) {
                let (Some(name), Some(owner)) = (e.attr("name"), e.attr("extends")) else {
                    continue;
                };
                if e.attr("alias").is_some() {
                    continue;
                }
                let value = enum_value(e, number)?
                    .ok_or_else(|| format!("énuméré « {name} » sans valeur"))?;
                if let Some(previous) = self.all_values.insert(name.to_string(), value)
                    && previous != value
                {
                    return Err(format!(
                        "énuméré « {name} » défini deux fois, {previous} puis {value}"
                    ));
                }
                if emit {
                    let list = self.enum_values.entry(owner.to_string()).or_default();
                    if !list.iter().any(|(n, _)| n == name) {
                        list.push((name.to_string(), value));
                    }
                }
            }
        }
        Ok(())
    }

    fn load_type(&mut self, ty: &Element) -> Result<(), String> {
        let name = match ty.attr("name") {
            Some(n) => n.to_string(),
            None => match ty.first("name") {
                Some(n) => n.text(),
                None => return Ok(()),
            },
        };
        if let Some(alias) = ty.attr("alias") {
            self.types.insert(name, TypeDef::Alias(alias.to_string()));
            return Ok(());
        }
        let def = match ty.attr("category") {
            Some("basetype") => match ty.first("type").and_then(|t| scalar(&t.text())) {
                Some(s) => TypeDef::Scalar(s),
                None => TypeDef::Other,
            },
            Some("bitmask") => TypeDef::Bitmask {
                wide: ty.first("type").is_some_and(|t| t.text() == "VkFlags64"),
                bits: ty
                    .attr("requires")
                    .or(ty.attr("bitvalues"))
                    .map(str::to_string),
            },
            Some("handle") => TypeDef::Handle,
            Some("enum") => TypeDef::Enum,
            Some("struct") => TypeDef::Struct {
                members: self.vars(ty, "member")?,
                extends: ty
                    .attr("structextends")
                    .map(|s| s.split(',').map(str::to_string).collect())
                    .unwrap_or_default(),
            },
            Some("union") => TypeDef::Union {
                members: self.vars(ty, "member")?,
            },
            Some(_) => TypeDef::Other,
            None => match scalar(&name) {
                Some(s) => TypeDef::Scalar(s),
                None => TypeDef::Other,
            },
        };
        self.types.insert(name, def);
        Ok(())
    }

    fn load_command(&mut self, command: &Element) -> Result<(), String> {
        if let (Some(name), Some(alias)) = (command.attr("name"), command.attr("alias")) {
            if let Some(target) = self.commands.get(alias).cloned() {
                self.commands.insert(name.to_string(), target);
            }
            return Ok(());
        }
        let Some(proto) = command.first("proto") else {
            return Ok(());
        };
        let name = proto
            .first("name")
            .map(Element::text)
            .ok_or("commande sans nom")?;
        let ret = proto
            .first("type")
            .map(Element::text)
            .ok_or_else(|| format!("{name} : sans type de retour"))?;
        let params = self.vars(command, "param")?;
        self.commands.insert(name, Command { ret, params });
        Ok(())
    }

    fn vars(&self, parent: &Element, tag: &str) -> Result<Vec<Var>, String> {
        let mut out = Vec::new();
        for e in parent.named(tag).filter(|e| for_vulkan(e)) {
            let name = e
                .first("name")
                .map(Element::text)
                .ok_or_else(|| format!("<{tag}> sans nom"))?;
            let ty = e
                .first("type")
                .map(Element::text)
                .ok_or_else(|| format!("{name} : sans type"))?;
            let text = e.text();
            // Une forme que l'encodage ne sait pas porter n'arrête rien ici :
            // elle n'est refusée que si la liste blanche l'atteint.
            let mut refused = None;
            let mut dim = None;
            if let Some((_, after)) = text.split_once('[') {
                let inner = after.split_once(']').map_or("", |(inner, _)| inner.trim());
                if after.contains('[') {
                    refused = Some("tableau à deux dimensions".to_string());
                }
                match inner
                    .parse::<u64>()
                    .ok()
                    .or(self.constants.get(inner).copied())
                {
                    Some(n) => dim = Some(n),
                    None => refused = Some(format!("taille de tableau « {inner} » inconnue")),
                }
            }
            if text.contains(':') {
                refused = Some("champ de bits".to_string());
            }
            let len = e
                .attr("altlen")
                .or(e.attr("len"))
                .map(|l| l.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_default();
            out.push(Var {
                name,
                ty,
                ptr: text.matches('*').count(),
                is_const: text.trim_start().starts_with("const"),
                dim,
                len,
                optional: e
                    .attr("optional")
                    .is_some_and(|o| o.split(',').next() == Some("true")),
                values: e.attr("values").map(str::to_string),
                refused,
            });
        }
        Ok(out)
    }

    /// Suit les alias jusqu'au type défini.
    pub fn resolve<'a>(&'a self, name: &'a str) -> Result<(&'a str, &'a TypeDef), String> {
        let mut current = name;
        for _ in 0..8 {
            match self.types.get(current) {
                Some(TypeDef::Alias(target)) => current = target,
                Some(def) => return Ok((current, def)),
                None => return Err(format!("type « {current} » inconnu du registre")),
            }
        }
        Err(format!("alias sans fin depuis « {name} »"))
    }
}

/// Valeur d'un `<enum>` : `value`, `bitpos`, ou `offset` d'extension.
fn enum_value(e: &Element, extension: Option<i64>) -> Result<Option<i64>, String> {
    if let Some(value) = e.attr("value") {
        return parse_int(value)
            .map(Some)
            .ok_or_else(|| format!("valeur « {value} » illisible"));
    }
    if let Some(bit) = e.attr("bitpos") {
        let bit: u32 = bit
            .parse()
            .map_err(|_| format!("bitpos « {bit} » illisible"))?;
        if bit > 63 {
            return Err(format!("bitpos {bit} hors de 64 bits"));
        }
        return Ok(Some(i64::from_ne_bytes((1u64 << bit).to_ne_bytes())));
    }
    if let Some(offset) = e.attr("offset") {
        let offset = parse_int(offset).ok_or("offset illisible")?;
        let number = e
            .attr("extnumber")
            .and_then(parse_int)
            .or(extension)
            .ok_or("offset sans numéro d'extension")?;
        // Règle du registre : 1 000 000 000 + (numéro − 1) × 1 000 + offset.
        let value = 1_000_000_000 + (number - 1) * 1_000 + offset;
        return Ok(Some(if e.attr("dir") == Some("-") {
            -value
        } else {
            value
        }));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::parse;

    fn registry(text: &str) -> Registry {
        let mut r = Registry::default();
        r.load(&parse(text).unwrap(), false).unwrap();
        r
    }

    #[test]
    fn reads_members_with_pointers_arrays_and_lengths() {
        let r = registry(
            r#"<registry>
            <enums name="API Constants"><enum type="uint32_t" value="16" name="VK_UUID_SIZE"/></enums>
            <types>
              <type name="uint8_t"/><type name="char"/><type name="uint32_t"/>
              <type category="struct" name="S" structextends="A,B">
                <member values="VK_STRUCTURE_TYPE_S"><type>VkStructureType</type> <name>sType</name></member>
                <member optional="true">const <type>void</type>* <name>pNext</name></member>
                <member len="n,null-terminated">const <type>char</type>* const* <name>pp</name></member>
                <member><type>uint8_t</type> <name>id</name>[<enum>VK_UUID_SIZE</enum>]</member>
                <member len="latexmath:[x]" altlen="n / 4">const <type>uint32_t</type>* <name>pCode</name></member>
              </type>
            </types></registry>"#,
        );
        let TypeDef::Struct { members, extends } = &r.types["S"] else {
            panic!()
        };
        assert_eq!(extends, &["A", "B"]);
        assert_eq!(members[0].values.as_deref(), Some("VK_STRUCTURE_TYPE_S"));
        assert!(members[1].optional && members[1].ptr == 1 && members[1].is_const);
        assert_eq!(members[2].ptr, 2);
        assert_eq!(members[2].len, ["n", "null-terminated"]);
        assert_eq!(members[3].dim, Some(16));
        assert_eq!(members[4].len, ["n / 4"]);
    }

    #[test]
    fn computes_extension_enum_values() {
        let r = registry(
            r#"<registry>
            <enums name="VkResult" type="enum"><enum value="-3" name="VK_ERROR_X"/><enum name="VK_OLD" alias="VK_ERROR_X"/></enums>
            <enums name="VkBits" type="bitmask"><enum bitpos="4" name="VK_B"/></enums>
            <feature api="vulkan" name="VK_VERSION_1_1" number="1.1"><require>
              <enum extends="VkResult" extnumber="70" offset="0" dir="-" name="VK_ERROR_POOL"/>
            </require></feature>
            <extensions><extension name="e" number="385"><require>
              <enum extends="VkStructureType" offset="2" name="VK_ST_E"/>
            </require></extension></extensions></registry>"#,
        );
        assert_eq!(r.all_values["VK_ERROR_X"], -3);
        assert_eq!(r.all_values["VK_B"], 16);
        assert_eq!(r.all_values["VK_ERROR_POOL"], -1_000_069_000);
        assert_eq!(r.all_values["VK_ST_E"], 1_000_384_002);
        // Le cœur 1.1 s'écrit, l'extension non (hors XML de Venus).
        assert!(
            r.enum_values["VkResult"]
                .iter()
                .any(|(n, _)| n == "VK_ERROR_POOL")
        );
        assert!(!r.enum_values.contains_key("VkStructureType"));
        assert!(!r.all_values.contains_key("VK_OLD"));
    }

    #[test]
    fn skips_what_is_not_for_vulkan_and_marks_what_cannot_be_encoded() {
        let r = registry(
            r#"<registry><types>
              <type category="struct" name="S">
                <member api="vulkansc"><type>uint32_t</type> <name>a</name></member>
                <member><type>uint32_t</type> <name>b</name></member>
              </type></types></registry>"#,
        );
        let TypeDef::Struct { members, .. } = &r.types["S"] else {
            panic!()
        };
        assert_eq!(members.len(), 1);
        let bad = registry(
            "<registry><types><type category=\"struct\" name=\"S\"><member><type>uint32_t</type> <name>a</name>:8</member><member><type>uint32_t</type> <name>m</name>[3][4]</member></type></types></registry>",
        );
        let TypeDef::Struct { members, .. } = &bad.types["S"] else {
            panic!()
        };
        assert!(members.iter().all(|m| m.refused.is_some()));
    }
}
