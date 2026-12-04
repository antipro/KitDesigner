use crate::ast::{GxmlDocument, GxmlNode};
use quick_xml::escape::{escape, partial_escape};
use std::fmt::Write as _;

/// Serialize a [`GxmlDocument`] into formatted, indented GXML XML.
pub fn serialize_gxml(doc: &GxmlDocument) -> String {
    let mut out = String::new();
    if doc.has_wrapper {
        let _ = write!(out, "<Gxml version=\"{}\"", escape(&doc.version));
        if let Some(controller) = &doc.controller {
            let _ = write!(out, " controller=\"{}\"", escape(controller));
        }
        if !doc.stylesheets.is_empty() {
            let joined = doc.stylesheets.join(", ");
            let _ = write!(out, " stylesheets=\"{}\"", escape(&joined));
        }
        out.push_str(">\n");
        write_node(&doc.root, 1, &mut out);
        out.push_str("</Gxml>\n");
    } else {
        write_node(&doc.root, 0, &mut out);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

/// Serialize a single [`GxmlNode`] subtree into formatted XML (useful for clipboard/snippets).
pub fn serialize_node(node: &GxmlNode) -> String {
    let mut out = String::new();
    write_node(node, 0, &mut out);
    out
}

fn write_node(node: &GxmlNode, depth: usize, out: &mut String) {
    push_indent(depth, out);
    out.push('<');
    out.push_str(&node.tag);
    for attr in &node.attrs {
        let _ = write!(out, " {}=\"{}\"", attr.key, escape(&attr.value));
    }

    let text = node.text.as_deref().filter(|t| !t.is_empty());
    match (node.children.is_empty(), text) {
        (true, None) => {
            out.push_str(" />\n");
        }
        (true, Some(text)) if !text.contains('\n') && text.len() <= 80 => {
            let _ = writeln!(out, ">{}</{}>", partial_escape(text), node.tag);
        }
        (true, Some(text)) => {
            out.push_str(">\n");
            if text.contains('<') || text.contains('&') || text.contains('\n') {
                push_indent(depth + 1, out);
                let _ = writeln!(out, "<![CDATA[{text}]]>");
            } else {
                push_indent(depth + 1, out);
                out.push_str(text);
                out.push('\n');
            }
            push_indent(depth, out);
            let _ = writeln!(out, "</{}>", node.tag);
        }
        (false, maybe_text) => {
            out.push_str(">\n");
            if let Some(text) = maybe_text {
                push_indent(depth + 1, out);
                let _ = writeln!(out, "{}", partial_escape(text));
            }
            for child in &node.children {
                write_node(child, depth + 1, out);
            }
            push_indent(depth, out);
            let _ = writeln!(out, "</{}>", node.tag);
        }
    }
}

fn push_indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}
