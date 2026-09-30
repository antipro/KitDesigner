use super::super::schema::Node;
use super::shared::{button_icon, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, TextAlign, div,
    prelude::FluentBuilder, px, rgb,
};
#[allow(unused_imports)]
use gpui_component::{Disableable, Icon, button::Button};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    render_styled_button_preview(node)
}
fn render_styled_button_preview(node: &Node) -> AnyElement {
    let property = |key: &str| node.props.component_attributes.get(key);
    let string = |key: &str| property(key).and_then(serde_json::Value::as_str);
    let boolean = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let number = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
    };
    let label = string("label")
        .or(node.props.label.as_deref())
        .unwrap_or("Button");
    let (mut background, mut foreground, mut border) = match string("variant").unwrap_or("default")
    {
        "primary" => (0x2563eb, 0xffffff, 0x2563eb),
        "secondary" => (0xffffff, 0x0f172a, 0xcbd5e1),
        "danger" => (0xdc2626, 0xffffff, 0xdc2626),
        "info" => (0x0284c7, 0xffffff, 0x0284c7),
        "success" => (0x16a34a, 0xffffff, 0x16a34a),
        "warning" => (0xd97706, 0xffffff, 0xd97706),
        "ghost" => (0xf1f5f9, 0x1e293b, 0xf1f5f9),
        "link" | "text" => (0xffffff, 0x2563eb, 0xffffff),
        _ => (0xffffff, 0x0f172a, 0xcbd5e1),
    };
    if boolean("outline") {
        background = 0xffffff;
        foreground = match string("variant").unwrap_or("default") {
            "danger" => 0xdc2626,
            "success" => 0x16a34a,
            "warning" => 0xd97706,
            _ => 0x2563eb,
        };
        border = foreground;
    }
    if let Some(value) = node.props.bg_color {
        background = value;
    }
    if let Some(value) = node.props.text_color {
        foreground = value;
    }
    if let Some(value) = node.props.border_color {
        border = value;
    }

    let (base_height, pad_x, pad_y, font_size) = match string("size").unwrap_or("medium") {
        "xsmall" => (24., 8., 3., 11.),
        "small" => (30., 10., 5., 12.),
        "large" => (42., 16., 10., 15.),
        _ => (36., 12., 8., 13.),
    };
    let radius =
        number("border_radius").unwrap_or_else(|| match string("rounded").unwrap_or("medium") {
            "none" => 0.,
            "small" => 4.,
            "large" => 12.,
            _ => 7.,
        });
    let mut preview = div()
        .id(node.id.clone())
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .min_h(px(base_height))
        .px(px(if boolean("compact") {
            pad_x / 2.
        } else {
            pad_x
        }))
        .py(px(pad_y))
        .rounded(px(radius))
        .bg(rgb(background))
        .text_color(rgb(foreground))
        .text_size(px(number("font_size").unwrap_or(font_size)))
        .border_1()
        .border_color(rgb(border));
    if let Some(width) = node.props.width.or_else(|| number("width")) {
        preview = preview.w(px(width));
    }
    if let Some(height) = node.props.height.or_else(|| number("height")) {
        preview = preview.h(px(height));
    }
    if let Some(family) = string("font_family") {
        preview = preview.font_family(family.to_owned());
    }
    if let Some(weight) = number("font_weight") {
        preview = preview.font_weight(gpui::FontWeight(weight));
    }
    if let Some(height) = number("line_height") {
        preview = preview.line_height(px(height));
    }
    match string("font_style") {
        Some("italic") => preview = preview.italic(),
        Some("normal") => preview = preview.not_italic(),
        _ => {}
    }
    match string("text_decoration") {
        Some("underline") => preview = preview.underline(),
        Some("line_through") => preview = preview.line_through(),
        Some("none") => preview = preview.text_decoration_none(),
        _ => {}
    }
    if let Some(align) = string("text_align") {
        preview = preview.text_align(match align {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        });
    }
    match string("content_align_x") {
        Some("start") => preview = preview.justify_start(),
        Some("end") => preview = preview.justify_end(),
        Some("between") => preview = preview.justify_between(),
        _ => {}
    }
    match string("content_align_y") {
        Some("start") => preview = preview.items_start(),
        Some("end") => preview = preview.items_end(),
        Some("stretch") => preview = preview.items_stretch(),
        _ => {}
    }
    if boolean("disabled") {
        preview = preview.opacity(0.55);
    }
    if let Some(icon) = string("icon").and_then(button_icon) {
        preview = preview.child(Icon::new(icon));
    }
    if boolean("loading") {
        preview = preview.child("…");
    }
    style(preview.child(label.to_owned()), node).into_any_element()
}

