use super::super::schema::Node;
use super::shared::{Properties, button_icon, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder, rgb,
};
#[allow(unused_imports)]
use gpui_component::badge::Badge;

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    let number_property = |key: &str, default: f32| properties.number(key, default);
    let color_property = |key: &str| properties.color(key);
    {
        use gpui_component::{Sizable, Size};
        let mut badge = Badge::new()
            .count(number_property("count", 3.).max(0.) as usize)
            .max(number_property("max", 99.).max(0.) as usize)
            .with_size(match string_property("size").unwrap_or("medium") {
                "xsmall" => Size::XSmall,
                "small" => Size::Small,
                "large" => Size::Large,
                _ => Size::Medium,
            });
        if let Some(icon) = string_property("icon").and_then(button_icon) {
            badge = badge.icon(icon);
        }
        if let Some(color) = color_property("color") {
            badge = badge.color(rgb(color));
        }
        if bool_property("dot", false) {
            badge = badge.dot();
        }
        style(gpui::div().child(badge), node).into_any_element()
    }
}
