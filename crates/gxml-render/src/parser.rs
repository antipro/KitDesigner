use crate::ast::{GxmlAttr, GxmlDocument, GxmlNode};
use crate::error::{GxmlError, SourceSpan};
use quick_xml::{Reader, XmlVersion};
use quick_xml::events::{BytesStart, Event};

/// Parse a GXML XML document string into a [`GxmlDocument`].
pub fn parse_gxml(xml: &str) -> Result<GxmlDocument, GxmlError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut stack: Vec<(String, GxmlNode, String, SourceSpan)> = Vec::new();
    let mut top_nodes: Vec<GxmlNode> = Vec::new();

    loop {
        let offset = reader.buffer_position() as usize;
        let xml_version = XmlVersion::Implicit1_0;
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                let span = span_at(xml, offset);
                let tag = start.name().as_ref().to_owned();
                let node = build_node(&tag, &start, xml_version, Some(span))?;
                stack.push((tag, node, String::new(), span));
            }
            Ok(Event::Empty(start)) => {
                let span = span_at(xml, offset);
                let tag = start.name().as_ref().to_owned();
                let node = build_node(&tag, &start, xml_version, Some(span))?;
                attach_completed(node, &mut stack, &mut top_nodes, span)?;
            }
            Ok(Event::End(end)) => {
                let span = span_at(xml, offset);
                let end_tag = end.name().as_ref().to_owned();
                let Some((open_tag, mut node, text_buf, open_span)) = stack.pop() else {
                    return Err(GxmlError::parse(
                        format!("unexpected closing tag </{end_tag}>"),
                        span,
                    ));
                };
                if open_tag != end_tag {
                    return Err(GxmlError::parse(
                        format!(
                            "mismatched closing tag </{end_tag}>; expected </{open_tag}> opened at {open_span}"
                        ),
                        span,
                    ));
                }
                finalize_text(&mut node, text_buf);
                attach_completed(node, &mut stack, &mut top_nodes, span)?;
            }
            Ok(Event::Text(text)) => {
                if let Some((_, _, text_buf, _)) = stack.last_mut() {
                    text_buf.push_str(&text.xml10_content());
                } else if !text.xml10_content().trim().is_empty() {
                    let span = span_at(xml, offset);
                    return Err(GxmlError::parse(
                        "unexpected text outside of root GXML element",
                        span,
                    ));
                }
            }
            Ok(Event::CData(cdata)) => {
                if let Some((_, _, text_buf, _)) = stack.last_mut() {
                    text_buf.push_str(&cdata.xml10_content());
                } else {
                    let span = span_at(xml, offset);
                    return Err(GxmlError::parse(
                        "unexpected CDATA outside of root GXML element",
                        span,
                    ));
                }
            }
            Ok(Event::GeneralRef(entity)) => {
                let span = span_at(xml, offset);
                if let Some((_, _, text_buf, _)) = stack.last_mut() {
                    if let Some(ch) = entity
                        .resolve_char_ref()
                        .map_err(|err| GxmlError::parse(err.to_string(), span))?
                    {
                        text_buf.push(ch);
                    } else {
                        let name = entity.xml10_content();
                        if let Some(resolved) =
                            quick_xml::escape::resolve_predefined_entity(name.as_ref())
                        {
                            text_buf.push_str(resolved);
                        } else {
                            return Err(GxmlError::parse(
                                format!("unknown XML entity `&{name};`"),
                                span,
                            ));
                        }
                    }
                }
            }
            Ok(Event::Comment(_)) | Ok(Event::Decl(_)) | Ok(Event::PI(_)) | Ok(Event::DocType(_)) => {
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                let pos = reader.error_position() as usize;
                return Err(GxmlError::parse(err.to_string(), span_at(xml, pos)));
            }
        }
    }

    if let Some((open_tag, _, _, open_span)) = stack.pop() {
        return Err(GxmlError::parse(
            format!("unclosed tag <{open_tag}>"),
            open_span,
        ));
    }

    if top_nodes.is_empty() {
        return Err(GxmlError::Document(
            "GXML document is empty; expected a root element".to_owned(),
        ));
    }
    if top_nodes.len() > 1 {
        return Err(GxmlError::Document(
            "GXML document has multiple top-level elements; wrap them in a container or <Gxml>"
                .to_owned(),
        ));
    }

    let top = top_nodes.pop().unwrap();
    if top.tag.eq_ignore_ascii_case("Gxml") {
        let version = top.attr("version").unwrap_or("1").to_owned();
        let controller = top.attr("controller").map(str::to_owned);
        let stylesheets = top
            .attr("stylesheets")
            .map(crate::css::parse_stylesheet_refs)
            .unwrap_or_default();
        if top.children.is_empty() {
            return Err(GxmlError::Document(
                "<Gxml> envelope must contain a root UI element".to_owned(),
            ));
        }
        if top.children.len() > 1 {
            return Err(GxmlError::Document(
                "<Gxml> envelope must contain exactly one root UI element".to_owned(),
            ));
        }
        let root = top.children.into_iter().next().unwrap();
        Ok(GxmlDocument {
            version,
            controller,
            stylesheets,
            has_wrapper: true,
            root,
        })
    } else {
        Ok(GxmlDocument {
            version: "1".to_owned(),
            controller: None,
            stylesheets: Vec::new(),
            has_wrapper: false,
            root: top,
        })
    }
}

fn attach_completed(
    node: GxmlNode,
    stack: &mut [(String, GxmlNode, String, SourceSpan)],
    top_nodes: &mut Vec<GxmlNode>,
    _span: SourceSpan,
) -> Result<(), GxmlError> {
    if let Some((_, parent, _, _)) = stack.last_mut() {
        parent.children.push(node);
    } else {
        top_nodes.push(node);
    }
    Ok(())
}

fn finalize_text(node: &mut GxmlNode, raw: String) {
    if raw.is_empty() {
        return;
    }
    // Preserve multi-line markdown / code blocks trimmed only at outer blank edges,
    // while ignoring pure indentation whitespace between child elements.
    if !node.children.is_empty() && raw.trim().is_empty() {
        return;
    }
    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        node.text = Some(trimmed.to_owned());
    }
}

fn build_node(
    tag: &str,
    start: &BytesStart<'_>,
    xml_version: XmlVersion,
    span: Option<SourceSpan>,
) -> Result<GxmlNode, GxmlError> {
    let err_span = span.unwrap_or_default();
    let mut attrs = Vec::new();
    for attr in start.attributes() {
        let attr = attr.map_err(|err| GxmlError::parse(err.to_string(), err_span))?;
        let key = attr.key.as_ref().to_owned();
        let value = attr
            .normalized_value(xml_version)
            .map_err(|err| GxmlError::parse(err.to_string(), err_span))?
            .into_owned();
        if let Some(existing) = attrs.iter_mut().find(|item: &&mut GxmlAttr| item.key == key) {
            existing.value = value;
        } else {
            attrs.push(GxmlAttr::new(key, value));
        }
    }
    let mut node = GxmlNode::new(tag);
    node.attrs = attrs;
    node.span = span;
    Ok(node)
}

fn span_at(source: &str, byte_offset: usize) -> SourceSpan {
    let clamped = byte_offset.min(source.len());
    let prefix = &source[..clamped];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let last_newline = prefix.rfind('\n').map(|idx| idx + 1).unwrap_or(0);
    let column = prefix[last_newline..].chars().count() + 1;
    SourceSpan { line, column }
}
