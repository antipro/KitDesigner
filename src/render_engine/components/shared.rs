//! Shared drawing-unit properties. Apply to the painted element, never its editor overlay.
use super::super::schema::*;
use gpui::{AnyElement, Div, ParentElement, Styled, div, px, rgb};
use gpui_component::{IconName, StyledExt};

pub(super) struct Properties<'a>(pub &'a Node);
impl<'a> Properties<'a> {
    pub fn string(&self, key: &str) -> Option<&'a str> {
        self.0.props.component_attributes.get(key)?.as_str()
    }
    pub fn number(&self, key: &str, default: f32) -> f32 {
        self.0
            .props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .map(|v| v as f32)
            .unwrap_or(default)
    }
    pub fn boolean(&self, key: &str, default: bool) -> bool {
        self.0
            .props
            .component_attributes
            .get(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(default)
    }
    pub fn color(&self, key: &str) -> Option<u32> {
        let value = self.0.props.component_attributes.get(key)?;
        value
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .or_else(|| {
                value
                    .as_str()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches('#'), 16).ok())
            })
    }
}

pub(super) fn style<T: Styled>(mut element: T, node: &Node) -> T {
    let p = &node.props;
    if let Some(v) = p.width {
        element = element.w(px(v));
    }
    if let Some(v) = p.height {
        element = element.h(px(v));
    }
    if let Some(v) = p.padding {
        element = element.p(px(v));
    }
    // Margin belongs to the placement frame, outside the painted/highlighted box.
    if let Some(v) = p.bg_color {
        element = element.bg(rgb(v));
    }
    if let Some(v) = p.text_color {
        element = element.text_color(rgb(v));
    }
    if let Some(v) = p.border_width {
        element = element.border(px(v));
    }
    if let Some(v) = p.border_color {
        element = element.border_color(rgb(v));
    }
    let number = |key: &str| {
        p.component_attributes
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .map(|v| v as f32)
    };
    if let Some(v) = number("min_width") {
        element = element.min_w(px(v));
    }
    if let Some(v) = number("max_width") {
        element = element.max_w(px(v));
    }
    if let Some(v) = number("min_height") {
        element = element.min_h(px(v));
    }
    if let Some(v) = number("max_height") {
        element = element.max_h(px(v));
    }
    if let Some(v) = number("border_radius") {
        element = element.rounded(px(v));
    }
    if let Some(v) = number("font_size") {
        element = element.text_size(px(v));
    }
    if let Some(v) = number("font_weight") {
        element = element.font_weight(gpui::FontWeight(v));
    }
    if let Some(v) = number("line_height") {
        element = element.line_height(px(v));
    }
    let properties = Properties(node);
    if let Some(v) = properties.string("font_family") {
        element = element.font_family(v.to_owned());
    }
    match properties.string("font_style") {
        Some("italic") => element = element.italic(),
        Some("normal") => element = element.not_italic(),
        _ => {}
    }
    match properties.string("text_decoration") {
        Some("underline") => element = element.underline(),
        Some("line_through") => element = element.line_through(),
        Some("none") => element = element.text_decoration_none(),
        _ => {}
    }
    if let Some(v) = properties.string("text_align") {
        element = element.text_align(match v {
            "center" => gpui::TextAlign::Center,
            "right" => gpui::TextAlign::Right,
            _ => gpui::TextAlign::Left,
        });
    }
    element
}

/// Layout owned by container renderers, with no editor decorations.
pub(super) fn flow(node: &Node, children: Vec<AnyElement>) -> Div {
    style(child_flow(node, children), node)
}

/// Interior layout: the containing component already owns size, padding and border.
pub(super) fn child_flow(node: &Node, children: Vec<AnyElement>) -> Div {
    let mut layout = div().flex().gap(px(node.props.gap.unwrap_or(12.)));
    layout = match node.props.flex_direction.as_ref() {
        Some(FlexDirection::Row) => layout.flex_row(),
        _ => layout.flex_col(),
    };
    layout = match node.props.justify_content.as_ref() {
        Some(MainAxisAlignment::Center) => layout.justify_center(),
        Some(MainAxisAlignment::End) => layout.justify_end(),
        Some(MainAxisAlignment::Between) => layout.justify_between(),
        _ => layout.justify_start(),
    };
    layout = match node.props.align_items.as_ref() {
        Some(CrossAxisAlignment::Center) => layout.items_center(),
        Some(CrossAxisAlignment::End) => layout.items_end(),
        Some(CrossAxisAlignment::Stretch) => layout.items_stretch(),
        _ => layout.items_start(),
    };
    layout.children(children)
}

pub(super) fn button_icon(name: &str) -> Option<IconName> {
    Some(match name {
        "CircleCheck" => IconName::CircleCheck,
        "Plus" => IconName::Plus,
        "Search" => IconName::Search,
        "Folder" => IconName::Folder,
        "File" => IconName::File,
        "Play" => IconName::Play,
        "ChevronDown" => IconName::ChevronDown,
        "Loader" => IconName::Loader,
        _ => return None,
    })
}

pub(super) fn preview_card<const N: usize>(title: &str, rows: [&str; N]) -> Div {
    div()
        .v_flex()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(0xd1d5db))
        .child(title.to_owned())
        .children(
            rows.into_iter()
                .map(|row| div().text_sm().child(row.to_owned())),
        )
}
