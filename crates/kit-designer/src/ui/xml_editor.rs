use crate::catalog::{catalog, component_spec};
use crate::i18n::tr;
use crate::ui::workbench::Workbench;
use anyhow::Result;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    input::{CompletionProvider, Editor, EditorState, RopeExt as _},
};
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement as _, Styled as _, Task, Window,
    div,
};
use lsp_types::{
    CompletionContext, CompletionItem, CompletionItemKind, CompletionResponse, CompletionTextEdit,
    Documentation, Range, TextEdit,
};
use ropey::Rope;

pub fn render_xml_editor(
    editor: &Entity<EditorState>,
    parse_error: Option<&str>,
    cx: &mut Context<Workbench>,
) -> AnyElement {
    let header = h_flex()
        .w_full()
        .px_3()
        .py_1p5()
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().title_bar)
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(tr("xml.title")),
        )
        .child(
            h_flex()
                .gap_1()
                .child(
                    Button::new("xml-format")
                        .xsmall()
                        .ghost()
                        .label(tr("xml.format"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.format_xml_from_document(window, cx);
                        })),
                )
                .child(
                    Button::new("xml-revert")
                        .xsmall()
                        .ghost()
                        .label("Sync from Canvas")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.sync_editor_from_document(window, cx);
                        })),
                ),
        );

    let mut panel = v_flex()
        .size_full()
        .min_w_0()
        .min_h_0()
        .child(header);

    if let Some(err) = parse_error {
        panel = panel.child(
            div().px_2().pt_2().child(
                Alert::error("xml-parse-err", err.to_owned())
                    .small()
                    .title("XML Syntax Diagnostic"),
            ),
        );
    }

    panel
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p_2()
                .child(Editor::new(editor).size_full().small()),
        )
        .into_any_element()
}

pub struct GxmlCompletionProvider;

const SUBCOMPONENT_TAGS: &[&str] = &[
    "AccordionItem",
    "BreadcrumbItem",
    "Column",
    "Content",
    "DescriptionItem",
    "EmptyContent",
    "EmptyDescription",
    "EmptyHeader",
    "EmptyTitle",
    "GridItem",
    "Group",
    "Item",
    "Left",
    "ResizablePanel",
    "Right",
    "Row",
    "StepperItem",
    "Tab",
    "TableBody",
    "TableCaption",
    "TableCell",
    "TableFooter",
    "TableHead",
    "TableHeader",
    "TableRow",
    "TreeItem",
    "Trigger",
];

const COMMON_LAYOUT_ATTRS: &[(&str, &str)] = &[
    ("id", "Unique widget identifier"),
    ("class", "Space-separated CSS class names"),
    ("stylesheets", "Comma-separated external CSS file paths"),
    ("w", "Width (px, %, full, auto)"),
    ("h", "Height (px, %, full, auto)"),
    ("min_w", "Minimum width"),
    ("max_w", "Maximum width"),
    ("p", "Padding (px)"),
    ("px", "Horizontal padding (px)"),
    ("py", "Vertical padding (px)"),
    ("m", "Margin (px)"),
    ("gap", "Gap between children (px)"),
    ("flex_1", "Grow to fill available space (true/false)"),
    ("justify", "Main-axis alignment (start, center, end, between)"),
    ("items", "Cross-axis alignment (start, center, end, stretch)"),
    ("bg", "Background color or $theme token"),
    ("text_color", "Text color or $theme token"),
    ("border_width", "Border width (px)"),
    ("border_color", "Border color or $theme token"),
    ("rounded", "Corner radius (sm, md, lg, xl, full)"),
    ("on_click", "Click handler action name"),
    ("on_change", "Change handler action name"),
    ("on_select", "Selection handler action name"),
];

const THEME_COLOR_TOKENS: &[&str] = &[
    "$background",
    "$foreground",
    "$primary",
    "$primary_foreground",
    "$primary_tint",
    "$primary_border",
    "$secondary",
    "$secondary_foreground",
    "$muted",
    "$muted_foreground",
    "$card",
    "$sidebar",
    "$border",
    "$accent",
    "$danger",
    "$success",
    "$warning",
];

#[derive(Debug, PartialEq, Eq)]
enum XmlCursorContext {
    TagName { prefix: String },
    AttrName { tag: String, prefix: String },
    AttrValue { tag: String, attr: String, prefix: String },
    None,
}

