use roxmltree::{Document, Node};

use crate::error::{LevelError, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct PlistEntry {
    pub key: String,
    pub value: PlistValue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlistValue {
    Scalar { tag: String, text: String },
    Dict(Vec<PlistEntry>),
    Array(Vec<PlistValue>),
    Empty { tag: String },
}

impl PlistValue {
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Scalar { text, .. } => Some(text),
            _ => None,
        }
    }

    pub fn as_dict(&self) -> Option<&[PlistEntry]> {
        match self {
            Self::Dict(entries) => Some(entries),
            _ => None,
        }
    }
}

pub fn entries_get<'a>(entries: &'a [PlistEntry], key: &str) -> Option<&'a PlistValue> {
    entries
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| &entry.value)
}

pub fn parse_plist(xml: &str) -> Result<Vec<PlistEntry>> {
    let doc = Document::parse(xml)?;
    let root = doc.root_element();
    let dict = if matches!(root.tag_name().name(), "plist") {
        root.children()
            .find(|node| node.is_element() && matches!(node.tag_name().name(), "dict" | "d"))
            .ok_or(LevelError::RootNotDictionary)?
    } else if matches!(root.tag_name().name(), "dict" | "d") {
        root
    } else {
        return Err(LevelError::RootNotDictionary);
    };

    parse_dict(dict)
}

fn element_children<'a>(node: Node<'a, 'a>) -> Vec<Node<'a, 'a>> {
    node.children().filter(|child| child.is_element()).collect()
}

fn parse_dict(node: Node<'_, '_>) -> Result<Vec<PlistEntry>> {
    let children = element_children(node);
    let mut entries = Vec::new();
    let mut index = 0;
    while index < children.len() {
        let key_node = children[index];
        if !matches!(key_node.tag_name().name(), "k" | "key") {
            index += 1;
            continue;
        }
        let key = key_node.text().unwrap_or_default().to_owned();
        let Some(value_node) = children.get(index + 1).copied() else {
            entries.push(PlistEntry {
                key,
                value: PlistValue::Empty {
                    tag: "missing".into(),
                },
            });
            break;
        };
        entries.push(PlistEntry {
            key,
            value: parse_value(value_node)?,
        });
        index += 2;
    }
    Ok(entries)
}

fn parse_array(node: Node<'_, '_>) -> Result<Vec<PlistValue>> {
    element_children(node)
        .into_iter()
        .map(parse_value)
        .collect()
}

fn parse_value(node: Node<'_, '_>) -> Result<PlistValue> {
    let tag = node.tag_name().name();
    match tag {
        "dict" | "d" => Ok(PlistValue::Dict(parse_dict(node)?)),
        "array" | "a" => Ok(PlistValue::Array(parse_array(node)?)),
        "true" | "false" | "t" | "f" if !node.has_children() => Ok(PlistValue::Empty {
            tag: tag.to_owned(),
        }),
        _ if !element_children(node).is_empty() => Ok(PlistValue::Scalar {
            tag: tag.to_owned(),
            text: node.text().unwrap_or_default().to_owned(),
        }),
        _ => Ok(PlistValue::Scalar {
            tag: tag.to_owned(),
            text: node.text().unwrap_or_default().to_owned(),
        }),
    }
}

pub fn normalize_gd_xml(mut xml: String) -> String {
    // GMD-API replaces NULs with spaces because some historical tools emitted them.
    if xml.contains('\0') {
        xml = xml.replace('\0', " ");
    }

    // Some exported GMDs mix `<dict>` with shortened `<d>` tags or close shortened
    // dictionaries with `</dict>`. Normalize only dictionary tag spellings before strict XML
    // parsing so those files remain readable without changing their stored key/value data.
    xml = xml.replace("<dict>", "<d>").replace("</dict>", "</d>");
    let open_dicts = xml.matches("<d>").count();
    let close_dicts = xml.matches("</d>").count();
    if open_dicts > close_dicts {
        let missing = "</d>".repeat(open_dicts - close_dicts);
        if let Some(end) = xml.rfind("</plist>") {
            xml.insert_str(end, &missing);
        } else {
            xml.push_str(&missing);
        }
    }

    if !xml.trim_start().starts_with("<?xml") && xml.trim_start().starts_with("<plist") {
        format!("<?xml version=\"1.0\"?>{xml}")
    } else {
        xml
    }
}

pub fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn write_gd_plist(entries: &[PlistEntry]) -> String {
    let mut out = String::from("<?xml version=\"1.0\"?><plist version=\"1.0\" gjver=\"2.0\"><d>");
    write_entries(entries, &mut out);
    out.push_str("</d></plist>");
    out
}

fn write_entries(entries: &[PlistEntry], out: &mut String) {
    for entry in entries {
        out.push_str("<k>");
        out.push_str(&xml_escape(&entry.key));
        out.push_str("</k>");
        write_value(&entry.value, out);
    }
}

fn write_value(value: &PlistValue, out: &mut String) {
    match value {
        PlistValue::Scalar { tag, text } => {
            out.push('<');
            out.push_str(tag);
            out.push('>');
            out.push_str(&xml_escape(text));
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
        PlistValue::Dict(entries) => {
            out.push_str("<d>");
            write_entries(entries, out);
            out.push_str("</d>");
        }
        PlistValue::Array(values) => {
            out.push_str("<array>");
            for value in values {
                write_value(value, out);
            }
            out.push_str("</array>");
        }
        PlistValue::Empty { tag } if tag == "t" || tag == "true" => out.push_str("<t />"),
        PlistValue::Empty { tag } if tag == "f" || tag == "false" => out.push_str("<f />"),
        PlistValue::Empty { tag } => {
            out.push('<');
            out.push_str(tag);
            out.push_str(" />");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gd_short_tags() {
        let xml = r#"<?xml version="1.0"?><plist version="1.0" gjver="2.0"><d><k>k2</k><s>Test</s><k>k13</k><t /><k>k4</k><s>abc</s></d></plist>"#;
        let entries = parse_plist(xml).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(
            entries_get(&entries, "k2").and_then(PlistValue::text),
            Some("Test")
        );
    }

    #[test]
    fn tolerates_mixed_dictionary_tag_spellings() {
        let xml = r#"<?xml version="1.0"?><plist><dict><k>a</k><i>1</i><k>b</k><d><k>c</k><s>x</s></dict></plist>"#;
        let normalized = normalize_gd_xml(xml.to_owned());
        let entries = parse_plist(&normalized).unwrap();
        assert_eq!(
            entries_get(&entries, "a").and_then(PlistValue::text),
            Some("1")
        );
    }

    #[test]
    fn preserves_numeric_lexical_text() {
        let xml = r#"<plist><dict><key>kA8</key><real>1.5000000001</real></dict></plist>"#;
        let entries = parse_plist(xml).unwrap();
        assert_eq!(
            entries_get(&entries, "kA8").and_then(PlistValue::text),
            Some("1.5000000001")
        );
    }
}