#[allow(dead_code)]
fn render_interactive_button(node: &Node) -> AnyElement {
    use gpui_component::{
        Selectable, Sizable, Size,
        button::{ButtonRounded, ButtonVariant, ButtonVariants},
    };

    let property = |key: &str| node.props.component_attributes.get(key);
    let string = |key: &str| property(key).and_then(serde_json::Value::as_str);
    let boolean = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let number = |key: &str| {
        property(key)
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
    };
    let color = |value: Option<u32>| value.map(rgb);

    let label = string("label")
        .or(node.props.label.as_deref())
        .unwrap_or("Button");
    let mut button = Button::new(node.id.clone()).label(label);
    if let Some(variant) = string("variant") {
        let variant = match variant {
            "primary" => ButtonVariant::Primary,
            "secondary" => ButtonVariant::Secondary,
            "danger" => ButtonVariant::Danger,
            "info" => ButtonVariant::Info,
            "success" => ButtonVariant::Success,
            "warning" => ButtonVariant::Warning,
            "ghost" => ButtonVariant::Ghost,
            "link" => ButtonVariant::Link,
            "text" => ButtonVariant::Text,
            _ => ButtonVariant::Default,
        };
        button = button.with_variant(variant);
    }
    if let Some(size) = string("size") {
        button = button.with_size(match size {
            "xsmall" => Size::XSmall,
            "small" => Size::Small,
            "large" => Size::Large,
            _ => Size::Medium,
        });
    }
    if let Some(rounded) = string("rounded") {
        button = button.rounded(match rounded {
            "none" => ButtonRounded::None,
            "small" => ButtonRounded::Small,
            "large" => ButtonRounded::Large,
            _ => ButtonRounded::Medium,
        });
    }
    if boolean("outline") {
        button = button.outline();
    }
    if boolean("compact") {
        button = button.compact();
    }
    button = button
        .disabled(boolean("disabled"))
        .loading(boolean("loading"))
        .selected(boolean("selected"));
    if let Some(value) = string("tooltip") {
        button = button.tooltip(value.to_owned());
    }
    if let Some(value) = string("accessibility_label") {
        button = button.accessibility_label(value.to_owned());
    }
    if let Some(value) = string("accessibility_id") {
        button = button.accessibility_id(value.to_owned());
    }
    if let Some(value) = property("tab_index").and_then(serde_json::Value::as_i64) {
        button = button.tab_index(value as isize);
    }
    if let Some(value) = property("tab_stop").and_then(serde_json::Value::as_bool) {
        button = button.tab_stop(value);
    }
    if let Some(value) = property("dropdown_caret").and_then(serde_json::Value::as_bool) {
        button = button.dropdown_caret(value);
    }
    if let Some(value) = property("toggled").and_then(serde_json::Value::as_bool) {
        button = button.toggled(value);
    }
    if let Some(icon) = string("icon").and_then(button_icon) {
        button = button.icon(icon);
    }

    if let Some(width) = node.props.width.or_else(|| number("width")) {
        button = button.w(px(width));
    }
    if let Some(height) = node.props.height.or_else(|| number("height")) {
        button = button.h(px(height));
    }
    if let Some(width) = number("min_width") {
        button = button.min_w(px(width));
    }
    if let Some(width) = number("max_width") {
        button = button.max_w(px(width));
    }
    if let Some(height) = number("min_height") {
        button = button.min_h(px(height));
    }
    if let Some(height) = number("max_height") {
        button = button.max_h(px(height));
    }
    if let Some(padding) = node.props.padding.or_else(|| number("padding")) {
        button = button.p(px(padding));
    }
    if let Some(margin) = node.props.margin.or_else(|| number("margin")) {
        button = button.m(px(margin));
    }
    if let Some(size) = number("font_size") {
        button = button.text_size(px(size));
    }
    if let Some(family) = string("font_family") {
        button = button.font_family(family.to_owned());
    }
    if let Some(align) = string("text_align") {
        button = button.text_align(match align {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        });
    }
    if let Some(weight) = number("font_weight") {
        button = button.font_weight(gpui::FontWeight(weight));
    }
    if let Some(height) = number("line_height") {
        button = button.line_height(px(height));
    }
    match string("font_style") {
        Some("italic") => button = button.italic(),
        Some("normal") => button = button.not_italic(),
        _ => {}
    }
    match string("text_decoration") {
        Some("underline") => button = button.underline(),
        Some("line_through") => button = button.line_through(),
        Some("none") => button = button.text_decoration_none(),
        _ => {}
    }
    match string("content_align_x") {
        Some("start") => button = button.justify_start(),
        Some("end") => button = button.justify_end(),
        Some("between") => button = button.justify_between(),
        Some("center") => button = button.justify_center(),
        _ => {}
    }
    match string("content_align_y") {
        Some("start") => button = button.items_start(),
        Some("end") => button = button.items_end(),
        Some("stretch") => button = button.items_stretch(),
        Some("center") => button = button.items_center(),
        _ => {}
    }
    if let Some(color) = color(node.props.text_color) {
        button = button.text_color(color);
    }
    if let Some(color) = color(node.props.bg_color) {
        button = button.bg(color);
    }
    if node.props.border_width.is_some_and(|value| value > 0.) {
        button = button.border_1();
    }
    if let Some(color) = color(node.props.border_color) {
        button = button.border_color(color);
    }
    if let Some(radius) = number("border_radius") {
        button = button.rounded(px(radius));
    }
    button.into_any_element()
}