fn detect_xml_context(before_cursor: &str) -> XmlCursorContext {
    let Some(lt_idx) = before_cursor.rfind('<') else {
        return XmlCursorContext::None;
    };
    let after_lt = &before_cursor[lt_idx + 1..];
    if after_lt.contains('>') || after_lt.starts_with('!') || after_lt.starts_with('?') || after_lt.starts_with('/') {
        return XmlCursorContext::None;
    }

    let first_ws = after_lt.find(char::is_whitespace);
    let Some(ws_idx) = first_ws else {
        return XmlCursorContext::TagName {
            prefix: after_lt.to_owned(),
        };
    };

    let tag = after_lt[..ws_idx].trim().to_owned();
    if tag.is_empty() {
        return XmlCursorContext::None;
    }
    let rest = &after_lt[ws_idx + 1..];

    // Check if we are inside quotes of an attribute value
    let mut in_quotes = false;
    let mut last_quote_idx = 0;
    for (idx, ch) in rest.char_indices() {
        if ch == '"' {
            in_quotes = !in_quotes;
            last_quote_idx = idx;
        }
    }
    if in_quotes {
        let before_quote = rest[..last_quote_idx].trim_end();
        if let Some(eq_idx) = before_quote.rfind('=') {
            let attr_part = before_quote[..eq_idx].trim();
            let attr = attr_part
                .split_whitespace()
                .last()
                .unwrap_or("")
                .to_owned();
            let prefix = rest[last_quote_idx + 1..].to_owned();
            if !attr.is_empty() {
                return XmlCursorContext::AttrValue { tag, attr, prefix };
            }
        }
        return XmlCursorContext::None;
    }

    // Otherwise we are typing an attribute name
    let prefix = rest
        .rsplit(|c: char| c.is_whitespace())
        .next()
        .unwrap_or("")
        .to_owned();
    if prefix.contains('=') {
        return XmlCursorContext::None;
    }
    XmlCursorContext::AttrName { tag, prefix }
}

fn make_item(
    label: String,
    insert_text: String,
    filter_prefix: &str,
    range: Range,
    kind: CompletionItemKind,
    detail: Option<String>,
    doc: Option<String>,
) -> CompletionItem {
    CompletionItem {
        label,
        filter_text: Some(filter_prefix.to_owned()),
        kind: Some(kind),
        detail,
        documentation: doc.map(Documentation::String),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit {
            range,
            new_text: insert_text,
        })),
        ..Default::default()
    }
}

