//! Lecteur XML minimal : juste ce que demandent les registres de Vulkan et de
//! Venus (éléments, attributs, texte, commentaires, cinq entités). Aucune
//! dépendance. Les fichiers lus sont ceux du dépôt (`tiers/venus/`), épinglés
//! et relus : un XML mal formé arrête le générateur avec un message.

/// Un élément et ce qu'il contient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Nom de la balise.
    pub name: String,
    /// Attributs, dans l'ordre du fichier.
    pub attrs: Vec<(String, String)>,
    /// Contenu, dans l'ordre du fichier.
    pub children: Vec<Node>,
}

/// Un morceau de contenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// Un élément fils.
    Element(Element),
    /// Du texte, entités résolues.
    Text(String),
}

impl Element {
    /// Valeur d'un attribut.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// Éléments fils, dans l'ordre.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// Éléments fils d'un nom donné.
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.elements().filter(move |e| e.name == name)
    }

    /// Premier fils d'un nom donné.
    pub fn first(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name)
    }

    /// Tout le texte de l'élément et de ses descendants, à la suite.
    pub fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    fn collect_text(&self, out: &mut String) {
        for child in &self.children {
            match child {
                Node::Text(t) => out.push_str(t),
                // Le commentaire d'un membre n'est pas du C.
                Node::Element(e) if e.name == "comment" => {}
                Node::Element(e) => e.collect_text(out),
            }
        }
    }
}

struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    fn skip_until(&mut self, end: &str) -> Result<(), String> {
        match self.rest.find(end) {
            Some(i) => {
                self.rest = self.rest.get(i + end.len()..).unwrap_or("");
                Ok(())
            }
            None => Err(format!("« {end} » attendu avant la fin du fichier")),
        }
    }

    fn take_name(&mut self) -> &'a str {
        let end = self
            .rest
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/' || c == '=')
            .unwrap_or(self.rest.len());
        let (name, rest) = self.rest.split_at(end);
        self.rest = rest;
        name
    }

    fn element(&mut self) -> Result<Element, String> {
        // `self.rest` commence juste après « < ».
        let name = self.take_name().to_string();
        if name.is_empty() {
            return Err("balise sans nom".to_string());
        }
        let mut attrs = Vec::new();
        loop {
            self.rest = self.rest.trim_start();
            if let Some(rest) = self.rest.strip_prefix("/>") {
                self.rest = rest;
                return Ok(Element {
                    name,
                    attrs,
                    children: Vec::new(),
                });
            }
            if let Some(rest) = self.rest.strip_prefix('>') {
                self.rest = rest;
                break;
            }
            let key = self.take_name().to_string();
            self.rest = self.rest.trim_start();
            let rest = self
                .rest
                .strip_prefix('=')
                .ok_or_else(|| format!("attribut « {key} » sans valeur dans <{name}>"))?
                .trim_start();
            let quote = rest
                .chars()
                .next()
                .filter(|c| *c == '"' || *c == '\'')
                .ok_or_else(|| format!("valeur de « {key} » sans guillemet dans <{name}>"))?;
            let rest = rest.get(1..).unwrap_or("");
            let end = rest
                .find(quote)
                .ok_or_else(|| format!("valeur de « {key} » non fermée dans <{name}>"))?;
            let (value, rest) = rest.split_at(end);
            attrs.push((key, unescape(value)?));
            self.rest = rest.get(1..).unwrap_or("");
        }
        let mut children = Vec::new();
        loop {
            let lt = self
                .rest
                .find('<')
                .ok_or_else(|| format!("<{name}> non fermé"))?;
            let (text, rest) = self.rest.split_at(lt);
            if !text.is_empty() {
                children.push(Node::Text(unescape(text)?));
            }
            self.rest = rest;
            if self.rest.starts_with("<!--") {
                self.skip_until("-->")?;
            } else if let Some(rest) = self.rest.strip_prefix("</") {
                self.rest = rest;
                let closing = self.take_name();
                if closing != name {
                    return Err(format!("</{closing}> ferme <{name}>"));
                }
                self.skip_until(">")?;
                return Ok(Element {
                    name,
                    attrs,
                    children,
                });
            } else {
                self.rest = self.rest.get(1..).unwrap_or("");
                children.push(Node::Element(self.element()?));
            }
        }
    }
}

fn unescape(text: &str) -> Result<String, String> {
    if !text.contains('&') {
        return Ok(text.to_string());
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        let (before, after) = rest.split_at(i);
        out.push_str(before);
        let end = after
            .find(';')
            .ok_or_else(|| "entité non fermée".to_string())?;
        let (entity, tail) = after.split_at(end);
        out.push(match entity {
            "&lt" => '<',
            "&gt" => '>',
            "&amp" => '&',
            "&quot" => '"',
            "&apos" => '\'',
            other => return Err(format!("entité inconnue « {other}; »")),
        });
        rest = tail.get(1..).unwrap_or("");
    }
    out.push_str(rest);
    Ok(out)
}

/// Lit un document et rend son élément racine.
pub fn parse(text: &str) -> Result<Element, String> {
    let mut reader = Reader { rest: text };
    loop {
        reader.rest = reader.rest.trim_start();
        if reader.rest.starts_with("<?") {
            reader.skip_until("?>")?;
        } else if reader.rest.starts_with("<!--") {
            reader.skip_until("-->")?;
        } else if let Some(rest) = reader.rest.strip_prefix('<') {
            reader.rest = rest;
            return reader.element();
        } else {
            return Err("aucun élément racine".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_elements_attributes_text_and_entities() {
        let root = parse(
            "<?xml version='1.0'?>\n<!-- c -->\n<a k=\"v&amp;w\" l='x'>t&lt;<b/><!-- no --><c>u</c>z</a>",
        )
        .unwrap();
        assert_eq!(root.name, "a");
        assert_eq!(root.attr("k"), Some("v&w"));
        assert_eq!(root.attr("l"), Some("x"));
        assert_eq!(root.text(), "t<uz");
        assert_eq!(root.elements().count(), 2);
        assert_eq!(root.first("c").unwrap().text(), "u");
    }

    #[test]
    fn member_comments_are_not_text() {
        let root = parse("<m><type>T</type> <name>n</name><comment>bla</comment></m>").unwrap();
        assert_eq!(root.text(), "T n");
    }

    #[test]
    fn refuses_malformed_documents() {
        assert!(parse("<a><b></a>").is_err());
        assert!(parse("<a k=v/>").is_err());
        assert!(parse("<a>&nope;</a>").is_err());
        assert!(parse("<a>").is_err());
        assert!(parse("texte").is_err());
    }
}
