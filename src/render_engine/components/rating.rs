use super::super::schema::Node;
use super::shared::{Properties, style};
#[allow(unused_imports)]
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, prelude::FluentBuilder, rgb,
};
#[allow(unused_imports)]
use gpui_component::{Disableable, rating::Rating};

pub(super) fn render(node: &Node, _children: Vec<AnyElement>) -> AnyElement {
    let properties = Properties(node);
    let id = node.id.clone();
    let string_property = |key: &str| properties.string(key);
    let bool_property = |key: &str, default: bool| properties.boolean(key, default);
    let number_property = |key: &str, default: f32| properties.number(key, default);
    let color_property = |key: &str| properties.color(key);
    {
        use gpui_component::Size;
        let mut rating = Rating::new(id)
            .max(number_property("max", 5.).max(1.) as usize)
            .value(number_property("value", 4.).max(0.) as usize)
            .with_size(match string_property("size").unwrap_or("medium") {
                "xsmall" => Size::XSmall,
                "small" => Size::Small,
                "large" => Size::Large,
                _ => Size::Medium,
            })
            .disabled(bool_property("disabled", false));
        if let Some(color) = color_property("color") {
            rating = rating.color(rgb(color));
        }
        rating
            .map(|element| style(element, node))
            .into_any_element()
    }
}