fn suggest_for_context(ctx: &XmlCursorContext, range: Range) -> Vec<CompletionItem> {
    match ctx {
        XmlCursorContext::None => Vec::new(),
        XmlCursorContext::TagName { prefix } => {
            let lower = prefix.to_ascii_lowercase();
            let mut items = Vec::new();
            for spec in catalog().components.values() {
                if lower.is_empty() || spec.xml_tag.to_ascii_lowercase().starts_with(&lower) {
                    items.push(make_item(
                        spec.xml_tag.clone(),
                        spec.xml_tag.clone(),
                        prefix,
                        range,
                        CompletionItemKind::CLASS,
                        Some(spec.category.clone()),
                        Some(spec.constructor.clone()),
                    ));
                }
            }
            for &sub in SUBCOMPONENT_TAGS {
                if lower.is_empty() || sub.to_ascii_lowercase().starts_with(&lower) {
                    items.push(make_item(
                        sub.to_owned(),
                        sub.to_owned(),
                        prefix,
                        range,
                        CompletionItemKind::STRUCT,
                        Some("Sub-component".to_owned()),
                        None,
                    ));
                }
            }
            items.sort_by(|a, b| a.label.cmp(&b.label));
            items
        }
        XmlCursorContext::AttrName { tag, prefix } => {
            let lower = prefix.to_ascii_lowercase();
            let mut seen = std::collections::HashSet::new();
            let mut items = Vec::new();

            if let Some(spec) = component_spec(tag) {
                for def in &spec.attributes {
                    if !seen.insert(def.key.clone()) {
                        continue;
                    }
                    if lower.is_empty() || def.key.to_ascii_lowercase().starts_with(&lower) {
                        items.push(make_item(
                            def.key.clone(),
                            format!("{}=\"\"", def.key),
                            prefix,
                            range,
                            CompletionItemKind::PROPERTY,
                            Some(def.group.clone()),
                            Some(def.rust.clone()),
                        ));
                    }
                }
            } else {
                let sub_attrs: &[(&str, &str)] = match tag.as_str() {
                    "AccordionItem" => &[("title", "Section title"), ("open", "Expanded state (true/false)"), ("disabled", "Disable item")],
                    "Tab" => &[("label", "Tab label"), ("icon", "Lucide icon name"), ("disabled", "Disable tab")],
                    "BreadcrumbItem" => &[("label", "Item label"), ("disabled", "Disable item"), ("on_click", "Click handler")],
                    "StepperItem" => &[("label", "Step label"), ("icon", "Lucide icon name"), ("disabled", "Disable step")],
                    "Item" => &[("label", "Display label"), ("value", "Option value"), ("icon", "Icon name"), ("expanded", "Expanded state"), ("disabled", "Disable item")],
                    "TreeItem" => &[("label", "Node label"), ("expanded", "Expanded state"), ("disabled", "Disable item")],
                    "Group" => &[("label", "Group label")],
                    "ResizablePanel" => &[("size", "Initial panel size (px)"), ("fixed", "Lock panel size (true/false)")],
                    "DescriptionItem" => &[("label", "Key label"), ("value", "Value text"), ("span", "Column span")],
                    "Column" => &[("key", "Column data key"), ("title", "Column header"), ("width", "Column width (px)")],
                    _ => &[],
                };
                for &(k, desc) in sub_attrs {
                    if seen.insert(k.to_owned())
                        && (lower.is_empty() || k.to_ascii_lowercase().starts_with(&lower))
                    {
                        items.push(make_item(
                            k.to_owned(),
                            format!("{k}=\"\""),
                            prefix,
                            range,
                            CompletionItemKind::PROPERTY,
                            Some("Sub-component".to_owned()),
                            Some(desc.to_owned()),
                        ));
                    }
                }
            }

            for &(k, desc) in COMMON_LAYOUT_ATTRS {
                if seen.insert(k.to_owned())
                    && (lower.is_empty() || k.to_ascii_lowercase().starts_with(&lower))
                {
                    items.push(make_item(
                        k.to_owned(),
                        format!("{k}=\"\""),
                        prefix,
                        range,
                        CompletionItemKind::FIELD,
                        Some("Common".to_owned()),
                        Some(desc.to_owned()),
                    ));
                }
            }
            items
        }
        XmlCursorContext::AttrValue { tag, attr, prefix } => {
            let lower = prefix.to_ascii_lowercase();
            let mut candidates: Vec<(String, Option<String>)> = Vec::new();

            let canonical_attr = match attr.as_str() {
                "w" => "width",
                "h" => "height",
                "p" => "padding",
                "m" => "margin",
                "bg" => "bg_color",
                other => other,
            };

            if let Some(spec) = component_spec(tag)
                && let Some(def) = spec
                    .attributes
                    .iter()
                    .find(|a| a.key == *attr || a.key == canonical_attr)
            {
                if def.value_type == "boolean" {
                    candidates.push(("true".to_owned(), Some("boolean".to_owned())));
                    candidates.push(("false".to_owned(), Some("boolean".to_owned())));
                } else if !def.options.is_empty() {
                    for opt in &def.options {
                        candidates.push((opt.clone(), Some(def.label.clone())));
                    }
                } else if def.value_type == "color" {
                    for &tok in THEME_COLOR_TOKENS {
                        candidates.push((tok.to_owned(), Some("Theme token".to_owned())));
                    }
                }
            } else if matches!(attr.as_str(), "open" | "disabled" | "expanded" | "fixed" | "flex_1") {
                candidates.push(("true".to_owned(), Some("boolean".to_owned())));
                candidates.push(("false".to_owned(), Some("boolean".to_owned())));
            } else if attr == "icon" {
                if let Some(icon_def) = component_spec("Button")
                    .and_then(|s| s.attributes.iter().find(|a| a.key == "icon"))
                {
                    for opt in &icon_def.options {
                        candidates.push((opt.clone(), Some("Icon".to_owned())));
                    }
                }
            }

            if candidates.is_empty() {
                if matches!(canonical_attr, "bg_color" | "text_color" | "color" | "border_color") {
                    for &tok in THEME_COLOR_TOKENS {
                        candidates.push((tok.to_owned(), Some("Theme token".to_owned())));
                    }
                } else if matches!(canonical_attr, "width" | "height") {
                    for v in ["full", "auto", "50%", "120", "240", "320"] {
                        candidates.push((v.to_owned(), Some("Dimension".to_owned())));
                    }
                }
            }

            candidates
                .into_iter()
                .filter(|(val, _)| lower.is_empty() || val.to_ascii_lowercase().starts_with(&lower))
                .map(|(val, detail)| {
                    make_item(
                        val.clone(),
                        val,
                        prefix,
                        range,
                        CompletionItemKind::VALUE,
                        detail,
                        None,
                    )
                })
                .collect()
        }
    }
}

impl CompletionProvider for GxmlCompletionProvider {
    fn completions(
        &self,
        rope: &Rope,
        offset: usize,
        _: CompletionContext,
        _: &mut Window,
        _: &mut App,
    ) -> Task<Result<CompletionResponse>> {
        let clamped = offset.min(rope.len());
        let window_start = clamped.saturating_sub(512);
        let before = rope.slice(window_start..clamped).to_string();
        let ctx = detect_xml_context(&before);
        let prefix_len = match &ctx {
            XmlCursorContext::TagName { prefix }
            | XmlCursorContext::AttrName { prefix, .. }
            | XmlCursorContext::AttrValue { prefix, .. } => prefix.len(),
            XmlCursorContext::None => 0,
        };
        let replace_start = clamped.saturating_sub(prefix_len);
        let range = Range {
            start: rope.offset_to_position(replace_start),
            end: rope.offset_to_position(clamped),
        };
        let items = suggest_for_context(&ctx, range);
        Task::ready(Ok(CompletionResponse::Array(items)))
    }

    fn is_completion_trigger(&self, _offset: usize, new_text: &str, _: &mut App) -> bool {
        matches!(new_text, "<" | " " | "\"" | "=" | "$")
            || new_text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_tag_attr_name_and_attr_value_contexts() {
        assert_eq!(
            detect_xml_context("<VStack><But"),
            XmlCursorContext::TagName {
                prefix: "But".to_owned()
            }
        );
        assert_eq!(
            detect_xml_context("<Button var"),
            XmlCursorContext::AttrName {
                tag: "Button".to_owned(),
                prefix: "var".to_owned()
            }
        );
        assert_eq!(
            detect_xml_context("<Button variant=\"pri"),
            XmlCursorContext::AttrValue {
                tag: "Button".to_owned(),
                attr: "variant".to_owned(),
                prefix: "pri".to_owned()
            }
        );
        assert_eq!(
            detect_xml_context("<AccordionItem open=\"t"),
            XmlCursorContext::AttrValue {
                tag: "AccordionItem".to_owned(),
                attr: "open".to_owned(),
                prefix: "t".to_owned()
            }
        );
        assert_eq!(detect_xml_context("<Button />text"), XmlCursorContext::None);
    }

    #[test]
    fn suggests_component_properties_and_values() {
        let range = Range::default();
        let tag_items = suggest_for_context(
            &XmlCursorContext::TagName {
                prefix: "But".to_owned(),
            },
            range,
        );
        assert!(tag_items.iter().any(|i| i.label == "Button"));

        let attr_items = suggest_for_context(
            &XmlCursorContext::AttrName {
                tag: "Button".to_owned(),
                prefix: "var".to_owned(),
            },
            range,
        );
        assert!(attr_items.iter().any(|i| i.label == "variant"));

        let val_items = suggest_for_context(
            &XmlCursorContext::AttrValue {
                tag: "Button".to_owned(),
                attr: "variant".to_owned(),
                prefix: "pri".to_owned(),
            },
            range,
        );
        assert!(val_items.iter().any(|i| i.label == "primary"));

        let sub_items = suggest_for_context(
            &XmlCursorContext::AttrValue {
                tag: "AccordionItem".to_owned(),
                attr: "open".to_owned(),
                prefix: "".to_owned(),
            },
            range,
        );
        assert!(sub_items.iter().any(|i| i.label == "true"));
        assert!(sub_items.iter().any(|i| i.label == "false"));
    }
}
